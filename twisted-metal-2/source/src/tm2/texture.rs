// TMS texture loading for the camera renderer.
//
// A DMD primitive does not carry an image index. Its trailing
// words are the GPU packet's UV+CLUT/TPAGE words, copied verbatim
// by the emitter (F_800CDC54): trailing word 0 holds uv0 and the
// CLUT, trailing word 1 holds uv1 and the TPAGE, trailing words
// 2/3 hold uv2/uv3. The TPAGE selects a texture page in VRAM and
// the CLUT selects a palette; the UVs are page-relative pixel
// coordinates. A TMS image is identified by the VRAM page its
// TIM position falls in plus its CLUT position, and the UV inside
// the image is the page-relative UV minus the image's offset in
// the page. Verified against the disc: 1170/1318 FREEWAY quads
// resolve to a TMS image this way. The rest fall back to the
// prim's flat colour. Images and palettes are independent
// VRAM resources, and the set models them that way:
//
// - An image is found by page + position + format only.
//   A prim's UVs may span several adjacent tile images
//   (ROOF's roof surface is four 32-wide tiles side by
//   side; SROOF's is two 64-wide tiles), so the vertices of
//   one prim need not land in the same image, and sampling
//   is per-pixel by absolute VRAM position.
// - A palette is found by CLUT position only, in a table of
//   every CLUT block any loaded TIM carries. A prim samples
//   one image's pixels through another image's palette
//   (ROOF image 137's pixels through image 190's palette at
//   CLUT (928,77)), so requiring the palette to belong to
//   the sampled image is wrong. 16bpp images carry no CLUT
//   and match on page and position alone.
//
// TIM x is in 16-bit words, so the image's pixel x is
// vram_x * (16 / bpp). The page origin in pixels is
// page_x * page_width (256 for 4bpp, 128 for 8bpp, 64 for
// 16bpp) and page_y * 256. The UV is in pixels.

use crate::tm2::assets::{parse_tim, tim_index, TIM_MAX_CLUT};
use crate::tm2::dmd::{DMD_VERSION, TMS_MAGIC};
use crate::tm2::dmd::{DmdScene, read_prim};

use core::fmt;
fn read_u32_le(data: &[u8], off: usize) -> u32 {
    if off + 4 > data.len() {
        return 0;
    }
    u32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]])
}

fn page_width_px(fmt: u32) -> u32 {
    if fmt == 0 {
        256
    } else if fmt == 1 {
        128
    } else {
        64
    }
}

fn fmt_bpp(fmt: u32) -> u32 {
    if fmt == 0 {
        4
    } else if fmt == 1 {
        8
    } else {
        16
    }
}

// One decoded TMS image: raw pixel indices (a CLUT index for
// 4bpp/8bpp, the 15-bit colour itself for 16bpp) plus the
// TIM's whole CLUT, so any of its npal palettes can be
// sampled. clut is copied from the TIM (clut_count entries,
// `per` per palette).
pub struct TexImage {
    pub x_px: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub bpp: u32,
    pub clut_x: i32,
    pub clut_y: i32,
    pub npal: usize,
    pub per: usize,
    pub clut_count: usize,
    pub clut: [u16; TIM_MAX_CLUT],
    pub indices: Vec<u16>,
}

// Manual Clone impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for TexImage {
    fn clone(&self) -> Self {
        Self { x_px: self.x_px.clone(), y: self.y.clone(), width: self.width.clone(), height: self.height.clone(), bpp: self.bpp.clone(), clut_x: self.clut_x.clone(), clut_y: self.clut_y.clone(), npal: self.npal.clone(), per: self.per.clone(), clut_count: self.clut_count.clone(), clut: self.clut.clone(), indices: self.indices.clone() }
    }
}


// One CLUT block as uploaded to VRAM: (x, y) is its base
// position, `per` entries per palette, `npal` palettes
// stacked in y. A prim's CLUT word selects the palette
// (want_cy - y) of the block whose x matches and whose y
// range covers want_cy.
pub struct ClutBlock {
    pub x: i32,
    pub y: i32,
    pub per: usize,
    pub npal: usize,
    pub entries: [u16; TIM_MAX_CLUT],
}

// Manual Clone impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for ClutBlock {
    fn clone(&self) -> Self {
        Self { x: self.x.clone(), y: self.y.clone(), per: self.per.clone(), npal: self.npal.clone(), entries: self.entries.clone() }
    }
}


// One textured prim's UV bounding box, page-relative, with
// the TPAGE it samples from. Collected from a DMD scene by
// uv_boxes_for_scene; the input to place_unpositioned.
pub struct PrimUvBox {
    pub tpage: u32,
    pub umin: u32,
    pub umax: u32,
    pub vmin: u32,
    pub vmax: u32,
}

// Manual Clone / Copy impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for PrimUvBox {
    fn clone(&self) -> Self {
        Self { tpage: self.tpage.clone(), umin: self.umin.clone(), umax: self.umax.clone(), vmin: self.vmin.clone(), vmax: self.vmax.clone() }
    }
}

impl Copy for PrimUvBox {}


