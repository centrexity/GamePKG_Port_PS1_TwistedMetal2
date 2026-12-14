// DMD arena models and TMS textures, in pure Rust. A DMD file is
// the level (or car) model on the disc: header DXSP, version 67, a
// hash shared with its TMS twin, load base 0x80019C40, a count, then
// root pointers. Each root is a group node.
//
// Node format, reverse-engineered from the disc on 2026-11-28/29
// (probes in /tmp/dmdprobe* and /tmp/probe* on the box) and
// confirmed against the recompiled EXE
// (reference/OpenTM2 tools/recomp output, /tmp/recomp_gen on the
// box): the model renderer is F_800CDC54
// (/tmp/recomp_gen/funcs_00.c line 3) and the node walker is
// F_801526CC renderWalkModel (/tmp/recomp_gen/funcs_13.c line
// 3871). The walker dispatches on the node's first byte through
// a runtime table (10 targets); the emitter reads a 1-byte prim
// type the same way.
//
// - The file is [32-byte header][bulk vertex/normal data][node
//   records + mesh records + primitive records]. Roots point near
//   the end of the file; the node records form a pointer graph,
//   not a file-order list.
// - Group node, first byte 0x01 (first word low u16 0x0701):
//   [opcode u32, centre 3 x i32, radius i32, word at +20: low
//   byte = child count, next byte = flags, child pointers u32
//   at +24...]. Size is 24 bytes with 0 children, else
//   28 + (count-1)*4. The walker (L_80152928) culls on the
//   centre/radius, then recurses into each child. A group's
//   centre is added to the accumulated translation: arena
//   groups carry world centres, car groups are centred at
//   (0,0,0) with vertices in car-local units (about +/-100).
// - Select node, first byte 0x09 (first word low u16 0x0509):
//   [opcode u32, word at +4: byte 6 = child count, byte 7 =
//   selected child index, 0, 0, child pointers at +16...].
//   Size 16 + count*4. The walker (L_80152F84) follows ONLY
//   the selected child (byte 7) for rendering; the walk here
//   follows all children (to validate every mesh) and records
//   whether a mesh was reached through selected children only.
//   NOTE: the count is byte 6, not (word+4)>>16: santa.py's
//   "select 516 #2" is 516 = 4 + 2*256, count 4, selected 2.
// - Transform node, first byte 0x05 (first word low u16
//   0x0b05): [opcode u32, 3x3 rotation matrix as 9 x i16
//   (4096 = 1.0) at +4..+21, pad 2 bytes, translation 3 x i32
//   at +24..+35, flags at +36..+37, child count byte at +38,
//   flag byte at +39, child pointers at +40, +44, ...]. The
//   walker (L_80152B18) computes new_trans = M * (old_trans
//   + t) and pushes a new rotation matrix, then recurses into
//   each child (count from byte 38); a transform's size is 40
//   + 4*count, 44 for the usual one-child case.
// - Mesh record, first word 0x0000ff00, 44 bytes, and it sits
//   immediately after its group node in the file: [0xff00,
//   vertex-list pointer, normal-list pointer, primitive-list
//   pointer, primitive count, scale 0x10000, 5 more i32
//   fields]. The 5 fields are [flags/scale2, bounding-centre
//   x, y, z, bounding radius]: the walker (L_8015282C) culls
//   on the accumulated translation plus fields[1..3] with
//   radius fields[4], then queues a 0x20-byte draw entry (cap
//   280 per view). Mesh+26 (the high u16 of fields[0]) holds
//   a flag in bit 1 and a 12-bit field in bits 3..14. A mesh
//   record is also a node (first byte 0x00), so the walk
//   collects it both when it follows its group and when a
//   child pointer lands on it, deduped by (offset, translation).
// - Primitive record, VARIABLE size: byte 2 of the first 4
//   bytes is the record size in 32-bit words, so the size in
//   bytes is byte2 * 4 and prims are stepped by that, not by a
//   fixed 36. Confirmed by exact span math: HH mesh @22472,
//   11 prims, byte2 sizes 9,11,11,11,10,12,11,11,11,10,12
//   words = 476 bytes, exactly the span to the next mesh
//   record at file offset 22992. The first 4 bytes are counts,
//   NOT normal indices: byte0 = trailing-word count (low 7
//   bits, words copied from prim+20), byte1 = colour-word
//   count (words copied from prim+16), byte2 = size in words,
//   byte3 = packet words. Then vertex indices as u16s at +4,
//   +6, +8, +10, then words at +12: w0 = u32 at +12, w1 at
//   +16, w2 at +20, and so on up to the size. w0: type =
//   (w0>>16)&7, normal count = (w0>>19)&7, packet word stride
//   = ((w0>>22)&3)<<2, normal-index list offset =
//   ((w0>>24)&15) words from prim+16, depth bias from w0
//   bits 7..13.
//   Prim types (emitter F_800CDC54): 1 = billboard
//   (camera-facing sprite: v0 = i16 at +4, half_w = i16 at
//   +6, half_l = i16 at +8; the emitter builds a screen-space
//   quad from the projected vertex +/- half_w/half_l), 3 =
//   triangle (vertex indices u16 at +4, u16 at +6, i16 at +8;
//   RTPT), 4 = quad (vertex indices u16 at +4, +6, +8, +10;
//   RTPT + RTPS, rendered as two triangles (v0,v1,v2) and
//   (v0,v2,v3)), anything else = point sprite (single vertex,
//   half_w/half_l as the billboard). On-disc counts: HH has
//   49 quads and 6 triangles; FREEWAY has 1340 quads, 54
//   triangles, 3 billboards and 37 point sprites.
//   Colour word = w1 at prim+16, low 3 bytes R, G, B; the top
//   byte is a separate field. Texture image index =
//   (w3 >> 16) & 0xFF (santa: words[3] = 0x0080003F |
//   IMAGES[k] << 16); UVs live in words[2..5] and their exact
//   packing is still open. Normal indices are u16s at
//   prim+16+((w0>>24)&15)*4, count = (w0>>19)&7; validated
//   68/68 as unit-length vectors against the mesh's normal
//   pool (norm_ptr + idx*8). byte1 is the colour-word count,
//   not a normal count. NOTE: a mesh's normal pointer is
//   OPTIONAL. Some meshes (27 of FREEWAY's 64, 2 of HH's 3)
//   point their normal pool at 0x8009xxxx-0x800axxxx, outside
//   their own DMD file: a shared pool loaded separately, not
//   in the file. Those meshes are still valid geometry (their
//   vertex and prim pointers are in-file and their prims
//   parse); only the lighting normals live elsewhere. The
//   walk records normal_off = usize::MAX for them and skips
//   normal-index validation; the flat renderer does not use
//   normals. Resolving the shared pool is open work for the
//   Gouraud/lighting path.
// - Vertex list: 8-byte entries (x, y, z as i16, pad i16) at
//   the mesh's vertex pointer. Verified: AX normals at 7056
//   are unit vectors (length 4096) when read as 8-byte
//   entries, and AX vertices at 3168 form small boxes;
//   FREEWAY vertices at 58076 sit on a radius-16000 sphere.
//   The same 8-byte vertex is what santa() writes (z at +4).
// - Vertex indices are relative to the owning group's centre:
//   car groups are centred at (0,0,0) with vertices in
//   car-local units (about +/-100), arena groups carry world
//   centres (e.g. FREEWAY root 0 at (-5435,-2320,2400)) with
//   vertices relative to them. Rendered world position is
//   rot * vertex + accumulated translation, where rot is the
//   product of the transform matrices on the path (identity
//   when there is no transform) and the translation is the
//   sum of the group centres (each rotated by the transforms
//   above it) plus the transform translations.
// - TMS files are the matching textures: magic TXSP, same
//   version, same hash, then a u32 image count, one u32 key per
//   image, then per image a u32 size and a TIM of that size
//   (santa() in uibuild.c: "count, a key per image, then each
//   image's size and TIM"). Verified on FREEWAY.TMS: count 327,
//   first image size 4640, TIM header (0x10, flags 9, CLUT
//   block 524) at the expected offset.
//
// Layout verified against the disc on 2026-11-29 (probes in
// /tmp/dmdprobe on the box, since deleted): FREEWAY 6 roots,
// ISLANDS 7, ROOF 8, AX 1, DISH 5, PARIS 7, GLACIER 11,
// SWAMP 5, HKONG 10, BURB 5, DEN 5, SROOF 5. The four shared
// objects (effects, icons, radar arrows, car and weapon parts)
// appear in every arena DMD with identical centres.
//
// Arena mapping is CONFIRMED from the PS-X EXE SCUS_943.06:
// three parallel 204-byte TERRAIN tables at file offsets 6700
// (.RMP), 6904 (.GRP), 7108 (.PTS) list prefixes in the order
// FWY, DISH, ICE, LAVA, PARIS, HKONG, ROOF, DEN, SWAMP, CYB,
// SROOF, and a DMD stem table at offset 735192 lists stems in
// the same order: FREEWAY, DISH, GLACIER, HKONG, ISLANDS,
// PARIS, ROOF, DEN, SWAMP, BURB, SROOF. So LAVA is ISLANDS
// (Amazonia) and ROOF is ROOF (New York): no DMD named LAVA
// or RFNEW exists, and the music table agrees (LAVA is
// Amazonia, RFNEW is New York). DEN is an 11th arena data set
// with no level: it is not loaded by any of the 11 levels in
// ARENA_CARDS, most likely a cut or boss arena. GLACIER2,
// PARIS2, ROOF2 are duplicate loads of the same arenas: their
// DMD root-node centres are identical.
// No file is opened here. Callers supply the bytes.
//
// BB.DMD, grounded 2026-11-29: the EXE car-stem table at file
// offset 735276 lists 15 stems in order HH, OT, WH, MG, PV, TH,
// SP, RK, IR, AX, FL, HS, MN, ST, BB, and the BIOS INFO TIM
// name table lists 14 INFO files (HH..MN, ST) with no BBINFO.
// BB is the 15th car DMD, has 3 roots (other cars have 1), and
// no car-select INFO or plate art. Car-select order 0..14 in
// reference/OpenTM2 src/mods/mods.c is Hammerhead, Outlaw 2,
// Warthog, Mr. Grimm, Grasshopper, Thumper, Spectre, Roadkill,
// Twister, Axel, Mr. Slam, Shadow, Sweet Tooth, Minion, Dark
// Tooth, so BB is Dark Tooth, the non-selectable boss car.
// That identification is an inference from the roster order
// and the missing select art, not a name found in the EXE:
// the EXE name table at 735336 lists only Warthog, Thumper,
// Spectre, Twister, Axel, Shadow, Minion before UI strings.

