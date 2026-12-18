// Unified PS1 disc image reader for Twisted Metal 2 (USA).
// Supports BOTH:
//   1. Twisted Metal 2 (USA).zip directly as a single GamePKG ROM grant
//      (parses ZIP Central Directory; caches Track 01 game data LBA 0..12340 in RAM
//       for instant arena/car/menu loads, streams FMV .STR sectors on demand, and
//       streams Red Book CD-DA Tracks 02..12 directly from their ZIP entries).
//   2. Uncompressed raw MODE2/2352 Track 01 .bin (or merged multi-track .bin).
//
// Zero external crates, zero extraction, zero filesystem paths.

use crate::gamepkg;
use crate::inflate::InflateStream;

pub const SECTOR_RAW: usize = 2352;
pub const DATA_CACHE_SECTORS: u32 = 12341; // LBA 0..12340 covers all non-movie game files (~25 MiB user data)
pub const TRACK_COUNT: usize = 12;

// Redump USA Track start LBAs (2s pregap = 150 sectors between Track 1 and Track 2,
// matching the .DA directory entries on Track 01).
// Track 01: 0 .. 177801 sectors (418,187,952 bytes)
// Track 02..12: CD-DA audio tracks (each starts with 150-sector index 00 pregap)
pub struct TrackInfo {
    pub start_lba: u32,
    pub sector_count: u32,
    pub is_audio: bool,
    pub zip_method: u16,
    pub zip_data_off: u64,
    pub zip_comp_size: u64,
    pub zip_uncomp_size: u64,
}

impl TrackInfo {
    pub fn empty() -> TrackInfo {
        TrackInfo {
            start_lba: 0,
            sector_count: 0,
            is_audio: false,
            zip_method: 0,
            zip_data_off: 0,
            zip_comp_size: 0,
            zip_uncomp_size: 0,
        }
    }
}

pub struct Disc {
    pub rom_view: u64,
    pub file_size: u64,
    pub is_zip: bool,
    pub tracks: [TrackInfo; TRACK_COUNT],
    pub track_count: usize,
    pub total_sectors: u32,

    // Cached 2048-byte user data for LBA 0..DATA_CACHE_SECTORS (25.27 MiB)
    // Gives instant O(1) loading for SCUS_943.06, DMD, TMS, TERRAIN, SCREEN, SHELLDB, BIOS!
    pub data_cache: Vec<u8>,
    pub cache_sectors: u32,

    // Active streaming inflate reader for Track 01 movies (LBA >= DATA_CACHE_SECTORS)
    pub t1_stream: Option<InflateStream>,
    pub t1_cur_lba: u32,

    // Active streaming inflate reader for CD-DA audio tracks (Track 02..12)
    pub audio_track_idx: usize,
    pub audio_stream: Option<InflateStream>,
    pub audio_cur_rel_lba: u32,

    // SCUS_943.06 executable bytes (737,280 bytes = 2048 header + 735,232 payload)
    pub exe_bytes: Vec<u8>,
}

fn rd16(b: &[u8], o: usize) -> u16 {
    (b[o] as u16) | ((b[o + 1] as u16) << 8)
}

fn rd32(b: &[u8], o: usize) -> u32 {
    (b[o] as u32)
        | ((b[o + 1] as u32) << 8)
        | ((b[o + 2] as u32) << 16)
        | ((b[o + 3] as u32) << 24)
}

fn parse_track_number(name: &[u8]) -> Option<usize> {
    // Match "(Track NN).bin" case-insensitively
    if name.len() < 14 {
        return None;
    }
    let mut i = 0usize;
    while i + 10 <= name.len() {
        let a = name[i] | 0x20;
        let b = name[i + 1] | 0x20;
        let c = name[i + 2] | 0x20;
        let d = name[i + 3] | 0x20;
        let e = name[i + 4] | 0x20;
        let f = name[i + 5];
        if a == b't' && b == b'r' && c == b'a' && d == b'c' && e == b'k' && f == b' ' {
            let d1 = name[i + 6];
            let d2 = name[i + 7];
            if d1 >= b'0' && d1 <= b'9' && d2 >= b'0' && d2 <= b'9' {
                let n = ((d1 - b'0') as usize) * 10 + ((d2 - b'0') as usize);
                if n >= 1 && n <= TRACK_COUNT {
                    return Some(n - 1);
                }
            }
        }
        i += 1;
    }
    None
}

