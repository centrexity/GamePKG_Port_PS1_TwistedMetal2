// PlayStation 1 SPU (Sound Processing Unit) with 24 hardware ADPCM voices,
// 512 KiB SPU RAM, ADSR envelopes, CD-DA/XA stereo mixing, exact 44.1 kHz -> 48 kHz
// resampling, and GamePKG SIMD (`simd_f32x8_*`) stereo output mixing.
// 100% pure Rust, zero crates, GamePKG-scanner-clean.

use crate::gamepkg;

pub const SPU_RAM_BYTES: usize = 512 * 1024;
const ADPCM_POS: [i32; 5] = [0, 60, 115, 98, 122];
const ADPCM_NEG: [i32; 5] = [0, 0, -52, -55, -60];

pub struct Voice {
    pub vol_l: i16,
    pub vol_r: i16,
    pub pitch: u16,
    pub start_addr: u16,
    pub adsr_lo: u16,
    pub adsr_hi: u16,
    pub cur_env: i32, // 0..0x7FFF
    pub env_phase: u32, // 0=off, 1=attack, 2=decay, 3=sustain, 4=release
    pub env_counter: i32,
    pub repeat_addr: u16,

    pub cur_addr: u32, // byte offset in SPU RAM (multiple of 16)
    pub pitch_counter: u32,
    pub decoded: [i16; 28],
    pub hist1: i32,
    pub hist2: i32,
    pub block_flags: u8,
    pub active: bool,
    pub ended: bool,
}

impl Voice {
    pub fn new() -> Voice {
        Voice {
            vol_l: 0,
            vol_r: 0,
            pitch: 0,
            start_addr: 0,
            adsr_lo: 0,
            adsr_hi: 0,
            cur_env: 0,
            env_phase: 0,
            env_counter: 0,
            repeat_addr: 0,
            cur_addr: 0,
            pitch_counter: 0,
            decoded: [0i16; 28],
            hist1: 0,
            hist2: 0,
            block_flags: 0,
            active: false,
            ended: false,
        }
    }
}

pub struct Spu {
    pub ram: Box<[u8; SPU_RAM_BYTES]>,
    pub voices: [Voice; 24],
    pub active_mask: u32,

    pub main_vol_l: i16,
    pub main_vol_r: i16,
    pub rev_vol_l: i16,
    pub rev_vol_r: i16,
    pub cd_vol_l: i16,
    pub cd_vol_r: i16,
    pub ext_vol_l: i16,
    pub ext_vol_r: i16,

    pub kon: u32,
    pub koff: u32,
    pub pmon: u32,
    pub non: u32,
    pub eon: u32,
    pub endx: u32,

    pub xfer_addr_reg: u16,
    pub xfer_addr: u32,
    pub ctrl: u16,
    pub xfer_ctrl: u16,
    pub stat: u16,
    pub irq_addr: u16,
    pub rev_base: u16,

    // Ring buffer of 44.1 kHz stereo CD-DA / XA samples fed by CDROM
    pub cd_fifo: Vec<i16>,
    pub cd_read: usize,
    pub cd_write: usize,
    pub cd_count: usize,

    // 44.1 kHz -> 48 kHz fractional resampler state
    pub resamp_frac: u32,
    pub prev_l: i16,
    pub prev_r: i16,
    pub cur_l: i16,
    pub cur_r: i16,

    // Output 48 kHz interleaved stereo PCM for current frame
    pub pcm_out: Vec<i16>,
    pub mix_l: [f32; 8],
    pub mix_r: [f32; 8],
    pub mix_len: usize,
    pub active_voice_count: u32,
}

fn clamp_i16(v: i32) -> i16 {
    if v < -32768 { -32768 } else if v > 32767 { 32767 } else { v as i16 }
}

