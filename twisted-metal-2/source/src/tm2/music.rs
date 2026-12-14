use core::fmt;

// Music, in pure Rust. From reference/OpenTM2 src/music/music.c
// and music.h (read as reference, not copied): each of TM2's
// music tracks can play the disc track, a file, a random file,
// or the folder's files in order. The tracks are the .DA files
// on the disc (one per audio track).
//
// Track table (music.c): FRWYSUB Los Angeles, DISH Moscow,
// PARIS Paris, LAVA Amazonia, RFNEW New York, GLACIER
// Antarctica, DNMSWP Holland, HONG Hong Kong, SWAMP Suicide
// Swamp, CYBURBIA Cyburbia, ROOFTOPS Roof Tops, TMLEVELS Dark
// Tooth (boss), TMLOGO title screen and menus, SHOWDOWN a
// battle's final moments. The secret arenas play another
// arena's track by default; which one is set by the runtime's
// music_remap and is NOT resolved here (no SWAMP.DA exists on
// the disc, so there is no disc track to point at).
//
// Which CD-DA audio track (02-12) plays for an arena is
// CONFIRMED against the disc (2026-11-29, probe_da8): each .DA
// file in the ISO9660 root is the audio track starting at its
// INDEX 01 (file sector 150 of that track's .bin). The .DA
// extent LBAs map to track starts computed from the track file
// sizes, and every one lands exactly 150 sectors in: FRWYSUB
// Track 02, DISH 03, PARIS 04, LAVA 05, RFNEW 06, GLACIER 07,
// DNMSWP 08, HONG 09, TMLEVELS 10, TMLOGO 11, BLANK 12 (silent:
// 0 non-zero bytes in 5 sampled sectors). Playback itself goes
// through the SPU (CD-DA 44.1 kHz stereo, resampled to 48 kHz);
// this module is the track selection and state machine, not the
// decoder.

pub const MUSIC_TRACK_COUNT: usize = 14;

pub enum TrackSetting {
    Disc,
    File,
    Random,
    Order,
    Off,
}

// Manual Clone / Copy / PartialEq / Debug impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for TrackSetting {
    fn clone(&self) -> Self {
        match self {
            Self::Disc => Self::Disc,
            Self::File => Self::File,
            Self::Random => Self::Random,
            Self::Order => Self::Order,
            Self::Off => Self::Off,
        }
    }
}

impl Copy for TrackSetting {}

impl PartialEq for TrackSetting {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Disc, Self::Disc) => true,
            (Self::File, Self::File) => true,
            (Self::Random, Self::Random) => true,
            (Self::Order, Self::Order) => true,
            (Self::Off, Self::Off) => true,
            _ => false,
        }
    }
}

impl fmt::Debug for TrackSetting {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Disc => f.write_str("Disc"),
            Self::File => f.write_str("File"),
            Self::Random => f.write_str("Random"),
            Self::Order => f.write_str("Order"),
            Self::Off => f.write_str("Off"),
        }
    }
}


pub struct MusicTrack {
    pub da_stem: &'static str,
    pub name: &'static str,
    pub setting: TrackSetting,
}

// Manual Clone / Copy / Debug impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for MusicTrack {
    fn clone(&self) -> Self {
        Self { da_stem: self.da_stem, name: self.name, setting: self.setting.clone() }
    }
}

impl Copy for MusicTrack {}

impl fmt::Debug for MusicTrack {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MusicTrack")
            .field("da_stem", &self.da_stem)
            .field("name", &self.name)
            .field("setting", &self.setting)
            .finish()
    }
}