// Walk a DMD scene's meshes and collect one UV box per textured
// prim (triangles and quads with enough trailing words). UVs are
// the prim's own words, page-relative pixels.
pub fn uv_boxes_for_scene(scene: &DmdScene, dmd_bytes: &[u8]) -> Vec<PrimUvBox> {
    let mut out: Vec<PrimUvBox> = Vec::new();
    let mut m: usize = 0;
    while m < scene.mesh_count {
        let mesh = scene.meshes[m];
        let mut p_off = mesh.prim_off;
        let mut k: usize = 0;
        while k < mesh.prim_count {
            let prim = match read_prim(dmd_bytes, p_off) {
                Some(p) => p,
                None => break,
            };
            p_off = p_off + prim.size_words * 4;
            let nverts = if prim.typ == 3 { 3 } else if prim.typ == 4 { 4 } else { 0 };
            if nverts > 0 && prim.trailing_words >= nverts {
                let mut umin: u16 = 255;
                let mut umax: u16 = 0;
                let mut vmin: u16 = 255;
                let mut vmax: u16 = 0;
                let mut q: usize = 0;
                while q < nverts {
                    if prim.uvs[q][0] < umin {
                        umin = prim.uvs[q][0];
                    }
                    if prim.uvs[q][0] > umax {
                        umax = prim.uvs[q][0];
                    }
                    if prim.uvs[q][1] < vmin {
                        vmin = prim.uvs[q][1];
                    }
                    if prim.uvs[q][1] > vmax {
                        vmax = prim.uvs[q][1];
                    }
                    q = q + 1;
                }
                out.push(PrimUvBox {
                    tpage: prim.tpage,
                    umin: umin as u32,
                    umax: umax as u32,
                    vmin: vmin as u32,
                    vmax: vmax as u32,
                });
            }
            k = k + 1;
        }
        m = m + 1;
    }
    out
}

// Spatial index over images: VRAM divided into 64x64-pixel
// cells (16 columns x 8 rows). Each cell lists, in set order,
// the images whose rect intersects it, so image_at only scans
// the few images in the point's cell instead of all 332.
// Built by build_index() after loading; empty until then, in
// which case image_at falls back to the linear scan. Any
// mutation (add_tms, place_unpositioned) clears it.
pub const GRID_CELL: u32 = 64;
pub const GRID_COLS: usize = 16;
pub const GRID_ROWS: usize = 8;
pub const GRID_CELLS: usize = GRID_COLS * GRID_ROWS;

pub struct TextureSet {
    pub images: Vec<TexImage>,
    pub cluts: Vec<ClutBlock>,
    grid: Vec<Vec<u16>>,
}

impl TextureSet {
    pub fn new() -> TextureSet {
        TextureSet { images: Vec::new(), cluts: Vec::new(), grid: Vec::new() }
    }

    pub fn image_count(&self) -> usize {
        self.images.len()
    }

    pub fn clut_count(&self) -> usize {
        self.cluts.len()
    }

    // Register a TIM's CLUT block in the palette table. A
    // later block at the same (x, y) replaces the earlier
    // one: the game uploads CLUTs in order, last wins.
    fn add_clut(&mut self, tim: &crate::tm2::assets::TimImage) {
        self.add_clut_at(tim, tim.clut_x, tim.clut_y);
    }

    // Same, but at an explicit CLUT position: retail places a
    // relocated image's palette where vramUploadClut puts it,
    // not where the TIM header says it was.
    fn add_clut_at(&mut self, tim: &crate::tm2::assets::TimImage, clut_x: i32, clut_y: i32) {
        if clut_x < 0 || tim.npal == 0 || tim.per == 0 {
            return;
        }
        let block = ClutBlock { x: clut_x, y: clut_y, per: tim.per, npal: tim.npal, entries: tim.clut };
        let mut i: usize = 0;
        while i < self.cluts.len() {
            if self.cluts[i].x == block.x && self.cluts[i].y == block.y && self.cluts[i].per == block.per {
                self.cluts[i] = block;
                return;
            }
            i = i + 1;
        }
        self.cluts.push(block);
    }

    // Find the palette a prim's CLUT word selects: the block
    // whose x matches and whose y range covers want_cy.
    // Returns (block index, palette index). None when no
    // loaded TIM carries that CLUT position.
    pub fn palette_for(&self, clut: u32, bpp: u32) -> Option<(usize, usize)> {
        let want_cx = ((clut & 0x3f) * 16) as i32;
        let want_cy = (clut >> 6) as i32;
        let per = if bpp == 4 { 16 } else if bpp == 8 { 256 } else { 0 };
        if per == 0 {
            return Some((usize::MAX, 0));
        }
        let mut i: usize = 0;
        while i < self.cluts.len() {
            let b = &self.cluts[i];
            if b.x == want_cx && b.per == per && want_cy >= b.y && want_cy < b.y + b.npal as i32 {
                return Some((i, (want_cy - b.y) as usize));
            }
            i = i + 1;
        }
        None
    }