use crate::tm2::assets::parse_tim;
use crate::tm2::gpu::rgb_to_15;

use core::fmt;
pub const DMD_MAGIC: [u8; 4] = [b'D', b'X', b'S', b'P'];
pub const TMS_MAGIC: [u8; 4] = [b'T', b'X', b'S', b'P'];
pub const DMD_VERSION: u32 = 67;
pub const DMD_BASE: u32 = 0x80019C40;
pub const DMD_ROOT_RECORD: usize = 28;
pub const DMD_MAX_ROOTS: usize = 16;
pub const DMD_MAX_GROUPS: usize = 1024;
pub const DMD_MAX_MESHES: usize = 512;
pub const DMD_MESH_RECORD: usize = 44;
pub const DMD_PRIM_RECORD: usize = 36;
pub const DMD_PRIM_MAX_WORDS: usize = 16;
pub const DMD_VERTEX_RECORD: usize = 8;
pub const DMD_MAX_STACK: usize = 2048;
pub const DMD_MAX_DEPTH: u32 = 64;
pub const DMD_MAX_POPS: usize = 20000;

// Shared-object centres, identical in every arena DMD on the disc.
// Per reference/OpenTM2 docs/ARENA_LOADING.md these are the shared
// objects: effects 650-691, icons 1260, radar arrows 1290-1293,
// car and weapon parts.
pub const SHARED_OBJECT_CENTERS: [[i32; 3]; 4] = [
    [208, -83, 2],
    [265, -6, 55],
    [159, 183, 0],
    [8, 0, 0],
];

// Tournament arenas (level 1..8) and the three secret arenas
// (levels 10..12): DMD stem per arena, in tournament order.
// DEN is listed last with no level: cut arena, do not load it
// as a tournament arena.
pub const ARENA_DMD_STEMS: [&str; 11] = [
    "FREEWAY", "DISH", "PARIS", "ISLANDS", "ROOF", "GLACIER", "SWAMP", "HKONG", "SWAMP", "BURB", "SROOF",
];
// TERRAIN prefix per arena in the same order as ARENA_DMD_STEMS.
pub const ARENA_TERRAIN_PREFIXES: [&str; 11] = [
    "FWY", "DISH", "PARIS", "LAVA", "ROOF", "ICE", "SWAMP", "HKONG", "SWAMP", "CYB", "SROOF",
];
// The 15 car DMD stems, in EXE stem-table order (file offset
// 735276 in SCUS_943.06): HH, OT, WH, MG, PV, TH, SP, RK, IR,
// AX, FL, HS, MN, ST, BB. BB is Dark Tooth, the 15th, boss car.
// Note the MN/ST transposition: the stem table lists MN at 12
// and ST at 13, while the BIOS INFO name table (and the
// car-select order) puts ST (Sweet Tooth) at 12 and MN (Minion)
// at 13. The stem table is indexed by the game's internal car
// id, which evidently orders Minion before Sweet Tooth; the
// select mapping below follows the INFO table and initials.
pub const CAR_DMD_STEMS: [&str; 15] = [
    "HH", "OT", "WH", "MG", "PV", "TH", "SP", "RK", "IR", "AX", "FL", "HS", "MN", "ST", "BB",
];
// Car-select order 0..14 (reference/OpenTM2 src/mods/mods.c):
// Hammerhead, Outlaw 2, Warthog, Mr. Grimm, Grasshopper, Thumper,
// Spectre, Roadkill, Twister, Axel, Mr. Slam, Shadow, Sweet
// Tooth, Minion, Dark Tooth. The DMD stem for a car-select index
// is CAR_SELECT_DMD[car-select index].
pub const CAR_SELECT_DMD: [&str; 15] = [
    "HH", "OT", "WH", "MG", "PV", "TH", "SP", "RK", "IR", "AX", "FL", "HS", "ST", "MN", "BB",
];
pub const CAR_SELECT_NAMES: [&str; 15] = [
    "Hammerhead", "Outlaw 2", "Warthog", "Mr. Grimm", "Grasshopper", "Thumper", "Spectre", "Roadkill",
    "Twister", "Axel", "Mr. Slam", "Shadow", "Sweet Tooth", "Minion", "Dark Tooth",
];

