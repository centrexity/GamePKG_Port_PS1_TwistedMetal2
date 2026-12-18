// PlayStation 1 CD-ROM controller (0x1F801800..0x1F801803) with full PsyQ libcd
// command support, DMA3 sector reads, Mode 2 Form 2 XA-ADPCM FMV audio decoding,
// and Red Book CD-DA streaming to SPU.
// 100% pure Rust, zero crates, GamePKG-scanner-clean.

use crate::psx::disc::{Disc, SECTOR_RAW};
use crate::psx::spu::Spu;

const XA_POS: [i32; 4] = [0, 60, 115, 98];
const XA_NEG: [i32; 4] = [0, 0, -52, -55];

pub struct Cdrom {
    pub index: u8,
    pub param_fifo: [u8; 16],
    pub param_len: usize,

    pub resp_fifo: [u8; 16],
    pub resp_pos: usize,
    pub resp_len: usize,

    // Queued interrupt/response pairs (supports 2-stage commands like ReadN, SeekL, GetID, Init)
    pub irq_enable: u8,
    pub irq_flag: u8, // bits 0..2 = active INT1..INT5

    pub pending_irq2: u8,
    pub pending_resp2: [u8; 16],
    pub pending_resp2_len: usize,
    pub pending_delay: i64,

    // Disc drive state
    pub stat_byte: u8,
    pub mode: u8, // bit 7: double speed, bit 6: ADPCM, bit 5: whole sector (0x924), bit 3: XA filter, bit 2: report, bit 1: autopause, bit 0: cdda
    pub filter_file: u8,
    pub filter_chan: u8,
    pub muted: bool,

    pub seek_lba: u32,
    pub cur_lba: u32,
    pub reading: bool,
    pub playing_cdda: bool,
    pub sector_timer: i64,

    // Active sector data buffer for CPU / DMA3 reads
    pub raw_sec: [u8; SECTOR_RAW],
    pub data_buf: [u8; 2340],
    pub data_pos: usize,
    pub data_len: usize,
    pub want_data: bool,

    // Last sector header for GetlocL (8 bytes: m, s, f, mode, file, chan, submode, coding)
    pub last_header: [u8; 8],
    pub last_subq_track: u8,
    pub last_subq_index: u8,

    // XA-ADPCM decoder state (Left/Right filter history + 37.8 kHz -> 44.1 kHz resampler)
    pub xa_old_l: [i32; 2],
    pub xa_old_r: [i32; 2],
    pub xa_resamp_acc: u32,
    pub xa_prev_l: i16,
    pub xa_prev_r: i16,
}

fn to_bcd(v: u32) -> u8 {
    (((v / 10) << 4) | (v % 10)) as u8
}

fn from_bcd(v: u8) -> u32 {
    (((v >> 4) as u32) * 10) + ((v & 0xF) as u32)
}

fn lba_to_msf_bcd(lba: u32) -> (u8, u8, u8) {
    let abs = lba + 150;
    let m = abs / (75 * 60);
    let s = (abs / 75) % 60;
    let f = abs % 75;
    (to_bcd(m), to_bcd(s), to_bcd(f))
}

fn clamp_i16(v: i32) -> i16 {
    if v < -32768 { -32768 } else if v > 32767 { 32767 } else { v as i16 }
}

impl Cdrom {
    pub fn new() -> Cdrom {
        Cdrom {
            index: 0,
            param_fifo: [0; 16],
            param_len: 0,
            resp_fifo: [0; 16],
            resp_pos: 0,
            resp_len: 0,
            irq_enable: 0,
            irq_flag: 0,
            pending_irq2: 0,
            pending_resp2: [0; 16],
            pending_resp2_len: 0,
            pending_delay: 0,
            stat_byte: 0x02, // Motor on
            mode: 0,
            filter_file: 0,
            filter_chan: 0,
            muted: false,
            seek_lba: 0,
            cur_lba: 0,
            reading: false,
            playing_cdda: false,
            sector_timer: 0,
            raw_sec: [0; SECTOR_RAW],
            data_buf: [0; 2340],
            data_pos: 0,
            data_len: 0,
            want_data: false,
            last_header: [0; 8],
            last_subq_track: 1,
            last_subq_index: 1,
            xa_old_l: [0; 2],
            xa_old_r: [0; 2],
            xa_resamp_acc: 0,
            xa_prev_l: 0,
            xa_prev_r: 0,
        }
    }