    // Index of the image containing an absolute VRAM point,
    // with the given format's bpp. None when no image
    // covers the point. With the index built, only the images
    // in the point's 64x64 cell are scanned, in set order, so
    // the first match is exactly the linear scan's; the cell
    // lists hold every image whose rect intersects the cell,
    // so any image containing the point is in its cell. Out
    // of VRAM points (ax >= 1024 or ay >= 512) use the linear
    // scan: an image may extend past the VRAM edge.
    pub fn image_at(&self, bpp: u32, ax: u32, ay: u32) -> Option<usize> {
        if self.grid.len() == GRID_CELLS && ax < (GRID_COLS as u32) * GRID_CELL && ay < (GRID_ROWS as u32) * GRID_CELL {
            let cell = ((ay / GRID_CELL) as usize) * GRID_COLS + ((ax / GRID_CELL) as usize);
            let mut k: usize = 0;
            while k < self.grid[cell].len() {
                let i = self.grid[cell][k] as usize;
                let im = &self.images[i];
                if im.bpp == bpp && ax >= im.x_px && ax < im.x_px + im.width && ay >= im.y && ay < im.y + im.height {
                    return Some(i);
                }
                k = k + 1;
            }
            return None;
        }
        let mut i: usize = 0;
        while i < self.images.len() {
            let im = &self.images[i];
            if im.bpp == bpp && ax >= im.x_px && ax < im.x_px + im.width && ay >= im.y && ay < im.y + im.height {
                return Some(i);
            }
            i = i + 1;
        }
        None
    }

    // Index of the image containing a page-relative UV, with
    // no palette check (the caller resolves the palette once
    // per triangle). Same point math as lookup().
    pub fn image_at_uv(&self, tpage: u32, u: u32, v: u32) -> Option<usize> {
        let page_x = tpage & 0xf;
        let page_y = (tpage >> 4) & 1;
        let fmt = (tpage >> 7) & 3;
        if fmt == 3 {
            return None;
        }
        let pw = page_width_px(fmt);
        let ax = page_x * pw + (u & (pw - 1));
        let ay = page_y * 256 + v;
        self.image_at(fmt_bpp(fmt), ax, ay)
    }

    // Build the spatial index over images. Call after all
    // TMS files are loaded and placed; any later add_tms /
    // place_unpositioned clears it (image_at then falls back
    // to the linear scan until build_index runs again).
    pub fn build_index(&mut self) {
        let mut grid: Vec<Vec<u16>> = Vec::new();
        let mut c: usize = 0;
        while c < GRID_CELLS {
            grid.push(Vec::new());
            c = c + 1;
        }
        let mut i: usize = 0;
        while i < self.images.len() {
            let im = &self.images[i];
            let mut x0 = (im.x_px / GRID_CELL) as usize;
            let mut x1 = ((im.x_px + im.width.saturating_sub(1)) / GRID_CELL) as usize;
            let mut y0 = (im.y / GRID_CELL) as usize;
            let mut y1 = ((im.y + im.height.saturating_sub(1)) / GRID_CELL) as usize;
            if x0 > GRID_COLS - 1 {
                x0 = GRID_COLS - 1;
            }
            if x1 > GRID_COLS - 1 {
                x1 = GRID_COLS - 1;
            }
            if y0 > GRID_ROWS - 1 {
                y0 = GRID_ROWS - 1;
            }
            if y1 > GRID_ROWS - 1 {
                y1 = GRID_ROWS - 1;
            }
            let mut cy = y0;
            while cy <= y1 {
                let mut cx = x0;
                while cx <= x1 {
                    grid[cy * GRID_COLS + cx].push(i as u16);
                    cx = cx + 1;
                }
                cy = cy + 1;
            }
            i = i + 1;
        }
        self.grid = grid;
    }

    // Append every image in one TMS file. Returns how many were
    // added. A bad magic, version, or truncated image stops the
    // load at that image; earlier images are kept.
    pub fn add_tms(&mut self, tms: &[u8]) -> usize {
        // New images invalidate the spatial index (see
        // build_index); it is rebuilt by the caller after
        // loading, and image_at falls back to the linear scan
        // until then.
        self.grid.clear();
        if tms.len() < 16 {
            return 0;
        }
        if tms[0] != TMS_MAGIC[0]
            || tms[1] != TMS_MAGIC[1]
            || tms[2] != TMS_MAGIC[2]
            || tms[3] != TMS_MAGIC[3]
        {
            return 0;
        }
        if read_u32_le(tms, 4) != DMD_VERSION {
            return 0;
        }
        let count = read_u32_le(tms, 12) as usize;
        let mut added: usize = 0;
        let mut o: usize = 16 + 4 * count;
        let mut i: usize = 0;
        while i < count {
            if o + 4 > tms.len() {
                break;
            }
            let sz = read_u32_le(tms, o) as usize;
            if sz == 0 || o + 4 + sz > tms.len() {
                break;
            }
            let tim_off = o + 4;
            if let Some(tim) = parse_tim(tms, tim_off) {
                self.add_clut(&tim);
                if tim.bpp == 4 || tim.bpp == 8 || tim.bpp == 16 {
                    let x_px = tim.vram_x * (16 / tim.bpp);
                    self.register_tim_image(&tim, tms, x_px, tim.vram_y, tim.clut_x, tim.clut_y, false);
                    added = added + 1;
                }
            }
            o = o + 4 + sz;
            i = i + 1;
        }
        added
    }

