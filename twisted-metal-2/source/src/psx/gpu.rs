// PlayStation 1 GPU (GP0 + GP1) with true 1x/2x/3x/4x internal resolution scaling.
// Maintains 1024x512 native 15-bit VRAM for 100% accurate texture/CLUT/CPU transfers
// and 24-bit FMV output, plus optional (1024*scale)x(512*scale) high-res VRAM when
// scale > 1 so 3D polygons, lines, and Gouraud shading rasterize natively at scale x.
// 100% pure Rust, zero crates, GamePKG-scanner-clean.

pub const VRAM_W: usize = 1024;
pub const VRAM_H: usize = 512;

const DITHER_TABLE: [[i32; 4]; 4] = [
    [-4, 0, -3, 1],
    [2, -2, 3, -1],
    [-3, 1, -4, 0],
    [3, -1, 2, -2],
];

pub struct Gpu {
    pub vram: Vec<u16>,
    pub hires_vram: Vec<u16>,
    pub scale: u32,

    // GP0 command FIFO
    pub cmd_buf: [u32; 16],
    pub cmd_len: usize,
    pub cmd_expected: usize,
    pub polyline_active: bool,
    pub polyline_shaded: bool,
    pub polyline_semi: bool,
    pub polyline_color0: u32,
    pub polyline_v0: u32,
    pub polyline_need_color: bool,

    // CPU <-> VRAM transfer state
    pub xfer_mode: u32, // 0=none, 1=cpu->vram, 2=vram->cpu
    pub xfer_x: usize,
    pub xfer_y: usize,
    pub xfer_w: usize,
    pub xfer_h: usize,
    pub xfer_cx: usize,
    pub xfer_cy: usize,
    pub read_latch: u32,

    // Draw state (E1..E6)
    pub tex_page_x: usize,
    pub tex_page_y: usize,
    pub semi_mode: u32,
    pub tex_depth: u32, // 0=4bit, 1=8bit, 2/3=15bit
    pub dither: bool,
    pub draw_to_display: bool,
    pub tex_disable: bool,
    pub tex_flip_x: bool,
    pub tex_flip_y: bool,

    pub tex_win_mask_x: u32,
    pub tex_win_mask_y: u32,
    pub tex_win_off_x: u32,
    pub tex_win_off_y: u32,

    pub clip_x1: i32,
    pub clip_y1: i32,
    pub clip_x2: i32,
    pub clip_y2: i32,
    pub off_x: i32,
    pub off_y: i32,

    pub set_mask_bit: bool,
    pub check_mask_bit: bool,

    // Display state (GP1)
    pub disp_disabled: bool,
    pub disp_x: usize,
    pub disp_y: usize,
    pub disp_h_start: u32,
    pub disp_h_end: u32,
    pub disp_v_start: u32,
    pub disp_v_end: u32,
    pub hres1: u32,
    pub hres2: u32,
    pub vres: bool,
    pub is_pal: bool,
    pub is_24bit: bool,
    pub interlace: bool,
    pub dma_dir: u32,
    pub irq_active: bool,
    pub odd_line: bool,

    // Per-frame telemetry for backtick stats overlay
    pub prims_this_frame: u32,
    pub prims_last_frame: u32,
}

fn sign_ext_11(v: u32) -> i32 {
    let s = (v & 0x7FF) as i32;
    if (s & 0x400) != 0 { s - 0x800 } else { s }
}

fn clamp_u8_5(v: i32) -> u16 {
    if v < 0 { 0 } else if v > 31 { 31 } else { v as u16 }
}

fn pack_rgb15(r: i32, g: i32, b: i32, stp: bool) -> u16 {
    let r5 = clamp_u8_5(r >> 3);
    let g5 = clamp_u8_5(g >> 3);
    let b5 = clamp_u8_5(b >> 3);
    r5 | (g5 << 5) | (b5 << 10) | if stp { 0x8000 } else { 0 }
}

fn blend_semi(bg: u16, fg: u16, mode: u32) -> u16 {
    let br = (bg & 31) as i32;
    let bg_c = ((bg >> 5) & 31) as i32;
    let bb = ((bg >> 10) & 31) as i32;
    let fr = (fg & 31) as i32;
    let fg_c = ((fg >> 5) & 31) as i32;
    let fb = ((fg >> 10) & 31) as i32;
    let (r, g, b) = match mode {
        0 => ((br + fr) >> 1, (bg_c + fg_c) >> 1, (bb + fb) >> 1),
        1 => (br + fr, bg_c + fg_c, bb + fb),
        2 => (br - fr, bg_c - fg_c, bb - fb),
        _ => (br + (fr >> 2), bg_c + (fg_c >> 2), bb + (fb >> 2)),
    };
    clamp_u8_5(r) | (clamp_u8_5(g) << 5) | (clamp_u8_5(b) << 10) | (fg & 0x8000)
}

impl Gpu {
    pub fn new(scale: u32) -> Gpu {
        let s = if scale < 1 { 1 } else if scale > 4 { 4 } else { scale };
        let mut vram = Vec::with_capacity(VRAM_W * VRAM_H);
        vram.resize(VRAM_W * VRAM_H, 0u16);
        let mut hires_vram = Vec::new();
        if s > 1 {
            let len = VRAM_W * (s as usize) * VRAM_H * (s as usize);
            hires_vram = Vec::with_capacity(len);
            hires_vram.resize(len, 0u16);
        }
        Gpu {
            vram,
            hires_vram,
            scale: s,
            cmd_buf: [0; 16],
            cmd_len: 0,
            cmd_expected: 0,
            polyline_active: false,
            polyline_shaded: false,
            polyline_semi: false,
            polyline_color0: 0,
            polyline_v0: 0,
            polyline_need_color: false,
            xfer_mode: 0,
            xfer_x: 0,
            xfer_y: 0,
            xfer_w: 0,
            xfer_h: 0,
            xfer_cx: 0,
            xfer_cy: 0,
            read_latch: 0,
            tex_page_x: 0,
            tex_page_y: 0,
            semi_mode: 0,
            tex_depth: 0,
            dither: false,
            draw_to_display: false,
            tex_disable: false,
            tex_flip_x: false,
            tex_flip_y: false,
            tex_win_mask_x: 0,
            tex_win_mask_y: 0,
            tex_win_off_x: 0,
            tex_win_off_y: 0,
            clip_x1: 0,
            clip_y1: 0,
            clip_x2: 1023,
            clip_y2: 511,
            off_x: 0,
            off_y: 0,
            set_mask_bit: false,
            check_mask_bit: false,
            disp_disabled: true,
            disp_x: 0,
            disp_y: 0,
            disp_h_start: 0x200,
            disp_h_end: 0xC00,
            disp_v_start: 0x10,
            disp_v_end: 0x100,
            hres1: 0,
            hres2: 0,
            vres: false,
            is_pal: false,
            is_24bit: false,
            interlace: false,
            dma_dir: 0,
            irq_active: false,
            odd_line: false,
            prims_this_frame: 0,
            prims_last_frame: 0,
        }
    }

