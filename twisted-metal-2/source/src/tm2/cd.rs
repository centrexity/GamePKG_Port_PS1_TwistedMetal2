use core::fmt;

// PS1 CD and disc filesystem, in pure Rust. No filesystem, network or
// unsafe code. All reads are over byte slices supplied by the caller;
// in a GamePKG package those bytes come from the ROM grant
// (grants + file_rom_view, kind 3). In the dev launcher they come from the local
// disc image. Nothing here copies disc files into the repo.
//
// Sector format (MODE2/2352): 12 sync bytes, 3 address bytes, 1 submode
// byte, 2048 data bytes, 280 EDC/ECC bytes. Data starts at offset 24.
// ISO9660 volume descriptor is sector 16. Directory records are
// variable length, first byte is the record length.

pub const SECTOR_RAW: usize = 2352;
pub const SECTOR_DATA: usize = 2048;
pub const SECTOR_DATA_OFFSET: usize = 24;
pub const CDDA_SAMPLE_RATE: u32 = 44100;
pub const CDDA_BYTES_PER_SAMPLE: usize = 4;
pub const CDDA_SAMPLES_PER_SECTOR: usize = 588;

pub fn read_u16_le(data: &[u8], offset: usize) -> u16 {
    if offset + 2 > data.len() {
        return 0;
    }
    u16::from_le_bytes([data[offset], data[offset + 1]])
}

pub fn read_u32_le(data: &[u8], offset: usize) -> u32 {
    if offset + 4 > data.len() {
        return 0;
    }
    u32::from_le_bytes([data[offset], data[offset + 1], data[offset + 2], data[offset + 3]])
}

pub fn sector_data_offset(lba: u32) -> usize {
    (lba as usize) * SECTOR_RAW + SECTOR_DATA_OFFSET
}

pub fn msf_to_lba(minutes: u32, seconds: u32, frames: u32) -> u32 {
    (minutes * 60 + seconds) * 75 + frames
}

pub fn lba_to_msf(lba: u32) -> [u32; 3] {
    let frames = lba % 75;
    let total_seconds = lba / 75;
    [total_seconds / 60, total_seconds % 60, frames]
}

pub fn is_iso9660(sector: &[u8]) -> bool {
    if sector.len() < 6 {
        return false;
    }
    sector[0] == 1 && sector[1] == b'C' && sector[2] == b'D' && sector[3] == b'0' && sector[4] == b'0' && sector[5] == b'1'
}

pub struct DirEntry {
    pub extent: u32,
    pub size: u32,
    pub is_dir: bool,
    pub name_len: usize,
}

// Manual Clone / Copy / Debug / PartialEq impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for DirEntry {
    fn clone(&self) -> Self {
        Self { extent: self.extent.clone(), size: self.size.clone(), is_dir: self.is_dir.clone(), name_len: self.name_len.clone() }
    }
}

impl Copy for DirEntry {}

impl PartialEq for DirEntry {
    fn eq(&self, other: &Self) -> bool {
        self.extent == other.extent && self.size == other.size && self.is_dir == other.is_dir && self.name_len == other.name_len
    }
}

impl fmt::Debug for DirEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DirEntry")
            .field("extent", &self.extent)
            .field("size", &self.size)
            .field("is_dir", &self.is_dir)
            .field("name_len", &self.name_len)
            .finish()
    }
}


pub fn parse_dir_record(record: &[u8]) -> Option<DirEntry> {
    if record.len() < 34 {
        return None;
    }
    if record[0] == 0 {
        return None;
    }
    let extent = read_u32_le(record, 2);
    let size = read_u32_le(record, 10);
    let flags = record[25];
    let name_len = record[32] as usize;
    Some(DirEntry { extent: extent, size: size, is_dir: flags & 2 != 0, name_len: name_len })
}

pub fn record_name(record: &[u8]) -> [u8; 32] {
    let mut out = [0u8; 32];
    if record.len() < 34 {
        return out;
    }
    let nlen = record[32] as usize;
    let mut i: usize = 0;
    while i < nlen && i < 32 && 33 + i < record.len() {
        out[i] = record[33 + i];
        i = i + 1;
    }
    out
}

pub fn name_matches(record: &[u8], wanted: &[u8]) -> bool {
    if record.len() < 34 {
        return false;
    }
    let nlen = record[32] as usize;
    if nlen != wanted.len() {
        return false;
    }
    let mut i: usize = 0;
    while i < nlen {
        if record[33 + i] != wanted[i] {
            return false;
        }
        i = i + 1;
    }
    true
}

