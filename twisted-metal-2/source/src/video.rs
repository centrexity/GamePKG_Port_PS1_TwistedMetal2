// SIMD-accelerated PS1 GPU framebuffer -> RGBA8 conversion and resizable window scaling.
// Uses GamePKG compile-time SIMD (`simd_u32x8_*`) which lowers to AVX2 / SSE2 / NEON
// or portable scalar depending on target CPU.
// 100% pure Rust, zero crates, GamePKG-scanner-clean.

use crate::gamepkg;
use crate::psx::gpu::{Gpu, VRAM_W};

pub fn clamp_scale(scale: u32) -> u32 {
    if scale < 1 {
        1
    } else if scale > 4 {
        4
    } else {
        scale
    }
}

pub fn clear_rgba(dst: &mut [u8], width: usize, height: usize, rgba: u32) {
    let r = ((rgba >> 24) & 0xFF) as u8;
    let g = ((rgba >> 16) & 0xFF) as u8;
    let b = ((rgba >> 8) & 0xFF) as u8;
    let a = (rgba & 0xFF) as u8;
    let total = width * height * 4;
    let lim = if total < dst.len() { total } else { dst.len() };
    let mut i = 0usize;
    while i + 4 <= lim {
        dst[i] = r;
        dst[i + 1] = g;
        dst[i + 2] = b;
        dst[i + 3] = a;
        i += 4;
    }
}

// Compute aspect-preserving destination rect inside any independently resizable window.
// Supports 4:3 CRT presentation (default) or 16:9 widescreen presentation.
pub fn fit_aspect_rect(win_w: u32, win_h: u32, widescreen: bool) -> [f32; 4] {
    if win_w == 0 || win_h == 0 {
        return [0.0, 0.0, 640.0, 480.0];
    }
    let ww = win_w as f32;
    let wh = win_h as f32;
    let target_aspect = if widescreen { 16.0 / 9.0 } else { 4.0 / 3.0 };
    let win_aspect = ww / wh;
    if win_aspect > target_aspect {
        let draw_w = wh * target_aspect;
        let x = (ww - draw_w) * 0.5;
        [x, 0.0, draw_w, wh]
    } else {
        let draw_h = ww / target_aspect;
        let y = (wh - draw_h) * 0.5;
        [0.0, y, ww, draw_h]
    }
}

// Convert 8 PS1 15-bit pixels (0BBBBBGGGGGRRRRR) to 8 packed RGBA8 u32s using GamePKG
// 8-lane SIMD (`simd_u32x8_and`, `simd_u32x8_or`, `simd_u32x8_shl`, `simd_u32x8_shr`).
fn convert_8_rgb15_to_rgba(src: [u32; 8], out: &mut [u8]) {
    let mask5 = [31u32; 8];
    let r5 = gamepkg::simd_u32x8_and(src, mask5);
    let g5 = gamepkg::simd_u32x8_and(gamepkg::simd_u32x8_shr(src, 5), mask5);
    let b5 = gamepkg::simd_u32x8_and(gamepkg::simd_u32x8_shr(src, 10), mask5);

    // Expand 5-bit [0..31] -> 8-bit [0..255]: (c << 3) | (c >> 2)
    let red8 = gamepkg::simd_u32x8_or(gamepkg::simd_u32x8_shl(r5, 3), gamepkg::simd_u32x8_shr(r5, 2));
    let grn8 = gamepkg::simd_u32x8_or(gamepkg::simd_u32x8_shl(g5, 3), gamepkg::simd_u32x8_shr(g5, 2));
    let blu8 = gamepkg::simd_u32x8_or(gamepkg::simd_u32x8_shl(b5, 3), gamepkg::simd_u32x8_shr(b5, 2));

    let mut k = 0usize;
    while k < 8 {
        let o = k * 4;
        out[o] = red8[k] as u8;
        out[o + 1] = grn8[k] as u8;
        out[o + 2] = blu8[k] as u8;
        out[o + 3] = 255;
        k += 1;
    }
}

