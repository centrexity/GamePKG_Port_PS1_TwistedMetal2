// PS1 GPU, in pure Rust. GP0 command decoder + software VRAM rasteriser
// for the dev framebuffer. In a GamePKG package the same decoded
// primitives are submitted through GamePKG image/texture/indexed-draw
// services (textured-v1 profile); no Vulkan/SDL/OS graphics calls here.
// VRAM is 1024x512, 16-bit (15-bit colour + semi-transparency bit).
// Display is 320x240 (the port's internal render). Drawing area and
// offset follow GP0 E3/E4/E5.

pub const VRAM_WIDTH: usize = 1024;
pub const VRAM_HEIGHT: usize = 512;
pub const DISPLAY_WIDTH: usize = 320;
pub const DISPLAY_HEIGHT: usize = 240;

pub struct Gpu {
    pub vram: Vec<u16>,
    pub draw_x0: i32,
    pub draw_y0: i32,
    pub draw_x1: i32,
    pub draw_y1: i32,
    pub offset_x: i32,
    pub offset_y: i32,
    pub texture_page: u32,
    pub texture_x: i32,
    pub texture_y: i32,
    pub clut_x: i32,
    pub clut_y: i32,
    pub texture_window: u32,
    pub display_mode: u32,
    pub triangles: u64,
    pub primitives: u64,
}

pub fn new_gpu() -> Gpu {
    let mut vram: Vec<u16> = Vec::new();
    let mut i: usize = 0;
    while i < VRAM_WIDTH * VRAM_HEIGHT {
        vram.push(0);
        i = i + 1;
    }
    Gpu {
        vram: vram,
        draw_x0: 0,
        draw_y0: 0,
        draw_x1: 1023,
        draw_y1: 511,
        offset_x: 0,
        offset_y: 0,
        texture_page: 0,
        texture_x: 0,
        texture_y: 0,
        clut_x: 0,
        clut_y: 0,
        texture_window: 0,
        display_mode: 0,
        triangles: 0,
        primitives: 0,
    }
}

pub fn rgb_to_15(r: u32, g: u32, b: u32) -> u16 {
    (((r >> 3) & 0x1f) | (((g >> 3) & 0x1f) << 5) | (((b >> 3) & 0x1f) << 10)) as u16
}

pub fn rgb15_to_rgba(pixel: u16) -> u32 {
    let r = ((pixel & 0x1f) as u32) * 255 / 31;
    let g = (((pixel >> 5) & 0x1f) as u32) * 255 / 31;
    let b = (((pixel >> 10) & 0x1f) as u32) * 255 / 31;
    (r << 24) | (g << 16) | (b << 8) | 255
}