pub fn parse_cue_track(line: &[u8]) -> Option<[u32; 2]> {
    // Returns [track_number, track_type] where type 0 = data, 1 = audio.
    // Line form: "  TRACK 01 MODE2/2352" or "  TRACK 02 AUDIO".
    let mut i: usize = 0;
    while i + 5 < line.len() {
        if line[i] == b'T' && line[i + 1] == b'R' && line[i + 2] == b'A' && line[i + 3] == b'C' && line[i + 4] == b'K' {
            let mut j = i + 5;
            while j < line.len() && (line[j] == b' ' || line[j] == b'\t') {
                j = j + 1;
            }
            let mut num: u32 = 0;
            while j < line.len() && line[j] >= b'0' && line[j] <= b'9' {
                num = num * 10 + (line[j] - b'0') as u32;
                j = j + 1;
            }
            while j < line.len() && (line[j] == b' ' || line[j] == b'\t') {
                j = j + 1;
            }
            let is_audio = j + 5 <= line.len() && line[j] == b'A' && line[j + 1] == b'U' && line[j + 2] == b'D' && line[j + 3] == b'I' && line[j + 4] == b'O';
            let kind: u32 = if is_audio { 1 } else { 0 };
            return Some([num, kind]);
        }
        i = i + 1;
    }
    None
}

pub fn parse_cue_index(line: &[u8]) -> Option<[u32; 3]> {
    // "    INDEX 01 00:02:00" -> [index, mm, ss, ff] packed as [index, minutes, seconds] with frames in the low byte of seconds? No:
    // returns [index, lba]. Kept as [index, lba, 0] for a stable shape.
    let mut i: usize = 0;
    while i + 5 < line.len() {
        if line[i] == b'I' && line[i + 1] == b'N' && line[i + 2] == b'D' && line[i + 3] == b'E' && line[i + 4] == b'X' {
            let mut j = i + 5;
            while j < line.len() && (line[j] == b' ' || line[j] == b'\t') {
                j = j + 1;
            }
            let mut idx: u32 = 0;
            while j < line.len() && line[j] >= b'0' && line[j] <= b'9' {
                idx = idx * 10 + (line[j] - b'0') as u32;
                j = j + 1;
            }
            while j < line.len() && (line[j] == b' ' || line[j] == b'\t') {
                j = j + 1;
            }
            let mut mm: u32 = 0;
            while j < line.len() && line[j] >= b'0' && line[j] <= b'9' {
                mm = mm * 10 + (line[j] - b'0') as u32;
                j = j + 1;
            }
            if j < line.len() && line[j] == b':' {
                j = j + 1;
            }
            let mut ss: u32 = 0;
            while j < line.len() && line[j] >= b'0' && line[j] <= b'9' {
                ss = ss * 10 + (line[j] - b'0') as u32;
                j = j + 1;
            }
            if j < line.len() && line[j] == b':' {
                j = j + 1;
            }
            let mut ff: u32 = 0;
            while j < line.len() && line[j] >= b'0' && line[j] <= b'9' {
                ff = ff * 10 + (line[j] - b'0') as u32;
                j = j + 1;
            }
            return Some([idx, msf_to_lba(mm, ss, ff), 0]);
        }
        i = i + 1;
    }
    None
}

pub struct PsxExe {
    pub pc: u32,
    pub gp: u32,
    pub load_address: u32,
    pub load_size: u32,
    pub stack_top: u32,
    pub stack_size: u32,
}

// Manual Clone / Copy / Debug / PartialEq impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for PsxExe {
    fn clone(&self) -> Self {
        Self { pc: self.pc.clone(), gp: self.gp.clone(), load_address: self.load_address.clone(), load_size: self.load_size.clone(), stack_top: self.stack_top.clone(), stack_size: self.stack_size.clone() }
    }
}

impl Copy for PsxExe {}

impl PartialEq for PsxExe {
    fn eq(&self, other: &Self) -> bool {
        self.pc == other.pc && self.gp == other.gp && self.load_address == other.load_address && self.load_size == other.load_size && self.stack_top == other.stack_top && self.stack_size == other.stack_size
    }
}

impl fmt::Debug for PsxExe {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PsxExe")
            .field("pc", &self.pc)
            .field("gp", &self.gp)
            .field("load_address", &self.load_address)
            .field("load_size", &self.load_size)
            .field("stack_top", &self.stack_top)
            .field("stack_size", &self.stack_size)
            .finish()
    }
}


