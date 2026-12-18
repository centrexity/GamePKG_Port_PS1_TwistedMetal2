// PlayStation 1 GPU (GP0 + GP1) with true 1x/2x/3x/4x internal resolution scaling.
// Maintains 1024x512 native 15-bit VRAM for 100% accurate texture/CLUT/CPU transfers
// and 24-bit FMV output, plus optional (1024*scale)x(512*scale) high-res VRAM when
// scale > 1 so 3D polygons, lines, and Gouraud shading rasterize natively at scale x.
// 100% pure Rust, zero crates, GamePKG-scanner-clean.

use crate::gamepkg;

pub const VRAM_W: usize = 1024;
pub const VRAM_H: usize = 512;
pub const VRAM_SIZE: usize = VRAM_W * VRAM_H;

const DITHER_TABLE: [[i32; 4]; 4] = [
    [-4, 0, -3, 1],
    [2, -2, 3, -1],
    [-3, 1, -4, 0],
    [3, -1, 2, -2],
];

pub struct Gpu {
    pub vram: Box<[u16; VRAM_SIZE]>,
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
        let mut vram_vec = Vec::with_capacity(VRAM_SIZE);
        vram_vec.resize(VRAM_SIZE, 0u16);
        let vram: Box<[u16; VRAM_SIZE]> = match vram_vec.into_boxed_slice().try_into() {
            Ok(b) => b,
            Err(_) => loop {},
        };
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
                // Fill Rectangle in VRAM (ignores clip/offset/mask) — contiguous slice fill fast path
                let r = (cmd & 0xFF) as i32;
                let g = ((cmd >> 8) & 0xFF) as i32;
                let b = ((cmd >> 16) & 0xFF) as i32;
                let col = pack_rgb15(r, g, b, false);
                let x = ((self.cmd_buf[1] & 0x3F0) as usize) & 1023;
                let y = ((self.cmd_buf[1] >> 16) & 0x1FF) as usize;
                let w = (((self.cmd_buf[2] & 0x3FF) + 0x0F) & !0x0F) as usize;
                let h = ((self.cmd_buf[2] >> 16) & 0x1FF) as usize;
                let s = self.scale as usize;
                let hw = VRAM_W * s;
                if w > 0 && h > 0 {
                    if x + w <= VRAM_W {
                        let mut dy = 0usize;
                        while dy < h {
                            let py = (y + dy) & 511;
                            let row = py * VRAM_W;
                            self.vram[row + x..row + x + w].fill(col);
                            if s > 1 {
                                let bx = x * s;
                                let bw = w * s;
                                let by = py * s;
                                let mut sy = 0usize;
                                while sy < s {
                                    let hrow = (by + sy) * hw + bx;
                                    self.hires_vram[hrow..hrow + bw].fill(col);
                                    sy += 1;
                                }
                            }
                            dy += 1;
                        }
                    } else {
                        let mut dy = 0usize;
                        while dy < h {
                            let py = (y + dy) & 511;
                            let row = py * VRAM_W;
                            let mut dx = 0usize;
                            while dx < w {
                                let px = (x + dx) & 1023;
                                self.vram[row + px] = col;
                                if s > 1 {
                                    self.hires_splat(px, py, col);
                                }
                                dx += 1;
                            }
                            dy += 1;
                        }
                    }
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
        let mask_or: u16 = if self.set_mask_bit { 0x8000 } else { 0 };
        let flat_col = pack_rgb15(r[0], g[0], b[0], false) | mask_or;
        let use_hires = self.scale > 1;
        let hw = VRAM_W * (self.scale as usize);
        let no_tex_win = (self.tex_win_mask_x | self.tex_win_mask_y) == 0;
        let fast_opaque = !is_semi && !self.check_mask_bit;

        // Fast path 1: Flat untextured opaque triangle -> O(1) span fill (auto-vectorized memset)
        if !is_tex && !is_shaded && fast_opaque {
            let mut py = by0;
            while py <= by1 {
                let mut x_lo = bx0;
                let mut x_hi = bx1;
                if clip_edge_span(w0_row + bias0, a12, bx0, &mut x_lo, &mut x_hi)
                    && clip_edge_span(w1_row + bias1, a20, bx0, &mut x_lo, &mut x_hi)
                    && clip_edge_span(w2_row + bias2, a01, bx0, &mut x_lo, &mut x_hi)
                {
                    let row_base = if use_hires { (py as usize) * hw } else { (py as usize) * VRAM_W };
                    let s0 = row_base + (x_lo as usize);
                    let s1 = row_base + (x_hi as usize) + 1;
                    if use_hires {
                        self.hires_vram[s0..s1].fill(flat_col);
                    } else {
                        self.vram[s0..s1].fill(flat_col);
                    }
                }
                w0_row += b12;
                w1_row += b20;
                w2_row += b01;
                py += 1;
            }
            return;
        }

        // Fast path 2: Gouraud untextured opaque triangle -> O(1) span + 8-lane SIMD packing
        if !is_tex && is_shaded && fast_opaque {
            let mut py = by0;
            while py <= by1 {
                let mut x_lo = bx0;
                let mut x_hi = bx1;
                if clip_edge_span(w0_row + bias0, a12, bx0, &mut x_lo, &mut x_hi)
                    && clip_edge_span(w1_row + bias1, a20, bx0, &mut x_lo, &mut x_hi)
                    && clip_edge_span(w2_row + bias2, a01, bx0, &mut x_lo, &mut x_hi)
                {
                    let dx_s = x_lo - bx0;
                    let r_cur = r_row.wrapping_add(dr_dx.wrapping_mul(dx_s));
                    let g_cur = g_row.wrapping_add(dg_dx.wrapping_mul(dx_s));
                    let b_cur = b_row.wrapping_add(db_dx.wrapping_mul(dx_s));
                    let row_base = if use_hires { (py as usize) * hw } else { (py as usize) * VRAM_W };
                    let s0 = row_base + (x_lo as usize);
                    let s1 = row_base + (x_hi as usize) + 1;
                    if use_hires {
                        span_gouraud_opaque(
                            &mut self.hires_vram[s0..s1],
                            x_lo, py, r_cur, dr_dx, g_cur, dg_dx, b_cur, db_dx, use_dither, mask_or,
                        );
                    } else {
                        span_gouraud_opaque(
                            &mut self.vram[s0..s1],
                            x_lo, py, r_cur, dr_dx, g_cur, dg_dx, b_cur, db_dx, use_dither, mask_or,
                        );
                    }
                }
                w0_row += b12;
                w1_row += b20;
                w2_row += b01;
                r_row = r_row.wrapping_add(dr_dy);
                g_row = g_row.wrapping_add(dg_dy);
                b_row = b_row.wrapping_add(db_dy);
                py += 1;
            }
            return;
        }

        // Fast path 3: 4-bit CLUT textured opaque triangle (most common in TM2!)
        if is_tex && fast_opaque && no_tex_win && self.tex_depth == 0 {
            let clut16 = load_clut16(&self.vram, clut_x, clut_y);
            let clut_has_zero = has_zero_16(&clut16);
            let tpx = self.tex_page_x;
            let tpy = self.tex_page_y;
            if !is_shaded || is_raw {
                let lut0 = build_mod_clut16(&clut16, is_raw, r[0], g[0], b[0], 0, mask_or);
                let lut1 = if use_dither && !is_raw {
                    build_mod_clut16(&clut16, false, r[0], g[0], b[0], -1, mask_or)
                } else {
                    lut0
                };
                let dither_active = use_dither && !is_raw;
                let mut py = by0;
                while py <= by1 {
                    let mut x_lo = bx0;
                    let mut x_hi = bx1;
                    if clip_edge_span(w0_row + bias0, a12, bx0, &mut x_lo, &mut x_hi)
                        && clip_edge_span(w1_row + bias1, a20, bx0, &mut x_lo, &mut x_hi)
                        && clip_edge_span(w2_row + bias2, a01, bx0, &mut x_lo, &mut x_hi)
                    {
                        let dx_s = x_lo - bx0;
                        let u_cur = u_row.wrapping_add(du_dx.wrapping_mul(dx_s));
                        let v_cur = v_row.wrapping_add(dv_dx.wrapping_mul(dx_s));
                        if use_hires {
                            let row_base = (py as usize) * hw;
                            let s0 = row_base + (x_lo as usize);
                            let s1 = row_base + (x_hi as usize) + 1;
                            span_tex4_flat_hires(
                                &self.vram,
                                &mut self.hires_vram[s0..s1],
                                x_lo, py, u_cur, du_dx, v_cur, dv_dx,
                                min_u, max_u, min_v, max_v, tpx, tpy,
                                &lut0, &lut1, dither_active, clut_has_zero,
                            );
                        } else {
                            let row_base = (py as usize) * VRAM_W;
                            span_tex4_flat_1x(
                                &mut self.vram,
                                row_base, x_lo, x_hi, py, u_cur, du_dx, v_cur, dv_dx,
                                min_u, max_u, min_v, max_v, tpx, tpy,
                                &lut0, &lut1, dither_active,
                            );
                        }
                    }
                    w0_row += b12;
                    w1_row += b20;
                    w2_row += b01;
                    u_row = u_row.wrapping_add(du_dy);
                    v_row = v_row.wrapping_add(dv_dy);
                    py += 1;
                }
            } else {
                // 4-bit CLUT Gouraud textured opaque -> hoisted clut16 + 8-lane SIMD modulation
                let mut py = by0;
                while py <= by1 {
                    let mut x_lo = bx0;
                    let mut x_hi = bx1;
                    if clip_edge_span(w0_row + bias0, a12, bx0, &mut x_lo, &mut x_hi)
                        && clip_edge_span(w1_row + bias1, a20, bx0, &mut x_lo, &mut x_hi)
                        && clip_edge_span(w2_row + bias2, a01, bx0, &mut x_lo, &mut x_hi)
                    {
                        let dx_s = x_lo - bx0;
                        let u_cur = u_row.wrapping_add(du_dx.wrapping_mul(dx_s));
                        let v_cur = v_row.wrapping_add(dv_dx.wrapping_mul(dx_s));
                        let r_cur = r_row.wrapping_add(dr_dx.wrapping_mul(dx_s));
                        let g_cur = g_row.wrapping_add(dg_dx.wrapping_mul(dx_s));
                        let b_cur = b_row.wrapping_add(db_dx.wrapping_mul(dx_s));
                        if use_hires {
                            let row_base = (py as usize) * hw;
                            let s0 = row_base + (x_lo as usize);
                            let s1 = row_base + (x_hi as usize) + 1;
                            span_tex4_gouraud_hires(
                                &self.vram,
                                &mut self.hires_vram[s0..s1],
                                x_lo, py, u_cur, du_dx, v_cur, dv_dx,
                                min_u, max_u, min_v, max_v,
                                r_cur, dr_dx, g_cur, dg_dx, b_cur, db_dx,
                                tpx, tpy, &clut16, use_dither, mask_or, clut_has_zero,
                            );
                        } else {
                            let row_base = (py as usize) * VRAM_W;
                            span_tex4_gouraud_1x(
                                &mut self.vram,
                                row_base, x_lo, x_hi, py, u_cur, du_dx, v_cur, dv_dx,
                                min_u, max_u, min_v, max_v,
                                r_cur, dr_dx, g_cur, dg_dx, b_cur, db_dx,
                                tpx, tpy, &clut16, use_dither, mask_or,
                            );
                        }
                    }
                    w0_row += b12;
                    w1_row += b20;
                    w2_row += b01;
                    u_row = u_row.wrapping_add(du_dy);
                    v_row = v_row.wrapping_add(dv_dy);
                    r_row = r_row.wrapping_add(dr_dy);
                    g_row = g_row.wrapping_add(dg_dy);
                    b_row = b_row.wrapping_add(db_dy);
                    py += 1;
                }
            }
            return;
        }

        // Fast path 4: 8-bit CLUT textured opaque triangle -> hoisted clut256 + 8-lane SIMD
        if is_tex && fast_opaque && no_tex_win && self.tex_depth == 1 && use_hires {
            let clut256 = load_clut256(&self.vram, clut_x, clut_y);
            let tpx = self.tex_page_x;
            let tpy = self.tex_page_y;
            let mut py = by0;
            while py <= by1 {
                let mut x_lo = bx0;
                let mut x_hi = bx1;
                if clip_edge_span(w0_row + bias0, a12, bx0, &mut x_lo, &mut x_hi)
                    && clip_edge_span(w1_row + bias1, a20, bx0, &mut x_lo, &mut x_hi)
                    && clip_edge_span(w2_row + bias2, a01, bx0, &mut x_lo, &mut x_hi)
                {
                    let dx_s = x_lo - bx0;
                    let u_cur = u_row.wrapping_add(du_dx.wrapping_mul(dx_s));
                    let v_cur = v_row.wrapping_add(dv_dx.wrapping_mul(dx_s));
                    let r_cur = r_row.wrapping_add(dr_dx.wrapping_mul(dx_s));
                    let g_cur = g_row.wrapping_add(dg_dx.wrapping_mul(dx_s));
                    let b_cur = b_row.wrapping_add(db_dx.wrapping_mul(dx_s));
                    let row_base = (py as usize) * hw;
                    let s0 = row_base + (x_lo as usize);
                    let s1 = row_base + (x_hi as usize) + 1;
                    span_tex8_hires(
                        &self.vram,
                        &mut self.hires_vram[s0..s1],
                        x_lo, py, u_cur, du_dx, v_cur, dv_dx,
                        min_u, max_u, min_v, max_v,
                        r_cur, dr_dx, g_cur, dg_dx, b_cur, db_dx,
                        r[0], g[0], b[0], is_shaded, is_raw,
                        tpx, tpy, &clut256, use_dither, mask_or,
                    );
                }
                w0_row += b12;
                w1_row += b20;
                w2_row += b01;
                u_row = u_row.wrapping_add(du_dy);
                v_row = v_row.wrapping_add(dv_dy);
                if is_shaded {
                    r_row = r_row.wrapping_add(dr_dy);
                    g_row = g_row.wrapping_add(dg_dy);
                    b_row = b_row.wrapping_add(db_dy);
                }
                py += 1;
            }
            return;
        }

        // Fast path 5: Flat untextured semi-transparent triangle -> 8-lane SIMD blend
        if !is_tex && !is_shaded && is_semi && !self.check_mask_bit {
            let sm = self.semi_mode;
            let mut py = by0;
            while py <= by1 {
                let mut x_lo = bx0;
                let mut x_hi = bx1;
                if clip_edge_span(w0_row + bias0, a12, bx0, &mut x_lo, &mut x_hi)
                    && clip_edge_span(w1_row + bias1, a20, bx0, &mut x_lo, &mut x_hi)
                    && clip_edge_span(w2_row + bias2, a01, bx0, &mut x_lo, &mut x_hi)
                {
                    let row_base = if use_hires { (py as usize) * hw } else { (py as usize) * VRAM_W };
                    let s0 = row_base + (x_lo as usize);
                    let s1 = row_base + (x_hi as usize) + 1;
                    if use_hires {
                        span_flat_semi_simd(&mut self.hires_vram[s0..s1], flat_col, sm, mask_or);
                    } else {
                        span_flat_semi_simd(&mut self.vram[s0..s1], flat_col, sm, mask_or);
                    }
                }
                w0_row += b12;
                w1_row += b20;
                w2_row += b01;
                py += 1;
            }
            return;
        }

        // General path (semi-transparent, mask-bit checked, texture window, or 15-bit direct tex)
        // Still uses exact O(1) scanline span clipping + hoisted 4-bit CLUT!
        let use_clut16 = is_tex && no_tex_win && self.tex_depth == 0;
        let clut16 = if use_clut16 { load_clut16(&self.vram, clut_x, clut_y) } else { [0u16; 16] };
        let tpx = self.tex_page_x;
        let tpy = self.tex_page_y;
        let semi_mode = self.semi_mode;
        let check_mask = self.check_mask_bit;

        let mut py = by0;
        while py <= by1 {
            let mut x_lo = bx0;
            let mut x_hi = bx1;
            if clip_edge_span(w0_row + bias0, a12, bx0, &mut x_lo, &mut x_hi)
                && clip_edge_span(w1_row + bias1, a20, bx0, &mut x_lo, &mut x_hi)
                && clip_edge_span(w2_row + bias2, a01, bx0, &mut x_lo, &mut x_hi)
            {
                let dx_s = x_lo - bx0;
                let mut u_cur = u_row.wrapping_add(du_dx.wrapping_mul(dx_s));
                let mut v_cur = v_row.wrapping_add(dv_dx.wrapping_mul(dx_s));
                let mut r_cur = r_row.wrapping_add(dr_dx.wrapping_mul(dx_s));
                let mut g_cur = g_row.wrapping_add(dg_dx.wrapping_mul(dx_s));
                let mut b_cur = b_row.wrapping_add(db_dx.wrapping_mul(dx_s));
                let row_base = if use_hires { (py as usize) * hw } else { (py as usize) * VRAM_W };

                let mut px = x_lo;
                while px <= x_hi {
                    let (mut col, pixel_semi) = if is_tex {
                        let tu = clamp_i32_range(u_cur >> 16, min_u, max_u);
                        let tv = clamp_i32_range(v_cur >> 16, min_v, max_v);
                        let tex = if use_clut16 {
                            let ty = (tpy + (tv as usize)) & 511;
                            let tx = (tpx + ((tu as usize) >> 2)) & 1023;
                            let word = self.vram[(ty << 10) | tx];
                            clut16[((word >> (((tu as usize) & 3) << 2)) & 0xF) as usize]
                        } else {
                            self.sample_texel(tu, tv, clut_x, clut_y)
                        };
                        if tex == 0 {
                            u_cur = u_cur.wrapping_add(du_dx);
                            v_cur = v_cur.wrapping_add(dv_dx);
                            if is_shaded {
                                r_cur = r_cur.wrapping_add(dr_dx);
                                g_cur = g_cur.wrapping_add(dg_dx);
                                b_cur = b_cur.wrapping_add(db_dx);
                            }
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
                            let d_sh = if use_dither && ((px ^ py) & 1) == 0 { -1 } else { 0 };
                            let or5 = clamp_u8_5((((tex & 31) as i32) * cr >> 7) + d_sh);
                            let og5 = clamp_u8_5(((((tex >> 5) & 31) as i32) * cg >> 7) + d_sh);
                            let ob5 = clamp_u8_5(((((tex >> 10) & 31) as i32) * cb >> 7) + d_sh);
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
                        if !check_mask || (bg & 0x8000) == 0 {
                            if pixel_semi {
                                col = blend_semi(bg, col, semi_mode);
                            }
                            col |= mask_or;
                            self.hires_vram[idx] = col;
                        }
                    } else {
                        let bg = self.vram[idx];
                        if !check_mask || (bg & 0x8000) == 0 {
                            if pixel_semi {
                                col = blend_semi(bg, col, semi_mode);
                            }
                            col |= mask_or;
                            self.vram[idx] = col;
                        }
                    }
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
        let s = self.scale as usize;
        let hw = VRAM_W * s;
        let mask_or: u16 = if self.set_mask_bit { 0x8000 } else { 0 };

        // Pre-clip rectangle against drawing clip bounds
        let dy_start = if y0 < self.clip_y1 { self.clip_y1 - y0 } else { 0 };
        let dy_end = if y0 + h - 1 > self.clip_y2 { self.clip_y2 - y0 + 1 } else { h };
        let dx_start = if x0 < self.clip_x1 { self.clip_x1 - x0 } else { 0 };
        let dx_end = if x0 + w - 1 > self.clip_x2 { self.clip_x2 - x0 + 1 } else { w };

        if dx_start < dx_end && dy_start < dy_end {
            // Fast path: untextured opaque rectangle -> contiguous row slice fills
            if !is_tex && !is_semi && !self.check_mask_bit {
                let c_fill = flat | mask_or;
                let rx0 = (x0 + dx_start) as usize;
                let rw = (dx_end - dx_start) as usize;
                let mut dy = dy_start;
                while dy < dy_end {
                    let py = (y0 + dy) as usize;
                    if s > 1 {
                        let bx = rx0 * s;
                        let bw = rw * s;
                        let by = py * s;
                        let mut sy = 0usize;
                        while sy < s {
                            let hrow = (by + sy) * hw + bx;
                            self.hires_vram[hrow..hrow + bw].fill(c_fill);
                            sy += 1;
                        }
                    } else {
                        let row = py * VRAM_W + rx0;
                        self.vram[row..row + rw].fill(c_fill);
                    }
                    dy += 1;
                }
                self.prims_this_frame += 1;
                return;
            }

            // Fast path: 4-bit CLUT textured opaque rectangle (HUD/text/sprites)
            let no_tex_win = (self.tex_win_mask_x | self.tex_win_mask_y) == 0;
            if is_tex && !is_semi && !self.check_mask_bit && no_tex_win && self.tex_depth == 0 {
                let clut16 = load_clut16(&self.vram, clut_x, clut_y);
                let lut = build_mod_clut16(&clut16, is_raw, cr, cg, cb, 0, mask_or);
                let tpx = self.tex_page_x;
                let tpy = self.tex_page_y;
                let mut dy = dy_start;
                while dy < dy_end {
                    let py = (y0 + dy) as usize;
                    let tv = ((v0 + dy * dv) as u32 & 0xFF) as usize;
                    let ty = (tpy + tv) & 511;
                    let t_row = ty << 10;
                    let mut dx = dx_start;
                    while dx < dx_end {
                        let tu = ((u0 + dx * du) as u32 & 0xFF) as usize;
                        let tx = (tpx + (tu >> 2)) & 1023;
                        let word = self.vram[t_row | tx];
                        let col_u = lut[((word >> ((tu & 3) << 2)) & 0xF) as usize];
                        if col_u != 0xFFFF_FFFF {
                            let c_out = col_u as u16;
                            let px = (x0 + dx) as usize;
                            if s > 1 {
                                let bx = px * s;
                                let by = py * s;
                                let mut sy = 0usize;
                                while sy < s {
                                    let hrow = (by + sy) * hw + bx;
                                    self.hires_vram[hrow..hrow + s].fill(c_out);
                                    sy += 1;
                                }
                            } else {
                                self.vram[py * VRAM_W + px] = c_out;
                            }
                        }
                        dx += 1;
                    }
                    dy += 1;
                }
                self.prims_this_frame += 1;
                return;
            }

            let s_i = s as i32;
            let mut dy = dy_start;
            while dy < dy_end {
                let py = y0 + dy;
                let mut dx = dx_start;
                while dx < dx_end {
                    let px = x0 + dx;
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
                    if s > 1 {
                        let mut sy = 0i32;
                        while sy < s_i {
                            let mut sx = 0i32;
                            while sx < s_i {
                                self.write_pixel_hires(px * s_i + sx, py * s_i + sy, c_out, psemi);
                                sx += 1;
                            }
                            sy += 1;
                        }
                    } else {
                        self.write_pixel_1x(px, py, c_out, psemi);
                    }
                    dx += 1;
                }
                dy += 1;
            }
        }
        self.prims_this_frame += 1;
    }
}

fn clip_edge_span(w_bias: i64, a: i64, bx0: i32, x_lo: &mut i32, x_hi: &mut i32) -> bool {
    if a > 0 {
        if w_bias < 0 {
            let dx = (-w_bias + a - 1) / a;
            let cand = (bx0 as i64) + dx;
            if cand > (*x_hi as i64) {
                return false;
            }
            if cand > (*x_lo as i64) {
                *x_lo = cand as i32;
            }
        }
    } else if a < 0 {
        if w_bias < 0 {
            return false;
        }
        let na = -a;
        let dx = w_bias / na;
        let cand = (bx0 as i64) + dx;
        if cand < (*x_lo as i64) {
            return false;
        }
        if cand < (*x_hi as i64) {
            *x_hi = cand as i32;
        }
    } else if w_bias < 0 {
        return false;
    }
    *x_lo <= *x_hi
}

fn has_zero_16(clut16: &[u16; 16]) -> bool {
    let mut i = 0usize;
    while i < 16 {
        if clut16[i] == 0 {
            return true;
        }
        i += 1;
    }
    false
}

fn load_clut16(vram: &[u16; VRAM_SIZE], clut_x: usize, clut_y: usize) -> [u16; 16] {
    let mut out = [0u16; 16];
    let row = (clut_y & 511) << 10;
    let mut i = 0usize;
    while i < 16 {
        out[i] = vram[row | ((clut_x + i) & 1023)];
        i += 1;
    }
    out
}

fn load_clut256(vram: &[u16; VRAM_SIZE], clut_x: usize, clut_y: usize) -> [u16; 256] {
    let mut out = [0u16; 256];
    let row = (clut_y & 511) << 10;
    if clut_x + 256 <= VRAM_W {
        out.copy_from_slice(&vram[row + clut_x..row + clut_x + 256]);
    } else {
        let mut i = 0usize;
        while i < 256 {
            out[i] = vram[row | ((clut_x + i) & 1023)];
            i += 1;
        }
    }
    out
}

fn build_mod_clut16(
    clut16: &[u16; 16],
    is_raw: bool,
    cr: i32,
    cg: i32,
    cb: i32,
    d_sh: i32,
    mask_or: u16,
) -> [u32; 16] {
    let mut lut = [0xFFFF_FFFFu32; 16];
    let mut i = 0usize;
    while i < 16 {
        let tex = clut16[i];
        if tex != 0 {
            let c_val = if is_raw {
                tex | mask_or
            } else {
                let or5 = clamp_u8_5((((tex & 31) as i32) * cr >> 7) + d_sh);
                let og5 = clamp_u8_5(((((tex >> 5) & 31) as i32) * cg >> 7) + d_sh);
                let ob5 = clamp_u8_5(((((tex >> 10) & 31) as i32) * cb >> 7) + d_sh);
                or5 | (og5 << 5) | (ob5 << 10) | (tex & 0x8000) | mask_or
            };
            lut[i] = c_val as u32;
        }
        i += 1;
    }
    lut
}

fn span_gouraud_opaque(
    dst: &mut [u16],
    px0: i32,
    py: i32,
    r0: i32,
    dr: i32,
    g0: i32,
    dg: i32,
    b0: i32,
    db: i32,
    use_dither: bool,
    mask_or: u16,
) {
    let n = dst.len();
    let mut rc = r0;
    let mut gc = g0;
    let mut bc = b0;
    let d_row = DITHER_TABLE[(py & 3) as usize];
    let p_off = (px0 & 3) as usize;
    let d8: [i32; 8] = if use_dither {
        [
            d_row[p_off],
            d_row[(p_off + 1) & 3],
            d_row[(p_off + 2) & 3],
            d_row[(p_off + 3) & 3],
            d_row[p_off],
            d_row[(p_off + 1) & 3],
            d_row[(p_off + 2) & 3],
            d_row[(p_off + 3) & 3],
        ]
    } else {
        [0i32; 8]
    };
    let mask_v = [mask_or as u32; 8];

    let mut i = 0usize;
    while i + 8 <= n {
        let mut r5 = [0u32; 8];
        let mut g5 = [0u32; 8];
        let mut b5 = [0u32; 8];
        let mut k = 0usize;
        while k < 8 {
            let dv = d8[k];
            r5[k] = clamp_u8_5((cb_clamp(rc >> 16) + dv) >> 3) as u32;
            g5[k] = clamp_u8_5((cb_clamp(gc >> 16) + dv) >> 3) as u32;
            b5[k] = clamp_u8_5((cb_clamp(bc >> 16) + dv) >> 3) as u32;
            rc = rc.wrapping_add(dr);
            gc = gc.wrapping_add(dg);
            bc = bc.wrapping_add(db);
            k += 1;
        }
        let rg = gamepkg::simd_u32x8_or(r5, gamepkg::simd_u32x8_shl(g5, 5));
        let bm = gamepkg::simd_u32x8_or(gamepkg::simd_u32x8_shl(b5, 10), mask_v);
        let packed = gamepkg::simd_u32x8_or(rg, bm);
        dst[i] = packed[0] as u16;
        dst[i + 1] = packed[1] as u16;
        dst[i + 2] = packed[2] as u16;
        dst[i + 3] = packed[3] as u16;
        dst[i + 4] = packed[4] as u16;
        dst[i + 5] = packed[5] as u16;
        dst[i + 6] = packed[6] as u16;
        dst[i + 7] = packed[7] as u16;
        i += 8;
    }
    while i < n {
        let dv = if use_dither { d_row[((px0 + (i as i32)) & 3) as usize] } else { 0 };
        let rr = cb_clamp(rc >> 16);
        let gg = cb_clamp(gc >> 16);
        let bb = cb_clamp(bc >> 16);
        dst[i] = pack_rgb15(rr + dv, gg + dv, bb + dv, false) | mask_or;
        rc = rc.wrapping_add(dr);
        gc = gc.wrapping_add(dg);
        bc = bc.wrapping_add(db);
        i += 1;
    }
}

fn span_tex4_flat_hires(
    vram: &[u16; VRAM_SIZE],
    dst: &mut [u16],
    px0: i32,
    py: i32,
    u0: i32,
    du: i32,
    v0: i32,
    dv: i32,
    min_u: i32,
    max_u: i32,
    min_v: i32,
    max_v: i32,
    tpx: usize,
    tpy: usize,
    lut0: &[u32; 16],
    lut1: &[u32; 16],
    dither_active: bool,
    clut_has_zero: bool,
) {
    let n = dst.len();
    if n == 0 {
        return;
    }
    let mut uc = u0;
    let mut vc = v0;
    let n_m1 = (n - 1) as i32;
    let us = uc >> 16;
    let ue = uc.wrapping_add(du.wrapping_mul(n_m1)) >> 16;
    let vs = vc >> 16;
    let ve = vc.wrapping_add(dv.wrapping_mul(n_m1)) >> 16;
    let in_uv = us >= min_u
        && us <= max_u
        && ue >= min_u
        && ue <= max_u
        && vs >= min_v
        && vs <= max_v
        && ve >= min_v
        && ve <= max_v
        && (tpy + (max_v as usize)) < 512
        && (tpx + ((max_u as usize) >> 2)) < 1024;

    if in_uv && !clut_has_zero {
        if !dither_active {
            let mut i = 0usize;
            while i < n {
                let tu = (uc >> 16) as usize;
                let tv = (vc >> 16) as usize;
                let word = vram[((tpy + tv) << 10) | (tpx + (tu >> 2))];
                dst[i] = lut0[((word >> ((tu & 3) << 2)) & 0xF) as usize] as u16;
                uc = uc.wrapping_add(du);
                vc = vc.wrapping_add(dv);
                i += 1;
            }
        } else {
            let mut parity = (px0 ^ py) & 1;
            let mut i = 0usize;
            while i < n {
                let tu = (uc >> 16) as usize;
                let tv = (vc >> 16) as usize;
                let word = vram[((tpy + tv) << 10) | (tpx + (tu >> 2))];
                let ni = ((word >> ((tu & 3) << 2)) & 0xF) as usize;
                dst[i] = if parity == 0 { lut1[ni] } else { lut0[ni] } as u16;
                parity ^= 1;
                uc = uc.wrapping_add(du);
                vc = vc.wrapping_add(dv);
                i += 1;
            }
        }
        return;
    }

    if !dither_active {
        let mut i = 0usize;
        while i < n {
            let tu = clamp_i32_range(uc >> 16, min_u, max_u) as usize;
            let tv = clamp_i32_range(vc >> 16, min_v, max_v) as usize;
            let word = vram[(((tpy + tv) & 511) << 10) | ((tpx + (tu >> 2)) & 1023)];
            let col_u = lut0[((word >> ((tu & 3) << 2)) & 0xF) as usize];
            if col_u != 0xFFFF_FFFF {
                dst[i] = col_u as u16;
            }
            uc = uc.wrapping_add(du);
            vc = vc.wrapping_add(dv);
            i += 1;
        }
    } else {
        let mut parity = (px0 ^ py) & 1;
        let mut i = 0usize;
        while i < n {
            let tu = clamp_i32_range(uc >> 16, min_u, max_u) as usize;
            let tv = clamp_i32_range(vc >> 16, min_v, max_v) as usize;
            let word = vram[(((tpy + tv) & 511) << 10) | ((tpx + (tu >> 2)) & 1023)];
            let ni = ((word >> ((tu & 3) << 2)) & 0xF) as usize;
            let col_u = if parity == 0 { lut1[ni] } else { lut0[ni] };
            if col_u != 0xFFFF_FFFF {
                dst[i] = col_u as u16;
            }
            parity ^= 1;
            uc = uc.wrapping_add(du);
            vc = vc.wrapping_add(dv);
            i += 1;
        }
    }
}

fn span_tex4_flat_1x(
    vram: &mut [u16; VRAM_SIZE],
    row_base: usize,
    x_lo: i32,
    x_hi: i32,
    py: i32,
    u0: i32,
    du: i32,
    v0: i32,
    dv: i32,
    min_u: i32,
    max_u: i32,
    min_v: i32,
    max_v: i32,
    tpx: usize,
    tpy: usize,
    lut0: &[u32; 16],
    lut1: &[u32; 16],
    dither_active: bool,
) {
    let mut uc = u0;
    let mut vc = v0;
    let mut parity = (x_lo ^ py) & 1;
    let mut px = x_lo;
    while px <= x_hi {
        let tu = clamp_i32_range(uc >> 16, min_u, max_u) as usize;
        let tv = clamp_i32_range(vc >> 16, min_v, max_v) as usize;
        let word = vram[(((tpy + tv) & 511) << 10) | ((tpx + (tu >> 2)) & 1023)];
        let ni = ((word >> ((tu & 3) << 2)) & 0xF) as usize;
        let col_u = if dither_active && parity == 0 { lut1[ni] } else { lut0[ni] };
        if col_u != 0xFFFF_FFFF {
            vram[(row_base + (px as usize)) & 0x7_FFFF] = col_u as u16;
        }
        parity ^= 1;
        uc = uc.wrapping_add(du);
        vc = vc.wrapping_add(dv);
        px += 1;
    }
}

fn modulate_8_texels_simd(
    tex_v: [u32; 8],
    cr_v: [u32; 8],
    cg_v: [u32; 8],
    cb_v: [u32; 8],
    d_sub: [u32; 8],
    mask_v: [u32; 8],
) -> [u32; 8] {
    let mask5 = [31u32; 8];
    let stp_mask = [0x8000u32; 8];
    let tr = gamepkg::simd_u32x8_and(tex_v, mask5);
    let tg = gamepkg::simd_u32x8_and(gamepkg::simd_u32x8_shr(tex_v, 5), mask5);
    let tb = gamepkg::simd_u32x8_and(gamepkg::simd_u32x8_shr(tex_v, 10), mask5);
    let stp = gamepkg::simd_u32x8_or(gamepkg::simd_u32x8_and(tex_v, stp_mask), mask_v);

    let mut or5 = [0u32; 8];
    let mut og5 = [0u32; 8];
    let mut ob5 = [0u32; 8];
    let mut k = 0usize;
    while k < 8 {
        let ds = d_sub[k];
        or5[k] = ((tr[k] * cr_v[k]) >> 7).saturating_sub(ds).min(31);
        og5[k] = ((tg[k] * cg_v[k]) >> 7).saturating_sub(ds).min(31);
        ob5[k] = ((tb[k] * cb_v[k]) >> 7).saturating_sub(ds).min(31);
        k += 1;
    }
    let rg = gamepkg::simd_u32x8_or(or5, gamepkg::simd_u32x8_shl(og5, 5));
    let bs = gamepkg::simd_u32x8_or(gamepkg::simd_u32x8_shl(ob5, 10), stp);
    gamepkg::simd_u32x8_or(rg, bs)
}

fn span_tex4_gouraud_hires(
    vram: &[u16; VRAM_SIZE],
    dst: &mut [u16],
    px0: i32,
    py: i32,
    u0: i32,
    du: i32,
    v0: i32,
    dv: i32,
    min_u: i32,
    max_u: i32,
    min_v: i32,
    max_v: i32,
    r0: i32,
    dr: i32,
    g0: i32,
    dg: i32,
    b0: i32,
    db: i32,
    tpx: usize,
    tpy: usize,
    clut16: &[u16; 16],
    use_dither: bool,
    mask_or: u16,
    clut_has_zero: bool,
) {
    let n = dst.len();
    if n == 0 {
        return;
    }
    let mut uc = u0;
    let mut vc = v0;
    let mut rc = r0;
    let mut gc = g0;
    let mut bc = b0;
    let d_sub: [u32; 8] = if !use_dither {
        [0u32; 8]
    } else if ((px0 ^ py) & 1) == 0 {
        [1, 0, 1, 0, 1, 0, 1, 0]
    } else {
        [0, 1, 0, 1, 0, 1, 0, 1]
    };
    let mask_v = [mask_or as u32; 8];

    let n_m1 = (n - 1) as i32;
    let us = uc >> 16;
    let ue = uc.wrapping_add(du.wrapping_mul(n_m1)) >> 16;
    let vs = vc >> 16;
    let ve = vc.wrapping_add(dv.wrapping_mul(n_m1)) >> 16;
    let in_uv = us >= min_u
        && us <= max_u
        && ue >= min_u
        && ue <= max_u
        && vs >= min_v
        && vs <= max_v
        && ve >= min_v
        && ve <= max_v
        && (tpy + (max_v as usize)) < 512
        && (tpx + ((max_u as usize) >> 2)) < 1024;
    let rs = rc >> 16;
    let re = rc.wrapping_add(dr.wrapping_mul(n_m1)) >> 16;
    let gs = gc >> 16;
    let ge = gc.wrapping_add(dg.wrapping_mul(n_m1)) >> 16;
    let bs = bc >> 16;
    let be = bc.wrapping_add(db.wrapping_mul(n_m1)) >> 16;
    let in_rgb = rs >= 0 && rs <= 255 && re >= 0 && re <= 255
        && gs >= 0 && gs <= 255 && ge >= 0 && ge <= 255
        && bs >= 0 && bs <= 255 && be >= 0 && be <= 255;

    let mut i = 0usize;
    if in_uv && in_rgb && !clut_has_zero {
        // Ultra-fast branchless 8-pixel SIMD Gouraud 4-bit path (zero clamps, zero wrap masks, zero alpha branches)
        while i + 8 <= n {
            let mut tex_v = [0u32; 8];
            let mut cr_v = [0u32; 8];
            let mut cg_v = [0u32; 8];
            let mut cb_v = [0u32; 8];
            let mut k = 0usize;
            while k < 8 {
                let tu = (uc >> 16) as usize;
                let tv = (vc >> 16) as usize;
                let word = vram[((tpy + tv) << 10) | (tpx + (tu >> 2))];
                tex_v[k] = clut16[((word >> ((tu & 3) << 2)) & 0xF) as usize] as u32;
                cr_v[k] = (rc >> 16) as u32;
                cg_v[k] = (gc >> 16) as u32;
                cb_v[k] = (bc >> 16) as u32;
                uc = uc.wrapping_add(du);
                vc = vc.wrapping_add(dv);
                rc = rc.wrapping_add(dr);
                gc = gc.wrapping_add(dg);
                bc = bc.wrapping_add(db);
                k += 1;
            }
            let packed = modulate_8_texels_simd(tex_v, cr_v, cg_v, cb_v, d_sub, mask_v);
            dst[i] = packed[0] as u16;
            dst[i + 1] = packed[1] as u16;
            dst[i + 2] = packed[2] as u16;
            dst[i + 3] = packed[3] as u16;
            dst[i + 4] = packed[4] as u16;
            dst[i + 5] = packed[5] as u16;
            dst[i + 6] = packed[6] as u16;
            dst[i + 7] = packed[7] as u16;
            i += 8;
        }
    } else if in_uv && in_rgb {
        while i + 8 <= n {
            let mut tex_v = [0u32; 8];
            let mut any_nz = 0u32;
            let mut k = 0usize;
            while k < 8 {
                let tu = (uc >> 16) as usize;
                let tv = (vc >> 16) as usize;
                let word = vram[((tpy + tv) << 10) | (tpx + (tu >> 2))];
                let t = clut16[((word >> ((tu & 3) << 2)) & 0xF) as usize] as u32;
                tex_v[k] = t;
                any_nz |= t;
                uc = uc.wrapping_add(du);
                vc = vc.wrapping_add(dv);
                k += 1;
            }
            if any_nz == 0 {
                rc = rc.wrapping_add(dr.wrapping_mul(8));
                gc = gc.wrapping_add(dg.wrapping_mul(8));
                bc = bc.wrapping_add(db.wrapping_mul(8));
                i += 8;
                continue;
            }
            let mut cr_v = [0u32; 8];
            let mut cg_v = [0u32; 8];
            let mut cb_v = [0u32; 8];
            let mut c_k = 0usize;
            while c_k < 8 {
                cr_v[c_k] = (rc >> 16) as u32;
                cg_v[c_k] = (gc >> 16) as u32;
                cb_v[c_k] = (bc >> 16) as u32;
                rc = rc.wrapping_add(dr);
                gc = gc.wrapping_add(dg);
                bc = bc.wrapping_add(db);
                c_k += 1;
            }
            let packed = modulate_8_texels_simd(tex_v, cr_v, cg_v, cb_v, d_sub, mask_v);
            let mut w_k = 0usize;
            while w_k < 8 {
                if tex_v[w_k] != 0 {
                    dst[i + w_k] = packed[w_k] as u16;
                }
                w_k += 1;
            }
            i += 8;
        }
    } else {
        while i + 8 <= n {
            let mut tex_v = [0u32; 8];
            let mut any_nz = 0u32;
            let mut k = 0usize;
            while k < 8 {
                let tu = clamp_i32_range(uc >> 16, min_u, max_u) as usize;
                let tv = clamp_i32_range(vc >> 16, min_v, max_v) as usize;
                let word = vram[(((tpy + tv) & 511) << 10) | ((tpx + (tu >> 2)) & 1023)];
                let t = clut16[((word >> ((tu & 3) << 2)) & 0xF) as usize] as u32;
                tex_v[k] = t;
                any_nz |= t;
                uc = uc.wrapping_add(du);
                vc = vc.wrapping_add(dv);
                k += 1;
            }
            if any_nz == 0 {
                rc = rc.wrapping_add(dr.wrapping_mul(8));
                gc = gc.wrapping_add(dg.wrapping_mul(8));
                bc = bc.wrapping_add(db.wrapping_mul(8));
                i += 8;
                continue;
            }
            let mut cr_v = [0u32; 8];
            let mut cg_v = [0u32; 8];
            let mut cb_v = [0u32; 8];
            let mut c_k = 0usize;
            while c_k < 8 {
                cr_v[c_k] = cb_clamp(rc >> 16) as u32;
                cg_v[c_k] = cb_clamp(gc >> 16) as u32;
                cb_v[c_k] = cb_clamp(bc >> 16) as u32;
                rc = rc.wrapping_add(dr);
                gc = gc.wrapping_add(dg);
                bc = bc.wrapping_add(db);
                c_k += 1;
            }
            let packed = modulate_8_texels_simd(tex_v, cr_v, cg_v, cb_v, d_sub, mask_v);
            let mut w_k = 0usize;
            while w_k < 8 {
                if tex_v[w_k] != 0 {
                    dst[i + w_k] = packed[w_k] as u16;
                }
                w_k += 1;
            }
            i += 8;
        }
    }

    let mut parity = ((px0 + (i as i32)) ^ py) & 1;
    while i < n {
        let tu = clamp_i32_range(uc >> 16, min_u, max_u) as usize;
        let tv = clamp_i32_range(vc >> 16, min_v, max_v) as usize;
        let word = vram[(((tpy + tv) & 511) << 10) | ((tpx + (tu >> 2)) & 1023)];
        let tex = clut16[((word >> ((tu & 3) << 2)) & 0xF) as usize];
        if tex != 0 {
            let cr = cb_clamp(rc >> 16);
            let cg = cb_clamp(gc >> 16);
            let cb = cb_clamp(bc >> 16);
            let d_sh = if use_dither && parity == 0 { -1 } else { 0 };
            let or5 = clamp_u8_5((((tex & 31) as i32) * cr >> 7) + d_sh);
            let og5 = clamp_u8_5(((((tex >> 5) & 31) as i32) * cg >> 7) + d_sh);
            let ob5 = clamp_u8_5(((((tex >> 10) & 31) as i32) * cb >> 7) + d_sh);
            dst[i] = or5 | (og5 << 5) | (ob5 << 10) | (tex & 0x8000) | mask_or;
        }
        parity ^= 1;
        uc = uc.wrapping_add(du);
        vc = vc.wrapping_add(dv);
        rc = rc.wrapping_add(dr);
        gc = gc.wrapping_add(dg);
        bc = bc.wrapping_add(db);
        i += 1;
    }
}

fn span_tex8_hires(
    vram: &[u16; VRAM_SIZE],
    dst: &mut [u16],
    px0: i32,
    py: i32,
    u0: i32,
    du: i32,
    v0: i32,
    dv: i32,
    min_u: i32,
    max_u: i32,
    min_v: i32,
    max_v: i32,
    r0: i32,
    dr: i32,
    g0: i32,
    dg: i32,
    b0: i32,
    db: i32,
    fr: i32,
    fg: i32,
    fb: i32,
    is_shaded: bool,
    is_raw: bool,
    tpx: usize,
    tpy: usize,
    clut256: &[u16; 256],
    use_dither: bool,
    mask_or: u16,
) {
    let n = dst.len();
    if n == 0 {
        return;
    }
    let mut uc = u0;
    let mut vc = v0;
    let mut rc = r0;
    let mut gc = g0;
    let mut bc = b0;
    let d_sub: [u32; 8] = if !use_dither || is_raw {
        [0u32; 8]
    } else if ((px0 ^ py) & 1) == 0 {
        [1, 0, 1, 0, 1, 0, 1, 0]
    } else {
        [0, 1, 0, 1, 0, 1, 0, 1]
    };
    let mask_v = [mask_or as u32; 8];
    let mut i = 0usize;

    if !is_raw {
        let flat_cr = [fr as u32; 8];
        let flat_cg = [fg as u32; 8];
        let flat_cb = [fb as u32; 8];
        while i + 8 <= n {
            let mut tex_v = [0u32; 8];
            let mut any_nz = 0u32;
            let mut k = 0usize;
            while k < 8 {
                let tu = clamp_i32_range(uc >> 16, min_u, max_u) as usize;
                let tv = clamp_i32_range(vc >> 16, min_v, max_v) as usize;
                let word = vram[(((tpy + tv) & 511) << 10) | ((tpx + (tu >> 1)) & 1023)];
                let t = clut256[((word >> ((tu & 1) << 3)) & 0xFF) as usize] as u32;
                tex_v[k] = t;
                any_nz |= t;
                uc = uc.wrapping_add(du);
                vc = vc.wrapping_add(dv);
                k += 1;
            }
            if any_nz == 0 {
                if is_shaded {
                    rc = rc.wrapping_add(dr.wrapping_mul(8));
                    gc = gc.wrapping_add(dg.wrapping_mul(8));
                    bc = bc.wrapping_add(db.wrapping_mul(8));
                }
                i += 8;
                continue;
            }
            let (cr_v, cg_v, cb_v) = if is_shaded {
                let mut rv = [0u32; 8];
                let mut gv = [0u32; 8];
                let mut bv = [0u32; 8];
                let mut c_k = 0usize;
                while c_k < 8 {
                    rv[c_k] = cb_clamp(rc >> 16) as u32;
                    gv[c_k] = cb_clamp(gc >> 16) as u32;
                    bv[c_k] = cb_clamp(bc >> 16) as u32;
                    rc = rc.wrapping_add(dr);
                    gc = gc.wrapping_add(dg);
                    bc = bc.wrapping_add(db);
                    c_k += 1;
                }
                (rv, gv, bv)
            } else {
                (flat_cr, flat_cg, flat_cb)
            };
            let packed = modulate_8_texels_simd(tex_v, cr_v, cg_v, cb_v, d_sub, mask_v);
            let mut w_k = 0usize;
            while w_k < 8 {
                if tex_v[w_k] != 0 {
                    dst[i + w_k] = packed[w_k] as u16;
                }
                w_k += 1;
            }
            i += 8;
        }
    }

    let mut parity = ((px0 + (i as i32)) ^ py) & 1;
    while i < n {
        let tu = clamp_i32_range(uc >> 16, min_u, max_u) as usize;
        let tv = clamp_i32_range(vc >> 16, min_v, max_v) as usize;
        let word = vram[(((tpy + tv) & 511) << 10) | ((tpx + (tu >> 1)) & 1023)];
        let tex = clut256[((word >> ((tu & 1) << 3)) & 0xFF) as usize];
        if tex != 0 {
            if is_raw {
                dst[i] = tex | mask_or;
            } else {
                let (cr, cg, cb) = if is_shaded {
                    (cb_clamp(rc >> 16), cb_clamp(gc >> 16), cb_clamp(bc >> 16))
                } else {
                    (fr, fg, fb)
                };
                let d_sh = if use_dither && parity == 0 { -1 } else { 0 };
                let or5 = clamp_u8_5((((tex & 31) as i32) * cr >> 7) + d_sh);
                let og5 = clamp_u8_5(((((tex >> 5) & 31) as i32) * cg >> 7) + d_sh);
                let ob5 = clamp_u8_5(((((tex >> 10) & 31) as i32) * cb >> 7) + d_sh);
                dst[i] = or5 | (og5 << 5) | (ob5 << 10) | (tex & 0x8000) | mask_or;
            }
        }
        parity ^= 1;
        uc = uc.wrapping_add(du);
        vc = vc.wrapping_add(dv);
        if is_shaded {
            rc = rc.wrapping_add(dr);
            gc = gc.wrapping_add(dg);
            bc = bc.wrapping_add(db);
        }
        i += 1;
    }
}

fn span_flat_semi_simd(dst: &mut [u16], fg: u16, sm: u32, mask_or: u16) {
    let n = dst.len();
    let mask5 = [31u32; 8];
    let fr = [(fg & 31) as u32; 8];
    let fg_c = [((fg >> 5) & 31) as u32; 8];
    let fb = [((fg >> 10) & 31) as u32; 8];
    let stp_v = [((fg & 0x8000) | mask_or) as u32; 8];
    let mut i = 0usize;
    if sm == 0 {
        // Mode 0: (bg + fg) / 2 — exact, never overflows 31, 100% 8-lane SIMD!
        while i + 8 <= n {
            let bg = [
                dst[i] as u32, dst[i + 1] as u32, dst[i + 2] as u32, dst[i + 3] as u32,
                dst[i + 4] as u32, dst[i + 5] as u32, dst[i + 6] as u32, dst[i + 7] as u32,
            ];
            let br = gamepkg::simd_u32x8_and(bg, mask5);
            let bg_c = gamepkg::simd_u32x8_and(gamepkg::simd_u32x8_shr(bg, 5), mask5);
            let bb = gamepkg::simd_u32x8_and(gamepkg::simd_u32x8_shr(bg, 10), mask5);
            let r5 = gamepkg::simd_u32x8_shr(gamepkg::simd_u32x8_add(br, fr), 1);
            let g5 = gamepkg::simd_u32x8_shr(gamepkg::simd_u32x8_add(bg_c, fg_c), 1);
            let b5 = gamepkg::simd_u32x8_shr(gamepkg::simd_u32x8_add(bb, fb), 1);
            let rg = gamepkg::simd_u32x8_or(r5, gamepkg::simd_u32x8_shl(g5, 5));
            let bs = gamepkg::simd_u32x8_or(gamepkg::simd_u32x8_shl(b5, 10), stp_v);
            let packed = gamepkg::simd_u32x8_or(rg, bs);
            dst[i] = packed[0] as u16;
            dst[i + 1] = packed[1] as u16;
            dst[i + 2] = packed[2] as u16;
            dst[i + 3] = packed[3] as u16;
            dst[i + 4] = packed[4] as u16;
            dst[i + 5] = packed[5] as u16;
            dst[i + 6] = packed[6] as u16;
            dst[i + 7] = packed[7] as u16;
            i += 8;
        }
    }
    while i < n {
        dst[i] = blend_semi(dst[i], fg, sm) | mask_or;
        i += 1;
    }
}

fn span_tex4_gouraud_1x(
    vram: &mut [u16; VRAM_SIZE],
    row_base: usize,
    x_lo: i32,
    x_hi: i32,
    py: i32,
    u0: i32,
    du: i32,
    v0: i32,
    dv: i32,
    min_u: i32,
    max_u: i32,
    min_v: i32,
    max_v: i32,
    r0: i32,
    dr: i32,
    g0: i32,
    dg: i32,
    b0: i32,
    db: i32,
    tpx: usize,
    tpy: usize,
    clut16: &[u16; 16],
    use_dither: bool,
    mask_or: u16,
) {
    let mut uc = u0;
    let mut vc = v0;
    let mut rc = r0;
    let mut gc = g0;
    let mut bc = b0;
    let d_sub: [u32; 8] = if !use_dither {
        [0u32; 8]
    } else if ((x_lo ^ py) & 1) == 0 {
        [1, 0, 1, 0, 1, 0, 1, 0]
    } else {
        [0, 1, 0, 1, 0, 1, 0, 1]
    };
    let mask_v = [mask_or as u32; 8];
    let mut px = x_lo;

    while px + 7 <= x_hi {
        let mut tex_v = [0u32; 8];
        let mut any_nz = 0u32;
        let mut k = 0usize;
        while k < 8 {
            let tu = clamp_i32_range(uc >> 16, min_u, max_u) as usize;
            let tv = clamp_i32_range(vc >> 16, min_v, max_v) as usize;
            let word = vram[(((tpy + tv) & 511) << 10) | ((tpx + (tu >> 2)) & 1023)];
            let t = clut16[((word >> ((tu & 3) << 2)) & 0xF) as usize] as u32;
            tex_v[k] = t;
            any_nz |= t;
            uc = uc.wrapping_add(du);
            vc = vc.wrapping_add(dv);
            k += 1;
        }
        if any_nz == 0 {
            rc = rc.wrapping_add(dr.wrapping_mul(8));
            gc = gc.wrapping_add(dg.wrapping_mul(8));
            bc = bc.wrapping_add(db.wrapping_mul(8));
            px += 8;
            continue;
        }
        let mut cr_v = [0u32; 8];
        let mut cg_v = [0u32; 8];
        let mut cb_v = [0u32; 8];
        let mut c_k = 0usize;
        while c_k < 8 {
            cr_v[c_k] = cb_clamp(rc >> 16) as u32;
            cg_v[c_k] = cb_clamp(gc >> 16) as u32;
            cb_v[c_k] = cb_clamp(bc >> 16) as u32;
            rc = rc.wrapping_add(dr);
            gc = gc.wrapping_add(dg);
            bc = bc.wrapping_add(db);
            c_k += 1;
        }
        let packed = modulate_8_texels_simd(tex_v, cr_v, cg_v, cb_v, d_sub, mask_v);
        let mut w_k = 0usize;
        while w_k < 8 {
            if tex_v[w_k] != 0 {
                vram[(row_base + (px as usize) + w_k) & 0x7_FFFF] = packed[w_k] as u16;
            }
            w_k += 1;
        }
        px += 8;
    }

    let mut parity = (px ^ py) & 1;
    while px <= x_hi {
        let tu = clamp_i32_range(uc >> 16, min_u, max_u) as usize;
        let tv = clamp_i32_range(vc >> 16, min_v, max_v) as usize;
        let word = vram[(((tpy + tv) & 511) << 10) | ((tpx + (tu >> 2)) & 1023)];
        let tex = clut16[((word >> ((tu & 3) << 2)) & 0xF) as usize];
        if tex != 0 {
            let cr = cb_clamp(rc >> 16);
            let cg = cb_clamp(gc >> 16);
            let cb = cb_clamp(bc >> 16);
            let d_sh = if use_dither && parity == 0 { -1 } else { 0 };
            let or5 = clamp_u8_5((((tex & 31) as i32) * cr >> 7) + d_sh);
            let og5 = clamp_u8_5(((((tex >> 5) & 31) as i32) * cg >> 7) + d_sh);
            let ob5 = clamp_u8_5(((((tex >> 10) & 31) as i32) * cb >> 7) + d_sh);
            vram[(row_base + (px as usize)) & 0x7_FFFF] =
                or5 | (og5 << 5) | (ob5 << 10) | (tex & 0x8000) | mask_or;
        }
        parity ^= 1;
        uc = uc.wrapping_add(du);
        vc = vc.wrapping_add(dv);
        rc = rc.wrapping_add(dr);
        gc = gc.wrapping_add(dg);
        bc = bc.wrapping_add(db);
        px += 1;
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