pub struct DmdRoot {
    pub opcode: u32,
    pub center: [i32; 3],
    pub field4: u32,
    pub field5: u32,
    pub child: u32,
}

// Manual Clone / Copy / Debug / Default / PartialEq impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for DmdRoot {
    fn clone(&self) -> Self {
        Self { opcode: self.opcode.clone(), center: self.center.clone(), field4: self.field4.clone(), field5: self.field5.clone(), child: self.child.clone() }
    }
}

impl Copy for DmdRoot {}

impl PartialEq for DmdRoot {
    fn eq(&self, other: &Self) -> bool {
        self.opcode == other.opcode && self.center == other.center && self.field4 == other.field4 && self.field5 == other.field5 && self.child == other.child
    }
}

impl fmt::Debug for DmdRoot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DmdRoot")
            .field("opcode", &self.opcode)
            .field("center", &self.center)
            .field("field4", &self.field4)
            .field("field5", &self.field5)
            .field("child", &self.child)
            .finish()
    }
}

impl Default for DmdRoot {
    fn default() -> Self {
        Self { opcode: Default::default(), center: Default::default(), field4: Default::default(), field5: Default::default(), child: Default::default() }
    }
}


pub struct DmdModel {
    pub hash: u32,
    pub root_count: usize,
    pub roots: [DmdRoot; DMD_MAX_ROOTS],
    pub root_off: [usize; DMD_MAX_ROOTS],
}

// Manual Clone / Copy / Debug impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for DmdModel {
    fn clone(&self) -> Self {
        Self { hash: self.hash.clone(), root_count: self.root_count.clone(), roots: self.roots.clone(), root_off: self.root_off.clone() }
    }
}

impl Copy for DmdModel {}

impl fmt::Debug for DmdModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DmdModel")
            .field("hash", &self.hash)
            .field("root_count", &self.root_count)
            .field("roots", &self.roots)
            .field("root_off", &self.root_off)
            .finish()
    }
}


// One group (0x01) node found by the walk.
pub struct DmdGroup {
    pub offset: usize,
    pub center: [i32; 3],
    pub radius: i32,
    pub child_count: usize,
    pub flags: u32,
}

// Manual Clone / Copy / Debug / Default / PartialEq impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for DmdGroup {
    fn clone(&self) -> Self {
        Self { offset: self.offset.clone(), center: self.center.clone(), radius: self.radius.clone(), child_count: self.child_count.clone(), flags: self.flags.clone() }
    }
}

impl Copy for DmdGroup {}

impl PartialEq for DmdGroup {
    fn eq(&self, other: &Self) -> bool {
        self.offset == other.offset && self.center == other.center && self.radius == other.radius && self.child_count == other.child_count && self.flags == other.flags
    }
}

impl fmt::Debug for DmdGroup {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DmdGroup")
            .field("offset", &self.offset)
            .field("center", &self.center)
            .field("radius", &self.radius)
            .field("child_count", &self.child_count)
            .field("flags", &self.flags)
            .finish()
    }
}

impl Default for DmdGroup {
    fn default() -> Self {
        Self { offset: Default::default(), center: Default::default(), radius: Default::default(), child_count: Default::default(), flags: Default::default() }
    }
}


// One mesh record (0x0000ff00, 44 bytes) found by the walk.
// trans/rot are the accumulated transform on the path to this
// mesh: the group's centres summed (each rotated by the
// transforms above it) plus the transform translations, and
// the product of the transform rotation matrices. A mesh
// vertex v renders at rot * v + trans. selected is true when
// the mesh was reached only through select children that the
// DMD marks selected (byte 7): the game's renderer follows
// only those, so a renderer that wants the game's exact frame
// draws only selected meshes. normal_off is usize::MAX when
// the mesh's normal pool lives outside its own DMD (a shared
// pool, see the header note); the flat renderer does not use
// normals.
pub struct DmdMesh {
    pub offset: usize,
    pub group_offset: usize,
    pub center: [i32; 3],
    pub vert_off: usize,
    pub normal_off: usize,
    pub prim_off: usize,
    pub prim_count: usize,
    pub scale: u32,
    pub fields: [i32; 5],
    pub trans: [i32; 3],
    pub rot: [i16; 9],
    pub selected: bool,
    // Exact bounding radius (E12): the largest |rot*v| over
    // the mesh's prim-referenced vertices, computed at DMD
    // load. The screen cull in camera.rs uses (trans,
    // bound_radius) as the mesh sphere; the stored fields[4]
    // radius does NOT bound the vertices (measured: 83 of 96
    // FREEWAY meshes exceed it), so it cannot be used here.
    pub bound_radius: i32,
}

// Manual Clone / Copy / Debug / Default / PartialEq impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for DmdMesh {
    fn clone(&self) -> Self {
        Self { offset: self.offset.clone(), group_offset: self.group_offset.clone(), center: self.center.clone(), vert_off: self.vert_off.clone(), normal_off: self.normal_off.clone(), prim_off: self.prim_off.clone(), prim_count: self.prim_count.clone(), scale: self.scale.clone(), fields: self.fields.clone(), trans: self.trans.clone(), rot: self.rot.clone(), selected: self.selected.clone(), bound_radius: self.bound_radius.clone() }
    }
}

impl Copy for DmdMesh {}

impl PartialEq for DmdMesh {
    fn eq(&self, other: &Self) -> bool {
        self.offset == other.offset && self.group_offset == other.group_offset && self.center == other.center && self.vert_off == other.vert_off && self.normal_off == other.normal_off && self.prim_off == other.prim_off && self.prim_count == other.prim_count && self.scale == other.scale && self.fields == other.fields && self.trans == other.trans && self.rot == other.rot && self.selected == other.selected && self.bound_radius == other.bound_radius
    }
}

impl fmt::Debug for DmdMesh {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DmdMesh")
            .field("offset", &self.offset)
            .field("group_offset", &self.group_offset)
            .field("center", &self.center)
            .field("vert_off", &self.vert_off)
            .field("normal_off", &self.normal_off)
            .field("prim_off", &self.prim_off)
            .field("prim_count", &self.prim_count)
            .field("scale", &self.scale)
            .field("fields", &self.fields)
            .field("trans", &self.trans)
            .field("rot", &self.rot)
            .field("selected", &self.selected)
            .field("bound_radius", &self.bound_radius)
            .finish()
    }
}

impl Default for DmdMesh {
    fn default() -> Self {
        Self { offset: Default::default(), group_offset: Default::default(), center: Default::default(), vert_off: Default::default(), normal_off: Default::default(), prim_off: Default::default(), prim_count: Default::default(), scale: Default::default(), fields: Default::default(), trans: Default::default(), rot: Default::default(), selected: Default::default(), bound_radius: Default::default() }
    }
}


// One primitive record, variable size (byte2 * 4 bytes). The
// first 4 bytes are counts; the vertex indices follow at +4;
// the words follow at +12. See the header comment.
pub struct DmdPrim {
    pub off: usize,
    pub size_words: usize,
    pub colour_words: usize,
    pub trailing_words: usize,
    pub packet_words: usize,
    pub typ: u32,
    pub verts: [u16; 4],
    pub half_w: i32,
    pub half_l: i32,
    pub colour: (u8, u8, u8),
    pub image: u32,
    pub tpage: u32,
    pub clut: u32,
    pub uvs: [[u16; 2]; 4],
    pub words: [u32; DMD_PRIM_MAX_WORDS],
    pub word_count: usize,
    pub normals: [u16; 4],
    pub normal_count: usize,
}

