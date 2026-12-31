use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

#[link(name = "winspool")]
extern "system" {
    fn OpenPrinterW(name: *mut u16, printer: *mut H, defaults: *mut c_void) -> i32;
    fn ClosePrinter(printer: H) -> i32;
    fn DocumentPropertiesW(
        owner: H,
        printer: H,
        name: *mut u16,
        output: *mut c_void,
        input: *mut c_void,
        mode: u32,
    ) -> i32;
}
#[link(name = "gdi32")]
extern "system" {
    fn CreateDCW(
        driver: *const u16,
        device: *const u16,
        output: *const u16,
        mode: *const c_void,
    ) -> H;
}
#[link(name = "user32")]
extern "system" {
    fn PostMessageW(w: H, msg: u32, a: usize, b: isize) -> i32;
}
fn settings_path() -> Option<std::path::PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|p| {
        std::path::PathBuf::from(p)
            .join("DymoLabel")
            .join("settings.bin")
    })
}
struct PrintJob {
    printer_name: String,
    paper_id: u16,
    paper_name: Vec<u16>,
    landscape: bool,
    cfg: RenderConfig,
}
struct PrintOutcome {
    result: Result<(), &'static str>,
    paper_id: u16,
}
static PRINTING: AtomicBool = AtomicBool::new(false);
static PRINT_RESULT: Mutex<Option<PrintOutcome>> = Mutex::new(None);
const WM_PRINT_DONE: u32 = 0x8001;
unsafe fn apply_paper_data(
    mode: &mut [u32],
    len: usize,
    paper_id: u16,
    paper_name: &[u16],
    landscape: bool,
) -> bool {
    if len < 166 {
        return false;
    }
    let b = std::slice::from_raw_parts_mut(mode.as_mut_ptr().cast::<u8>(), len);
    let fields = (u32::from_le_bytes([b[72], b[73], b[74], b[75]]) | 0x10003 | 0x800) & !0x0c;
    b[72..76].copy_from_slice(&fields.to_le_bytes());
    let orient: u16 = if landscape { 2 } else { 1 };
    b[76..78].copy_from_slice(&orient.to_le_bytes());
    b[78..80].copy_from_slice(&paper_id.to_le_bytes());
    b[92..94].copy_from_slice(&1u16.to_le_bytes());
    b[102..166].fill(0);
    for (i, c) in paper_name.iter().take(31).enumerate() {
        b[102 + i * 2..104 + i * 2].copy_from_slice(&c.to_le_bytes());
    }
    true
}
unsafe fn run_print_job(job: PrintJob) -> Result<(), &'static str> {
    let mut name = wide(&job.printer_name);
    let mut printer: H = null_mut();
    if OpenPrinterW(name.as_mut_ptr(), &mut printer, null_mut()) == 0 {
        return Err("Could not open the selected printer queue.");
    }
    let result = (|| -> Result<(), &'static str> {
        let size = DocumentPropertiesW(null_mut(), printer, name.as_mut_ptr(), null_mut(), null_mut(), 0);
        if size <= 0 || size > 1048576 {
            return Err("Could not read printer settings.");
        }
        let len = size as usize;
        let mut mode = vec![0u32; (len + 3) / 4];
        if DocumentPropertiesW(
            null_mut(),
            printer,
            name.as_mut_ptr(),
            mode.as_mut_ptr().cast(),
            null_mut(),
            2,
        ) != 1
        {
            return Err("Could not load printer defaults.");
        }
        let mut input = mode.clone();
        if !apply_paper_data(&mut input, len, job.paper_id, &job.paper_name, job.landscape) {
            return Err("Choose a valid label size.");
        }
        if DocumentPropertiesW(
            null_mut(),
            printer,
            name.as_mut_ptr(),
            mode.as_mut_ptr().cast(),
            input.as_mut_ptr().cast(),
            10,
        ) != 1
        {
            return Err("The printer driver rejected the selected size or orientation.");
        }
        let driver = wide("WINSPOOL");
        let dc = CreateDCW(
            driver.as_ptr(),
            name.as_ptr(),
            std::ptr::null(),
            mode.as_ptr().cast(),
        );
        if dc.is_null() {
            return Err("Could not create a print context.");
        }
        let result = render_label_cfg(dc, &job.cfg);
        DeleteDC(dc);
        result
    })();
    ClosePrinter(printer);
    result
}
unsafe fn print_direct(owner: H) {
    if PRINTER_NAME.is_empty() {
        message(owner, "No printer selected. Install a printer or choose one in the Printer list.");
        return;
    }
    let n = GetWindowTextLengthW(EDIT);
    let mut text = vec![0u16; n.max(0) as usize + 1];
    let got = GetWindowTextW(EDIT, text.as_mut_ptr(), text.len() as i32);
    text.truncate(got.max(0) as usize);
    let uses = template_uses(cb_sel(SPLIT_BOX));
    let body_empty = String::from_utf16_lossy(&text).trim().is_empty();
    let has_text = (uses[1] && !body_empty)
        || (uses[0] && !field_string(TOP_EDIT).trim().is_empty())
        || (uses[2] && !field_string(FOOT_EDIT).trim().is_empty());
    if !has_text && cb_sel(DATE_BOX) <= 0 {
        message(owner, "Type a label first.");
        return;
    }
    if PRINTING.load(Ordering::SeqCst) {
        message(owner, "A print job is already in progress.");
        return;
    }
    let cfg = match capture_render_config(&text) {
        Ok(cfg) => cfg,
        Err(e) => {
            message(owner, e);
            return;
        }
    };
    let Some(pi) = selected_paper_index(cb_sel(SIZE_BOX)) else {
        message(owner, "Choose a valid label size.");
        return;
    };
    let Some(p) = PAPERS.get(pi) else {
        message(owner, "Choose a valid label size.");
        return;
    };
    let job = PrintJob {
        printer_name: PRINTER_NAME.clone(),
        paper_id: p.id,
        paper_name: p.name.clone(),
        landscape: cb_sel(ORIENT_BOX) == 1,
        cfg,
    };
    save_layout();
    qr_save();
    if PRINTING.swap(true, Ordering::SeqCst) {
        message(owner, "A print job is already in progress.");
        return;
    }
    let paper_id = job.paper_id;
    let owner_val = owner as isize;
    std::thread::spawn(move || {
        let result = unsafe { run_print_job(job) };
        if let Ok(mut slot) = PRINT_RESULT.lock() {
            *slot = Some(PrintOutcome { result, paper_id });
        }
        unsafe {
            PostMessageW(owner_val as H, WM_PRINT_DONE, 0, 0);
        }
    });
}
