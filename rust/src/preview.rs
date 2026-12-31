#[repr(C)] struct PaintInfo { dc:H, erase:i32, paint:Rect, restore:i32, inc_update:i32, reserved:[u8;32] }
#[link(name="user32")] extern "system" { fn BeginPaint(w:H,p:*mut PaintInfo)->H; fn EndPaint(w:H,p:*const PaintInfo)->i32; fn GetClientRect(w:H,r:*mut Rect)->i32; fn FillRect(dc:H,r:*const Rect,brush:H)->i32; fn FrameRect(dc:H,r:*const Rect,brush:H)->i32; fn DestroyWindow(w:H)->i32; }
#[link(name="gdi32")] extern "system" { fn CreateEnhMetaFileW(refdc:H,file:*const u16,frame:*const Rect,desc:*const u16)->H; fn CloseEnhMetaFile(dc:H)->H; fn DeleteEnhMetaFile(emf:H)->i32; fn PlayEnhMetaFile(dc:H,emf:H,r:*const Rect)->i32; }
static mut PREVIEW_WINDOW:H=null_mut(); static mut PREVIEW_EMF:H=null_mut(); static mut PREVIEW_ASPECT:f64=1.0; static mut PREVIEW_REGISTERED:bool=false;
unsafe extern "system" fn preview_proc(w:H,m:u32,a:usize,b:isize)->isize {
    match m {
        0x000f => { let mut p:PaintInfo=std::mem::zeroed(); let dc=BeginPaint(w,&mut p); if !dc.is_null() { let mut c=Rect {left:0,top:0,right:0,bottom:0}; GetClientRect(w,&mut c); let availw=(c.right-c.left-40).max(1); let availh=(c.bottom-c.top-40).max(1); let mut ww=availw; let mut hh=(ww as f64/PREVIEW_ASPECT).round() as i32; if hh>availh {hh=availh; ww=(hh as f64*PREVIEW_ASPECT).round() as i32;} let x=(c.right-ww)/2; let y=(c.bottom-hh)/2; let r=Rect {left:x,top:y,right:x+ww,bottom:y+hh}; FillRect(dc,&r,GetStockObject(0)); if !PREVIEW_EMF.is_null() {PlayEnhMetaFile(dc,PREVIEW_EMF,&r);} FrameRect(dc,&r,GetStockObject(4)); EndPaint(w,&p); } 0 }
        0x0002 => { if !PREVIEW_EMF.is_null() {DeleteEnhMetaFile(PREVIEW_EMF); PREVIEW_EMF=null_mut();} PREVIEW_WINDOW=null_mut(); 0 }
        _ => DefWindowProcW(w,m,a,b),
    }
}
unsafe fn preview_label(owner:H,printer_dc:H,body:&[u16])->Result<(), &'static str> {
    let (w,h,dx,dy)=(GetDeviceCaps(printer_dc,8),GetDeviceCaps(printer_dc,10),GetDeviceCaps(printer_dc,88),GetDeviceCaps(printer_dc,90)); if w<=0||h<=0||dx<=0||dy<=0 {return Err("The printer did not report a usable label area.");}
    let frame=Rect {left:0,top:0,right:((w as i64*2540)/dx as i64).max(1) as i32,bottom:((h as i64*2540)/dy as i64).max(1) as i32}; let dc=CreateEnhMetaFileW(printer_dc,null(),&frame,null()); if dc.is_null(){return Err("Could not create the preview.");}
    let result=capture_render_config(body).and_then(|cfg| draw_label(dc,&cfg,(w,h,dx,dy),false)); let emf=CloseEnhMetaFile(dc); if let Err(e)=result {if !emf.is_null(){DeleteEnhMetaFile(emf);} return Err(e);} if emf.is_null(){return Err("Could not finish the preview.");}
    if !PREVIEW_WINDOW.is_null() {DestroyWindow(PREVIEW_WINDOW);} let instance=GetModuleHandleW(null_mut()); let class=wide("DymoLabelPreview"); if !PREVIEW_REGISTERED {let wc=WndClass {style:3,proc_:Some(preview_proc),cls_extra:0,wnd_extra:0,instance,icon:null_mut(),cursor:LoadCursorW(null_mut(),32512 as *const u16),background:6 as H,menu:null_mut(),class:class.as_ptr()}; if RegisterClassW(&wc)==0 {DeleteEnhMetaFile(emf); return Err("Could not register the preview window.");} PREVIEW_REGISTERED=true;}
    PREVIEW_ASPECT=(w as f64*dy as f64)/(h as f64*dx as f64); PREVIEW_EMF=emf; let title=wide("Label preview (approximate)"); let window=CreateWindowExW(0,class.as_ptr(),title.as_ptr(),0x10cf0000,0x80000000u32 as i32,0x80000000u32 as i32,800,540,owner,null_mut(),instance,null_mut()); if window.is_null(){DeleteEnhMetaFile(emf); PREVIEW_EMF=null_mut(); return Err("Could not open the preview window.");} PREVIEW_WINDOW=window; Ok(())
}