// Manual Clone / Copy / Debug / Default / PartialEq impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for DmdPrim {
    fn clone(&self) -> Self {
        Self { off: self.off.clone(), size_words: self.size_words.clone(), colour_words: self.colour_words.clone(), trailing_words: self.trailing_words.clone(), packet_words: self.packet_words.clone(), typ: self.typ.clone(), verts: self.verts.clone(), half_w: self.half_w.clone(), half_l: self.half_l.clone(), colour: self.colour.clone(), image: self.image.clone(), tpage: self.tpage.clone(), clut: self.clut.clone(), uvs: self.uvs.clone(), words: self.words.clone(), word_count: self.word_count.clone(), normals: self.normals.clone(), normal_count: self.normal_count.clone() }
    }
}

impl Copy for DmdPrim {}

impl PartialEq for DmdPrim {
    fn eq(&self, other: &Self) -> bool {
        self.off == other.off && self.size_words == other.size_words && self.colour_words == other.colour_words && self.trailing_words == other.trailing_words && self.packet_words == other.packet_words && self.typ == other.typ && self.verts == other.verts && self.half_w == other.half_w && self.half_l == other.half_l && self.colour == other.colour && self.image == other.image && self.tpage == other.tpage && self.clut == other.clut && self.uvs == other.uvs && self.words == other.words && self.word_count == other.word_count && self.normals == other.normals && self.normal_count == other.normal_count
    }
}

impl fmt::Debug for DmdPrim {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DmdPrim")
            .field("off", &self.off)
            .field("size_words", &self.size_words)
            .field("colour_words", &self.colour_words)
            .field("trailing_words", &self.trailing_words)
            .field("packet_words", &self.packet_words)
            .field("typ", &self.typ)
            .field("verts", &self.verts)
            .field("half_w", &self.half_w)
            .field("half_l", &self.half_l)
            .field("colour", &self.colour)
            .field("image", &self.image)
            .field("tpage", &self.tpage)
            .field("clut", &self.clut)
            .field("uvs", &self.uvs)
            .field("words", &self.words)
            .field("word_count", &self.word_count)
            .field("normals", &self.normals)
            .field("normal_count", &self.normal_count)
            .finish()
    }
}

impl Default for DmdPrim {
    fn default() -> Self {
        Self { off: Default::default(), size_words: Default::default(), colour_words: Default::default(), trailing_words: Default::default(), packet_words: Default::default(), typ: Default::default(), verts: Default::default(), half_w: Default::default(), half_l: Default::default(), colour: Default::default(), image: Default::default(), tpage: Default::default(), clut: Default::default(), uvs: Default::default(), words: Default::default(), word_count: Default::default(), normals: Default::default(), normal_count: Default::default() }
    }
}


// The walked node tree of one DMD file.
pub struct DmdScene {
    pub groups: [DmdGroup; DMD_MAX_GROUPS],
    pub group_count: usize,
    pub selects: usize,
    pub transforms: usize,
    pub unknowns: usize,
    pub unknown_first: usize,
    pub meshes: [DmdMesh; DMD_MAX_MESHES],
    pub mesh_count: usize,
    pub prims: usize,
    pub tris: usize,
    pub prim_types: [usize; 8],
    pub max_vertex_index: usize,
    pub bad_pointers: usize,
    // Breakdown of bad_pointers by cause: 0 mesh pointer, 1
    // vertex index, 2 normal index, 3 prim record, 4 child
    // pointer, 5 node structure, 6 walk pop cap, 7 unused.
    pub bad_by_cause: [usize; 8],
    // File offset of the first bad record found, 0 if none.
    pub bad_first: usize,
    // The first mesh whose pointers failed: its offset and its
    // record fields [vert_ptr, normal_ptr, prim_ptr,
    // prim_count, scale, fields0]. 0 when no mesh failed.
    pub bad_mesh_off: usize,
    pub bad_mesh_fields: [u32; 6],
}

// Manual Clone / Copy / Debug impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for DmdScene {
    fn clone(&self) -> Self {
        Self { groups: self.groups.clone(), group_count: self.group_count.clone(), selects: self.selects.clone(), transforms: self.transforms.clone(), unknowns: self.unknowns.clone(), unknown_first: self.unknown_first.clone(), meshes: self.meshes.clone(), mesh_count: self.mesh_count.clone(), prims: self.prims.clone(), tris: self.tris.clone(), prim_types: self.prim_types.clone(), max_vertex_index: self.max_vertex_index.clone(), bad_pointers: self.bad_pointers.clone(), bad_by_cause: self.bad_by_cause.clone(), bad_first: self.bad_first.clone(), bad_mesh_off: self.bad_mesh_off.clone(), bad_mesh_fields: self.bad_mesh_fields.clone() }
    }
}

impl Copy for DmdScene {}

impl fmt::Debug for DmdScene {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DmdScene")
            .field("groups", &self.groups)
            .field("group_count", &self.group_count)
            .field("selects", &self.selects)
            .field("transforms", &self.transforms)
            .field("unknowns", &self.unknowns)
            .field("unknown_first", &self.unknown_first)
            .field("meshes", &self.meshes)
            .field("mesh_count", &self.mesh_count)
            .field("prims", &self.prims)
            .field("tris", &self.tris)
            .field("prim_types", &self.prim_types)
            .field("max_vertex_index", &self.max_vertex_index)
            .field("bad_pointers", &self.bad_pointers)
            .field("bad_by_cause", &self.bad_by_cause)
            .field("bad_first", &self.bad_first)
            .field("bad_mesh_off", &self.bad_mesh_off)
            .field("bad_mesh_fields", &self.bad_mesh_fields)
            .finish()
    }
}


impl Default for DmdScene {
    fn default() -> Self {
        DmdScene {
            groups: [DmdGroup::default(); DMD_MAX_GROUPS],
            group_count: 0,
            selects: 0,
            transforms: 0,
            unknowns: 0,
            unknown_first: 0,
            meshes: [DmdMesh::default(); DMD_MAX_MESHES],
            mesh_count: 0,
            prims: 0,
            tris: 0,
            prim_types: [0usize; 8],
            max_vertex_index: 0,
            bad_pointers: 0,
            bad_by_cause: [0usize; 8],
            bad_first: 0,
            bad_mesh_off: 0,
            bad_mesh_fields: [0u32; 6],
        }
    }
}

// Result of checking a TMS container: every image's TIM parsed.
pub struct TmsCheck {
    pub count: usize,
    pub parsed: usize,
    pub bad: usize,
    pub total_bytes: usize,
}

// Manual Clone / Copy / Debug / Default / PartialEq impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for TmsCheck {
    fn clone(&self) -> Self {
        Self { count: self.count.clone(), parsed: self.parsed.clone(), bad: self.bad.clone(), total_bytes: self.total_bytes.clone() }
    }
}

impl Copy for TmsCheck {}

impl PartialEq for TmsCheck {
    fn eq(&self, other: &Self) -> bool {
        self.count == other.count && self.parsed == other.parsed && self.bad == other.bad && self.total_bytes == other.total_bytes
    }
}