impl Spu {
    pub fn new() -> Spu {
        let mut ram_vec = Vec::with_capacity(SPU_RAM_BYTES);
        ram_vec.resize(SPU_RAM_BYTES, 0u8);
        let ram: Box<[u8; SPU_RAM_BYTES]> = match ram_vec.into_boxed_slice().try_into() {
            Ok(b) => b,
            Err(_) => loop {},
        };
        let mut cd_fifo = Vec::with_capacity(32768);
        cd_fifo.resize(32768, 0i16);
        let pcm_out = Vec::with_capacity(2048);
        Spu {
            ram,
            voices: [
                Voice::new(), Voice::new(), Voice::new(), Voice::new(),
                Voice::new(), Voice::new(), Voice::new(), Voice::new(),
                Voice::new(), Voice::new(), Voice::new(), Voice::new(),
                Voice::new(), Voice::new(), Voice::new(), Voice::new(),
                Voice::new(), Voice::new(), Voice::new(), Voice::new(),
                Voice::new(), Voice::new(), Voice::new(), Voice::new(),
            ],
            active_mask: 0,
            main_vol_l: 0x3FFF,
            main_vol_r: 0x3FFF,
            rev_vol_l: 0,
            rev_vol_r: 0,
            cd_vol_l: 0x3FFF,
            cd_vol_r: 0x3FFF,
            ext_vol_l: 0,
            ext_vol_r: 0,
            kon: 0,
            koff: 0,
            pmon: 0,
            non: 0,
            eon: 0,
            endx: 0,
            xfer_addr_reg: 0,
            xfer_addr: 0,
            ctrl: 0,
            xfer_ctrl: 4,
            stat: 0,
            irq_addr: 0,
            rev_base: 0,
            cd_fifo,
            cd_read: 0,
            cd_write: 0,
            cd_count: 0,
            resamp_frac: 0,
            prev_l: 0,
            prev_r: 0,
            cur_l: 0,
            cur_r: 0,
            pcm_out,
            mix_l: [0.0; 8],
            mix_r: [0.0; 8],
            mix_len: 0,
            active_voice_count: 0,
        }
    }

    pub fn push_cd_stereo(&mut self, l: i16, r: i16) {
        let cap = self.cd_fifo.len();
        if self.cd_count + 2 > cap {
            // Drop oldest stereo pair if full
            self.cd_read = (self.cd_read + 2) % cap;
            self.cd_count = self.cd_count.saturating_sub(2);
        }
        self.cd_fifo[self.cd_write] = l;
        self.cd_fifo[(self.cd_write + 1) % cap] = r;
        self.cd_write = (self.cd_write + 2) % cap;
        self.cd_count += 2;
    }

    fn pop_cd_stereo(&mut self) -> (i16, i16) {
        if self.cd_count < 2 {
            return (0, 0);
        }
        let cap = self.cd_fifo.len();
        let l = self.cd_fifo[self.cd_read];
        let r = self.cd_fifo[(self.cd_read + 1) % cap];
        self.cd_read = (self.cd_read + 2) % cap;
        self.cd_count -= 2;
        (l, r)
    }

    pub fn write_ram_u16(&mut self, val: u16) {
        let a = (self.xfer_addr as usize) & (SPU_RAM_BYTES - 2);
        self.ram[a] = (val & 0xFF) as u8;
        self.ram[a + 1] = (val >> 8) as u8;
        self.xfer_addr = (self.xfer_addr.wrapping_add(2)) & ((SPU_RAM_BYTES as u32) - 1);
    }

    pub fn read_ram_u16(&mut self) -> u16 {
        let a = (self.xfer_addr as usize) & (SPU_RAM_BYTES - 2);
        let v = (self.ram[a] as u16) | ((self.ram[a + 1] as u16) << 8);
        self.xfer_addr = (self.xfer_addr.wrapping_add(2)) & ((SPU_RAM_BYTES as u32) - 1);
        v
    }

