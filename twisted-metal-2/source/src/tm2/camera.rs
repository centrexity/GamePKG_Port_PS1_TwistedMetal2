// 3D chase camera, in pure Rust. Replaces the top-down triangle
// view: the camera sits behind and above the owner's car, looks
// ahead along its heading, and projects the arena (RMP terrain
// surfaces) and the cars (3D boxes) through the same perspective
// the GTE uses: sx = OFX + ir1 * H / sz, sy = OFY + ir2 * H / sz
// with OFX=160, OFY=120, H=320 (verified against gte.rs: identity
// rotation, V=(4096,0,4096) gives SX=480, SY=120).
//
// Camera structure follows the original's human record (see
// reference/OpenTM2 src/profile/feat_hooks.c TM2PC_CAM_TRACE):
// camera position, look-at point, car position, car yaw. The
// exact follow distances are the port's choice: the original's
// camera code is in the EXE, not the decomp, so the distances
// here (1400 behind, 500 above, look 800 ahead) are tuned for a
// 320x240 view, not copied constants.
//
// Vehicle geometry is the real DMD car model when the caller
// supplies one (render_scene_ex with a car MeshSet); otherwise
// the old placeholder box (256 long, 160 wide, 96 high) is
// drawn. Arena DMD meshes draw the same way. Terrain is real:
// RMP surfaces from the disc.

use crate::tm2::game::{sin_fixed, cos_fixed, FIXED_ONE};
use crate::tm2::gpu::Gpu;
use crate::tm2::gte::Gte;
use crate::tm2::terrain::{Terrain, surface_height};
use crate::tm2::dmd::{mat3_vec, prim_colour, read_prim, read_u32_le, read_vertex, DmdMesh, DmdPrim};
use crate::tm2::texture::TextureSet;

use core::fmt;
pub const CAM_H: i32 = 320;
pub const CAM_OFX: i32 = 160;
pub const CAM_OFY: i32 = 120;
pub const CAM_DIST: i32 = 1400;
pub const CAM_HEIGHT: i32 = 500;
pub const CAM_LOOK_AHEAD: i32 = 800;
pub const CAM_LOOK_HEIGHT: i32 = 200;
pub const CAM_NEAR: i32 = 64;
pub const CAM_FAR: i32 = 4800;
pub const MAX_SCENE_TRIS: usize = 8192;

pub struct Camera {
    pub pos: [i32; 3],
    pub x_axis: [i32; 3],
    pub y_axis: [i32; 3],
    pub z_axis: [i32; 3],
}

// Manual Clone / Copy / Debug impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for Camera {
    fn clone(&self) -> Self {
        Self { pos: self.pos.clone(), x_axis: self.x_axis.clone(), y_axis: self.y_axis.clone(), z_axis: self.z_axis.clone() }
    }
}

impl Copy for Camera {}

impl fmt::Debug for Camera {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Camera")
            .field("pos", &self.pos)
            .field("x_axis", &self.x_axis)
            .field("y_axis", &self.y_axis)
            .field("z_axis", &self.z_axis)
            .finish()
    }
}


fn normalize(v: [i32; 3]) -> [i32; 3] {
    let len2: i64 = (v[0] as i64) * (v[0] as i64) + (v[1] as i64) * (v[1] as i64) + (v[2] as i64) * (v[2] as i64);
    if len2 == 0 {
        return [0, 0, FIXED_ONE];
    }
    let mut len: i64 = 1;
    while (len + 1) * (len + 1) <= len2 {
        len = len + 1;
    }
    if len == 0 {
        return [0, 0, FIXED_ONE];
    }
    [
        ((v[0] as i64) * (FIXED_ONE as i64) / len) as i32,
        ((v[1] as i64) * (FIXED_ONE as i64) / len) as i32,
        ((v[2] as i64) * (FIXED_ONE as i64) / len) as i32,
    ]
}

fn cross(a: [i32; 3], b: [i32; 3]) -> [i32; 3] {
    [
        (a[1] as i64 * b[2] as i64 - a[2] as i64 * b[1] as i64) as i32 / FIXED_ONE,
        (a[2] as i64 * b[0] as i64 - a[0] as i64 * b[2] as i64) as i32 / FIXED_ONE,
        (a[0] as i64 * b[1] as i64 - a[1] as i64 * b[0] as i64) as i32 / FIXED_ONE,
    ]
}

// Camera for a car at position (x, y, z) with heading 0..4095.
// shake is an explosion/quake offset added to the camera
// position, in world units.
pub fn camera_for_vehicle(pos: [i32; 3], heading: i32, shake: [i32; 3]) -> Camera {
    let fx = sin_fixed(heading);
    let fz = cos_fixed(heading);
    let cam_pos = [
        pos[0] - fx * CAM_DIST / FIXED_ONE + shake[0],
        pos[1] + CAM_HEIGHT + shake[1],
        pos[2] - fz * CAM_DIST / FIXED_ONE + shake[2],
    ];
    let look = [
        pos[0] + fx * CAM_LOOK_AHEAD / FIXED_ONE,
        pos[1] + CAM_LOOK_HEIGHT,
        pos[2] + fz * CAM_LOOK_AHEAD / FIXED_ONE,
    ];
    let z_axis = normalize([look[0] - cam_pos[0], look[1] - cam_pos[1], look[2] - cam_pos[2]]);
    let up = [0, FIXED_ONE, 0];
    let x_axis = normalize(cross(up, z_axis));
    let y_axis = cross(z_axis, x_axis);
    Camera { pos: cam_pos, x_axis: x_axis, y_axis: y_axis, z_axis: z_axis }
}

pub fn camera_depth(cam: &Camera, p: [i32; 3]) -> i32 {
    let d = [p[0] - cam.pos[0], p[1] - cam.pos[1], p[2] - cam.pos[2]];
    ((d[0] as i64 * cam.z_axis[0] as i64 + d[1] as i64 * cam.z_axis[1] as i64 + d[2] as i64 * cam.z_axis[2] as i64) / (FIXED_ONE as i64)) as i32
}

