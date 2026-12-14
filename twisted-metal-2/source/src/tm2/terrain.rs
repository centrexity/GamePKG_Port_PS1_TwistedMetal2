use core::fmt;

// Arena terrain data, in pure Rust. An arena's terrain is three
// files in TERRAIN/ on the disc, loaded by arenaLoad<Name> in the
// original (see reference/OpenTM2 docs/ARENA_LOADING.md and
// src/mods/mod_arena.c):
//   X.PTS  - route points for computer cars, at most 140 points,
//            24 bytes each, 3360 bytes total. First 8 bytes of a
//            record are x and z as i32 fixed-point world coords;
//            the remaining 16 bytes are packed route metadata
//            (next-point indices, flags, section refs), not a
//            plain height: a route point's height comes from the
//            RMP surfaces below.
//   X.GRP  - sections, 6036 bytes, at most 35 sections. Layout
//            DECODED 2026-11-29 from F_800EFF34 (the section
//            lookup, /tmp/recomp_gen/funcs_02.c) and verified on
//            disc (route-point coverage 100% on all 8 arenas with
//            records at +12 and widths at +432; see --grp):
//            +0    header, 3 x i32 (first always 0)
//            +12   sections[35], 12 bytes each: x i32, z i32,
//                  floor_y i32 (the section's floor height; the
//                  lookup only matches a car at y > floor_y - 80)
//            +432  width[35] i32 (section extent along its local u)
//            +572  depth[35] i32 (extent along its local v)
//            +712  dir_sin[35] i16 (12-bit fixed, rotation)
//            +782  dir_cos[35] i16 (12-bit fixed, rotation)
//            +852  next_node[35][35] s8: the exit route point in
//                  my section toward a target's section (-1 none)
//            +2077 next_sect[35][35] s8: the section after mine
//                  on that way (0..34)
//            +3302 speed[35][35] s8: per section-pair speeds
//                  (PARIS rows run 90..114; FWY mostly 65 in
//                  column 1; exact use by the AI is unconfirmed)
//            +4527 f0[35] u8: 87 (0x57) for almost every
//                  in-count section on disc; PARIS 19,20 are
//                  43, PARIS 21 is 31. No reader found in the
//                  recompiled code; semantics unconfirmed.
//            +4562 rotated[35] u8: 1 when the section is rotated
//                  (its local axes use dir_sin/dir_cos).
//                  Only PARIS has any: sections 3,4,6,7,11,12.
//                  (The decomp's TM2Track calls 4562..4667
//                  rot[105]; only the first 35 are the rotated
//                  flags, the rest are f2/f3 below.)
//            +4597 f2[35] u8: mostly 1, some 0 (FWY sect 1;
//                  DISH 1-4; PARIS 13,15; ROOF 12,19; ICE
//                  29,30,33; HKONG 0,1). No reader found.
//            +4632 f3[35] u8: varies per section (FWY 6,15;
//                  PARIS 0-18; LAVA 0,9,12; ROOF all; ICE all;
//                  SWAMP none; HKONG 0,1,2,9,19-24; DEN 0,2;
//                  SROOF all). No reader found.
//            +4667 shape[35] u8: 0 rectangle, 1 trapezoid,
//                  2 right triangle (see section_at). ICE is
//                  33 trapezoids + 2 rectangles, DEN 4 + 3,
//                  PARIS 6 triangles, the rest all rectangles.
//            +4702 rem[1318] u8: uninterpreted tail. NOT a
//                  35x38 matrix of values 0..3 (that was a
//                  guess, and the old offset 4690 overlapped
//                  shape[23..35]): across the disc the bytes
//                  run 0..220, 131 distinct values, mostly 0
//                  with multiples of 10 (60, 30, 50, 120, 90)
//                  next — possibly another per-section table.
//                  No reader found; semantics unconfirmed.
//            +6020 gap[12] u8: zero except ICE and DEN, which
//                  share identical bytes [39,96,86,27,27,90,
//                  62,75,62,75,149,0]. Unconfirmed.
//            +6032 count u8 (see below); +6033..6036 zero.
//            +6032 count u8: sections the game searches
//                  (FWY 19, DISH 12, PARIS 22, LAVA 23, ROOF 24,
//                  ICE 35, HKONG 25, SWAMP 2, CYB 2, SROOF 14,
//                  DEN 7). Slots past the count hold stale data.
//                  Counts confirmed against the decomp loader
//                  immediates (TM2-Decomp terrain_load_presets.c:
//                  LOAD_GRP(19/12/35/23/22/25/24/7/2/2/14)).
//                  Layout cross-checked against the decomp's
//                  TM2Track struct (car_wheel_sway.c: object at
//                  801A9854, pos/w/l/sn/cs/rot/shape/count) and
//                  the recompiled F_800EFF34 reader (count at
//                  base+6032, x/z at +12+12i, width +432+4i,
//                  sin +712+2i, cos +782+2i, rot +4562+i,
//                  shape +4667+i). The next_node / next_sect /
//                  speed tables are parsed and validated by
//                  --grp but the port's AI does not consult
//                  them yet (it follows PTS route points).
//            Height lookup still uses the RMP surfaces directly;
//            the GRP sections are the AI's route sections.
//   X.RMP  - surfaces, 6300 bytes, 225 surfaces of 28 bytes each.
//            Hong Kong has 2 extra surfaces (surfaces_extra).
//            Record layout VERIFIED against the disc 2026-11-29:
//            14 x i16: [0] kind, [1] -1 link, [2],[3] corner 1
//            (x,z), [4],[5] slope direction (12-bit fixed),
//            [6..9] four corner heights, [10] corner 2 x,
//            [11] -1/0, [12] corner 2 z, [13] -1/0. Corner
//            heights are ordered (x0,z0), (x1,z0), (x0,z1),
//            (x1,z1): across the disc 1683 surfaces are flat,
//            522 vary only along z (h0==h1, h2==h3), 142 only
//            along x (h0==h2, h1==h3), the rest are bilinear
//            patches (ramps, banked turns). All-zero records are
//            unused padding: ROOF uses only 26 of 225.
//            Route-point coverage of the corner-rectangle model
//            (a route point counts when it lies inside some
//            surface rectangle): LAVA 93/93, HKONG 97/138,
//            FWY 53/78, ROOF 48/101. Uncovered points are jump
//            and air points between roofs, points over streets
//            with no surface, and points on rotated kind-2 ramps
//            whose axis-aligned rectangle does not contain them.
//            Height at a point is the bilinear height of the
//            TOPMOST surface containing it (roofs over streets).
//            Kind semantics (0, 1, 2, 256, 257, 258) are NOT yet
//            settled; all kinds are used for height here.
// No file is opened here. Callers supply the bytes, read from the
// disc only through GamePKG ROM grants (in a package) or from the
// local disc image (in the dev launcher). The .DA files are NOT
// arena data: they are CD-DA music tracks, one per audio track
// (reference/OpenTM2 src/runtime/cd_audio.c). Arena data is
// DMD/TMS + TERRAIN only.