pub fn parse_psx_exe(header: &[u8]) -> Option<PsxExe> {
    if header.len() < 0x800 {
        return None;
    }
    if header[0] != b'P' || header[1] != b'S' || header[2] != b'-' || header[3] != b'X' {
        return None;
    }
    if header[4] != b' ' || header[5] != b'E' || header[6] != b'X' || header[7] != b'E' {
        return None;
    }
    Some(PsxExe {
        pc: read_u32_le(header, 0x10),
        gp: read_u32_le(header, 0x14),
        load_address: read_u32_le(header, 0x18),
        load_size: read_u32_le(header, 0x1c),
        stack_top: read_u32_le(header, 0x30),
        stack_size: read_u32_le(header, 0x34),
    })
}

pub struct TimHeader {
    pub bpp: u32,
    pub has_clut: bool,
    pub clut_x: u16,
    pub clut_y: u16,
    pub clut_w: u16,
    pub clut_h: u16,
    pub image_x: u16,
    pub image_y: u16,
    pub image_w: u16,
    pub image_h: u16,
}

// Manual Clone / Copy / Debug / PartialEq impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for TimHeader {
    fn clone(&self) -> Self {
        Self { bpp: self.bpp.clone(), has_clut: self.has_clut.clone(), clut_x: self.clut_x.clone(), clut_y: self.clut_y.clone(), clut_w: self.clut_w.clone(), clut_h: self.clut_h.clone(), image_x: self.image_x.clone(), image_y: self.image_y.clone(), image_w: self.image_w.clone(), image_h: self.image_h.clone() }
    }
}

impl Copy for TimHeader {}

impl PartialEq for TimHeader {
    fn eq(&self, other: &Self) -> bool {
        self.bpp == other.bpp && self.has_clut == other.has_clut && self.clut_x == other.clut_x && self.clut_y == other.clut_y && self.clut_w == other.clut_w && self.clut_h == other.clut_h && self.image_x == other.image_x && self.image_y == other.image_y && self.image_w == other.image_w && self.image_h == other.image_h
    }
}

impl fmt::Debug for TimHeader {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TimHeader")
            .field("bpp", &self.bpp)
            .field("has_clut", &self.has_clut)
            .field("clut_x", &self.clut_x)
            .field("clut_y", &self.clut_y)
            .field("clut_w", &self.clut_w)
            .field("clut_h", &self.clut_h)
            .field("image_x", &self.image_x)
            .field("image_y", &self.image_y)
            .field("image_w", &self.image_w)
            .field("image_h", &self.image_h)
            .finish()
    }
}


pub fn parse_tim(data: &[u8]) -> Option<TimHeader> {
    if data.len() < 20 {
        return None;
    }
    if read_u32_le(data, 0) != 0x10 {
        return None;
    }
    let flags = read_u32_le(data, 4);
    let bpp = flags & 3;
    let has_clut = flags & 8 != 0;
    let mut offset: usize = 8;
    let mut clut = [0u16; 4];
    if has_clut {
        if data.len() < offset + 12 {
            return None;
        }
        let _clut_size = read_u32_le(data, offset);
        clut[0] = read_u16_le(data, offset + 4);
        clut[1] = read_u16_le(data, offset + 6);
        clut[2] = read_u16_le(data, offset + 8);
        clut[3] = read_u16_le(data, offset + 10);
        offset = offset + 12 + (clut[2] as usize) * (clut[3] as usize) * 2;
    }
    if data.len() < offset + 12 {
        return None;
    }
    let _image_size = read_u32_le(data, offset);
    Some(TimHeader {
        bpp: bpp,
        has_clut: has_clut,
        clut_x: clut[0],
        clut_y: clut[1],
        clut_w: clut[2],
        clut_h: clut[3],
        image_x: read_u16_le(data, offset + 4),
        image_y: read_u16_le(data, offset + 6),
        image_w: read_u16_le(data, offset + 8),
        image_h: read_u16_le(data, offset + 10),
    })
}

pub fn tim_pixel_15_to_rgba(pixel: u16) -> u32 {
    let r = ((pixel & 0x1f) as u32) * 255 / 31;
    let g = (((pixel >> 5) & 0x1f) as u32) * 255 / 31;
    let b = (((pixel >> 10) & 0x1f) as u32) * 255 / 31;
    let a: u32 = if pixel & 0x8000 != 0 { 255 } else { 0 };
    (r << 24) | (g << 16) | (b << 8) | a
}

// How many ROM grants (kind 3) the host supplied: one per
// player-selected disc file, in grants() order.
pub fn rom_count() -> u32 {
    let grants = match crate::gamepkg::grants() {
        Ok(g) => g,
        Err(_) => return 0,
    };
    let mut n: u32 = 0;
    let mut i: usize = 0;
    while i < grants.len() {
        if grants[i].kind == crate::ROM_GRANT_KIND {
            n = n + 1;
        }
        i = i + 1;
    }
    n
}


