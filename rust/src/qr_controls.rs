static mut QR_CHECK: [H; 3] = [null_mut(); 3];
fn qr_path() -> Option<std::path::PathBuf> {
    settings_path().map(|p| p.with_file_name("qr-modes.txt"))
}
unsafe fn qr_create(w: H, inst: H) {
    let saved = qr_path().and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
    for i in 0..3 {
        QR_CHECK[i] = child(w, "BUTTON", "QR code", 0x00010003, 201+i, inst);
        if saved.as_bytes().get(i) == Some(&b'1') { SendMessageW(QR_CHECK[i], 0xF1, 1, 0); }
    }
    for (h, s) in [(TOP_LABEL,"Top"),(BODY_LABEL,"Body"),(FOOT_LABEL,"Footer")] {
        SetWindowTextW(h, wide(s).as_ptr());
    }
}
unsafe fn qr_enabled(i: usize) -> bool { SendMessageW(QR_CHECK[i], 0xF0, 0, 0) == 1 }
unsafe fn qr_save() {
    if let Some(p) = qr_path() {
        let _ = p.parent().map(std::fs::create_dir_all);
        let s: String = (0..3).map(|i| if qr_enabled(i) {'1'} else {'0'}).collect();
        let _ = std::fs::write(p, s);
    }
}