pub const PTS_MAX_POINTS: usize = 140;
pub const PTS_RECORD: usize = 24;
pub const PTS_SIZE: usize = 3360;
pub const GRP_SIZE: usize = 6036;
pub const GRP_MAX_SECTIONS: usize = 35;
pub const RMP_MAX_SURFACES: usize = 225;
pub const RMP_RECORD: usize = 28;
pub const RMP_SIZE: usize = 6300;

pub struct RoutePoint {
    pub x: i32,
    pub z: i32,
}

// Manual Clone / Copy / Debug / PartialEq impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for RoutePoint {
    fn clone(&self) -> Self {
        Self { x: self.x.clone(), z: self.z.clone() }
    }
}

impl Copy for RoutePoint {}

impl PartialEq for RoutePoint {
    fn eq(&self, other: &Self) -> bool {
        self.x == other.x && self.z == other.z
    }
}

impl fmt::Debug for RoutePoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RoutePoint")
            .field("x", &self.x)
            .field("z", &self.z)
            .finish()
    }
}


pub struct Surface {
    pub kind: u16,
    pub index: usize,
    pub x0: i32,
    pub z0: i32,
    pub x1: i32,
    pub z1: i32,
    pub heights: [i32; 4],
    pub gradient: [i16; 2],
}

