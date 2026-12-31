static mut UI_FONT: H = null_mut();
static mut UI_SECTION_FONT: H = null_mut();
static mut UI_PRIMARY_FONT: H = null_mut();
static mut UI_LINK_FONT: H = null_mut();
static mut UI_HEADING_FONT: H = null_mut();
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
            -16,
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
            -16,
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
    UI_HEADING_FONT = CreateFontW(
        -19,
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
    UI_PRIMARY_FONT = CreateFontW(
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
    UI_TEXT_HEADING = child(w, "STATIC", "Label text", 0, 0, inst);
    UI_PREVIEW_HEADING = child(w, "STATIC", "Live preview", 0, 0, inst);
    let heading = if UI_HEADING_FONT.is_null() {
        ui_font()
    } else {
        UI_HEADING_FONT
    };
    for h in [HINT, UI_TEXT_HEADING, UI_PREVIEW_HEADING, SPLIT_LABEL] {
        SendMessageW(h, 0x30, heading as usize, 1);
    }
    let section_font = if UI_SECTION_FONT.is_null() {
        ui_font()
    } else {
        UI_SECTION_FONT
    };
    for h in [TOP_LABEL, BODY_LABEL, FOOT_LABEL] {
        if !h.is_null() {
            SendMessageW(h, 0x30, section_font as usize, 1);
        }
    }
    SetWindowTextW(SPLIT_LABEL, wide("Template and page").as_ptr());
    SetWindowTextW(BUTTON, wide("Print label").as_ptr());
    UI_SETTINGS = child(
        w,
        "BUTTON",
        "⚙ Printer",
        0x00010000,
        121,
        inst,
    );
    UI_ABOUT = child(w, "BUTTON", "ℹ", 0x00010000, 122, inst);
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
    let cx = 36;
    let cr = (left - 28).max(cx + 1);
    let cw = (cr - cx).max(1);

    MoveWindow(HINT, cx, 30, cw, 24, 1);
    let field_x = cx + 104;
    let field_w = (cw - 104).max(140);
    MoveWindow(PRINTER_LABEL, cx, 59, 96, 22, 1);
    let settings_w = 94;
    let printer_w = (field_w - settings_w - 8).max(120);
    MoveWindow(PRINTER_BOX, field_x, 56, printer_w, 200, 1);
    MoveWindow(UI_SETTINGS, cr - settings_w, 56, settings_w, 30, 1);
    MoveWindow(SIZE_LABEL, cx, 91, 96, 22, 1);
    MoveWindow(SIZE_BOX, field_x, 88, field_w, 240, 1);
    MoveWindow(ORIENT_LABEL, cx, 125, 96, 22, 1);
    MoveWindow(ORIENT_BOX, field_x, 122, field_w, 180, 1);
    MoveWindow(ALIGN_LABEL, cx, 159, 96, 22, 1);
    MoveWindow(ALIGN_BOX, field_x, 156, field_w, 160, 1);
    MoveWindow(DATE_LABEL, cx, 193, 96, 22, 1);
    MoveWindow(DATE_BOX, field_x, 190, field_w, 170, 1);

    MoveWindow(SPLIT_LABEL, cx, 254, cw, 24, 1);
    let tile_gap = 6;
    let tile_w = ((cw - 4 * tile_gap) / 5).max(1);
    for i in 0..9 {
        MoveWindow(
            GAL[i],
            cx + (i % 5) as i32 * (tile_w + tile_gap),
            286 + (i / 5) as i32 * 48,
            tile_w,
            42,
            1,
        );
    }

    MoveWindow(BORDER_BOX, cx, 386, 164, 26, 1);
    MoveWindow(PAD_LABEL, cx + 176, 390, 82, 22, 1);
    MoveWindow(PAD_EDIT, cx + 258, 384, 62, 28, 1);
    MoveWindow(WIDTH_LABEL, cx + 334, 390, 84, 22, 1);
    MoveWindow(WIDTH_EDIT, cx + 418, 384, 62, 28, 1);

    MoveWindow(MARGIN_LABEL, cx, 422, cw, 18, 1);
    let m_label = 52;
    let m_gap_l = 4;
    let m_gap_c = 10;
    let m_edit_w = ((cw - 5 * (m_label + m_gap_l + m_gap_c)) / 5).max(40);
    let mcw = m_label + m_gap_l + m_edit_w + m_gap_c;
    for i in 0..4 {
        let x = cx + i as i32 * mcw;
        MoveWindow(MARGIN_NAME[i], x, 446, m_label, 26, 1);
        MoveWindow(MARGIN_EDIT[i], x + m_label + m_gap_l, 442, m_edit_w, 28, 1);
    }
    let vx = cx + 4 * mcw;
    MoveWindow(V_OFFSET_LABEL, vx, 446, m_label, 26, 1);
    MoveWindow(V_OFFSET_EDIT, vx + m_label + m_gap_l, 442, m_edit_w, 28, 1);

    MoveWindow(UI_TEXT_HEADING, cx, 504, cw, 24, 1);
    let uses = template_uses(cb_sel(SPLIT_BOX));
    let sec_gap = 10;
    let sec_top = 536;
    let sec_bottom = (height - 30).max(sec_top + 150);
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
        MoveWindow(*label, cx, y + 1, 50, 24, 1);
        MoveWindow(*qr, cx + 56, y - 2, 78, 26, 1);
        MoveWindow(*vlab, cx + 142, y + 1, 46, 24, 1);
        MoveWindow(*vbox, cx + 192, y - 2, 72, 130, 1);
        let minus_x = cr - 60;
        let plus_x = cr - 28;
        let sec_x = cx + 272;
        MoveWindow(*sec, sec_x, y - 2, (minus_x - 8 - sec_x).max(80), 28, 1);
        MoveWindow(*minus, minus_x, y - 2, 28, 28, 1);
        MoveWindow(*plus, plus_x, y - 2, 28, 28, 1);
        MoveWindow(*edit, cx, y + 30, cw, (rh - 36).max(40), 1);
    }

    let pref_x = left + 24;
    let pref_right = width - 32;
    let pref_w = (pref_right - pref_x).max(120);
    MoveWindow(UI_PREVIEW_HEADING, pref_x, 34, (pref_w - 48).max(80), 26, 1);
    MoveWindow(UI_ABOUT, (width - 62).max(left + 24), 32, 30, 30, 1);
    if !LIVE_HWND.is_null() {
        let live_y = 74;
        let live_bottom = (height - 84).max(live_y + 80);
        MoveWindow(LIVE_HWND, pref_x, live_y, pref_w, (live_bottom - live_y).max(60), 1);
    }
    MoveWindow(BUTTON, pref_x, (height - 70).max(0), 154, 38, 1);
}
unsafe fn ui_cleanup() {
    if !UI_FONT.is_null() {
        DeleteObject(UI_FONT);
    }
    if !UI_SECTION_FONT.is_null() {
        DeleteObject(UI_SECTION_FONT);
    }
    if !UI_PRIMARY_FONT.is_null() {
        DeleteObject(UI_PRIMARY_FONT);
    }
    if !UI_HEADING_FONT.is_null() {
        DeleteObject(UI_HEADING_FONT);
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
        let mut card = |top: i32, bottom: i32| {
            RoundRect(dc, 16, top, UI_LEFT - 8, bottom, 10, 10);
        };
        card(16, 232);
        card(240, 482);
        card(490, UI_HEIGHT - 16);
        let pr = Rect { left: UI_LEFT + 8, top: 16, right: UI_WIDTH - 16, bottom: UI_HEIGHT - 16 };
        RoundRect(dc, pr.left, pr.top, pr.right, pr.bottom, 10, 10);
        SelectObject(dc, old_brush);
        SelectObject(dc, old_pen);
        DeleteObject(white);
        DeleteObject(pen);
        let old_font = SelectObject(dc, ui_font());
        SetBkMode(dc, 1);
        SetTextColor(dc, col_muted());
        let note = wide("Preview updates as you edit");
        let mut nr = Rect {
            left: UI_LEFT + 24 + 170,
            top: UI_HEIGHT - 70 + 8,
            right: UI_WIDTH - 32,
            bottom: UI_HEIGHT - 70 + 32,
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