// Project a world point to 320x240 internal screen coords.
// None when the point is behind the camera or inside the near
// plane. Matches the GTE project() formula.
pub fn project(cam: &Camera, p: [i32; 3]) -> Option<[i32; 2]> {
    let d = [p[0] - cam.pos[0], p[1] - cam.pos[1], p[2] - cam.pos[2]];
    let cx = (d[0] as i64 * cam.x_axis[0] as i64 + d[1] as i64 * cam.x_axis[1] as i64 + d[2] as i64 * cam.x_axis[2] as i64) / (FIXED_ONE as i64);
    let cy = (d[0] as i64 * cam.y_axis[0] as i64 + d[1] as i64 * cam.y_axis[1] as i64 + d[2] as i64 * cam.y_axis[2] as i64) / (FIXED_ONE as i64);
    let cz = (d[0] as i64 * cam.z_axis[0] as i64 + d[1] as i64 * cam.z_axis[1] as i64 + d[2] as i64 * cam.z_axis[2] as i64) / (FIXED_ONE as i64);
    if cz <= CAM_NEAR as i64 {
        return None;
    }
    let sx = CAM_OFX as i64 + cx * (CAM_H as i64) / cz;
    let sy = CAM_OFY as i64 - cy * (CAM_H as i64) / cz;
    Some([sx as i32, sy as i32])
}

// Load the camera into the GTE rotation matrix and translation
// so RTPS/RTPT agree with project(). Row 0 is the right axis,
// row 1 is the negated up axis (GTE sy grows downwards), row 2
// is the forward axis. Translation is -R * cam.pos.
pub fn set_gte(gte: &mut Gte, cam: &Camera) {
    let rows = [cam.x_axis, [ -cam.y_axis[0], -cam.y_axis[1], -cam.y_axis[2] ], cam.z_axis];
    let mut i: usize = 0;
    while i < 3 {
        let mut j: usize = 0;
        while j < 3 {
            let k = i * 3 + j;
            let word = (rows[i][j] as u16) as u32;
            if k % 2 == 0 {
                gte.ctrl[k / 2] = (gte.ctrl[k / 2] & 0xffff0000) | word;
            } else {
                gte.ctrl[k / 2] = (gte.ctrl[k / 2] & 0x0000ffff) | (word << 16);
            }
            j = j + 1;
        }
        let tr = -((rows[i][0] as i64 * cam.pos[0] as i64 + rows[i][1] as i64 * cam.pos[1] as i64 + rows[i][2] as i64 * cam.pos[2] as i64) / (FIXED_ONE as i64)) as i32;
        gte.ctrl[5 + i] = tr as u32;
        i = i + 1;
    }
    gte.ctrl[24] = CAM_OFX as u32;
    gte.ctrl[25] = CAM_OFY as u32;
    gte.ctrl[26] = CAM_H as u32;
}

// A resolved texture for one triangle: the image index into the
// TextureSet and the UV inside that image for each vertex. The
// texel is drawn as-is (no colour modulation yet); a triangle
// with tex None draws flat in `colour`.
// A textured triangle's reference: the prim's TPAGE and CLUT
// plus the three vertices' page-relative UVs. The UVs are
// kept page-relative (not resolved to one image) because one
// prim may span several adjacent tile images, and sampling is
// per-pixel by absolute VRAM position (sample_at).
pub struct TexRef {
    pub tpage: u32,
    pub clut: u32,
    pub uv: [[u16; 2]; 3],
}

// Manual Clone / Copy / Debug impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for TexRef {
    fn clone(&self) -> Self {
        Self { tpage: self.tpage.clone(), clut: self.clut.clone(), uv: self.uv.clone() }
    }
}

impl Copy for TexRef {}

impl fmt::Debug for TexRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TexRef")
            .field("tpage", &self.tpage)
            .field("clut", &self.clut)
            .field("uv", &self.uv)
            .finish()
    }
}


// Page origin in VRAM pixels for a TPAGE word, plus the
// page's width in pixels (256 for 4bpp, 128 for 8bpp, 64
// for 16bpp). The UV wraps within the page width.
fn page_origin(tpage: u32) -> (u32, u32, u32) {
    let page_x = tpage & 0xf;
    let page_y = (tpage >> 4) & 1;
    let fmt = (tpage >> 7) & 3;
    let pw = if fmt == 0 { 256 } else if fmt == 1 { 128 } else { 64 };
    (page_x * pw, page_y * 256, pw)
}

pub struct SceneTri {
    pub p: [[i32; 2]; 3],
    pub depth: i32,
    pub colour: u16,
    pub tex: Option<TexRef>,
    // E12: true when this tri is a depth-only placeholder
    // from a screen-culled mesh. The sort still sees it
    // (identical input set to the baseline), but the draw
    // loop skips it.
    pub skip: bool,
}

// Manual Clone / Copy / Debug impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for SceneTri {
    fn clone(&self) -> Self {
        Self { p: self.p.clone(), depth: self.depth.clone(), colour: self.colour.clone(), tex: self.tex.clone(), skip: self.skip.clone() }
    }
}

impl Copy for SceneTri {}

impl fmt::Debug for SceneTri {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SceneTri")
            .field("p", &self.p)
            .field("depth", &self.depth)
            .field("colour", &self.colour)
            .field("tex", &self.tex)
            .field("skip", &self.skip)
            .finish()
    }
}


pub struct SceneStats {
    pub collected: usize,
    pub drawn: usize,
    pub culled_far: usize,
    pub culled_back: usize,
    pub culled_screen: usize,
    pub dropped_cap: usize,
    pub textured: usize,
    pub tex_fallback: usize,
}

// Manual Clone / Copy / Debug impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for SceneStats {
    fn clone(&self) -> Self {
        Self { collected: self.collected.clone(), drawn: self.drawn.clone(), culled_far: self.culled_far.clone(), culled_back: self.culled_back.clone(), culled_screen: self.culled_screen.clone(), dropped_cap: self.dropped_cap.clone(), textured: self.textured.clone(), tex_fallback: self.tex_fallback.clone() }
    }
}

impl Copy for SceneStats {}

impl fmt::Debug for SceneStats {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SceneStats")
            .field("collected", &self.collected)
            .field("drawn", &self.drawn)
            .field("culled_far", &self.culled_far)
            .field("culled_back", &self.culled_back)
            .field("culled_screen", &self.culled_screen)
            .field("dropped_cap", &self.dropped_cap)
            .field("textured", &self.textured)
            .field("tex_fallback", &self.tex_fallback)
            .finish()
    }
}


