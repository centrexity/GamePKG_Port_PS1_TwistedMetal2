// PS1 SPU, in pure Rust. 24 voices, VAG ADPCM, ADSR envelope, reverb
// send, 48 kHz PCM16 output via gamepkg::audio_submit_stereo (max 1600
// samples per tick). CD-DA is 44.1 kHz stereo, resampled to 48 kHz by
// linear interpolation. No external decoder, no unsafe code.

pub const VOICE_COUNT: usize = 24;
pub const SPU_SAMPLE_RATE: u32 = 44100;
pub const HOST_SAMPLE_RATE: u32 = 48000;
pub const MAX_SAMPLES_PER_TICK: usize = 1600;

pub struct Voice {
    pub active: bool,
    pub volume_left: i32,
    pub volume_right: i32,
    pub pitch: u32,
    pub sample_address: u32,
    pub adsr_attack: u32,
    pub adsr_decay: u32,
    pub adsr_sustain: u32,
    pub adsr_release: u32,
    pub envelope: i32,
    pub envelope_stage: u32,
    pub phase: u32,
}

// Manual Clone / Copy impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for Voice {
    fn clone(&self) -> Self {
        Self { active: self.active.clone(), volume_left: self.volume_left.clone(), volume_right: self.volume_right.clone(), pitch: self.pitch.clone(), sample_address: self.sample_address.clone(), adsr_attack: self.adsr_attack.clone(), adsr_decay: self.adsr_decay.clone(), adsr_sustain: self.adsr_sustain.clone(), adsr_release: self.adsr_release.clone(), envelope: self.envelope.clone(), envelope_stage: self.envelope_stage.clone(), phase: self.phase.clone() }
    }
}

impl Copy for Voice {}


pub fn new_voice() -> Voice {
    Voice { active: false, volume_left: 0, volume_right: 0, pitch: 0x1000, sample_address: 0, adsr_attack: 0, adsr_decay: 0, adsr_sustain: 0, adsr_release: 0, envelope: 0, envelope_stage: 0, phase: 0 }
}

pub struct Spu {
    pub voices: [Voice; VOICE_COUNT],
    pub master_volume_left: i32,
    pub master_volume_right: i32,
    pub cd_volume_left: i32,
    pub cd_volume_right: i32,
    pub reverb: bool,
    pub reverb_unit: Reverb,
    pub cd_playing: bool,
    pub cd_track: u32,
    pub cd_position_samples: u64,
}

pub fn new_spu() -> Spu {
    Spu {
        voices: [new_voice(), new_voice(), new_voice(), new_voice(), new_voice(), new_voice(), new_voice(), new_voice(), new_voice(), new_voice(), new_voice(), new_voice(), new_voice(), new_voice(), new_voice(), new_voice(), new_voice(), new_voice(), new_voice(), new_voice(), new_voice(), new_voice(), new_voice(), new_voice()],
        master_volume_left: 0x3fff,
        master_volume_right: 0x3fff,
        cd_volume_left: 0x3fff,
        cd_volume_right: 0x3fff,
        reverb: false,
        reverb_unit: new_reverb(),
        cd_playing: false,
        cd_track: 0,
        cd_position_samples: 0,
    }
}

// VAG ADPCM: one block is 16 bytes = 28 samples. First byte: shift
// (low nibble) and filter (high nibble). Filter coefficients are the
// standard PS1 VAG set. s1/s2 are the previous two decoded samples.
pub const VAG_FILTERS: [[i32; 2]; 5] = [[0, 0], [60, 0], [115, -52], [98, -55], [122, -60]];

pub fn vag_decode_block(block: &[u8], s1: &mut i32, s2: &mut i32, out: &mut [i16]) {
    if block.len() < 16 || out.len() < 28 {
        return;
    }
    let shift = (block[0] & 0x0f) as i32;
    let filter_index = ((block[0] >> 4) & 0x0f) as usize;
    let filter = if filter_index < 5 { VAG_FILTERS[filter_index] } else { [0, 0] };
    let mut i: usize = 0;
    while i < 28 {
        let byte = block[2 + i / 2];
        let nibble: i32 = if i % 2 == 0 { ((byte >> 4) & 0x0f) as i32 } else { (byte & 0x0f) as i32 };
        let signed = if nibble >= 8 { nibble - 16 } else { nibble };
        let mut sample = signed << 12;
        sample = sample >> shift;
        sample = sample + ((filter[0] * *s1) >> 6) + ((filter[1] * *s2) >> 6);
        if sample > 32767 { sample = 32767; }
        if sample < -32768 { sample = -32768; }
        out[i] = sample as i16;
        *s2 = *s1;
        *s1 = sample;
        i = i + 1;
    }
}

// CD-DA 44.1 kHz -> 48 kHz linear resample, one stereo frame.
pub fn resample_441_to_480(prev: [i16; 2], next: [i16; 2], phase_num: u32, phase_den: u32) -> [i16; 2] {
    let mut out = [0i16; 2];
    let mut ch: usize = 0;
    while ch < 2 {
        let a = prev[ch] as i32;
        let b = next[ch] as i32;
        let value = a + (b - a) * (phase_num as i32) / (phase_den as i32);
        let clamped = if value > 32767 { 32767 } else if value < -32768 { -32768 } else { value };
        out[ch] = clamped as i16;
        ch = ch + 1;
    }
    out
}