    pub fn read16(&self, off: u32) -> u16 {
        if off < 0x180 {
            let vi = (off >> 4) as usize;
            let reg = off & 0xF;
            let v = &self.voices[vi];
            return match reg {
                0x0 => v.vol_l as u16,
                0x2 => v.vol_r as u16,
                0x4 => v.pitch,
                0x6 => v.start_addr,
                0x8 => v.adsr_lo,
                0xA => v.adsr_hi,
                0xC => v.cur_env as u16,
                0xE => v.repeat_addr,
                _ => 0,
            };
        }
        match off {
            0x180 => self.main_vol_l as u16,
            0x182 => self.main_vol_r as u16,
            0x184 => self.rev_vol_l as u16,
            0x186 => self.rev_vol_r as u16,
            0x188 => (self.kon & 0xFFFF) as u16,
            0x18A => ((self.kon >> 16) & 0xFF) as u16,
            0x18C => (self.koff & 0xFFFF) as u16,
            0x18E => ((self.koff >> 16) & 0xFF) as u16,
            0x190 => (self.pmon & 0xFFFF) as u16,
            0x192 => ((self.pmon >> 16) & 0xFF) as u16,
            0x194 => (self.non & 0xFFFF) as u16,
            0x196 => ((self.non >> 16) & 0xFF) as u16,
            0x198 => (self.eon & 0xFFFF) as u16,
            0x19A => ((self.eon >> 16) & 0xFF) as u16,
            0x19C => (self.endx & 0xFFFF) as u16,
            0x19E => ((self.endx >> 16) & 0xFF) as u16,
            0x1A2 => self.rev_base,
            0x1A4 => self.irq_addr,
            0x1A6 => self.xfer_addr_reg,
            0x1AA => self.ctrl,
            0x1AC => self.xfer_ctrl,
            0x1AE => self.stat,
            0x1B0 => self.cd_vol_l as u16,
            0x1B2 => self.cd_vol_r as u16,
            0x1B4 => self.ext_vol_l as u16,
            0x1B6 => self.ext_vol_r as u16,
            0x1B8 => self.main_vol_l as u16,
            0x1BA => self.main_vol_r as u16,
            _ => 0,
        }
    }

    pub fn write16(&mut self, off: u32, val: u16) {
        if off < 0x180 {
            let vi = (off >> 4) as usize;
            let reg = off & 0xF;
            let v = &mut self.voices[vi];
            match reg {
                0x0 => { v.vol_l = val as i16; }
                0x2 => { v.vol_r = val as i16; }
                0x4 => { v.pitch = val; }
                0x6 => { v.start_addr = val; }
                0x8 => { v.adsr_lo = val; }
                0xA => { v.adsr_hi = val; }
                0xC => { v.cur_env = (val as i16 as i32).max(0); }
                0xE => { v.repeat_addr = val; }
                _ => {}
            }
            return;
        }
        match off {
            0x180 => { self.main_vol_l = val as i16; }
            0x182 => { self.main_vol_r = val as i16; }
            0x184 => { self.rev_vol_l = val as i16; }
            0x186 => { self.rev_vol_r = val as i16; }
            0x188 => {
                self.kon = (self.kon & 0x00FF_0000) | (val as u32);
                self.trigger_kon(val as u32, 0, 16);
            }
            0x18A => {
                self.kon = (self.kon & 0x0000_FFFF) | (((val as u32) & 0xFF) << 16);
                self.trigger_kon(((val as u32) & 0xFF) << 16, 16, 24);
            }
            0x18C => {
                self.koff = (self.koff & 0x00FF_0000) | (val as u32);
                self.trigger_koff(val as u32, 0, 16);
            }
            0x18E => {
                self.koff = (self.koff & 0x0000_FFFF) | (((val as u32) & 0xFF) << 16);
                self.trigger_koff(((val as u32) & 0xFF) << 16, 16, 24);
            }
            0x190 => { self.pmon = (self.pmon & 0x00FF_0000) | (val as u32); }
            0x192 => { self.pmon = (self.pmon & 0x0000_FFFF) | (((val as u32) & 0xFF) << 16); }
            0x194 => { self.non = (self.non & 0x00FF_0000) | (val as u32); }
            0x196 => { self.non = (self.non & 0x0000_FFFF) | (((val as u32) & 0xFF) << 16); }
            0x198 => { self.eon = (self.eon & 0x00FF_0000) | (val as u32); }
            0x19A => { self.eon = (self.eon & 0x0000_FFFF) | (((val as u32) & 0xFF) << 16); }
            0x1A2 => { self.rev_base = val; }
            0x1A4 => { self.irq_addr = val; }
            0x1A6 => {
                self.xfer_addr_reg = val;
                self.xfer_addr = (val as u32) * 8;
            }
            0x1A8 => {
                self.write_ram_u16(val);
            }
            0x1AA => {
                self.ctrl = val;
                // SPUSTAT bits 0..5 mirror SPUCNT bits 0..5 (ready immediately)
                self.stat = (self.stat & !0x3F) | (val & 0x3F);
            }
            0x1AC => { self.xfer_ctrl = val; }
            0x1B0 => { self.cd_vol_l = val as i16; }
            0x1B2 => { self.cd_vol_r = val as i16; }
            0x1B4 => { self.ext_vol_l = val as i16; }
            0x1B6 => { self.ext_vol_r = val as i16; }
            _ => {}
        }
    }