fn terrain_shade(height: i32, kind: u16) -> u16 {
    let mut base: i32 = 96;
    if height > 4000 {
        base = 160;
    } else if height > 1000 {
        base = 128;
    } else if height < 0 {
        base = 64;
    }
    if kind == 2 {
        base = base + 24;
    }
    if kind >= 256 {
        base = base - 24;
    }
    if base < 16 {
        base = 16;
    }
    if base > 248 {
        base = 248;
    }
    crate::tm2::gpu::rgb_to_15(base as u32, base as u32, (base * 3 / 4) as u32)
}

fn car_colour(car: usize) -> u16 {
    let r = ((car * 53) % 29 + 4) as u32 * 8;
    let g = ((car * 91) % 23 + 6) as u32 * 8;
    let b = ((car * 37) % 27 + 5) as u32 * 8;
    crate::tm2::gpu::rgb_to_15(r, g, b)
}

// One set of DMD meshes with the bytes they were walked from.
pub struct MeshSet<'a> {
    pub meshes: &'a [DmdMesh],
    pub data: &'a [u8],
}

// Manual Clone / Copy impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl<'a> Clone for MeshSet<'a> {
    fn clone(&self) -> Self {
        Self { meshes: self.meshes, data: self.data }
    }
}

impl<'a> Copy for MeshSet<'a> {}


// Resolve one triangle's texture: every vertex's UV must
// land in some image of the set, and the prim's CLUT must
// resolve in the set's palette table. The vertices need not
// land in the same image: one prim may span several adjacent
// tile images (a roof surface of four 32-wide tiles), and
// sampling resolves each pixel's image at draw time. Returns
// None when there is no texture set, when any UV lands in no
// image, or when the palette is not loaded; the caller then
// draws flat.
fn prim_tex_for(textures: Option<&TextureSet>, prim: &DmdPrim, a: usize, b: usize, c: usize) -> Option<TexRef> {
    let tex = textures?;
    let fmt = (prim.tpage >> 7) & 3;
    if fmt == 3 {
        return None;
    }
    let bpp = if fmt == 0 { 4 } else if fmt == 1 { 8 } else { 16 };
    // The palette is the same for all three vertices, so
    // resolve it once instead of once per lookup (as lookup()
    // does); the image lookup per vertex is image_at_uv, the
    // same point math without the palette scan.
    tex.palette_for(prim.clut, bpp)?;
    tex.image_at_uv(prim.tpage, prim.uvs[a][0] as u32, prim.uvs[a][1] as u32)?;
    tex.image_at_uv(prim.tpage, prim.uvs[b][0] as u32, prim.uvs[b][1] as u32)?;
    tex.image_at_uv(prim.tpage, prim.uvs[c][0] as u32, prim.uvs[c][1] as u32)?;
    Some(TexRef {
        tpage: prim.tpage,
        clut: prim.clut,
        uv: [prim.uvs[a], prim.uvs[b], prim.uvs[c]],
    })
}

fn edge(ax: i32, ay: i32, bx: i32, by: i32, px: i32, py: i32) -> i64 {
    ((bx - ax) as i64) * ((py - ay) as i64) - ((by - ay) as i64) * ((px - ax) as i64)
}

