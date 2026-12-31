struct Img {
    path: String,
    x: f64,
    y: f64,
    w: f64,
    ratio: f64,
    px_w: i32,
    px_h: i32,
    handle: H,
}

#[derive(Clone)]
struct ImageSpec {
    path: String,
    x: f64,
    y: f64,
    w: f64,
}

static mut IMAGES: Vec<Img> = Vec::new();
static mut IMAGE_SELECTED: i32 = -1;
static mut IMAGE_BUTTON: H = null_mut();
static mut IMAGE_CLEAR: H = null_mut();
static mut IMAGE_DRAG: i32 = 0;
static mut IMAGE_DRAG_IX: i32 = -1;
static mut IMAGE_DRAG_OX: f64 = 0.0;
static mut IMAGE_DRAG_OY: f64 = 0.0;
static mut GDIPLUS_TOKEN: usize = 0;
static mut GDIPLUS_OK: bool = false;

#[repr(C)]
struct GdiplusStartupInput {
    version: u32,
    callback: *const c_void,
    suppress_bg: i32,
    suppress_codecs: i32,
}

#[repr(C)]
struct OpenFileName {
    struct_size: u32,
    owner: H,
    instance: H,
    filter: *const u16,
    custom_filter: *mut u16,
    max_custom_filter: u32,
    filter_index: u32,
    file: *mut u16,
    max_file: u32,
    file_title: *mut u16,
    max_file_title: u32,
    initial_dir: *const u16,
    title: *const u16,
    flags: u32,
    file_offset: u16,
    file_extension: u16,
    default_ext: *const u16,
    cust_data: isize,
    hook: usize,
    template_name: *const u16,
    reserved: *mut c_void,
    reserved2: u32,
    flags_ex: u32,
}

#[link(name = "gdiplus")]
extern "system" {
    fn GdiplusStartup(token: *mut usize, input: *const GdiplusStartupInput, output: *mut c_void) -> i32;
    fn GdipCreateBitmapFromFile(path: *const u16, image: *mut H) -> i32;
    fn GdipGetImageWidth(image: H, width: *mut u32) -> i32;
    fn GdipGetImageHeight(image: H, height: *mut u32) -> i32;
    fn GdipCreateFromHDC(dc: H, graphics: *mut H) -> i32;
    fn GdipDrawImageRectI(graphics: H, image: H, x: i32, y: i32, w: i32, h: i32) -> i32;
    fn GdipCreateHBITMAPFromBitmap(image: H, hbm: *mut H, background: u32) -> i32;
    fn GdipDeleteGraphics(graphics: H) -> i32;
    fn GdipDisposeImage(image: H) -> i32;
}

#[link(name = "comdlg32")]
extern "system" {
    fn GetOpenFileNameW(ofn: *mut OpenFileName) -> i32;
}

#[link(name = "user32")]
extern "system" {
    fn SetCapture(w: H) -> H;
    fn ReleaseCapture() -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    fn SaveDC(dc: H) -> i32;
    fn RestoreDC(dc: H, saved: i32) -> i32;
    fn CreateCompatibleDC(dc: H) -> H;
    fn StretchBlt(dc: H, x: i32, y: i32, w: i32, h: i32, src: H, sx: i32, sy: i32, sw: i32, sh: i32, rop: u32) -> i32;
    fn SetStretchBltMode(dc: H, mode: i32) -> i32;
}

unsafe fn image_gdiplus_init() {
    if GDIPLUS_OK {
        return;
    }
    let input = GdiplusStartupInput {
        version: 1,
        callback: null_mut(),
        suppress_bg: 0,
        suppress_codecs: 0,
    };
    let mut token: usize = 0;
    if GdiplusStartup(&mut token, &input, null_mut()) == 0 {
        GDIPLUS_TOKEN = token;
        GDIPLUS_OK = true;
    }
}

fn image_config_path() -> Option<std::path::PathBuf> {
    settings_path().map(|p| p.with_file_name("image.txt"))
}

unsafe fn image_has() -> bool {
    !IMAGES.is_empty()
}