// Extract the PS1 GPU's active display window into an RGBA8 buffer at the internal
// resolution `(disp_w * scale) x (disp_h * scale)` (or `(disp_w) x (disp_h)` in 24-bit FMV mode).
// Returns `(out_w, out_h)`.
pub fn render_gpu_rgba(gpu: &Gpu, out: &mut Vec<u8>) -> (u32, u32) {
    let (base_w, base_h) = gpu.display_dims();
    if gpu.disp_disabled {
        let w = base_w;
        let h = base_h;
        let need = (w as usize) * (h as usize) * 4;
        if out.len() != need {
            out.resize(need, 0u8);
        }
        clear_rgba(out, w as usize, h as usize, 0x000000FF);
        return (w, h);
    }

    if gpu.is_24bit {
        // 24-bit direct display mode (used by Twisted Metal 2 FMV .STR playback!)
        let w = base_w as usize;
        let h = base_h as usize;
        let need = w * h * 4;
        if out.len() != need {
            out.resize(need, 0u8);
        }
        let mut y = 0usize;
        while y < h {
            let vy = (gpu.disp_y + y) & 511;
            let vrow = vy * VRAM_W;
            let dst_row = y * w * 4;
            let mut x = 0usize;
            while x < w {
                let byte_off = x * 3;
                let hword_off = byte_off >> 1;
                let w0 = gpu.vram[vrow + ((gpu.disp_x + hword_off) & 1023)];
                let w1 = gpu.vram[vrow + ((gpu.disp_x + hword_off + 1) & 1023)];
                let (r, g, b) = if (byte_off & 1) == 0 {
                    ((w0 & 0xFF) as u8, (w0 >> 8) as u8, (w1 & 0xFF) as u8)
                } else {
                    ((w0 >> 8) as u8, (w1 & 0xFF) as u8, (w1 >> 8) as u8)
                };
                let o = dst_row + x * 4;
                out[o] = r;
                out[o + 1] = g;
                out[o + 2] = b;
                out[o + 3] = 255;
                x += 1;
            }
            y += 1;
        }
        return (base_w, base_h);
    }

    // 15-bit display mode: native scale x (320x240, 640x480, 960x720, 1280x960)
    let s = gpu.scale as usize;
    let out_w = (base_w as usize) * s;
    let out_h = (base_h as usize) * s;
    let need = out_w * out_h * 4;
    if out.len() != need {
        out.resize(need, 0u8);
    }

    let src_stride = VRAM_W * s;
    let dx0 = gpu.disp_x * s;
    let dy0 = gpu.disp_y * s;
    let mask_x = src_stride - 1;
    let mask_y = (512 * s) - 1;
    let src_buf: &[u16] = if s > 1 { &gpu.hires_vram } else { &gpu.vram };

    let mut y = 0usize;
    while y < out_h {
        let sy = (dy0 + y) & mask_y;
        let srow = sy * src_stride;
        let drow = y * out_w * 4;
        let mut x = 0usize;
        while x + 8 <= out_w {
            let mut batch = [0u32; 8];
            let mut k = 0usize;
            while k < 8 {
                let sx = (dx0 + x + k) & mask_x;
                batch[k] = src_buf[srow + sx] as u32;
                k += 1;
            }
            convert_8_rgb15_to_rgba(batch, &mut out[drow + x * 4..drow + (x + 8) * 4]);
            x += 8;
        }
        while x < out_w {
            let sx = (dx0 + x) & mask_x;
            let c = src_buf[srow + sx] as u32;
            let r5 = c & 31;
            let g5 = (c >> 5) & 31;
            let b5 = (c >> 10) & 31;
            let o = drow + x * 4;
            out[o] = ((r5 << 3) | (r5 >> 2)) as u8;
            out[o + 1] = ((g5 << 3) | (g5 >> 2)) as u8;
            out[o + 2] = ((b5 << 3) | (b5 >> 2)) as u8;
            out[o + 3] = 255;
            x += 1;
        }
        y += 1;
    }

    (out_w as u32, out_h as u32)
}