fn draw_textured_triangle(gpu: &mut crate::tm2::gpu::Gpu, p0: [i32; 2], p1: [i32; 2], p2: [i32; 2], uv: [[u16; 2]; 3], tex: &TextureSet, tpage: u32, clut: u32) {
    let area = edge(p0[0], p0[1], p1[0], p1[1], p2[0], p2[1]);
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
    if min_x < gpu.draw_x0 { min_x = gpu.draw_x0; }
    if max_x > gpu.draw_x1 { max_x = gpu.draw_x1; }
    if min_y < gpu.draw_y0 { min_y = gpu.draw_y0; }
    if max_y > gpu.draw_y1 { max_y = gpu.draw_y1; }
    // The camera's output is only ever read by
    // present_to_rgba, which reads VRAM [0,320)x[0,240):
    // pixels outside the display can never be seen, so they
    // are skipped too. Every split-screen viewport lies
    // inside the display, so bleed between viewports is
    // preserved. (The GPU's own rasterisers keep the wider
    // draw-area clip: the GP0 path can legitimately draw
    // outside the display into VRAM.)
    if min_x < 0 { min_x = 0; }
    if max_x > crate::tm2::gpu::DISPLAY_WIDTH as i32 - 1 { max_x = crate::tm2::gpu::DISPLAY_WIDTH as i32 - 1; }
    if min_y < 0 { min_y = 0; }
    if max_y > crate::tm2::gpu::DISPLAY_HEIGHT as i32 - 1 { max_y = crate::tm2::gpu::DISPLAY_HEIGHT as i32 - 1; }
    // Page origin, format and palette are constant for the
    // whole triangle: the old code resolved all three per
    // pixel (page_origin, palette_for's CLUT scan, and
    // sample_at's linear scan over every image in the set).
    let (ox, oy, pw) = page_origin(tpage);
    let fmt = (tpage >> 7) & 3;
    let bpp = if fmt == 0 { 4 } else if fmt == 1 { 8 } else { 16 };
    let pal = if fmt == 3 { None } else { tex.palette_for(clut, bpp) };
    // Per-pixel sampling goes through tex.image_at, which uses
    // the spatial index built by build_index() (one 64x64 cell
    // lookup plus a scan of the few images in that cell, in set
    // order, so the first match is exactly sample_at's) and
    // falls back to the linear scan when no index is built.
    // The old per-triangle candidate list (a 332-image scan
    // per triangle) is gone: the index makes it unnecessary.
    // Edge functions and UV numerators stepped incrementally:
    // both are linear in x and y, so the stepped values are
    // exactly the values the old per-pixel edge() calls and
    // multiplies computed - the divisions and the inside test
    // are unchanged.
    let dw0dx = (p1[1] - p2[1]) as i64;
    let dw0dy = (p2[0] - p1[0]) as i64;
    let dw1dx = (p2[1] - p0[1]) as i64;
    let dw1dy = (p0[0] - p2[0]) as i64;
    let dw2dx = (p0[1] - p1[1]) as i64;
    let dw2dy = (p1[0] - p0[0]) as i64;
    let du_dx = dw0dx * (uv[0][0] as i64) + dw1dx * (uv[1][0] as i64) + dw2dx * (uv[2][0] as i64);
    let du_dy = dw0dy * (uv[0][0] as i64) + dw1dy * (uv[1][0] as i64) + dw2dy * (uv[2][0] as i64);
    let dv_dx = dw0dx * (uv[0][1] as i64) + dw1dx * (uv[1][1] as i64) + dw2dx * (uv[2][1] as i64);
    let dv_dy = dw0dy * (uv[0][1] as i64) + dw1dy * (uv[1][1] as i64) + dw2dy * (uv[2][1] as i64);
    let mut w0_row = edge(p1[0], p1[1], p2[0], p2[1], min_x, min_y);
    let mut w1_row = edge(p2[0], p2[1], p0[0], p0[1], min_x, min_y);
    let mut w2_row = edge(p0[0], p0[1], p1[0], p1[1], min_x, min_y);
    let mut un_row = w0_row * (uv[0][0] as i64) + w1_row * (uv[1][0] as i64) + w2_row * (uv[2][0] as i64);
    let mut vn_row = w0_row * (uv[0][1] as i64) + w1_row * (uv[1][1] as i64) + w2_row * (uv[2][1] as i64);
    // Wide triangles use per-scanline spans (see gpu.rs
    // span_bounds): the inside set of a row is one interval,
    // so the per-pixel UV work runs only on inside pixels.
    // The UV numerators at the span start are the row-start
    // values stepped by the exact per-pixel increments, so the
    // sampled texel at every pixel is unchanged. Narrow
    // triangles keep the per-pixel loop.
    let wide = max_x - min_x >= 24;
    let mut y = min_y;
    while y <= max_y {
        if wide {
            if let Some((x_lo, x_hi)) = crate::tm2::gpu::Gpu::span_bounds(w0_row, w1_row, w2_row, dw0dx, dw1dx, dw2dx, area, min_x, max_x) {
                let dx = (x_lo - min_x) as i64;
                let mut un = un_row + du_dx * dx;
                let mut vn = vn_row + dv_dx * dx;
                let mut x = x_lo;
                while x <= x_hi {
                    let mut u = un / (area as i64);
                    let mut v = vn / (area as i64);
                    if u < 0 {
                        u = 0;
                    }
                    if v < 0 {
                        v = 0;
                    }
                    let ax = ox + ((u as u32) & (pw - 1));
                    let ay = oy + (v as u32);
                    let c = match pal {
                        None => 0,
                        Some((clut_idx, p)) => {
                            match tex.image_at(bpp, ax, ay) {
                                Some(idx) => {
                                    let im = &tex.images[idx];
                                    tex.sample(idx, ax - im.x_px, ay - im.y, clut_idx, p)
                                }
                                None => 0,
                            }
                        }
                    };
                    gpu.plot(x, y, c);
                    un = un + du_dx;
                    vn = vn + dv_dx;
                    x = x + 1;
                }
            }
        } else {
            let mut w0 = w0_row;
            let mut w1 = w1_row;
            let mut w2 = w2_row;
            let mut un = un_row;
            let mut vn = vn_row;
            let mut x = min_x;
            while x <= max_x {
                let inside = if area > 0 { w0 >= 0 && w1 >= 0 && w2 >= 0 } else { w0 <= 0 && w1 <= 0 && w2 <= 0 };
                if inside {
                    let mut u = un / (area as i64);
                    let mut v = vn / (area as i64);
                    if u < 0 {
                        u = 0;
                    }
                    if v < 0 {
                        v = 0;
                    }
                    let ax = ox + ((u as u32) & (pw - 1));
                    let ay = oy + (v as u32);
                    let c = match pal {
                        None => 0,
                        Some((clut_idx, p)) => {
                            match tex.image_at(bpp, ax, ay) {
                                Some(idx) => {
                                    let im = &tex.images[idx];
                                    tex.sample(idx, ax - im.x_px, ay - im.y, clut_idx, p)
                                }
                                None => 0,
                            }
                        }
                    };
                    gpu.plot(x, y, c);
                }
                w0 = w0 + dw0dx;
                w1 = w1 + dw1dx;
                w2 = w2 + dw2dx;
                un = un + du_dx;
                vn = vn + dv_dx;
                x = x + 1;
            }
        }
        w0_row = w0_row + dw0dy;
        w1_row = w1_row + dw1dy;
        w2_row = w2_row + dw2dy;
        un_row = un_row + du_dy;
        vn_row = vn_row + dv_dy;
        y = y + 1;
    }
}