unsafe fn image_selected() -> i32 {
    if IMAGE_SELECTED >= 0 && (IMAGE_SELECTED as usize) < IMAGES.len() {
        IMAGE_SELECTED
    } else {
        -1
    }
}

unsafe fn image_dispose_all() {
    for img in IMAGES.iter_mut() {
        if !img.handle.is_null() {
            GdipDisposeImage(img.handle);
            img.handle = null_mut();
        }
    }
    IMAGES.clear();
}

unsafe fn image_load_handle(path: &str) -> Option<(H, i32, i32, f64)> {
    image_gdiplus_init();
    if !GDIPLUS_OK {
        return None;
    }
    let wp = wide(path);
    let mut img: H = null_mut();
    if GdipCreateBitmapFromFile(wp.as_ptr(), &mut img) != 0 || img.is_null() {
        return None;
    }
    let mut w = 0u32;
    let mut h = 0u32;
    GdipGetImageWidth(img, &mut w);
    GdipGetImageHeight(img, &mut h);
    if w == 0 || h == 0 {
        GdipDisposeImage(img);
        return None;
    }
    Some((img, w as i32, h as i32, h as f64 / w as f64))
}

unsafe fn image_push(path: String, x: f64, y: f64, w: f64) -> bool {
    let Some((handle, px_w, px_h, ratio)) = image_load_handle(&path) else {
        return false;
    };
    IMAGES.push(Img {
        path,
        x: x.clamp(0.0, 1.0),
        y: y.clamp(0.0, 1.0),
        w: w.clamp(0.02, 1.0),
        ratio,
        px_w,
        px_h,
        handle,
    });
    true
}

unsafe fn image_save() {
    if let Some(p) = image_config_path() {
        let _ = p.parent().map(std::fs::create_dir_all);
        let mut s = format!("{}\n", IMAGES.len());
        for img in IMAGES.iter() {
            s.push_str(&format!("{}\n{}\n{}\n{}\n", img.path, img.x, img.y, img.w));
        }
        let _ = std::fs::write(p, s);
    }
}

unsafe fn image_update_buttons() {
    if !IMAGE_BUTTON.is_null() {
        SetWindowTextW(IMAGE_BUTTON, wide("Add image...").as_ptr());
    }
    if !IMAGE_CLEAR.is_null() {
        EnableWindow(IMAGE_CLEAR, if image_has() { 1 } else { 0 });
        SetWindowTextW(IMAGE_CLEAR, wide("Remove image").as_ptr());
    }
}

unsafe fn image_load_saved() {
    image_dispose_all();
    let text = image_config_path().and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
    let lines: Vec<&str> = text.lines().collect();
    if lines.is_empty() {
        return;
    }
    if let Ok(count) = lines[0].trim().parse::<usize>() {
        let mut i = 1usize;
        for _ in 0..count {
            if i + 3 >= lines.len() {
                break;
            }
            let path = lines[i].trim().to_string();
            let x = lines[i + 1].trim().parse::<f64>().unwrap_or(0.0);
            let y = lines[i + 2].trim().parse::<f64>().unwrap_or(0.0);
            let w = lines[i + 3].trim().parse::<f64>().unwrap_or(0.35);
            i += 4;
            if !path.is_empty() {
                image_push(path, x, y, w);
            }
        }
    } else if lines.len() >= 4 {
        let path = lines[0].trim().to_string();
        let x = lines[1].trim().parse::<f64>().unwrap_or(0.0);
        let y = lines[2].trim().parse::<f64>().unwrap_or(0.0);
        let w = lines[3].trim().parse::<f64>().unwrap_or(0.35);
        if !path.is_empty() {
            image_push(path, x, y, w);
        }
    }
}

unsafe fn image_remove_at(idx: usize) {
    if idx < IMAGES.len() {
        let img = IMAGES.remove(idx);
        if !img.handle.is_null() {
            GdipDisposeImage(img.handle);
        }
        if IMAGE_SELECTED as usize == idx {
            IMAGE_SELECTED = -1;
        } else if IMAGE_SELECTED as usize > idx && IMAGE_SELECTED >= 0 {
            IMAGE_SELECTED -= 1;
        }
    }
}