    // Register one decoded TIM at explicit VRAM positions: x_px
    // in pixels, y in rows, palette at (clut_x, clut_y). Used by
    // add_tms (TIM positions) and by the retail placement
    // simulation (computed positions). When add_clut is false the
    // caller has already registered the palette, or - for key
    // reuse - the earlier copy's palette is the one the prims
    // sample, so this image's palette must NOT be registered.
    fn register_tim_image(&mut self, tim: &crate::tm2::assets::TimImage, data: &[u8], x_px: u32, y: u32, clut_x: i32, clut_y: i32, add_clut: bool) {
        if add_clut {
            self.add_clut_at(tim, clut_x, clut_y);
        }
        let mut indices: Vec<u16> = Vec::new();
        let mut p: usize = 0;
        while p < (tim.width * tim.height) as usize {
            let x = (p as u32) % tim.width;
            let y2 = (p as u32) / tim.width;
            indices.push(tim_index(tim, data, x, y2) as u16);
            p = p + 1;
        }
        self.images.push(TexImage {
            x_px: x_px,
            y: y,
            width: tim.width,
            height: tim.height,
            bpp: tim.bpp,
            clut_x: clut_x,
            clut_y: clut_y,
            npal: tim.npal,
            per: tim.per,
            clut_count: tim.clut_count,
            clut: tim.clut,
            indices: indices,
        });
    }

    pub fn load_tms(tms: &[u8]) -> TextureSet {
        let mut set = TextureSet::new();
        set.add_tms(tms);
        set
    }

    // Place every image whose TIM header says (0,0) at the VRAM
    // position the DMD prims imply. Car TMS files carry no
    // positions (every car image on the disc says (0,0), while
    // no arena image does), so the game uploads them to runtime
    // car-slot positions; the DMD prims' TPAGEs and UV boxes are
    // the only record of those positions. For each unplaced
    // image, per (page, format) group of prim boxes, take the
    // boxes in area order and grow a union that still fits the
    // image; the best-scoring union (most prim-box area covered)
    // places the image at the union's top-left, provided the
    // rectangle does not overlap an image already placed. Boxes
    // whose u wraps the page are skipped (lookup masks u to the
    // page width, so a wrapping box is not a contiguous rect).
    // Returns how many images were placed. Images with no
    // covering box stay at (0,0) and keep the flat-colour
    // fallback.
    pub fn place_unpositioned(&mut self, boxes: &[PrimUvBox]) -> usize {
        // Moving images invalidates the spatial index, as in
        // add_tms.
        self.grid.clear();
        let n = boxes.len();
        if n == 0 || self.images.is_empty() {
            return 0;
        }
        // Per-box absolute rectangle, or skipped (ax0 > ax1).
        let mut ax0: Vec<u32> = Vec::new();
        let mut ay0: Vec<u32> = Vec::new();
        let mut ax1: Vec<u32> = Vec::new();
        let mut ay1: Vec<u32> = Vec::new();
        let mut bfmt: Vec<u32> = Vec::new();
        let mut barea: Vec<u32> = Vec::new();
        let mut bi: usize = 0;
        while bi < n {
            let b = boxes[bi];
            let page_x = b.tpage & 0xf;
            let page_y = (b.tpage >> 4) & 1;
            let fmt = (b.tpage >> 7) & 3;
            let pw = page_width_px(fmt);
            let umin = b.umin & (pw - 1);
            let umax = b.umax & (pw - 1);
            if fmt == 3 || umin > umax {
                ax0.push(0);
                ay0.push(0);
                ax1.push(0);
                ay1.push(0);
                bfmt.push(4);
                barea.push(0);
            } else {
                let x0 = page_x * pw + umin;
                let x1 = page_x * pw + umax;
                let y0 = page_y * 256 + b.vmin;
                let y1 = page_y * 256 + b.vmax;
                ax0.push(x0);
                ay0.push(y0);
                ax1.push(x1);
                ay1.push(y1);
                bfmt.push(fmt);
                barea.push((x1 - x0 + 1) * (y1 - y0 + 1));
            }
            bi = bi + 1;
        }
        let mut covered: Vec<bool> = Vec::new();
        let mut ci: usize = 0;
        while ci < n {
            covered.push(false);
            ci = ci + 1;
        }
        let mut placed: usize = 0;
        let mut ii: usize = 0;
        while ii < self.images.len() {
            if self.images[ii].x_px != 0 || self.images[ii].y != 0 {
                ii = ii + 1;
                continue;
            }
            let iw = self.images[ii].width;
            let ih = self.images[ii].height;
            let ibpp = self.images[ii].bpp;
            // Best candidate over (page_x, page_y, fmt) groups.
            let mut best_score: u32 = 0;
            let mut best_x: u32 = 0;
            let mut best_y: u32 = 0;
            let mut best_set: Vec<usize> = Vec::new();
            let mut gx: u32 = 0;
            while gx < 16 {
                let mut gy: u32 = 0;
                while gy < 2 {
                    let mut gf: u32 = 0;
                    while gf < 3 {
                        if fmt_bpp(gf) == ibpp {
                            let pw = page_width_px(gf);
                            let ox = gx * pw;
                            let oy = gy * 256;
                            // Candidate boxes in this group, not
                            // covered, fitting the image alone.
                            let mut cand: Vec<usize> = Vec::new();
                            let mut cb: usize = 0;
                            while cb < n {
                                if !covered[cb]
                                    && bfmt[cb] == gf
                                    && ax0[cb] >= ox
                                    && ax0[cb] < ox + pw
                                    && ay0[cb] >= oy
                                    && ay0[cb] < oy + 256
                                    && barea[cb] > 0
                                    && (ax1[cb] - ax0[cb] + 1) <= iw
                                    && (ay1[cb] - ay0[cb] + 1) <= ih
                                {
                                    cand.push(cb);
                                }
                                cb = cb + 1;
                            }
                            // Sort candidates by area, descending
                            // (insertion sort; no closures).
                            let mut s: usize = 1;
                            while s < cand.len() {
                                let key = cand[s];
                                let mut t: usize = s;
                                while t > 0 && barea[cand[t - 1]] < barea[key] {
                                    cand[t] = cand[t - 1];
                                    t = t - 1;
                                }
                                cand[t] = key;
                                s = s + 1;
                            }
                            // Grow a union that still fits.
                            let mut set: Vec<usize> = Vec::new();
                            let mut ux0: u32 = 0;
                            let mut uy0: u32 = 0;
                            let mut ux1: u32 = 0;
                            let mut uy1: u32 = 0;
                            let mut score: u32 = 0;
                            let mut c2: usize = 0;
                            while c2 < cand.len() {
                                let b = cand[c2];
                                let nx0 = if set.is_empty() || ax0[b] < ux0 { ax0[b] } else { ux0 };
                                let ny0 = if set.is_empty() || ay0[b] < uy0 { ay0[b] } else { uy0 };
                                let nx1 = if set.is_empty() || ax1[b] > ux1 { ax1[b] } else { ux1 };
                                let ny1 = if set.is_empty() || ay1[b] > uy1 { ay1[b] } else { uy1 };
                                if (nx1 - nx0 + 1) <= iw && (ny1 - ny0 + 1) <= ih {
                                    ux0 = nx0;
                                    uy0 = ny0;
                                    ux1 = nx1;
                                    uy1 = ny1;
                                    set.push(b);
                                    score = score + barea[b];
                                }
                                c2 = c2 + 1;
                            }
                            if !set.is_empty() && score > best_score {
                                // No overlap with an image already
                                // placed (any format: VRAM is one
                                // surface).
                                let rx1 = ux0 + iw - 1;
                                let ry1 = uy0 + ih - 1;
                                let mut clash = false;
                                let mut oj: usize = 0;
                                while oj < self.images.len() {
                                    if oj != ii {
                                        let o = &self.images[oj];
                                        // Only placed images count:
                                        // unplaced ones still sit
                                        // at (0,0) and will move.
                                        let o_placed = o.x_px != 0 || o.y != 0 || oj < ii;
                                        if o_placed
                                            && ux0 < o.x_px + o.width
                                            && rx1 >= o.x_px
                                            && uy0 < o.y + o.height
                                            && ry1 >= o.y
                                        {
                                            clash = true;
                                        }
                                    }
                                    oj = oj + 1;
                                }
                                if !clash {
                                    best_score = score;
                                    best_x = ux0;
                                    best_y = uy0;
                                    best_set = set;
                                }
                            }
                        }
                        gf = gf + 1;
                    }
                    gy = gy + 1;
                }
                gx = gx + 1;
            }
            if best_score > 0 {
                self.images[ii].x_px = best_x;
                self.images[ii].y = best_y;
                let mut s2: usize = 0;
                while s2 < best_set.len() {
                    covered[best_set[s2]] = true;
                    s2 = s2 + 1;
                }
                placed = placed + 1;
            }
            ii = ii + 1;
        }
        placed
    }

