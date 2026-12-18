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
// 8-lane SIMD (11-op exact expansion: hi = R<<3 | G<<6 | B<<9; packed = hi | ((hi>>5)&0x070707) | alpha).
fn convert_8_rgb15_to_rgba(src: [u32; 8], out: &mut [u8]) {
    let mr = [0x001Fu32; 8];
    let mg = [0x03E0u32; 8];
    let mb = [0x7C00u32; 8];
    let mlo = [0x0007_0707u32; 8];
    let alpha = [0xFF00_0000u32; 8];

    let r_hi = gamepkg::simd_u32x8_shl(gamepkg::simd_u32x8_and(src, mr), 3);
    let g_hi = gamepkg::simd_u32x8_shl(gamepkg::simd_u32x8_and(src, mg), 6);
    let b_hi = gamepkg::simd_u32x8_shl(gamepkg::simd_u32x8_and(src, mb), 9);
    let hi = gamepkg::simd_u32x8_or(gamepkg::simd_u32x8_or(r_hi, g_hi), b_hi);
    let lo = gamepkg::simd_u32x8_and(gamepkg::simd_u32x8_shr(hi, 5), mlo);
    let packed = gamepkg::simd_u32x8_or(gamepkg::simd_u32x8_or(hi, lo), alpha);

    let b0 = u32::to_le_bytes(packed[0]);
    let b1 = u32::to_le_bytes(packed[1]);
    let b2 = u32::to_le_bytes(packed[2]);
    let b3 = u32::to_le_bytes(packed[3]);
    let b4 = u32::to_le_bytes(packed[4]);
    let b5 = u32::to_le_bytes(packed[5]);
    let b6 = u32::to_le_bytes(packed[6]);
    let b7 = u32::to_le_bytes(packed[7]);
    out[0..4].copy_from_slice(&b0);
    out[4..8].copy_from_slice(&b1);
    out[8..12].copy_from_slice(&b2);
    out[12..16].copy_from_slice(&b3);
    out[16..20].copy_from_slice(&b4);
    out[20..24].copy_from_slice(&b5);
    out[24..28].copy_from_slice(&b6);
    out[28..32].copy_from_slice(&b7);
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
        let max_hw = ((w * 3) >> 1) + 2;
        let contig_24 = gpu.disp_x + max_hw <= VRAM_W && (w & 1) == 0;
        let mut y = 0usize;
        while y < h {
            let vy = (gpu.disp_y + y) & 511;
            let vrow = vy * VRAM_W;
            let dst_row = y * w * 4;
            if contig_24 {
                let s_slice = &gpu.vram[vrow + gpu.disp_x..vrow + gpu.disp_x + max_hw];
                let d_slice = &mut out[dst_row..dst_row + w * 4];
                let mut x = 0usize;
                let mut hi = 0usize;
                while x < w {
                    let w0 = s_slice[hi] as u32;
                    let w1 = s_slice[hi + 1] as u32;
                    let w2 = s_slice[hi + 2] as u32;
                    let p0 = w0 | ((w1 & 0xFF) << 16) | 0xFF00_0000;
                    let p1 = (w1 >> 8) | (w2 << 8) | 0xFF00_0000;
                    let o = x * 4;
                    let pb0 = u32::to_le_bytes(p0);
                    let pb1 = u32::to_le_bytes(p1);
                    d_slice[o..o + 4].copy_from_slice(&pb0);
                    d_slice[o + 4..o + 8].copy_from_slice(&pb1);
                    x += 2;
                    hi += 3;
                }
            } else {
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
    let src_buf: &[u16] = if s > 1 { &gpu.hires_vram[..] } else { &gpu.vram[..] };
    let contig = dx0 + out_w <= src_stride;

    let mut y = 0usize;
    while y < out_h {
        let sy = (dy0 + y) & mask_y;
        let srow = sy * src_stride;
        let drow = y * out_w * 4;
        if contig {
            let s_line = &src_buf[srow + dx0..srow + dx0 + out_w];
            let d_line = &mut out[drow..drow + out_w * 4];
            let mut x = 0usize;
            while x + 8 <= out_w {
                let batch = [
                    s_line[x] as u32,
                    s_line[x + 1] as u32,
                    s_line[x + 2] as u32,
                    s_line[x + 3] as u32,
                    s_line[x + 4] as u32,
                    s_line[x + 5] as u32,
                    s_line[x + 6] as u32,
                    s_line[x + 7] as u32,
                ];
                let o = x * 4;
                convert_8_rgb15_to_rgba(batch, &mut d_line[o..o + 32]);
                x += 8;
            }
            while x < out_w {
                let c = s_line[x] as u32;
                let r5 = c & 31;
                let g5 = (c >> 5) & 31;
                let b5 = (c >> 10) & 31;
                let p = ((r5 << 3) | (r5 >> 2))
                    | (((g5 << 3) | (g5 >> 2)) << 8)
                    | (((b5 << 3) | (b5 >> 2)) << 16)
                    | 0xFF00_0000;
                let pb = u32::to_le_bytes(p);
                let o = x * 4;
                d_line[o..o + 4].copy_from_slice(&pb);
                x += 1;
            }
        } else {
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
        }
        y += 1;
    }

    (out_w as u32, out_h as u32)
}
