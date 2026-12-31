static mut MARGIN_LABEL:H=null_mut();
static mut MARGIN_NAME:[H;4]=[null_mut();4];
static mut MARGIN_EDIT:[H;4]=[null_mut();4];
static mut MARGIN_READY:bool=false;
static mut V_OFFSET_LABEL:H=null_mut();
static mut V_OFFSET_EDIT:H=null_mut();
static mut V_OFFSET_READY:bool=false;
fn margin_path()->Option<std::path::PathBuf> { settings_path().map(|p| p.with_file_name("margins.txt")) }
fn v_offset_path()->Option<std::path::PathBuf> { settings_path().map(|p| p.with_file_name("v_offset.txt")) }
fn parse_v_offset(s:&str)->Option<f64> { let v=s.trim().parse::<f64>().ok()?; if v.is_finite() && (-1.0..=1.0).contains(&v) { Some(v) } else { None } }
unsafe fn v_offset_value()->Option<f64> { parse_v_offset(&field_string(V_OFFSET_EDIT)) }
unsafe fn margin_create(w:H,inst:H) {
    MARGIN_LABEL=child(w,"STATIC","Margins and V offset (in; - up / + down)",0,0,inst);
    let names=["Top","Bottom","Left","Right"];
    let values=margin_path().and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_else(||"0\n0\n0\n0".to_string());
    let v:Vec<&str>=values.lines().collect();
    for i in 0..4 { MARGIN_NAME[i]=child(w,"STATIC",names[i],0x00000002,0,inst); MARGIN_EDIT[i]=child(w,"EDIT",v.get(i).copied().unwrap_or("0"),0x00800000|0x00010000,150+i,inst); }
    V_OFFSET_LABEL=child(w,"STATIC","Offset",0x00000002,0,inst);
    let saved_v=v_offset_path().and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_else(||"0".to_string());
    V_OFFSET_EDIT=child(w,"EDIT",saved_v.trim(),0x00800000|0x00010000,154,inst);
    MARGIN_READY=true;
    V_OFFSET_READY=true;
}
unsafe fn margin_layout(content:i32) {
    MoveWindow(MARGIN_LABEL,20,360,195,22,1);
    MoveWindow(V_OFFSET_LABEL,232,360,178,22,1);
    MoveWindow(V_OFFSET_EDIT,414,354,70,30,1);
    let cw=(content/4).max(1); for i in 0..4 { let x=20+i as i32*cw; MoveWindow(MARGIN_NAME[i],x,389,55,22,1); MoveWindow(MARGIN_EDIT[i],x+56,384,(cw-62).max(25),30,1); }
}
unsafe fn margin_values()->Option<[f64;4]> {
    let mut v=[0.0;4]; for i in 0..4 { v[i]=field_string(MARGIN_EDIT[i]).trim().parse::<f64>().ok()?; if !v[i].is_finite() || !(0.0..=5.0).contains(&v[i]) { return None; } } Some(v)
}
unsafe fn margin_command(a:usize) {
    let id=a&0xffff; if MARGIN_READY && (150..=153).contains(&id) && (a>>16)==0x300 { if let Some(v)=margin_values() { if let Some(p)=margin_path() { let _=p.parent().map(std::fs::create_dir_all); let _=std::fs::write(p,format!("{}\n{}\n{}\n{}\n",v[0],v[1],v[2],v[3])); } } }
    if V_OFFSET_READY && id==154 && (a>>16)==0x300 { if let Some(v)=v_offset_value() { if let Some(p)=v_offset_path() { let _=p.parent().map(std::fs::create_dir_all); let _=std::fs::write(p,format!("{v}\n")); } } }
}