// Screen-space cull for one mesh: true when the mesh's bounding
// sphere (centre, radius) cannot contribute any pixel to this
// viewport. Exact, by a sphere-vs-frustum test in camera space:
// the viewport is the convex cone of rays through its screen
// rect (plus the near plane); the mesh's triangles are convex
// hulls of vertices inside the sphere, and the sphere is
// convex, so if the sphere does not meet the cone, no triangle
// can draw a viewport pixel. (An earlier disc version of this
// test was WRONG and is not used: the projected silhouette of
// an off-axis sphere is an ellipse whose centre is displaced
// from the projected sphere centre, so a disc around the
// projected centre underestimates the far edge - it changed
// framehashes on 7 of 8 arenas. The frustum test has no such
// displacement: each side plane passes through the camera
// origin, and the sphere-vs-plane distance is exact.)
// Each side plane: screen x = vx is the ray H*cx = Ax*cz with
// Ax = vx-OFX. The sphere is entirely outside the right edge
// iff H*cx - Ax*cz > R*sqrt(H^2+Ax^2), tested in integers by
// squaring (both sides >= 0). The rect is widened by 1px on
// every side: project() truncates toward zero, so an integer
// vertex can sit 1px inside the real-valued frustum edge.
// Requires d > R + CAM_NEAR, so the whole sphere is in front
// of the near plane (and every vertex projects). Billboard and
// point prims are NOT covered by this test (their quads extend
// past their vertex), so the caller must exclude meshes that
// contain one (mesh_only_tri_quad) before culling.
pub fn mesh_screen_culled(cam: &Camera, centre: [i32; 3], radius: i32, viewport: [u32; 4]) -> bool {
    if radius <= 0 { return false; }
    // Camera-space centre coords, exactly as project()
    // computes them (same integer expressions).
    let d = [centre[0] - cam.pos[0], centre[1] - cam.pos[1], centre[2] - cam.pos[2]];
    let cx = (d[0] as i64 * cam.x_axis[0] as i64 + d[1] as i64 * cam.x_axis[1] as i64 + d[2] as i64 * cam.x_axis[2] as i64) / (FIXED_ONE as i64);
    let cy = (d[0] as i64 * cam.y_axis[0] as i64 + d[1] as i64 * cam.y_axis[1] as i64 + d[2] as i64 * cam.y_axis[2] as i64) / (FIXED_ONE as i64);
    let cz = (d[0] as i64 * cam.z_axis[0] as i64 + d[1] as i64 * cam.z_axis[1] as i64 + d[2] as i64 * cam.z_axis[2] as i64) / (FIXED_ONE as i64);
    let r = radius as i64;
    if cz <= r + CAM_NEAR as i64 { return false; }
    let h = CAM_H as i64;
    // Viewport rect widened by 1px, in ray-slope units:
    // sx in [vx0-1, vx0+vw+1), sy in [vy0-1, vy0+vh+1).
    // x: Ax0 = vx0-1-OFX, Ax1 = vx0+vw+1-OFX.
    // y: sy = OFY - cy*H/cz, so the top edge (sy = vy0-1)
    // is Ay_hi = OFY-vy0+1 and the bottom edge (sy = vy0+vh+1)
    // is Ay_lo = OFY-vy0-vh-1.
    let ax0 = viewport[0] as i64 - 1 - CAM_OFX as i64;
    let ax1 = viewport[0] as i64 + viewport[2] as i64 + 1 - CAM_OFX as i64;
    let ay_hi = CAM_OFY as i64 - viewport[1] as i64 + 1;
    let ay_lo = CAM_OFY as i64 - viewport[1] as i64 - viewport[3] as i64 - 1;
    // outside(v, a): h*v - a*cz > R*sqrt(h^2+a^2), i.e. the
    // sphere is entirely past the plane h*v = a*cz.
    let outside = |v: i64, a: i64| -> bool {
        let lhs = h * v - a * cz;
        if lhs <= 0 { return false; }
        lhs * lhs > r * r * (h * h + a * a)
    };
    // Right / left / above / below.
    if outside(cx, ax1) { return true; }
    if outside(-cx, -ax0) { return true; }
    if outside(cy, ay_hi) { return true; }
    if outside(-cy, -ay_lo) { return true; }
    false
}


// True when every prim in the mesh is a triangle (3) or quad
// (4). Light scan: only the size word and the type word per
// prim, mirroring read_prim's stepping and failure modes; any
// failure means "not only tri/quad", so the mesh never culls.
fn mesh_only_tri_quad(data: &[u8], mesh: &DmdMesh) -> bool {
    let mut p_off = mesh.prim_off;
    let mut k: usize = 0;
    while k < mesh.prim_count {
        if p_off + 16 > data.len() { return false; }
        let size_words = data[p_off + 2] as usize;
        if size_words < 4 || size_words > 64 { return false; }
        if p_off + size_words * 4 > data.len() { return false; }
        let w0 = read_u32_le(data, p_off + 12);
        let typ = (w0 >> 16) & 7;
        if typ != 3 && typ != 4 { return false; }
        p_off = p_off + size_words * 4;
        k = k + 1;
    }
    true
}

// Far-cull predicate for one mesh, sphere-aware: a mesh is culled
// only when its whole bounding sphere lies beyond the far plane,
// i.e. centre distance > CAM_FAR + 2000 + radius. The original
// walker (L_8015282C, see dmd.rs) culls on the accumulated
// translation plus the bounding centre with radius fields[4]; a
// centre-only test wrongly culls huge meshes such as the sky dome
// (FREEWAY dome: centre ~6378 from the arena centre, radius
// 15403) whenever the camera is on the far side of the arena.
pub fn mesh_far_culled(dist2: i64, radius: i32) -> bool {
    let eff = (CAM_FAR + 2000) as i64 + radius as i64;
    dist2 > eff * eff
}

// Append a mesh set's quads (as two triangles each) to the scene
// triangle list. For cars, pos is the vehicle's position and
// heading its heading: a mesh vertex is centre + vertex in car
// local coords, where local x is right and local z is forward.
// For arenas, pos is [0,0,0] and use_heading is false: the
// group's centre is already a world position.
// Rotate a car-local vertex (lx = right, ly = up, lz = forward)
// by body roll (about the forward axis) and pitch (about the
// lateral axis), then by heading yaw (about up). Angles are
// 12-bit (4096 = full turn). roll > 0 lifts the right side,
// pitch > 0 lifts the nose. The pitch/roll come from
// tm2::body (car_body_pose.c); arenas pass 0, 0.
pub fn rot_car_vertex(lx: i32, ly: i32, lz: i32, heading: i32, pitch: i32, roll: i32) -> [i32; 3] {
    let cr = cos_fixed(roll);
    let sr = sin_fixed(roll);
    let x1 = (lx * cr - ly * sr) / FIXED_ONE;
    let y1 = (lx * sr + ly * cr) / FIXED_ONE;
    let cp = cos_fixed(pitch);
    let sp = sin_fixed(pitch);
    let y2 = (y1 * cp + lz * sp) / FIXED_ONE;
    let z2 = (-y1 * sp + lz * cp) / FIXED_ONE;
    let fx = sin_fixed(heading);
    let fz = cos_fixed(heading);
    [(fz * x1 + fx * z2) / FIXED_ONE, y2, (-fx * x1 + fz * z2) / FIXED_ONE]
}

