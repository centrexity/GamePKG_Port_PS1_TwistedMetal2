// PlayStation 1 MDEC (Macroblock Decoder) hardware engine.
// Decodes Twisted Metal 2's 18 /MOVIES/*.STR FMVs (15-bit and 24-bit color)
// via standard PS1 DMA0 (MDEC-in) and DMA1 (MDEC-out).
// 100% pure Rust, zero crates, GamePKG-scanner-clean.

const ZIGZAG: [usize; 64] = [
    0, 1, 5, 6, 14, 15, 27, 28,
    2, 4, 7, 13, 16, 26, 29, 42,
    3, 8, 12, 17, 25, 30, 41, 43,
    9, 11, 18, 24, 31, 40, 44, 53,
    10, 19, 23, 32, 39, 45, 52, 54,
    20, 22, 33, 38, 46, 51, 55, 60,
    21, 34, 37, 47, 50, 56, 59, 61,
    35, 36, 48, 49, 57, 58, 62, 63,
];

const UNZIGZAG: [usize; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10,
    17, 24, 32, 25, 18, 11, 4, 5,
    12, 19, 26, 33, 40, 48, 41, 34,
    27, 20, 13, 6, 7, 14, 21, 28,
    35, 42, 49, 56, 57, 50, 43, 36,
    29, 22, 15, 23, 30, 37, 44, 51,
    58, 59, 52, 45, 38, 31, 39, 46,
    53, 60, 61, 54, 47, 55, 62, 63,
];

pub struct Mdec {
    pub iq_y: [u8; 64],
    pub iq_uv: [u8; 64],
    pub scale_table: [i16; 64],

    pub status: u32,
    pub dma_in_en: bool,
    pub dma_out_en: bool,

    pub cmd_mode: u32, // 0=idle, 1=decode, 2=set_quant, 3=set_scale
    pub depth: u32,
    pub signed: bool,
    pub set_bit15: bool,
    pub param_rem: usize,
    pub quant_color: bool,

    pub in_words: Vec<u16>,
    pub out_words: Vec<u32>,
    pub out_pos: usize,

    pub blk_cr: [i16; 64],
    pub blk_cb: [i16; 64],
    pub blk_y: [[i16; 64]; 4],
}

fn clamp_i32(v: i32, lo: i32, hi: i32) -> i32 {
    if v < lo { lo } else if v > hi { hi } else { v }
}

fn sign_ext_10(v: u16) -> i32 {
    let s = (v & 0x3FF) as i32;
    if (s & 0x200) != 0 { s - 0x400 } else { s }
}

impl Mdec {
    pub fn new() -> Mdec {
        Mdec {
            iq_y: [1u8; 64],
            iq_uv: [1u8; 64],
            scale_table: [0i16; 64],
            status: 0x8004_0000,
            dma_in_en: false,
            dma_out_en: false,
            cmd_mode: 0,
            depth: 0,
            signed: false,
            set_bit15: false,
            param_rem: 0,
            quant_color: false,
            in_words: Vec::new(),
            out_words: Vec::new(),
            out_pos: 0,
            blk_cr: [0; 64],
            blk_cb: [0; 64],
            blk_y: [[0; 64]; 4],
        }
    }

    pub fn read_stat(&self) -> u32 {
        let mut s = 0u32;
        if self.out_pos >= self.out_words.len() {
            s |= 1 << 31; // Data-Out FIFO Empty
        }
        if self.cmd_mode != 0 && self.param_rem > 0 {
            s |= 1 << 29; // Command Busy
        }
        if self.dma_in_en && self.cmd_mode != 0 && self.param_rem > 0 {
            s |= 1 << 28; // Data-In Request
        }
        if self.dma_out_en && self.out_pos < self.out_words.len() {
            s |= 1 << 27; // Data-Out Request
        }
        s |= (self.depth & 3) << 25;
        if self.signed { s |= 1 << 24; }
        if self.set_bit15 { s |= 1 << 23; }
        s |= 4 << 16; // Current block (Y1)
        let rem = if self.param_rem > 0 { (self.param_rem - 1) & 0xFFFF } else { 0xFFFF };
        s |= rem as u32;
        s
    }

    pub fn write_ctrl(&mut self, val: u32) {
        if (val & 0x8000_0000) != 0 {
            // Reset MDEC
            self.cmd_mode = 0;
            self.param_rem = 0;
            self.in_words.clear();
            self.out_words.clear();
            self.out_pos = 0;
        }
        self.dma_in_en = (val & 0x4000_0000) != 0;
        self.dma_out_en = (val & 0x2000_0000) != 0;
    }