    pub fn display_dims(&self) -> (u32, u32) {
        let w = if self.hres2 != 0 {
            368
        } else {
            match self.hres1 & 3 {
                0 => 256,
                1 => 320,
                2 => 512,
                _ => 640,
            }
        };
        let h = if self.vres && self.interlace { 480 } else { 240 };
        (w, h)
    }

    pub fn stat(&self) -> u32 {
        let mut s = 0u32;
        s |= ((self.tex_page_x >> 6) as u32) & 0xF;
        s |= (((self.tex_page_y >> 8) as u32) & 1) << 4;
        s |= (self.semi_mode & 3) << 5;
        s |= (self.tex_depth & 3) << 7;
        if self.dither { s |= 1 << 9; }
        if self.draw_to_display { s |= 1 << 10; }
        if self.set_mask_bit { s |= 1 << 11; }
        if self.check_mask_bit { s |= 1 << 12; }
        if self.interlace { s |= 1 << 13; }
        if self.tex_disable { s |= 1 << 15; }
        s |= (self.hres2 & 1) << 16;
        s |= (self.hres1 & 3) << 17;
        if self.vres { s |= 1 << 19; }
        if self.is_pal { s |= 1 << 20; }
        if self.is_24bit { s |= 1 << 21; }
        if self.interlace { s |= 1 << 22; }
        if self.disp_disabled { s |= 1 << 23; }
        if self.irq_active { s |= 1 << 24; }
        let dma_req = match self.dma_dir {
            0 => 0u32,
            1 => 1u32,
            2 => 1u32,
            _ => if self.xfer_mode == 2 { 1u32 } else { 0u32 },
        };
        s |= dma_req << 25;
        // Bit 26: Ready to receive Cmd Word; Bit 27: Ready to send VRAM to CPU; Bit 28: Ready to receive DMA Block
        s |= 1 << 26;
        if self.xfer_mode == 2 { s |= 1 << 27; }
        s |= 1 << 28;
        s |= (self.dma_dir & 3) << 29;
        if self.odd_line && !(self.vres && self.interlace) {
            s |= 1 << 31;
        } else if self.odd_line {
            s |= 1 << 31;
        }
        s
    }

    pub fn read_data(&mut self) -> u32 {
        if self.xfer_mode == 2 {
            let lo = self.vram_read_step();
            let hi = self.vram_read_step();
            self.read_latch = (lo as u32) | ((hi as u32) << 16);
        }
        self.read_latch
    }

    fn vram_read_step(&mut self) -> u16 {
        let px = (self.xfer_x + self.xfer_cx) & 1023;
        let py = (self.xfer_y + self.xfer_cy) & 511;
        let val = self.vram[py * VRAM_W + px];
        self.xfer_cx += 1;
        if self.xfer_cx >= self.xfer_w {
            self.xfer_cx = 0;
            self.xfer_cy += 1;
            if self.xfer_cy >= self.xfer_h {
                self.xfer_mode = 0;
            }
        }
        val
    }

    fn vram_write_step(&mut self, val: u16) {
        let px = (self.xfer_x + self.xfer_cx) & 1023;
        let py = (self.xfer_y + self.xfer_cy) & 511;
        let idx = py * VRAM_W + px;
        let out = if self.set_mask_bit { val | 0x8000 } else { val };
        if !self.check_mask_bit || (self.vram[idx] & 0x8000) == 0 {
            self.vram[idx] = out;
            if self.scale > 1 {
                self.hires_splat(px, py, out);
            }
        }
        self.xfer_cx += 1;
        if self.xfer_cx >= self.xfer_w {
            self.xfer_cx = 0;
            self.xfer_cy += 1;
            if self.xfer_cy >= self.xfer_h {
                self.xfer_mode = 0;
            }
        }
    }

    fn hires_splat(&mut self, x: usize, y: usize, val: u16) {
        let s = self.scale as usize;
        let hw = VRAM_W * s;
        let bx = x * s;
        let by = y * s;
        let mut dy = 0usize;
        while dy < s {
            let row = (by + dy) * hw + bx;
            let mut dx = 0usize;
            while dx < s {
                self.hires_vram[row + dx] = val;
                dx += 1;
            }
            dy += 1;
        }
    }