// Manual Clone / Copy / Debug / PartialEq impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for Surface {
    fn clone(&self) -> Self {
        Self { kind: self.kind.clone(), index: self.index.clone(), x0: self.x0.clone(), z0: self.z0.clone(), x1: self.x1.clone(), z1: self.z1.clone(), heights: self.heights.clone(), gradient: self.gradient.clone() }
    }
}

impl Copy for Surface {}

impl PartialEq for Surface {
    fn eq(&self, other: &Self) -> bool {
        self.kind == other.kind && self.index == other.index && self.x0 == other.x0 && self.z0 == other.z0 && self.x1 == other.x1 && self.z1 == other.z1 && self.heights == other.heights && self.gradient == other.gradient
    }
}

impl fmt::Debug for Surface {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Surface")
            .field("kind", &self.kind)
            .field("index", &self.index)
            .field("x0", &self.x0)
            .field("z0", &self.z0)
            .field("x1", &self.x1)
            .field("z1", &self.z1)
            .field("heights", &self.heights)
            .field("gradient", &self.gradient)
            .finish()
    }
}


pub fn read_i32_le(data: &[u8], offset: usize) -> i32 {
    if offset + 4 > data.len() {
        return 0;
    }
    i32::from_le_bytes([data[offset], data[offset + 1], data[offset + 2], data[offset + 3]])
}

pub fn read_i16_le(data: &[u8], offset: usize) -> i16 {
    if offset + 2 > data.len() {
        return 0;
    }
    i16::from_le_bytes([data[offset], data[offset + 1]])
}

pub fn read_u16_le(data: &[u8], offset: usize) -> u16 {
    if offset + 2 > data.len() {
        return 0;
    }
    u16::from_le_bytes([data[offset], data[offset + 1]])
}

pub fn parse_route_point(data: &[u8], index: usize) -> Option<RoutePoint> {
    let off = index * PTS_RECORD;
    if off + PTS_RECORD > data.len() {
        return None;
    }
    let x = read_i32_le(data, off);
    let z = read_i32_le(data, off + 4);
    if x == 0 && z == 0 {
        return None;
    }
    Some(RoutePoint { x: x, z: z })
}

pub fn route_point_count(data: &[u8]) -> usize {
    let mut count: usize = 0;
    let mut i: usize = 0;
    while i < PTS_MAX_POINTS {
        if parse_route_point(data, i).is_some() {
            count = count + 1;
        }
        i = i + 1;
    }
    count
}

fn empty_surface() -> Surface {
    Surface { kind: 0, index: 0, x0: 0, z0: 0, x1: 0, z1: 0, heights: [0, 0, 0, 0], gradient: [0, 0] }
}

pub fn parse_surface(data: &[u8], index: usize) -> Option<Surface> {
    let off = index * RMP_RECORD;
    if off + RMP_RECORD > data.len() {
        return None;
    }
    let kind = read_u16_le(data, off);
    let cx1 = read_i16_le(data, off + 4) as i32;
    let cz1 = read_i16_le(data, off + 6) as i32;
    let cx2 = read_i16_le(data, off + 20) as i32;
    let cz2 = read_i16_le(data, off + 24) as i32;
    let mut x0 = cx1;
    let mut x1 = cx2;
    if x0 > x1 {
        x0 = cx2;
        x1 = cx1;
    }
    let mut z0 = cz1;
    let mut z1 = cz2;
    if z0 > z1 {
        z0 = cz2;
        z1 = cz1;
    }
    let heights = [
        read_i16_le(data, off + 12) as i32,
        read_i16_le(data, off + 14) as i32,
        read_i16_le(data, off + 16) as i32,
        read_i16_le(data, off + 18) as i32,
    ];
    Some(Surface {
        kind: kind,
        index: index,
        x0: x0,
        z0: z0,
        x1: x1,
        z1: z1,
        heights: heights,
        gradient: [read_i16_le(data, off + 8), read_i16_le(data, off + 10)],
    })
}