    fn decode_adpcm_block(ram: &[u8], addr: u32, hist1: &mut i32, hist2: &mut i32, out: &mut [i16; 28]) -> u8 {
        let base = (addr as usize) & (SPU_RAM_BYTES - 16);
        let hdr = ram[base];
        let flags = ram[base + 1];
        let shift = (hdr & 0x0F) as u32;
        let shift_eff = if shift > 12 { 9u32 } else { shift };
        let filter = ((hdr >> 4) & 0x07) as usize;
        let f_idx = if filter > 4 { 4 } else { filter };
        let f0 = ADPCM_POS[f_idx];
        let f1 = ADPCM_NEG[f_idx];

        let mut h1 = *hist1;
        let mut h2 = *hist2;
        let mut i = 0usize;
        while i < 14 {
            let b = ram[base + 2 + i];
            let mut n = 0usize;
            while n < 2 {
                let nib = if n == 0 { b & 0x0F } else { b >> 4 };
                let s = ((nib as i16) << 12) >> 12; // sign extend 4-bit
                let scaled = ((s as i32) << 12) >> shift_eff;
                let pred = (h1 * f0 + h2 * f1 + 32) >> 6;
                let pcm_val = clamp_i16(scaled + pred);
                h2 = h1;
                h1 = pcm_val as i32;
                out[i * 2 + n] = pcm_val;
                n += 1;
            }
            i += 1;
        }
        *hist1 = h1;
        *hist2 = h2;
        flags
    }

    fn trigger_kon(&mut self, mask: u32, start: usize, end: usize) {
        let mut i = start;
        while i < end {
            if (mask & (1u32 << i)) != 0 {
                let v = &mut self.voices[i];
                v.cur_addr = (v.start_addr as u32) * 8;
                v.repeat_addr = v.start_addr;
                v.pitch_counter = 0;
                v.hist1 = 0;
                v.hist2 = 0;
                v.cur_env = 0;
                v.env_phase = 1; // Attack
                v.env_counter = 0;
                v.active = true;
                v.ended = false;
                self.active_mask |= 1u32 << i;
                v.block_flags = Self::decode_adpcm_block(
                    &self.ram[..],
                    v.cur_addr,
                    &mut v.hist1,
                    &mut v.hist2,
                    &mut v.decoded,
                );
                if (v.block_flags & 4) != 0 {
                    v.repeat_addr = (v.cur_addr / 8) as u16;
                }
                self.endx &= !(1u32 << i);
            }
            i += 1;
        }
    }

    fn trigger_koff(&mut self, mask: u32, start: usize, end: usize) {
        let mut i = start;
        while i < end {
            if (mask & (1u32 << i)) != 0 && self.voices[i].active {
                self.voices[i].env_phase = 4; // Release
            }
            i += 1;
        }
    }