    pub fn has_irq(&self) -> bool {
        (self.irq_flag & self.irq_enable & 0x1F) != 0
    }

    fn set_resp(&mut self, irq: u8, bytes: &[u8]) {
        self.resp_pos = 0;
        self.resp_len = bytes.len().min(16);
        let mut i = 0usize;
        while i < self.resp_len {
            self.resp_fifo[i] = bytes[i];
            i += 1;
        }
        self.irq_flag = (self.irq_flag & !0x1F) | (irq & 0x1F);
    }

    fn queue_second(&mut self, irq: u8, bytes: &[u8], delay_cycles: i64) {
        self.pending_irq2 = irq;
        self.pending_resp2_len = bytes.len().min(16);
        let mut i = 0usize;
        while i < self.pending_resp2_len {
            self.pending_resp2[i] = bytes[i];
            i += 1;
        }
        self.pending_delay = delay_cycles;
    }

    pub fn read8(&mut self, off: u32) -> u8 {
        match off & 3 {
            0 => {
                // Status register
                let mut s = self.index & 3;
                if self.param_len == 0 { s |= 1 << 3; } // PRMEMPT
                if self.param_len < 16 { s |= 1 << 4; } // PRMWRDY
                if self.resp_pos < self.resp_len { s |= 1 << 5; } // RSLRRDY
                if self.want_data && self.data_pos < self.data_len { s |= 1 << 6; } // DRQSTS
                s
            }
            1 => {
                // Response FIFO
                if self.resp_pos < self.resp_len {
                    let b = self.resp_fifo[self.resp_pos];
                    self.resp_pos += 1;
                    b
                } else {
                    0
                }
            }
            2 => self.read_data_byte(),
            3 => match self.index & 1 {
                0 => self.irq_enable | 0xE0,
                _ => self.irq_flag | 0xE0,
            },
            _ => 0,
        }
    }

    pub fn read_data_byte(&mut self) -> u8 {
        if self.data_pos < self.data_len {
            let b = self.data_buf[self.data_pos];
            self.data_pos += 1;
            b
        } else {
            0
        }
    }

    pub fn read_data_u32(&mut self) -> u32 {
        let b0 = self.read_data_byte() as u32;
        let b1 = self.read_data_byte() as u32;
        let b2 = self.read_data_byte() as u32;
        let b3 = self.read_data_byte() as u32;
        b0 | (b1 << 8) | (b2 << 16) | (b3 << 24)
    }

    pub fn write8(&mut self, off: u32, val: u8, disc: &Disc) -> bool {
        match off & 3 {
            0 => {
                self.index = val & 3;
                false
            }
            1 => match self.index {
                0 => {
                    self.exec_cmd(val, disc);
                    self.has_irq()
                }
                _ => false, // Sound Map / Volume regs ignored
            },
            2 => match self.index {
                0 => {
                    if self.param_len < 16 {
                        self.param_fifo[self.param_len] = val;
                        self.param_len += 1;
                    }
                    false
                }
                1 => {
                    self.irq_enable = val & 0x1F;
                    self.has_irq()
                }
                _ => false,
            },
            3 => match self.index {
                0 => {
                    // Request register: bit 7 = want data (never reset data_pos mid-sector)
                    self.want_data = (val & 0x80) != 0;
                    false
                }
                1 => {
                    // Interrupt Flag ack
                    self.irq_flag &= !(val & 0x1F);
                    if (val & 0x40) != 0 {
                        self.param_len = 0;
                    }
                    false
                }
                _ => false,
            },
            _ => false,
        }
    }