fn add_mesh_tris(cam: &Camera, tris: &mut [SceneTri; MAX_SCENE_TRIS], n: &mut usize, stats: &mut SceneStats, meshes: &[DmdMesh], data: &[u8], pos: [i32; 3], heading: i32, use_heading: bool, pitch: i32, roll: i32, textures: Option<&TextureSet>, viewport: [u32; 4]) {
    let mut m: usize = 0;
    while m < meshes.len() {
        let mesh = meshes[m];
        // Far-cull the whole mesh by its accumulated translation.
        let dx = mesh.trans[0] + pos[0] - cam.pos[0];
        let dy = mesh.trans[1] + pos[1] - cam.pos[1];
        let dz = mesh.trans[2] + pos[2] - cam.pos[2];
        let dist2: i64 = (dx as i64) * (dx as i64) + (dy as i64) * (dy as i64) + (dz as i64) * (dz as i64);
        if mesh_far_culled(dist2, mesh.fields[4]) {
            stats.culled_far = stats.culled_far + 1;
            m = m + 1;
            continue;
        }
        // Screen-space cull (E12): skip the whole mesh when
        // its bounding sphere projects entirely outside this
        // viewport. The sphere is exact (bound_radius is the
        // max |rot*v| over the mesh's prim vertices, dmd.rs),
        // and the centre is the mesh origin transformed the
        // same way the vertices are (heading rotation for
        // cars, plain translation for arenas), so the sphere
        // in world space is (centre, bound_radius).
        let centre = if use_heading {
            let rc = rot_car_vertex(mesh.trans[0], mesh.trans[1], mesh.trans[2], heading, pitch, roll);
            [pos[0] + rc[0], pos[1] + rc[1], pos[2] + rc[2]]
        } else {
            [pos[0] + mesh.trans[0], pos[1] + mesh.trans[1], pos[2] + mesh.trans[2]]
        };
        // Screen cull (E12): a mesh whose bounding sphere
        // cannot reach this viewport is collected as depth-only
        // placeholders (see the `skipped` branch below), never
        // dropped outright. Dropping it WOULD change pixels:
        // the selection sort reorders equal-depth tris when the
        // input set changes (proven by the probe that collected
        // culled tris normally but skipped drawing them: that
        // probe was byte-identical to the baseline on all 8
        // arenas, while dropping the tris changed 7 of 8). The
        // placeholders keep the sort input identical, so the
        // drawn order - and every pixel - is unchanged, while
        // project(), prim_tex_for() and rasterization are
        // skipped for the culled mesh. tex_fallback is not
        // counted for placeholders (stats only, not pixels).
        let skipped = mesh.bound_radius > 0 && mesh_screen_culled(cam, centre, mesh.bound_radius, viewport) && mesh_only_tri_quad(data, &mesh);
        if skipped {
            stats.culled_screen = stats.culled_screen + 1;
        }
        // Step the prims by their own byte2 size (variable).
        let mut p_off = mesh.prim_off;
        let mut k: usize = 0;
        while k < mesh.prim_count {
            let prim = match read_prim(data, p_off) {
                Some(p) => p,
                None => break,
            };
            p_off = p_off + prim.size_words * 4;
            let colour = prim_colour(&prim);
            // World-space vertices for the indices this prim
            // type uses: triangle 0..2, quad 0..3, billboard /
            // point sprite only 0. A mesh vertex v renders at
            // rot * v + trans (car-local for cars), then the
            // car's heading rotation and position for cars.
            let nverts = if prim.typ == 3 { 3 } else if prim.typ == 4 { 4 } else { 1 };
            let mut wp = [[0i32; 3]; 4];
            let mut q: usize = 0;
            while q < nverts {
                let v = read_vertex(data, mesh.vert_off, prim.verts[q] as usize);
                let lv = mat3_vec(mesh.rot, v);
                let lx = lv[0] + mesh.trans[0];
                let ly = lv[1] + mesh.trans[1];
                let lz = lv[2] + mesh.trans[2];
                if use_heading {
                    let r = rot_car_vertex(lx, ly, lz, heading, pitch, roll);
                    wp[q] = [pos[0] + r[0], pos[1] + r[1], pos[2] + r[2]];
                } else {
                    wp[q] = [pos[0] + lx, pos[1] + ly, pos[2] + lz];
                }
                q = q + 1;
            }
            if skipped {
                // Screen-culled mesh (E12): collect a depth-only
                // placeholder so the sort sees the identical input
                // set as the baseline (see the note at the cull
                // above). No project(), no prim_tex_for, no
                // rasterization: the depth is exactly the
                // baseline's (mean camera_depth of the vertices),
                // and a tri is collected exactly when the baseline
                // collects it (all three vertices project, i.e.
                // their camera depths exceed CAM_NEAR). Billboard
                // prims cannot occur here (mesh_only_tri_quad).
                if prim.typ == 3 || prim.typ == 4 {
                    let mut dep: [i32; 4] = [0; 4];
                    let mut dsum: i64 = 0;
                    let mut q3: usize = 0;
                    while q3 < nverts {
                        dep[q3] = camera_depth(cam, wp[q3]);
                        dsum = dsum + dep[q3] as i64;
                        q3 = q3 + 1;
                    }
                    let depth = (dsum / nverts as i64) as i32;
                    let quads: [[usize; 3]; 2] = [[0, 1, 2], [0, 2, 3]];
                    let ntri = if prim.typ == 3 { 1 } else { 2 };
                    let mut qq: usize = 0;
                    while qq < ntri {
                        let a = quads[qq][0];
                        let b = quads[qq][1];
                        let c = quads[qq][2];
                        if dep[a] > CAM_NEAR && dep[b] > CAM_NEAR && dep[c] > CAM_NEAR {
                            if *n < MAX_SCENE_TRIS {
                                tris[*n] = SceneTri { p: [[0, 0], [0, 0], [0, 0]], depth: depth, colour: 0, tex: None, skip: true };
                                *n = *n + 1;
                                stats.collected = stats.collected + 1;
                            } else {
                                stats.dropped_cap = stats.dropped_cap + 1;
                            }
                        }
                        qq = qq + 1;
                    }
                }
            } else if prim.typ == 3 || prim.typ == 4 {
                // Triangle (1 tri) or quad (2 tris).
                let mut pr: [Option<[i32; 2]>; 4] = [None, None, None, None];
                let mut q2: usize = 0;
                while q2 < nverts {
                    pr[q2] = project(cam, wp[q2]);
                    q2 = q2 + 1;
                }
                let mut dsum: i64 = 0;
                let mut q3: usize = 0;
                while q3 < nverts {
                    dsum = dsum + camera_depth(cam, wp[q3]) as i64;
                    q3 = q3 + 1;
                }
                let depth = (dsum / nverts as i64) as i32;
                let quads: [[usize; 3]; 2] = [[0, 1, 2], [0, 2, 3]];
                let ntri = if prim.typ == 3 { 1 } else { 2 };
                let mut qq: usize = 0;
                while qq < ntri {
                    let a = quads[qq][0];
                    let b = quads[qq][1];
                    let c = quads[qq][2];
                    if pr[a].is_some() && pr[b].is_some() && pr[c].is_some() {
                        if *n < MAX_SCENE_TRIS {
                            let tref = prim_tex_for(textures, &prim, a, b, c);
                            if tref.is_none() && textures.is_some() {
                                stats.tex_fallback = stats.tex_fallback + 1;
                            }
                            tris[*n] = SceneTri { p: [pr[a].unwrap(), pr[b].unwrap(), pr[c].unwrap()], depth: depth, colour: colour, tex: tref, skip: false };
                            *n = *n + 1;
                            stats.collected = stats.collected + 1;
                        } else {
                            stats.dropped_cap = stats.dropped_cap + 1;
                        }
                    }
                    qq = qq + 1;
                }
            } else {
                // Billboard (1) or point sprite (0, others): a
                // screen-space quad centred on the projected
                // vertex, half-extents scaled by focal / depth
                // (the emitter builds the same quad from the
                // projected vertex +/- half_w / half_l).
                if let Some(s) = project(cam, wp[0]) {
                    let depth = camera_depth(cam, wp[0]);
                    if depth > 0 {
                        let hw = (prim.half_w as i64 * CAM_H as i64 / depth as i64) as i32;
                        let hh = (prim.half_l as i64 * CAM_H as i64 / depth as i64) as i32;
                        if hw > 0 && hh > 0 {
                            let corners = [
                                [s[0] - hw, s[1] - hh],
                                [s[0] + hw, s[1] - hh],
                                [s[0] - hw, s[1] + hh],
                                [s[0] + hw, s[1] + hh],
                            ];
                            let quads: [[usize; 3]; 2] = [[0, 1, 2], [1, 3, 2]];
                            let mut qq: usize = 0;
                            while qq < 2 {
                                let a = quads[qq][0];
                                let b = quads[qq][1];
                                let c = quads[qq][2];
                                if *n < MAX_SCENE_TRIS {
                                    let tref = prim_tex_for(textures, &prim, a, b, c);
                                    if tref.is_none() && textures.is_some() {
                                        stats.tex_fallback = stats.tex_fallback + 1;
                                    }
                                    tris[*n] = SceneTri { p: [corners[a], corners[b], corners[c]], depth: depth, colour: colour, tex: tref, skip: false };
                                    *n = *n + 1;
                                    stats.collected = stats.collected + 1;
                                } else {
                                    stats.dropped_cap = stats.dropped_cap + 1;
                                }
                                qq = qq + 1;
                            }
                        }
                    }
                }
            }
            k = k + 1;
        }
        m = m + 1;
    }
}