    // Resolve a page-relative UV to an image, a UV inside it,
    // and the palette to sample it with. tpage is the full
    // TPAGE word; clut is the packed CLUT. Returns None when
    // no image in the set contains the point, or when no
    // loaded CLUT block carries the prim's CLUT position.
    // The image is found by position alone and the palette
    // by CLUT position alone: they need not belong to the
    // same TIM. 16bpp images have no CLUT and sample with
    // clut index usize::MAX, palette 0.
    pub fn lookup(&self, tpage: u32, clut: u32, u: u32, v: u32) -> Option<(usize, u32, u32, usize, usize)> {
        let page_x = tpage & 0xf;
        let page_y = (tpage >> 4) & 1;
        let fmt = (tpage >> 7) & 3;
        if fmt == 3 {
            return None;
        }
        let pw = page_width_px(fmt);
        let ox = page_x * pw;
        let oy = page_y * 256;
        // The UV wraps within the page: an 8bpp page is 128
        // pixels wide and a 16bpp page 64, while the UV is a
        // full byte, so u values past the page width fetch
        // from the start of the page again (the GPU masks u
        // to the page width). Without this, u >= pw lands in
        // the next page's image or in empty VRAM.
        let u = u & (pw - 1);
        let ax = ox + u;
        let ay = oy + v;
        let want_bpp = fmt_bpp(fmt);
        let (clut_idx, pal) = match self.palette_for(clut, want_bpp) {
            Some(p) => p,
            None => return None,
        };
        match self.image_at(want_bpp, ax, ay) {
            Some(i) => {
                let im = &self.images[i];
                Some((i, ax - im.x_px, ay - im.y, clut_idx, pal))
            }
            None => None,
        }
    }