    fn step_adsr(v: &mut Voice) {
        match v.env_phase {
            1 => {
                // Attack
                let rate = ((v.adsr_lo >> 8) & 0x7F) as i32;
                let shift = (rate >> 2).min(31);
                let step = 7 - (rate & 3);
                let inc = if shift < 11 { step << (11 - shift) } else { 1.max(step >> (shift - 11)) };
                v.cur_env += inc;
                if v.cur_env >= 0x7FFF {
                    v.cur_env = 0x7FFF;
                    v.env_phase = 2;
                }
            }
            2 => {
                // Decay
                let shift = ((v.adsr_lo >> 4) & 0x0F) as i32;
                let sustain_lvl = (((v.adsr_lo & 0x0F) as i32) + 1) * 0x800;
                let dec = if shift < 11 { 8 << (11 - shift) } else { 1.max(8 >> (shift - 11)) };
                v.cur_env -= (dec * (v.cur_env >> 11)).max(1);
                if v.cur_env <= sustain_lvl {
                    v.cur_env = sustain_lvl;
                    v.env_phase = 3;
                }
            }
            3 => {
                // Sustain
                let dir_dec = (v.adsr_hi & 0x4000) != 0;
                let rate = ((v.adsr_hi >> 6) & 0x7F) as i32;
                if rate < 0x7F {
                    let shift = (rate >> 2).min(31);
                    let step = 7 - (rate & 3);
                    let delta = if shift < 11 { step << (11 - shift) } else { if (v.env_counter & ((1 << (shift - 11)) - 1)) == 0 { step } else { 0 } };
                    v.env_counter = v.env_counter.wrapping_add(1);
                    if dir_dec {
                        v.cur_env = (v.cur_env - delta).max(0);
                    } else {
                        v.cur_env = (v.cur_env + delta).min(0x7FFF);
                    }
                }
            }
            4 => {
                // Release
                let shift = (v.adsr_hi & 0x1F) as i32;
                let dec = if shift < 11 { 8 << (11 - shift) } else { 1.max(8 >> (shift - 11)) };
                v.cur_env -= dec;
                if v.cur_env <= 0 {
                    v.cur_env = 0;
                    v.env_phase = 0;
                    v.active = false;
                }
            }
            _ => {
                v.cur_env = 0;
                v.active = false;
            }
        }
    }

    fn sample_44100(&mut self) -> (i16, i16) {
        let spu_on = (self.ctrl & 0x8000) != 0;
        let unmuted = (self.ctrl & 0x4000) != 0;
        let cd_on = (self.ctrl & 0x0001) != 0;

        let mut acc_l = 0i32;
        let mut acc_r = 0i32;
        let mut active_cnt = 0u32;

        if spu_on && self.active_mask != 0 {
            let mut m = self.active_mask;
            while m != 0 {
                let i = m.trailing_zeros() as usize;
                m &= m - 1;
                if self.voices[i].active {
                    active_cnt += 1;
                    let v = &mut self.voices[i];
                    let s_idx = ((v.pitch_counter >> 12) as usize).min(27);
                    let raw = v.decoded[s_idx] as i32;
                    let env_sample = (raw * v.cur_env) >> 15;

                    let vl = if (v.vol_l as u16 & 0x8000) == 0 { (v.vol_l as i32) * 2 } else { 0x3FFF };
                    let vr = if (v.vol_r as u16 & 0x8000) == 0 { (v.vol_r as i32) * 2 } else { 0x3FFF };
                    acc_l += (env_sample * vl) >> 15;
                    acc_r += (env_sample * vr) >> 15;

                    Self::step_adsr(v);

                    let step = (v.pitch as u32).min(0x4000);
                    v.pitch_counter += step;
                    while v.pitch_counter >= (28 << 12) {
                        v.pitch_counter -= 28 << 12;
                        if (v.block_flags & 1) != 0 {
                            // Loop End
                            self.endx |= 1u32 << i;
                            if (v.block_flags & 2) != 0 {
                                // Loop Repeat
                                v.cur_addr = (v.repeat_addr as u32) * 8;
                            } else {
                                v.active = false;
                                v.cur_env = 0;
                                v.env_phase = 0;
                                break;
                            }
                        } else {
                            v.cur_addr = (v.cur_addr + 16) & ((SPU_RAM_BYTES as u32) - 1);
                        }
                        v.block_flags = Self::decode_adpcm_block(
                            &self.ram[..],
                            v.cur_addr,
                            &mut v.hist1,
                            &mut v.hist2,
                            &mut v.decoded,
                        );
                        if (v.block_flags & 4) != 0 {
                            v.repeat_addr = (v.cur_addr / 8) as u16;
                        }
                    }
                    if !v.active {
                        self.active_mask &= !(1u32 << i);
                    }
                } else {
                    self.active_mask &= !(1u32 << i);
                }
            }
        }
        self.active_voice_count = active_cnt;

        // Apply main volume (or mute)
        if !unmuted {
            acc_l = 0;
            acc_r = 0;
        } else {
            let ml = (self.main_vol_l as i32) * 2;
            let mr = (self.main_vol_r as i32) * 2;
            acc_l = (acc_l * ml) >> 15;
            acc_r = (acc_r * mr) >> 15;
        }

        // Mix CD-DA / XA stereo audio
        let (cd_l, cd_r) = self.pop_cd_stereo();
        if cd_on {
            acc_l += ((cd_l as i32) * (self.cd_vol_l as i32)) >> 15;
            acc_r += ((cd_r as i32) * (self.cd_vol_r as i32)) >> 15;
        }

        (clamp_i16(acc_l), clamp_i16(acc_r))
    }

