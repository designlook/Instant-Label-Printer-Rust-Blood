static mut UI_FONT: H = null_mut();
static mut UI_SECTION_FONT: H = null_mut();
static mut UI_ROW_FONT: H = null_mut();
static mut UI_PRIMARY_FONT: H = null_mut();
static mut UI_LINK_FONT: H = null_mut();
static mut UI_HEADING_FONT: H = null_mut();
static mut UI_CANVAS_BRUSH: H = null_mut();
static mut UI_SETUP_HEADING: H = null_mut();
static mut UI_TEMPLATE_LABEL: H = null_mut();
static mut UI_TEXT_HEADING: H = null_mut();
static mut UI_PREVIEW_HEADING: H = null_mut();
static mut UI_SETTINGS: H = null_mut();
static mut UI_ABOUT: H = null_mut();
static mut UI_MAIN: H = null_mut();
static mut UI_LEFT: i32 = 0;
static mut UI_WIDTH: i32 = 0;
static mut UI_HEIGHT: i32 = 0;
#[link(name = "user32")]
extern "system" {
    fn SetWindowPos(w: H, after: H, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
}
unsafe fn ui_font() -> H {
    if UI_FONT.is_null() {
        UI_FONT = CreateFontW(
            -14,
            0,
            0,
            0,
            400,
            0,
            0,
            0,
            1,
            0,
            0,
            5,
            0,
            wide("Segoe UI").as_ptr(),
        );
    }
    if UI_FONT.is_null() {
        GetStockObject(17)
    } else {
        UI_FONT
    }
}
unsafe fn ui_link_font() -> H {
    if UI_LINK_FONT.is_null() {
        UI_LINK_FONT = CreateFontW(
            -14,
            0,
            0,
            0,
            400,
            0,
            1,
            0,
            1,
            0,
            0,
            5,
            0,
            wide("Segoe UI").as_ptr(),
        );
    }
    if UI_LINK_FONT.is_null() {
        ui_font()
    } else {
        UI_LINK_FONT
    }
}
unsafe fn ui_create(w: H, inst: H) {
    UI_MAIN = w;
    UI_CANVAS_BRUSH = CreateSolidBrush(col_canvas());
    UI_HEADING_FONT = CreateFontW(
        -22,
        0,
        0,
        0,
        600,
        0,
        0,
        0,
        1,
        0,
        0,
        5,
        0,
        wide("Segoe UI").as_ptr(),
    );
    UI_SECTION_FONT = CreateFontW(
        -16,
        0,
        0,
        0,
        600,
        0,
        0,
        0,
        1,
        0,
        0,
        5,
        0,
        wide("Segoe UI").as_ptr(),
    );
    UI_ROW_FONT = CreateFontW(
        -14,
        0,
        0,
        0,
        600,
        0,
        0,
        0,
        1,
        0,
        0,
        5,
        0,
        wide("Segoe UI").as_ptr(),
    );
    UI_PRIMARY_FONT = CreateFontW(
        -15,
        0,
        0,
        0,
        600,
        0,
        0,
        0,
        1,
        0,
        0,
        5,
        0,
        wide("Segoe UI").as_ptr(),
    );
    UI_SETUP_HEADING = child(w, "STATIC", "Label setup", 0, 0, inst);
    UI_TEMPLATE_LABEL = child(w, "STATIC", "Template", 0, 0, inst);
    UI_TEXT_HEADING = child(w, "STATIC", "Label text", 0, 0, inst);
    UI_PREVIEW_HEADING = child(w, "STATIC", "Live preview", 0, 0, inst);
    SetWindowTextW(HINT, wide("Instant Label Printer").as_ptr());
    let heading = if UI_HEADING_FONT.is_null() {
        ui_font()
    } else {
        UI_HEADING_FONT
    };
    SendMessageW(HINT, 0x30, heading as usize, 1);
    let section_font = if UI_SECTION_FONT.is_null() {
        ui_font()
    } else {
        UI_SECTION_FONT
    };
    for h in [UI_SETUP_HEADING, UI_TEXT_HEADING, UI_PREVIEW_HEADING, SPLIT_LABEL] {
        SendMessageW(h, 0x30, section_font as usize, 1);
    }
    let row_font = if UI_ROW_FONT.is_null() {
        ui_font()
    } else {
        UI_ROW_FONT
    };
    for h in [TOP_LABEL, BODY_LABEL, FOOT_LABEL] {
        if !h.is_null() {
            SendMessageW(h, 0x30, row_font as usize, 1);
        }
    }
    SetWindowTextW(SPLIT_LABEL, wide("Template and page").as_ptr());
    SetWindowTextW(BORDER_BOX, wide("Border").as_ptr());
    SetWindowTextW(BUTTON, wide("Print label").as_ptr());
    UI_SETTINGS = child(
        w,
        "BUTTON",
        "⚙ Printer",
        0x00010000,
        121,
        inst,
    );
    UI_ABOUT = child(w, "BUTTON", "About", 0x00010000, 122, inst);
    let order = [
        UI_SETTINGS,
        UI_ABOUT,
        PRINTER_BOX,
        SIZE_BOX,
        ORIENT_BOX,
        ALIGN_BOX,
        DATE_BOX,
        GAL[0],
        GAL[1],
        GAL[2],
        GAL[3],
        GAL[4],
        GAL[5],
        GAL[6],
        GAL[7],
        GAL[8],
        BORDER_BOX,
        PAD_EDIT,
        WIDTH_EDIT,
        MARGIN_EDIT[0],
        MARGIN_EDIT[1],
        MARGIN_EDIT[2],
        MARGIN_EDIT[3],
        V_OFFSET_EDIT,
        TOP_EDIT,
        QR_CHECK[0],
        VBOX[0],
        SEC_BUTTON[0],
        FONT_MINUS[0],
        FONT_PLUS[0],
        EDIT,
        QR_CHECK[1],
        VBOX[1],
        SEC_BUTTON[1],
        FONT_MINUS[1],
        FONT_PLUS[1],
        FOOT_EDIT,
        QR_CHECK[2],
        VBOX[2],
        SEC_BUTTON[2],
        FONT_MINUS[2],
        FONT_PLUS[2],
        BUTTON,
    ];
    let mut after: H = null_mut();
    for h in order {
        SetWindowPos(h, after, 0, 0, 0, 0, 0x13);
        after = h;
    }
    for h in [EDIT, TOP_EDIT, FOOT_EDIT] {
        SendMessageW(h, 0x00D3, 3, 0x00080008);
    }
    for h in [PAD_EDIT, WIDTH_EDIT, V_OFFSET_EDIT, MARGIN_EDIT[0], MARGIN_EDIT[1], MARGIN_EDIT[2], MARGIN_EDIT[3]] {
        SendMessageW(h, 0x00D3, 3, 0x00010001);
    }
}
fn tc(r: u8, g: u8, b: u8) -> u32 {
    r as u32 | ((g as u32) << 8) | ((b as u32) << 16)
}
fn col_ink() -> u32 { tc(24, 24, 27) }
fn col_canvas() -> u32 { tc(244, 245, 247) }
fn col_border() -> u32 { tc(220, 225, 232) }
fn col_accent() -> u32 { tc(31, 111, 97) }
fn col_accent_dark() -> u32 { tc(24, 86, 75) }
fn col_accent_soft() -> u32 { tc(232, 243, 239) }
fn col_muted() -> u32 { tc(107, 114, 128) }
fn col_live_bg() -> u32 { tc(238, 242, 246) }
fn col_shadow() -> u32 { tc(214, 220, 228) }
fn col_divider() -> u32 { tc(232, 236, 241) }
fn col_tile_border() -> u32 { tc(217, 222, 229) }
fn col_tile_ink() -> u32 { tc(124, 133, 146) }
fn col_tile_dash() -> u32 { tc(170, 178, 190) }
const UI_DIV_Y: i32 = 458;
#[link(name = "gdi32")]
extern "system" {
    fn CreateSolidBrush(color: u32) -> H;
    fn RoundRect(dc: H, left: i32, top: i32, right: i32, bottom: i32, w: i32, h: i32) -> i32;
}
unsafe fn ui_layout(left: i32, width: i32, height: i32) {
    UI_LEFT = left;
    UI_WIDTH = width;
    UI_HEIGHT = height;
    let lx = 20;
    let lr = (left - 14).max(lx + 320);
    let cw = (lr - lx).max(320);
    let rx = (left + 8).min(width - 280);
    let rr = (width - 20).max(rx + 240);
    let rw = (rr - rx).max(240);

    MoveWindow(HINT, 28, 13, (width / 2).max(300), 36, 1);
    MoveWindow(UI_ABOUT, (width - 92).max(28), 15, 72, 32, 1);

    let pad = 16;
    let cx = lx + pad;
    let cw_in = (cw - 2 * pad).max(200);
    MoveWindow(UI_SETUP_HEADING, cx, 80, 200, 24, 1);

    let gap = 14;
    let col_w = ((cw_in - gap) / 2).max(100);
    MoveWindow(UI_SETTINGS, cx + cw_in - 92, 77, 92, 28, 1);
    MoveWindow(PRINTER_LABEL, cx, 116, col_w, 20, 1);
    MoveWindow(PRINTER_BOX, cx, 134, col_w, 200, 1);
    let sz_x = cx + col_w + gap;
    MoveWindow(SIZE_LABEL, sz_x, 116, (col_w - 86).max(60), 20, 1);
    MoveWindow(SORT_BUTTON, sz_x + col_w - 82, 112, 82, 25, 1);
    MoveWindow(SIZE_BOX, sz_x, 136, col_w, 220, 1);

    let gap3 = 12;
    let col3 = ((cw_in - 2 * gap3) / 3).max(80);
    let ox = cx;
    let ax = cx + col3 + gap3;
    let dx = cx + 2 * (col3 + gap3);
    MoveWindow(ORIENT_LABEL, ox, 180, col3, 20, 1);
    MoveWindow(ORIENT_BOX, ox, 198, col3, 180, 1);
    MoveWindow(ALIGN_LABEL, ax, 180, col3, 20, 1);
    MoveWindow(ALIGN_BOX, ax, 198, col3, 160, 1);
    MoveWindow(DATE_LABEL, dx, 180, col3, 20, 1);
    MoveWindow(DATE_BOX, dx, 198, col3, 170, 1);

    MoveWindow(UI_TEMPLATE_LABEL, cx, 248, 160, 20, 1);
    let tile_gap = 8;
    let tile_w = ((cw_in - 4 * tile_gap) / 5).max(30);
    let tile_h = 44;
    for i in 0..9 {
        MoveWindow(
            GAL[i],
            cx + (i % 5) as i32 * (tile_w + tile_gap),
            272 + (i / 5) as i32 * (tile_h + 8),
            tile_w,
            tile_h,
            1,
        );
    }

    let brx = rx + 16;
    let brw = (rw - 32).max(200);
    MoveWindow(SPLIT_LABEL, brx, 80, 220, 24, 1);
    MoveWindow(BORDER_BOX, brx, 116, 96, 26, 1);
    let pad_x = brx + 108;
    MoveWindow(PAD_LABEL, pad_x, 118, 92, 20, 1);
    MoveWindow(PAD_EDIT, pad_x + 94, 112, 72, 30, 1);
    let wd_x = pad_x + 94 + 72 + 18;
    MoveWindow(WIDTH_LABEL, wd_x, 118, 80, 20, 1);
    MoveWindow(WIDTH_EDIT, wd_x + 82, 112, 68, 30, 1);

    MoveWindow(MARGIN_LABEL, brx, 160, brw, 20, 1);
    let m_gap = 6;
    let m_col_w = ((brw - 4 * m_gap) / 5).max(60);
    let m_names = [
        MARGIN_NAME[0],
        MARGIN_NAME[1],
        MARGIN_NAME[2],
        MARGIN_NAME[3],
        V_OFFSET_LABEL,
    ];
    let m_edits = [
        MARGIN_EDIT[0],
        MARGIN_EDIT[1],
        MARGIN_EDIT[2],
        MARGIN_EDIT[3],
        V_OFFSET_EDIT,
    ];
    for i in 0..5 {
        let x = brx + i as i32 * (m_col_w + m_gap);
        MoveWindow(m_names[i], x, 188, 48, 20, 1);
        MoveWindow(m_edits[i], x + 50, 184, (m_col_w - 52).max(28), 30, 1);
    }

    MoveWindow(UI_TEXT_HEADING, lx + 16, 414, 220, 24, 1);
    let uses = template_uses(cb_sel(SPLIT_BOX));
    let sec_gap = 10;
    let sec_top = 442;
    let sec_bottom = (height - 34).max(sec_top + 150);
    let (ys, rh): ([i32; 3], i32) = match cb_sel(SPLIT_BOX) {
        5 => ([0, sec_top, 0], (sec_bottom - sec_top).max(90)),
        6..=8 => {
            let rh = ((sec_bottom - sec_top - sec_gap) / 2).max(80);
            ([sec_top, 0, sec_top + rh + sec_gap], rh)
        }
        _ => {
            let rh = ((sec_bottom - sec_top - 2 * sec_gap) / 3).max(80);
            (
                [sec_top, sec_top + rh + sec_gap, sec_top + 2 * (rh + sec_gap)],
                rh,
            )
        }
    };
    let rows = [
        (
            TOP_LABEL,
            QR_CHECK[0],
            VLABEL[0],
            VBOX[0],
            SEC_BUTTON[0],
            FONT_MINUS[0],
            FONT_PLUS[0],
            TOP_EDIT,
        ),
        (
            BODY_LABEL,
            QR_CHECK[1],
            VLABEL[1],
            VBOX[1],
            SEC_BUTTON[1],
            FONT_MINUS[1],
            FONT_PLUS[1],
            EDIT,
        ),
        (
            FOOT_LABEL,
            QR_CHECK[2],
            VLABEL[2],
            VBOX[2],
            SEC_BUTTON[2],
            FONT_MINUS[2],
            FONT_PLUS[2],
            FOOT_EDIT,
        ),
    ];
    let sx = lx + 16;
    let sw = (cw - 32).max(200);
    let sec_right = lx + cw - 16;
    for (i, (label, qr, vlab, vbox, sec, minus, plus, edit)) in rows.iter().enumerate() {
        let show = if uses[i] { 5 } else { 0 };
        for h in [*label, *qr, *vlab, *vbox, *sec, *minus, *plus, *edit] {
            if !h.is_null() {
                ShowWindow(h, show);
            }
        }
        if !uses[i] {
            continue;
        }
        let y = ys[i];
        MoveWindow(*label, sx, y, 48, 26, 1);
        MoveWindow(*qr, sx + 50, y - 1, 76, 28, 1);
        MoveWindow(*vlab, sx + 130, y, 50, 26, 1);
        MoveWindow(*vbox, sx + 184, y - 2, 66, 140, 1);
        let btn_w = 27;
        let plus_x = sec_right - btn_w;
        let minus_x = plus_x - 6 - btn_w;
        let sec_x = sx + 258;
        MoveWindow(*sec, sec_x, y - 1, (minus_x - 8 - sec_x).max(80), 28, 1);
        MoveWindow(*minus, minus_x, y - 1, btn_w, 28, 1);
        MoveWindow(*plus, plus_x, y - 1, btn_w, 28, 1);
        MoveWindow(*edit, sx, y + 31, sw, (rh - 36).max(36), 1);
    }

    let px = rx + 16;
    let pw = (rw - 32).max(120);
    MoveWindow(UI_PREVIEW_HEADING, px, 268, 260, 26, 1);
    MoveWindow(IMAGE_BUTTON, rr - 16 - 104, 266, 104, 26, 1);
    MoveWindow(IMAGE_CLEAR, rr - 16 - 104 - 6 - 104, 266, 104, 26, 1);
    let btn_y = (height - 18 - 48).max(296);
    if !LIVE_HWND.is_null() {
        let live_y = 308;
        let live_bottom = (btn_y - 10).max(live_y + 80);
        MoveWindow(LIVE_HWND, px, live_y, pw, (live_bottom - live_y).max(60), 1);
    }
    MoveWindow(BUTTON, px, btn_y, 154, 38, 1);
}
unsafe fn ui_cleanup() {
    if !UI_FONT.is_null() {
        DeleteObject(UI_FONT);
    }
    if !UI_SECTION_FONT.is_null() {
        DeleteObject(UI_SECTION_FONT);
    }
    if !UI_ROW_FONT.is_null() {
        DeleteObject(UI_ROW_FONT);
    }
    if !UI_PRIMARY_FONT.is_null() {
        DeleteObject(UI_PRIMARY_FONT);
    }
    if !UI_HEADING_FONT.is_null() {
        DeleteObject(UI_HEADING_FONT);
    }
    if !UI_CANVAS_BRUSH.is_null() {
        DeleteObject(UI_CANVAS_BRUSH);
    }
}
unsafe fn ui_paint(w: H) {
    let mut ps: PaintInfo = zeroed();
    let dc = BeginPaint(w, &mut ps);
    if dc.is_null() {
        return;
    }
    let mut c = Rect { left: 0, top: 0, right: 0, bottom: 0 };
    GetClientRect(w, &mut c);
    let bg = CreateSolidBrush(col_canvas());
    FillRect(dc, &c, bg);
    DeleteObject(bg);
    if UI_WIDTH > 0 && UI_LEFT > 0 && UI_HEIGHT > 0 {
        let pen = CreatePen(0, 1, col_border());
        let old_pen = SelectObject(dc, pen);
        let white = CreateSolidBrush(0x00FFFFFF);
        let old_brush = SelectObject(dc, white);
        let lx = 20;
        let lr = UI_LEFT - 14;
        let rx = UI_LEFT + 8;
        let rr = UI_WIDTH - 20;
        let mut card = |left: i32, right: i32, top: i32, bottom: i32| {
            RoundRect(dc, left, top, right, bottom, 12, 12);
        };
        card(lx, lr, 64, 384);
        card(lx, lr, 396, UI_HEIGHT - 18);
        card(rx, rr, 64, 240);
        card(rx, rr, 252, UI_HEIGHT - 18);
        SelectObject(dc, old_brush);
        SelectObject(dc, old_pen);
        DeleteObject(white);
        DeleteObject(pen);
        let old_font = SelectObject(dc, ui_font());
        SetBkMode(dc, 1);
        SetTextColor(dc, col_muted());
        let note = wide("Preview updates as you edit");
        let btn_y = (UI_HEIGHT - 18 - 48).max(296);
        let mut nr = Rect {
            left: rx + 16 + 170,
            top: btn_y + 8,
            right: UI_WIDTH - 32,
            bottom: btn_y + 32,
        };
        DrawTextW(dc, note.as_ptr(), (note.len() - 1) as i32, &mut nr, 0x04 | 0x20);
        SelectObject(dc, old_font);
    }
    EndPaint(w, &ps);
}
unsafe fn ui_draw_action(b: isize) -> bool {
    if b == 0 {
        return false;
    }
    let d = &*(b as *const GalleryDraw);
    if d.id != 102 {
        return false;
    }
    let dc = d.dc;
    let r = &d.rect;
    FillRect(dc, r, GetStockObject(0));
    let pressed = d.state & 0x0001 != 0;
    let disabled = d.state & 0x0004 != 0;
    let fill = if disabled {
        tc(178, 193, 188)
    } else if pressed {
        col_accent_dark()
    } else {
        col_accent()
    };
    let brush = CreateSolidBrush(fill);
    let old_brush = SelectObject(dc, brush);
    let pen = CreatePen(0, 1, fill);
    let old_pen = SelectObject(dc, pen);
    RoundRect(dc, r.left + 1, r.top + 1, r.right - 1, r.bottom - 1, 9, 9);
    SelectObject(dc, old_pen);
    DeleteObject(pen);
    SelectObject(dc, old_brush);
    DeleteObject(brush);
    let font = if UI_PRIMARY_FONT.is_null() {
        ui_font()
    } else {
        UI_PRIMARY_FONT
    };
    let old_font = SelectObject(dc, font);
    SetBkMode(dc, 1);
    SetTextColor(dc, 0x00FFFFFF);
    let label = wide("Print label");
    let mut tr = Rect { left: r.left, top: r.top, right: r.right, bottom: r.bottom };
    DrawTextW(dc, label.as_ptr(), (label.len() - 1) as i32, &mut tr, 0x01 | 0x04 | 0x20);
    SelectObject(dc, old_font);
    if d.state & 0x0010 != 0 {
        let focus_brush = CreateSolidBrush(0x00FFFFFF);
        let inner = Rect { left: r.left + 4, top: r.top + 4, right: r.right - 4, bottom: r.bottom - 4 };
        FrameRect(dc, &inner, focus_brush);
        DeleteObject(focus_brush);
    }
    true
}
unsafe fn ui_apply_template() {
    if UI_WIDTH > 0 {
        ui_layout(UI_LEFT, UI_WIDTH, UI_HEIGHT);
        if !UI_MAIN.is_null() {
            InvalidateRect(UI_MAIN, std::ptr::null(), 1);
        }
    }
}
#[link(name = "user32")]
extern "system" {
    fn GetKeyState(key: i32) -> i16;
}
unsafe fn ui_tab_from_edit(m: &Msg) -> bool {
    if m.message != 0x100 || m.wparam != 9 || GetKeyState(0x11) < 0 || GetKeyState(0x12) < 0 {
        return false;
    }
    let back = GetKeyState(0x10) < 0;
    let uses = template_uses(cb_sel(SPLIT_BOX));
    let to = if m.hwnd == TOP_EDIT {
        if back {
            MARGIN_EDIT[3]
        } else {
            QR_CHECK[0]
        }
    } else if m.hwnd == EDIT {
        if back {
            if uses[0] {
                FONT_PLUS[0]
            } else {
                MARGIN_EDIT[3]
            }
        } else {
            QR_CHECK[1]
        }
    } else if m.hwnd == FOOT_EDIT {
        if back {
            if uses[1] {
                FONT_PLUS[1]
            } else {
                FONT_PLUS[0]
            }
        } else {
            QR_CHECK[2]
        }
    } else {
        return false;
    };
    if to.is_null() {
        return false;
    }
    SetFocus(to);
    true
}
unsafe fn ui_select_all_from_edit(m: &Msg) -> bool {
    if m.message != 0x100 || m.wparam != 0x41 || GetKeyState(0x11) >= 0 || GetKeyState(0x12) < 0 {
        return false;
    }
    let h = m.hwnd;
    let mut is_edit = h == EDIT || h == TOP_EDIT || h == FOOT_EDIT || h == PAD_EDIT || h == WIDTH_EDIT || h == V_OFFSET_EDIT;
    if !is_edit {
        for i in 0..4 {
            if h == MARGIN_EDIT[i] {
                is_edit = true;
            }
        }
    }
    if !is_edit {
        return false;
    }
    SendMessageW(h, 0x00B1, 0, -1);
    true
}

#[link(name = "user32")]
extern "system" {
    fn GetSysColorBrush(index: i32) -> H;
    fn GetWindowRect(w: H, r: *mut Rect) -> i32;
    fn EnableWindow(w: H, enable: i32) -> i32;
    fn SetForegroundWindow(w: H) -> i32;
    fn GetDlgCtrlID(w: H) -> i32;
}
#[link(name = "gdi32")]
extern "system" {
    fn SetTextColor(dc: H, color: u32) -> u32;
}
#[link(name = "winspool")]
extern "system" {
    fn PrinterProperties(owner: H, printer: H) -> i32;
}
#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteW(
        owner: H,
        op: *const u16,
        file: *const u16,
        params: *const u16,
        dir: *const u16,
        show: i32,
    ) -> H;
}
static mut ABOUT_HWND: H = null_mut();
static mut ABOUT_REGISTERED: bool = false;
unsafe fn open_url(url: &str) {
    let op = wide("open");
    let target = wide(url);
    ShellExecuteW(
        null_mut(),
        op.as_ptr(),
        target.as_ptr(),
        std::ptr::null(),
        std::ptr::null(),
        1,
    );
}
unsafe extern "system" fn about_proc(w: H, m: u32, a: usize, b: isize) -> isize {
    match m {
        0x111 => {
            let id = a & 0xffff;
            let code = (a >> 16) & 0xffff;
            if code == 0 {
                if id == 1 {
                    DestroyWindow(w);
                    return 0;
                }
                if id == 301 {
                    open_url(GITHUB_URL);
                    return 0;
                }
                if id == 302 {
                    open_url(DONATE_URL);
                    return 0;
                }
            }
            DefWindowProcW(w, m, a, b)
        }
        0x138 => {
            let dc = a as H;
            let child_h = b as H;
            SetBkMode(dc, 1);
            let id = GetDlgCtrlID(child_h);
            if id == 301 || id == 302 {
                SetTextColor(dc, 0x00CC6600);
            } else {
                SetTextColor(dc, 0);
            }
            GetSysColorBrush(5) as isize
        }
        0x10 => {
            DestroyWindow(w);
            0
        }
        2 => {
            ABOUT_HWND = null_mut();
            0
        }
        _ => DefWindowProcW(w, m, a, b),
    }
}
unsafe fn ui_about(owner: H) {
    let instance = GetModuleHandleW(null_mut());
    let class = wide("InstantLabelAbout");
    if !ABOUT_REGISTERED {
        let wc = WndClass {
            style: 3,
            proc_: Some(about_proc),
            cls_extra: 0,
            wnd_extra: 0,
            instance,
            icon: null_mut(),
            cursor: LoadCursorW(null_mut(), 32512 as *const u16),
            background: 6 as H,
            menu: null_mut(),
            class: class.as_ptr(),
        };
        if RegisterClassW(&wc) == 0 {
            return;
        }
        ABOUT_REGISTERED = true;
    }
    let mut r = Rect {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    GetWindowRect(owner, &mut r);
    let ww = 560;
    let wh = 380;
    let x = (r.left + r.right - ww) / 2;
    let y = (r.top + r.bottom - wh) / 2;
    EnableWindow(owner, 0);
    let h = CreateWindowExW(
        0,
        class.as_ptr(),
        wide("About Instant Label Printer").as_ptr(),
        0x80C80000,
        x,
        y,
        ww,
        wh,
        owner,
        null_mut(),
        instance,
        null_mut(),
    );
    if h.is_null() {
        EnableWindow(owner, 1);
        return;
    }
    ABOUT_HWND = h;
    let heading = child(h, "STATIC", "Instant Label Printer", 0, 0, instance);
    if !UI_HEADING_FONT.is_null() {
        SendMessageW(heading, 0x30, UI_HEADING_FONT as usize, 1);
    }
    let version = child(h, "STATIC", &format!("Version {}", APP_VERSION), 0, 0, instance);
    let author = child(h, "STATIC", &format!("Author: {}", APP_AUTHOR), 0, 0, instance);
    let year = child(h, "STATIC", &format!("© {} {}", APP_YEAR, APP_AUTHOR), 0, 0, instance);
    let desc = child(
        h,
        "STATIC",
        "Lightweight label and normal-printer app.\r\nZero bloat. No ads. No tracking. Does not require internet.",
        0,
        0,
        instance,
    );
    let github = child(
        h,
        "STATIC",
        "GitHub: https://github.com/designlook/Instant-Label-Printer-Rust-Blood",
        0x00000100,
        301,
        instance,
    );
    let donate = child(
        h,
        "STATIC",
        "Donate: https://buymeacoffee.com/3ubdnxapag",
        0x00000100,
        302,
        instance,
    );
    for link in [github, donate] {
        SendMessageW(link, 0x30, ui_link_font() as usize, 1);
    }
    let ok = child(h, "BUTTON", "OK", 0x00010001, 1, instance);
    MoveWindow(heading, 24, 16, 512, 30, 1);
    MoveWindow(version, 24, 54, 512, 22, 1);
    MoveWindow(author, 24, 76, 512, 22, 1);
    MoveWindow(year, 24, 98, 512, 22, 1);
    MoveWindow(desc, 24, 128, 512, 40, 1);
    MoveWindow(github, 24, 184, 512, 32, 1);
    MoveWindow(donate, 24, 222, 512, 32, 1);
    MoveWindow(ok, 224, 278, 112, 32, 1);
    ShowWindow(h, 5);
    UpdateWindow(h);
    SetFocus(ok);
    let mut msg: Msg = zeroed();
    while !ABOUT_HWND.is_null() {
        if GetMessageW(&mut msg, null_mut(), 0, 0) <= 0 {
            break;
        }
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
    EnableWindow(owner, 1);
    SetForegroundWindow(owner);
}
unsafe fn ui_printer_properties(owner: H) {
    if PRINTER_NAME.is_empty() { message(owner, "No printer selected."); return; }
    let printer = PRINTER_NAME.clone();
    if std::process::Command::new("rundll32.exe")
        .args(["printui.dll,PrintUIEntry", "/p", "/n"])
        .arg(&printer)
        .spawn()
        .is_err()
    {
        message(owner, "Could not open printer properties.");
    }
}