pub fn surface_is_used(s: &Surface) -> bool {
    s.kind != 0 || s.x0 != 0 || s.z0 != 0 || s.x1 != 0 || s.z1 != 0 || s.heights[0] != 0 || s.heights[1] != 0 || s.heights[2] != 0 || s.heights[3] != 0
}

pub fn grp_valid(data: &[u8]) -> bool {
    data.len() == GRP_SIZE
}

pub const GRP_SECTION_OFF: usize = 12;
pub const GRP_WIDTH_OFF: usize = 432;
pub const GRP_DEPTH_OFF: usize = 572;
pub const GRP_DIR_SIN_OFF: usize = 712;
pub const GRP_DIR_COS_OFF: usize = 782;
pub const GRP_NEXT_NODE_OFF: usize = 852;
pub const GRP_NEXT_SECT_OFF: usize = 2077;
pub const GRP_SPEED_OFF: usize = 3302;
pub const GRP_F0_OFF: usize = 4527;
pub const GRP_ROT_OFF: usize = 4562;
pub const GRP_F2_OFF: usize = 4597;
pub const GRP_F3_OFF: usize = 4632;
pub const GRP_SHAPE_OFF: usize = 4667;
pub const GRP_REM_OFF: usize = 4702;
pub const GRP_COUNT_OFF: usize = 6032;

pub struct Section {
    pub x: i32,
    pub z: i32,
    pub floor_y: i32,
    pub width: i32,
    pub depth: i32,
    pub sin: i16,
    pub cos: i16,
    pub rotated: bool,
    pub shape: u8,
    pub f0: u8,
    pub f2: u8,
    pub f3: u8,
}

// Manual Clone / Copy / Debug / PartialEq impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for Section {
    fn clone(&self) -> Self {
        Self { x: self.x.clone(), z: self.z.clone(), floor_y: self.floor_y.clone(), width: self.width.clone(), depth: self.depth.clone(), sin: self.sin.clone(), cos: self.cos.clone(), rotated: self.rotated.clone(), shape: self.shape.clone(), f0: self.f0.clone(), f2: self.f2.clone(), f3: self.f3.clone() }
    }
}

impl Copy for Section {}

impl PartialEq for Section {
    fn eq(&self, other: &Self) -> bool {
        self.x == other.x && self.z == other.z && self.floor_y == other.floor_y && self.width == other.width && self.depth == other.depth && self.sin == other.sin && self.cos == other.cos && self.rotated == other.rotated && self.shape == other.shape && self.f0 == other.f0 && self.f2 == other.f2 && self.f3 == other.f3
    }
}

impl fmt::Debug for Section {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Section")
            .field("x", &self.x)
            .field("z", &self.z)
            .field("floor_y", &self.floor_y)
            .field("width", &self.width)
            .field("depth", &self.depth)
            .field("sin", &self.sin)
            .field("cos", &self.cos)
            .field("rotated", &self.rotated)
            .field("shape", &self.shape)
            .field("f0", &self.f0)
            .field("f2", &self.f2)
            .field("f3", &self.f3)
            .finish()
    }
}


fn empty_section() -> Section {
    Section { x: 0, z: 0, floor_y: 0, width: 0, depth: 0, sin: 0, cos: 4096, rotated: false, shape: 0, f0: 0, f2: 0, f3: 0 }
}