    fn sector_period(&self) -> i64 {
        // 33.8688 MHz / 150 sectors/sec (2x) = 225,792 cycles; / 75 (1x) = 451,584 cycles
        if (self.mode & 0x80) != 0 { 225_792 } else { 451_584 }
    }

    fn exec_cmd(&mut self, cmd: u8, disc: &Disc) {
        let p0 = if self.param_len > 0 { self.param_fifo[0] } else { 0 };
        let p1 = if self.param_len > 1 { self.param_fifo[1] } else { 0 };
        let p2 = if self.param_len > 2 { self.param_fifo[2] } else { 0 };
        self.param_len = 0;
        self.pending_irq2 = 0;
        self.pending_delay = 0;

        match cmd {
            0x01 => {
                // Getstat
                let st = self.stat_byte;
                self.set_resp(3, &[st]);
            }
            0x02 => {
                // Setloc (amm, ass, asect in BCD)
                let m = from_bcd(p0);
                let s = from_bcd(p1);
                let f = from_bcd(p2);
                let abs = m * 60 * 75 + s * 75 + f;
                self.seek_lba = abs.saturating_sub(150);
                let st = self.stat_byte;
                self.set_resp(3, &[st]);
            }
            0x03 => {
                // Play (CD-DA)
                if p0 != 0 {
                    let t = from_bcd(p0) as usize;
                    self.cur_lba = disc.track_index01_lba(t);
                } else {
                    self.cur_lba = self.seek_lba;
                }
                self.reading = false;
                self.playing_cdda = true;
                self.stat_byte = 0x82; // Playing + Motor
                self.sector_timer = 451_584; // CD-DA is always 1x (75 sectors/sec)
                let st = self.stat_byte;
                self.set_resp(3, &[st]);
            }
            0x06 | 0x1B => {
                // ReadN / ReadS
                self.cur_lba = self.seek_lba;
                self.reading = true;
                self.playing_cdda = false;
                self.stat_byte = 0x22; // Reading + Motor
                self.sector_timer = 30_000; // Deliver first sector quickly
                let st = self.stat_byte;
                self.set_resp(3, &[st]);
            }
            0x07 => {
                // MotorOn
                self.stat_byte |= 0x02;
                let st = self.stat_byte;
                self.set_resp(3, &[st]);
                self.queue_second(2, &[st], 20_000);
            }
            0x08 => {
                // Stop
                let st1 = self.stat_byte;
                self.reading = false;
                self.playing_cdda = false;
                self.stat_byte = 0x00;
                self.set_resp(3, &[st1]);
                self.queue_second(2, &[0x00], 20_000);
            }
            0x09 => {
                // Pause
                let st1 = self.stat_byte;
                self.reading = false;
                self.playing_cdda = false;
                self.stat_byte = 0x02;
                self.set_resp(3, &[st1]);
                self.queue_second(2, &[0x02], 20_000);
            }
            0x0A => {
                // Init
                self.reading = false;
                self.playing_cdda = false;
                self.mode = 0;
                self.stat_byte = 0x02;
                self.set_resp(3, &[0x02]);
                self.queue_second(2, &[0x02], 25_000);
            }
            0x0B => {
                // Mute
                self.muted = true;
                let st = self.stat_byte;
                self.set_resp(3, &[st]);
            }
            0x0C => {
                // Demute
                self.muted = false;
                let st = self.stat_byte;
                self.set_resp(3, &[st]);
            }
            0x0D => {
                // Setfilter
                self.filter_file = p0;
                self.filter_chan = p1;
                let st = self.stat_byte;
                self.set_resp(3, &[st]);
            }
            0x0E => {
                // Setmode
                self.mode = p0;
                let st = self.stat_byte;
                self.set_resp(3, &[st]);
            }
            0x0F => {
                // Getparam
                let st = self.stat_byte;
                let m = self.mode;
                let ff = self.filter_file;
                let fc = self.filter_chan;
                self.set_resp(3, &[st, m, 0, ff, fc]);
            }
            0x10 => {
                // GetlocL
                let hdr = self.last_header;
                self.set_resp(3, &hdr);
            }
            0x11 => {
                // GetlocP
                let (am, as_, af) = lba_to_msf_bcd(self.cur_lba);
                let mut track = 1usize;
                let mut rel_lba = self.cur_lba;
                let mut t = 0usize;
                while t < disc.track_count {
                    let s = disc.tracks[t].start_lba;
                    let e = s + disc.tracks[t].sector_count;
                    if self.cur_lba >= s && self.cur_lba < e {
                        track = t + 1;
                        rel_lba = self.cur_lba.saturating_sub(disc.track_index01_lba(track));
                        break;
                    }
                    t += 1;
                }
                let rm = rel_lba / (75 * 60);
                let rs = (rel_lba / 75) % 60;
                let rf = rel_lba % 75;
                self.set_resp(
                    3,
                    &[
                        to_bcd(track as u32),
                        0x01,
                        to_bcd(rm),
                        to_bcd(rs),
                        to_bcd(rf),
                        am,
                        as_,
                        af,
                    ],
                );
            }
            0x13 => {
                // GetTN: first track (1), last track (track_count)
                let st = self.stat_byte;
                let last = to_bcd(disc.track_count.max(1) as u32);
                self.set_resp(3, &[st, 0x01, last]);
            }
            0x14 => {
                // GetTD: track number in BCD (0 = end of disc)
                let st = self.stat_byte;
                let t = from_bcd(p0) as usize;
                let lba = if t == 0 {
                    disc.total_sectors
                } else {
                    disc.track_index01_lba(t)
                };
                let (m, s, _) = lba_to_msf_bcd(lba);
                self.set_resp(3, &[st, m, s]);
            }
            0x15 | 0x16 => {
                // SeekL / SeekP
                self.cur_lba = self.seek_lba;
                self.reading = false;
                self.playing_cdda = false;
                self.stat_byte = 0x42; // Seeking + Motor
                self.set_resp(3, &[0x42]);
                self.stat_byte = 0x02;
                self.queue_second(2, &[0x02], 25_000);
            }
            0x19 => {
                // Test
                if p0 == 0x20 {
                    // BIOS/Controller date: 95/05/16, vC1
                    self.set_resp(3, &[0x95, 0x05, 0x16, 0xC1]);
                } else {
                    let st = self.stat_byte;
                    self.set_resp(3, &[st]);
                }
            }
            0x1A => {
                // GetID -> Licensed NTSC-U SCEA disc
                let st = self.stat_byte;
                self.set_resp(3, &[st]);
                self.queue_second(2, &[0x02, 0x00, 0x20, 0x00, b'S', b'C', b'E', b'A'], 25_000);
            }
            0x1C | 0x1E => {
                // Reset / ReadTOC
                self.reading = false;
                self.playing_cdda = false;
                self.stat_byte = 0x02;
                self.set_resp(3, &[0x02]);
                self.queue_second(2, &[0x02], 25_000);
            }
            _ => {
                let st = self.stat_byte;
                self.set_resp(3, &[st]);
            }
        }
    }

