// Internal render and window scaling. The original PS1 game renders
// at 320x240. The port renders internally at that resolution times
// the resolution scale, then scales to whatever window size the host
// reports. The window is independently resizeable. Scaling is pure
// integer nearest-neighbour math here. Real presentation goes through
// the GamePKG host renderer, never a raw window or GPU handle.

pub const INTERNAL_WIDTH: u32 = 320;
pub const INTERNAL_HEIGHT: u32 = 240;

pub struct Stats {
    pub tick: u64,
    pub frame: u64,
    pub fps: u32,
    pub frame_time_ns: u64,
    pub resolution_scale: u32,
    pub window_width: u32,
    pub window_height: u32,
    pub visible: bool,
}

pub fn internal_size(scale: u32) -> [u32; 2] {
    let s = scale_max(scale, 1);
    [INTERNAL_WIDTH * s, INTERNAL_HEIGHT * s]
}

pub fn scale_max(value: u32, minimum: u32) -> u32 {
    if value < minimum {
        minimum
    } else {
        value
    }
}

pub fn fit_size(internal: [u32; 2], window: [u32; 2]) -> [u32; 2] {
    if internal[0] == 0 || internal[1] == 0 || window[0] == 0 || window[1] == 0 {
        return internal;
    }
    let scale_w = window[0] / internal[0];
    let scale_h = window[1] / internal[1];
    let scale = scale_max(scale_w, 1);
    let scale2 = scale_max(scale_h, 1);
    let use_scale = if scale < scale2 { scale } else { scale2 };
    [internal[0] * use_scale, internal[1] * use_scale]
}

pub fn scale_nearest(src: &[u32], src_w: u32, src_h: u32, dst: &mut [u32], dst_w: u32, dst_h: u32) {
    if src_w == 0 || src_h == 0 || dst_w == 0 || dst_h == 0 {
        return;
    }
    let mut y: u32 = 0;
    while y < dst_h {
        let src_y = y * src_h / dst_h;
        let mut x: u32 = 0;
        while x < dst_w {
            let src_x = x * src_w / dst_w;
            let src_index = (src_y * src_w + src_x) as usize;
            let dst_index = (y * dst_w + x) as usize;
            if src_index < src.len() && dst_index < dst.len() {
                dst[dst_index] = src[src_index];
            }
            x = x + 1;
        }
        y = y + 1;
    }
}

// Host presentation of the finished frame. The host's tick2d
// canvas is 640x480 logical pixels (tick2d.rs
// __gamepkg_tick_window letterboxes it into the window); the
// guest queues draws and the host submits them after game_tick
// returns (__gamepkg_tick_present). The port's image is always
// 320x240: present_to_rgba reads [0,320)x[0,240) of VRAM
// whatever the render scale — the scale only sizes the backing
// vec, it never changes what present_to_rgba writes — so one
// draw_image covers it (source cap 512x512, no tiling needed),
// stretched over the full 640x480 canvas, nearest-neighbour
// (linear=false), which the host then scales to the window.
// Without this call the host presents only its clear colour:
// the framebuffer would render every tick and never be seen.
pub const PRESENT_WIDTH: u32 = 320;
pub const PRESENT_HEIGHT: u32 = 240;
pub const PRESENT_RGBA_LEN: usize = 320 * 240 * 4;

// Convert the framebuffer's first 320x240 u32 pixels
// (0xRRGGBBAA, as produced by rgb15_to_rgba) into RGBA bytes
// for draw_image. Only the first 320*240 entries are image
// data; a larger backing vec (render scale > 1) is ignored.
// Writes nothing when the framebuffer is short.
pub fn framebuffer_to_rgba(framebuffer: &[u32], out: &mut [u8]) {
    if framebuffer.len() < (PRESENT_WIDTH * PRESENT_HEIGHT) as usize {
        return;
    }
    if out.len() < PRESENT_RGBA_LEN {
        return;
    }
    let mut i: usize = 0;
    while i < (PRESENT_WIDTH * PRESENT_HEIGHT) as usize {
        let px = framebuffer[i];
        let o = i * 4;
        out[o] = (px >> 24) as u8;
        out[o + 1] = (px >> 16) as u8;
        out[o + 2] = (px >> 8) as u8;
        out[o + 3] = px as u8;
        i = i + 1;
    }
}