pub struct Grp {
    pub sections: [Section; GRP_MAX_SECTIONS],
    pub count: usize,
    pub next_node: [[i8; GRP_MAX_SECTIONS]; GRP_MAX_SECTIONS],
    pub next_sect: [[i8; GRP_MAX_SECTIONS]; GRP_MAX_SECTIONS],
    pub speed: [[i8; GRP_MAX_SECTIONS]; GRP_MAX_SECTIONS],
    pub rem: [u8; 1318],
}

// Manual Clone / Debug impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for Grp {
    fn clone(&self) -> Self {
        Self { sections: self.sections.clone(), count: self.count.clone(), next_node: self.next_node.clone(), next_sect: self.next_sect.clone(), speed: self.speed.clone(), rem: self.rem.clone() }
    }
}

impl fmt::Debug for Grp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Grp")
            .field("sections", &self.sections)
            .field("count", &self.count)
            .field("next_node", &self.next_node)
            .field("next_sect", &self.next_sect)
            .field("speed", &self.speed)
            .field("rem", &self.rem)
            .finish()
    }
}


pub fn new_grp() -> Grp {
    Grp { sections: [empty_section(); GRP_MAX_SECTIONS], count: 0, next_node: [[-1; GRP_MAX_SECTIONS]; GRP_MAX_SECTIONS], next_sect: [[0; GRP_MAX_SECTIONS]; GRP_MAX_SECTIONS], speed: [[0; GRP_MAX_SECTIONS]; GRP_MAX_SECTIONS], rem: [0; 1318] }
}

fn read_i8(data: &[u8], offset: usize) -> i8 {
    if offset >= data.len() {
        return 0;
    }
    data[offset] as i8
}

// Sections the game searches: the count byte at +6032,
// clamped to 1..35. A zero count falls back to the number of
// sections with a positive width and depth.
pub fn grp_section_count(data: &[u8]) -> usize {
    if data.len() != GRP_SIZE {
        return 0;
    }
    let c = data[GRP_COUNT_OFF] as usize;
    if c >= 1 && c <= GRP_MAX_SECTIONS {
        return c;
    }
    let mut used: usize = 0;
    let mut i: usize = 0;
    while i < GRP_MAX_SECTIONS {
        let w = read_i32_le(data, GRP_WIDTH_OFF + i * 4);
        let d = read_i32_le(data, GRP_DEPTH_OFF + i * 4);
        if w > 0 && d > 0 {
            used = used + 1;
        }
        i = i + 1;
    }
    used
}

pub fn parse_grp(data: &[u8]) -> Option<Grp> {
    if data.len() != GRP_SIZE {
        return None;
    }
    let mut g = new_grp();
    g.count = grp_section_count(data);
    let mut i: usize = 0;
    while i < GRP_MAX_SECTIONS {
        let off = GRP_SECTION_OFF + i * 12;
        g.sections[i] = Section {
            x: read_i32_le(data, off),
            z: read_i32_le(data, off + 4),
            floor_y: read_i32_le(data, off + 8),
            width: read_i32_le(data, GRP_WIDTH_OFF + i * 4),
            depth: read_i32_le(data, GRP_DEPTH_OFF + i * 4),
            sin: read_i16_le(data, GRP_DIR_SIN_OFF + i * 2),
            cos: read_i16_le(data, GRP_DIR_COS_OFF + i * 2),
            rotated: data[GRP_ROT_OFF + i] != 0,
            shape: data[GRP_SHAPE_OFF + i],
            f0: data[GRP_F0_OFF + i],
            f2: data[GRP_F2_OFF + i],
            f3: data[GRP_F3_OFF + i],
        };
        let mut j: usize = 0;
        while j < GRP_MAX_SECTIONS {
            g.next_node[i][j] = read_i8(data, GRP_NEXT_NODE_OFF + i * GRP_MAX_SECTIONS + j);
            g.next_sect[i][j] = read_i8(data, GRP_NEXT_SECT_OFF + i * GRP_MAX_SECTIONS + j);
            g.speed[i][j] = read_i8(data, GRP_SPEED_OFF + i * GRP_MAX_SECTIONS + j);
            j = j + 1;
        }
        i = i + 1;
    }
    let mut k: usize = 0;
    while k < 1318 {
        g.rem[k] = data[GRP_REM_OFF + k];
        k = k + 1;
    }
    Some(g)
}

