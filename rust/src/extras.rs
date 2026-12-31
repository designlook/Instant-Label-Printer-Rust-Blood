#[repr(C)]
#[derive(Clone, Copy)]
struct LogFont { height:i32, width:i32, escapement:i32, orientation:i32, weight:i32, italic:u8, underline:u8, strikeout:u8, charset:u8, out_precision:u8, clip_precision:u8, quality:u8, pitch_family:u8, face:[u16;32] }
#[repr(C)]
struct ChooseFont { size:u32, owner:H, dc:H, logfont:*mut LogFont, point_size:i32, flags:u32, color:u32, custom:isize, hook:H, template:*const u16, instance:H, style:*mut u16, font_type:u16, size_min:i32, size_max:i32 }
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct PaperDim { x:i32, y:i32 }
struct Paper { id:u16, name:Vec<u16>, dim:PaperDim }
#[repr(C)]
struct PrinterInfo4 { name:*const u16, server:*const u16, attributes:u32 }
#[link(name="comdlg32")]
extern "system" { fn ChooseFontW(cf:*mut ChooseFont)->i32; }
#[link(name="gdi32")]
extern "system" { fn CreateFontIndirectW(lf:*const LogFont)->H; }
#[link(name="winspool")]
extern "system" {
    fn DeviceCapabilitiesW(dev:*const u16, port:*const u16, cap:u16, output:*mut u16, mode:*const c_void)->i32;
    fn EnumPrintersW(flags:u32, name:*const u16, level:u32, buf:*mut u8, cb_buf:u32, needed:*mut u32, returned:*mut u32)->i32;
    fn GetDefaultPrinterW(buf:*mut u16, size:*mut u32)->i32;
}
static mut FONT: LogFont = LogFont { height:0,width:0,escapement:0,orientation:0,weight:400,italic:0,underline:0,strikeout:0,charset:1,out_precision:0,clip_precision:0,quality:0,pitch_family:0,face:[0;32] };
static mut FONT_PT:i32 = 120;
static mut ALIGNMENT:i32 = 1;
static mut SIZE_LABEL:H = null_mut(); static mut SIZE_BOX:H = null_mut(); static mut SORT_BUTTON:H = null_mut(); static mut ORIENT_LABEL:H = null_mut(); static mut ORIENT_BOX:H = null_mut(); static mut FONT_BUTTON:H = null_mut(); static mut ALIGN_LABEL:H = null_mut(); static mut ALIGN_BOX:H = null_mut();
static mut LABEL_SORT:i32 = 0;
fn label_sort_path()->Option<std::path::PathBuf> { settings_path().map(|p| p.with_file_name("label_sort.txt")) }
unsafe fn load_label_sort() { if let Some(n)=label_sort_path().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|s| s.trim().parse::<i32>().ok()) { LABEL_SORT=if n==2 {2} else {0}; } }
unsafe fn save_label_sort() { if let Some(p)=label_sort_path() { let _=p.parent().map(std::fs::create_dir_all); let _=std::fs::write(p,format!("{LABEL_SORT}\n")); } }
unsafe fn update_sort_button() { if !SORT_BUTTON.is_null() { let n=if LABEL_SORT==2 {"Name"} else {"Size"}; SetWindowTextW(SORT_BUTTON,wide(&format!("⇅ {n}")).as_ptr()); } }
static mut PRINTER_LABEL:H = null_mut(); static mut PRINTER_BOX:H = null_mut();
static mut PRINTERS:Vec<String> = Vec::new();
static mut PRINTER_NAME:String = String::new();
static mut APP_READY:bool = false;
static mut PAPERS:Vec<Paper> = Vec::new();
static mut SIZE_COMBO_MAP:Vec<usize> = Vec::new();
static mut LABEL_COUNTS:Vec<(u16,u32)> = Vec::new();
unsafe fn set_face(s:&str) { FONT.face=[0;32]; for (i,c) in s.encode_utf16().take(31).enumerate() { FONT.face[i]=c; } }
fn appearance_path()->Option<std::path::PathBuf> { settings_path().map(|p| p.with_file_name("appearance.txt")) }
unsafe fn load_appearance() { set_face("Segoe UI"); if let Some(s)=appearance_path().and_then(|p| std::fs::read_to_string(p).ok()) { let mut v=s.lines(); if let Some(face)=v.next().filter(|x| !x.is_empty()) { set_face(face); } if let Some(n)=v.next().and_then(|x| x.parse::<i32>().ok()).filter(|n| (60..=1200).contains(n)) { FONT_PT=n; } if let Some(n)=v.next().and_then(|x| x.parse::<i32>().ok()).filter(|n| (1..=1000).contains(n)) { FONT.weight=n; } if let Some(n)=v.next().and_then(|x| x.parse::<u8>().ok()) { FONT.italic=n.min(1); } if let Some(n)=v.next().and_then(|x| x.parse::<i32>().ok()).filter(|n| (0..=2).contains(n)) { ALIGNMENT=n; } } }
unsafe fn save_appearance() { if let Some(p)=appearance_path() { let end=FONT.face.iter().position(|&x| x==0).unwrap_or(32); let face=String::from_utf16_lossy(&FONT.face[..end]); let _=p.parent().map(std::fs::create_dir_all); let _=std::fs::write(p,format!("{}\n{}\n{}\n{}\n{}\n",face,FONT_PT,FONT.weight,FONT.italic,ALIGNMENT)); } }
unsafe fn cb_add(h:H, s:&str) { SendMessageW(h,0x143,0,wide(s).as_ptr() as isize); }
unsafe fn cb_sel(h:H)->i32 { SendMessageW(h,0x147,0,0) as i32 }
fn printer_path()->Option<std::path::PathBuf> { settings_path().map(|p| p.with_file_name("printer.txt")) }
fn settings_printer_path()->Option<std::path::PathBuf> { settings_path().map(|p| p.with_file_name("settings_printer.txt")) }
unsafe fn wide_string(p:*const u16)->String { if p.is_null() { return String::new(); } let mut n=0usize; while *p.add(n)!=0 { n+=1; } String::from_utf16_lossy(std::slice::from_raw_parts(p,n)) }
fn printer_listed(list:&[String], name:&str)->bool { list.iter().any(|p| p.eq_ignore_ascii_case(name)) }
unsafe fn enumerate_printers() {
    PRINTERS.clear();
    let flags=2|4;
    let mut needed=0u32; let mut returned=0u32;
    EnumPrintersW(flags, std::ptr::null(), 4, std::ptr::null_mut(), 0, &mut needed, &mut returned);
    if needed==0 { return; }
    let words=((needed as usize)+size_of::<usize>()-1)/size_of::<usize>();
    let mut buf=vec![0usize;words];
    if EnumPrintersW(flags, std::ptr::null(), 4, buf.as_mut_ptr().cast(), needed, &mut needed, &mut returned)==0 { return; }
    let infos=buf.as_ptr().cast::<PrinterInfo4>();
    for i in 0..returned as usize {
        let info=&*infos.add(i);
        let name=wide_string(info.name);
        if !name.is_empty() && !printer_listed(&PRINTERS,&name) { PRINTERS.push(name); }
    }
}
unsafe fn default_printer()->Option<String> {
    let mut n=0u32;
    GetDefaultPrinterW(std::ptr::null_mut(), &mut n);
    if n==0 { return None; }
    let mut buf=vec![0u16;n as usize];
    if GetDefaultPrinterW(buf.as_mut_ptr(), &mut n)==0 { return None; }
    let end=buf.iter().position(|&c| c==0).unwrap_or(buf.len());
    Some(String::from_utf16_lossy(&buf[..end]))
}
unsafe fn load_saved_printer()->Option<String> {
    printer_path().and_then(|p| std::fs::read_to_string(p).ok()).map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}