    // Does any image in the set contain this page-relative UV
    // (page and format match, point inside the image), ignoring
    // the CLUT? Used by --texstat to classify lookup failures
    // as position failures vs palette failures.
    pub fn point_hits(&self, tpage: u32, u: u32, v: u32) -> bool {
        let page_x = tpage & 0xf;
        let page_y = (tpage >> 4) & 1;
        let fmt = (tpage >> 7) & 3;
        if fmt == 3 {
            return false;
        }
        let pw = page_width_px(fmt);
        // UV wraps within the page (see lookup).
        let ax = page_x * pw + (u & (pw - 1));
        let ay = page_y * 256 + v;
        let want_bpp = fmt_bpp(fmt);
        let mut i: usize = 0;
        while i < self.images.len() {
            let im = &self.images[i];
            if im.bpp == want_bpp
                && ax >= im.x_px
                && ax < im.x_px + im.width
                && ay >= im.y
                && ay < im.y + im.height
            {
                return true;
            }
            i = i + 1;
        }
        false
    }

    // Texel as a 15-bit colour through palette `pal` of CLUT
    // block `clut_idx` (usize::MAX for 16bpp, which has no
    // CLUT). Out of range returns black.
    pub fn sample(&self, idx: usize, u: u32, v: u32, clut_idx: usize, pal: usize) -> u16 {
        if idx >= self.images.len() {
            return 0;
        }
        let im = &self.images[idx];
        if u >= im.width || v >= im.height {
            return 0;
        }
        let raw = im.indices[(v * im.width + u) as usize] as usize;
        if im.bpp == 16 {
            return raw as u16;
        }
        if clut_idx >= self.cluts.len() {
            return 0;
        }
        let b = &self.cluts[clut_idx];
        let slot = pal * b.per + raw;
        if slot < b.npal * b.per {
            b.entries[slot]
        } else {
            0
        }
    }

    // Texel at an absolute VRAM position for a prim's TPAGE
    // and CLUT: find the image covering the point (any tile
    // of a multi-tile texture) and sample it through the
    // prim's palette. Returns black when the point is in no
    // image or the palette is not loaded.
    pub fn sample_at(&self, tpage: u32, clut: u32, ax: u32, ay: u32) -> u16 {
        let fmt = (tpage >> 7) & 3;
        if fmt == 3 {
            return 0;
        }
        let bpp = fmt_bpp(fmt);
        let (clut_idx, pal) = match self.palette_for(clut, bpp) {
            Some(p) => p,
            None => return 0,
        };
        match self.image_at(bpp, ax, ay) {
            Some(i) => {
                let im = &self.images[i];
                self.sample(i, ax - im.x_px, ay - im.y, clut_idx, pal)
            }
            None => 0,
        }
    }
}

// ---- Retail texture placement simulation ---------------------------
// vramPlaceTexture (801209E8) + vramUploadClut (80120D3C), from
// TEXTURE_BANKS.md / FILE_FORMATS.md. place_unpositioned is a
// UV-cluster heuristic: it puts each image where the arena's
// prims happen to sample it. Retail instead loads the arena TMS
// at its TIM positions, then each car's TMS in car-select order,
// with key reuse (bitmapFindRecord) and a two-pass free-space
// scan against a 1-bit-per-texel VRAM occupancy map. This
// simulation exists to answer whether the 91% texstat ceiling
// is a real runtime VRAM-sharing limit or a heuristic artifact:
// if the retail simulation resolves more prims than the
// heuristic, the renderer should use it.
//
// Coordinates here are retail VRAM columns: pixel x is column
// * (16/bpp), so an image's width in columns is width_px * bpp
// / 16. Pixel rows are pixel rows (y in rows). CLUT x is in
// 16-bit entries per row, like the TIM header.

pub const VRAM_COLS: u32 = 1024;
pub const VRAM_ROWS: u32 = 512;
pub const VRAM_WORDS: usize = 8192; // 1024*512 bits / 64

pub struct VramRecord {
    pub key: u32,
    pub page: u32,
    pub x: u32, // pixel-rect x, in 16-bit columns
    pub y: u32, // pixel-rect y, in pixel rows
    pub clut_x: i32,
    pub clut_y: i32,
}

// Manual Clone / Copy / Debug / PartialEq impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for VramRecord {
    fn clone(&self) -> Self {
        Self { key: self.key.clone(), page: self.page.clone(), x: self.x.clone(), y: self.y.clone(), clut_x: self.clut_x.clone(), clut_y: self.clut_y.clone() }
    }
}

impl Copy for VramRecord {}

impl PartialEq for VramRecord {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key && self.page == other.page && self.x == other.x && self.y == other.y && self.clut_x == other.clut_x && self.clut_y == other.clut_y
    }
}

impl fmt::Debug for VramRecord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("VramRecord")
            .field("key", &self.key)
            .field("page", &self.page)
            .field("x", &self.x)
            .field("y", &self.y)
            .field("clut_x", &self.clut_x)
            .field("clut_y", &self.clut_y)
            .finish()
    }
}


pub struct VramMap {
    bits: [u64; VRAM_WORDS],
    records: Vec<VramRecord>,
}