impl fmt::Debug for TmsCheck {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TmsCheck")
            .field("count", &self.count)
            .field("parsed", &self.parsed)
            .field("bad", &self.bad)
            .field("total_bytes", &self.total_bytes)
            .finish()
    }
}

impl Default for TmsCheck {
    fn default() -> Self {
        Self { count: Default::default(), parsed: Default::default(), bad: Default::default(), total_bytes: Default::default() }
    }
}


pub fn read_u32_le(data: &[u8], offset: usize) -> u32 {
    if offset + 4 > data.len() {
        return 0;
    }
    u32::from_le_bytes([data[offset], data[offset + 1], data[offset + 2], data[offset + 3]])
}

pub fn read_i32_le(data: &[u8], offset: usize) -> i32 {
    read_u32_le(data, offset) as i32
}

pub fn read_u16_le(data: &[u8], offset: usize) -> u16 {
    if offset + 2 > data.len() {
        return 0;
    }
    u16::from_le_bytes([data[offset], data[offset + 1]])
}

pub fn read_i16_le(data: &[u8], offset: usize) -> i16 {
    read_u16_le(data, offset) as i16
}

fn empty_root() -> DmdRoot {
    DmdRoot { opcode: 0, center: [0, 0, 0], field4: 0, field5: 0, child: 0 }
}

// Convert an absolute DMD pointer (base 0x80019C40) to a file
// offset, or None when it is outside the file.
pub fn ptr_to_off(ptr: u32, len: usize) -> Option<usize> {
    if ptr < DMD_BASE {
        return None;
    }
    let off = (ptr - DMD_BASE) as usize;
    if off >= len {
        return None;
    }
    Some(off)
}

// Parse a DMD header and its root nodes. Returns None when the
// magic, version, count, or any root pointer is wrong.
pub fn parse_dmd(data: &[u8]) -> Option<DmdModel> {
    if data.len() < 28 {
        return None;
    }
    if data[0] != DMD_MAGIC[0] || data[1] != DMD_MAGIC[1] || data[2] != DMD_MAGIC[2] || data[3] != DMD_MAGIC[3] {
        return None;
    }
    if read_u32_le(data, 4) != DMD_VERSION {
        return None;
    }
    let hash = read_u32_le(data, 8);
    if read_u32_le(data, 12) != DMD_BASE {
        return None;
    }
    let count = read_u32_le(data, 24) as usize;
    if count == 0 || count > DMD_MAX_ROOTS {
        return None;
    }
    if 28 + count * 4 > data.len() {
        return None;
    }
    let mut roots = [empty_root(); DMD_MAX_ROOTS];
    let mut root_off = [0usize; DMD_MAX_ROOTS];
    let mut i: usize = 0;
    while i < count {
        let ptr = read_u32_le(data, 28 + i * 4);
        if ptr < DMD_BASE {
            return None;
        }
        let off = (ptr - DMD_BASE) as usize;
        if off + DMD_ROOT_RECORD > data.len() {
            return None;
        }
        root_off[i] = off;
        roots[i] = DmdRoot {
            opcode: read_u32_le(data, off),
            center: [read_i32_le(data, off + 4), read_i32_le(data, off + 8), read_i32_le(data, off + 12)],
            field4: read_u32_le(data, off + 16),
            field5: read_u32_le(data, off + 20),
            child: read_u32_le(data, off + 24),
        };
        i = i + 1;
    }
    Some(DmdModel { hash: hash, root_count: count, roots: roots, root_off: root_off })
}

// Parse a TMS header: magic, version, hash. The hash must match
// the DMD twin for the pair to belong together.
pub fn parse_tms(data: &[u8]) -> Option<u32> {
    if data.len() < 12 {
        return None;
    }
    if data[0] != TMS_MAGIC[0] || data[1] != TMS_MAGIC[1] || data[2] != TMS_MAGIC[2] || data[3] != TMS_MAGIC[3] {
        return None;
    }
    if read_u32_le(data, 4) != DMD_VERSION {
        return None;
    }
    Some(read_u32_le(data, 8))
}

pub fn dmd_tms_match(dmd: &DmdModel, tms_hash: u32) -> bool {
    dmd.hash == tms_hash
}

// Check every image in a TMS container: count, one u32 key per
// image, then per image a u32 size and a TIM of that size.
// Returns None when the header is bad or the count is absurd.
pub fn check_tms(data: &[u8]) -> Option<TmsCheck> {
    let _hash = parse_tms(data)?;
    if data.len() < 16 {
        return None;
    }
    let count = read_u32_le(data, 12) as usize;
    if count == 0 || count > 1024 {
        return None;
    }
    let mut off = 16 + count * 4;
    let mut parsed: usize = 0;
    let mut bad: usize = 0;
    let mut i: usize = 0;
    while i < count {
        if off + 4 > data.len() {
            bad = bad + 1;
            break;
        }
        let size = read_u32_le(data, off) as usize;
        if size < 12 || off + 4 + size > data.len() {
            bad = bad + 1;
            break;
        }
        match parse_tim(data, off + 4) {
            Some(t) if t.total_size == size => {
                parsed = parsed + 1;
            }
            _ => {
                bad = bad + 1;
            }
        }
        off = off + 4 + size;
        i = i + 1;
    }
    Some(TmsCheck { count: count, parsed: parsed, bad: bad, total_bytes: off })
}

// The first roots of an arena DMD are the level model: their
// centres are the level's bounding spheres. Shared objects come
// later in the table.
pub fn level_root(model: &DmdModel, index: usize) -> Option<DmdRoot> {
    if index < model.root_count {
        Some(model.roots[index])
    } else {
        None
    }
}

pub fn is_shared_root(root: &DmdRoot) -> bool {
    let mut i: usize = 0;
    while i < SHARED_OBJECT_CENTERS.len() {
        if root.center == SHARED_OBJECT_CENTERS[i] {
            return true;
        }
        i = i + 1;
    }
    false
}

// DMD stem for an arena index in ARENA_DMD_STEMS order (0..10
// tournament plus secret, 11 is DEN which has no level).
// Returns None for out-of-range indices.
pub fn dmd_stem_for_arena(arena: usize) -> Option<&'static str> {
    if arena < ARENA_DMD_STEMS.len() {
        Some(ARENA_DMD_STEMS[arena])
    } else {
        None
    }
}

// One vertex from a mesh's vertex list: 8-byte entries
// (x, y, z as i16, pad i16). Returns [0,0,0] out of range.
pub fn read_vertex(data: &[u8], vert_off: usize, index: usize) -> [i32; 3] {
    let off = vert_off + index * DMD_VERTEX_RECORD;
    if off + 6 > data.len() {
        return [0, 0, 0];
    }
    [
        read_i16_le(data, off) as i32,
        read_i16_le(data, off + 2) as i32,
        read_i16_le(data, off + 4) as i32,
    ]
}