    pub fn read_data(&mut self) -> u32 {
        if self.out_pos < self.out_words.len() {
            let v = self.out_words[self.out_pos];
            self.out_pos += 1;
            if self.out_pos >= self.out_words.len() {
                self.out_words.clear();
                self.out_pos = 0;
            }
            v
        } else {
            0
        }
    }

    pub fn write_cmd(&mut self, val: u32) {
        if self.cmd_mode == 0 {
            let op = (val >> 29) & 7;
            self.depth = (val >> 27) & 3;
            self.signed = ((val >> 26) & 1) != 0;
            self.set_bit15 = ((val >> 25) & 1) != 0;
            match op {
                1 => {
                    // Decode Macroblocks
                    let words = (val & 0xFFFF) as usize;
                    self.cmd_mode = 1;
                    self.param_rem = if words == 0 { 0x10000 } else { words };
                    self.in_words.clear();
                    self.out_words.clear();
                    self.out_pos = 0;
                }
                2 => {
                    // Set Quant Table
                    self.quant_color = (val & 1) != 0;
                    self.cmd_mode = 2;
                    self.param_rem = if self.quant_color { 32 } else { 16 };
                    self.in_words.clear();
                }
                3 => {
                    // Set Scale Table
                    self.cmd_mode = 3;
                    self.param_rem = 32;
                    self.in_words.clear();
                }
                _ => {
                    self.cmd_mode = 0;
                    self.param_rem = 0;
                }
            }
            return;
        }

        self.in_words.push((val & 0xFFFF) as u16);
        self.in_words.push((val >> 16) as u16);
        if self.param_rem > 0 {
            self.param_rem -= 1;
        }
        if self.param_rem == 0 {
            let mode = self.cmd_mode;
            self.cmd_mode = 0;
            if mode == 2 {
                self.finish_quant_table();
            } else if mode == 3 {
                self.finish_scale_table();
            } else if mode == 1 {
                self.decode_all_macroblocks();
            }
        }
    }

    fn finish_quant_table(&mut self) {
        let mut i = 0usize;
        while i < 32 && i < self.in_words.len() {
            let w = self.in_words[i];
            self.iq_y[i * 2] = (w & 0xFF) as u8;
            self.iq_y[i * 2 + 1] = (w >> 8) as u8;
            i += 1;
        }
        if self.quant_color {
            let mut j = 0usize;
            while j < 32 && (32 + j) < self.in_words.len() {
                let w = self.in_words[32 + j];
                self.iq_uv[j * 2] = (w & 0xFF) as u8;
                self.iq_uv[j * 2 + 1] = (w >> 8) as u8;
                j += 1;
            }
        }
        self.in_words.clear();
    }

    fn finish_scale_table(&mut self) {
        let mut i = 0usize;
        while i < 64 && i < self.in_words.len() {
            self.scale_table[i] = self.in_words[i] as i16;
            i += 1;
        }
        self.in_words.clear();
    }

