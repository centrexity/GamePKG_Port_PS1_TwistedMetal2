// Player profile, feats and stats, in pure Rust. From
// reference/OpenTM2 src/profile/feats.h, feats.c, profile.h and
// battle.h (read as reference, not copied).
//
// Feats are per-player counters and flags. The 12 counters are
// kills, ram kills, deaths, falls, freezes, frozen,
// pedestrians, turbos, healths, fire kills, homing kills,
// power kills. The flags that follow include a kill with the
// driver's own special (+ car-select index), remote/mine/
// lightning/napalm/ricochet/machine-gun/rear kills, one of each
// pickup weapon, top speed (and top speed in Hammerhead), turbo
// emptied, self damage, died on fire, Santa, Eiffel, tournament
// started/won, custom battle finished, lost all lives.
//
// Unlocks: Dark Tooth and Minion are drawn as opponents only
// once unlocked; the 14 cars and 8 arenas are open from the
// start. The profile serializes to a fixed blob for the save
// system (save.rs); the save format is the port's own.

pub const FEAT_COUNTERS: usize = 12;
pub const FEAT_KILLS: usize = 0;
pub const FEAT_RAM_KILLS: usize = 1;
pub const FEAT_DEATHS: usize = 2;
pub const FEAT_FALLS: usize = 3;
pub const FEAT_FREEZES: usize = 4;
pub const FEAT_FROZEN: usize = 5;
pub const FEAT_PEDESTRIANS: usize = 6;
pub const FEAT_TURBOS: usize = 7;
pub const FEAT_HEALTHS: usize = 8;
pub const FEAT_FIRE_KILLS: usize = 9;
pub const FEAT_HOMING_KILLS: usize = 10;
pub const FEAT_POWER_KILLS: usize = 11;

pub const FEAT_COUNTER_NAMES: [&str; FEAT_COUNTERS] = [
    "kills", "ram_kills", "deaths", "falls", "freezes", "frozen",
    "pedestrians", "turbos", "healths", "fire_kills", "homing_kills", "power_kills",
];

// Flag feats, as bit positions in Profile.flags.
pub const FLAG_SPECIAL_KILL_BASE: usize = 0;
pub const FLAG_REMOTE_KILL: usize = 14;
pub const FLAG_MINE_KILL: usize = 15;
pub const FLAG_LIGHTNING_KILL: usize = 16;
pub const FLAG_NAPALM_KILL: usize = 17;
pub const FLAG_RICOCHET_KILL: usize = 18;
pub const FLAG_MG_KILL: usize = 19;
pub const FLAG_REAR_KILL: usize = 20;
pub const FLAG_FIRE_KILL: usize = 21;
pub const FLAG_HOMING_KILL: usize = 22;
pub const FLAG_POWER_KILL: usize = 23;
pub const FLAG_TOP_SPEED: usize = 24;
pub const FLAG_TOP_SPEED_HAMMERHEAD: usize = 25;
pub const FLAG_TURBO_EMPTIED: usize = 26;
pub const FLAG_SELF_DAMAGE: usize = 27;
pub const FLAG_DIED_ON_FIRE: usize = 28;
pub const FLAG_SANTA: usize = 29;
pub const FLAG_EIFFEL: usize = 30;
pub const FLAG_TOURNAMENT_STARTED: usize = 31;
pub const FLAG_CUSTOM_FINISHED: usize = 32;
pub const FLAG_LOST_ALL_LIVES: usize = 33;
pub const FLAG_TOURNAMENT_WON: usize = 34;

pub const PROFILE_NAME_MAX: usize = 16;
pub const PROFILE_BLOB_SIZE: usize = 128;

pub struct Profile {
    pub name: [u8; PROFILE_NAME_MAX],
    pub name_len: usize,
    pub counts: [u32; FEAT_COUNTERS],
    pub flags: u64,
    pub seconds_played: u32,
    pub tournaments_started: u32,
    pub tournaments_won: u32,
    pub dark_tooth_unlocked: bool,
    pub minion_unlocked: bool,
}

// Manual Clone / Copy impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for Profile {
    fn clone(&self) -> Self {
        Self { name: self.name.clone(), name_len: self.name_len.clone(), counts: self.counts.clone(), flags: self.flags.clone(), seconds_played: self.seconds_played.clone(), tournaments_started: self.tournaments_started.clone(), tournaments_won: self.tournaments_won.clone(), dark_tooth_unlocked: self.dark_tooth_unlocked.clone(), minion_unlocked: self.minion_unlocked.clone() }
    }
}

impl Copy for Profile {}


