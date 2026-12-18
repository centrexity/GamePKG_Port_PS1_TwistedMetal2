// Crisp 5x7 RGBA bitmap stats overlay toggled by backtick (`).
// Pure Rust, zero crates, GamePKG-scanner-clean.

pub const OVERLAY_W: usize = 256;
pub const OVERLAY_H: usize = 72;
pub const OVERLAY_BYTES: usize = OVERLAY_W * OVERLAY_H * 4;

pub struct OverlayStats {
    pub frame_ms_tenths: u32,
    pub fps: u32,
    pub prims: u32,
    pub voices: u32,
    pub frame: u64,
    pub scale: u32,
    pub internal_w: u32,
    pub internal_h: u32,
    pub win_w: u32,
    pub win_h: u32,
}

fn glyph_5x7(ch: u8) -> [u8; 7] {
    match ch {
        b'0' => [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E],
        b'1' => [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],
        b'2' => [0x0E, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1F],
        b'3' => [0x1E, 0x01, 0x01, 0x0E, 0x01, 0x01, 0x1E],
        b'4' => [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02],
        b'5' => [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E],
        b'6' => [0x0E, 0x10, 0x1E, 0x11, 0x11, 0x11, 0x0E],
        b'7' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
        b'8' => [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E],
        b'9' => [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C],
        b'A' => [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        b'B' => [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E],
        b'C' => [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
        b'D' => [0x1C, 0x12, 0x11, 0x11, 0x11, 0x12, 0x1C],
        b'E' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],
        b'F' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10],
        b'G' => [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0F],
        b'H' => [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        b'I' => [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
        b'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
        b'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],
        b'M' => [0x11, 0x1B, 0x15, 0x11, 0x11, 0x11, 0x11],
        b'N' => [0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0x11],
        b'O' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        b'P' => [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10],
        b'R' => [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11],
        b'S' => [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E],
        b'T' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        b'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        b'V' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04],
        b'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x1B, 0x11],
        b'X' => [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11],
        b'Y' => [0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0x04],
        b'Z' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F],
        b'.' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x0C, 0x0C],
        b':' => [0x00, 0x04, 0x04, 0x00, 0x04, 0x04, 0x00],
        b'/' => [0x01, 0x02, 0x02, 0x04, 0x08, 0x08, 0x10],
        b'-' => [0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00],
        b'(' => [0x02, 0x04, 0x08, 0x08, 0x08, 0x04, 0x02],
        b')' => [0x08, 0x04, 0x02, 0x02, 0x02, 0x04, 0x08],
        _ => [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    }
}

pub fn draw_text_in(
    buf: &mut [u8],
    bw: usize,
    bh: usize,
    x0: usize,
    y0: usize,
    text: &[u8],
    r: u8,
    g: u8,
    b: u8,
) {
    let mut i = 0usize;
    while i < text.len() {
        let rows = glyph_5x7(text[i]);
        let cx = x0 + i * 6;
        let mut ry = 0usize;
        while ry < 7 {
            let py = y0 + ry;
            if py < bh {
                let bits = rows[ry];
                let mut rx = 0usize;
                while rx < 5 {
                    if (bits & (0x10 >> rx)) != 0 {
                        let px = cx + rx;
                        if px < bw {
                            let o = (py * bw + px) * 4;
                            buf[o] = r;
                            buf[o + 1] = g;
                            buf[o + 2] = b;
                            buf[o + 3] = 255;
                        }
                    }
                    rx += 1;
                }
            }
            ry += 1;
        }
        i += 1;
    }
}

fn push_str(buf: &mut [u8; 64], mut len: usize, s: &[u8]) -> usize {
    let mut i = 0usize;
    while i < s.len() && len < buf.len() {
        buf[len] = s[i];
        len += 1;
        i += 1;
    }
    len
}

fn push_u64(buf: &mut [u8; 64], mut len: usize, mut v: u64) -> usize {
    let mut tmp = [0u8; 20];
    let mut n = 0usize;
    if v == 0 {
        tmp[0] = b'0';
        n = 1;
    } else {
        while v > 0 {
            tmp[n] = b'0' + ((v % 10) as u8);
            v /= 10;
            n += 1;
        }
    }
    while n > 0 && len < buf.len() {
        n -= 1;
        buf[len] = tmp[n];
        len += 1;
    }
    len
}

pub fn render_overlay_rgba(stats: &OverlayStats, buf: &mut [u8]) {
    // Semi-opaque dark panel with subtle border
    let mut y = 0usize;
    while y < OVERLAY_H {
        let mut x = 0usize;
        while x < OVERLAY_W {
            let o = (y * OVERLAY_W + x) * 4;
            let border = x == 0 || y == 0 || x + 1 == OVERLAY_W || y + 1 == OVERLAY_H;
            if border {
                buf[o] = 64;
                buf[o + 1] = 180;
                buf[o + 2] = 88;
                buf[o + 3] = 235;
            } else {
                buf[o] = 10;
                buf[o + 1] = 14;
                buf[o + 2] = 18;
                buf[o + 3] = 215;
            }
            x += 1;
        }
        y += 1;
    }

    draw_text_in(buf, OVERLAY_W, OVERLAY_H, 8, 7, b"TWISTED METAL 2 (PS1 STATIC)", 250, 190, 60);

    let mut line = [0u8; 64];
    let mut len = 0usize;
    len = push_str(&mut line, len, b"FPS:");
    len = push_u64(&mut line, len, stats.fps as u64);
    len = push_str(&mut line, len, b"  CPU:");
    len = push_u64(&mut line, len, (stats.frame_ms_tenths / 10) as u64);
    len = push_str(&mut line, len, b".");
    len = push_u64(&mut line, len, (stats.frame_ms_tenths % 10) as u64);
    len = push_str(&mut line, len, b"MS  SPU:");
    len = push_u64(&mut line, len, stats.voices as u64);
    draw_text_in(buf, OVERLAY_W, OVERLAY_H, 8, 21, &line[..len], 110, 245, 130);

    len = 0;
    len = push_str(&mut line, len, b"INT:");
    len = push_u64(&mut line, len, stats.internal_w as u64);
    len = push_str(&mut line, len, b"X");
    len = push_u64(&mut line, len, stats.internal_h as u64);
    len = push_str(&mut line, len, b" (");
    len = push_u64(&mut line, len, stats.scale as u64);
    len = push_str(&mut line, len, b"X)  PRIMS:");
    len = push_u64(&mut line, len, stats.prims as u64);
    draw_text_in(buf, OVERLAY_W, OVERLAY_H, 8, 35, &line[..len], 190, 225, 255);

    len = 0;
    len = push_str(&mut line, len, b"WIN:");
    len = push_u64(&mut line, len, stats.win_w as u64);
    len = push_str(&mut line, len, b"X");
    len = push_u64(&mut line, len, stats.win_h as u64);
    len = push_str(&mut line, len, b"  F:");
    len = push_u64(&mut line, len, stats.frame);
    draw_text_in(buf, OVERLAY_W, OVERLAY_H, 8, 49, &line[..len], 210, 210, 210);
}