unsafe fn image_create(w: H, inst: H) {
    image_gdiplus_init();
    IMAGE_BUTTON = child(w, "BUTTON", "Add image...", 0x00010000, 310, inst);
    IMAGE_CLEAR = child(w, "BUTTON", "Remove image", 0x00010000, 311, inst);
    image_load_saved();
    image_update_buttons();
}

fn image_ext_ok(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.ends_with(".png") || lower.ends_with(".jpg") || lower.ends_with(".jpeg") || lower.ends_with(".gif")
}

fn wide_parts(parts: &[&str]) -> Vec<u16> {
    let mut v = Vec::new();
    for p in parts {
        v.extend(p.encode_utf16());
        v.push(0);
    }
    v.push(0);
    v
}

unsafe fn image_choose(owner: H) {
    if !GDIPLUS_OK {
        message(owner, "Image support is unavailable.");
        return;
    }
    let filter = wide_parts(&[
        "Images (*.png;*.jpg;*.jpeg;*.gif)",
        "*.png;*.jpg;*.jpeg;*.gif",
        "All files (*.*)",
        "*.*",
    ]);
    let title = wide("Choose image");
    let default_ext = wide("png");
    let mut file = vec![0u16; 1024];
    let mut ofn: OpenFileName = zeroed();
    ofn.struct_size = size_of::<OpenFileName>() as u32;
    ofn.owner = owner;
    ofn.filter = filter.as_ptr();
    ofn.filter_index = 1;
    ofn.file = file.as_mut_ptr();
    ofn.max_file = file.len() as u32;
    ofn.title = title.as_ptr();
    ofn.default_ext = default_ext.as_ptr();
    ofn.flags = 0x00001000 | 0x00000800 | 0x00000008 | 0x00080000;
    if GetOpenFileNameW(&mut ofn) == 0 {
        return;
    }
    let end = file.iter().position(|&c| c == 0).unwrap_or(file.len());
    let path = String::from_utf16_lossy(&file[..end]);
    if !image_ext_ok(&path) {
        message(owner, "Choose a PNG, JPG, or GIF image.");
        return;
    }
    let Some((handle, px_w, px_h, ratio)) = image_load_handle(&path) else {
        message(owner, "Could not load the selected image.");
        return;
    };
    let aspect = if PREVIEW_ASPECT > 0.01 { PREVIEW_ASPECT } else { 1.0 };
    let mut w = 0.35f64;
    let mut hfrac = w * ratio * aspect;
    if hfrac > 0.8 {
        w = (0.8 / (ratio * aspect).max(0.01)).clamp(0.05, 1.0);
        hfrac = w * ratio * aspect;
    }
    if hfrac > 0.95 {
        w = (0.95 / (ratio * aspect).max(0.01)).clamp(0.05, 1.0);
        hfrac = w * ratio * aspect;
    }
    let x = ((1.0 - w) * 0.5).clamp(0.0, 1.0);
    let y = ((1.0 - hfrac) * 0.5).clamp(0.0, 1.0);
    IMAGES.push(Img { path, x, y, w, ratio, px_w, px_h, handle });
    IMAGE_SELECTED = (IMAGES.len() as i32) - 1;
    image_save();
    image_update_buttons();
    if !LIVE_HWND.is_null() {
        InvalidateRect(LIVE_HWND, null(), 1);
    }
}

unsafe fn image_clear() {
    if IMAGES.is_empty() {
        return;
    }
    let idx = if image_selected() >= 0 {
        image_selected() as usize
    } else {
        IMAGES.len() - 1
    };
    image_remove_at(idx);
    image_save();
    image_update_buttons();
    if !LIVE_HWND.is_null() {
        InvalidateRect(LIVE_HWND, null(), 1);
    }
}

unsafe fn image_command(owner: H, a: usize) {
    let id = a & 0xffff;
    if (a >> 16) == 0 {
        if id == 310 {
            image_choose(owner);
        } else if id == 311 {
            image_clear();
        }
    }
}