impl VramMap {
    pub fn new() -> VramMap {
        let mut m = VramMap { bits: [0; VRAM_WORDS], records: Vec::new() };
        // bitmapInit pre-marks the frame buffers, the font block
        // and the two scratch rects (TEXTURE_BANKS.md 1.2).
        m.mark_rect(0, 0, 640, 256);
        m.mark_rect(960, 256, 64, 32);
        m.mark_rect(960, 288, 64, 128);
        m.mark_rect(960, 416, 32, 96);
        m
    }
    fn bit_index(x: u32, y: u32) -> usize { (y as usize) * (VRAM_COLS as usize) + (x as usize) }
    pub fn is_free(&self, x: u32, y: u32) -> bool {
        if x >= VRAM_COLS || y >= VRAM_ROWS { return false; }
        let i = VramMap::bit_index(x, y);
        (self.bits[i >> 6] >> (i & 63)) & 1 == 0
    }
    pub fn mark_rect(&mut self, x: u32, y: u32, w: u32, h: u32) {
        let mut yy = y;
        while yy < y + h && yy < VRAM_ROWS {
            let mut xx = x;
            while xx < x + w && xx < VRAM_COLS {
                let i = VramMap::bit_index(xx, yy);
                self.bits[i >> 6] |= 1u64 << (i & 63);
                xx = xx + 1;
            }
            yy = yy + 1;
        }
    }
    pub fn find_record(&self, key: u32) -> Option<VramRecord> {
        let mut i = 0;
        while i < self.records.len() {
            if self.records[i].key == key { return Some(self.records[i]); }
            i = i + 1;
        }
        None
    }
    pub fn add_record(&mut self, r: VramRecord) { self.records.push(r); }
    pub fn record_count(&self) -> usize { self.records.len() }
    // vramPlaceTexture pixel scan: lower half only (py = 256),
    // pass 0 starts px at 960, pass 1 at 0; px steps 256. The
    // nesting is x outside y (screen_deathmatch_result.c):
    // each column is tried top to bottom before the next
    // column. The spot test is the top-left texel only
    // (bitmapIsFreeXY); the whole rect is then marked used.
    pub fn place_pixels(&mut self, w: u32, h: u32) -> Option<(u32, u32)> {
        if w == 0 || h == 0 || w > VRAM_COLS || h > VRAM_ROWS { return None; }
        let mut pass = 0u32;
        while pass < 2 {
            let px0 = if pass == 0 { 960 } else { 0 };
            let mut px = px0;
            while px < VRAM_COLS {
                let mut x = px;
                while x < px + 256 && x < VRAM_COLS {
                    let mut y = 256;
                    while y < VRAM_ROWS {
                        if self.is_free(x, y) {
                            self.mark_rect(x, y, w, h);
                            return Some((x, y));
                        }
                        y = y + h;
                    }
                    x = x + w;
                }
                px = px + 256;
            }
            pass = pass + 1;
        }
        None
    }
    // vramUploadClut scan: py 0 and 256, px 0/256/512/768, y
    // step h (1), x step w. Same top-left test.
    pub fn place_clut(&mut self, w: u32) -> Option<(u32, u32)> {
        if w == 0 || w > VRAM_COLS { return None; }
        let h = 1u32;
        let mut py = 0u32;
        while py < VRAM_ROWS {
            let mut px = 0u32;
            while px < VRAM_COLS {
                let mut y = py;
                while y < py + 256 && y < VRAM_ROWS {
                    let mut x = px;
                    while x < px + 256 && x < VRAM_COLS {
                        if self.is_free(x, y) {
                            self.mark_rect(x, y, w, h);
                            return Some((x, y));
                        }
                        x = x + w;
                    }
                    y = y + h;
                }
                px = px + 256;
            }
            py = py + 256;
        }
        None
    }
}

fn tms_cols_for(tim: &crate::tm2::assets::TimImage) -> u32 {
    if tim.bpp == 4 { tim.width / 4 } else if tim.bpp == 8 { tim.width / 2 } else { tim.width }
}

fn tms_fmt(tim: &crate::tm2::assets::TimImage) -> u32 {
    if tim.bpp == 4 { 0 } else if tim.bpp == 8 { 1 } else { 2 }
}

fn tms_page(x_cols: u32, y: u32, fmt: u32) -> u32 {
    // GetTPage(mode, 0, x, y) & 0x1F: page bits 0..3 are x/64,
    // bit 4 is y/256, bits 7..8 are the format.
    (x_cols / 64) | ((y / 256) << 4) | (fmt << 7)
}

pub struct CarPlaceStats {
    pub images: usize,
    pub reused: usize,
    pub placed: usize,
    pub failed: usize,
    // One slot per TMS image in load order: the VramRecord the
    // image sits at (the reused record on a key hit), or None
    // when the image was never placed. modelRemapTextures
    // indexes this by the prim's stored tpage low 5 bits.
    pub slots: Vec<Option<VramRecord>>,
}

// Manual Clone / Debug / Default impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for CarPlaceStats {
    fn clone(&self) -> Self {
        Self { images: self.images.clone(), reused: self.reused.clone(), placed: self.placed.clone(), failed: self.failed.clone(), slots: self.slots.clone() }
    }
}

impl fmt::Debug for CarPlaceStats {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CarPlaceStats")
            .field("images", &self.images)
            .field("reused", &self.reused)
            .field("placed", &self.placed)
            .field("failed", &self.failed)
            .field("slots", &self.slots)
            .finish()
    }
}

impl Default for CarPlaceStats {
    fn default() -> Self {
        Self { images: Default::default(), reused: Default::default(), placed: Default::default(), failed: Default::default(), slots: Default::default() }
    }
}


