// Arena loading, in pure Rust. An arena is three things on the disc:
// a DMD model + TMS textures, and TERRAIN/*.GRP/.PTS/.RMP
// collision/route data. The loader here is a state machine over
// directory entries (cd::DirEntry), supplied by the caller from
// the ISO9660 root directory: in a package those bytes come from
// a GamePKG ROM grant, in the dev launcher from the local disc
// image. No file is opened here and no asset is copied into the
// repo.
//
// The .DA files are NOT arena data: they are CD-DA music tracks
// (reference/OpenTM2 src/runtime/cd_audio.c, src/music/music.c).
// Arena order is the tournament order: Los Angeles, Moscow,
// Paris, Amazonia, New York, Antarctica, Holland, Hong Kong.
// TERRAIN prefixes are confirmed on-disc (all 11 prefixes exist
// in TERRAIN/, each .GRP 6036, .PTS 3360, .RMP 6300 bytes).
// DMD stems are CONFIRMED from the PS-X EXE SCUS_943.06:
// parallel TERRAIN tables (offsets 6700/6904/7108) and a DMD
// stem table (offset 735192) list them in the same order, so
// LAVA is ISLANDS (Amazonia) and ROOF is ROOF (New York).
// See src/tm2/dmd.rs for the evidence chain. DEN is an 11th
// arena data set with no level (cut arena, do not load).

use crate::tm2::cd::DirEntry;
use crate::tm2::game::ARENA_COUNT;
use crate::tm2::menu::arena_music_da;

use core::fmt;
pub const TERRAIN_PREFIXES: [&str; 8] = [
    "FWY", "DISH", "PARIS", "LAVA", "ROOF", "ICE", "SWAMP", "HKONG",
];

pub const ARENA_DMD_FILES: [&str; 8] = [
    "FREEWAY", "DISH", "PARIS", "ISLANDS", "ROOF", "GLACIER", "SWAMP", "HKONG",
];

// Start points per arena, from reference/OpenTM2
// docs/CUSTOM_BATTLE.md: LA 10, Moscow 10, Paris 11, Amazonia 11,
// New York 10, Antarctica 15, Holland 15, Hong Kong 14.
pub const ARENA_START_POINTS: [usize; 8] = [10, 10, 11, 11, 10, 15, 15, 14];

pub fn start_points(arena: usize) -> usize {
    if arena < ARENA_COUNT {
        ARENA_START_POINTS[arena]
    } else {
        10
    }
}

pub fn music_da_file(arena: usize) -> &'static str {
    arena_music_da(arena)
}

pub enum LoadState {
    Unloaded,
    Loading,
    Loaded,
    Failed,
}

// Manual Clone / Copy / PartialEq / Debug impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for LoadState {
    fn clone(&self) -> Self {
        match self {
            Self::Unloaded => Self::Unloaded,
            Self::Loading => Self::Loading,
            Self::Loaded => Self::Loaded,
            Self::Failed => Self::Failed,
        }
    }
}

impl Copy for LoadState {}

impl PartialEq for LoadState {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Unloaded, Self::Unloaded) => true,
            (Self::Loading, Self::Loading) => true,
            (Self::Loaded, Self::Loaded) => true,
            (Self::Failed, Self::Failed) => true,
            _ => false,
        }
    }
}

impl fmt::Debug for LoadState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unloaded => f.write_str("Unloaded"),
            Self::Loading => f.write_str("Loading"),
            Self::Loaded => f.write_str("Loaded"),
            Self::Failed => f.write_str("Failed"),
        }
    }
}


pub struct Arena {
    pub index: usize,
    pub da_file: &'static str,
    pub dmd_file: &'static str,
    pub terrain_prefix: &'static str,
    pub state: LoadState,
    pub extent: u32,
    pub size: u32,
}

pub fn new_arena(index: usize) -> Arena {
    let i = if index < ARENA_COUNT { index } else { 0 };
    Arena { index: i, da_file: music_da_file(i), dmd_file: ARENA_DMD_FILES[i], terrain_prefix: TERRAIN_PREFIXES[i], state: LoadState::Unloaded, extent: 0, size: 0 }
}

pub fn terrain_file(prefix: &str, suffix: &str, out: &mut [u8]) -> usize {
    let head = b"TERRAIN/";
    let mut n: usize = 0;
    let mut i: usize = 0;
    while i < head.len() && n < out.len() {
        out[n] = head[i];
        n = n + 1;
        i = i + 1;
    }
    let pb = prefix.as_bytes();
    let mut j: usize = 0;
    while j < pb.len() && n < out.len() {
        out[n] = pb[j];
        n = n + 1;
        j = j + 1;
    }
    if n < out.len() {
        out[n] = b'.';
        n = n + 1;
    }
    let sb = suffix.as_bytes();
    let mut k: usize = 0;
    while k < sb.len() && n < out.len() {
        out[n] = sb[k];
        n = n + 1;
        k = k + 1;
    }
    n
}

pub fn find_da_entry<'a>(names: &[&'a [u8]], entries: &'a [DirEntry], wanted: &[u8]) -> Option<&'a DirEntry> {
    let mut i: usize = 0;
    while i < names.len() && i < entries.len() {
        if names[i].len() == wanted.len() {
            let mut same = true;
            let mut j: usize = 0;
            while j < wanted.len() {
                if names[i][j] != wanted[j] {
                    same = false;
                }
                j = j + 1;
            }
            if same {
                return Some(&entries[i]);
            }
        }
        i = i + 1;
    }
    None
}

impl Arena {
    pub fn begin_load(&mut self) {
        if self.state == LoadState::Unloaded || self.state == LoadState::Failed {
            self.state = LoadState::Loading;
        }
    }
    pub fn finish_load(&mut self, entry: Option<&DirEntry>) {
        if self.state != LoadState::Loading {
            return;
        }
        match entry {
            Some(e) => {
                self.extent = e.extent;
                self.size = e.size;
                self.state = LoadState::Loaded;
            }
            None => {
                self.state = LoadState::Failed;
            }
        }
    }
}