unsafe fn image_live_rect(page: &Rect, img: &Img) -> (f64, f64, f64, f64) {
    let pw = (page.right - page.left) as f64;
    let ph = (page.bottom - page.top) as f64;
    let dw = (pw * img.w).round().max(1.0);
    let dh = (dw * img.ratio).round().max(1.0);
    let dx = page.left as f64 + (pw * img.x).round();
    let dy = page.top as f64 + (ph * img.y).round();
    (dx, dy, dw, dh)
}

unsafe fn image_draw_live(dc: H, page: &Rect) -> bool {
    if IMAGES.is_empty() {
        return false;
    }
    let mut g: H = null_mut();
    if GdipCreateFromHDC(dc, &mut g) != 0 || g.is_null() {
        return false;
    }
    let saved = SaveDC(dc);
    IntersectClipRect(dc, page.left, page.top, page.right, page.bottom);
    for img in IMAGES.iter() {
        if img.handle.is_null() {
            continue;
        }
        let (dx, dy, dw, dh) = image_live_rect(page, img);
        GdipDrawImageRectI(g, img.handle, dx as i32, dy as i32, dw as i32, dh as i32);
    }
    GdipDeleteGraphics(g);
    if saved != 0 {
        RestoreDC(dc, saved);
    }
    let sel = image_selected();
    if sel >= 0 {
        let (dx, dy, dw, dh) = image_live_rect(page, &IMAGES[sel as usize]);
        let r = Rect {
            left: dx as i32,
            top: dy as i32,
            right: (dx + dw) as i32,
            bottom: (dy + dh) as i32,
        };
        let pen = CreatePen(0, 2, col_accent());
        let oldp = SelectObject(dc, pen);
        let oldb = SelectObject(dc, GetStockObject(5));
        Rectangle(dc, r.left, r.top, r.right, r.bottom);
        SelectObject(dc, oldb);
        SelectObject(dc, oldp);
        DeleteObject(pen);
        let hx = r.right;
        let hy = r.bottom;
        let hb = CreateSolidBrush(0x00FFFFFF);
        let hr = Rect { left: hx - 10, top: hy - 10, right: hx + 2, bottom: hy + 2 };
        FillRect(dc, &hr, hb);
        DeleteObject(hb);
        let pen2 = CreatePen(0, 2, col_accent());
        let oldp2 = SelectObject(dc, pen2);
        let oldb2 = SelectObject(dc, GetStockObject(5));
        Rectangle(dc, hr.left, hr.top, hr.right, hr.bottom);
        SelectObject(dc, oldb2);
        SelectObject(dc, oldp2);
        DeleteObject(pen2);
    }
    true
}

unsafe fn image_mouse_down(w: H, x: i32, y: i32) -> bool {
    if IMAGES.is_empty() {
        return false;
    }
    let page = live_page_rect(w);
    let sel = image_selected();
    if sel >= 0 {
        let (_, _, dw, dh) = image_live_rect(&page, &IMAGES[sel as usize]);
        let (dx, dy, _, _) = image_live_rect(&page, &IMAGES[sel as usize]);
        let rx = dx + dw;
        let ry = dy + dh;
        if x >= (rx - 18.0) as i32 && x <= rx as i32 + 6 && y >= (ry - 18.0) as i32 && y <= ry as i32 + 6 {
            IMAGE_DRAG = 2;
            IMAGE_DRAG_IX = sel;
            SetCapture(w);
            return true;
        }
    }
    for i in (0..IMAGES.len()).rev() {
        let (dx, dy, dw, dh) = image_live_rect(&page, &IMAGES[i]);
        if x as f64 >= dx && x as f64 <= dx + dw && y as f64 >= dy && y as f64 <= dy + dh {
            IMAGE_SELECTED = i as i32;
            IMAGE_DRAG = 1;
            IMAGE_DRAG_IX = i as i32;
            IMAGE_DRAG_OX = x as f64 - dx;
            IMAGE_DRAG_OY = y as f64 - dy;
            SetCapture(w);
            InvalidateRect(w, null(), 1);
            return true;
        }
    }
    if IMAGE_SELECTED != -1 {
        IMAGE_SELECTED = -1;
        InvalidateRect(w, null(), 1);
        return true;
    }
    false
}