pub fn grp_next_node(g: &Grp, from: usize, to: usize) -> i8 {
    if from >= GRP_MAX_SECTIONS || to >= GRP_MAX_SECTIONS {
        return -1;
    }
    g.next_node[from][to]
}

pub fn grp_next_sect(g: &Grp, from: usize, to: usize) -> i8 {
    if from >= GRP_MAX_SECTIONS || to >= GRP_MAX_SECTIONS {
        return -1;
    }
    g.next_sect[from][to]
}

pub fn grp_speed(g: &Grp, from: usize, to: usize) -> i8 {
    if from >= GRP_MAX_SECTIONS || to >= GRP_MAX_SECTIONS {
        return 0;
    }
    g.speed[from][to]
}

// The section a point (x, z, y) is in, ported from F_800EFF34
// in the recompiled EXE. Local (u, v) is the point relative
// to the section origin, rotated by (cos, sin) when the
// section is rotated. Shape 0 is a rectangle (0<=u<width,
// 0<=v<depth, with the original's inclusive upper bound:
// width<u fails, so u==width still passes). Shape 2 is a
// right triangle: v <= u*depth/width. Shape 1 is a
// trapezoid: for u < width/4 the left triangle test
// ((v-depth/2)*(width/4)/(depth/2) >= u); for larger u the
// section is full width up to width-width/4, then the right
// triangle test ((u-3*width/4) < t*(width/4)/(depth/2)
// where t is v below depth/2, or depth/2-(v-depth/2)
// above it). A section only matches when its floor is below
// the point's height + 80. No match returns count-1, as the
// original does (its fallback is the last section).
// The section a point is in, or None when no section
// contains it. section_at is this with the original's
// fallback (count-1) when nothing matches.
pub fn section_lookup(g: &Grp, x: i32, z: i32, y: i32) -> Option<usize> {
    if g.count == 0 {
        return None;
    }
    let mut i: usize = 0;
    while i < g.count {
        let s = g.sections[i];
        let dx = x - s.x;
        let dz = z - s.z;
        let u: i32;
        let v: i32;
        if s.rotated {
            let du = (dx as i64 * s.cos as i64 - dz as i64 * s.sin as i64) >> 12;
            let dv = (dz as i64 * s.cos as i64 + dx as i64 * s.sin as i64) >> 12;
            u = du as i32;
            v = dv as i32;
        } else {
            u = dx;
            v = dz;
        }
        let mut inside = false;
        if u >= 0 && v >= 0 && !(s.width < u) && !(s.depth < v) {
            if s.shape == 2 {
                if s.width != 0 {
                    let q = (u as i64 * s.depth as i64) / (s.width as i64);
                    if q >= v as i64 {
                        inside = true;
                    }
                }
            } else if s.shape == 1 {
                let w4 = s.width / 4;
                let d2 = s.depth / 2;
                if d2 != 0 {
                    if u < w4 {
                        let q = ((v - d2) as i64 * w4 as i64) / (d2 as i64);
                        if q >= u as i64 {
                            inside = true;
                        }
                    } else if u < s.width - w4 {
                        inside = true;
                    } else {
                        let t = if v < d2 { v } else { d2 - (v - d2) };
                        let q = (t as i64 * w4 as i64) / (d2 as i64);
                        if ((u - 3 * s.width / 4) as i64) < q {
                            inside = true;
                        }
                    }
                }
            } else {
                inside = true;
            }
        }
        if inside && s.floor_y < y + 80 {
            return Some(i);
        }
        i = i + 1;
    }
    None
}