pub fn new_profile() -> Profile {
    Profile { name: [0; PROFILE_NAME_MAX], name_len: 0, counts: [0; FEAT_COUNTERS], flags: 0, seconds_played: 0, tournaments_started: 0, tournaments_won: 0, dark_tooth_unlocked: false, minion_unlocked: false }
}

pub fn set_profile_name(p: &mut Profile, name: &[u8]) {
    let mut i: usize = 0;
    while i < PROFILE_NAME_MAX {
        p.name[i] = 0;
        i = i + 1;
    }
    let mut n: usize = 0;
    while n < name.len() && n < PROFILE_NAME_MAX {
        p.name[n] = name[n];
        n = n + 1;
    }
    p.name_len = n;
}

pub fn feat_add(p: &mut Profile, feat: usize, amount: u32) {
    if feat < FEAT_COUNTERS {
        p.counts[feat] = p.counts[feat].saturating_add(amount);
    }
}

pub fn feat_set(p: &mut Profile, flag: usize) {
    if flag < 64 {
        p.flags = p.flags | (1u64 << flag);
    }
}

pub fn feat_has(p: &Profile, flag: usize) -> bool {
    if flag < 64 {
        p.flags & (1u64 << flag) != 0
    } else {
        false
    }
}

// A kill with the driver's own special: flag base + car index.
pub fn feat_special_kill(p: &mut Profile, car: usize) {
    if car < 14 {
        feat_set(p, FLAG_SPECIAL_KILL_BASE + car);
    }
}

pub fn add_seconds(p: &mut Profile, seconds: u32) {
    p.seconds_played = p.seconds_played.saturating_add(seconds);
}

// Fixed blob for the save system: name (16), counts (12 x u32),
// flags (u64), seconds/tournaments (3 x u32), unlocks (2 bytes).
// Layout is the port's own; version 1.
pub fn serialize_profile(p: &Profile) -> [u8; PROFILE_BLOB_SIZE] {
    let mut out = [0u8; PROFILE_BLOB_SIZE];
    let mut i: usize = 0;
    while i < PROFILE_NAME_MAX {
        out[i] = p.name[i];
        i = i + 1;
    }
    let mut c: usize = 0;
    while c < FEAT_COUNTERS {
        let b = p.counts[c].to_le_bytes();
        let mut k: usize = 0;
        while k < 4 {
            out[16 + c * 4 + k] = b[k];
            k = k + 1;
        }
        c = c + 1;
    }
    let fb = p.flags.to_le_bytes();
    let mut f: usize = 0;
    while f < 8 {
        out[64 + f] = fb[f];
        f = f + 1;
    }
    let sb = p.seconds_played.to_le_bytes();
    let mut s2: usize = 0;
    while s2 < 4 {
        out[72 + s2] = sb[s2];
        s2 = s2 + 1;
    }
    let tb = p.tournaments_started.to_le_bytes();
    let wb = p.tournaments_won.to_le_bytes();
    let mut t: usize = 0;
    while t < 4 {
        out[76 + t] = tb[t];
        out[80 + t] = wb[t];
        t = t + 1;
    }
    out[84] = if p.dark_tooth_unlocked { 1 } else { 0 };
    out[85] = if p.minion_unlocked { 1 } else { 0 };
    out
}

pub fn deserialize_profile(data: &[u8]) -> Option<Profile> {
    if data.len() < PROFILE_BLOB_SIZE {
        return None;
    }
    let mut p = new_profile();
    let mut i: usize = 0;
    while i < PROFILE_NAME_MAX {
        p.name[i] = data[i];
        i = i + 1;
    }
    let mut n: usize = 0;
    while n < PROFILE_NAME_MAX && data[n] != 0 {
        n = n + 1;
    }
    p.name_len = n;
    let mut c: usize = 0;
    while c < FEAT_COUNTERS {
        p.counts[c] = u32::from_le_bytes([data[16 + c * 4], data[16 + c * 4 + 1], data[16 + c * 4 + 2], data[16 + c * 4 + 3]]);
        c = c + 1;
    }
    p.flags = u64::from_le_bytes([data[64], data[65], data[66], data[67], data[68], data[69], data[70], data[71]]);
    p.seconds_played = u32::from_le_bytes([data[72], data[73], data[74], data[75]]);
    p.tournaments_started = u32::from_le_bytes([data[76], data[77], data[78], data[79]]);
    p.tournaments_won = u32::from_le_bytes([data[80], data[81], data[82], data[83]]);
    p.dark_tooth_unlocked = data[84] != 0;
    p.minion_unlocked = data[85] != 0;
    Some(p)
}