unsafe fn image_mouse_move(w: H, x: i32, y: i32) -> bool {
    if IMAGE_DRAG == 0 || IMAGE_DRAG_IX < 0 || (IMAGE_DRAG_IX as usize) >= IMAGES.len() {
        return false;
    }
    let page = live_page_rect(w);
    let pw = (page.right - page.left).max(1) as f64;
    let ph = (page.bottom - page.top).max(1) as f64;
    let aspect = if PREVIEW_ASPECT > 0.01 { PREVIEW_ASPECT } else { pw / ph };
    let ix = IMAGE_DRAG_IX as usize;
    if IMAGE_DRAG == 1 {
        let img = &mut IMAGES[ix];
        let nx = ((x as f64 - IMAGE_DRAG_OX - page.left as f64) / pw).clamp(0.0, 1.0);
        let hfrac = img.w * img.ratio * aspect;
        let ny = ((y as f64 - IMAGE_DRAG_OY - page.top as f64) / ph).clamp(0.0, (1.0 - hfrac).max(0.0));
        img.x = nx.min((1.0 - img.w).max(0.0));
        img.y = ny;
    } else if IMAGE_DRAG == 2 {
        let img = &mut IMAGES[ix];
        let (dx, _, _, _) = image_live_rect(&page, img);
        let min_px = 24.0;
        let wanted = ((x as f64 - dx) / pw).max(min_px / pw);
        let hratio = (img.ratio * aspect).max(0.01);
        let max_w = (1.0 - img.x).min((1.0 - img.y) / hratio);
        img.w = wanted.clamp(0.02, max_w.max(0.02));
    }
    InvalidateRect(w, null(), 1);
    true
}

unsafe fn image_mouse_up(w: H) {
    if IMAGE_DRAG != 0 {
        IMAGE_DRAG = 0;
        ReleaseCapture();
        image_save();
        InvalidateRect(w, null(), 1);
    }
}

unsafe fn image_specs() -> Vec<ImageSpec> {
    let mut out = Vec::new();
    for img in IMAGES.iter() {
        out.push(ImageSpec {
            path: img.path.clone(),
            x: img.x,
            y: img.y,
            w: img.w,
        });
    }
    out
}

unsafe fn image_draw_print(dc: H, path: &str, x: f64, y: f64, w: f64, width: i32, height: i32) -> bool {
    image_gdiplus_init();
    if !GDIPLUS_OK || path.is_empty() {
        return false;
    }
    let wp = wide(path);
    let mut img: H = null_mut();
    if GdipCreateBitmapFromFile(wp.as_ptr(), &mut img) != 0 || img.is_null() {
        return false;
    }
    let mut iw = 0u32;
    let mut ih = 0u32;
    GdipGetImageWidth(img, &mut iw);
    GdipGetImageHeight(img, &mut ih);
    if iw == 0 || ih == 0 {
        GdipDisposeImage(img);
        return false;
    }
    let dw = ((width as f64 * w).round() as i32).max(1);
    let dh = ((dw as f64 * ih as f64 / iw as f64).round() as i32).max(1);
    let dx = (width as f64 * x).round() as i32;
    let dy = (height as f64 * y).round() as i32;
    let mut hbm: H = null_mut();
    if GdipCreateHBITMAPFromBitmap(img, &mut hbm, 0xFFFFFFFF) != 0 || hbm.is_null() {
        GdipDisposeImage(img);
        return false;
    }
    let mdc = CreateCompatibleDC(null_mut());
    if mdc.is_null() {
        DeleteObject(hbm);
        GdipDisposeImage(img);
        return false;
    }
    let old = SelectObject(mdc, hbm);
    SetStretchBltMode(dc, 4);
    let ok = StretchBlt(
        dc,
        dx,
        dy,
        dw,
        dh,
        mdc,
        0,
        0,
        iw as i32,
        ih as i32,
        0x00CC0020,
    ) != 0;
    SelectObject(mdc, old);
    DeleteDC(mdc);
    DeleteObject(hbm);
    GdipDisposeImage(img);
    ok
}