// One primitive record at the given offset, in the corrected
// format: byte0 = trailing-word count, byte1 = colour-word
// count, byte2 = size in 32-bit words, byte3 = packet words;
// vertex indices as u16s at +4, +6, +8, +10; words at +12
// (w0 at +12, w1 at +16, ...). Returns None when the size is
// absurd or the record runs past the end of the file.
pub fn read_prim(data: &[u8], off: usize) -> Option<DmdPrim> {
    if off + 16 > data.len() {
        return None;
    }
    let trailing_words = (data[off] & 0x7f) as usize;
    let colour_words = data[off + 1] as usize;
    let size_words = data[off + 2] as usize;
    let packet_words = data[off + 3] as usize;
    if size_words < 4 || size_words > 64 {
        return None;
    }
    if off + size_words * 4 > data.len() {
        return None;
    }
    let mut verts = [0u16; 4];
    verts[0] = read_u16_le(data, off + 4);
    verts[1] = read_u16_le(data, off + 6);
    verts[2] = read_u16_le(data, off + 8);
    verts[3] = read_u16_le(data, off + 10);
    let mut words = [0u32; DMD_PRIM_MAX_WORDS];
    let mut word_count: usize = 0;
    while word_count < size_words && word_count < DMD_PRIM_MAX_WORDS {
        words[word_count] = read_u32_le(data, off + 12 + word_count * 4);
        word_count = word_count + 1;
    }
    let w0 = words[0];
    let typ = (w0 >> 16) & 7;
    let colour = if word_count > 1 {
        let w1 = words[1];
        ((w1 & 0xff) as u8, ((w1 >> 8) & 0xff) as u8, ((w1 >> 16) & 0xff) as u8)
    } else {
        (0, 0, 0)
    };
    // Texture words (emitter F_800CDC54 copies the trailing
    // words verbatim into the GPU packet): trailing word 0 is
    // uv0 + CLUT, word 1 is uv1 + TPAGE, words 2/3 are uv2/uv3.
    // The UVs are the low u16 of each word (u = low byte,
    // v = high byte), page-relative pixels. The trailing words
    // follow the colour words in the record: words[0] is w0,
    // words[1..1+colour_words] are the per-vertex colours
    // (1 for a flat prim, 4 for a Gouraud prim), and the UV
    // words start at 1 + colour_words. Reading them from a
    // fixed offset 2 misreads a Gouraud prim's colours as
    // UVs (e.g. tpage = clut = 0x3c7f, the 0x3C command +
    // grey in a colour word). image below is the TPAGE low
    // byte, kept for compatibility; tpage is the full TPAGE
    // and clut the packed CLUT.
    let uv_base = 1 + colour_words;
    let image = if word_count > uv_base + 1 { (words[uv_base + 1] >> 16) & 0xff } else { 0 };
    let tpage = if word_count > uv_base + 1 { words[uv_base + 1] >> 16 } else { 0 };
    let clut = if word_count > uv_base { words[uv_base] >> 16 } else { 0 };
    let mut uvs = [[0u16; 2]; 4];
    let mut uk: usize = 0;
    while uk < 4 {
        if word_count > uv_base + uk {
            uvs[uk] = [(words[uv_base + uk] & 0xff) as u16, ((words[uv_base + uk] >> 8) & 0xff) as u16];
        }
        uk = uk + 1;
    }
    // Normal indices live at prim+16+((w0>>24)&15)*4, count =
    // (w0>>19)&7, looked up in the mesh's normal pool
    // (norm_ptr + idx*8). byte1 is the colour-word count, not a
    // normal count, so a prim with (w0>>19)&7 == 0 has no
    // normals even when it has a colour word. Read at most 4.
    let mut normals = [0u16; 4];
    let mut normal_count: usize = 0;
    let ncount = ((w0 >> 19) & 7) as usize;
    if ncount > 0 {
        let list_off = off + 16 + (((w0 >> 24) & 15) as usize) * 4;
        let mut k: usize = 0;
        while k < ncount && k < 4 {
            if list_off + k * 2 + 2 <= data.len() {
                normals[k] = read_u16_le(data, list_off + k * 2);
                normal_count = normal_count + 1;
            }
            k = k + 1;
        }
    }
    Some(DmdPrim {
        off: off,
        size_words: size_words,
        colour_words: colour_words,
        trailing_words: trailing_words,
        packet_words: packet_words,
        typ: typ,
        verts: verts,
        half_w: read_i16_le(data, off + 6) as i32,
        half_l: read_i16_le(data, off + 8) as i32,
        colour: colour,
        image: image,
        tpage: tpage,
        clut: clut,
        uvs: uvs,
        words: words,
        word_count: word_count,
        normals: normals,
        normal_count: normal_count,
    })
}

// Flat colour for a primitive, from its words. The colour is
// the low 3 bytes (R, G, B) of the colour word w1 at prim+16:
// santa()'s colour word 0x2C7F7F7F is (127, 127, 127) in its
// low bytes, with 0x2C in the top byte. Some chains (the
// 17516 chain) carry the colour in w2 instead, with w1 black
// (0x38000000), so fall back to w2 when w1 is black. This is a
// flat-colour approximation, not a decoded texture: the
// the texture words are prim.tpage / prim.clut / prim.uvs
// (words[2..5]); see texture.rs for the lookup. Falls back to
// mid grey.
pub fn prim_colour(prim: &DmdPrim) -> u16 {
    let mut k: usize = 0;
    let order = [1usize, 2];
    while k < order.len() {
        if order[k] < prim.word_count {
            let w = prim.words[order[k]];
            let r = (w & 0xff) as u32;
            let g = ((w >> 8) & 0xff) as u32;
            let b = ((w >> 16) & 0xff) as u32;
            if r > 0 || g > 0 || b > 0 {
                return rgb_to_15(r, g, b);
            }
        }
        k = k + 1;
    }
    rgb_to_15(128, 128, 128)
}

// The GTE's >>12 fixed-point shift, with the game's rounding:
// a negative value gets 0xFFF added first (round toward zero
// for negatives), matching renderWalkModel's transform code.
pub fn sar12(x: i64) -> i32 {
    if x >= 0 {
        (x >> 12) as i32
    } else {
        ((x + 0xfff) >> 12) as i32
    }
}

// 3x3 matrix multiply, entries i16 with 4096 = 1.0, row-major.
fn mat3_mul(a: [i16; 9], b: [i16; 9]) -> [i16; 9] {
    let mut out = [0i16; 9];
    let mut i: usize = 0;
    while i < 3 {
        let mut j: usize = 0;
        while j < 3 {
            let mut s: i64 = 0;
            let mut k: usize = 0;
            while k < 3 {
                s = s + (a[i * 3 + k] as i64) * (b[k * 3 + j] as i64);
                k = k + 1;
            }
            out[i * 3 + j] = sar12(s) as i16;
            j = j + 1;
        }
        i = i + 1;
    }
    out
}

// 3x3 matrix times a vector, entries i16 with 4096 = 1.0.
pub fn mat3_vec(m: [i16; 9], v: [i32; 3]) -> [i32; 3] {
    let mut out = [0i32; 3];
    let mut i: usize = 0;
    while i < 3 {
        let mut s: i64 = 0;
        let mut k: usize = 0;
        while k < 3 {
            s = s + (m[i * 3 + k] as i64) * (v[k] as i64);
            k = k + 1;
        }
        out[i] = sar12(s);
        i = i + 1;
    }
    out
}

const IDENTITY_ROT: [i16; 9] = [4096, 0, 0, 0, 4096, 0, 0, 0, 4096];

struct WalkEntry {
    off: usize,
    trans: [i32; 3],
    rot: [i16; 9],
    selected: bool,
    depth: u32,
}

// Manual Clone / Copy / Debug / Default impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for WalkEntry {
    fn clone(&self) -> Self {
        Self { off: self.off.clone(), trans: self.trans.clone(), rot: self.rot.clone(), selected: self.selected.clone(), depth: self.depth.clone() }
    }
}

impl Copy for WalkEntry {}