impl Disc {
    pub fn open_from_grant(rom_grant: u64) -> Option<Disc> {
        if rom_grant == 0 {
            return None;
        }
        let file_size = match gamepkg::file_size(rom_grant) {
            Ok(s) if s >= 65536 => s,
            _ => return None,
        };
        let rom_view = match gamepkg::file_rom_view(rom_grant, 0, file_size) {
            Ok(h) => h,
            Err(_) => return None,
        };

        let mut head = [0u8; 32];
        let got = match gamepkg::file_read(rom_view, 0, &mut head) {
            Ok(n) => n,
            Err(_) => {
                let _ = gamepkg::file_close(rom_view);
                return None;
            }
        };
        if got < 16 {
            let _ = gamepkg::file_close(rom_view);
            return None;
        }

        let is_zip = head[0] == 0x50 && head[1] == 0x4B && head[2] == 0x03 && head[3] == 0x04;
        let mut disc = Disc {
            rom_view,
            file_size,
            is_zip,
            tracks: [
                TrackInfo::empty(),
                TrackInfo::empty(),
                TrackInfo::empty(),
                TrackInfo::empty(),
                TrackInfo::empty(),
                TrackInfo::empty(),
                TrackInfo::empty(),
                TrackInfo::empty(),
                TrackInfo::empty(),
                TrackInfo::empty(),
                TrackInfo::empty(),
                TrackInfo::empty(),
            ],
            track_count: 0,
            total_sectors: 0,
            data_cache: Vec::new(),
            cache_sectors: 0,
            t1_stream: None,
            t1_cur_lba: 0,
            audio_track_idx: 99,
            audio_stream: None,
            audio_cur_rel_lba: 0,
            exe_bytes: Vec::new(),
        };

        if is_zip {
            if !disc.init_zip() {
                let _ = gamepkg::file_close(rom_view);
                return None;
            }
        } else {
            if !disc.init_raw_bin() {
                let _ = gamepkg::file_close(rom_view);
                return None;
            }
        }

        if !disc.load_executable() {
            let _ = gamepkg::file_close(rom_view);
            return None;
        }

        Some(disc)
    }

    fn init_raw_bin(&mut self) -> bool {
        let sectors = (self.file_size / (SECTOR_RAW as u64)) as u32;
        if sectors < 1000 {
            return false;
        }
        self.tracks[0] = TrackInfo {
            start_lba: 0,
            sector_count: sectors,
            is_audio: false,
            zip_method: 0,
            zip_data_off: 0,
            zip_comp_size: self.file_size,
            zip_uncomp_size: self.file_size,
        };
        self.track_count = 1;
        self.total_sectors = sectors;

        // Populate LBA 0..DATA_CACHE_SECTORS cache for instant game file reads
        let to_cache = if sectors < DATA_CACHE_SECTORS { sectors } else { DATA_CACHE_SECTORS };
        self.data_cache = Vec::with_capacity((to_cache as usize) * 2048);
        self.data_cache.resize((to_cache as usize) * 2048, 0u8);
        // Read in chunks of 32 raw sectors (75,264 bytes) for fast startup
        let mut raw_chunk = Vec::with_capacity(32 * SECTOR_RAW);
        raw_chunk.resize(32 * SECTOR_RAW, 0u8);
        let mut lba = 0u32;
        while lba < to_cache {
            let rem = (to_cache - lba) as usize;
            let batch = if rem > 32 { 32 } else { rem };
            let byte_off = (lba as u64) * (SECTOR_RAW as u64);
            let byte_len = batch * SECTOR_RAW;
            match gamepkg::file_read(self.rom_view, byte_off, &mut raw_chunk[..byte_len]) {
                Ok(n) if n == byte_len => {}
                _ => return false,
            }
            let mut s = 0usize;
            while s < batch {
                let src = s * SECTOR_RAW + 24;
                let dst = ((lba as usize) + s) * 2048;
                self.data_cache[dst..dst + 2048].copy_from_slice(&raw_chunk[src..src + 2048]);
                s += 1;
            }
            lba += batch as u32;
        }
        self.cache_sectors = to_cache;
        true
    }

