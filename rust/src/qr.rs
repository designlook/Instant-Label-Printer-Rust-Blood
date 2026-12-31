pub struct QrCode {
    pub size: usize,
    pub modules: Vec<bool>,
}

struct QrSpec {
    data_cw: usize,
    ec_per_block: usize,
    blocks1: usize,
    data1: usize,
    blocks2: usize,
    data2: usize,
}

const QR_VERSIONS: [QrSpec; 10] = [
    QrSpec { data_cw: 16, ec_per_block: 10, blocks1: 1, data1: 16, blocks2: 0, data2: 0 },
    QrSpec { data_cw: 28, ec_per_block: 16, blocks1: 1, data1: 28, blocks2: 0, data2: 0 },
    QrSpec { data_cw: 44, ec_per_block: 26, blocks1: 1, data1: 44, blocks2: 0, data2: 0 },
    QrSpec { data_cw: 64, ec_per_block: 18, blocks1: 2, data1: 32, blocks2: 0, data2: 0 },
    QrSpec { data_cw: 86, ec_per_block: 24, blocks1: 2, data1: 43, blocks2: 0, data2: 0 },
    QrSpec { data_cw: 108, ec_per_block: 16, blocks1: 4, data1: 27, blocks2: 0, data2: 0 },
    QrSpec { data_cw: 124, ec_per_block: 18, blocks1: 4, data1: 31, blocks2: 0, data2: 0 },
    QrSpec { data_cw: 154, ec_per_block: 22, blocks1: 2, data1: 38, blocks2: 2, data2: 39 },
    QrSpec { data_cw: 182, ec_per_block: 22, blocks1: 3, data1: 36, blocks2: 2, data2: 37 },
    QrSpec { data_cw: 216, ec_per_block: 26, blocks1: 4, data1: 43, blocks2: 1, data2: 44 },
];

const QR_ALIGN_POS: [&[i32]; 10] = [
    &[],
    &[6, 18],
    &[6, 22],
    &[6, 26],
    &[6, 30],
    &[6, 34],
    &[6, 22, 38],
    &[6, 24, 42],
    &[6, 26, 46],
    &[6, 28, 50],
];

#[derive(Clone)]
struct QrMatrix {
    size: usize,
    modules: Vec<bool>,
    is_function: Vec<bool>,
}

impl QrMatrix {
    fn new(size: usize) -> QrMatrix {
        QrMatrix {
            size,
            modules: vec![false; size * size],
            is_function: vec![false; size * size],
        }
    }
    fn set_function(&mut self, x: i32, y: i32, dark: bool) {
        if x >= 0 && y >= 0 && (x as usize) < self.size && (y as usize) < self.size {
            let i = y as usize * self.size + x as usize;
            self.modules[i] = dark;
            self.is_function[i] = true;
        }
    }
}

fn qr_push_bits(bits: &mut Vec<bool>, value: u32, count: usize) {
    for i in (0..count).rev() {
        bits.push((value >> i) & 1 != 0);
    }
}

fn qr_gf_mul(mut a: u8, mut b: u8) -> u8 {
    let mut r = 0u8;
    while b != 0 {
        if b & 1 != 0 {
            r ^= a;
        }
        let high = a & 0x80 != 0;
        a <<= 1;
        if high {
            a ^= 0x1d;
        }
        b >>= 1;
    }
    r
}

fn qr_rs_generator(degree: usize) -> Vec<u8> {
    let mut poly = vec![1u8];
    let mut root = 1u8;
    for _ in 0..degree {
        let mut next = vec![0u8; poly.len() + 1];
        for (i, &c) in poly.iter().enumerate() {
            next[i] ^= c;
            next[i + 1] ^= qr_gf_mul(c, root);
        }
        poly = next;
        root = qr_gf_mul(root, 2);
    }
    poly
}

fn qr_rs_remainder(data: &[u8], gen: &[u8]) -> Vec<u8> {
    let degree = gen.len() - 1;
    let mut rem = vec![0u8; degree];
    for &byte in data {
        let factor = byte ^ rem[0];
        for i in 0..degree - 1 {
            rem[i] = rem[i + 1] ^ qr_gf_mul(gen[i + 1], factor);
        }
        rem[degree - 1] = qr_gf_mul(gen[degree], factor);
    }
    rem
}

fn qr_draw_finder(m: &mut QrMatrix, cx: i32, cy: i32) {
    for dy in -4i32..=4 {
        for dx in -4i32..=4 {
            let dist = dx.abs().max(dy.abs());
            m.set_function(cx + dx, cy + dy, dist != 2 && dist != 4);
        }
    }
}

fn qr_draw_alignment(m: &mut QrMatrix, cx: i32, cy: i32) {
    for dy in -2..=2 {
        for dx in -2..=2 {
            m.set_function(cx + dx, cy + dy, dx.abs().max(dy.abs()) != 1);
        }
    }
}