    pub fn gp1(&mut self, cmd: u32) {
        let op = (cmd >> 24) & 0xFF;
        match op {
            0x00 => {
                // Soft reset
                self.cmd_len = 0;
                self.cmd_expected = 0;
                self.polyline_active = false;
                self.xfer_mode = 0;
                self.tex_page_x = 0;
                self.tex_page_y = 0;
                self.semi_mode = 0;
                self.tex_depth = 0;
                self.dither = false;
                self.draw_to_display = false;
                self.tex_disable = false;
                self.tex_flip_x = false;
                self.tex_flip_y = false;
                self.tex_win_mask_x = 0;
                self.tex_win_mask_y = 0;
                self.tex_win_off_x = 0;
                self.tex_win_off_y = 0;
                self.clip_x1 = 0;
                self.clip_y1 = 0;
                self.clip_x2 = 1023;
                self.clip_y2 = 511;
                self.off_x = 0;
                self.off_y = 0;
                self.set_mask_bit = false;
                self.check_mask_bit = false;
                self.disp_disabled = true;
                self.disp_x = 0;
                self.disp_y = 0;
                self.hres1 = 0;
                self.hres2 = 0;
                self.vres = false;
                self.is_pal = false;
                self.is_24bit = false;
                self.interlace = false;
                self.dma_dir = 0;
                self.irq_active = false;
            }
            0x01 => {
                self.cmd_len = 0;
                self.cmd_expected = 0;
                self.polyline_active = false;
                self.xfer_mode = 0;
            }
            0x02 => { self.irq_active = false; }
            0x03 => { self.disp_disabled = (cmd & 1) != 0; }
            0x04 => { self.dma_dir = cmd & 3; }
            0x05 => {
                self.disp_x = (cmd & 0x3FE) as usize;
                self.disp_y = ((cmd >> 10) & 0x1FF) as usize;
            }
            0x06 => {
                self.disp_h_start = cmd & 0xFFF;
                self.disp_h_end = (cmd >> 12) & 0xFFF;
            }
            0x07 => {
                self.disp_v_start = cmd & 0x3FF;
                self.disp_v_end = (cmd >> 10) & 0x3FF;
            }
            0x08 => {
                self.hres1 = cmd & 3;
                self.vres = (cmd & 4) != 0;
                self.is_pal = (cmd & 8) != 0;
                self.is_24bit = (cmd & 16) != 0;
                self.interlace = (cmd & 32) != 0;
                self.hres2 = (cmd >> 6) & 1;
            }
            0x10..=0x1F => {
                match cmd & 0xF {
                    2 => {
                        self.read_latch = (self.tex_win_mask_x & 0x1F)
                            | ((self.tex_win_mask_y & 0x1F) << 5)
                            | ((self.tex_win_off_x & 0x1F) << 10)
                            | ((self.tex_win_off_y & 0x1F) << 15);
                    }
                    3 => {
                        self.read_latch = ((self.clip_x1 as u32) & 0x3FF)
                            | (((self.clip_y1 as u32) & 0x1FF) << 10);
                    }
                    4 => {
                        self.read_latch = ((self.clip_x2 as u32) & 0x3FF)
                            | (((self.clip_y2 as u32) & 0x1FF) << 10);
                    }
                    5 => {
                        self.read_latch = ((self.off_x as u32) & 0x7FF)
                            | (((self.off_y as u32) & 0x7FF) << 11);
                    }
                    7 => { self.read_latch = 2; } // GPU v2
                    8 => { self.read_latch = 0; }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    pub fn gp0(&mut self, word: u32) {
        if self.xfer_mode == 1 {
            self.vram_write_step((word & 0xFFFF) as u16);
            if self.xfer_mode == 1 {
                self.vram_write_step((word >> 16) as u16);
            }
            return;
        }

        if self.polyline_active {
            if (word & 0xF000_F000) == 0x5000_5000 {
                self.polyline_active = false;
                return;
            }
            if self.polyline_shaded {
                if self.polyline_need_color {
                    self.cmd_buf[0] = word;
                    self.polyline_need_color = false;
                } else {
                    let c0 = self.polyline_color0;
                    let v0 = self.polyline_v0;
                    let c1 = self.cmd_buf[0];
                    let v1 = word;
                    self.draw_line(v0, c0, v1, c1, true, self.polyline_semi);
                    self.polyline_color0 = c1;
                    self.polyline_v0 = v1;
                    self.polyline_need_color = true;
                }
            } else {
                let c0 = self.polyline_color0;
                let v0 = self.polyline_v0;
                self.draw_line(v0, c0, word, c0, false, self.polyline_semi);
                self.polyline_v0 = word;
            }
            return;
        }

        if self.cmd_len == 0 {
            let op = (word >> 24) & 0xFF;
            self.cmd_expected = gp0_cmd_len(op);
        }

        if self.cmd_len < self.cmd_buf.len() {
            self.cmd_buf[self.cmd_len] = word;
        }
        self.cmd_len += 1;

        if self.cmd_len >= self.cmd_expected {
            self.exec_gp0();
            self.cmd_len = 0;
            self.cmd_expected = 0;
        }
    }

    fn exec_gp0(&mut self) {
        let cmd = self.cmd_buf[0];
        let op = (cmd >> 24) & 0xFF;
        match op {
            0x00 | 0x01 | 0xE7..=0xFF => {}
            0x02 => {
                // Fill Rectangle in VRAM (ignores clip/offset/mask)
                let r = (cmd & 0xFF) as i32;
                let g = ((cmd >> 8) & 0xFF) as i32;
                let b = ((cmd >> 16) & 0xFF) as i32;
                let col = pack_rgb15(r, g, b, false);
                let x = ((self.cmd_buf[1] & 0x3F0) as usize) & 1023;
                let y = ((self.cmd_buf[1] >> 16) & 0x1FF) as usize;
                let w = (((self.cmd_buf[2] & 0x3FF) + 0x0F) & !0x0F) as usize;
                let h = ((self.cmd_buf[2] >> 16) & 0x1FF) as usize;
                let mut dy = 0usize;
                while dy < h {
                    let py = (y + dy) & 511;
                    let row = py * VRAM_W;
                    let mut dx = 0usize;
                    while dx < w {
                        let px = (x + dx) & 1023;
                        self.vram[row + px] = col;
                        if self.scale > 1 {
                            self.hires_splat(px, py, col);
                        }
                        dx += 1;
                    }
                    dy += 1;
                }
                self.prims_this_frame += 1;
            }
            0x1F => { self.irq_active = true; }
            0x20..=0x3F => { self.exec_polygon(op); }
            0x40..=0x5F => { self.exec_line(op); }
            0x60..=0x7F => { self.exec_rect(op); }
            0x80..=0x9F => {
                // VRAM -> VRAM copy
                let sx = (self.cmd_buf[1] & 0x3FF) as usize;
                let sy = ((self.cmd_buf[1] >> 16) & 0x1FF) as usize;
                let dx0 = (self.cmd_buf[2] & 0x3FF) as usize;
                let dy0 = ((self.cmd_buf[2] >> 16) & 0x1FF) as usize;
                let mut w = (self.cmd_buf[3] & 0x3FF) as usize;
                let mut h = ((self.cmd_buf[3] >> 16) & 0x1FF) as usize;
                if w == 0 { w = 1024; }
                if h == 0 { h = 512; }
                let mut y = 0usize;
                while y < h {
                    let py_s = (sy + y) & 511;
                    let py_d = (dy0 + y) & 511;
                    let mut x = 0usize;
                    while x < w {
                        let px_s = (sx + x) & 1023;
                        let px_d = (dx0 + x) & 1023;
                        let val = self.vram[py_s * VRAM_W + px_s];
                        let out = if self.set_mask_bit { val | 0x8000 } else { val };
                        if !self.check_mask_bit || (self.vram[py_d * VRAM_W + px_d] & 0x8000) == 0 {
                            self.vram[py_d * VRAM_W + px_d] = out;
                            if self.scale > 1 {
                                let s = self.scale as usize;
                                let hw = VRAM_W * s;
                                let mut sy2 = 0usize;
                                while sy2 < s {
                                    let mut sx2 = 0usize;
                                    while sx2 < s {
                                        let hval = self.hires_vram[(py_s * s + sy2) * hw + (px_s * s + sx2)];
                                        self.hires_vram[(py_d * s + sy2) * hw + (px_d * s + sx2)] =
                                            if self.set_mask_bit { hval | 0x8000 } else { hval };
                                        sx2 += 1;
                                    }
                                    sy2 += 1;
                                }
                            }
                        }
                        x += 1;
                    }
                    y += 1;
                }
            }
            0xA0..=0xBF => {
                // CPU -> VRAM
                self.xfer_x = (self.cmd_buf[1] & 0x3FF) as usize;
                self.xfer_y = ((self.cmd_buf[1] >> 16) & 0x1FF) as usize;
                let w = (self.cmd_buf[2] & 0x3FF) as usize;
                let h = ((self.cmd_buf[2] >> 16) & 0x1FF) as usize;
                self.xfer_w = if w == 0 { 1024 } else { w };
                self.xfer_h = if h == 0 { 512 } else { h };
                self.xfer_cx = 0;
                self.xfer_cy = 0;
                self.xfer_mode = 1;
            }
            0xC0..=0xDF => {
                // VRAM -> CPU
                self.xfer_x = (self.cmd_buf[1] & 0x3FF) as usize;
                self.xfer_y = ((self.cmd_buf[1] >> 16) & 0x1FF) as usize;
                let w = (self.cmd_buf[2] & 0x3FF) as usize;
                let h = ((self.cmd_buf[2] >> 16) & 0x1FF) as usize;
                self.xfer_w = if w == 0 { 1024 } else { w };
                self.xfer_h = if h == 0 { 512 } else { h };
                self.xfer_cx = 0;
                self.xfer_cy = 0;
                self.xfer_mode = 2;
            }
            0xE1 => {
                self.set_texpage_bits(cmd);
                self.dither = (cmd & (1 << 9)) != 0;
                self.draw_to_display = (cmd & (1 << 10)) != 0;
                self.tex_disable = (cmd & (1 << 11)) != 0;
                self.tex_flip_x = (cmd & (1 << 12)) != 0;
                self.tex_flip_y = (cmd & (1 << 13)) != 0;
            }
            0xE2 => {
                self.tex_win_mask_x = cmd & 0x1F;
                self.tex_win_mask_y = (cmd >> 5) & 0x1F;
                self.tex_win_off_x = (cmd >> 10) & 0x1F;
                self.tex_win_off_y = (cmd >> 15) & 0x1F;
            }
            0xE3 => {
                self.clip_x1 = (cmd & 0x3FF) as i32;
                self.clip_y1 = ((cmd >> 10) & 0x1FF) as i32;
            }
            0xE4 => {
                self.clip_x2 = (cmd & 0x3FF) as i32;
                self.clip_y2 = ((cmd >> 10) & 0x1FF) as i32;
            }
            0xE5 => {
                self.off_x = sign_ext_11(cmd & 0x7FF);
                self.off_y = sign_ext_11((cmd >> 11) & 0x7FF);
            }
            0xE6 => {
                self.set_mask_bit = (cmd & 1) != 0;
                self.check_mask_bit = (cmd & 2) != 0;
            }
            _ => {}
        }
    }

    fn set_texpage_bits(&mut self, bits: u32) {
        self.tex_page_x = ((bits & 0xF) as usize) * 64;
        self.tex_page_y = (((bits >> 4) & 1) as usize) * 256;
        self.semi_mode = (bits >> 5) & 3;
        self.tex_depth = (bits >> 7) & 3;
    }

    fn sample_texel(&self, u_raw: i32, v_raw: i32, clut_x: usize, clut_y: usize) -> u16 {
        let u0 = (u_raw as u32) & 0xFF;
        let v0 = (v_raw as u32) & 0xFF;
        let mx = self.tex_win_mask_x * 8;
        let my = self.tex_win_mask_y * 8;
        let ox = self.tex_win_off_x * 8;
        let oy = self.tex_win_off_y * 8;
        let u = ((u0 & !mx) | (ox & mx)) as usize;
        let v = ((v0 & !my) | (oy & my)) as usize;
        let ty = (self.tex_page_y + v) & 511;
        match self.tex_depth {
            0 => {
                // 4-bit CLUT
                let tx = (self.tex_page_x + (u >> 2)) & 1023;
                let word = self.vram[ty * VRAM_W + tx];
                let idx = ((word >> ((u & 3) * 4)) & 0xF) as usize;
                self.vram[clut_y * VRAM_W + ((clut_x + idx) & 1023)]
            }
            1 => {
                // 8-bit CLUT
                let tx = (self.tex_page_x + (u >> 1)) & 1023;
                let word = self.vram[ty * VRAM_W + tx];
                let idx = ((word >> ((u & 1) * 8)) & 0xFF) as usize;
                self.vram[clut_y * VRAM_W + ((clut_x + idx) & 1023)]
            }
            _ => {
                // 15-bit direct
                let tx = (self.tex_page_x + u) & 1023;
                self.vram[ty * VRAM_W + tx]
            }
        }
    }

    fn write_pixel_1x(&mut self, x: i32, y: i32, col: u16, semi: bool) {
        if x < self.clip_x1 || x > self.clip_x2 || y < self.clip_y1 || y > self.clip_y2 {
            return;
        }
        let idx = (y as usize) * VRAM_W + (x as usize);
        let bg = self.vram[idx];
        if self.check_mask_bit && (bg & 0x8000) != 0 {
            return;
        }
        let mut out = if semi { blend_semi(bg, col, self.semi_mode) } else { col };
        if self.set_mask_bit {
            out |= 0x8000;
        }
        self.vram[idx] = out;
    }

    fn write_pixel_hires(&mut self, hx: i32, hy: i32, col: u16, semi: bool) {
        let s = self.scale as i32;
        if hx < self.clip_x1 * s
            || hx >= (self.clip_x2 + 1) * s
            || hy < self.clip_y1 * s
            || hy >= (self.clip_y2 + 1) * s
        {
            return;
        }
        let hw = VRAM_W * (s as usize);
        let idx = (hy as usize) * hw + (hx as usize);
        let bg = self.hires_vram[idx];
        if self.check_mask_bit && (bg & 0x8000) != 0 {
            return;
        }
        let mut out = if semi { blend_semi(bg, col, self.semi_mode) } else { col };
        if self.set_mask_bit {
            out |= 0x8000;
        }
        self.hires_vram[idx] = out;
    }

    fn exec_polygon(&mut self, op: u32) {
        let is_quad = (op & 0x08) != 0;
        let is_shaded = (op & 0x10) != 0;
        let is_tex = (op & 0x04) != 0;
        let is_semi = (op & 0x02) != 0;
        let is_raw = (op & 0x01) != 0;

        let nverts = if is_quad { 4usize } else { 3usize };
        let mut vx = [0i32; 4];
        let mut vy = [0i32; 4];
        let mut vr = [0i32; 4];
        let mut vg = [0i32; 4];
        let mut vb = [0i32; 4];
        let mut vu = [0i32; 4];
        let mut vv = [0i32; 4];

        let mut clut_x = 0usize;
        let mut clut_y = 0usize;

        let mut idx = 0usize;
        let mut i = 0usize;
        while i < nverts {
            let col = if i == 0 || is_shaded {
                let c = self.cmd_buf[idx];
                idx += 1;
                c
            } else {
                self.cmd_buf[0]
            };
            vr[i] = (col & 0xFF) as i32;
            vg[i] = ((col >> 8) & 0xFF) as i32;
            vb[i] = ((col >> 16) & 0xFF) as i32;

            let xy = self.cmd_buf[idx];
            idx += 1;
            vx[i] = sign_ext_11(xy & 0x7FF) + self.off_x;
            vy[i] = sign_ext_11((xy >> 16) & 0x7FF) + self.off_y;

            if is_tex {
                let uv = self.cmd_buf[idx];
                idx += 1;
                vu[i] = (uv & 0xFF) as i32;
                vv[i] = ((uv >> 8) & 0xFF) as i32;
                if i == 0 {
                    let clut = uv >> 16;
                    clut_x = ((clut & 0x3F) as usize) * 16;
                    clut_y = ((clut >> 6) & 0x1FF) as usize;
                } else if i == 1 {
                    let tpage = uv >> 16;
                    self.set_texpage_bits(tpage);
                }
            }
            i += 1;
        }

        self.raster_tri(
            [vx[0], vx[1], vx[2]],
            [vy[0], vy[1], vy[2]],
            [vr[0], vr[1], vr[2]],
            [vg[0], vg[1], vg[2]],
            [vb[0], vb[1], vb[2]],
            [vu[0], vu[1], vu[2]],
            [vv[0], vv[1], vv[2]],
            is_shaded,
            is_tex,
            is_semi,
            is_raw,
            clut_x,
            clut_y,
        );
        if is_quad {
            self.raster_tri(
                [vx[1], vx[2], vx[3]],
                [vy[1], vy[2], vy[3]],
                [vr[1], vr[2], vr[3]],
                [vg[1], vg[2], vg[3]],
                [vb[1], vb[2], vb[3]],
                [vu[1], vu[2], vu[3]],
                [vv[1], vv[2], vv[3]],
                is_shaded,
                is_tex,
                is_semi,
                is_raw,
                clut_x,
                clut_y,
            );
        }
        self.prims_this_frame += 1;
    }

    fn raster_tri(
        &mut self,
        x0_in: [i32; 3],
        y0_in: [i32; 3],
        r_in: [i32; 3],
        g_in: [i32; 3],
        b_in: [i32; 3],
        u_in: [i32; 3],
        v_in: [i32; 3],
        is_shaded: bool,
        is_tex: bool,
        is_semi: bool,
        is_raw: bool,
        clut_x: usize,
        clut_y: usize,
    ) {
        // Hardware distance rejection: >1023 horizontal or >511 vertical span is skipped
        let mut min_x = x0_in[0];
        let mut max_x = x0_in[0];
        let mut min_y = y0_in[0];
        let mut max_y = y0_in[0];
        let mut k = 1usize;
        while k < 3 {
            if x0_in[k] < min_x { min_x = x0_in[k]; }
            if x0_in[k] > max_x { max_x = x0_in[k]; }
            if y0_in[k] < min_y { min_y = y0_in[k]; }
            if y0_in[k] > max_y { max_y = y0_in[k]; }
            k += 1;
        }
        if (max_x - min_x) >= 1024 || (max_y - min_y) >= 512 {
            return;
        }

        let s = self.scale as i32;
        let sx = [x0_in[0] * s, x0_in[1] * s, x0_in[2] * s];
        let sy = [y0_in[0] * s, y0_in[1] * s, y0_in[2] * s];

        let mut area = ((sx[1] - sx[0]) as i64) * ((sy[2] - sy[0]) as i64)
            - ((sy[1] - sy[0]) as i64) * ((sx[2] - sx[0]) as i64);
        if area == 0 {
            return;
        }

        // Ensure positive winding (swap vertex 1 and 2 if negative)
        let (x, y, r, g, b, u, v) = if area < 0 {
            area = -area;
            (
                [sx[0], sx[2], sx[1]],
                [sy[0], sy[2], sy[1]],
                [r_in[0], r_in[2], r_in[1]],
                [g_in[0], g_in[2], g_in[1]],
                [b_in[0], b_in[2], b_in[1]],
                [u_in[0], u_in[2], u_in[1]],
                [v_in[0], v_in[2], v_in[1]],
            )
        } else {
            (sx, sy, r_in, g_in, b_in, u_in, v_in)
        };

        let c_x1 = self.clip_x1 * s;
        let c_y1 = self.clip_y1 * s;
        let c_x2 = (self.clip_x2 + 1) * s - 1;
        let c_y2 = (self.clip_y2 + 1) * s - 1;

        let bx0 = if min_x * s > c_x1 { min_x * s } else { c_x1 };
        let by0 = if min_y * s > c_y1 { min_y * s } else { c_y1 };
        let bx1 = if max_x * s + (s - 1) < c_x2 { max_x * s + (s - 1) } else { c_x2 };
        let by1 = if max_y * s + (s - 1) < c_y2 { max_y * s + (s - 1) } else { c_y2 };
        if bx0 > bx1 || by0 > by1 {
            return;
        }

        // Edge step vectors (A*px + B*py + C)
        let a12 = (y[1] - y[2]) as i64;
        let b12 = (x[2] - x[1]) as i64;
        let a20 = (y[2] - y[0]) as i64;
        let b20 = (x[0] - x[2]) as i64;
        let a01 = (y[0] - y[1]) as i64;
        let b01 = (x[1] - x[0]) as i64;

        // Top-left fill rule bias to avoid cracks between shared edges
        let bias0 = if (y[1] > y[2]) || (y[1] == y[2] && x[1] < x[2]) { 0i64 } else { -1i64 };
        let bias1 = if (y[2] > y[0]) || (y[2] == y[0] && x[2] < x[0]) { 0i64 } else { -1i64 };
        let bias2 = if (y[0] > y[1]) || (y[0] == y[1] && x[0] < x[1]) { 0i64 } else { -1i64 };

        let mut w0_row = a12 * ((bx0 - x[1]) as i64) + b12 * ((by0 - y[1]) as i64);
        let mut w1_row = a20 * ((bx0 - x[2]) as i64) + b20 * ((by0 - y[2]) as i64);
        let mut w2_row = a01 * ((bx0 - x[0]) as i64) + b01 * ((by0 - y[0]) as i64);

        // Precompute exact Q16 affine gradients once per triangle (eliminates per-pixel
        // barycentric multiplies and eliminates floor-truncation texel leaks on seams).
        let (mut u_row, du_dx, du_dy, mut v_row, dv_dx, dv_dy, min_u, max_u, min_v, max_v) = if is_tex {
            let u0_64 = u[0] as i64;
            let u1_64 = u[1] as i64;
            let u2_64 = u[2] as i64;
            let v0_64 = v[0] as i64;
            let v1_64 = v[1] as i64;
            let v2_64 = v[2] as i64;
            let dudx = (((a12 * u0_64 + a20 * u1_64 + a01 * u2_64) << 16) / area) as i32;
            let dudy = (((b12 * u0_64 + b20 * u1_64 + b01 * u2_64) << 16) / area) as i32;
            let dvdx = (((a12 * v0_64 + a20 * v1_64 + a01 * v2_64) << 16) / area) as i32;
            let dvdy = (((b12 * v0_64 + b20 * v1_64 + b01 * v2_64) << 16) / area) as i32;
            let ur = ((((w0_row * u0_64 + w1_row * u1_64 + w2_row * u2_64) << 16) / area) as i32)
                .wrapping_add(0x8000);
            let vr = ((((w0_row * v0_64 + w1_row * v1_64 + w2_row * v2_64) << 16) / area) as i32)
                .wrapping_add(0x8000);
            let mn_u = min3_i32(u[0], u[1], u[2]);
            let mx_u = max3_i32(u[0], u[1], u[2]);
            let mn_v = min3_i32(v[0], v[1], v[2]);
            let mx_v = max3_i32(v[0], v[1], v[2]);
            (ur, dudx, dudy, vr, dvdx, dvdy, mn_u, mx_u, mn_v, mx_v)
        } else {
            (0, 0, 0, 0, 0, 0, 0, 0, 0, 0)
        };

        let (mut r_row, dr_dx, dr_dy, mut g_row, dg_dx, dg_dy, mut b_row, db_dx, db_dy) = if is_shaded {
            let r0_64 = r[0] as i64;
            let r1_64 = r[1] as i64;
            let r2_64 = r[2] as i64;
            let g0_64 = g[0] as i64;
            let g1_64 = g[1] as i64;
            let g2_64 = g[2] as i64;
            let b0_64 = b[0] as i64;
            let b1_64 = b[1] as i64;
            let b2_64 = b[2] as i64;
            let drdx = (((a12 * r0_64 + a20 * r1_64 + a01 * r2_64) << 16) / area) as i32;
            let drdy = (((b12 * r0_64 + b20 * r1_64 + b01 * r2_64) << 16) / area) as i32;
            let dgdx = (((a12 * g0_64 + a20 * g1_64 + a01 * g2_64) << 16) / area) as i32;
            let dgdy = (((b12 * g0_64 + b20 * g1_64 + b01 * g2_64) << 16) / area) as i32;
            let dbdx = (((a12 * b0_64 + a20 * b1_64 + a01 * b2_64) << 16) / area) as i32;
            let dbdy = (((b12 * b0_64 + b20 * b1_64 + b01 * b2_64) << 16) / area) as i32;
            let rr = ((((w0_row * r0_64 + w1_row * r1_64 + w2_row * r2_64) << 16) / area) as i32)
                .wrapping_add(0x8000);
            let gr = ((((w0_row * g0_64 + w1_row * g1_64 + w2_row * g2_64) << 16) / area) as i32)
                .wrapping_add(0x8000);
            let br = ((((w0_row * b0_64 + w1_row * b1_64 + w2_row * b2_64) << 16) / area) as i32)
                .wrapping_add(0x8000);
            (rr, drdx, drdy, gr, dgdx, dgdy, br, dbdx, dbdy)
        } else {
            (0, 0, 0, 0, 0, 0, 0, 0, 0)
        };

        let use_dither = self.dither && (is_shaded || (is_tex && !is_raw));
        let mut flat_col = pack_rgb15(r[0], g[0], b[0], false);
        if self.set_mask_bit {
            flat_col |= 0x8000;
        }
        let use_hires = self.scale > 1;
        let hw = VRAM_W * (self.scale as usize);

        let mut py = by0;
        while py <= by1 {
            let mut w0 = w0_row;
            let mut w1 = w1_row;
            let mut w2 = w2_row;
            let mut u_cur = u_row;
            let mut v_cur = v_row;
            let mut r_cur = r_row;
            let mut g_cur = g_row;
            let mut b_cur = b_row;
            let row_base = if use_hires { (py as usize) * hw } else { (py as usize) * VRAM_W };
            let mut entered = false;

            let mut px = bx0;
            while px <= bx1 {
                if (w0 + bias0) >= 0 && (w1 + bias1) >= 0 && (w2 + bias2) >= 0 {
                    entered = true;
                    let (mut col, pixel_semi) = if is_tex {
                        let tu = clamp_i32_range(u_cur >> 16, min_u, max_u);
                        let tv = clamp_i32_range(v_cur >> 16, min_v, max_v);
                        let tex = self.sample_texel(tu, tv, clut_x, clut_y);
                        if tex == 0 {
                            w0 += a12;
                            w1 += a20;
                            w2 += a01;
                            u_cur = u_cur.wrapping_add(du_dx);
                            v_cur = v_cur.wrapping_add(dv_dx);
                            r_cur = r_cur.wrapping_add(dr_dx);
                            g_cur = g_cur.wrapping_add(dg_dx);
                            b_cur = b_cur.wrapping_add(db_dx);
                            px += 1;
                            continue;
                        }
                        let stp = (tex & 0x8000) != 0;
                        let c = if is_raw {
                            tex
                        } else {
                            let (cr, cg, cb) = if is_shaded {
                                (
                                    cb_clamp(r_cur >> 16),
                                    cb_clamp(g_cur >> 16),
                                    cb_clamp(b_cur >> 16),
                                )
                            } else {
                                (r[0], g[0], b[0])
                            };
                            let tr = ((tex & 31) as i32) * cr;
                            let tg = (((tex >> 5) & 31) as i32) * cg;
                            let tb = (((tex >> 10) & 31) as i32) * cb;
                            let d = if use_dither { DITHER_TABLE[(py & 3) as usize][(px & 3) as usize] } else { 0 };
                            let or5 = clamp_u8_5((tr >> 7) + (d >> 3));
                            let og5 = clamp_u8_5((tg >> 7) + (d >> 3));
                            let ob5 = clamp_u8_5((tb >> 7) + (d >> 3));
                            or5 | (og5 << 5) | (ob5 << 10) | if stp { 0x8000 } else { 0 }
                        };
                        (c, is_semi && stp)
                    } else if is_shaded {
                        let rr = cb_clamp(r_cur >> 16);
                        let gg = cb_clamp(g_cur >> 16);
                        let bb = cb_clamp(b_cur >> 16);
                        let d = if use_dither { DITHER_TABLE[(py & 3) as usize][(px & 3) as usize] } else { 0 };
                        (pack_rgb15(rr + d, gg + d, bb + d, false), is_semi)
                    } else {
                        (flat_col, is_semi)
                    };

                    let idx = row_base + (px as usize);
                    if use_hires {
                        let bg = self.hires_vram[idx];
                        if !self.check_mask_bit || (bg & 0x8000) == 0 {
                            if pixel_semi {
                                col = blend_semi(bg, col, self.semi_mode);
                            }
                            if self.set_mask_bit {
                                col |= 0x8000;
                            }
                            self.hires_vram[idx] = col;
                        }
                    } else {
                        let bg = self.vram[idx];
                        if !self.check_mask_bit || (bg & 0x8000) == 0 {
                            if pixel_semi {
                                col = blend_semi(bg, col, self.semi_mode);
                            }
                            if self.set_mask_bit {
                                col |= 0x8000;
                            }
                            self.vram[idx] = col;
                        }
                    }
                } else if entered {
                    // Triangle is convex: once we exit the active span on this scanline, we are done!
                    break;
                }
                w0 += a12;
                w1 += a20;
                w2 += a01;
                if is_tex {
                    u_cur = u_cur.wrapping_add(du_dx);
                    v_cur = v_cur.wrapping_add(dv_dx);
                }
                if is_shaded {
                    r_cur = r_cur.wrapping_add(dr_dx);
                    g_cur = g_cur.wrapping_add(dg_dx);
                    b_cur = b_cur.wrapping_add(db_dx);
                }
                px += 1;
            }
            w0_row += b12;
            w1_row += b20;
            w2_row += b01;
            if is_tex {
                u_row = u_row.wrapping_add(du_dy);
                v_row = v_row.wrapping_add(dv_dy);
            }
            if is_shaded {
                r_row = r_row.wrapping_add(dr_dy);
                g_row = g_row.wrapping_add(dg_dy);
                b_row = b_row.wrapping_add(db_dy);
            }
            py += 1;
        }
    }

    fn exec_line(&mut self, op: u32) {
        let is_shaded = (op & 0x10) != 0;
        let is_poly = (op & 0x08) != 0;
        let is_semi = (op & 0x02) != 0;
        let c0 = self.cmd_buf[0];
        let v0 = self.cmd_buf[1];
        let (c1, v1) = if is_shaded {
            (self.cmd_buf[2], self.cmd_buf[3])
        } else {
            (c0, self.cmd_buf[2])
        };
        self.draw_line(v0, c0, v1, c1, is_shaded, is_semi);
        if is_poly {
            self.polyline_active = true;
            self.polyline_shaded = is_shaded;
            self.polyline_semi = is_semi;
            self.polyline_color0 = c1;
            self.polyline_v0 = v1;
            self.polyline_need_color = is_shaded;
        }
        self.prims_this_frame += 1;
    }

    fn draw_line(&mut self, v0: u32, c0: u32, v1: u32, c1: u32, shaded: bool, semi: bool) {
        let s = self.scale as i32;
        let x0 = (sign_ext_11(v0 & 0x7FF) + self.off_x) * s;
        let y0 = (sign_ext_11((v0 >> 16) & 0x7FF) + self.off_y) * s;
        let x1 = (sign_ext_11(v1 & 0x7FF) + self.off_x) * s;
        let y1 = (sign_ext_11((v1 >> 16) & 0x7FF) + self.off_y) * s;
        let dx = (x1 - x0).abs();
        let dy = (y1 - y0).abs();
        if dx >= 1024 * s || dy >= 512 * s {
            return;
        }
        let steps = if dx > dy { dx } else { dy };
        let r0 = (c0 & 0xFF) as i32;
        let g0 = ((c0 >> 8) & 0xFF) as i32;
        let b0 = ((c0 >> 16) & 0xFF) as i32;
        let r1 = (c1 & 0xFF) as i32;
        let g1 = ((c1 >> 8) & 0xFF) as i32;
        let b1 = ((c1 >> 16) & 0xFF) as i32;

        if steps == 0 {
            let col = pack_rgb15(r0, g0, b0, false);
            if self.scale > 1 {
                self.write_pixel_hires(x0, y0, col, semi);
            } else {
                self.write_pixel_1x(x0, y0, col, semi);
            }
            return;
        }
        let mut i = 0i32;
        while i <= steps {
            let px = x0 + (x1 - x0) * i / steps;
            let py = y0 + (y1 - y0) * i / steps;
            let col = if shaded {
                let rr = r0 + (r1 - r0) * i / steps;
                let gg = g0 + (g1 - g0) * i / steps;
                let bb = b0 + (b1 - b0) * i / steps;
                pack_rgb15(rr, gg, bb, false)
            } else {
                pack_rgb15(r0, g0, b0, false)
            };
            if self.scale > 1 {
                self.write_pixel_hires(px, py, col, semi);
            } else {
                self.write_pixel_1x(px, py, col, semi);
            }
            i += 1;
        }
    }

    fn exec_rect(&mut self, op: u32) {
        let is_tex = (op & 0x04) != 0;
        let is_semi = (op & 0x02) != 0;
        let is_raw = (op & 0x01) != 0;
        let size_code = (op >> 3) & 3;

        let col = self.cmd_buf[0];
        let cr = (col & 0xFF) as i32;
        let cg = ((col >> 8) & 0xFF) as i32;
        let cb = ((col >> 16) & 0xFF) as i32;
        let flat = pack_rgb15(cr, cg, cb, false);

        let xy = self.cmd_buf[1];
        let x0 = sign_ext_11(xy & 0x7FF) + self.off_x;
        let y0 = sign_ext_11((xy >> 16) & 0x7FF) + self.off_y;

        let mut idx = 2usize;
        let mut u0 = 0i32;
        let mut v0 = 0i32;
        let mut clut_x = 0usize;
        let mut clut_y = 0usize;
        if is_tex {
            let uv = self.cmd_buf[idx];
            idx += 1;
            u0 = (uv & 0xFF) as i32;
            v0 = ((uv >> 8) & 0xFF) as i32;
            let clut = uv >> 16;
            clut_x = ((clut & 0x3F) as usize) * 16;
            clut_y = ((clut >> 6) & 0x1FF) as usize;
        }

        let (w, h) = match size_code {
            0 => {
                let wh = self.cmd_buf[idx];
                ((wh & 0x3FF) as i32, ((wh >> 16) & 0x1FF) as i32)
            }
            1 => (1, 1),
            2 => (8, 8),
            _ => (16, 16),
        };

        let du = if self.tex_flip_x { -1i32 } else { 1i32 };
        let dv = if self.tex_flip_y { -1i32 } else { 1i32 };
        let s = self.scale as i32;

        let mut dy = 0i32;
        while dy < h {
            let py = y0 + dy;
            if py >= self.clip_y1 && py <= self.clip_y2 {
                let mut dx = 0i32;
                while dx < w {
                    let px = x0 + dx;
                    if px >= self.clip_x1 && px <= self.clip_x2 {
                        let (c_out, psemi) = if is_tex {
                            let tex = self.sample_texel(u0 + dx * du, v0 + dy * dv, clut_x, clut_y);
                            if tex == 0 {
                                dx += 1;
                                continue;
                            }
                            let stp = (tex & 0x8000) != 0;
                            let mc = if is_raw {
                                tex
                            } else {
                                let r5 = clamp_u8_5((((tex & 31) as i32) * cr) >> 7);
                                let g5 = clamp_u8_5(((((tex >> 5) & 31) as i32) * cg) >> 7);
                                let b5 = clamp_u8_5(((((tex >> 10) & 31) as i32) * cb) >> 7);
                                r5 | (g5 << 5) | (b5 << 10) | if stp { 0x8000 } else { 0 }
                            };
                            (mc, is_semi && stp)
                        } else {
                            (flat, is_semi)
                        };
                        if self.scale > 1 {
                            let mut sy = 0i32;
                            while sy < s {
                                let mut sx = 0i32;
                                while sx < s {
                                    self.write_pixel_hires(px * s + sx, py * s + sy, c_out, psemi);
                                    sx += 1;
                                }
                                sy += 1;
                            }
                        } else {
                            self.write_pixel_1x(px, py, c_out, psemi);
                        }
                    }
                    dx += 1;
                }
            }
            dy += 1;
        }
        self.prims_this_frame += 1;
    }
}

fn cb_clamp(v: i32) -> i32 {
    if v < 0 { 0 } else if v > 255 { 255 } else { v }
}

fn min3_i32(a: i32, b: i32, c: i32) -> i32 {
    let ab = if a < b { a } else { b };
    if ab < c { ab } else { c }
}

fn max3_i32(a: i32, b: i32, c: i32) -> i32 {
    let ab = if a > b { a } else { b };
    if ab > c { ab } else { c }
}

fn clamp_i32_range(v: i32, lo: i32, hi: i32) -> i32 {
    if v < lo { lo } else if v > hi { hi } else { v }
}

fn gp0_cmd_len(op: u32) -> usize {
    match op {
        0x00 | 0x01 | 0x1F | 0xE1..=0xFF => 1,
        0x02 => 3,
        0x20..=0x23 => 4,
        0x24..=0x27 => 7,
        0x28..=0x2B => 5,
        0x2C..=0x2F => 9,
        0x30..=0x33 => 6,
        0x34..=0x37 => 9,
        0x38..=0x3B => 8,
        0x3C..=0x3F => 12,
        0x40..=0x4F => 3,
        0x50..=0x5F => 4,
        0x60..=0x63 => 3,
        0x64..=0x67 => 4,
        0x68..=0x6B => 2,
        0x6C..=0x6F => 3,
        0x70..=0x73 => 2,
        0x74..=0x77 => 3,
        0x78..=0x7B => 2,
        0x7C..=0x7F => 3,
        0x80..=0x9F => 4,
        0xA0..=0xDF => 3,
        _ => 1,
    }
}