impl fmt::Debug for WalkEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WalkEntry")
            .field("off", &self.off)
            .field("trans", &self.trans)
            .field("rot", &self.rot)
            .field("selected", &self.selected)
            .field("depth", &self.depth)
            .finish()
    }
}

impl Default for WalkEntry {
    fn default() -> Self {
        Self { off: Default::default(), trans: Default::default(), rot: Default::default(), selected: Default::default(), depth: Default::default() }
    }
}


// Cause codes for bad_by_cause.
pub const BAD_MESH_PTR: usize = 0;
pub const BAD_VERTEX: usize = 1;
pub const BAD_NORMAL: usize = 2;
pub const BAD_PRIM: usize = 3;
pub const BAD_CHILD: usize = 4;
pub const BAD_NODE: usize = 5;
pub const BAD_POP: usize = 6;

// Record one bad pointer/index, with its cause and the file
// offset it came from (the first one is kept for debugging).
fn note_bad(scene: &mut DmdScene, cause: usize, off: usize) {
    if scene.bad_pointers == 0 {
        scene.bad_first = off;
    }
    scene.bad_pointers = scene.bad_pointers + 1;
    if cause < 8 {
        scene.bad_by_cause[cause] = scene.bad_by_cause[cause] + 1;
    }
}

// Collect one mesh record into the scene: validate its
// pointers, step its prims by their own byte2 size, validate
// the vertex indices against the file, and count the prims by
// type. `group_off` is the group the mesh follows (or the mesh
// offset itself when the mesh was reached as a node).
fn collect_mesh(data: &[u8], scene: &mut DmdScene, mesh_off: usize, group_off: usize, center: [i32; 3], trans: [i32; 3], rot: [i16; 9], selected: bool) {
    if mesh_off + DMD_MESH_RECORD > data.len() {
        note_bad(scene, BAD_MESH_PTR, mesh_off);
        return;
    }
    if read_u32_le(data, mesh_off) != 0x0000ff00 {
        note_bad(scene, BAD_MESH_PTR, mesh_off);
        return;
    }
    let vert_ptr = read_u32_le(data, mesh_off + 4);
    let normal_ptr = read_u32_le(data, mesh_off + 8);
    let prim_ptr = read_u32_le(data, mesh_off + 12);
    let prim_count = read_u32_le(data, mesh_off + 16) as usize;
    let scale = read_u32_le(data, mesh_off + 20);
    let mut fields = [0i32; 5];
    let mut f: usize = 0;
    while f < 5 {
        fields[f] = read_i32_le(data, mesh_off + 24 + f * 4);
        f = f + 1;
    }
    let vert_off = ptr_to_off(vert_ptr, data.len());
    let prim_off = ptr_to_off(prim_ptr, data.len());
    if vert_off.is_none() || prim_off.is_none() || prim_count > 4096 {
        if scene.bad_mesh_off == 0 {
            scene.bad_mesh_off = mesh_off;
            scene.bad_mesh_fields = [vert_ptr, normal_ptr, prim_ptr, prim_count as u32, scale, fields[0] as u32];
        }
        note_bad(scene, BAD_MESH_PTR, mesh_off);
        return;
    }
    // The normal pool is optional (see the header note): some
    // meshes point it outside their own DMD. Record it when
    // it is in-file, else usize::MAX (no in-file pool).
    let normal_off = ptr_to_off(normal_ptr, data.len()).unwrap_or(usize::MAX);
    // Dedup: the same mesh record reached twice with the same
    // accumulated translation is the same instance (adjacency
    // plus a child pointer landing on it, or a shared subtree
    // walked from two parents at the same place).
    let mut d: usize = 0;
    while d < scene.mesh_count {
        if scene.meshes[d].offset == mesh_off && scene.meshes[d].trans == trans {
            return;
        }
        d = d + 1;
    }
    let vo = vert_off.unwrap();
    let no = normal_off;
    let po = prim_off.unwrap();
    let mesh_index = scene.mesh_count;
    if scene.mesh_count < DMD_MAX_MESHES {
        scene.meshes[scene.mesh_count] = DmdMesh {
            offset: mesh_off,
            group_offset: group_off,
            center: center,
            vert_off: vo,
            normal_off: no,
            prim_off: po,
            prim_count: prim_count,
            scale: scale,
            fields: fields,
            trans: trans,
            rot: rot,
            selected: selected,
            bound_radius: 0,
        };
        scene.mesh_count = scene.mesh_count + 1;
    }
    scene.prims = scene.prims + prim_count;
    // Step the prims by their own byte2 size and validate.
    // Exact bounding radius over the prims' vertices (see the
    // DmdMesh.bound_radius note): the renderer uses exactly
    // these (prim, vertex) pairs, via the same read_vertex +
    // mat3_vec, so the max below bounds every world vertex.
    let mut max2: i64 = 0;
    let mut p_off = po;
    let mut k: usize = 0;
    while k < prim_count {
        match read_prim(data, p_off) {
            Some(prim) => {
                let t = prim.typ as usize;
                if t < 8 {
                    scene.prim_types[t] = scene.prim_types[t] + 1;
                }
                scene.tris = scene.tris + match prim.typ {
                    4 => 2,
                    3 => 1,
                    _ => 2,
                };
                // Validate the vertex indices this prim type
                // actually uses: triangle 0..2, quad 0..3,
                // billboard/point only 0.
                let nverts = match prim.typ {
                    3 => 3,
                    4 => 4,
                    _ => 1,
                };
                let mut q: usize = 0;
                while q < nverts {
                    let idx = prim.verts[q] as usize;
                    if idx > scene.max_vertex_index {
                        scene.max_vertex_index = idx;
                    }
                    if vo + idx * DMD_VERTEX_RECORD + DMD_VERTEX_RECORD > data.len() {
                        note_bad(scene, BAD_VERTEX, p_off);
                    }
                    let w = mat3_vec(rot, read_vertex(data, vo, idx));
                    let l2: i64 = (w[0] as i64) * (w[0] as i64) + (w[1] as i64) * (w[1] as i64) + (w[2] as i64) * (w[2] as i64);
                    if l2 > max2 { max2 = l2; }
                    q = q + 1;
                }
                // Normal indices must land in the normal pool,
                // when this mesh has an in-file pool at all.
                if no != usize::MAX {
                    let mut n: usize = 0;
                    while n < prim.normal_count {
                        let idx = prim.normals[n] as usize;
                        if no + idx * DMD_VERTEX_RECORD + DMD_VERTEX_RECORD > data.len() {
                            note_bad(scene, BAD_NORMAL, p_off);
                        }
                        n = n + 1;
                    }
                }
                p_off = p_off + prim.size_words * 4;
            }
            None => {
                note_bad(scene, BAD_PRIM, p_off);
                break;
            }
        }
        k = k + 1;
    }
    if mesh_index < DMD_MAX_MESHES {
        scene.meshes[mesh_index].bound_radius = ceil_sqrt_i64(max2) as i32;
    }
}

// Smallest n >= 0 with n*n >= x (x >= 0). Binary search in
// u64 so the square never overflows; used for the exact mesh
// bounding radius (DmdMesh.bound_radius).
pub fn ceil_sqrt_i64(x: i64) -> i64 {
    if x <= 0 { return 0; }
    let mut lo: u64 = 0;
    let mut hi: u64 = 1 << 32;
    let xu = x as u64;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if mid * mid >= xu { hi = mid; } else { lo = mid + 1; }
    }
    lo as i64
}