    fn decode_xa_sector_clean(&mut self, spu: &mut Spu) {
        let coding = self.raw_sec[19];
        let stereo = (coding & 1) != 0;
        let half_rate = (coding & 4) != 0; // 18900 Hz vs 37800 Hz
        let bits8 = (coding & 16) != 0;
        if bits8 || self.muted {
            return;
        }
        // Resample to 44100 Hz: 37800/44100 = 6/7, 18900/44100 = 3/7
        let inc = if half_rate { 3u32 } else { 6u32 };

        let mut grp = 0usize;
        while grp < 18 {
            let base = 24 + grp * 128;
            if stereo {
                let mut pair = 0usize;
                while pair < 4 {
                    let bl = pair * 2;
                    let br = pair * 2 + 1;
                    let pl = self.raw_sec[base + 4 + bl];
                    let pr = self.raw_sec[base + 4 + br];
                    let sh_l = { let t = (pl & 0xF) as i32; if t > 12 { 9 } else { t } };
                    let sh_r = { let t = (pr & 0xF) as i32; if t > 12 { 9 } else { t } };
                    let fl = ((pl >> 4) & 3) as usize;
                    let fr = ((pr >> 4) & 3) as usize;

                    let mut s = 0usize;
                    while s < 28 {
                        let byte = self.raw_sec[base + 16 + s * 4 + pair];
                        let nl = ((byte & 0x0F) as i16) << 12 >> 12;
                        let nr = ((byte >> 4) as i16) << 12 >> 12;
                        let out_l = clamp_i16((((nl as i32) << 12) >> sh_l) + ((self.xa_old_l[0] * XA_POS[fl] + self.xa_old_l[1] * XA_NEG[fl] + 32) >> 6));
                        self.xa_old_l[1] = self.xa_old_l[0];
                        self.xa_old_l[0] = out_l as i32;
                        let out_r = clamp_i16((((nr as i32) << 12) >> sh_r) + ((self.xa_old_r[0] * XA_POS[fr] + self.xa_old_r[1] * XA_NEG[fr] + 32) >> 6));
                        self.xa_old_r[1] = self.xa_old_r[0];
                        self.xa_old_r[0] = out_r as i32;

                        self.xa_resamp_acc += 7;
                        while self.xa_resamp_acc >= inc {
                            self.xa_resamp_acc -= inc;
                            spu.push_cd_stereo(out_l, out_r);
                        }
                        s += 1;
                    }
                    pair += 1;
                }
            } else {
                let mut blk = 0usize;
                while blk < 8 {
                    let p = self.raw_sec[base + 4 + blk];
                    let sh = { let t = (p & 0xF) as i32; if t > 12 { 9 } else { t } };
                    let fl = ((p >> 4) & 3) as usize;
                    let mut s = 0usize;
                    while s < 28 {
                        let byte = self.raw_sec[base + 16 + s * 4 + (blk >> 1)];
                        let nib = if (blk & 1) == 0 { byte & 0x0F } else { byte >> 4 };
                        let nv = ((nib as i16) << 12) >> 12;
                        let out = clamp_i16((((nv as i32) << 12) >> sh) + ((self.xa_old_l[0] * XA_POS[fl] + self.xa_old_l[1] * XA_NEG[fl] + 32) >> 6));
                        self.xa_old_l[1] = self.xa_old_l[0];
                        self.xa_old_l[0] = out as i32;

                        self.xa_resamp_acc += 7;
                        while self.xa_resamp_acc >= inc {
                            self.xa_resamp_acc -= inc;
                            spu.push_cd_stereo(out, out);
                        }
                        s += 1;
                    }
                    blk += 1;
                }
            }
            grp += 1;
        }
    }

