static mut SEC_FONT:[LogFont;3]=[LogFont { height:0,width:0,escapement:0,orientation:0,weight:400,italic:0,underline:0,strikeout:0,charset:1,out_precision:0,clip_precision:0,quality:0,pitch_family:0,face:[0;32] };3];
static mut SEC_PT:[i32;3]=[120;3];
static mut SEC_BUTTON:[H;3]=[null_mut();3];
fn sec_font_path()->Option<std::path::PathBuf> { settings_path().map(|p| p.with_file_name("section_fonts.txt")) }
unsafe fn load_sec_fonts() {
    SEC_FONT=[FONT;3]; SEC_PT=[FONT_PT;3];
    if let Some(s)=sec_font_path().and_then(|p| std::fs::read_to_string(p).ok()) {
        let v:Vec<_>=s.lines().collect();
        if v.len()>=15 { for i in 0..3 { let j=i*5; if !v[j].is_empty() { SEC_FONT[i].face=[0;32]; for (k,c) in v[j].encode_utf16().take(31).enumerate() { SEC_FONT[i].face[k]=c; } } if let Ok(n)=v[j+1].parse::<i32>() { if (60..=1200).contains(&n) { SEC_PT[i]=n; } } if let Ok(n)=v[j+2].parse::<i32>() { if (1..=1000).contains(&n) { SEC_FONT[i].weight=n; } } if let Ok(n)=v[j+3].parse::<u8>() { SEC_FONT[i].italic=n.min(1); } if let Ok(n)=v[j+4].parse::<u8>() { SEC_FONT[i].charset=n; } } }
    }
}
unsafe fn save_sec_fonts() {
    if let Some(p)=sec_font_path() { let mut s=String::new(); for i in 0..3 { let lf=SEC_FONT[i]; let end=lf.face.iter().position(|&x| x==0).unwrap_or(32); s.push_str(&format!("{}\n{}\n{}\n{}\n{}\n",String::from_utf16_lossy(&lf.face[..end]),SEC_PT[i],lf.weight,lf.italic,lf.charset)); } let _=p.parent().map(std::fs::create_dir_all); let _=std::fs::write(p,s); }
}
unsafe fn update_sec_button(i:usize) {
    let lf=SEC_FONT[i]; let end=lf.face.iter().position(|&x| x==0).unwrap_or(32); let face=String::from_utf16_lossy(&lf.face[..end]); let style=if lf.weight>=700 {"Bold"} else if lf.weight>=600 {"Semibold"} else if lf.weight<=300 {"Light"} else {"Regular"}; let italic=if lf.italic!=0 {" Italic"} else {""}; let label=format!("{}  {} pt  {}{}",face,SEC_PT[i] as f64/10.0,style,italic); SetWindowTextW(SEC_BUTTON[i],wide(&label).as_ptr());
}
unsafe fn sync_sec_fonts() {
    load_sec_fonts();
    for i in 0..3 { if !SEC_BUTTON[i].is_null() { update_sec_button(i); } }
}
unsafe fn choose_sec_font(owner:H,i:usize) {
    sync_sec_fonts();
    let mut lf=SEC_FONT[i]; lf.height=-((SEC_PT[i]*96+360)/720); lf.width=0; let mut cf:ChooseFont=std::mem::zeroed(); cf.size=std::mem::size_of::<ChooseFont>() as u32; cf.owner=owner; cf.logfont=&mut lf; cf.flags=1|0x40|0x10000|0x2000; cf.size_min=6; cf.size_max=120;
    if ChooseFontW(&mut cf)!=0 { SEC_FONT[i]=lf; SEC_PT[i]=cf.point_size.clamp(60,1200); save_sec_fonts(); update_sec_button(i); }
}


