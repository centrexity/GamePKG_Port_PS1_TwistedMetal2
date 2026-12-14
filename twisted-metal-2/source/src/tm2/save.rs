// Save / profile data, in pure Rust. The original game used memory-card
// passwords and profiles; the port keeps the same profile fields in a
// GamePKG save blob. The blob is a fixed 256-byte record with a magic,
// a version and an FNV-1a checksum, so a corrupted blob is detected
// on load. GamePKG allows at most 1 MiB per save tick, so larger data
// is written in chunks; the chunking here is the host limit, applied
// in the session state machine below.

pub const SAVE_MAGIC: [u8; 4] = [b'T', b'M', b'2', b'S'];
pub const SAVE_VERSION: u32 = 1;
pub const SAVE_SIZE: usize = 256;
pub const SAVE_CHUNK_SIZE: usize = 1048576;

pub struct SaveData {
    pub profile_name: [u8; 16],
    pub cars_unlocked: u32,
    pub arenas_unlocked: u32,
    pub wins: u32,
    pub losses: u32,
    pub best_score: u32,
    pub checksum: u32,
}

// Manual Clone / Copy / PartialEq impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for SaveData {
    fn clone(&self) -> Self {
        Self { profile_name: self.profile_name.clone(), cars_unlocked: self.cars_unlocked.clone(), arenas_unlocked: self.arenas_unlocked.clone(), wins: self.wins.clone(), losses: self.losses.clone(), best_score: self.best_score.clone(), checksum: self.checksum.clone() }
    }
}

impl Copy for SaveData {}

impl PartialEq for SaveData {
    fn eq(&self, other: &Self) -> bool {
        self.profile_name == other.profile_name && self.cars_unlocked == other.cars_unlocked && self.arenas_unlocked == other.arenas_unlocked && self.wins == other.wins && self.losses == other.losses && self.best_score == other.best_score && self.checksum == other.checksum
    }
}


pub fn new_save() -> SaveData {
    SaveData {
        profile_name: [0u8; 16],
        cars_unlocked: 1,
        arenas_unlocked: 1,
        wins: 0,
        losses: 0,
        best_score: 0,
        checksum: 0,
    }
}

pub fn set_profile_name(save: &mut SaveData, name: &[u8]) {
    let mut i: usize = 0;
    while i < 16 {
        save.profile_name[i] = 0;
        i = i + 1;
    }
    let mut j: usize = 0;
    while j < name.len() && j < 15 {
        save.profile_name[j] = name[j];
        j = j + 1;
    }
}

pub fn fnv1a(data: &[u8]) -> u32 {
    let mut hash: u32 = 0x811c9dc5;
    let mut i: usize = 0;
    while i < data.len() {
        hash = hash ^ (data[i] as u32);
        hash = hash.wrapping_mul(0x01000193);
        i = i + 1;
    }
    hash
}

fn write_u32(out: &mut [u8], offset: usize, value: u32) {
    out[offset] = (value & 0xff) as u8;
    out[offset + 1] = ((value >> 8) & 0xff) as u8;
    out[offset + 2] = ((value >> 16) & 0xff) as u8;
    out[offset + 3] = ((value >> 24) & 0xff) as u8;
}

fn read_u32(data: &[u8], offset: usize) -> u32 {
    (data[offset] as u32) | ((data[offset + 1] as u32) << 8) | ((data[offset + 2] as u32) << 16) | ((data[offset + 3] as u32) << 24)
}

pub fn serialize(save: &SaveData) -> [u8; SAVE_SIZE] {
    let mut out = [0u8; SAVE_SIZE];
    out[0] = SAVE_MAGIC[0];
    out[1] = SAVE_MAGIC[1];
    out[2] = SAVE_MAGIC[2];
    out[3] = SAVE_MAGIC[3];
    write_u32(&mut out, 4, SAVE_VERSION);
    let mut i: usize = 0;
    while i < 16 {
        out[8 + i] = save.profile_name[i];
        i = i + 1;
    }
    write_u32(&mut out, 24, save.cars_unlocked);
    write_u32(&mut out, 28, save.arenas_unlocked);
    write_u32(&mut out, 32, save.wins);
    write_u32(&mut out, 36, save.losses);
    write_u32(&mut out, 40, save.best_score);
    let checksum = fnv1a(&out[0..44]);
    write_u32(&mut out, 44, checksum);
    out
}

