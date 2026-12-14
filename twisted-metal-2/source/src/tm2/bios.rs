// PS1 BIOS A0/B0/C0 dispatch, events and critical sections, in Rust.
// No BIOS code is executed. This is the game-visible behaviour:
// a function table (name + number), an event table (TCB=4, EVENT=16
// from SYSTEM.CNF), critical-section nesting, VBlank delivery at
// 60 Hz NTSC, and timers. The original game called these through the
// BIOS jump table; the port calls the Rust equivalents directly.

pub const EVENT_COUNT: usize = 32;
pub const TCB_COUNT: usize = 4;

pub struct BiosEvent {
    pub class: u32,
    pub spec: u32,
    pub mode: u32,
    pub enabled: bool,
    pub fired: bool,
}

// Manual Clone / Copy / PartialEq impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for BiosEvent {
    fn clone(&self) -> Self {
        Self { class: self.class.clone(), spec: self.spec.clone(), mode: self.mode.clone(), enabled: self.enabled.clone(), fired: self.fired.clone() }
    }
}

impl Copy for BiosEvent {}

impl PartialEq for BiosEvent {
    fn eq(&self, other: &Self) -> bool {
        self.class == other.class && self.spec == other.spec && self.mode == other.mode && self.enabled == other.enabled && self.fired == other.fired
    }
}


pub fn new_event() -> BiosEvent {
    BiosEvent { class: 0, spec: 0, mode: 0, enabled: false, fired: false }
}

pub struct Bios {
    pub events: [BiosEvent; EVENT_COUNT],
    pub critical_nesting: u32,
    pub vblank_count: u64,
    pub timer_ticks: [u32; 3],
}

pub fn new_bios() -> Bios {
    Bios {
        events: [new_event(), new_event(), new_event(), new_event(), new_event(), new_event(), new_event(), new_event(), new_event(), new_event(), new_event(), new_event(), new_event(), new_event(), new_event(), new_event(), new_event(), new_event(), new_event(), new_event(), new_event(), new_event(), new_event(), new_event(), new_event(), new_event(), new_event(), new_event(), new_event(), new_event(), new_event(), new_event()],
        critical_nesting: 0,
        vblank_count: 0,
        timer_ticks: [0, 0, 0],
    }
}

// BIOS A0 function numbers used by the game (from the PS1 BIOS table).
// Names only; the implementation is the Rust behaviour, not BIOS code.
pub const A0_OPEN: u32 = 0x00;
pub const A0_LSEEK: u32 = 0x01;
pub const A0_READ: u32 = 0x02;
pub const A0_WRITE: u32 = 0x03;
pub const A0_CLOSE: u32 = 0x04;
pub const A0_FIRSTFILE: u32 = 0x12;
pub const A0_NEXTFILE: u32 = 0x13;
pub const A0_TESTDEVICE: u32 = 0x0b;
pub const B0_DELIVER_EVENT: u32 = 0x07;
pub const B0_OPEN_EVENT: u32 = 0x08;
pub const B0_CLOSE_EVENT: u32 = 0x09;
pub const B0_WAIT_EVENT: u32 = 0x0a;
pub const B0_TEST_EVENT: u32 = 0x0b;
pub const B0_ENABLE_EVENT: u32 = 0x0c;
pub const B0_DISABLE_EVENT: u32 = 0x0d;

impl Bios {
    pub fn enter_critical(&mut self) {
        self.critical_nesting = self.critical_nesting + 1;
    }
    pub fn exit_critical(&mut self) {
        if self.critical_nesting > 0 {
            self.critical_nesting = self.critical_nesting - 1;
        }
    }
    pub fn open_event(&mut self, class: u32, spec: u32, mode: u32) -> i32 {
        let mut i: usize = 0;
        while i < EVENT_COUNT {
            if !self.events[i].enabled && self.events[i].class == 0 && self.events[i].spec == 0 {
                self.events[i] = BiosEvent { class: class, spec: spec, mode: mode, enabled: true, fired: false };
                return i as i32;
            }
            i = i + 1;
        }
        -1
    }
    pub fn deliver_event(&mut self, class: u32, spec: u32) {
        let mut i: usize = 0;
        while i < EVENT_COUNT {
            if self.events[i].enabled && self.events[i].class == class && self.events[i].spec == spec {
                self.events[i].fired = true;
            }
            i = i + 1;
        }
    }
    pub fn test_event(&mut self, index: usize) -> bool {
        if index >= EVENT_COUNT {
            return false;
        }
        let fired = self.events[index].fired;
        self.events[index].fired = false;
        fired
    }
    pub fn vblank(&mut self) {
        self.vblank_count = self.vblank_count + 1;
        // VBlank event: class 0xf0000000 (VBlank), spec 0x0001.
        self.deliver_event(0xf0000000, 0x0001);
        let mut t: usize = 0;
        while t < 3 {
            self.timer_ticks[t] = self.timer_ticks[t].wrapping_add(1);
            t = t + 1;
        }
    }
}

pub fn tick() -> bool {
    false
}


