#[repr(C)] struct MinMaxInfo { reserved:Point, max_size:Point, max_pos:Point, min_track:Point, max_track:Point }
#[link(name="user32")] extern "system" { fn SetTimer(w:H,id:usize,ms:u32,cb:*const c_void)->usize; fn KillTimer(w:H,id:usize)->i32; fn InvalidateRect(w:H,r:*const Rect,erase:i32)->i32; }
#[link(name="gdi32")] extern "system" { fn OffsetViewportOrgEx(dc:H,x:i32,y:i32,prev:*mut Point)->i32; fn IntersectClipRect(dc:H,left:i32,top:i32,right:i32,bottom:i32)->i32; }
static mut LIVE_HWND:H=null_mut(); static mut LIVE_DC:H=null_mut(); static mut LIVE_SIZE:i32=-1; static mut LIVE_ORIENT:i32=-1; static mut LIVE_PRINTER:String=String::new(); static mut LIVE_ERROR:&str="Loading preview...";
unsafe fn live_page_rect(w:H)->Rect {
    let mut c=Rect {left:0,top:0,right:0,bottom:0}; GetClientRect(w,&mut c);
    let aw=(c.right-c.left-32).max(1); let ah=(c.bottom-c.top-32).max(1);
    let mut ww=aw; let mut hh=(ww as f64/PREVIEW_ASPECT).round() as i32;
    if hh>ah {hh=ah; ww=(hh as f64*PREVIEW_ASPECT).round() as i32;}
    let x=(c.right-ww)/2; let y=(c.bottom-hh)/2;
    Rect {left:x,top:y,right:x+ww,bottom:y+hh}
}
unsafe extern "system" fn live_proc(w:H,m:u32,a:usize,b:isize)->isize {
    match m {
        0x000f => { let mut p:PaintInfo=zeroed(); let dc=BeginPaint(w,&mut p); if !dc.is_null() {
            let mut c=Rect {left:0,top:0,right:0,bottom:0}; GetClientRect(w,&mut c); let bg=CreateSolidBrush(col_live_bg()); FillRect(dc,&c,bg); DeleteObject(bg);
            if !PREVIEW_EMF.is_null() {
                let r=live_page_rect(w);
                let sh=CreateSolidBrush(col_shadow()); let sr=Rect {left:r.left+4,top:r.top+5,right:r.right+4,bottom:r.bottom+5}; FillRect(dc,&sr,sh); DeleteObject(sh);
                FillRect(dc,&r,GetStockObject(0)); PlayEnhMetaFile(dc,PREVIEW_EMF,&r);
                image_draw_live(dc,&r);
                let br=CreateSolidBrush(col_border()); FrameRect(dc,&r,br); DeleteObject(br);
            } else { let mut r=Rect {left:16,top:20,right:(c.right-16).max(17),bottom:(c.bottom-20).max(21)}; let msg=wide(LIVE_ERROR); SetBkMode(dc,1); DrawTextW(dc,msg.as_ptr(),(msg.len()-1) as i32,&mut r,0x10|0x800|1); }
            EndPaint(w,&p); } 0 }
        0x0201 => {
            let x=(b & 0xffff) as i16 as i32;
            let y=((b >> 16) & 0xffff) as i16 as i32;
            if image_mouse_down(w,x,y) { 0 } else { DefWindowProcW(w,m,a,b) }
        }
        0x0200 => {
            let x=(b & 0xffff) as i16 as i32;
            let y=((b >> 16) & 0xffff) as i16 as i32;
            if image_mouse_move(w,x,y) { 0 } else { DefWindowProcW(w,m,a,b) }
        }
        0x0202 => { image_mouse_up(w); 0 }
        _ => DefWindowProcW(w,m,a,b),
    }
}
unsafe fn live_create(owner:H,inst:H) {
    let class=wide("DymoLivePreview"); let wc=WndClass {style:3,proc_:Some(live_proc),cls_extra:0,wnd_extra:0,instance:inst,icon:null_mut(),cursor:LoadCursorW(null_mut(),32512 as *const u16),background:6 as H,menu:null(),class:class.as_ptr()}; if RegisterClassW(&wc)==0 {return;}
    LIVE_HWND=CreateWindowExW(0,class.as_ptr(),wide("").as_ptr(),0x50000000,0,0,1,1,owner,null_mut(),inst,null_mut()); live_schedule(owner);
}
unsafe fn live_schedule(owner:H) { if !LIVE_HWND.is_null() {SetTimer(owner,1,300,null());} }
unsafe fn live_destroy(owner:H) {KillTimer(owner,1); if !LIVE_DC.is_null() {DeleteDC(LIVE_DC); LIVE_DC=null_mut();} if !PREVIEW_EMF.is_null() {DeleteEnhMetaFile(PREVIEW_EMF); PREVIEW_EMF=null_mut();} LIVE_HWND=null_mut(); }
unsafe fn live_make_dc(owner:H)->Result<H,&'static str> {
    if PRINTER_NAME.is_empty() { return Err("Preview unavailable: no printer installed."); }
    let mut name=printer_wide(); let mut printer:H=null_mut(); if OpenPrinterW(name.as_mut_ptr(),&mut printer,null_mut())==0 {return Err("Preview unavailable: selected printer not found.");}
    let result=(|| -> Result<H,&'static str> {
        let size=DocumentPropertiesW(owner,printer,name.as_mut_ptr(),null_mut(),null_mut(),0); if size<=0||size>1048576 {return Err("Could not read printer settings.");}
        let len=size as usize; let mut mode=vec![0u32;(len+3)/4]; if DocumentPropertiesW(owner,printer,name.as_mut_ptr(),mode.as_mut_ptr().cast(),null_mut(),2)!=1 {return Err("Could not load printer defaults.");}
        if settings_printer_matches() { if let Some(bytes)=settings_path().and_then(|p|std::fs::read(p).ok()).filter(|b|b.len()==len) {let mut old=vec![0u32;(len+3)/4]; std::ptr::copy_nonoverlapping(bytes.as_ptr(),old.as_mut_ptr().cast::<u8>(),len); if DocumentPropertiesW(owner,printer,name.as_mut_ptr(),mode.as_mut_ptr().cast(),old.as_mut_ptr().cast(),10)!=1 {DocumentPropertiesW(owner,printer,name.as_mut_ptr(),mode.as_mut_ptr().cast(),null_mut(),2);}} }
        let mut input=mode.clone(); if !apply_paper(&mut input,len) {return Err("Choose a valid label size.");} if DocumentPropertiesW(owner,printer,name.as_mut_ptr(),mode.as_mut_ptr().cast(),input.as_mut_ptr().cast(),10)!=1 {return Err("The driver rejected this label size or orientation.");}
        let driver=wide("WINSPOOL"); let dc=CreateDCW(driver.as_ptr(),name.as_ptr(),null(),mode.as_ptr().cast()); if dc.is_null() {Err("Could not create preview context.")} else {Ok(dc)}
    })(); ClosePrinter(printer); result
}
unsafe fn live_build_emf(dc:H,cfg:&RenderConfig)->Result<(H,f64),&'static str> {
    let (w,h,dx,dy)=label_metrics(dc); if w<=0||h<=0||dx<=0||dy<=0 {return Err("The printer did not report a usable label area.");}
    let pw=GetDeviceCaps(dc,110); let ph=GetDeviceCaps(dc,111);
    let ox=GetDeviceCaps(dc,112); let oy=GetDeviceCaps(dc,113);
    let (pw,ph,ox,oy)=if pw>=w&&ph>=h&&pw>0&&ph>0 {(pw,ph,ox.max(0),oy.max(0))} else {(w,h,0,0)};
    let frame=Rect {left:0,top:0,right:((pw as i64*2540)/dx as i64).max(1) as i32,bottom:((ph as i64*2540)/dy as i64).max(1) as i32}; let meta=CreateEnhMetaFileW(dc,null(),&frame,null()); if meta.is_null() {return Err("Could not create preview.");}
    if ox>0||oy>0 { OffsetViewportOrgEx(meta,ox,oy,null_mut()); }
    IntersectClipRect(meta,0,0,w,h);
    let result=draw_label(meta,cfg,(w,h,dx,dy),false); let emf=CloseEnhMetaFile(meta); if let Err(e)=result {if !emf.is_null(){DeleteEnhMetaFile(emf);} return Err(e);} if emf.is_null() {return Err("Could not finish preview.");} Ok((emf,(pw as f64/dx as f64)/(ph as f64/dy as f64)))
}
unsafe fn live_refresh(owner:H) {
    let size=cb_sel(SIZE_BOX); let orient=cb_sel(ORIENT_BOX); let pr=PRINTER_NAME.clone(); if size!=LIVE_SIZE||orient!=LIVE_ORIENT||pr!=LIVE_PRINTER {if !LIVE_DC.is_null(){DeleteDC(LIVE_DC); LIVE_DC=null_mut();} LIVE_SIZE=size; LIVE_ORIENT=orient; LIVE_PRINTER=pr;}
    let result=(|| -> Result<(H,f64),&'static str> { if LIVE_DC.is_null() {LIVE_DC=live_make_dc(owner)?;} let n=GetWindowTextLengthW(EDIT); let mut body=vec![0u16;(n.max(0) as usize)+1]; let got=GetWindowTextW(EDIT,body.as_mut_ptr(),body.len() as i32); body.truncate(got.max(0) as usize); let cfg=capture_render_config(&body)?; live_build_emf(LIVE_DC,&cfg) })();
    if !PREVIEW_EMF.is_null(){DeleteEnhMetaFile(PREVIEW_EMF); PREVIEW_EMF=null_mut();} match result { Ok((emf,aspect)) => {PREVIEW_EMF=emf; PREVIEW_ASPECT=aspect;}, Err(e) => LIVE_ERROR=e } if !LIVE_HWND.is_null(){InvalidateRect(LIVE_HWND,null(),1);}
}