    fn init_zip(&mut self) -> bool {
        // Read last 65,557 bytes to locate End of Central Directory (EOCD: PK\x05\x06)
        let tail_len = if self.file_size > 65557 { 65557usize } else { self.file_size as usize };
        let tail_off = self.file_size - (tail_len as u64);
        let mut tail = Vec::with_capacity(tail_len);
        tail.resize(tail_len, 0u8);
        match gamepkg::file_read(self.rom_view, tail_off, &mut tail) {
            Ok(n) if n == tail_len => {}
            _ => return false,
        }

        let mut eocd_pos = None;
        let mut pos = tail_len.saturating_sub(22);
        loop {
            if tail[pos] == 0x50 && tail[pos + 1] == 0x4B && tail[pos + 2] == 0x05 && tail[pos + 3] == 0x06 {
                eocd_pos = Some(pos);
                break;
            }
            if pos == 0 {
                break;
            }
            pos -= 1;
        }
        let epos = match eocd_pos {
            Some(p) => p,
            None => return false,
        };

        let cd_entries = rd16(&tail, epos + 10) as usize;
        let cd_size = rd32(&tail, epos + 12) as usize;
        let cd_off = rd32(&tail, epos + 16) as u64;
        if cd_size == 0 || cd_size > 1024 * 1024 || cd_off + (cd_size as u64) > self.file_size {
            return false;
        }

        let mut cd = Vec::with_capacity(cd_size);
        cd.resize(cd_size, 0u8);
        match gamepkg::file_read(self.rom_view, cd_off, &mut cd) {
            Ok(n) if n == cd_size => {}
            _ => return false,
        }

        let mut off = 0usize;
        let mut eidx = 0usize;
        while eidx < cd_entries && off + 46 <= cd.len() {
            if cd[off] != 0x50 || cd[off + 1] != 0x4B || cd[off + 2] != 0x01 || cd[off + 3] != 0x02 {
                break;
            }
            let method = rd16(&cd, off + 10);
            let comp_size = rd32(&cd, off + 20) as u64;
            let uncomp_size = rd32(&cd, off + 24) as u64;
            let name_len = rd16(&cd, off + 28) as usize;
            let extra_len = rd16(&cd, off + 30) as usize;
            let comment_len = rd16(&cd, off + 32) as usize;
            let local_hdr_off = rd32(&cd, off + 42) as u64;

            if off + 46 + name_len <= cd.len() {
                let name = &cd[off + 46..off + 46 + name_len];
                if let Some(tidx) = parse_track_number(name) {
                    // Read 30-byte local file header to compute exact compressed data offset
                    let mut lhdr = [0u8; 30];
                    if gamepkg::file_read(self.rom_view, local_hdr_off, &mut lhdr) == Ok(30) {
                        let lname = rd16(&lhdr, 26) as u64;
                        let lextra = rd16(&lhdr, 28) as u64;
                        let data_off = local_hdr_off + 30 + lname + lextra;
                        let secs = (uncomp_size / (SECTOR_RAW as u64)) as u32;
                        self.tracks[tidx] = TrackInfo {
                            start_lba: 0,
                            sector_count: secs,
                            is_audio: tidx != 0,
                            zip_method: method,
                            zip_data_off: data_off,
                            zip_comp_size: comp_size,
                            zip_uncomp_size: uncomp_size,
                        };
                    }
                }
            }

            off += 46 + name_len + extra_len + comment_len;
            eidx += 1;
        }

        if self.tracks[0].sector_count < 1000 {
            return false;
        }

        // Compute exact disc LBA layout matching Twisted Metal 2 (USA).cue:
        // Track 01 starts at LBA 0 (INDEX 01 00:00:00).
        // Tracks 02..12 each have a 150-sector (00:02:00) INDEX 00 pregap inside the .bin file,
        // so Track N's INDEX 01 starts 150 sectors after the end of Track N-1 (Wait: in Redump
        // multi-track .bin/.cue, INDEX 00 00:00:00 + INDEX 01 00:02:00 means the 150 pregap
        // sectors are AT THE BEGINNING of Track N's .bin file!).
        // Let's verify: Track 01 = 177801 sectors (LBA 0..177800), plus 150-sector pregap inside
        // Track 02 = Track 02 INDEX 01 is at LBA 177801 + 150 = 177951 = FRWYSUB.DA! EXACT MATCH!!
        let mut cur_lba = 0u32;
        let mut count = 0usize;
        let mut t = 0usize;
        while t < TRACK_COUNT {
            if self.tracks[t].sector_count > 0 {
                self.tracks[t].start_lba = cur_lba;
                cur_lba += self.tracks[t].sector_count;
                count = t + 1;
            }
            t += 1;
        }
        self.track_count = count;
        self.total_sectors = cur_lba;

        // Decompress Track 01 LBA 0..DATA_CACHE_SECTORS into fast 2048-byte sector cache (~25 MiB)
        let to_cache = if self.tracks[0].sector_count < DATA_CACHE_SECTORS {
            self.tracks[0].sector_count
        } else {
            DATA_CACHE_SECTORS
        };
        self.data_cache = Vec::with_capacity((to_cache as usize) * 2048);
        self.data_cache.resize((to_cache as usize) * 2048, 0u8);

        let mut raw_sec = [0u8; SECTOR_RAW];
        if self.tracks[0].zip_method == 0 {
            // Stored uncompressed
            let mut lba = 0u32;
            while lba < to_cache {
                let off = self.tracks[0].zip_data_off + (lba as u64) * (SECTOR_RAW as u64);
                if gamepkg::file_read(self.rom_view, off, &mut raw_sec) != Ok(SECTOR_RAW) {
                    return false;
                }
                let dst = (lba as usize) * 2048;
                self.data_cache[dst..dst + 2048].copy_from_slice(&raw_sec[24..24 + 2048]);
                lba += 1;
            }
        } else if self.tracks[0].zip_method == 8 {
            // Deflate
            let mut st = InflateStream::new(
                self.rom_view,
                self.tracks[0].zip_data_off,
                self.tracks[0].zip_comp_size,
            );
            let mut lba = 0u32;
            while lba < to_cache {
                let got = st.read(&mut raw_sec);
                if got != SECTOR_RAW {
                    return false;
                }
                let dst = (lba as usize) * 2048;
                self.data_cache[dst..dst + 2048].copy_from_slice(&raw_sec[24..24 + 2048]);
                lba += 1;
            }
            // Keep stream positioned right at DATA_CACHE_SECTORS for immediate movie reads!
            self.t1_cur_lba = to_cache;
            self.t1_stream = Some(st);
        } else {
            return false;
        }
        self.cache_sectors = to_cache;
        true
    }