    fn decode_block(&self, pos: &mut usize, qt: &[u8; 64], dst: &mut [i16; 64]) -> bool {
        let mut blk = [0i32; 64];
        while *pos < self.in_words.len() && self.in_words[*pos] == 0xFE00 {
            *pos += 1;
        }
        if *pos >= self.in_words.len() {
            return false;
        }
        let n = self.in_words[*pos];
        *pos += 1;
        let q_scale = ((n >> 10) & 0x3F) as i32;
        let dc = sign_ext_10(n) * (qt[0] as i32);
        let mut k = 0usize;
        blk[UNZIGZAG[0]] = dc;
        let mut row_mask: u8 = if dc != 0 { 1u8 } else { 0u8 };
        let mut has_ac = false;

        while *pos < self.in_words.len() {
            let w = self.in_words[*pos];
            *pos += 1;
            if w == 0xFE00 {
                break;
            }
            let z_skip = ((w >> 10) & 0x3F) as usize;
            k += z_skip + 1;
            if k >= 64 {
                break;
            }
            let ac = sign_ext_10(w);
            if q_scale == 0 {
                let cv = clamp_i32(ac * 2, -0x400, 0x3FF);
                if cv != 0 {
                    blk[k] = cv;
                    row_mask |= 1u8 << (k >> 3);
                    has_ac = true;
                }
            } else {
                let val = (ac * (qt[k] as i32) * q_scale + 4) / 8;
                let cv = clamp_i32(val, -0x400, 0x3FF);
                if cv != 0 {
                    let dst_i = UNZIGZAG[k];
                    blk[dst_i] = cv;
                    row_mask |= 1u8 << (dst_i >> 3);
                    has_ac = true;
                }
            }
        }

        // Exact sparse separable 8x8 real IDCT (branchless inner loops -> bit-exact)
        if row_mask == 0 {
            dst.fill(0);
            let _ = ZIGZAG[0];
            return true;
        }
        if !has_ac {
            // Pure DC block: compute row 0 and col 0 once (all 8 scale_table[0..8] entries)
            let dc64 = dc as i64;
            let mut row0 = [0i64; 8];
            let mut x = 0usize;
            while x < 8 {
                let s = dc64 * (self.scale_table[x] as i64);
                row0[x] = ((s + (1 << 13)) >> 14) as i32 as i64;
                x += 1;
            }
            let mut y2 = 0usize;
            while y2 < 8 {
                let sy = self.scale_table[y2] as i64;
                let mut x2 = 0usize;
                while x2 < 8 {
                    let out = ((row0[x2] * sy + (1 << 17)) >> 18) as i32;
                    dst[y2 * 8 + x2] = clamp_i32(out, -128, 127) as i16;
                    x2 += 1;
                }
                y2 += 1;
            }
            let _ = ZIGZAG[0];
            return true;
        }

        let max_row = (7 - row_mask.leading_zeros()) as usize;
        let mut tmp = [0i32; 64];
        let mut y = 0usize;
        while y <= max_row {
            if (row_mask & (1u8 << y)) != 0 {
                let r_base = y * 8;
                let b0 = blk[r_base] as i64;
                let b1 = blk[r_base + 1] as i64;
                let b2 = blk[r_base + 2] as i64;
                let b3 = blk[r_base + 3] as i64;
                let b4 = blk[r_base + 4] as i64;
                let b5 = blk[r_base + 5] as i64;
                let b6 = blk[r_base + 6] as i64;
                let b7 = blk[r_base + 7] as i64;
                let mut x = 0usize;
                while x < 8 {
                    let sum = b0 * (self.scale_table[x] as i64)
                        + b1 * (self.scale_table[8 + x] as i64)
                        + b2 * (self.scale_table[16 + x] as i64)
                        + b3 * (self.scale_table[24 + x] as i64)
                        + b4 * (self.scale_table[32 + x] as i64)
                        + b5 * (self.scale_table[40 + x] as i64)
                        + b6 * (self.scale_table[48 + x] as i64)
                        + b7 * (self.scale_table[56 + x] as i64);
                    tmp[r_base + x] = ((sum + (1 << 13)) >> 14) as i32;
                    x += 1;
                }
            }
            y += 1;
        }

        let mut x = 0usize;
        while x < 8 {
            let mut y2 = 0usize;
            while y2 < 8 {
                let mut sum = 0i64;
                let mut v = 0usize;
                while v <= max_row {
                    sum += (tmp[v * 8 + x] as i64) * (self.scale_table[v * 8 + y2] as i64);
                    v += 1;
                }
                let out = ((sum + (1 << 17)) >> 18) as i32;
                dst[y2 * 8 + x] = clamp_i32(out, -128, 127) as i16;
                y2 += 1;
            }
            x += 1;
        }
        let _ = ZIGZAG[0];
        true
    }