impl Gpu {
    pub fn in_draw_area(&self, x: i32, y: i32) -> bool {
        x >= self.draw_x0 && x <= self.draw_x1 && y >= self.draw_y0 && y <= self.draw_y1
    }
    pub fn plot(&mut self, x: i32, y: i32, colour: u16) {
        if x < 0 || y < 0 || x >= VRAM_WIDTH as i32 || y >= VRAM_HEIGHT as i32 {
            return;
        }
        if !self.in_draw_area(x, y) {
            return;
        }
        let index = (y as usize) * VRAM_WIDTH + (x as usize);
        self.vram[index] = colour;
    }
    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, colour: u16) {
        let mut yy = y;
        while yy < y + h {
            let mut xx = x;
            while xx < x + w {
                self.plot(xx, yy, colour);
                xx = xx + 1;
            }
            yy = yy + 1;
        }
        self.primitives = self.primitives + 1;
    }
    pub fn draw_line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, colour: u16) {
        let dx = if x1 > x0 { x1 - x0 } else { x0 - x1 };
        let dy = if y1 > y0 { y1 - y0 } else { y0 - y1 };
        let steps = if dx > dy { dx } else { dy };
        if steps == 0 {
            self.plot(x0, y0, colour);
            return;
        }
        let mut i: i32 = 0;
        while i <= steps {
            let x = x0 + (x1 - x0) * i / steps;
            let y = y0 + (y1 - y0) * i / steps;
            self.plot(x, y, colour);
            i = i + 1;
        }
        self.primitives = self.primitives + 1;
    }
    fn edge(ax: i32, ay: i32, bx: i32, by: i32, px: i32, py: i32) -> i64 {
        ((bx - ax) as i64) * ((py - ay) as i64) - ((by - ay) as i64) * ((px - ax) as i64)
    }
    pub fn draw_triangle(&mut self, p0: [i32; 2], p1: [i32; 2], p2: [i32; 2], colour: u16) {
        let (cx0, cy0, cx1, cy1) = (self.draw_x0, self.draw_y0, self.draw_x1, self.draw_y1);
        self.draw_triangle_in(p0, p1, p2, colour, cx0, cy0, cx1, cy1);
    }
    // As draw_triangle, but the bbox is also clipped to the
    // 320x240 display. The camera path's output is only ever
    // read by present_to_rgba ([0,320)x[0,240)), so pixels
    // outside the display can never be seen; the GP0 path keeps
    // using draw_triangle and its full draw-area clip. The
    // rasterization itself is unchanged (same incremental edge
    // stepping, same inside test), only the loop bounds move.
    pub fn draw_triangle_display(&mut self, p0: [i32; 2], p1: [i32; 2], p2: [i32; 2], colour: u16) {
        self.draw_triangle_in(p0, p1, p2, colour, 0, 0, DISPLAY_WIDTH as i32 - 1, DISPLAY_HEIGHT as i32 - 1);
    }
    // Ceil(a / d) for a possibly-negative a and a positive d,
    // via Euclidean division (Rust / truncates toward zero).
    fn ceil_div_pos(a: i64, d: i64) -> i64 {
        -((-a).div_euclid(d))
    }
    // For one scanline, the x-interval (absolute, clamped to
    // [min_x, max_x]) of pixels inside the triangle, from the
    // three edge values at (min_x, y) and their x-slopes. None
    // when the row has no inside pixel. Exact integer
    // arithmetic: each edge is linear in x, so the inside set
    // is the intersection of three half-lines, and the bounds
    // are the exact ceil/floor of the crossings. For area < 0
    // the inequalities flip, which is the same as negating the
    // edge values and slopes.
    pub fn span_bounds(w0: i64, w1: i64, w2: i64, s0: i64, s1: i64, s2: i64, area: i64, min_x: i32, max_x: i32) -> Option<(i32, i32)> {
        let ws = [w0, w1, w2];
        let ss = [s0, s1, s2];
        let mut lo: i64 = 0;
        let mut hi: i64 = (max_x - min_x) as i64;
        let mut i: usize = 0;
        while i < 3 {
            let mut w = ws[i];
            let mut s = ss[i];
            if area < 0 {
                w = -w;
                s = -s;
            }
            if s > 0 {
                let need = Self::ceil_div_pos(-w, s);
                if need > lo {
                    lo = need;
                }
            } else if s < 0 {
                let lim = w.div_euclid(-s);
                if lim < hi {
                    hi = lim;
                }
            } else if w < 0 {
                return None;
            }
            i = i + 1;
        }
        if lo > hi {
            return None;
        }
        Some(((min_x as i64 + lo) as i32, (min_x as i64 + hi) as i32))
    }
    fn draw_triangle_in(&mut self, p0: [i32; 2], p1: [i32; 2], p2: [i32; 2], colour: u16, cx0: i32, cy0: i32, cx1: i32, cy1: i32) {
        let area = Self::edge(p0[0], p0[1], p1[0], p1[1], p2[0], p2[1]);
        if area == 0 {
            return;
        }
        let mut min_x = p0[0];
        if p1[0] < min_x { min_x = p1[0]; }
        if p2[0] < min_x { min_x = p2[0]; }
        let mut max_x = p0[0];
        if p1[0] > max_x { max_x = p1[0]; }
        if p2[0] > max_x { max_x = p2[0]; }
        let mut min_y = p0[1];
        if p1[1] < min_y { min_y = p1[1]; }
        if p2[1] < min_y { min_y = p2[1]; }
        let mut max_y = p0[1];
        if p1[1] > max_y { max_y = p1[1]; }
        if p2[1] > max_y { max_y = p2[1]; }
        // Clip to the drawing area: plot() discards every pixel
        // outside it, so skipping those pixels changes nothing.
        // This also bounds the loop for triangles with vertices
        // far off-screen (near-plane geometry can project to
        // coordinates in the tens of thousands).
        if min_x < cx0 { min_x = cx0; }
        if max_x > cx1 { max_x = cx1; }
        if min_y < cy0 { min_y = cy0; }
        if max_y > cy1 { max_y = cy1; }
        // Edge functions stepped incrementally: edge() is linear
        // in x and y, so the stepped values are exactly the values
        // edge() would return at each pixel - no per-pixel
        // multiplies, and the inside test is unchanged.
        let dw0dx = (p1[1] - p2[1]) as i64;
        let dw0dy = (p2[0] - p1[0]) as i64;
        let dw1dx = (p2[1] - p0[1]) as i64;
        let dw1dy = (p0[0] - p2[0]) as i64;
        let dw2dx = (p0[1] - p1[1]) as i64;
        let dw2dy = (p1[0] - p0[0]) as i64;
        let mut w0_row = Self::edge(p1[0], p1[1], p2[0], p2[1], min_x, min_y);
        let mut w1_row = Self::edge(p2[0], p2[1], p0[0], p0[1], min_x, min_y);
        let mut w2_row = Self::edge(p0[0], p0[1], p1[0], p1[1], min_x, min_y);
        // Wide triangles use per-scanline spans: the inside set
        // of a row is one interval, computed from the three edge
        // functions by span_bounds (exact integer arithmetic, so
        // the plotted pixels are exactly the old inside set).
        // Narrow triangles keep the per-pixel loop: a span costs
        // up to 3 divisions per row, which is more than testing
        // a few pixels.
        let wide = max_x - min_x >= 24;
        let mut y = min_y;
        while y <= max_y {
            if wide {
                if let Some((x_lo, x_hi)) = Self::span_bounds(w0_row, w1_row, w2_row, dw0dx, dw1dx, dw2dx, area, min_x, max_x) {
                    // The span is clipped to the draw area, so
                    // plot()'s bounds checks always pass here:
                    // write the run directly. A constant fill
                    // over consecutive addresses vectorizes
                    // (memset-style); the per-pixel plot() loop
                    // cannot, because of the bounds branches.
                    // Same addresses, same values.
                    let base = (y as usize) * VRAM_WIDTH + (x_lo as usize);
                    let n = (x_hi - x_lo + 1) as usize;
                    let mut k: usize = 0;
                    while k < n {
                        self.vram[base + k] = colour;
                        k = k + 1;
                    }
                }
            } else {
                let mut w0 = w0_row;
                let mut w1 = w1_row;
                let mut w2 = w2_row;
                // x and y are clipped to the draw area, so
                // plot()'s bounds checks always pass here.
                let base = (y as usize) * VRAM_WIDTH;
                let mut x = min_x;
                while x <= max_x {
                    let inside = if area > 0 { w0 >= 0 && w1 >= 0 && w2 >= 0 } else { w0 <= 0 && w1 <= 0 && w2 <= 0 };
                    if inside {
                        self.vram[base + (x as usize)] = colour;
                    }
                    w0 = w0 + dw0dx;
                    w1 = w1 + dw1dx;
                    w2 = w2 + dw2dx;
                    x = x + 1;
                }
            }
            w0_row = w0_row + dw0dy;
            w1_row = w1_row + dw1dy;
            w2_row = w2_row + dw2dy;
            y = y + 1;
        }
        self.triangles = self.triangles + 1;
        self.primitives = self.primitives + 1;
    }
    pub fn draw_quad(&mut self, p: [[i32; 2]; 4], colour: u16) {
        self.draw_triangle(p[0], p[1], p[2], colour);
        self.draw_triangle(p[0], p[2], p[3], colour);
    }
    pub fn clear(&mut self, colour: u16) {
        let mut i: usize = 0;
        while i < self.vram.len() {
            self.vram[i] = colour;
            i = i + 1;
        }
    }
    // Clear only the 320x240 display region (76,800 pixels
    // instead of the whole 1024x512 VRAM). Used by the frame
    // loops, whose only VRAM reader is present_to_rgba; the
    // GP0/texture paths keep using clear(). Pixels outside the
    // display keep their previous contents, which nothing in
    // the frame loop reads.
    pub fn clear_display(&mut self, colour: u16) {
        let mut y: usize = 0;
        while y < DISPLAY_HEIGHT {
            let mut x: usize = 0;
            let base = y * VRAM_WIDTH;
            while x < DISPLAY_WIDTH {
                self.vram[base + x] = colour;
                x = x + 1;
            }
            y = y + 1;
        }
    }
    pub fn draw_triangle_shaded(&mut self, p0: [i32; 2], p1: [i32; 2], p2: [i32; 2], c0: [u32; 3], c1: [u32; 3], c2: [u32; 3]) {
        // Gouraud shading: interpolate each colour channel linearly
        // across the triangle using barycentric weights. Colours are
        // 8-bit per channel; the result is quantised to RGB15.
        let area = Self::edge(p0[0], p0[1], p1[0], p1[1], p2[0], p2[1]);
        if area == 0 {
            return;
        }
        let mut min_x = p0[0];
        if p1[0] < min_x { min_x = p1[0]; }
        if p2[0] < min_x { min_x = p2[0]; }
        let mut max_x = p0[0];
        if p1[0] > max_x { max_x = p1[0]; }
        if p2[0] > max_x { max_x = p2[0]; }
        let mut min_y = p0[1];
        if p1[1] < min_y { min_y = p1[1]; }
        if p2[1] < min_y { min_y = p2[1]; }
        let mut max_y = p0[1];
        if p1[1] > max_y { max_y = p1[1]; }
        if p2[1] > max_y { max_y = p2[1]; }
        // Clip to the drawing area (see draw_triangle) and step
        // the edge functions and the colour numerators
        // incrementally: all are linear in x and y, so the stepped
        // values are exactly the old per-pixel values, and the
        // per-channel divisions are unchanged.
        if min_x < self.draw_x0 { min_x = self.draw_x0; }
        if max_x > self.draw_x1 { max_x = self.draw_x1; }
        if min_y < self.draw_y0 { min_y = self.draw_y0; }
        if max_y > self.draw_y1 { max_y = self.draw_y1; }
        let dw0dx = (p1[1] - p2[1]) as i64;
        let dw0dy = (p2[0] - p1[0]) as i64;
        let dw1dx = (p2[1] - p0[1]) as i64;
        let dw1dy = (p0[0] - p2[0]) as i64;
        let dw2dx = (p0[1] - p1[1]) as i64;
        let dw2dy = (p1[0] - p0[0]) as i64;
        let mut dn_dx = [0i64; 3];
        let mut dn_dy = [0i64; 3];
        let mut ch: usize = 0;
        while ch < 3 {
            dn_dx[ch] = dw0dx * (c0[ch] as i64) + dw1dx * (c1[ch] as i64) + dw2dx * (c2[ch] as i64);
            dn_dy[ch] = dw0dy * (c0[ch] as i64) + dw1dy * (c1[ch] as i64) + dw2dy * (c2[ch] as i64);
            ch = ch + 1;
        }
        let mut w0_row = Self::edge(p1[0], p1[1], p2[0], p2[1], min_x, min_y);
        let mut w1_row = Self::edge(p2[0], p2[1], p0[0], p0[1], min_x, min_y);
        let mut w2_row = Self::edge(p0[0], p0[1], p1[0], p1[1], min_x, min_y);
        let mut n_row = [0i64; 3];
        ch = 0;
        while ch < 3 {
            n_row[ch] = w0_row * (c0[ch] as i64) + w1_row * (c1[ch] as i64) + w2_row * (c2[ch] as i64);
            ch = ch + 1;
        }
        let mut y = min_y;
        while y <= max_y {
            let mut w0 = w0_row;
            let mut w1 = w1_row;
            let mut w2 = w2_row;
            let mut num = n_row;
            let mut x = min_x;
            while x <= max_x {
                let inside = if area > 0 { w0 >= 0 && w1 >= 0 && w2 >= 0 } else { w0 <= 0 && w1 <= 0 && w2 <= 0 };
                if inside {
                    let mut ch2: usize = 0;
                    let mut rgb = [0u32; 3];
                    while ch2 < 3 {
                        let v = num[ch2] / (area as i64);
                        rgb[ch2] = if v < 0 { 0 } else if v > 255 { 255 } else { v as u32 };
                        ch2 = ch2 + 1;
                    }
                    self.plot(x, y, rgb_to_15(rgb[0], rgb[1], rgb[2]));
                }
                w0 = w0 + dw0dx;
                w1 = w1 + dw1dx;
                w2 = w2 + dw2dx;
                num[0] = num[0] + dn_dx[0];
                num[1] = num[1] + dn_dx[1];
                num[2] = num[2] + dn_dx[2];
                x = x + 1;
            }
            w0_row = w0_row + dw0dy;
            w1_row = w1_row + dw1dy;
            w2_row = w2_row + dw2dy;
            n_row[0] = n_row[0] + dn_dy[0];
            n_row[1] = n_row[1] + dn_dy[1];
            n_row[2] = n_row[2] + dn_dy[2];
            y = y + 1;
        }
        self.triangles = self.triangles + 1;
        self.primitives = self.primitives + 1;
    }
    pub fn draw_triangle_textured(&mut self, p0: [i32; 2], p1: [i32; 2], p2: [i32; 2], uv0: [i32; 2], uv1: [i32; 2], uv2: [i32; 2]) {
        // Textured triangle, 16bpp direct texture in VRAM. UVs are
        // texture-page coordinates; the texel is read from VRAM at
        // (texture_x + u, texture_y + v) and written as-is. 4bpp/8bpp
        // textures need a CLUT lookup first; that path is in
        // texel_clut below and is used by draw_triangle_textured_clut.
        let area = Self::edge(p0[0], p0[1], p1[0], p1[1], p2[0], p2[1]);
        if area == 0 {
            return;
        }
        let mut min_x = p0[0];
        if p1[0] < min_x { min_x = p1[0]; }
        if p2[0] < min_x { min_x = p2[0]; }
        let mut max_x = p0[0];
        if p1[0] > max_x { max_x = p1[0]; }
        if p2[0] > max_x { max_x = p2[0]; }
        let mut min_y = p0[1];
        if p1[1] < min_y { min_y = p1[1]; }
        if p2[1] < min_y { min_y = p2[1]; }
        let mut max_y = p0[1];
        if p1[1] > max_y { max_y = p1[1]; }
        if p2[1] > max_y { max_y = p2[1]; }
        // Clip to the drawing area (see draw_triangle) and step
        // the edge functions and the UV numerators incrementally:
        // all are linear in x and y, so the stepped values are
        // exactly the old per-pixel values, and the divisions
        // are unchanged.
        if min_x < self.draw_x0 { min_x = self.draw_x0; }
        if max_x > self.draw_x1 { max_x = self.draw_x1; }
        if min_y < self.draw_y0 { min_y = self.draw_y0; }
        if max_y > self.draw_y1 { max_y = self.draw_y1; }
        let dw0dx = (p1[1] - p2[1]) as i64;
        let dw0dy = (p2[0] - p1[0]) as i64;
        let dw1dx = (p2[1] - p0[1]) as i64;
        let dw1dy = (p0[0] - p2[0]) as i64;
        let dw2dx = (p0[1] - p1[1]) as i64;
        let dw2dy = (p1[0] - p0[0]) as i64;
        let du_dx = dw0dx * (uv0[0] as i64) + dw1dx * (uv1[0] as i64) + dw2dx * (uv2[0] as i64);
        let du_dy = dw0dy * (uv0[0] as i64) + dw1dy * (uv1[0] as i64) + dw2dy * (uv2[0] as i64);
        let dv_dx = dw0dx * (uv0[1] as i64) + dw1dx * (uv1[1] as i64) + dw2dx * (uv2[1] as i64);
        let dv_dy = dw0dy * (uv0[1] as i64) + dw1dy * (uv1[1] as i64) + dw2dy * (uv2[1] as i64);
        let mut w0_row = Self::edge(p1[0], p1[1], p2[0], p2[1], min_x, min_y);
        let mut w1_row = Self::edge(p2[0], p2[1], p0[0], p0[1], min_x, min_y);
        let mut w2_row = Self::edge(p0[0], p0[1], p1[0], p1[1], min_x, min_y);
        let mut un_row = w0_row * (uv0[0] as i64) + w1_row * (uv1[0] as i64) + w2_row * (uv2[0] as i64);
        let mut vn_row = w0_row * (uv0[1] as i64) + w1_row * (uv1[1] as i64) + w2_row * (uv2[1] as i64);
        let mut y = min_y;
        while y <= max_y {
            let mut w0 = w0_row;
            let mut w1 = w1_row;
            let mut w2 = w2_row;
            let mut un = un_row;
            let mut vn = vn_row;
            let mut x = min_x;
            while x <= max_x {
                let inside = if area > 0 { w0 >= 0 && w1 >= 0 && w2 >= 0 } else { w0 <= 0 && w1 <= 0 && w2 <= 0 };
                if inside {
                    let u = un / (area as i64);
                    let v = vn / (area as i64);
                    let tx = self.texture_x + (u as i32);
                    let ty = self.texture_y + (v as i32);
                    if tx >= 0 && ty >= 0 && tx < VRAM_WIDTH as i32 && ty < VRAM_HEIGHT as i32 {
                        let texel = self.vram[(ty as usize) * VRAM_WIDTH + (tx as usize)];
                        self.plot(x, y, texel);
                    }
                }
                w0 = w0 + dw0dx;
                w1 = w1 + dw1dx;
                w2 = w2 + dw2dx;
                un = un + du_dx;
                vn = vn + dv_dx;
                x = x + 1;
            }
            w0_row = w0_row + dw0dy;
            w1_row = w1_row + dw1dy;
            w2_row = w2_row + dw2dy;
            un_row = un_row + du_dy;
            vn_row = vn_row + dv_dy;
            y = y + 1;
        }
        self.triangles = self.triangles + 1;
        self.primitives = self.primitives + 1;
    }
    pub fn texel_clut(&self, index: u32) -> u16 {
        // 4bpp texel index -> colour via the CLUT in VRAM at
        // (clut_x, clut_y). Out of range returns black.
        let x = self.clut_x + (index as i32);
        if x < 0 || x >= VRAM_WIDTH as i32 || self.clut_y < 0 || self.clut_y >= VRAM_HEIGHT as i32 {
            return 0;
        }
        self.vram[(self.clut_y as usize) * VRAM_WIDTH + (x as usize)]
    }
    pub fn load_image(&mut self, x: i32, y: i32, w: i32, h: i32, pixels: &[u16]) {
        let mut row: i32 = 0;
        while row < h {
            let mut col: i32 = 0;
            while col < w {
                let idx = (row as usize) * (w as usize) + (col as usize);
                if idx < pixels.len() {
                    self.plot(x + col, y + row, pixels[idx]);
                }
                col = col + 1;
            }
            row = row + 1;
        }
        self.primitives = self.primitives + 1;
    }
    // GP0 command words: first word holds the opcode in bits 29..31
    // (0x20 flat tri, 0x28 flat quad, 0x30 shaded tri, 0x38 shaded quad,
    // 0x40 line, 0x48 polyline, 0x60 rect, 0x68 rect, 0xA0 load image,
    // 0xC0 store image, 0x80 move image, 0x02 clear image) and the
    // following words hold vertices/colours. Returns words consumed.
    pub fn gp0(&mut self, words: &[u32]) -> usize {
        if words.is_empty() {
            return 0;
        }
        let cmd = words[0] >> 29;
        let sub = (words[0] >> 24) & 0x1f;
        if cmd == 1 && sub == 0 {
            // 0x20 flat triangle: colour, v0, v1, v2
            if words.len() < 4 { return words.len(); }
            let c = rgb_to_15((words[0] >> 0) & 0xff, (words[0] >> 8) & 0xff, (words[0] >> 16) & 0xff);
            let p0 = [((words[1] as i16) as i32) + self.offset_x, (((words[1] >> 16) as i16) as i32) + self.offset_y];
            let p1 = [((words[2] as i16) as i32) + self.offset_x, (((words[2] >> 16) as i16) as i32) + self.offset_y];
            let p2 = [((words[3] as i16) as i32) + self.offset_x, (((words[3] >> 16) as i16) as i32) + self.offset_y];
            self.draw_triangle(p0, p1, p2, c);
            return 4;
        }
        if cmd == 1 && sub == 16 {
            // 0x30 shaded triangle: c0, v0, c1, v1, c2, v2
            if words.len() < 6 { return words.len(); }
            let c0 = [(words[0] & 0xff), (words[0] >> 8) & 0xff, (words[0] >> 16) & 0xff];
            let c1 = [(words[2] & 0xff), (words[2] >> 8) & 0xff, (words[2] >> 16) & 0xff];
            let c2 = [(words[4] & 0xff), (words[4] >> 8) & 0xff, (words[4] >> 16) & 0xff];
            let p0 = [((words[1] as i16) as i32) + self.offset_x, (((words[1] >> 16) as i16) as i32) + self.offset_y];
            let p1 = [((words[3] as i16) as i32) + self.offset_x, (((words[3] >> 16) as i16) as i32) + self.offset_y];
            let p2 = [((words[5] as i16) as i32) + self.offset_x, (((words[5] >> 16) as i16) as i32) + self.offset_y];
            self.draw_triangle_shaded(p0, p1, p2, c0, c1, c2);
            return 6;
        }
        if cmd == 1 && sub == 24 {
            // 0x38 shaded quad: c0, v0, c1, v1, c2, v2, c3, v3
            if words.len() < 8 { return words.len(); }
            let c0 = [(words[0] & 0xff), (words[0] >> 8) & 0xff, (words[0] >> 16) & 0xff];
            let c1 = [(words[2] & 0xff), (words[2] >> 8) & 0xff, (words[2] >> 16) & 0xff];
            let c2 = [(words[4] & 0xff), (words[4] >> 8) & 0xff, (words[4] >> 16) & 0xff];
            let c3 = [(words[6] & 0xff), (words[6] >> 8) & 0xff, (words[6] >> 16) & 0xff];
            let mut p = [[0i32; 2]; 4];
            p[0] = [((words[1] as i16) as i32) + self.offset_x, (((words[1] >> 16) as i16) as i32) + self.offset_y];
            p[1] = [((words[3] as i16) as i32) + self.offset_x, (((words[3] >> 16) as i16) as i32) + self.offset_y];
            p[2] = [((words[5] as i16) as i32) + self.offset_x, (((words[5] >> 16) as i16) as i32) + self.offset_y];
            p[3] = [((words[7] as i16) as i32) + self.offset_x, (((words[7] >> 16) as i16) as i32) + self.offset_y];
            self.draw_triangle_shaded(p[0], p[1], p[2], c0, c1, c2);
            self.draw_triangle_shaded(p[0], p[2], p[3], c0, c2, c3);
            return 8;
        }
        if cmd == 1 && sub == 4 {
            // 0x24 textured triangle: c, v0, clut/uv0, v1, tex/uv1, v2, uv2
            if words.len() < 7 { return words.len(); }
            self.clut_x = ((words[2] >> 16) & 0xffff) as i32;
            self.clut_y = (words[2] & 0xffff) as i32;
            let p0 = [((words[1] as i16) as i32) + self.offset_x, (((words[1] >> 16) as i16) as i32) + self.offset_y];
            let p1 = [((words[3] as i16) as i32) + self.offset_x, (((words[3] >> 16) as i16) as i32) + self.offset_y];
            let p2 = [((words[5] as i16) as i32) + self.offset_x, (((words[5] >> 16) as i16) as i32) + self.offset_y];
            let uv0 = [(words[2] & 0xff) as i32, ((words[2] >> 8) & 0xff) as i32];
            let uv1 = [(words[4] & 0xff) as i32, ((words[4] >> 8) & 0xff) as i32];
            let uv2 = [(words[6] & 0xff) as i32, ((words[6] >> 8) & 0xff) as i32];
            self.draw_triangle_textured(p0, p1, p2, uv0, uv1, uv2);
            return 7;
        }
        if cmd == 2 && sub == 8 {
            // 0x48 polyline: colour, v0, v1, ... terminated by 0x55555555
            if words.len() < 3 { return words.len(); }
            let c = rgb_to_15((words[0] >> 0) & 0xff, (words[0] >> 8) & 0xff, (words[0] >> 16) & 0xff);
            let mut i: usize = 1;
            let mut prev: [i32; 2] = [((words[1] as i16) as i32), (((words[1] >> 16) as i16) as i32)];
            while i + 1 < words.len() {
                if words[i + 1] == 0x55555555 { return i + 2; }
                let cur: [i32; 2] = [((words[i + 1] as i16) as i32), (((words[i + 1] >> 16) as i16) as i32)];
                self.draw_line(prev[0], prev[1], cur[0], cur[1], c);
                prev = cur;
                i = i + 1;
            }
            return words.len();
        }
        if cmd == 7 {
            // 0xE1 texture page, 0xE2 texture window, 0xE3 draw area TL,
            // 0xE4 draw area BR, 0xE5 draw offset.
            let subcmd = words[0] & 0xffffff;
            let code = (words[0] >> 24) & 0xff;
            if code == 0xe1 {
                self.texture_page = subcmd;
                self.texture_x = ((subcmd & 0xf) as i32) * 64;
                self.texture_y = (((subcmd >> 4) & 0x1) as i32) * 256;
            } else if code == 0xe2 {
                self.texture_window = subcmd;
            } else if code == 0xe3 {
                self.draw_x0 = (subcmd & 0x3ff) as i32;
                self.draw_y0 = ((subcmd >> 10) & 0x3ff) as i32;
            } else if code == 0xe4 {
                self.draw_x1 = (subcmd & 0x3ff) as i32;
                self.draw_y1 = ((subcmd >> 10) & 0x3ff) as i32;
            } else if code == 0xe5 {
                self.offset_x = ((subcmd as i16) as i32) & 0x7ff;
                if self.offset_x >= 1024 { self.offset_x = self.offset_x - 2048; }
                self.offset_y = (((subcmd >> 11) as i16) as i32) & 0x7ff;
                if self.offset_y >= 1024 { self.offset_y = self.offset_y - 2048; }
            }
            return 1;
        }
        if cmd == 1 && sub == 8 {
            // 0x28 flat quad
            if words.len() < 5 { return words.len(); }
            let c = rgb_to_15((words[0] >> 0) & 0xff, (words[0] >> 8) & 0xff, (words[0] >> 16) & 0xff);
            let mut p = [[0i32; 2]; 4];
            let mut i: usize = 0;
            while i < 4 {
                p[i] = [((words[1 + i] as i16) as i32) + self.offset_x, (((words[1 + i] >> 16) as i16) as i32) + self.offset_y];
                i = i + 1;
            }
            self.draw_quad(p, c);
            return 5;
        }
        if cmd == 2 {
            // 0x40 line: colour, v0, v1
            if words.len() < 3 { return words.len(); }
            let c = rgb_to_15((words[0] >> 0) & 0xff, (words[0] >> 8) & 0xff, (words[0] >> 16) & 0xff);
            self.draw_line((words[1] as i16) as i32, ((words[1] >> 16) as i16) as i32, (words[2] as i16) as i32, ((words[2] >> 16) as i16) as i32, c);
            return 3;
        }
        if cmd == 3 {
            // 0x60 rect: colour, xy, wh
            if words.len() < 3 { return words.len(); }
            let c = rgb_to_15((words[0] >> 0) & 0xff, (words[0] >> 8) & 0xff, (words[0] >> 16) & 0xff);
            let x = ((words[1] as i16) as i32) + self.offset_x;
            let y = (((words[1] >> 16) as i16) as i32) + self.offset_y;
            let w = (words[2] & 0xffff) as i32;
            let h = ((words[2] >> 16) & 0xffff) as i32;
            self.fill_rect(x, y, w, h, c);
            return 3;
        }
        if cmd == 5 && sub == 0 {
            // 0xA0 load image: xy, wh, then pixels packed 2 per word.
            if words.len() < 3 { return words.len(); }
            let x = (words[1] as i16) as i32;
            let y = ((words[1] >> 16) as i16) as i32;
            let w = (words[2] & 0xffff) as usize;
            let h = ((words[2] >> 16) & 0xffff) as usize;
            let count = (w * h + 1) / 2;
            let mut pix: Vec<u16> = Vec::new();
            let mut i: usize = 0;
            while i < count && 3 + i < words.len() {
                pix.push((words[3 + i] & 0xffff) as u16);
                pix.push(((words[3 + i] >> 16) & 0xffff) as u16);
                i = i + 1;
            }
            let mut flat: Vec<u16> = Vec::new();
            let mut j: usize = 0;
            while j < w * h && j < pix.len() {
                flat.push(pix[j]);
                j = j + 1;
            }
            self.load_image(x, y, w as i32, h as i32, &flat);
            return 3 + count;
        }
        if cmd == 6 && sub == 0 {
            // 0xC0 store image: colour, xy, wh
            return 3;
        }
        if cmd == 4 && sub == 0 {
            // 0x80 move image: colour, src, dst, wh
            return 4;
        }
        if cmd == 0 && sub == 2 {
            // 0x02 clear image: colour, xy, wh
            if words.len() < 3 { return words.len(); }
            let c = rgb_to_15((words[0] >> 0) & 0xff, (words[0] >> 8) & 0xff, (words[0] >> 16) & 0xff);
            let x = (words[1] as i16) as i32;
            let y = ((words[1] >> 16) as i16) as i32;
            let w = (words[2] & 0xffff) as i32;
            let h = ((words[2] >> 16) & 0xffff) as i32;
            self.fill_rect(x, y, w, h, c);
            return 3;
        }
        1
    }
    pub fn gp1(&mut self, word: u32) {
        let cmd = (word >> 24) & 0xff;
        if cmd == 0x05 {
            self.draw_y0 = 0;
            self.draw_x0 = 0;
            self.draw_x1 = 1023;
            self.draw_y1 = 511;
        } else if cmd == 0x08 {
            self.display_mode = word & 0xffffff;
        }
    }
    pub fn present_to_rgba(&self, out: &mut [u32]) {
        let mut y: usize = 0;
        while y < DISPLAY_HEIGHT && y * DISPLAY_WIDTH < out.len() {
            let mut x: usize = 0;
            while x < DISPLAY_WIDTH {
                let index = y * VRAM_WIDTH + x;
                out[y * DISPLAY_WIDTH + x] = rgb15_to_rgba(self.vram[index]);
                x = x + 1;
            }
            y = y + 1;
        }
    }
}

pub fn tick() -> bool {
    false
}