fn qr_draw_format(m: &mut QrMatrix, mask: u32) {
    let data = mask;
    let mut rem = data;
    for _ in 0..10 {
        rem = (rem << 1) ^ ((rem >> 9) * 0x537);
    }
    let bits = (data << 10 | rem) ^ 0x5412;
    let bit = |i: u32| (bits >> i) & 1 != 0;
    let size = m.size as i32;
    for i in 0..6u32 {
        m.set_function(8, i as i32, bit(i));
    }
    m.set_function(8, 7, bit(6));
    m.set_function(8, 8, bit(7));
    m.set_function(7, 8, bit(8));
    for i in 9..15u32 {
        m.set_function(14 - i as i32, 8, bit(i));
    }
    for i in 0..8u32 {
        m.set_function(size - 1 - i as i32, 8, bit(i));
    }
    for i in 8..15u32 {
        m.set_function(8, size - 15 + i as i32, bit(i));
    }
    m.set_function(8, size - 8, true);
}

fn qr_draw_version(m: &mut QrMatrix, version: usize) {
    if version < 7 {
        return;
    }
    let mut rem = version as u32;
    for _ in 0..12 {
        rem = (rem << 1) ^ ((rem >> 11) * 0x1f25);
    }
    let bits = (version as u32) << 12 | rem;
    for i in 0..18u32 {
        let bit = (bits >> i) & 1 != 0;
        let a = m.size as i32 - 11 + (i % 3) as i32;
        let b = (i / 3) as i32;
        m.set_function(a, b, bit);
        m.set_function(b, a, bit);
    }
}

fn qr_draw_codewords(m: &mut QrMatrix, codewords: &[u8]) {
    let size = m.size as i32;
    let total_bits = codewords.len() * 8;
    let mut i = 0usize;
    let mut right = size - 1;
    while right >= 1 {
        if right == 6 {
            right = 5;
        }
        for vert in 0..size {
            for j in 0..2 {
                let x = right - j;
                let upward = ((right + 1) & 2) == 0;
                let y = if upward { size - 1 - vert } else { vert };
                let idx = y as usize * m.size + x as usize;
                if !m.is_function[idx] && i < total_bits {
                    m.modules[idx] = (codewords[i >> 3] >> (7 - (i & 7))) & 1 != 0;
                    i += 1;
                }
            }
        }
        right -= 2;
    }
}

fn qr_mask_bit(mask: u32, x: i32, y: i32) -> bool {
    match mask {
        0 => (x + y) % 2 == 0,
        1 => y % 2 == 0,
        2 => x % 3 == 0,
        3 => (x + y) % 3 == 0,
        4 => (x / 3 + y / 2) % 2 == 0,
        5 => (x * y) % 2 + (x * y) % 3 == 0,
        6 => ((x * y) % 2 + (x * y) % 3) % 2 == 0,
        _ => ((x + y) % 2 + (x * y) % 3) % 2 == 0,
    }
}

fn qr_apply_mask(m: &mut QrMatrix, mask: u32) {
    for y in 0..m.size {
        for x in 0..m.size {
            let i = y * m.size + x;
            if !m.is_function[i] && qr_mask_bit(mask, x as i32, y as i32) {
                m.modules[i] = !m.modules[i];
            }
        }
    }
}

fn qr_penalty(m: &QrMatrix) -> i32 {
    let size = m.size;
    let at = |x: usize, y: usize| m.modules[y * size + x];
    let mut score = 0;
    for y in 0..size {
        let mut run = 1;
        for x in 1..size {
            if at(x, y) == at(x - 1, y) {
                run += 1;
            } else {
                if run >= 5 {
                    score += 3 + (run - 5) as i32;
                }
                run = 1;
            }
        }
        if run >= 5 {
            score += 3 + (run - 5) as i32;
        }
    }
    for x in 0..size {
        let mut run = 1;
        for y in 1..size {
            if at(x, y) == at(x, y - 1) {
                run += 1;
            } else {
                if run >= 5 {
                    score += 3 + (run - 5) as i32;
                }
                run = 1;
            }
        }
        if run >= 5 {
            score += 3 + (run - 5) as i32;
        }
    }
    for y in 0..size - 1 {
        for x in 0..size - 1 {
            let c = at(x, y);
            if c == at(x + 1, y) && c == at(x, y + 1) && c == at(x + 1, y + 1) {
                score += 3;
            }
        }
    }
    let p1 = [true, false, true, true, true, false, true, false, false, false, false];
    let p2 = [false, false, false, false, true, false, true, true, true, false, true];
    for y in 0..size {
        for x in 0..size.saturating_sub(10) {
            let mut m1 = true;
            let mut m2 = true;
            for k in 0..11 {
                let v = at(x + k, y);
                if v != p1[k] {
                    m1 = false;
                }
                if v != p2[k] {
                    m2 = false;
                }
            }
            if m1 {
                score += 40;
            }
            if m2 {
                score += 40;
            }
        }
    }
    for x in 0..size {
        for y in 0..size.saturating_sub(10) {
            let mut m1 = true;
            let mut m2 = true;
            for k in 0..11 {
                let v = at(x, y + k);
                if v != p1[k] {
                    m1 = false;
                }
                if v != p2[k] {
                    m2 = false;
                }
            }
            if m1 {
                score += 40;
            }
            if m2 {
                score += 40;
            }
        }
    }
    let dark = m.modules.iter().filter(|&&b| b).count() as i32;
    let total = (size * size) as i32;
    let percent = dark * 100 / total;
    score += (percent - 50).abs() / 5 * 10;
    score
}