// Plan-view containment of one section: the same u/v test as
// section_lookup, but without the floor gate. Used for the deep
// water check (fall.rs): a sinking car drops below its
// section's floor, so section_lookup stops matching it once it
// has sunk 80 below the floor, while it is still in the
// harbour's rectangle. The entry test still uses
// section_lookup (the retail section test, floor gate
// included); this is only the latch that keeps a sinking car
// sinking while it has no surface under it.
pub fn section_contains(g: &Grp, index: usize, x: i32, z: i32) -> bool {
    if index >= g.count {
        return false;
    }
    let s = g.sections[index];
    let dx = x - s.x;
    let dz = z - s.z;
    let u: i32;
    let v: i32;
    if s.rotated {
        let du = (dx as i64 * s.cos as i64 - dz as i64 * s.sin as i64) >> 12;
        let dv = (dz as i64 * s.cos as i64 + dx as i64 * s.sin as i64) >> 12;
        u = du as i32;
        v = dv as i32;
    } else {
        u = dx;
        v = dz;
    }
    if u < 0 || v < 0 || s.width < u || s.depth < v {
        return false;
    }
    if s.shape == 2 {
        if s.width == 0 {
            return false;
        }
        let q = (u as i64 * s.depth as i64) / (s.width as i64);
        return q >= v as i64;
    }
    if s.shape == 1 {
        let w4 = s.width / 4;
        let d2 = s.depth / 2;
        if d2 == 0 {
            return false;
        }
        if u < w4 {
            let q = ((v - d2) as i64 * w4 as i64) / (d2 as i64);
            return q >= u as i64;
        }
        if u < s.width - w4 {
            return true;
        }
        let t = if v < d2 { v } else { d2 - (v - d2) };
        let q = (t as i64 * w4 as i64) / (d2 as i64);
        return ((u - 3 * s.width / 4) as i64) < q;
    }
    true
}

pub fn section_at(g: &Grp, x: i32, z: i32, y: i32) -> usize {
    if let Some(i) = section_lookup(g, x, z, y) {
        return i;
    }
    if g.count == 0 {
        return 0;
    }
    g.count - 1
}

pub fn pts_valid(data: &[u8]) -> bool {
    data.len() == PTS_SIZE
}

pub fn rmp_valid(data: &[u8]) -> bool {
    data.len() == RMP_SIZE
}

// Bilinear height of one surface at (x, z), or None when the
// point is outside the surface rectangle or the surface has no
// area. Corner order: (x0,z0)=h0, (x1,z0)=h1, (x0,z1)=h2,
// (x1,z1)=h3. Fixed point 12-bit fractions, i64 math.
pub fn surface_height(s: &Surface, x: i32, z: i32) -> Option<i32> {
    if x < s.x0 || x > s.x1 || z < s.z0 || z > s.z1 {
        return None;
    }
    if s.x1 <= s.x0 || s.z1 <= s.z0 {
        return None;
    }
    let fx: i64 = ((x - s.x0) as i64) * 4096 / ((s.x1 - s.x0) as i64);
    let fz: i64 = ((z - s.z0) as i64) * 4096 / ((s.z1 - s.z0) as i64);
    let h0 = s.heights[0] as i64;
    let h1 = s.heights[1] as i64;
    let h2 = s.heights[2] as i64;
    let h3 = s.heights[3] as i64;
    let num = h0 * (4096 - fx) * (4096 - fz) + h1 * fx * (4096 - fz) + h2 * (4096 - fx) * fz + h3 * fx * fz;
    Some(((num + 8388608) / 16777216) as i32)
}

pub struct Terrain {
    pub surfaces: [Surface; RMP_MAX_SURFACES],
    pub surface_count: usize,
    pub routes: [RoutePoint; PTS_MAX_POINTS],
    pub route_count: usize,
    pub grp: Grp,
}

pub fn new_terrain() -> Terrain {
    Terrain { surfaces: [empty_surface(); RMP_MAX_SURFACES], surface_count: 0, routes: [RoutePoint { x: 0, z: 0 }; PTS_MAX_POINTS], route_count: 0, grp: new_grp() }
}

