#[link(name = "gdi32")]
extern "system" {
    fn CreatePen(style: i32, width: i32, color: u32) -> H;
    fn Rectangle(dc: H, left: i32, top: i32, right: i32, bottom: i32) -> i32;
}
#[derive(Clone)]
struct RenderConfig {
    border: bool,
    padding: f64,
    thickness: f64,
    split: i32,
    uses: [bool; 3],
    texts: [Vec<u16>; 3],
    qr_on: [bool; 3],
    date_pos: i32,
    date: Vec<u16>,
    margin: [f64; 4],
    v_offset: f64,
    images: Vec<ImageSpec>,
    sec_font: [LogFont; 3],
    sec_pt: [i32; 3],
    font: LogFont,
    alignment: i32,
    valign: [i32; 3],
}
fn alignment_flags_for(alignment: i32) -> u32 {
    match alignment {
        0 => 0,
        2 => 2,
        _ => 1,
    }
}
unsafe fn label_metrics(dc: H) -> (i32, i32, i32, i32) {
    (
        GetDeviceCaps(dc, 8),
        GetDeviceCaps(dc, 10),
        GetDeviceCaps(dc, 88),
        GetDeviceCaps(dc, 90),
    )
}
unsafe fn capture_render_config(body: &[u16]) -> Result<RenderConfig, &'static str> {
    let (border, padding, thickness) = layout_values()
        .ok_or("Padding must be 0 to 0.5 inches and border width 0.1 to 12 points.")?;
    let split = cb_sel(SPLIT_BOX);
    let uses = template_uses(split);
    let mut texts = [field_text(TOP_EDIT), body.to_vec(), field_text(FOOT_EDIT)];
    for i in 0..3 {
        if !uses[i] {
            texts[i].clear();
        }
    }
    let qr_on = [qr_enabled(0), qr_enabled(1), qr_enabled(2)];
    let date_pos = cb_sel(DATE_BOX).clamp(0, 6);
    let date = if date_pos > 0 {
        today_text()
    } else {
        Vec::new()
    };
    let margin = margin_values().ok_or("Page margins must be numbers from 0 to 5 inches.")?;
    let v_offset = v_offset_value().ok_or("V offset must be a number from -1 to 1 inch.")?;
    let template = split.clamp(0, 8) as usize;
    Ok(RenderConfig {
        border,
        padding,
        thickness,
        split,
        uses,
        texts,
        qr_on,
        date_pos,
        date,
        margin,
        v_offset,
        images: image_specs(),
        sec_font: [SEC_FONT[0], SEC_FONT[1], SEC_FONT[2]],
        sec_pt: [SEC_PT[0], SEC_PT[1], SEC_PT[2]],
        font: FONT,
        alignment: ALIGNMENT,
        valign: VALIGN[template],
    })
}
unsafe fn render_label(dc: H, body: &[u16]) -> Result<(), &'static str> {
    let cfg = capture_render_config(body)?;
    render_label_cfg(dc, &cfg)
}
unsafe fn render_label_cfg(dc: H, cfg: &RenderConfig) -> Result<(), &'static str> {
    let metrics = label_metrics(dc);
    draw_label(dc, cfg, metrics, true)
}
unsafe fn measure_section_text(dc: H, lf: &LogFont, text: &[u16], aw: i32, format: u32) -> Option<(i32, i32)> {
    let f = CreateFontIndirectW(lf);
    if f.is_null() {
        return None;
    }
    let prev = SelectObject(dc, f);
    if prev.is_null() || prev as isize == -1 {
        DeleteObject(f);
        return None;
    }
    let mut r = Rect {
        left: 0,
        top: 0,
        right: aw,
        bottom: 0,
    };
    let h = DrawTextW(
        dc,
        text.as_ptr(),
        text.len() as i32,
        &mut r,
        format | 0x400,
    );
    let tw = r.right - r.left;
    SelectObject(dc, prev);
    DeleteObject(f);
    if h > 0 {
        Some((tw, h))
    } else {
        None
    }
}
unsafe fn section_text_fits(
    dc: H,
    cfg: &RenderConfig,
    i: usize,
    text: &[u16],
    aw: i32,
    avail_h: i32,
    py: i32,
    format: u32,
    dy: i32,
    pt: i32,
    quality: u8,
) -> bool {
    let mut lf = cfg.sec_font[i];
    lf.height = -((pt * dy + 360) / 720).max(1);
    lf.width = 0;
    lf.quality = quality;
    match measure_section_text(dc, &lf, text, aw, format) {
        Some((tw, h)) => tw <= aw && h + 2 * py <= avail_h,
        None => false,
    }
}
unsafe fn fit_section_font(
    dc: H,
    cfg: &RenderConfig,
    i: usize,
    text: &[u16],
    aw: i32,
    avail_h: i32,
    py: i32,
    format: u32,
    dy: i32,
    quality: u8,
) -> Result<i32, &'static str> {
    let max_pt = cfg.sec_pt[i];
    if section_text_fits(dc, cfg, i, text, aw, avail_h, py, format, dy, max_pt, quality) {
        return Ok(max_pt);
    }
    let min_pt = 60;
    if !section_text_fits(dc, cfg, i, text, aw, avail_h, py, format, dy, min_pt, quality) {
        return Err("Text does not fit its section even at the smallest font size. Reduce the text or padding, or choose a different split.");
    }
    let mut lo = min_pt;
    let mut hi = max_pt - 1;
    let mut best = min_pt;
    while lo <= hi {
        let mid = lo + (hi - lo) / 2;
        if section_text_fits(dc, cfg, i, text, aw, avail_h, py, format, dy, mid, quality) {
            best = mid;
            lo = mid + 1;
        } else {
            hi = mid - 1;
        }
    }
    Ok(best)
}
unsafe fn draw_label(
    dc: H,
    cfg: &RenderConfig,
    metrics: (i32, i32, i32, i32),
    printing: bool,
) -> Result<(), &'static str> {
    let (width, height, dx, dy) = metrics;
    if width <= 0 || height <= 0 || dx <= 0 || dy <= 0 {
        return Err("The printer did not report a usable label area.");
    }
    let (border, padding, thickness) = (cfg.border, cfg.padding, cfg.thickness);
    let texts = &cfg.texts;
    let mut qrs: [Option<QrCode>; 3] = [None, None, None];
    for i in 0..3 {
        let text = String::from_utf16_lossy(&texts[i]);
        if cfg.qr_on[i] && !text.trim().is_empty() {
            qrs[i] = Some(qr_encode(text.trim())?);
        }
    }
    let (cuts, den) = match cfg.split {
        0 => ([0, 1, 2, 3], 3),
        1 => ([0, 1, 3, 4], 4),
        2 => ([0, 1, 4, 5], 5),
        3 => ([0, 2, 3, 4], 4),
        4 => ([0, 1, 2, 4], 4),
        5 => ([0, 0, 1, 1], 1),
        6 => ([0, 1, 1, 2], 2),
        7 => ([0, 1, 1, 3], 3),
        8 => ([0, 2, 2, 3], 3),
        _ => ([0, 1, 3, 4], 4),
    };
    let date_pos = cfg.date_pos;
    let date = &cfg.date;
    let mx = 0;
    let my = 0;
    let v_off = (cfg.v_offset * dy as f64).round() as i32;
    let margin = cfg.margin;
    let left_edge = mx + (margin[2] * dx as f64).round() as i32;
    let right_edge = width - mx - (margin[3] * dx as f64).round() as i32;
    let top_edge = my + v_off + (margin[0] * dy as f64).round() as i32;
    let bottom_edge = height - my + v_off - (margin[1] * dy as f64).round() as i32;
    if left_edge >= right_edge || top_edge >= bottom_edge {
        return Err("Page margins leave no printable area.");
    }
    let penw = if border {
        ((thickness * dy as f64 / 72.0).round() as i32).max(1)
    } else {
        0
    };
    let px = if border {
        (padding * dx as f64).round() as i32 + penw
    } else {
        0
    };
    let py = if border {
        (padding * dy as f64).round() as i32 + penw
    } else {
        0
    };
    let left = left_edge + px;
    let right = right_edge - px;
    let aw = right - left;
    if aw <= 0 {
        return Err("The border or padding leaves no printable space.");
    }
    let format = 0x10 | 0x800 | 0x2000 | alignment_flags_for(cfg.alignment);
    let ah = bottom_edge - top_edge;
    if ah <= 0 {
        return Err("Page margins leave no printable area.");
    }
    let mut fitted_pt = cfg.sec_pt;
    let font_quality: u8 = if printing { 3 } else { 0 };
    for i in 0..3 {
        if qrs[i].is_some() || String::from_utf16_lossy(&texts[i]).trim().is_empty() {
            continue;
        }
        let y1 = top_edge + ah * cuts[i] / den;
        let y2 = top_edge + ah * cuts[i + 1] / den;
        fitted_pt[i] = fit_section_font(dc, cfg, i, &texts[i], aw, y2 - y1, py, format, dy, font_quality)?;
    }
    let mut fonts: [H; 4] = [null_mut(); 4];
    for i in 0..3 {
        let mut lf = cfg.sec_font[i];
        lf.height = -((fitted_pt[i] * dy + 360) / 720).max(1);
        lf.width = 0;
        lf.quality = font_quality;
        fonts[i] = CreateFontIndirectW(&lf);
        if fonts[i].is_null() {
            for f in fonts {
                if !f.is_null() {
                    DeleteObject(f);
                }
            }
            return Err("Could not create a section font.");
        }
    }
    if date_pos > 0 {
        let mut lf = cfg.font;
        lf.face = [0; 32];
        for (i, c) in "Segoe UI".encode_utf16().enumerate() {
            lf.face[i] = c;
        }
        lf.height = -((10 * dy + 48) / 96).max(1);
        lf.width = 0;
        lf.weight = 700;
        lf.italic = 0;
        lf.underline = 0;
        lf.strikeout = 0;
        lf.quality = font_quality;
        fonts[3] = CreateFontIndirectW(&lf);
        if fonts[3].is_null() {
            for f in fonts {
                if !f.is_null() {
                    DeleteObject(f);
                }
            }
            return Err("Could not create the date font.");
        }
    }
    let old = SelectObject(dc, fonts[0]);
    if old.is_null() || old as isize == -1 {
        for f in fonts {
            if !f.is_null() {
                DeleteObject(f);
            }
        }
        return Err("Could not select a font.");
    }
    let result = (|| -> Result<(), &'static str> {
        let mut date_box = (0, 0, 0, 0);
        if date_pos > 0 {
            let prev = SelectObject(dc, fonts[3]);
            if prev.is_null() || prev as isize == -1 {
                return Err("Could not select the date font.");
            }
            let mut r = Rect {
                left: 0,
                top: 0,
                right: right_edge - left_edge,
                bottom: 0,
            };
            let dh = DrawTextW(
                dc,
                date.as_ptr(),
                date.len() as i32,
                &mut r,
                0x20 | 0x800 | 0x400,
            );
            let dw = r.right - r.left;
            if dh <= 0 || dw > right_edge - left_edge || dh > bottom_edge - top_edge {
                return Err("The date does not fit this label.");
            }
            let x = match date_pos {
                1 | 6 => left_edge,
                2 | 5 => (left_edge + right_edge - dw) / 2,
                _ => right_edge - dw,
            };
            let y = if date_pos <= 3 {
                top_edge
            } else {
                bottom_edge - dh
            };
            date_box = (x, y, dw, dh);
        }
        let mut boxes = [(0i32, 0i32, 0i32, 0i32); 3];
        for i in 0..3 {
            if String::from_utf16_lossy(&texts[i]).trim().is_empty() {
                continue;
            }
            let y1 = top_edge + ah * cuts[i] / den;
            let y2 = top_edge + ah * cuts[i + 1] / den;
            if let Some(qr) = &qrs[i] {
                let total = qr.size as i32 + 8;
                let avail = aw.min(y2 - y1 - 2 * py);
                if avail < total {
                    return Err("QR code does not fit its section. Use a larger section, less padding, or a different split.");
                }
                let target = (fitted_pt[i] as f64 * 3.0 * dy as f64 / 720.0).round() as i32;
                let side = avail.min(target);
                let module = (side / total).max(1);
                let drawn = module * total;
                let y = match cfg.valign[i] {
                    0 => y1 + py,
                    2 => y2 - py - drawn,
                    _ => y1 + (y2 - y1 - drawn) / 2,
                };
                let x = match cfg.alignment {
                    0 => left,
                    2 => right - drawn,
                    _ => left + (aw - drawn) / 2,
                };
                boxes[i] = (x, y, drawn, drawn);
                continue;
            }
            let prev = SelectObject(dc, fonts[i]);
            if prev.is_null() || prev as isize == -1 {
                return Err("Could not select a section font.");
            }
            let mut r = Rect {
                left: 0,
                top: 0,
                right: aw,
                bottom: 0,
            };
            let h = DrawTextW(
                dc,
                texts[i].as_ptr(),
                texts[i].len() as i32,
                &mut r,
                format | 0x400,
            );
            let tw = r.right - r.left;
            if h <= 0 || tw > aw || h + 2 * py > y2 - y1 {
                return Err("Text does not fit its section. Use a smaller font, less text, less padding, or a different split.");
            }
            let y = match cfg.valign[i] {
                0 => y1 + py,
                2 => y2 - py - h,
                _ => y1 + (y2 - y1 - h) / 2,
            };
            let x = match cfg.alignment {
                0 => left,
                2 => right - tw,
                _ => left + (aw - tw) / 2,
            };
            boxes[i] = (x, y, tw, h);
        }
        if date_pos > 0 {
            let (x, y, w, h) = date_box;
            let gx = (dx / 96).max(1);
            let gy = (dy / 96).max(1);
            for (bx, by, bw, bh) in boxes {
                if bh > 0
                    && bx - px < x + w + gx
                    && bx + bw + px > x - gx
                    && by - py < y + h + gy
                    && by + bh + py > y - gy
                {
                    return Err(
                        "Date overlaps a section. Move the date or adjust text or alignment.",
                    );
                }
            }
        }
        SetBkMode(dc, 1);
        SetTextColor(dc, 0);
        if printing {
            let title = wide(APP_NAME);
            let doc = DocInfo {
                size: std::mem::size_of::<DocInfo>() as i32,
                name: title.as_ptr(),
                output: null(),
                datatype: null(),
                flags: 0,
            };
            if StartDocW(dc, &doc) <= 0 {
                return Err("Could not start the print job.");
            }
            if StartPage(dc) <= 0 {
                AbortDoc(dc);
                return Err("Could not start the label page.");
            }
        }
        let pen = if border {
            CreatePen(0, penw, 0)
        } else {
            null_mut()
        };
        if border && pen.is_null() {
            if printing {
                AbortDoc(dc);
            }
            return Err("Could not create the border.");
        }
        let oldpen = if border {
            SelectObject(dc, pen)
        } else {
            null_mut()
        };
        let oldbrush = if border {
            SelectObject(dc, GetStockObject(5))
        } else {
            null_mut()
        };
        let mut ok = true;
        for i in 0..3 {
            let (x, y, tw, h) = boxes[i];
            if h == 0 {
                continue;
            }
            SelectObject(dc, fonts[i]);
            if border
                && Rectangle(
                    dc,
                    x - px + penw,
                    y - py + penw,
                    x + tw + px - penw,
                    y + h + py - penw,
                ) == 0
            {
                ok = false;
            }
            if let Some(qr) = &qrs[i] {
                let total = qr.size as i32 + 8;
                let module = tw / total;
                let ox = x + 4 * module;
                let oy = y + 4 * module;
                let brush = GetStockObject(4);
                for row in 0..qr.size {
                    let mut col = 0;
                    while col < qr.size {
                        if qr.modules[row * qr.size + col] {
                            let start = col;
                            while col < qr.size && qr.modules[row * qr.size + col] {
                                col += 1;
                            }
                            let ry = oy + row as i32 * module;
                            let r = Rect {
                                left: ox + start as i32 * module,
                                top: ry,
                                right: ox + col as i32 * module,
                                bottom: ry + module,
                            };
                            if FillRect(dc, &r, brush) == 0 {
                                ok = false;
                            }
                        } else {
                            col += 1;
                        }
                    }
                }
            } else {
                let mut r = Rect {
                    left,
                    top: y,
                    right,
                    bottom: y + h,
                };
                if DrawTextW(dc, texts[i].as_ptr(), texts[i].len() as i32, &mut r, format) <= 0 {
                    ok = false;
                }
            }
        }
        if border {
            SelectObject(dc, oldbrush);
            SelectObject(dc, oldpen);
            DeleteObject(pen);
        }
        if date_pos > 0 {
            SelectObject(dc, fonts[3]);
            let (x, y, dw, dh) = date_box;
            let mut r = Rect {
                left: x,
                top: y,
                right: x + dw,
                bottom: y + dh,
            };
            if DrawTextW(dc, date.as_ptr(), date.len() as i32, &mut r, 0x20 | 0x800) <= 0 {
                ok = false;
            }
        }
        if printing && !cfg.images.is_empty() {
            for img in cfg.images.iter() {
                if !image_draw_print(dc, &img.path, img.x, img.y, img.w, width, height) {
                    ok = false;
                }
            }
        }
        if printing {
            if ok && EndPage(dc) > 0 && EndDoc(dc) > 0 {
                Ok(())
            } else {
                AbortDoc(dc);
                Err("The print job could not be submitted. Check the printer and its queue.")
            }
        } else if ok {
            Ok(())
        } else {
            Err("Could not draw the preview.")
        }
    })();
    SelectObject(dc, old);
    for f in fonts {
        if !f.is_null() {
            DeleteObject(f);
        }
    }
    result
}

