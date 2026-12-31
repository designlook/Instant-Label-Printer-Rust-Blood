#[repr(C)]
struct GalleryDraw { kind:u32, id:u32, item:u32, action:u32, state:u32, hwnd:H, dc:H, rect:Rect, data:usize }
#[link(name="user32")] extern "system" { fn DrawFocusRect(dc:H,r:*const Rect)->i32; }
#[link(name="gdi32")] extern "system" { fn MoveToEx(dc:H,x:i32,y:i32,p:*mut Point)->i32; fn LineTo(dc:H,x:i32,y:i32)->i32; }
static mut GAL: [H;9] = [null_mut();9];
static mut FONT_MINUS: [H;3] = [null_mut();3];
static mut FONT_PLUS: [H;3] = [null_mut();3];
unsafe fn gallery_create(w:H,inst:H) {
    ShowWindow(SPLIT_BOX,0);
    let names=["Thirds","Quarter / half / quarter","Fifth / three fifths / fifth","Half / quarter / quarter","Quarter / quarter / half","Single body","Top / footer halves","Top third / footer two thirds","Top two thirds / footer third"];
    for i in 0..9 { GAL[i]=child(w,"BUTTON",names[i],0x0001000b,130+i,inst); }
    for i in 0..3 { FONT_MINUS[i]=child(w,"BUTTON","-",0x00010000,140+2*i,inst); FONT_PLUS[i]=child(w,"BUTTON","+",0x00010000,141+2*i,inst); }
}
unsafe fn gallery_layout(content:i32) {
    let cw=((content-24)/5).max(1);
    for i in 0..9 { MoveWindow(GAL[i],20+(i%5) as i32*(cw+6),214+(i/5) as i32*50,cw,44,1); }
}
unsafe fn gallery_invalidate() { for h in GAL { if !h.is_null() { InvalidateRect(h,null(),1); } } }
unsafe fn gallery_command(a:usize) {
    let id=a & 0xffff;
    if (130..=138).contains(&id) && (a>>16)==0 { SendMessageW(SPLIT_BOX,0x14e,id-130,0); sync_valign_controls(); gallery_invalidate(); ui_apply_template(); if APP_READY && layout_values().is_some() { save_layout(); } }
    if (140..=145).contains(&id) && (a>>16)==0 { sync_sec_fonts(); let i=(id-140)/2; let delta=if id%2==0 {-10} else {10}; SEC_PT[i]=(SEC_PT[i]+delta).clamp(60,1200); save_sec_fonts(); update_sec_button(i); }
    if id==104 || id==105 { gallery_invalidate(); }
}
unsafe fn gallery_draw(b:isize)->bool {
    if b==0 { return false; } let d=&*(b as *const GalleryDraw); if !(130..=138).contains(&d.id) { return false; }
    let i=(d.id-130) as i32; let r=&d.rect; let dc=d.dc; let selected=cb_sel(SPLIT_BOX)==i;
    let bg=CreateSolidBrush(if selected {col_accent_soft()} else {0x00FFFFFF});
    FillRect(dc,r,bg); DeleteObject(bg);
    if selected {
        let pen=CreatePen(0,2,col_accent()); let oldp=SelectObject(dc,pen); let oldb=SelectObject(dc,GetStockObject(5));
        Rectangle(dc,r.left+1,r.top+1,r.right-1,r.bottom-1);
        SelectObject(dc,oldb); SelectObject(dc,oldp); DeleteObject(pen);
    } else {
        let br=CreateSolidBrush(col_tile_border()); FrameRect(dc,r,br); DeleteObject(br);
    }
    let mut dx=1i32; let mut dy=1i32; if let Some(pi)=selected_paper_index(cb_sel(SIZE_BOX)) { if let Some(p)=PAPERS.get(pi) { dx=p.dim.x.max(1); dy=p.dim.y.max(1); } }
    if cb_sel(ORIENT_BOX)==1 { std::mem::swap(&mut dx,&mut dy); }
    let mw=(r.right-r.left-12).max(2); let mh=(r.bottom-r.top-10).max(2); let h=mh.min(((mw as i64*dy as i64)/(dx as i64)).max(2) as i32); let w=((h as i64*dx as i64)/(dy as i64)).max(2).min(mw as i64) as i32;
    let x=r.left+(r.right-r.left-w)/2; let y=r.top+(r.bottom-r.top-h)/2;
    let page=Rect{left:x,top:y,right:x+w,bottom:y+h};
    let ppen=CreatePen(0,1,if selected {col_accent_dark()} else {col_tile_ink()}); let oldpp=SelectObject(dc,ppen); let oldpb=SelectObject(dc,GetStockObject(5));
    Rectangle(dc,page.left,page.top,page.right,page.bottom);
    let dpen=CreatePen(0,1,col_tile_dash()); let olddp=SelectObject(dc,dpen);
    let bounds:Vec<(i32,i32)>=match i { 0=>vec![(1,3),(2,3)],1=>vec![(1,4),(3,4)],2=>vec![(1,5),(4,5)],3=>vec![(1,2),(3,4)],4=>vec![(1,4),(1,2)],5=>vec![],6=>vec![(1,2)],7=>vec![(1,3)],_=>vec![(2,3)] };
    for (num,den) in bounds { let yy=y+h*num/den; let mut xx=x+1; while xx<x+w-1 { MoveToEx(dc,xx,yy,null_mut()); LineTo(dc,(xx+3).min(x+w-1),yy); xx+=6; } }
    SelectObject(dc,olddp); DeleteObject(dpen); SelectObject(dc,oldpb); SelectObject(dc,oldpp); DeleteObject(ppen);
    if d.state & 0x10 != 0 { let f=Rect{left:r.left+4,top:r.top+4,right:r.right-4,bottom:r.bottom-4}; DrawFocusRect(dc,&f); }
    true
}