// Walk a DMD's node tree from its roots, following group,
// select and transform child pointers, and collect every
// group, mesh and primitive. The walk carries the accumulated
// translation and rotation along each path, exactly as
// renderWalkModel does: a group adds its centre, a transform
// applies its matrix and translation. Shared subtrees are
// walked once per distinct (node, translation); a pop cap
// and a depth cap bound the work so a bad pointer cannot loop
// forever. Returns None when the header itself does not parse.
pub fn walk_dmd(data: &[u8]) -> Option<DmdScene> {
    let model = parse_dmd(data)?;
    let mut scene = DmdScene::default();
    let mut stack = [WalkEntry::default(); DMD_MAX_STACK];
    let mut stack_n: usize = 0;
    let mut r: usize = 0;
    while r < model.root_count {
        if stack_n < DMD_MAX_STACK {
            stack[stack_n] = WalkEntry { off: model.root_off[r], trans: [0, 0, 0], rot: IDENTITY_ROT, selected: true, depth: 0 };
            stack_n = stack_n + 1;
        }
        r = r + 1;
    }
    let mut pops: usize = 0;
    while stack_n > 0 {
        pops = pops + 1;
        if pops > DMD_MAX_POPS {
            note_bad(&mut scene, BAD_POP, 0);
            break;
        }
        stack_n = stack_n - 1;
        let entry = stack[stack_n];
        let off = entry.off;
        if off + 4 > data.len() {
            note_bad(&mut scene, BAD_NODE, off);
            continue;
        }
        let w0 = read_u32_le(data, off);
        let kind = (w0 & 0xff) as u8;
        if kind == 0x01 {
            // Group node.
            if off + 28 > data.len() {
                note_bad(&mut scene, BAD_NODE, off);
                continue;
            }
            let center = [read_i32_le(data, off + 4), read_i32_le(data, off + 8), read_i32_le(data, off + 12)];
            let radius = read_i32_le(data, off + 16);
            let w20 = read_u32_le(data, off + 20);
            let child_count = (w20 & 0xff) as usize;
            let flags = (w20 >> 8) & 0xff;
            if child_count > 512 {
                note_bad(&mut scene, BAD_NODE, off);
                continue;
            }
            if off + 24 + child_count * 4 > data.len() {
                note_bad(&mut scene, BAD_NODE, off);
                continue;
            }
            if scene.group_count < DMD_MAX_GROUPS {
                scene.groups[scene.group_count] = DmdGroup {
                    offset: off,
                    center: center,
                    radius: radius,
                    child_count: child_count,
                    flags: flags,
                };
                scene.group_count = scene.group_count + 1;
            }
            let new_trans = [
                entry.trans[0] + center[0],
                entry.trans[1] + center[1],
                entry.trans[2] + center[2],
            ];
            if entry.depth < DMD_MAX_DEPTH {
                let mut c: usize = 0;
                while c < child_count {
                    let ptr = read_u32_le(data, off + 24 + c * 4);
                    match ptr_to_off(ptr, data.len()) {
                        Some(co) => {
                            if stack_n < DMD_MAX_STACK {
                                stack[stack_n] = WalkEntry { off: co, trans: new_trans, rot: entry.rot, selected: entry.selected, depth: entry.depth + 1 };
                                stack_n = stack_n + 1;
                            }
                        }
                        None => {
                            note_bad(&mut scene, BAD_CHILD, off);
                        }
                    }
                    c = c + 1;
                }
            }
            // Mesh record immediately after this group node.
            let size = if child_count == 0 { 24 } else { 28 + (child_count - 1) * 4 };
            let mesh_off = off + size;
            if mesh_off + 4 <= data.len() && read_u32_le(data, mesh_off) == 0x0000ff00 {
                collect_mesh(data, &mut scene, mesh_off, off, center, new_trans, entry.rot, entry.selected);
            }
        } else if kind == 0x09 {
            // Select node: child count in byte 6, selected
            // child index in byte 7, children at +16.
            if off + 16 > data.len() {
                note_bad(&mut scene, BAD_NODE, off);
                continue;
            }
            let count = data[off + 6] as usize;
            let selected_idx = data[off + 7] as usize;
            if count > 512 {
                note_bad(&mut scene, BAD_NODE, off);
                continue;
            }
            if off + 16 + count * 4 > data.len() {
                note_bad(&mut scene, BAD_NODE, off);
                continue;
            }
            scene.selects = scene.selects + 1;
            if entry.depth < DMD_MAX_DEPTH {
                let mut c: usize = 0;
                while c < count {
                    let ptr = read_u32_le(data, off + 16 + c * 4);
                    match ptr_to_off(ptr, data.len()) {
                        Some(co) => {
                            if stack_n < DMD_MAX_STACK {
                                stack[stack_n] = WalkEntry {
                                    off: co,
                                    trans: entry.trans,
                                    rot: entry.rot,
                                    selected: entry.selected && c == selected_idx,
                                    depth: entry.depth + 1,
                                };
                                stack_n = stack_n + 1;
                            }
                        }
                        None => {
                            note_bad(&mut scene, BAD_CHILD, off);
                        }
                    }
                    c = c + 1;
                }
            }
        } else if kind == 0x05 {
            // Transform node: rotation matrix at +4..+21,
            // translation at +24..+35, child count byte at
            // +38, child pointers at +40, +44, ...; size is
            // 40 + 4*count (44 for the usual one-child case).
            if off + 40 > data.len() {
                note_bad(&mut scene, BAD_NODE, off);
                continue;
            }
            let mut m = [0i16; 9];
            let mut i: usize = 0;
            while i < 9 {
                m[i] = read_i16_le(data, off + 4 + i * 2);
                i = i + 1;
            }
            let t = [read_i32_le(data, off + 24), read_i32_le(data, off + 28), read_i32_le(data, off + 32)];
            let count = data[off + 38] as usize;
            if count > 512 || off + 40 + count * 4 > data.len() {
                note_bad(&mut scene, BAD_NODE, off);
                continue;
            }
            scene.transforms = scene.transforms + 1;
            if count > 0 && entry.depth < DMD_MAX_DEPTH {
                let sum = [
                    entry.trans[0] + t[0],
                    entry.trans[1] + t[1],
                    entry.trans[2] + t[2],
                ];
                let new_trans = mat3_vec(m, sum);
                let new_rot = mat3_mul(m, entry.rot);
                let mut c: usize = 0;
                while c < count {
                    let ptr = read_u32_le(data, off + 40 + c * 4);
                    match ptr_to_off(ptr, data.len()) {
                        Some(co) => {
                            if stack_n < DMD_MAX_STACK {
                                stack[stack_n] = WalkEntry { off: co, trans: new_trans, rot: new_rot, selected: entry.selected, depth: entry.depth + 1 };
                                stack_n = stack_n + 1;
                            }
                        }
                        None => {
                            note_bad(&mut scene, BAD_CHILD, off);
                        }
                    }
                    c = c + 1;
                }
            }
        } else if kind == 0x00 && w0 == 0x0000ff00 {
            // Mesh record reached as a node: collect it with
            // the current accumulated transform.
            collect_mesh(data, &mut scene, off, off, [0, 0, 0], entry.trans, entry.rot, entry.selected);
        } else {
            scene.unknowns = scene.unknowns + 1;
            if scene.unknown_first == 0 {
                scene.unknown_first = off;
            }
        }
    }
    Some(scene)
}