pub fn load_terrain_full(rmp: &[u8], pts: &[u8], grp_bytes: &[u8]) -> Terrain {
    let mut t = load_terrain(rmp, pts);
    if let Some(g) = parse_grp(grp_bytes) {
        t.grp = g;
    }
    t
}

pub fn load_terrain(rmp: &[u8], pts: &[u8]) -> Terrain {
    let mut t = new_terrain();
    let mut i: usize = 0;
    while i < RMP_MAX_SURFACES {
        if let Some(s) = parse_surface(rmp, i) {
            if surface_is_used(&s) {
                t.surfaces[t.surface_count] = s;
                t.surface_count = t.surface_count + 1;
            }
        }
        i = i + 1;
    }
    let mut j: usize = 0;
    while j < PTS_MAX_POINTS {
        if let Some(p) = parse_route_point(pts, j) {
            t.routes[t.route_count] = p;
            t.route_count = t.route_count + 1;
        }
        j = j + 1;
    }
    t
}

// Topmost surface containing (x, z): the highest bilinear height
// wins, so a roof over a street is the ground a car stands on.
// None when no surface contains the point (air, jump, off-road).
pub fn height_at(t: &Terrain, x: i32, z: i32) -> Option<i32> {
    let mut best: Option<i32> = None;
    let mut i: usize = 0;
    while i < t.surface_count {
        if let Some(h) = surface_height(&t.surfaces[i], x, z) {
            if best.is_none() || h > best.unwrap() {
                best = Some(h);
            }
        }
        i = i + 1;
    }
    best
}

// Topmost surface height ignoring destroyed surfaces (arena
// events mark RMP record indices destroyed; see events.rs).
pub fn height_at_masked(t: &Terrain, x: i32, z: i32, destroyed: &[bool; RMP_MAX_SURFACES]) -> Option<i32> {
    let mut best: Option<i32> = None;
    let mut i: usize = 0;
    while i < t.surface_count {
        let s = t.surfaces[i];
        if !destroyed[s.index] {
            if let Some(h) = surface_height(&s, x, z) {
                if best.is_none() || h > best.unwrap() {
                    best = Some(h);
                }
            }
        }
        i = i + 1;
    }
    best
}

pub fn surface_at(t: &Terrain, x: i32, z: i32) -> Option<Surface> {
    let mut best: Option<Surface> = None;
    let mut best_h: i32 = 0;
    let mut i: usize = 0;
    while i < t.surface_count {
        if let Some(h) = surface_height(&t.surfaces[i], x, z) {
            if best.is_none() || h > best_h {
                best = Some(t.surfaces[i]);
                best_h = h;
            }
        }
        i = i + 1;
    }
    best
}

// How many route points sit on a surface (ground truth check
// for the model: see the coverage numbers in the header).
pub fn route_coverage(t: &Terrain) -> [usize; 2] {
    let mut on: usize = 0;
    let mut i: usize = 0;
    while i < t.route_count {
        if height_at(t, t.routes[i].x, t.routes[i].z).is_some() {
            on = on + 1;
        }
        i = i + 1;
    }
    [on, t.route_count]
}

// Terrain collision for a vehicle at (x, y, z): returns the
// ground height under it and whether it is resting on it.
// y above the ground means airborne; y at or below the ground
// means landed (the caller clamps y to the ground). No surface
// under the point means off-terrain: the caller decides whether
// that is a fall (roofs, pits) or a respawn.
pub fn collide_ground(t: &Terrain, x: i32, y: i32, z: i32) -> [i32; 2] {
    if let Some(h) = height_at(t, x, z) {
        if y <= h {
            return [h, 1];
        }
        return [h, 0];
    }
    [y, 0]
}

pub fn is_off_terrain(t: &Terrain, x: i32, z: i32) -> bool {
    height_at(t, x, z).is_none()
}