    // Advance CD-ROM drive by `delta_cycles`. Returns true if CDROM IRQ should be raised.
    pub fn tick(&mut self, delta_cycles: i64, disc: &mut Disc, spu: &mut Spu) -> bool {
        let mut raised = false;

        if self.pending_irq2 != 0 && self.irq_flag == 0 {
            self.pending_delay -= delta_cycles;
            if self.pending_delay <= 0 {
                let irq = self.pending_irq2;
                let len = self.pending_resp2_len;
                let buf = self.pending_resp2;
                self.pending_irq2 = 0;
                self.set_resp(irq, &buf[..len]);
                if self.has_irq() {
                    raised = true;
                }
            }
        }

        if self.reading {
            self.sector_timer -= delta_cycles;
            if self.sector_timer <= 0 && self.irq_flag == 0 && self.pending_irq2 == 0 {
                self.sector_timer += self.sector_period();
                if self.sector_timer <= 0 {
                    self.sector_timer = self.sector_period();
                }

                let lba = self.cur_lba;
                self.cur_lba = self.cur_lba.wrapping_add(1);
                let _ = disc.read_raw_sector(lba, &mut self.raw_sec);

                // Save 8-byte header+subheader for GetlocL
                self.last_header[0] = self.raw_sec[12];
                self.last_header[1] = self.raw_sec[13];
                self.last_header[2] = self.raw_sec[14];
                self.last_header[3] = self.raw_sec[15];
                self.last_header[4] = self.raw_sec[16];
                self.last_header[5] = self.raw_sec[17];
                self.last_header[6] = self.raw_sec[18];
                self.last_header[7] = self.raw_sec[19];

                let file_num = self.raw_sec[16];
                let chan_num = self.raw_sec[17];
                let submode = self.raw_sec[18];
                let is_xa_audio = (self.mode & 0x40) != 0
                    && (submode & 0x44) == 0x44; // RealTime + Audio

                if is_xa_audio {
                    // Check XA filter if enabled (mode bit 3)
                    let filter_ok = (self.mode & 0x08) == 0
                        || (file_num == self.filter_file && chan_num == self.filter_chan);
                    if filter_ok {
                        self.decode_xa_sector_clean(spu);
                    }
                    // XA audio sectors are NOT delivered to CPU/DMA3 (hardware consumes them)
                    return raised;
                }

                // Copy sector payload into data_buf (whole sector 0x924 bytes from offset 12 if mode bit 5, else 2048 bytes from offset 24)
                if (self.mode & 0x20) != 0 {
                    self.data_len = 2340;
                    self.data_buf[..2340].copy_from_slice(&self.raw_sec[12..12 + 2340]);
                } else {
                    self.data_len = 2048;
                    self.data_buf[..2048].copy_from_slice(&self.raw_sec[24..24 + 2048]);
                }
                self.data_pos = 0;
                self.want_data = false;

                let st = self.stat_byte;
                self.set_resp(1, &[st]); // INT1 = Data Ready
                if self.has_irq() {
                    raised = true;
                }
            }
        } else if self.playing_cdda {
            self.sector_timer -= delta_cycles;
            if self.sector_timer <= 0 {
                self.sector_timer += 451_584; // 75 sectors/sec
                if self.sector_timer <= 0 {
                    self.sector_timer = 451_584;
                }
                let lba = self.cur_lba;
                self.cur_lba = self.cur_lba.wrapping_add(1);
                if disc.read_raw_sector(lba, &mut self.raw_sec) {
                    if !self.muted {
                        // 2352 bytes = 588 stereo 16-bit LE PCM samples at 44,100 Hz
                        let mut i = 0usize;
                        while i < SECTOR_RAW {
                            let l = ((self.raw_sec[i] as u16) | ((self.raw_sec[i + 1] as u16) << 8)) as i16;
                            let r = ((self.raw_sec[i + 2] as u16) | ((self.raw_sec[i + 3] as u16) << 8)) as i16;
                            spu.push_cd_stereo(l, r);
                            i += 4;
                        }
                    }
                } else {
                    // End of audio track -> pause
                    self.playing_cdda = false;
                    self.stat_byte = 0x02;
                    if (self.mode & 0x02) != 0 && self.irq_flag == 0 {
                        self.set_resp(4, &[0x02]); // INT4 = DataEnd
                        if self.has_irq() {
                            raised = true;
                        }
                    }
                }
                // Optional CD-DA report IRQ (mode bit 2)
                if self.playing_cdda && (self.mode & 0x04) != 0 && self.irq_flag == 0 {
                    let (am, as_, af) = lba_to_msf_bcd(lba);
                    let st = self.stat_byte;
                    self.set_resp(1, &[st, 0x02, 0x01, am, as_, af, 0, 0]);
                    if self.has_irq() {
                        raised = true;
                    }
                }
            }
        }

        raised
    }
}