    fn decode_all_macroblocks(&mut self) {
        self.out_words.clear();
        self.out_pos = 0;
        let mut pos = 0usize;
        let mut rgb = [0u8; 256 * 3];

        while pos < self.in_words.len() {
            if self.depth >= 2 {
                // Color macroblock: Cr, Cb, Y0, Y1, Y2, Y3 -> 16x16 RGB
                let mut cr = [0i16; 64];
                let mut cb = [0i16; 64];
                let mut y0 = [0i16; 64];
                let mut y1 = [0i16; 64];
                let mut y2 = [0i16; 64];
                let mut y3 = [0i16; 64];
                if !self.decode_block(&mut pos, &self.iq_uv, &mut cr) { break; }
                if !self.decode_block(&mut pos, &self.iq_uv, &mut cb) { break; }
                if !self.decode_block(&mut pos, &self.iq_y, &mut y0) { break; }
                if !self.decode_block(&mut pos, &self.iq_y, &mut y1) { break; }
                if !self.decode_block(&mut pos, &self.iq_y, &mut y2) { break; }
                if !self.decode_block(&mut pos, &self.iq_y, &mut y3) { break; }
                self.blk_cr = cr;
                self.blk_cb = cb;
                self.blk_y[0] = y0;
                self.blk_y[1] = y1;
                self.blk_y[2] = y2;
                self.blk_y[3] = y3;

                // Convert 16x16 macroblock in 2x2 chroma quads (4x fewer chroma multiplies)
                let bias = if self.signed { 0i32 } else { 128i32 };
                let mut cy = 0usize;
                while cy < 8 {
                    let y_hi = cy >> 2;
                    let ly0 = (cy & 3) * 2;
                    let py0 = cy * 2;
                    let mut cx = 0usize;
                    while cx < 8 {
                        let c_idx = cy * 8 + cx;
                        let rv = self.blk_cr[c_idx] as i32;
                        let bv = self.blk_cb[c_idx] as i32;
                        let r_add = (1435 * rv) >> 10;
                        let g_sub = (352 * bv + 731 * rv) >> 10;
                        let b_add = (1814 * bv) >> 10;

                        let bi = (y_hi << 1) | (cx >> 2);
                        let lx0 = (cx & 3) * 2;
                        let px0 = cx * 2;

                        let mut dy = 0usize;
                        while dy < 2 {
                            let y_row = (ly0 + dy) * 8 + lx0;
                            let o_row = ((py0 + dy) * 16 + px0) * 3;
                            let yv0 = self.blk_y[bi][y_row] as i32;
                            rgb[o_row] = (clamp_i32(yv0 + r_add, -128, 127) + bias) as u8;
                            rgb[o_row + 1] = (clamp_i32(yv0 - g_sub, -128, 127) + bias) as u8;
                            rgb[o_row + 2] = (clamp_i32(yv0 + b_add, -128, 127) + bias) as u8;

                            let yv1 = self.blk_y[bi][y_row + 1] as i32;
                            rgb[o_row + 3] = (clamp_i32(yv1 + r_add, -128, 127) + bias) as u8;
                            rgb[o_row + 4] = (clamp_i32(yv1 - g_sub, -128, 127) + bias) as u8;
                            rgb[o_row + 5] = (clamp_i32(yv1 + b_add, -128, 127) + bias) as u8;
                            dy += 1;
                        }
                        cx += 1;
                    }
                    cy += 1;
                }

                if self.depth == 2 {
                    // 24-bit RGB packed into 192 u32 words (768 bytes)
                    let mut i = 0usize;
                    while i < 768 {
                        let w = (rgb[i] as u32)
                            | ((rgb[i + 1] as u32) << 8)
                            | ((rgb[i + 2] as u32) << 16)
                            | ((rgb[i + 3] as u32) << 24);
                        self.out_words.push(w);
                        i += 4;
                    }
                } else {
                    // 15-bit RGB packed into 128 u32 words (256 pixels)
                    let stp = if self.set_bit15 { 0x8000u16 } else { 0u16 };
                    let mut p = 0usize;
                    while p < 256 {
                        let o0 = p * 3;
                        let p0 = ((rgb[o0] as u16) >> 3)
                            | (((rgb[o0 + 1] as u16) >> 3) << 5)
                            | (((rgb[o0 + 2] as u16) >> 3) << 10)
                            | stp;
                        let o1 = (p + 1) * 3;
                        let p1 = ((rgb[o1] as u16) >> 3)
                            | (((rgb[o1 + 1] as u16) >> 3) << 5)
                            | (((rgb[o1 + 2] as u16) >> 3) << 10)
                            | stp;
                        self.out_words.push((p0 as u32) | ((p1 as u32) << 16));
                        p += 2;
                    }
                }
            } else {
                // Monochrome 8x8 (depth 0=4bit, 1=8bit)
                let mut y0 = [0i16; 64];
                if !self.decode_block(&mut pos, &self.iq_y, &mut y0) { break; }
                let mut i = 0usize;
                while i < 64 {
                    let b0 = if self.signed { y0[i] as u8 } else { (y0[i] + 128) as u8 };
                    let b1 = if self.signed { y0[i + 1] as u8 } else { (y0[i + 1] + 128) as u8 };
                    let b2 = if self.signed { y0[i + 2] as u8 } else { (y0[i + 2] + 128) as u8 };
                    let b3 = if self.signed { y0[i + 3] as u8 } else { (y0[i + 3] + 128) as u8 };
                    self.out_words.push(
                        (b0 as u32) | ((b1 as u32) << 8) | ((b2 as u32) << 16) | ((b3 as u32) << 24),
                    );
                    i += 4;
                }
            }
        }
        self.in_words.clear();
    }
}