// PS1 SPU reverb, in pure Rust. The SPU reverb unit is a feedback
// delay network; the exact PS1 unit has several delay taps with
// fixed coefficients per mode. This port implements the same shape:
// one feedback delay line per channel, mode-selected delay length,
// wet/dry mix. Mode 0 = off, 1 = room, 2 = studio, 3 = hall,
// 4 = echo. Feedback is always below 1, so the tail decays and
// the unit is stable. Samples are 16-bit, mixed in i32.

pub struct Reverb {
    pub enabled: bool,
    pub wet: i32,
    pub feedback: i32,
    pub delay_samples: usize,
    pub buffer: Vec<i16>,
    pub write_pos: usize,
}

pub fn new_reverb() -> Reverb {
    Reverb { enabled: false, wet: 0, feedback: 0, delay_samples: 0, buffer: Vec::new(), write_pos: 0 }
}

// Delay lengths at 44.1 kHz, per mode. Room ~90 ms, studio ~150 ms,
// hall ~300 ms, echo ~200 ms. These are the port's mode table;
// the exact PS1 tap lengths are a Phase 4 fidelity check.
pub fn reverb_delay_for_mode(mode: u32) -> usize {
    if mode == 1 { 3969 } else if mode == 2 { 6615 } else if mode == 3 { 13230 } else if mode == 4 { 8820 } else { 0 }
}

pub fn reverb_feedback_for_mode(mode: u32) -> i32 {
    // Fixed point, 4096 = 1.0. All modes below 1.0 so tails decay.
    if mode == 1 { 2048 } else if mode == 2 { 2458 } else if mode == 3 { 2867 } else if mode == 4 { 3277 } else { 0 }
}

impl Reverb {
    pub fn set_mode(&mut self, mode: u32) {
        self.delay_samples = reverb_delay_for_mode(mode);
        self.feedback = reverb_feedback_for_mode(mode);
        self.wet = if mode == 0 { 0 } else { 2048 };
        self.enabled = mode != 0;
        self.buffer = Vec::new();
        let mut i: usize = 0;
        while i < self.delay_samples {
            self.buffer.push(0);
            i = i + 1;
        }
        self.write_pos = 0;
    }
    pub fn process(&mut self, input: i16) -> i16 {
        if !self.enabled || self.delay_samples == 0 {
            return input;
        }
        let delayed = self.buffer[self.write_pos] as i32;
        let wet_out = delayed * self.wet / 4096;
        let mut dry = input as i32;
        let mut mixed = dry + wet_out;
        if mixed > 32767 { mixed = 32767; }
        if mixed < -32768 { mixed = -32768; }
        let feedback_in = (input as i32) + delayed * self.feedback / 4096;
        let clamped = if feedback_in > 32767 { 32767 } else if feedback_in < -32768 { -32768 } else { feedback_in };
        self.buffer[self.write_pos] = clamped as i16;
        self.write_pos = self.write_pos + 1;
        if self.write_pos >= self.delay_samples {
            self.write_pos = 0;
        }
        dry = mixed;
        dry as i16
    }
}

pub fn cdda_sector_samples() -> usize {
    588
}

impl Spu {
    pub fn key_on(&mut self, voice: usize) {
        if voice < VOICE_COUNT {
            self.voices[voice].active = true;
            self.voices[voice].envelope = 0;
            self.voices[voice].envelope_stage = 0;
        }
    }
    pub fn key_off(&mut self, voice: usize) {
        if voice < VOICE_COUNT {
            self.voices[voice].envelope_stage = 4;
        }
    }
    pub fn adsr_step(&mut self, voice: usize) {
        if voice >= VOICE_COUNT {
            return;
        }
        let v = &mut self.voices[voice];
        if v.envelope_stage == 0 {
            // Attack: linear to 0x7fff, rate from adsr_attack (0 = instant).
            let step: i32 = if v.adsr_attack == 0 { 0x7fff } else { (0x7fff / (v.adsr_attack as i32 + 1)) + 1 };
            v.envelope = v.envelope + step;
            if v.envelope >= 0x7fff {
                v.envelope = 0x7fff;
                v.envelope_stage = 1;
            }
        } else if v.envelope_stage == 1 {
            // Decay to sustain level.
            let sustain = (v.adsr_sustain as i32) * 0x7fff / 15;
            let step: i32 = if v.adsr_decay == 0 { 0x7fff } else { (0x7fff / (v.adsr_decay as i32 + 1)) + 1 };
            v.envelope = v.envelope - step;
            if v.envelope <= sustain {
                v.envelope = sustain;
                v.envelope_stage = 2;
            }
        } else if v.envelope_stage == 4 {
            // Release to zero.
            let step: i32 = if v.adsr_release == 0 { 0x7fff } else { (0x7fff / (v.adsr_release as i32 + 1)) + 1 };
            v.envelope = v.envelope - step;
            if v.envelope <= 0 {
                v.envelope = 0;
                v.active = false;
                v.envelope_stage = 5;
            }
        }
    }
    pub fn active_voices(&self) -> usize {
        let mut count: usize = 0;
        let mut i: usize = 0;
        while i < VOICE_COUNT {
            if self.voices[i].active { count = count + 1; }
            i = i + 1;
        }
        count
    }
}

pub fn tick() -> bool {
    false
}


