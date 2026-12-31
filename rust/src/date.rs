static mut DATE_LABEL:H=null_mut(); static mut DATE_BOX:H=null_mut();
#[repr(C)] struct LocalDate { year:u16, month:u16, day_of_week:u16, day:u16, hour:u16, minute:u16, second:u16, millis:u16 }
#[link(name="kernel32")] extern "system" { fn GetLocalTime(t:*mut LocalDate); }
fn date_path()->Option<std::path::PathBuf> { settings_path().map(|p| p.with_file_name("date.txt")) }
unsafe fn date_create(w:H,inst:H) {
    DATE_LABEL=child(w,"STATIC","Date position",0,0,inst); DATE_BOX=child(w,"COMBOBOX","",0x00210003,119,inst);
    for s in ["Off","Top left","Top center","Top right","Bottom right","Bottom center","Bottom left"] { cb_add(DATE_BOX,s); }
    let n=date_path().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|s| s.trim().parse::<usize>().ok()).filter(|n| *n<7).unwrap_or(0); SendMessageW(DATE_BOX,0x14e,n,0);
}
unsafe fn date_layout(width:i32) { MoveWindow(DATE_LABEL,278,112,90,20,1); MoveWindow(DATE_BOX,372,106,(width-388).max(140),170,1); }
unsafe fn date_changed() { if let Some(p)=date_path() { let _=p.parent().map(std::fs::create_dir_all); let _=std::fs::write(p,format!("{}",cb_sel(DATE_BOX).clamp(0,6))); } }
unsafe fn today_text()->Vec<u16> { let mut t:LocalDate=std::mem::zeroed(); GetLocalTime(&mut t); format!("{:04}-{:02}-{:02}",t.year,t.month,t.day).encode_utf16().collect() }