    fn load_executable(&mut self) -> bool {
        // SCUS_943.06 is at LBA 24, size 737,280 bytes (360 sectors)
        let exe_size = 737280usize;
        if self.cache_sectors < 24 + 360 {
            return false;
        }
        let start = 24 * 2048;
        let end = start + exe_size;
        if end > self.data_cache.len() {
            return false;
        }
        if &self.data_cache[start..start + 8] != b"PS-X EXE" {
            return false;
        }
        self.exe_bytes = Vec::with_capacity(exe_size);
        self.exe_bytes.extend_from_slice(&self.data_cache[start..end]);
        true
    }

    // Track 1..12 INDEX 01 start LBA (for GetTD BIOS/CDROM command).
    // Track 1 starts at LBA 0 (00:02:00 MSF). Tracks 2..12 have 150-sector pregap inside their .bin.
    pub fn track_index01_lba(&self, track_num: usize) -> u32 {
        if track_num == 0 || track_num > self.track_count {
            return self.total_sectors;
        }
        let t = &self.tracks[track_num - 1];
        if track_num == 1 {
            t.start_lba
        } else {
            t.start_lba + 150
        }
    }

    // Read a full 2352-byte raw sector at disc LBA.
    // For cached Track 01 game data (LBA < DATA_CACHE_SECTORS), synthesizes the standard
    // MODE2/2352 header + 2048-byte user data directly from RAM in O(1)!
    pub fn read_raw_sector(&mut self, lba: u32, out: &mut [u8; SECTOR_RAW]) -> bool {
        if lba < self.cache_sectors {
            // Fast O(1) path from RAM cache (synthesizes valid Mode 2 Form 1 header + subheader)
            let mut i = 0usize;
            while i < 24 { out[i] = 0; i += 1; }
            out[1] = 0xFF; out[2] = 0xFF; out[3] = 0xFF; out[4] = 0xFF; out[5] = 0xFF;
            out[6] = 0xFF; out[7] = 0xFF; out[8] = 0xFF; out[9] = 0xFF; out[10] = 0xFF;
            let abs_lba = lba + 150;
            let m = abs_lba / (75 * 60);
            let s = (abs_lba / 75) % 60;
            let f = abs_lba % 75;
            out[12] = (((m / 10) << 4) | (m % 10)) as u8;
            out[13] = (((s / 10) << 4) | (s % 10)) as u8;
            out[14] = (((f / 10) << 4) | (f % 10)) as u8;
            out[15] = 2; // Mode 2
            // Subheader (bytes 16..23): file=0, chan=0, submode=0x08 (Data), coding=0
            out[18] = 0x08;
            out[22] = 0x08;
            let src = (lba as usize) * 2048;
            out[24..24 + 2048].copy_from_slice(&self.data_cache[src..src + 2048]);
            let mut k = 24 + 2048;
            while k < SECTOR_RAW { out[k] = 0; k += 1; }
            return true;
        }

        if !self.is_zip {
            if lba >= self.tracks[0].sector_count {
                // Beyond Track 01 in single-bin mode: return silence
                let mut i = 0usize;
                while i < SECTOR_RAW { out[i] = 0; i += 1; }
                return true;
            }
            let off = (lba as u64) * (SECTOR_RAW as u64);
            return gamepkg::file_read(self.rom_view, off, out) == Ok(SECTOR_RAW);
        }

        // ZIP mode: find which track contains `lba`
        let mut tidx = 0usize;
        let mut found = false;
        while tidx < self.track_count {
            let start = self.tracks[tidx].start_lba;
            let end = start + self.tracks[tidx].sector_count;
            if lba >= start && lba < end {
                found = true;
                break;
            }
            tidx += 1;
        }
        if !found {
            let mut i = 0usize;
            while i < SECTOR_RAW { out[i] = 0; i += 1; }
            return false;
        }

        let rel_lba = lba - self.tracks[tidx].start_lba;
        let method = self.tracks[tidx].zip_method;
        let data_off = self.tracks[tidx].zip_data_off;
        let comp_size = self.tracks[tidx].zip_comp_size;

        if method == 0 {
            let off = data_off + (rel_lba as u64) * (SECTOR_RAW as u64);
            return gamepkg::file_read(self.rom_view, off, out) == Ok(SECTOR_RAW);
        }

        if tidx == 0 {
            // Track 01 streaming (FMV .STR movies)
            if self.t1_stream.is_none() || rel_lba < self.t1_cur_lba {
                let mut st = InflateStream::new(self.rom_view, data_off, comp_size);
                if rel_lba > 0 {
                    if !st.skip((rel_lba as u64) * (SECTOR_RAW as u64)) {
                        return false;
                    }
                }
                self.t1_cur_lba = rel_lba;
                self.t1_stream = Some(st);
            } else if rel_lba > self.t1_cur_lba {
                let delta = (rel_lba - self.t1_cur_lba) as u64;
                if let Some(st) = self.t1_stream.as_mut() {
                    if !st.skip(delta * (SECTOR_RAW as u64)) {
                        return false;
                    }
                }
                self.t1_cur_lba = rel_lba;
            }
            if let Some(st) = self.t1_stream.as_mut() {
                let got = st.read(out);
                if got == SECTOR_RAW {
                    self.t1_cur_lba += 1;
                    return true;
                }
            }
            false
        } else {
            // Audio Track 02..12 streaming (CD-DA)
            if self.audio_track_idx != tidx || self.audio_stream.is_none() || rel_lba < self.audio_cur_rel_lba {
                let mut st = InflateStream::new(self.rom_view, data_off, comp_size);
                if rel_lba > 0 {
                    if !st.skip((rel_lba as u64) * (SECTOR_RAW as u64)) {
                        return false;
                    }
                }
                self.audio_track_idx = tidx;
                self.audio_cur_rel_lba = rel_lba;
                self.audio_stream = Some(st);
            } else if rel_lba > self.audio_cur_rel_lba {
                let delta = (rel_lba - self.audio_cur_rel_lba) as u64;
                if let Some(st) = self.audio_stream.as_mut() {
                    if !st.skip(delta * (SECTOR_RAW as u64)) {
                        return false;
                    }
                }
                self.audio_cur_rel_lba = rel_lba;
            }
            if let Some(st) = self.audio_stream.as_mut() {
                let got = st.read(out);
                if got == SECTOR_RAW {
                    self.audio_cur_rel_lba += 1;
                    return true;
                }
            }
            false
        }
    }

    pub fn close(&mut self) {
        if self.rom_view != 0 {
            let _ = gamepkg::file_close(self.rom_view);
            self.rom_view = 0;
        }
    }
}