pub fn deserialize(data: &[u8]) -> Option<SaveData> {
    if data.len() < SAVE_SIZE {
        return None;
    }
    if data[0] != SAVE_MAGIC[0] || data[1] != SAVE_MAGIC[1] || data[2] != SAVE_MAGIC[2] || data[3] != SAVE_MAGIC[3] {
        return None;
    }
    if read_u32(data, 4) != SAVE_VERSION {
        return None;
    }
    let stored = read_u32(data, 44);
    if fnv1a(&data[0..44]) != stored {
        return None;
    }
    let mut name = [0u8; 16];
    let mut i: usize = 0;
    while i < 16 {
        name[i] = data[8 + i];
        i = i + 1;
    }
    Some(SaveData {
        profile_name: name,
        cars_unlocked: read_u32(data, 24),
        arenas_unlocked: read_u32(data, 28),
        wins: read_u32(data, 32),
        losses: read_u32(data, 36),
        best_score: read_u32(data, 40),
        checksum: stored,
    })
}

// Host save blob: the 256-byte SaveData record followed by
// the 128-byte profile blob. The combined 384 bytes are far
// under the 1 MiB per-tick host limit, so one save_write
// stores the whole session; the chunk session below exists
// for larger future data.
pub const HOST_SAVE_SIZE: usize = SAVE_SIZE + super::profile::PROFILE_BLOB_SIZE;

pub fn combine_host_save(save: &SaveData, profile_blob: &[u8; super::profile::PROFILE_BLOB_SIZE]) -> [u8; HOST_SAVE_SIZE] {
    let mut out = [0u8; HOST_SAVE_SIZE];
    let rec = serialize(save);
    let mut i: usize = 0;
    while i < SAVE_SIZE {
        out[i] = rec[i];
        i = i + 1;
    }
    let mut j: usize = 0;
    while j < super::profile::PROFILE_BLOB_SIZE {
        out[SAVE_SIZE + j] = profile_blob[j];
        j = j + 1;
    }
    out
}

// Split a host blob back into its parts. A bad save record
// (magic / version / checksum) yields None for the save but
// the profile blob is still returned — the two halves are
// independent.
pub fn split_host_save(data: &[u8]) -> (Option<SaveData>, Option<[u8; super::profile::PROFILE_BLOB_SIZE]>) {
    if data.len() < HOST_SAVE_SIZE {
        return (None, None);
    }
    let save = deserialize(&data[..SAVE_SIZE]);
    let mut blob = [0u8; super::profile::PROFILE_BLOB_SIZE];
    let mut j: usize = 0;
    while j < super::profile::PROFILE_BLOB_SIZE {
        blob[j] = data[SAVE_SIZE + j];
        j = j + 1;
    }
    (save, Some(blob))
}

// Chunked save session: at most SAVE_CHUNK_SIZE bytes per tick.
pub fn chunk_count(total: usize) -> usize {
    if total == 0 {
        0
    } else {
        (total + SAVE_CHUNK_SIZE - 1) / SAVE_CHUNK_SIZE
    }
}

pub fn chunk_range(total: usize, index: usize) -> [usize; 2] {
    let start = index * SAVE_CHUNK_SIZE;
    if start >= total {
        return [total, total];
    }
    let mut end = start + SAVE_CHUNK_SIZE;
    if end > total {
        end = total;
    }
    [start, end]
}

pub struct SaveSession {
    pub total: usize,
    pub offset: usize,
    pub done: bool,
}

pub fn new_session(total: usize) -> SaveSession {
    SaveSession { total: total, offset: 0, done: total == 0 }
}

impl SaveSession {
    pub fn next_chunk(&mut self) -> [usize; 2] {
        if self.done {
            return [self.total, self.total];
        }
        let range = chunk_range(self.total, self.offset / SAVE_CHUNK_SIZE);
        self.offset = range[1];
        if self.offset >= self.total {
            self.done = true;
        }
        range
    }
}