unsafe fn save_printer() {
    if let Some(p)=printer_path() { let _=p.parent().map(std::fs::create_dir_all); let _=std::fs::write(p,PRINTER_NAME.as_bytes()); }
}
unsafe fn init_printer() {
    enumerate_printers();
    if PRINTERS.is_empty() { PRINTER_NAME.clear(); return; }
    let saved=load_saved_printer();
    let had_saved=saved.is_some();
    let default=default_printer();
    let dymo=PRINTERS.iter().find(|p| p.to_ascii_uppercase().contains("DYMO")).cloned();
    let chosen = saved.filter(|s| printer_listed(&PRINTERS,s))
        .or_else(|| default.clone().filter(|s| printer_listed(&PRINTERS,s) && s.to_ascii_uppercase().contains("DYMO")))
        .or(dymo)
        .or_else(|| default.filter(|s| printer_listed(&PRINTERS,s)))
        .or_else(|| PRINTERS.first().cloned())
        .unwrap_or_default();
    PRINTER_NAME=chosen;
    if !had_saved && !PRINTER_NAME.is_empty() { save_printer(); }
}
unsafe fn printer_wide()->Vec<u16> { wide(&PRINTER_NAME) }
unsafe fn settings_printer_matches()->bool {
    match settings_printer_path().and_then(|p| std::fs::read_to_string(p).ok()) {
        Some(s) => s.trim().eq_ignore_ascii_case(&PRINTER_NAME),
        None => PRINTER_NAME.eq_ignore_ascii_case("DYMO LabelWriter 400 Turbo"),
    }
}
unsafe fn save_settings_printer() {
    if let Some(p)=settings_printer_path() { let _=p.parent().map(std::fs::create_dir_all); let _=std::fs::write(p,PRINTER_NAME.as_bytes()); }
}
unsafe fn load_printer_papers(selected_id:u16) {
    if PRINTER_NAME.is_empty() { PAPERS.clear(); load_label_counts(); populate_sizes(selected_id); return; }
    let name=printer_wide();
    let n=DeviceCapabilitiesW(name.as_ptr(),null(),2,null_mut(),null());
    PAPERS.clear();
    if n>0 && n<=2048 { let n=n as usize; let mut names=vec![0u16;n*64]; let mut dims=vec![PaperDim::default();n]; let mut ids=vec![0u16;n];
        if DeviceCapabilitiesW(name.as_ptr(),null(),16,names.as_mut_ptr(),null())==n as i32 && DeviceCapabilitiesW(name.as_ptr(),null(),3,dims.as_mut_ptr().cast(),null())==n as i32 && DeviceCapabilitiesW(name.as_ptr(),null(),2,ids.as_mut_ptr(),null())==n as i32 {
            for i in 0..n { let chunk=&names[i*64..(i+1)*64]; let end=chunk.iter().position(|&x| x==0).unwrap_or(64); PAPERS.push(Paper{id:ids[i],name:chunk[..end].to_vec(),dim:dims[i]}); }
        }
    }
    load_label_counts();
    populate_sizes(selected_id);
}
unsafe fn save_printer_settings(owner:H) {
    if PRINTER_NAME.is_empty() { return; }
    let mut name=printer_wide();
    let mut printer:H=null_mut();
    if OpenPrinterW(name.as_mut_ptr(),&mut printer,null_mut())==0 { return; }
    let size=DocumentPropertiesW(owner,printer,name.as_mut_ptr(),null_mut(),null_mut(),0);
    if size<=0 || size>1048576 { ClosePrinter(printer); return; }
    let len=size as usize;
    let mut mode=vec![0u32;(len+3)/4];
    if DocumentPropertiesW(owner,printer,name.as_mut_ptr(),mode.as_mut_ptr().cast(),null_mut(),2)!=1 { ClosePrinter(printer); return; }
    if settings_printer_matches() {
        if let Some(bytes)=settings_path().and_then(|p| std::fs::read(p).ok()).filter(|b| b.len()==len) {
            let mut old=vec![0u32;(len+3)/4];
            std::ptr::copy_nonoverlapping(bytes.as_ptr(),old.as_mut_ptr().cast::<u8>(),len);
            if DocumentPropertiesW(owner,printer,name.as_mut_ptr(),mode.as_mut_ptr().cast(),old.as_mut_ptr().cast(),10)!=1 {
                DocumentPropertiesW(owner,printer,name.as_mut_ptr(),mode.as_mut_ptr().cast(),null_mut(),2);
            }
        }
    }
    let mut input=mode.clone();
    if !apply_paper(&mut input,len) { ClosePrinter(printer); return; }
    if DocumentPropertiesW(owner,printer,name.as_mut_ptr(),mode.as_mut_ptr().cast(),input.as_mut_ptr().cast(),10)!=1 { ClosePrinter(printer); return; }
    ClosePrinter(printer);
    if let Some(p)=settings_path() {
        let ok=p.parent().map(|d| std::fs::create_dir_all(d).is_ok()).unwrap_or(false)
            && std::fs::write(p,std::slice::from_raw_parts(mode.as_ptr().cast::<u8>(),len)).is_ok();
        if ok { save_settings_printer(); }
    }
}
fn counts_path()->Option<std::path::PathBuf> { settings_path().map(|p| p.with_file_name("label_counts.txt")) }
unsafe fn load_label_counts() {
    LABEL_COUNTS.clear();
    if let Some(s)=counts_path().and_then(|p| std::fs::read_to_string(p).ok()) {
        for line in s.lines() {
            let mut it=line.split_whitespace();
            if let (Some(a),Some(b))=(it.next(),it.next()) {
                if let (Ok(id),Ok(n))=(a.parse::<u16>(),b.parse::<u32>()) {
                    let mut found=false;
                    for e in LABEL_COUNTS.iter_mut() { if e.0==id { e.1=n; found=true; break; } }
                    if !found { LABEL_COUNTS.push((id,n)); }
                }
            }
        }
    }
}
unsafe fn save_label_counts() {
    if let Some(p)=counts_path() {
        let mut s=String::new();
        for (id,n) in &LABEL_COUNTS { s.push_str(&format!("{} {}\n",id,n)); }
        let _=p.parent().map(std::fs::create_dir_all);
        let _=std::fs::write(p,s);
    }
}
unsafe fn label_count(id:u16)->u32 { LABEL_COUNTS.iter().find(|e| e.0==id).map(|e| e.1).unwrap_or(0) }
unsafe fn selected_paper_index(ci:i32)->Option<usize> {
    if ci<0 { return None; }
    let pi=*SIZE_COMBO_MAP.get(ci as usize)?;
    if pi<PAPERS.len() { Some(pi) } else { None }
}
unsafe fn populate_sizes(selected_id:u16) {
    SendMessageW(SIZE_BOX,0x14b,0,0);
    SIZE_COMBO_MAP.clear();
    if PAPERS.is_empty() { cb_add(SIZE_BOX,"No paper sizes available"); SendMessageW(SIZE_BOX,0x14e,0,0); return; }
    let mut favorites:Vec<(usize,u32)>=Vec::new();
    for i in 0..PAPERS.len() { let c=label_count(PAPERS[i].id); if c>=5 { favorites.push((i,c)); } }
    favorites.sort_by(|a,b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut order:Vec<usize>=favorites.iter().map(|e| e.0).collect();
    let mut rest:Vec<usize>=(0..PAPERS.len()).filter(|i| !order.contains(i)).collect();
    match LABEL_SORT {
        2 => rest.sort_by(|&a,&b| {
            let na=String::from_utf16_lossy(&PAPERS[a].name).to_lowercase();
            let nb=String::from_utf16_lossy(&PAPERS[b].name).to_lowercase();
            na.cmp(&nb).then(PAPERS[a].id.cmp(&PAPERS[b].id))
        }),
        _ => rest.sort_by(|&a,&b| PAPERS[a].dim.x.cmp(&PAPERS[b].dim.x).then(PAPERS[a].dim.y.cmp(&PAPERS[b].dim.y)).then(PAPERS[a].id.cmp(&PAPERS[b].id))),
    }
    order.extend(rest);
    let fav_n=favorites.len();
    for (pos,&pi) in order.iter().enumerate() {
        let p=&PAPERS[pi];
        let label=String::from_utf16_lossy(&p.name);
        let star=if pos<fav_n {"★ "} else {""};
        cb_add(SIZE_BOX,&format!("{}{:.2} x {:.2} in  -  {}",star,p.dim.x as f64/254.0,p.dim.y as f64/254.0,label));
    }
    SIZE_COMBO_MAP=order;
    let sel=SIZE_COMBO_MAP.iter().position(|&pi| PAPERS.get(pi).map(|p| p.id==selected_id).unwrap_or(false)).unwrap_or(0);
    SendMessageW(SIZE_BOX,0x14e,sel,0);
}
unsafe fn record_label_print_id(id:u16) {
    load_label_counts();
    let mut found=false;
    for e in LABEL_COUNTS.iter_mut() { if e.0==id { e.1=e.1.saturating_add(1); found=true; break; } }
    if !found { LABEL_COUNTS.push((id,1)); }
    save_label_counts();
    let keep=selected_paper_index(cb_sel(SIZE_BOX)).and_then(|pi| PAPERS.get(pi)).map(|p| p.id).unwrap_or(id);
    populate_sizes(keep);
}
unsafe fn choose_font(owner:H) { FONT.height=-((FONT_PT*96+360)/720); FONT.width=0; let mut cf:ChooseFont=std::mem::zeroed(); cf.size=std::mem::size_of::<ChooseFont>() as u32; cf.owner=owner; cf.logfont=std::ptr::addr_of_mut!(FONT); cf.flags=1|0x40|0x10000|0x2000; cf.size_min=6; cf.size_max=120; if ChooseFontW(&mut cf)!=0 { FONT_PT=cf.point_size.clamp(60,1200); save_appearance(); } }
unsafe fn create_extras(w:H, inst:H) {
    load_appearance(); load_label_sort(); load_sec_fonts(); date_create(w,inst);
    init_printer();
    PRINTER_LABEL=child(w,"STATIC","Printer",0,0,inst); PRINTER_BOX=child(w,"COMBOBOX","",0x00210003,107,inst);
    if PRINTERS.is_empty() { cb_add(PRINTER_BOX,"No printers found"); SendMessageW(PRINTER_BOX,0x14e,0,0); }
    else { for i in 0..PRINTERS.len() { cb_add(PRINTER_BOX,&PRINTERS[i]); } let idx=PRINTERS.iter().position(|p| p.eq_ignore_ascii_case(&PRINTER_NAME)).unwrap_or(0); SendMessageW(PRINTER_BOX,0x14e,idx,0); }
    SIZE_LABEL=child(w,"STATIC","Label size",0,0,inst); SIZE_BOX=child(w,"COMBOBOX","",0x00210003,104,inst);
    SORT_BUTTON=child(w,"BUTTON","⇅ Size",0x00010000,108,inst); update_sort_button();
    ORIENT_LABEL=child(w,"STATIC","Orientation",0,0,inst); ORIENT_BOX=child(w,"COMBOBOX","",0x00210003,105,inst);
    ALIGN_LABEL=child(w,"STATIC","Alignment",0,0,inst); ALIGN_BOX=child(w,"COMBOBOX","",0x00210003,106,inst);
    cb_add(ORIENT_BOX,"Portrait"); cb_add(ORIENT_BOX,"Landscape"); cb_add(ALIGN_BOX,"Left"); cb_add(ALIGN_BOX,"Center"); cb_add(ALIGN_BOX,"Right"); SendMessageW(ALIGN_BOX,0x14e,ALIGNMENT as usize,0);
    let saved=if settings_printer_matches() { settings_path().and_then(|p| std::fs::read(p).ok()) } else { None }; let paper=saved.as_ref().filter(|b| b.len()>=80).map(|b| u16::from_le_bytes([b[78],b[79]])).unwrap_or(0); let orient=saved.as_ref().filter(|b| b.len()>=78).map(|b| u16::from_le_bytes([b[76],b[77]])).unwrap_or(1); SendMessageW(ORIENT_BOX,0x14e,if orient==2 {1} else {0},0);
    load_printer_papers(paper);
}
unsafe fn layout_extras(width:i32) { let sw=(width-246).max(160); MoveWindow(SIZE_LABEL,16,46,sw,18,1); MoveWindow(SIZE_BOX,16,66,sw,240,1); MoveWindow(ORIENT_LABEL,width-214,46,190,18,1); MoveWindow(ORIENT_BOX,width-214,66,190,180,1); MoveWindow(ALIGN_LABEL,16,112,80,20,1); MoveWindow(ALIGN_BOX,100,106,150,160,1); date_layout(width); }
unsafe fn extra_command(w:H,a:usize) {
    let id=a&0xffff; let code=(a>>16)&0xffff;
    if id==119 && code==1 { date_changed(); }
    if (116..=118).contains(&id) && code==0 { choose_sec_font(w,id-116); }
    if id==106 && code==1 { let n=cb_sel(ALIGN_BOX); if (0..=2).contains(&n) { ALIGNMENT=n; save_appearance(); } }
    if id==108 && code==0 {
        LABEL_SORT=if LABEL_SORT==2 {0} else {2};
        save_label_sort();
        update_sort_button();
        let keep=selected_paper_index(cb_sel(SIZE_BOX)).and_then(|pi| PAPERS.get(pi)).map(|p| p.id).unwrap_or(0);
        load_printer_papers(keep);
    }
    if APP_READY && id==111 && code==0 { if layout_values().is_some() { save_layout(); } }
    if APP_READY && (id==112 || id==113) && code==0x300 { if layout_values().is_some() { save_layout(); } }
    if APP_READY && (201..=203).contains(&id) && code==0 { qr_save(); }
    if APP_READY && (id==104 || id==105) && code==1 { save_printer_settings(w); }
    if APP_READY && (160..=162).contains(&id) && code==1 {
        let i=(id-160) as usize;
        let n=cb_sel(VBOX[i]);
        if (0..=2).contains(&n) {
            let t=cb_sel(SPLIT_BOX).clamp(0,8) as usize;
            VALIGN[t][i]=n;
            save_valign();
        }
    }
    if APP_READY && (id==114 || id==101 || id==115) && code==0x300 {
        let which=if id==114 {0} else if id==101 {1} else {2};
        save_text_field(which);
    }
    if id==107 && code==1 {
        let n=cb_sel(PRINTER_BOX);
        if n>=0 && (n as usize)<PRINTERS.len() {
            let chosen=PRINTERS[n as usize].clone();
            if !chosen.eq_ignore_ascii_case(&PRINTER_NAME) {
                PRINTER_NAME=chosen;
                save_printer();
                load_printer_papers(0);
                save_printer_settings(w);
                gallery_invalidate();
            }
        }
    }
}
unsafe fn alignment_flags()->u32 { match ALIGNMENT {0=>0,2=>2,_=>1} }
unsafe fn apply_paper(mode:&mut [u32],len:usize)->bool { let Some(pi)=selected_paper_index(cb_sel(SIZE_BOX)) else { return false; }; let Some(p)=PAPERS.get(pi) else { return false; }; apply_paper_data(mode,len,p.id,&p.name,cb_sel(ORIENT_BOX)==1) }

include!("section_fonts.rs");


include!("date.rs");