// Render one viewport from the chase camera: terrain surfaces as
// flat-shaded quads, each alive car as a 3D box. Painter's order
// (far to near). Returns scene statistics.
pub fn render_scene(gpu: &mut Gpu, terrain: &Terrain, vehicles: &[crate::tm2::game::Vehicle], count: usize, owner: usize, viewport: [u32; 4], shake: [i32; 3]) -> SceneStats {
    render_scene_ex(gpu, terrain, vehicles, count, owner, viewport, shake, None, None, None)
}

// As render_scene, plus real DMD geometry: arena_meshes draws
// the arena model's quads at their world centres, car_mesh draws
// every alive vehicle with the same car model's quads (the dev
// demo loads the owner's car; per-car sets come with the
// ROM-grant loader in game_main). When car_mesh is None the old
// placeholder boxes are drawn instead.
pub fn render_scene_ex(gpu: &mut Gpu, terrain: &Terrain, vehicles: &[crate::tm2::game::Vehicle], count: usize, owner: usize, viewport: [u32; 4], shake: [i32; 3], arena_meshes: Option<MeshSet>, car_mesh: Option<MeshSet>, textures: Option<&TextureSet>) -> SceneStats {
    let mut stats = SceneStats { collected: 0, drawn: 0, culled_far: 0, culled_back: 0, culled_screen: 0, dropped_cap: 0, textured: 0, tex_fallback: 0 };
    let owner_pos = if owner < count { vehicles[owner].position } else { [0, 0, 0] };
    let owner_heading = if owner < count { vehicles[owner].heading } else { 0 };
    let cam = camera_for_vehicle(owner_pos, owner_heading, shake);
    let mut tris = [SceneTri { p: [[0, 0], [0, 0], [0, 0]], depth: 0, colour: 0, tex: None, skip: false }; MAX_SCENE_TRIS];
    let mut n: usize = 0;
    // Terrain surfaces, far-culled by centre distance.
    let mut s: usize = 0;
    while s < terrain.surface_count {
        let surf = terrain.surfaces[s];
        let cx = (surf.x0 + surf.x1) / 2;
        let cz = (surf.z0 + surf.z1) / 2;
        let cy = (surf.heights[0] + surf.heights[1] + surf.heights[2] + surf.heights[3]) / 4;
        let dx = cx - cam.pos[0];
        let dy = cy - cam.pos[1];
        let dz = cz - cam.pos[2];
        let dist2: i64 = (dx as i64) * (dx as i64) + (dy as i64) * (dy as i64) + (dz as i64) * (dz as i64);
        let far = (CAM_FAR + 2000) as i64;
        if dist2 > far * far {
            stats.culled_far = stats.culled_far + 1;
            s = s + 1;
            continue;
        }
        let corners = [
            [surf.x0, surf.heights[0], surf.z0],
            [surf.x1, surf.heights[1], surf.z0],
            [surf.x0, surf.heights[2], surf.z1],
            [surf.x1, surf.heights[3], surf.z1],
        ];
        let mut pr: [Option<[i32; 2]>; 4] = [None, None, None, None];
        let mut k: usize = 0;
        while k < 4 {
            pr[k] = project(&cam, corners[k]);
            k = k + 1;
        }
        // Upward-facing check from the world-space normal.
        let e1 = [corners[1][0] - corners[0][0], corners[1][1] - corners[0][1], corners[1][2] - corners[0][2]];
        let e2 = [corners[2][0] - corners[0][0], corners[2][1] - corners[0][1], corners[2][2] - corners[0][2]];
        let ny = (e1[0] as i64 * e2[2] as i64 - e1[2] as i64 * e2[0] as i64) as i32;
        if ny <= 0 {
            stats.culled_back = stats.culled_back + 1;
            s = s + 1;
            continue;
        }
        let colour = terrain_shade(cy, surf.kind);
        let depth = (camera_depth(&cam, corners[0]) + camera_depth(&cam, corners[1]) + camera_depth(&cam, corners[2]) + camera_depth(&cam, corners[3])) / 4;
        let quads: [[usize; 3]; 2] = [[0, 1, 2], [1, 3, 2]];
        let mut q: usize = 0;
        while q < 2 {
            let a = quads[q][0];
            let b = quads[q][1];
            let c = quads[q][2];
            if pr[a].is_some() && pr[b].is_some() && pr[c].is_some() {
                if n < MAX_SCENE_TRIS {
                    tris[n] = SceneTri { p: [pr[a].unwrap(), pr[b].unwrap(), pr[c].unwrap()], depth: depth, colour: colour, tex: None, skip: false };
                    n = n + 1;
                    stats.collected = stats.collected + 1;
                } else {
                    stats.dropped_cap = stats.dropped_cap + 1;
                }
            }
            q = q + 1;
        }
        s = s + 1;
    }
    // Arena DMD meshes, when the caller supplies them.
    if let Some(set) = arena_meshes {
        add_mesh_tris(&cam, &mut tris, &mut n, &mut stats, set.meshes, set.data, [0, 0, 0], 0, false, 0, 0, textures, viewport);
    }
    // Cars as 3D boxes, oriented by heading.
    let mut v: usize = 0;
    while car_mesh.is_none() && v < count && v < vehicles.len() {
        if vehicles[v].alive {
            let pos = vehicles[v].position;
            let hl: i32 = 128;
            let hw: i32 = 80;
            let hh: i32 = 96;
            let mut box_corners = [[0i32; 3]; 8];
            let mut ci: usize = 0;
            while ci < 8 {
                let sx = if ci & 1 == 0 { -hl } else { hl };
                let sy = if ci & 2 == 0 { 0 } else { hh };
                let sz2 = if ci & 4 == 0 { -hw } else { hw };
                // Local (right, up, forward) = (sz2, sy, sx),
                // tilted by the body pitch/roll (body.rs).
                let r = rot_car_vertex(sz2, sy, sx, vehicles[v].heading, vehicles[v].body_pitch, vehicles[v].body_roll);
                box_corners[ci] = [
                    pos[0] + r[0],
                    vehicles[v].body_y + r[1],
                    pos[2] + r[2],
                ];
                ci = ci + 1;
            }
            let faces: [[usize; 3]; 12] = [
                [0, 1, 3], [0, 3, 2],
                [4, 6, 7], [4, 7, 5],
                [0, 4, 5], [0, 5, 1],
                [2, 3, 7], [2, 7, 6],
                [1, 5, 7], [1, 7, 3],
                [0, 2, 6], [0, 6, 4],
            ];
            let colour = car_colour(vehicles[v].car);
            let mut f: usize = 0;
            while f < 12 {
                let a = faces[f][0];
                let b = faces[f][1];
                let c = faces[f][2];
                let pa = project(&cam, box_corners[a]);
                let pb = project(&cam, box_corners[b]);
                let pc = project(&cam, box_corners[c]);
                if pa.is_some() && pb.is_some() && pc.is_some() {
                    let depth = (camera_depth(&cam, box_corners[a]) + camera_depth(&cam, box_corners[b]) + camera_depth(&cam, box_corners[c])) / 3;
                    if n < MAX_SCENE_TRIS {
                        tris[n] = SceneTri { p: [pa.unwrap(), pb.unwrap(), pc.unwrap()], depth: depth, colour: colour, tex: None, skip: false };
                        n = n + 1;
                        stats.collected = stats.collected + 1;
                    } else {
                        stats.dropped_cap = stats.dropped_cap + 1;
                    }
                }
                f = f + 1;
            }
        }
        v = v + 1;
    }
    // Cars as real DMD meshes, when the caller supplies them.
    if let Some(set) = car_mesh {
        let mut v: usize = 0;
        while v < count && v < vehicles.len() {
            if vehicles[v].alive {
                let pos = vehicles[v].position;
                let body_pos = [pos[0], vehicles[v].body_y, pos[2]];
                add_mesh_tris(&cam, &mut tris, &mut n, &mut stats, set.meshes, set.data, body_pos, vehicles[v].heading, true, vehicles[v].body_pitch, vehicles[v].body_roll, textures, viewport);
            }
            v = v + 1;
        }
    }
    // Painter's order: far to near, simple selection sort.
    let mut i: usize = 0;
    while i < n {
        let mut j: usize = i + 1;
        let mut best: usize = i;
        while j < n {
            if tris[j].depth > tris[best].depth {
                best = j;
            }
            j = j + 1;
        }
        if best != i {
            let tmp = tris[i];
            tris[i] = tris[best];
            tris[best] = tmp;
        }
        i = i + 1;
    }
    // Draw, offset into the viewport.
    let ox = viewport[0] as i32;
    let oy = viewport[1] as i32;
    let vw = viewport[2] as i32;
    let vh = viewport[3] as i32;
    let mut d: usize = 0;
    while d < n {
        let t = tris[d];
        // Screen-culled placeholders (E12): the sort saw them,
        // the draw loop does not.
        if t.skip {
            d = d + 1;
            continue;
        }
        let mut inside = false;
        let mut k2: usize = 0;
        while k2 < 3 {
            if t.p[k2][0] >= -320 && t.p[k2][0] < vw + 320 && t.p[k2][1] >= -240 && t.p[k2][1] < vh + 240 {
                inside = true;
            }
            k2 = k2 + 1;
        }
        if inside {
            let mut textured = false;
            if let Some(tref) = t.tex {
                if let Some(tex) = textures {
                    draw_textured_triangle(gpu, [t.p[0][0] + ox, t.p[0][1] + oy], [t.p[1][0] + ox, t.p[1][1] + oy], [t.p[2][0] + ox, t.p[2][1] + oy], tref.uv, tex, tref.tpage, tref.clut);
                    textured = true;
                }
            }
            if !textured {
                gpu.draw_triangle_display([t.p[0][0] + ox, t.p[0][1] + oy], [t.p[1][0] + ox, t.p[1][1] + oy], [t.p[2][0] + ox, t.p[2][1] + oy], t.colour);
            }
            stats.drawn = stats.drawn + 1;
            if textured {
                stats.textured = stats.textured + 1;
            }
        }
        d = d + 1;
    }
    let _ = surface_height;
    stats
}