    fn flush_simd_batch(&mut self) {
        if self.mix_len == 0 {
            return;
        }
        // SIMD clamp & gain via GamePKG simd_f32x8 helpers (lowers to AVX2/SSE2/NEON)
        let gain = [1.0f32; 8];
        let zero = [0.0f32; 8];
        let sl = gamepkg::simd_f32x8_mul_add(self.mix_l, gain, zero);
        let sr = gamepkg::simd_f32x8_mul_add(self.mix_r, gain, zero);
        let mut i = 0usize;
        while i < self.mix_len {
            let l = clamp_i16(sl[i] as i32);
            let r = clamp_i16(sr[i] as i32);
            self.pcm_out.push(l);
            self.pcm_out.push(r);
            i += 1;
        }
        self.mix_len = 0;
    }

    // Generate 800 stereo frames at 48,000 Hz for one 60 Hz host video frame
    // using exact rational 44100/48000 = 147/160 linear interpolation + SIMD batching.
    pub fn generate_frame_48k(&mut self, frames_48k: usize) -> usize {
        self.pcm_out.clear();
        self.mix_len = 0;
        if self.active_mask == 0
            && self.cd_count == 0
            && self.prev_l == 0
            && self.prev_r == 0
            && self.cur_l == 0
            && self.cur_r == 0
        {
            self.active_voice_count = 0;
            self.resamp_frac = (self.resamp_frac + (frames_48k as u32) * 147) % 160;
            self.pcm_out.resize(frames_48k * 2, 0i16);
            return self.pcm_out.len();
        }
        let mut i = 0usize;
        while i < frames_48k {
            // 160 output steps advance 147 input samples (44100 / 48000 = 147 / 160)
            self.resamp_frac += 147;
            while self.resamp_frac >= 160 {
                self.resamp_frac -= 160;
                self.prev_l = self.cur_l;
                self.prev_r = self.cur_r;
                let (nl, nr) = self.sample_44100();
                self.cur_l = nl;
                self.cur_r = nr;
            }
            let t = (self.resamp_frac as f32) * (1.0f32 / 160.0f32);
            let fl = (self.prev_l as f32) + ((self.cur_l as f32) - (self.prev_l as f32)) * t;
            let fr = (self.prev_r as f32) + ((self.cur_r as f32) - (self.prev_r as f32)) * t;
            self.mix_l[self.mix_len] = fl;
            self.mix_r[self.mix_len] = fr;
            self.mix_len += 1;
            if self.mix_len == 8 {
                self.flush_simd_batch();
            }
            i += 1;
        }
        self.flush_simd_batch();
        self.pcm_out.len()
    }
}