fn qr_encode(text: &str) -> Result<QrCode, &'static str> {
    let data = text.as_bytes();
    let mut chosen: Option<usize> = None;
    for (i, spec) in QR_VERSIONS.iter().enumerate() {
        let count_bits = if i + 1 <= 9 { 8 } else { 16 };
        if 4 + count_bits + data.len() * 8 <= spec.data_cw * 8 {
            chosen = Some(i);
            break;
        }
    }
    let vi = chosen.ok_or("Text is too long for a QR code (max 213 bytes).")?;
    let version = vi + 1;
    let spec = &QR_VERSIONS[vi];
    let count_bits = if version <= 9 { 8 } else { 16 };
    let capacity_bits = spec.data_cw * 8;
    let mut bits: Vec<bool> = Vec::new();
    qr_push_bits(&mut bits, 0b0100, 4);
    qr_push_bits(&mut bits, data.len() as u32, count_bits);
    for &b in data {
        qr_push_bits(&mut bits, b as u32, 8);
    }
    for _ in 0..4.min(capacity_bits - bits.len()) {
        bits.push(false);
    }
    while bits.len() % 8 != 0 {
        bits.push(false);
    }
    let mut data_cw: Vec<u8> = Vec::with_capacity(spec.data_cw);
    for chunk in bits.chunks(8) {
        let mut b = 0u8;
        for (j, &bit) in chunk.iter().enumerate() {
            if bit {
                b |= 1 << (7 - j);
            }
        }
        data_cw.push(b);
    }
    let mut pad = 0xecu8;
    while data_cw.len() < spec.data_cw {
        data_cw.push(pad);
        pad = if pad == 0xec { 0x11 } else { 0xec };
    }
    let gen = qr_rs_generator(spec.ec_per_block);
    let mut blocks: Vec<Vec<u8>> = Vec::new();
    let mut offset = 0usize;
    for _ in 0..spec.blocks1 {
        blocks.push(data_cw[offset..offset + spec.data1].to_vec());
        offset += spec.data1;
    }
    for _ in 0..spec.blocks2 {
        blocks.push(data_cw[offset..offset + spec.data2].to_vec());
        offset += spec.data2;
    }
    let ecs: Vec<Vec<u8>> = blocks
        .iter()
        .map(|b| qr_rs_remainder(b, &gen))
        .collect();
    let mut codewords: Vec<u8> = Vec::new();
    let max_data = blocks.iter().map(|b| b.len()).max().unwrap_or(0);
    for i in 0..max_data {
        for b in &blocks {
            if i < b.len() {
                codewords.push(b[i]);
            }
        }
    }
    for i in 0..spec.ec_per_block {
        for ec in &ecs {
            codewords.push(ec[i]);
        }
    }
    let size = version * 4 + 17;
    let mut m = QrMatrix::new(size);
    for i in 0..size {
        m.set_function(6, i as i32, i % 2 == 0);
        m.set_function(i as i32, 6, i % 2 == 0);
    }
    qr_draw_finder(&mut m, 3, 3);
    qr_draw_finder(&mut m, size as i32 - 4, 3);
    qr_draw_finder(&mut m, 3, size as i32 - 4);
    let pos = QR_ALIGN_POS[vi];
    let last = pos.len() as i32 - 1;
    for i in 0..pos.len() {
        for j in 0..pos.len() {
            if (i == 0 && j == 0)
                || (i == 0 && j as i32 == last)
                || (i as i32 == last && j == 0)
            {
                continue;
            }
            qr_draw_alignment(&mut m, pos[i], pos[j]);
        }
    }
    qr_draw_format(&mut m, 0);
    qr_draw_version(&mut m, version);
    qr_draw_codewords(&mut m, &codewords);
    let mut best_mask = 0u32;
    let mut best_score = i32::MAX;
    for mask in 0..8 {
        let mut trial = m.clone();
        qr_apply_mask(&mut trial, mask);
        qr_draw_format(&mut trial, mask);
        let score = qr_penalty(&trial);
        if score < best_score {
            best_score = score;
            best_mask = mask;
        }
    }
    qr_apply_mask(&mut m, best_mask);
    qr_draw_format(&mut m, best_mask);
    Ok(QrCode {
        size,
        modules: m.modules,
    })
}
