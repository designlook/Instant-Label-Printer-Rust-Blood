#![windows_subsystem = "windows"]
#![cfg_attr(not(target_pointer_width = "64"), allow(unused))]
#[cfg(not(target_pointer_width = "64"))]
compile_error!("Build this app for 64-bit Windows.");
use std::{
    ffi::c_void,
    mem::{size_of, zeroed},
    ptr::null_mut,
};
const APP_NAME: &str = "Instant Label Printer";
const APP_VERSION: &str = "2.2.1";
const APP_AUTHOR: &str = "designlook";
const APP_YEAR: &str = "2026";
const GITHUB_URL: &str = "https://github.com/designlook/Instant-Label-Printer-Rust-Blood";
const DONATE_URL: &str = "https://buymeacoffee.com/3ubdnxapag";
type H = *mut c_void;
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
#[repr(C)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}
#[repr(C)]
struct Point {
    x: i32,
    y: i32,
}
#[repr(C)]
struct Msg {
    hwnd: H,
    message: u32,
    wparam: usize,
    lparam: isize,
    time: u32,
    pt: Point,
    private: u32,
}
#[repr(C)]
struct WndClass {
    style: u32,
    proc_: Option<unsafe extern "system" fn(H, u32, usize, isize) -> isize>,
    cls_extra: i32,
    wnd_extra: i32,
    instance: H,
    icon: H,
    cursor: H,
    background: H,
    menu: *const u16,
    class: *const u16,
}
#[repr(C)]
struct PrintDlg {
    size: u32,
    owner: H,
    devmode: H,
    devnames: H,
    dc: H,
    flags: u32,
    from: u16,
    to: u16,
    min: u16,
    max: u16,
    copies: u16,
    instance: H,
    custdata: isize,
    print_hook: H,
    setup_hook: H,
    print_template: *const u16,
    setup_template: *const u16,
    print_handle: H,
    setup_handle: H,
}
#[repr(C)]
struct DocInfo {
    size: i32,
    name: *const u16,
    output: *const u16,
    datatype: *const u16,
    flags: u32,
}
#[link(name = "user32")]
extern "system" {
    fn RegisterClassW(c: *const WndClass) -> u16;
    fn CreateWindowExW(
        ex: u32,
        class: *const u16,
        title: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: H,
        menu: H,
        instance: H,
        param: H,
    ) -> H;
    fn DefWindowProcW(w: H, m: u32, a: usize, b: isize) -> isize;
    fn ShowWindow(w: H, cmd: i32) -> i32;
    fn UpdateWindow(w: H) -> i32;
    fn PostQuitMessage(code: i32);
    fn GetMessageW(msg: *mut Msg, w: H, min: u32, max: u32) -> i32;
    fn TranslateMessage(msg: *const Msg) -> i32;
    fn DispatchMessageW(msg: *const Msg) -> isize;
    fn IsDialogMessageW(w: H, msg: *mut Msg) -> i32;
    fn LoadCursorW(inst: H, name: *const u16) -> H;
    fn LoadIconW(inst: H, name: *const u16) -> H;
    fn SendMessageW(w: H, m: u32, a: usize, b: isize) -> isize;
    fn MoveWindow(w: H, x: i32, y: i32, width: i32, height: i32, repaint: i32) -> i32;
    fn GetWindowTextLengthW(w: H) -> i32;
    fn GetWindowTextW(w: H, s: *mut u16, n: i32) -> i32;
    fn SetFocus(w: H) -> H;
    fn MessageBoxW(w: H, text: *const u16, title: *const u16, style: u32) -> i32;
    fn DrawTextW(dc: H, text: *const u16, count: i32, rect: *mut Rect, format: u32) -> i32;
}
#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> H;
    fn GlobalFree(mem: H) -> H;
}
#[link(name = "comdlg32")]
extern "system" {
    fn PrintDlgW(p: *mut PrintDlg) -> i32;
    fn CommDlgExtendedError() -> u32;
}
#[link(name = "gdi32")]
extern "system" {
    fn GetStockObject(index: i32) -> H;
    fn GetDeviceCaps(dc: H, index: i32) -> i32;
    fn CreateFontW(
        height: i32,
        width: i32,
        esc: i32,
        orient: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strike: u32,
        charset: u32,
        out: u32,
        clip: u32,
        quality: u32,
        pitch: u32,
        face: *const u16,
    ) -> H;
    fn SelectObject(dc: H, obj: H) -> H;
    fn DeleteObject(obj: H) -> i32;
    fn DeleteDC(dc: H) -> i32;
    fn SetBkMode(dc: H, mode: i32) -> i32;
    fn StartDocW(dc: H, doc: *const DocInfo) -> i32;
    fn StartPage(dc: H) -> i32;
    fn EndPage(dc: H) -> i32;
    fn EndDoc(dc: H) -> i32;
    fn AbortDoc(dc: H) -> i32;
}
static mut EDIT: H = null_mut();
static mut HINT: H = null_mut();
static mut BUTTON: H = null_mut();
static mut PREVIEW_BUTTON: H = null_mut();
unsafe fn message(owner: H, msg: &str) {
    MessageBoxW(owner, wide(msg).as_ptr(), wide(APP_NAME).as_ptr(), 0x40);
}
unsafe fn child(parent: H, class: &str, label: &str, style: u32, id: usize, instance: H) -> H {
    let static_flag = if class == "STATIC" { 0x00000080 } else { 0 };
    let h = CreateWindowExW(
        0,
        wide(class).as_ptr(),
        wide(label).as_ptr(),
        0x50000000 | style | static_flag,
        0,
        0,
        1,
        1,
        parent,
        id as H,
        instance,
        null_mut(),
    );
    SendMessageW(h, 0x30, ui_font() as usize, 1);
    h
}
unsafe extern "system" fn window_proc(w: H, m: u32, a: usize, b: isize) -> isize {
    match m {
        1 => {
            let inst = GetModuleHandleW(null());
            HINT = child(w, "STATIC", "Label setup", 0, 0, inst);
            create_extras(w, inst);
            EDIT = child(
                w,
                "EDIT",
                "",
                0x00800000 | 0x00200000 | 0x00010000 | 4 | 0x40 | 0x1000,
                101,
                inst,
            );
            create_sections(w, inst);
            BUTTON = child(w, "BUTTON", "Print label", 0x00010000 | 0x0000000b, 102, inst);
            SendMessageW(EDIT, 0x00C5, 4000, 0);
            restore_texts();
            live_create(w, inst);
            gallery_create(w, inst);
            margin_create(w, inst);
            qr_create(w, inst);
            image_create(w, inst);
            ui_create(w, inst);
            APP_READY = true;
            SetFocus(TOP_EDIT);
            0
        }
        5 => {
            let width = (b as u32 & 0xffff) as i32;
            let height = ((b as u32 >> 16) & 0xffff) as i32;
            let left = (width * 49 / 100).max(580).min((width - 500).max(1));
            ui_layout(left, width, height);
            InvalidateRect(w, std::ptr::null(), 1);
            0
        }
        0x0f => {
            ui_paint(w);
            0
        }
        0x14 => 1,
        0x135 => {
            SetBkMode(a as H, 1);
            GetStockObject(0) as isize
        }
        0x24 => {
            let info = &mut *(b as *mut MinMaxInfo);
            info.min_track.x = 1120;
            info.min_track.y = 880;
            0
        }
        0x2b => {
            if gallery_draw(b) {
                1
            } else if ui_draw_action(b) {
                1
            } else {
                DefWindowProcW(w, m, a, b)
            }
        }
        0x138 => {
            let dc = a as H;
            SetBkMode(dc, 1);
            let h = b as H;
            if h == HINT {
                SetTextColor(dc, col_ink());
                if UI_CANVAS_BRUSH.is_null() {
                    CreateSolidBrush(col_canvas()) as isize
                } else {
                    UI_CANVAS_BRUSH as isize
                }
            } else {
                if h == UI_SETUP_HEADING || h == SPLIT_LABEL || h == UI_TEXT_HEADING || h == UI_PREVIEW_HEADING || h == TOP_LABEL || h == BODY_LABEL || h == FOOT_LABEL {
                    SetTextColor(dc, col_ink());
                } else {
                    SetTextColor(dc, col_muted());
                }
                GetStockObject(0) as isize
            }
        }
        0x111 => {
            extra_command(w, a);
            gallery_command(a);
            margin_command(a);
            image_command(w, a);
            if a & 0xffff == 121 && (a >> 16) == 0 {
                ui_printer_properties(w);
            }
            if a & 0xffff == 122 && (a >> 16) == 0 {
                ui_about(w);
            }
            if a & 0xffff == 102 && (a >> 16) == 0 {
                print_direct(w);
            }
            live_schedule(w);
            0
        }
        0x113 => {
            if a == 1 {
                KillTimer(w, 1);
                live_refresh(w);
            }
            0
        }
        0x8001 => {
            let outcome = PRINT_RESULT.lock().ok().and_then(|mut slot| slot.take());
            PRINTING.store(false, Ordering::SeqCst);
            if let Some(out) = outcome {
                match out.result {
                    Ok(()) => {
                        record_label_print_id(out.paper_id);
                        message(w, "Job submitted to the Windows print queue.");
                    }
                    Err(e) => message(w, e),
                }
            }
            0
        }
        2 => {
            live_destroy(w);
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(w, m, a, b),
    }
}
unsafe fn print_label(owner: H) {
    let n = GetWindowTextLengthW(EDIT);
    let mut buf = vec![0u16; (n.max(0) as usize) + 1];
    let got = GetWindowTextW(EDIT, buf.as_mut_ptr(), buf.len() as i32);
    buf.truncate(got.max(0) as usize);
    if String::from_utf16_lossy(&buf).trim().is_empty() {
        message(owner, "Enter label text first.");
        return;
    }
    let mut pd: PrintDlg = zeroed();
    pd.size = size_of::<PrintDlg>() as u32;
    pd.owner = owner;
    pd.flags = 0x100 | 4 | 8 | 0x40000;
    pd.from = 1;
    pd.to = 1;
    pd.min = 1;
    pd.max = 1;
    pd.copies = 1;
    let ok = PrintDlgW(&mut pd);
    let error = if ok == 0 { CommDlgExtendedError() } else { 0 };
    if ok != 0 && !pd.dc.is_null() {
        match render_label(pd.dc, &buf) {
            Ok(()) => message(owner, "Job submitted to the Windows print queue."),
            Err(e) => message(owner, e),
        }
        DeleteDC(pd.dc);
    } else if error != 0 {
        message(owner,&format!("Could not open the print dialog (error {error:#x}). Check that a printer is installed."));
    }
    if !pd.devmode.is_null() {
        GlobalFree(pd.devmode);
    }
    if !pd.devnames.is_null() {
        GlobalFree(pd.devnames);
    }
}
fn main() {
    unsafe {
        let instance = GetModuleHandleW(null_mut());
        image_gdiplus_init();
        let class = wide("MinimalDymoLabel");
        let wc = WndClass {
            style: 0,
            proc_: Some(window_proc),
            cls_extra: 0,
            wnd_extra: 0,
            instance,
            icon: LoadIconW(instance, 1 as *const u16),
            cursor: LoadCursorW(null_mut(), 32512 as *const u16),
            background: 6 as H,
            menu: null_mut(),
            class: class.as_ptr(),
        };
        if RegisterClassW(&wc) == 0 {
            message(null_mut(), "Could not register the window.");
            return;
        }
        let w = CreateWindowExW(
            0,
            class.as_ptr(),
            wide(APP_NAME).as_ptr(),
            0x02CF0000,
            0x80000000u32 as i32,
            0x80000000u32 as i32,
            1300,
            940,
            null_mut(),
            null_mut(),
            instance,
            null_mut(),
        );
        if w.is_null() {
            message(null_mut(), "Could not create the window.");
            return;
        }
        ShowWindow(w, 5);
        UpdateWindow(w);
        SetFocus(TOP_EDIT);
        let mut msg: Msg = zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            if ui_tab_from_edit(&msg) || ui_select_all_from_edit(&msg) {
                continue;
            }
            if IsDialogMessageW(w, &mut msg) == 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
}

include!("direct.rs");
include!("extras.rs");
include!("sections.rs");
include!("render.rs");
include!("qr.rs");

include!("preview.rs");

include!("live.rs");

include!("ui.rs");

include!("gallery.rs");
include!("margins.rs");
include!("qr_controls.rs");
include!("image.rs");