impl TextureSet {
    // Walk a TMS file the same way add_tms does, but place each
    // image at its TIM position and mark its pixel + CLUT rects
    // used in the VRAM map, exactly like retail's
    // bitmapRegisterTim for the arena. Returns how many images
    // were loaded.
    pub fn load_arena_tms(&mut self, tms: &[u8], vram: &mut VramMap) -> usize {
        if tms.len() < 16 { return 0; }
        if tms[0] != TMS_MAGIC[0] || tms[1] != TMS_MAGIC[1] || tms[2] != TMS_MAGIC[2] || tms[3] != TMS_MAGIC[3] { return 0; }
        if read_u32_le(tms, 4) != DMD_VERSION { return 0; }
        let count = read_u32_le(tms, 12) as usize;
        let mut loaded: usize = 0;
        let mut o: usize = 16 + 4 * count;
        let mut i: usize = 0;
        while i < count {
            if o + 4 > tms.len() { break; }
            let sz = read_u32_le(tms, o) as usize;
            if sz == 0 || o + 4 + sz > tms.len() { break; }
            let key = read_u32_le(tms, 16 + 4 * i);
            let tim_off = o + 4;
            if let Some(tim) = parse_tim(tms, tim_off) {
                if tim.bpp == 4 || tim.bpp == 8 || tim.bpp == 16 {
                    let w_cols = tms_cols_for(&tim);
                    vram.mark_rect(tim.vram_x, tim.vram_y, w_cols, tim.height);
                    if tim.bpp != 16 && tim.clut_count > 0 && tim.clut_x >= 0 {
                        let cw = if tim.bpp == 4 { 16 } else { 256 };
                        vram.mark_rect(tim.clut_x as u32, tim.clut_y as u32, cw, 1);
                    }
                    let x_px = tim.vram_x * (16 / tim.bpp);
                    self.register_tim_image(&tim, tms, x_px, tim.vram_y, tim.clut_x, tim.clut_y, true);
                    vram.add_record(VramRecord {
                        key: key,
                        page: tms_page(tim.vram_x, tim.vram_y, tms_fmt(&tim)),
                        x: tim.vram_x,
                        y: tim.vram_y,
                        clut_x: tim.clut_x,
                        clut_y: tim.clut_y,
                    });
                    loaded = loaded + 1;
                }
            }
            o = o + 4 + sz;
            i = i + 1;
        }
        loaded
    }

    // Load one car's TMS the retail way: key reuse first
    // (bitmapFindRecord - the image sits exactly where the
    // earlier copy sits, palette included, so this image's
    // CLUT is NOT registered), else the pixel scan plus the
    // CLUT scan. An image neither reused nor placed stays out
    // of the set entirely: retail prints "Relocatable texture
    // not loaded" and the prims that sample it fall back to
    // flat colour. Returns per-file placement counts.
    pub fn place_car_tms(&mut self, tms: &[u8], vram: &mut VramMap) -> CarPlaceStats {
        let mut stats = CarPlaceStats::default();
        if tms.len() < 16 { return stats; }
        if tms[0] != TMS_MAGIC[0] || tms[1] != TMS_MAGIC[1] || tms[2] != TMS_MAGIC[2] || tms[3] != TMS_MAGIC[3] { return stats; }
        if read_u32_le(tms, 4) != DMD_VERSION { return stats; }
        let count = read_u32_le(tms, 12) as usize;
        let mut o: usize = 16 + 4 * count;
        let mut i: usize = 0;
        while i < count {
            if o + 4 > tms.len() { break; }
            let sz = read_u32_le(tms, o) as usize;
            if sz == 0 || o + 4 + sz > tms.len() { break; }
            let key = read_u32_le(tms, 16 + 4 * i);
            let tim_off = o + 4;
            if let Some(tim) = parse_tim(tms, tim_off) {
                if tim.bpp == 4 || tim.bpp == 8 || tim.bpp == 16 {
                    stats.images = stats.images + 1;
                    if let Some(rec) = vram.find_record(key) {
                        let x_px = rec.x * (16 / tim.bpp);
                        self.register_tim_image(&tim, tms, x_px, rec.y, rec.clut_x, rec.clut_y, false);
                        stats.slots.push(Some(rec));
                        stats.reused = stats.reused + 1;
                    } else {
                        let w_cols = tms_cols_for(&tim);
                        let slot = vram.place_pixels(w_cols, tim.height);
                        let cslot: Option<(i32, i32)> = if tim.bpp == 16 || tim.clut_count == 0 {
                            Some((tim.clut_x, tim.clut_y))
                        } else {
                            match vram.place_clut(if tim.bpp == 4 { 16 } else { 256 }) {
                                Some((cx, cy)) => Some((cx as i32, cy as i32)),
                                None => None,
                            }
                        };
                        match (slot, cslot) {
                            (Some((x, y)), Some((cx, cy))) => {
                                let x_px = x * (16 / tim.bpp);
                                self.register_tim_image(&tim, tms, x_px, y, cx, cy, true);
                                let rec = VramRecord {
                                    key: key,
                                    page: tms_page(x, y, tms_fmt(&tim)),
                                    x: x,
                                    y: y,
                                    clut_x: cx,
                                    clut_y: cy,
                                };
                                vram.add_record(rec);
                                stats.slots.push(Some(rec));
                                stats.placed = stats.placed + 1;
                            }
                            _ => {
                                stats.slots.push(None);
                                stats.failed = stats.failed + 1;
                            }
                        }
                    }
                } else {
                    // A TIM the port cannot sample still
                    // occupies its slot column in retail.
                    stats.slots.push(None);
                }
            }
            o = o + 4 + sz;
            i = i + 1;
        }
        stats
    }
}