pub const MUSIC_TRACKS: [MusicTrack; MUSIC_TRACK_COUNT] = [
    MusicTrack { da_stem: "FRWYSUB", name: "Los Angeles", setting: TrackSetting::Disc },
    MusicTrack { da_stem: "DISH", name: "Moscow", setting: TrackSetting::Disc },
    MusicTrack { da_stem: "PARIS", name: "Paris", setting: TrackSetting::Disc },
    MusicTrack { da_stem: "LAVA", name: "Amazonia", setting: TrackSetting::Disc },
    MusicTrack { da_stem: "RFNEW", name: "New York", setting: TrackSetting::Disc },
    MusicTrack { da_stem: "GLACIER", name: "Antarctica", setting: TrackSetting::Disc },
    MusicTrack { da_stem: "DNMSWP", name: "Holland", setting: TrackSetting::Disc },
    MusicTrack { da_stem: "HONG", name: "Hong Kong", setting: TrackSetting::Disc },
    MusicTrack { da_stem: "SWAMP", name: "Suicide Swamp", setting: TrackSetting::Disc },
    MusicTrack { da_stem: "CYBURBIA", name: "Cyburbia", setting: TrackSetting::Disc },
    MusicTrack { da_stem: "ROOFTOPS", name: "Roof Tops", setting: TrackSetting::Disc },
    MusicTrack { da_stem: "TMLEVELS", name: "Dark Tooth", setting: TrackSetting::Disc },
    MusicTrack { da_stem: "TMLOGO", name: "Menus", setting: TrackSetting::Disc },
    MusicTrack { da_stem: "SHOWDOWN", name: "Showdown", setting: TrackSetting::Off },
];

// Tournament arena index (0..7) -> music track row.
pub fn track_for_arena(arena: usize) -> Option<usize> {
    if arena < 8 {
        Some(arena)
    } else {
        None
    }
}

// Secret arena level (10..12) -> music track row.
pub fn track_for_secret_arena(level: usize) -> Option<usize> {
    if level == 10 {
        Some(8)
    } else if level == 11 {
        Some(9)
    } else if level == 12 {
        Some(10)
    } else {
        None
    }
}

pub const MENU_TRACK: usize = 12;
pub const BLANK_CD_TRACK: u32 = 12;

// Confirmed .DA stem -> CD-DA audio track, from the disc.
// The stem is the file name without ".DA;1".
pub fn cd_track_for_da(stem: &[u8]) -> Option<u32> {
    if stem == b"FRWYSUB" {
        Some(2)
    } else if stem == b"DISH" {
        Some(3)
    } else if stem == b"PARIS" {
        Some(4)
    } else if stem == b"LAVA" {
        Some(5)
    } else if stem == b"RFNEW" {
        Some(6)
    } else if stem == b"GLACIER" {
        Some(7)
    } else if stem == b"DNMSWP" {
        Some(8)
    } else if stem == b"HONG" {
        Some(9)
    } else if stem == b"TMLEVELS" {
        Some(10)
    } else if stem == b"TMLOGO" {
        Some(11)
    } else if stem == b"BLANK" {
        Some(12)
    } else {
        None
    }
}
pub const BOSS_TRACK: usize = 11;
pub const SHOWDOWN_TRACK: usize = 13;

pub enum AtEnd {
    Repeat,
    Next,
}

// Manual Clone / Copy / PartialEq / Debug impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for AtEnd {
    fn clone(&self) -> Self {
        match self {
            Self::Repeat => Self::Repeat,
            Self::Next => Self::Next,
        }
    }
}

impl Copy for AtEnd {}

impl PartialEq for AtEnd {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Repeat, Self::Repeat) => true,
            (Self::Next, Self::Next) => true,
            _ => false,
        }
    }
}

impl fmt::Debug for AtEnd {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Repeat => f.write_str("Repeat"),
            Self::Next => f.write_str("Next"),
        }
    }
}


pub struct MusicState {
    pub current: usize,
    pub setting: TrackSetting,
    pub showdown_on: bool,
    pub showdown_setting: TrackSetting,
    pub minion_on: bool,
    pub at_end: AtEnd,
    pub order_position: usize,
}

// Manual Clone / Copy / Debug impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for MusicState {
    fn clone(&self) -> Self {
        Self { current: self.current.clone(), setting: self.setting.clone(), showdown_on: self.showdown_on.clone(), showdown_setting: self.showdown_setting.clone(), minion_on: self.minion_on.clone(), at_end: self.at_end.clone(), order_position: self.order_position.clone() }
    }
}

impl Copy for MusicState {}

impl fmt::Debug for MusicState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MusicState")
            .field("current", &self.current)
            .field("setting", &self.setting)
            .field("showdown_on", &self.showdown_on)
            .field("showdown_setting", &self.showdown_setting)
            .field("minion_on", &self.minion_on)
            .field("at_end", &self.at_end)
            .field("order_position", &self.order_position)
            .finish()
    }
}


pub fn new_music() -> MusicState {
    MusicState { current: MENU_TRACK, setting: TrackSetting::Disc, showdown_on: false, showdown_setting: TrackSetting::Off, minion_on: false, at_end: AtEnd::Repeat, order_position: 0 }
}

// Start an arena's music. Returns the track row, or None for an
// arena with no track (secret arenas resolve through the
// runtime remap; see the header note).
pub fn play_arena(music: &mut MusicState, arena: usize) -> Option<usize> {
    if let Some(t) = track_for_arena(arena) {
        music.current = t;
        music.setting = MUSIC_TRACKS[t].setting;
        music.showdown_on = false;
        return Some(t);
    }
    None
}

pub fn play_menu(music: &mut MusicState) -> usize {
    music.current = MENU_TRACK;
    music.setting = MUSIC_TRACKS[MENU_TRACK].setting;
    music.showdown_on = false;
    MENU_TRACK
}

// A battle's final moments switch to the boss fight's track.
// showdown_on stays until a new round (0).
pub fn showdown_play(music: &mut MusicState, on: bool) {
    music.showdown_on = on;
    if on && music.showdown_setting != TrackSetting::Off {
        music.current = BOSS_TRACK;
    }
}

pub fn minion_play(music: &mut MusicState, on: bool) {
    music.minion_on = on;
    if on {
        music.current = BOSS_TRACK;
    }
}

// Next / previous song on a track set to random or order.
// Returns the new order position for order tracks.
pub fn skip_song(music: &mut MusicState, step: i32) -> usize {
    if music.setting == TrackSetting::Order || music.setting == TrackSetting::Random {
        if step > 0 {
            music.order_position = music.order_position + 1;
        } else if step < 0 && music.order_position > 0 {
            music.order_position = music.order_position - 1;
        }
    }
    music.order_position
}

// CD-DA playback: a disc audio track (02-12) is raw 2352-byte
// sectors, 588 stereo frames each, 44.1 kHz, L/R i16 little-
// endian. Each track's .bin starts at INDEX 00, and playback
// starts at INDEX 01, 2 seconds (150 sectors) in, per the cue
// sheet. The player resamples 44.1 kHz -> 48 kHz with the
// SPU's linear resampler (spu::resample_441_to_480): 588 input
// frames yield exactly 640 output frames (588 * 160 / 147),
// and one 60 Hz tick needs 800 output frames.
//
// ROM-grant layout (package-time convention, documented in
// manifest.toml): ROM index = CD track number - 1, so ROM 0
// is Track 01 (data) and ROM 1..11 are audio tracks 02..12.
// The player never reads the ROM itself: the caller feeds it
// sectors (game_main via rom_read, the dev
// launcher from the track .bin), which keeps the guest free
// of closures and function pointers. When the ROM read
// returns 0 bytes (the dev shim), the caller marks the
// player unavailable and it stays silent.
pub const CDDA_SECTOR_BYTES: usize = 2352;
pub const CDDA_FRAMES_PER_SECTOR: usize = 588;
pub const CDDA_PREGAP_SECTORS: u64 = 150;
pub const CDDA_SAMPLE_RATE: u32 = 44100;
pub const AUDIO_SAMPLE_RATE: u32 = 48000;
pub const AUDIO_FRAMES_PER_TICK: usize = 800;

pub struct CddaPlayer {
    pub track: u32,
    pub sector: u64,
    pub sector_count: u64,
    pub ended: bool,
    pub needs_sector: bool,
    in_buf: [i16; CDDA_FRAMES_PER_SECTOR * 2],
    in_pos: usize,
    in_len: usize,
    cur: [i16; 2],
    nxt: [i16; 2],
    phase: u32,
}

pub fn new_cdda() -> CddaPlayer {
    CddaPlayer {
        track: 0,
        sector: CDDA_PREGAP_SECTORS,
        sector_count: 0,
        ended: true,
        needs_sector: true,
        in_buf: [0; CDDA_FRAMES_PER_SECTOR * 2],
        in_pos: 0,
        in_len: 0,
        cur: [0, 0],
        nxt: [0, 0],
        phase: 0,
    }
}

fn cdda_frame_at(buf: &[i16], i: usize) -> [i16; 2] {
    [buf[i * 2], buf[i * 2 + 1]]
}

impl CddaPlayer {
    // Start a track (CD track number 2..12). sector_count is
    // the track's total sectors (file size / 2352); playback
    // runs from the pregap end (sector 150) to sector_count.
    pub fn start(&mut self, track: u32, sector_count: u64) {
        if track < 2 || track > 12 {
            self.track = 0;
            self.ended = true;
            return;
        }
        self.track = track;
        self.sector = CDDA_PREGAP_SECTORS;
        self.sector_count = sector_count;
        self.ended = false;
        self.needs_sector = true;
        self.in_pos = 0;
        self.in_len = 0;
        self.cur = [0, 0];
        self.nxt = [0, 0];
        self.phase = 0;
    }

    pub fn stop(&mut self) {
        self.track = 0;
        self.ended = true;
        self.needs_sector = false;
    }

    // The ROM-grant index for this track (track - 1).
    pub fn rom_index(&self) -> u32 {
        if self.track == 0 { 0 } else { self.track - 1 }
    }

    // Byte offset of the next sector to read in the track.
    pub fn next_sector_offset(&self) -> u64 {
        self.sector * CDDA_SECTOR_BYTES as u64
    }

    pub fn is_ended(&self) -> bool {
        self.ended && self.in_pos >= self.in_len
    }

    // Feed one raw sector (2352 bytes). Returns false when
    // there are no more sectors in the track.
    pub fn feed_sector(&mut self, sector: &[u8]) -> bool {
        if self.sector >= self.sector_count {
            self.ended = true;
            return false;
        }
        let mut n: usize = 0;
        while n < CDDA_FRAMES_PER_SECTOR {
            let off = n * 4;
            if off + 4 <= sector.len() {
                self.in_buf[n * 2] = i16::from_le_bytes([sector[off], sector[off + 1]]);
                self.in_buf[n * 2 + 1] = i16::from_le_bytes([sector[off + 2], sector[off + 3]]);
            } else {
                self.in_buf[n * 2] = 0;
                self.in_buf[n * 2 + 1] = 0;
            }
            n = n + 1;
        }
        self.in_len = CDDA_FRAMES_PER_SECTOR;
        self.in_pos = 0;
        self.nxt = cdda_frame_at(&self.in_buf, 0);
        self.needs_sector = false;
        self.sector = self.sector + 1;
        true
    }

    // One 48 kHz stereo frame, or None when the buffered
    // sector is drained and the caller must feed the next
    // one first (needs_sector), or when the track is over
    // and the buffered tail is drained.
    pub fn next_frame(&mut self) -> Option<[i16; 2]> {
        if self.needs_sector {
            return None;
        }
        if self.ended && self.in_pos >= self.in_len {
            return None;
        }
        let out = crate::tm2::spu::resample_441_to_480(self.cur, self.nxt, self.phase, 160);
        self.phase = self.phase + 147;
        if self.phase >= 160 {
            self.phase = self.phase - 160;
            self.cur = self.nxt;
            self.in_pos = self.in_pos + 1;
            if self.in_pos < self.in_len {
                self.nxt = cdda_frame_at(&self.in_buf, self.in_pos);
            } else {
                self.nxt = [0, 0];
                self.needs_sector = true;
            }
        }
        Some(out)
    }

    // Fill `out` (interleaved i16 L/R) with up to 800
    // frames for one 60 Hz tick. Returns the frame count.
    // The caller must feed a sector first whenever
    // needs_sector is set; when the track ends, the tail
    // drains and the rest stays unwritten.
    pub fn fill_tick(&mut self, out: &mut [i16]) -> usize {
        let mut frames: usize = 0;
        while frames < AUDIO_FRAMES_PER_TICK && frames * 2 + 1 < out.len() {
            match self.next_frame() {
                Some(f) => {
                    out[frames * 2] = f[0];
                    out[frames * 2 + 1] = f[1];
                    frames = frames + 1;
                }
                None => break,
            }
        }
        frames
    }
}

// When a song ends: repeat it, or play the next one.
pub fn at_song_end(music: &mut MusicState) -> bool {
    if music.at_end == AtEnd::Next {
        music.order_position = music.order_position + 1;
        return true;
    }
    false
}


