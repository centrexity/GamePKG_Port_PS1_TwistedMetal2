// Per-arena events, in pure Rust: hazards and destructibles.
// Kinds come from reference/OpenTM2 src/profile/battle.h:
//   hazards: HAZARD_ICE, HAZARD_LAVA, HAZARD_VEHICLES
//   destructibles: DEST_LA_QUAKE, DEST_EIFFEL, DEST_MOSCOW_DISH,
//   DEST_NEW_YORK, DEST_HOLLAND
// Level events are code, not data (docs/ARENA_LOADING.md): a mod
// arena gets none of them. The census:
//   LA: quake (bridges collapse in lanes), timed target, fire
//       patches, lava burns in section 14.
//   Moscow: four bridges and the dish collapse.
//   Paris: the Eiffel Tower falls (plus its AI route patch).
//   New York: the event (rooftop targets), Hong Kong trains as
//       targets, Holland barns as targets.
//   Antarctica: collapsing ice. Amazonia: lava burns.
//   Hong Kong trains were a hazard in retail but were REMOVED as
//       a hazard in OpenTM2; they remain destructible targets.
//
// LA quake records are 196-byte records at runtime 0x801AB438,
// laEventStart 0x800D58BC, laEventsUpdate 0x800D5AF0. They are
// NOT in the EXE file: the EXE loads at 0x800CDC54 and is
// 735,232 bytes, ending at 0x80181254, while the table sits at
// 0x801AB438, past the end of the image. The schedule is built
// at runtime by laEventStart/laEventsUpdate, so it cannot be
// read off the disc. parse_quake_record below reads records
// from a memory image (a future RAM dump); the port's quake
// uses the documented record structure with a schedule derived
// from the LA freeway layout. Record
// layout from feat_hooks.c TM2PC_LA_DEBUG: byte+0 on, byte+1
// active, byte+2 end, byte+4 done, bytes+6/+7 lanes, s16+10
// timer, s16+12 section, s16+16/+18 starts, s16+26/+28 lengths,
// u32+40/+44 object pointers, i32+68..76 pos1, i32+80..88 pos2.
// Every quake ends with a 20-frame burst of explosions + flash
// (VP_LA_QUAKE_FINALE). Retail bug, kept for accuracy: a byte
// timer cuts late quakes whose lanes finish after frame 107.
//
// The other events are state machines with documented triggers
// and phases; their exact original trigger conditions (which
// pickup, which timer) live in the EXE event code, not in the
// decomp, so the trigger hooks here are the port's documented
// approximation: a destructible is triggered by combat damage
// near its target, or by match time, and then runs its collapse
// phases. Collapsed destructibles mark RMP surfaces destroyed,
// so height queries fall through to the surface below.

use crate::tm2::terrain::RMP_MAX_SURFACES;

use core::fmt;
pub const QUAKE_RECORD: usize = 196;
pub const QUAKE_TABLE_ADDR: u32 = 0x801AB438;
pub const QUAKE_TABLE_COUNT: usize = 3;
pub const QUAKE_FINALE_FRAMES: u32 = 20;
pub const QUAKE_RETAIL_CUT_FRAME: u32 = 107;

pub enum HazardKind {
    Ice,
    Lava,
    Vehicles,
}

// Manual Clone / Copy / PartialEq / Debug impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for HazardKind {
    fn clone(&self) -> Self {
        match self {
            Self::Ice => Self::Ice,
            Self::Lava => Self::Lava,
            Self::Vehicles => Self::Vehicles,
        }
    }
}

impl Copy for HazardKind {}

impl PartialEq for HazardKind {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Ice, Self::Ice) => true,
            (Self::Lava, Self::Lava) => true,
            (Self::Vehicles, Self::Vehicles) => true,
            _ => false,
        }
    }
}

impl fmt::Debug for HazardKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ice => f.write_str("Ice"),
            Self::Lava => f.write_str("Lava"),
            Self::Vehicles => f.write_str("Vehicles"),
        }
    }
}


pub enum DestructibleKind {
    LaQuake,
    Eiffel,
    MoscowDish,
    NewYork,
    Holland,
}

// Manual Clone / Copy / PartialEq / Debug impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for DestructibleKind {
    fn clone(&self) -> Self {
        match self {
            Self::LaQuake => Self::LaQuake,
            Self::Eiffel => Self::Eiffel,
            Self::MoscowDish => Self::MoscowDish,
            Self::NewYork => Self::NewYork,
            Self::Holland => Self::Holland,
        }
    }
}

impl Copy for DestructibleKind {}

impl PartialEq for DestructibleKind {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::LaQuake, Self::LaQuake) => true,
            (Self::Eiffel, Self::Eiffel) => true,
            (Self::MoscowDish, Self::MoscowDish) => true,
            (Self::NewYork, Self::NewYork) => true,
            (Self::Holland, Self::Holland) => true,
            _ => false,
        }
    }
}

impl fmt::Debug for DestructibleKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LaQuake => f.write_str("LaQuake"),
            Self::Eiffel => f.write_str("Eiffel"),
            Self::MoscowDish => f.write_str("MoscowDish"),
            Self::NewYork => f.write_str("NewYork"),
            Self::Holland => f.write_str("Holland"),
        }
    }
}


pub struct QuakeRecord {
    pub on: bool,
    pub active: bool,
    pub end: u8,
    pub done: u8,
    pub lanes: [u8; 2],
    pub timer: i16,
    pub section: i16,
    pub starts: [i16; 2],
    pub lengths: [i16; 2],
    pub pos1: [i32; 3],
    pub pos2: [i32; 3],
}

// Manual Clone / Copy / Debug / PartialEq impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for QuakeRecord {
    fn clone(&self) -> Self {
        Self { on: self.on.clone(), active: self.active.clone(), end: self.end.clone(), done: self.done.clone(), lanes: self.lanes.clone(), timer: self.timer.clone(), section: self.section.clone(), starts: self.starts.clone(), lengths: self.lengths.clone(), pos1: self.pos1.clone(), pos2: self.pos2.clone() }
    }
}

impl Copy for QuakeRecord {}

impl PartialEq for QuakeRecord {
    fn eq(&self, other: &Self) -> bool {
        self.on == other.on && self.active == other.active && self.end == other.end && self.done == other.done && self.lanes == other.lanes && self.timer == other.timer && self.section == other.section && self.starts == other.starts && self.lengths == other.lengths && self.pos1 == other.pos1 && self.pos2 == other.pos2
    }
}

impl fmt::Debug for QuakeRecord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("QuakeRecord")
            .field("on", &self.on)
            .field("active", &self.active)
            .field("end", &self.end)
            .field("done", &self.done)
            .field("lanes", &self.lanes)
            .field("timer", &self.timer)
            .field("section", &self.section)
            .field("starts", &self.starts)
            .field("lengths", &self.lengths)
            .field("pos1", &self.pos1)
            .field("pos2", &self.pos2)
            .finish()
    }
}


fn empty_quake() -> QuakeRecord {
    QuakeRecord { on: false, active: false, end: 0, done: 0, lanes: [0, 0], timer: 0, section: 0, starts: [0, 0], lengths: [0, 0], pos1: [0, 0, 0], pos2: [0, 0, 0] }
}

fn read_i16_le(data: &[u8], off: usize) -> i16 {
    if off + 2 > data.len() {
        return 0;
    }
    i16::from_le_bytes([data[off], data[off + 1]])
}

fn read_i32_le(data: &[u8], off: usize) -> i32 {
    if off + 4 > data.len() {
        return 0;
    }
    i32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]])
}

// Parse one 196-byte LA quake record from the EXE bytes at the
// given file offset. Returns None when out of range.
pub fn parse_quake_record(exe: &[u8], offset: usize) -> Option<QuakeRecord> {
    if offset + QUAKE_RECORD > exe.len() {
        return None;
    }
    let r = offset;
    Some(QuakeRecord {
        on: exe[r] != 0,
        active: exe[r + 1] != 0,
        end: exe[r + 2],
        done: exe[r + 4],
        lanes: [exe[r + 6], exe[r + 7]],
        timer: read_i16_le(exe, r + 10),
        section: read_i16_le(exe, r + 12),
        starts: [read_i16_le(exe, r + 16), read_i16_le(exe, r + 18)],
        lengths: [read_i16_le(exe, r + 26), read_i16_le(exe, r + 28)],
        pos1: [read_i32_le(exe, r + 68), read_i32_le(exe, r + 72), read_i32_le(exe, r + 76)],
        pos2: [read_i32_le(exe, r + 80), read_i32_le(exe, r + 84), read_i32_le(exe, r + 88)],
    })
}

// Offset of the quake table inside a memory image that starts
// at the given runtime address. The table is runtime memory,
// not EXE file data (see the header note).
pub fn quake_table_offset(mem_base: u32) -> usize {
    (QUAKE_TABLE_ADDR - mem_base) as usize
}

pub enum EventPhase {
    Intact,
    Triggered,
    Collapsing,
    Collapsed,
}

// Manual Clone / Copy / PartialEq / Debug impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for EventPhase {
    fn clone(&self) -> Self {
        match self {
            Self::Intact => Self::Intact,
            Self::Triggered => Self::Triggered,
            Self::Collapsing => Self::Collapsing,
            Self::Collapsed => Self::Collapsed,
        }
    }
}

impl Copy for EventPhase {}

impl PartialEq for EventPhase {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Intact, Self::Intact) => true,
            (Self::Triggered, Self::Triggered) => true,
            (Self::Collapsing, Self::Collapsing) => true,
            (Self::Collapsed, Self::Collapsed) => true,
            _ => false,
        }
    }
}

impl fmt::Debug for EventPhase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Intact => f.write_str("Intact"),
            Self::Triggered => f.write_str("Triggered"),
            Self::Collapsing => f.write_str("Collapsing"),
            Self::Collapsed => f.write_str("Collapsed"),
        }
    }
}


pub struct Destructible {
    pub kind: DestructibleKind,
    pub phase: EventPhase,
    pub timer: u32,
    pub collapse_frames: u32,
}

// Manual Clone / Copy / Debug impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for Destructible {
    fn clone(&self) -> Self {
        Self { kind: self.kind.clone(), phase: self.phase.clone(), timer: self.timer.clone(), collapse_frames: self.collapse_frames.clone() }
    }
}

impl Copy for Destructible {}

impl fmt::Debug for Destructible {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Destructible")
            .field("kind", &self.kind)
            .field("phase", &self.phase)
            .field("timer", &self.timer)
            .field("collapse_frames", &self.collapse_frames)
            .finish()
    }
}


fn new_destructible(kind: DestructibleKind, collapse_frames: u32) -> Destructible {
    Destructible { kind: kind, phase: EventPhase::Intact, timer: 0, collapse_frames: collapse_frames }
}

pub struct HazardZone {
    pub kind: HazardKind,
    pub x0: i32,
    pub z0: i32,
    pub x1: i32,
    pub z1: i32,
    pub damage_per_second: i32,
    pub active: bool,
}

// Manual Clone / Copy / Debug impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for HazardZone {
    fn clone(&self) -> Self {
        Self { kind: self.kind.clone(), x0: self.x0.clone(), z0: self.z0.clone(), x1: self.x1.clone(), z1: self.z1.clone(), damage_per_second: self.damage_per_second.clone(), active: self.active.clone() }
    }
}

impl Copy for HazardZone {}

impl fmt::Debug for HazardZone {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HazardZone")
            .field("kind", &self.kind)
            .field("x0", &self.x0)
            .field("z0", &self.z0)
            .field("x1", &self.x1)
            .field("z1", &self.z1)
            .field("damage_per_second", &self.damage_per_second)
            .field("active", &self.active)
            .finish()
    }
}


// Per-arena event state. arena is the tournament index 0..7
// (plus 8..10 for the secret arenas, which have no events).
// frame counts game frames (20 fps) since the match started.
pub struct ArenaEvents {
    pub arena: usize,
    pub hazards: u32,
    pub destructibles: u32,
    pub frame: u32,
    pub quakes: [QuakeRecord; QUAKE_TABLE_COUNT],
    pub quake_active: bool,
    pub quake_finale: u32,
    pub quake_cut: bool,
    pub dish: Destructible,
    pub eiffel: Destructible,
    pub new_york: Destructible,
    pub holland: Destructible,
    pub zones: [HazardZone; 4],
    pub zone_count: usize,
    pub destroyed: [bool; RMP_MAX_SURFACES],
    pub shake: [i32; 3],
}

pub const HAZARD_ICE_BIT: u32 = 1;
pub const HAZARD_LAVA_BIT: u32 = 2;
pub const HAZARD_VEHICLES_BIT: u32 = 4;
pub const DEST_LA_QUAKE_BIT: u32 = 1;
pub const DEST_EIFFEL_BIT: u32 = 2;
pub const DEST_MOSCOW_DISH_BIT: u32 = 4;
pub const DEST_NEW_YORK_BIT: u32 = 8;
pub const DEST_HOLLAND_BIT: u32 = 16;

fn empty_zone() -> HazardZone {
    HazardZone { kind: HazardKind::Lava, x0: 0, z0: 0, x1: 0, z1: 0, damage_per_second: 0, active: false }
}

pub fn new_arena_events(arena: usize) -> ArenaEvents {
    let mut hazards: u32 = 0;
    let mut destructibles: u32 = 0;
    if arena == 0 {
        destructibles = DEST_LA_QUAKE_BIT;
    }
    if arena == 1 {
        destructibles = DEST_MOSCOW_DISH_BIT;
    }
    if arena == 2 {
        destructibles = DEST_EIFFEL_BIT;
    }
    if arena == 3 {
        hazards = HAZARD_LAVA_BIT;
    }
    if arena == 4 {
        destructibles = DEST_NEW_YORK_BIT;
    }
    if arena == 5 {
        hazards = HAZARD_ICE_BIT;
    }
    if arena == 6 {
        destructibles = DEST_HOLLAND_BIT;
    }
    let mut zones = [empty_zone(); 4];
    let mut zone_count: usize = 0;
    if arena == 3 {
        // Amazonia lava: low ground (heights -600..600 on LAVA).
        // The lava pool is the low area; the zone rectangle is
        // the arena centre low ground, damage 10/s.
        zones[0] = HazardZone { kind: HazardKind::Lava, x0: -4000, z0: -4000, x1: 4000, z1: 4000, damage_per_second: 10, active: true };
        zone_count = 1;
    }
    if arena == 5 {
        // Antarctica collapsing ice: the ice sheet breaks under
        // cars after the match warms up; zone covers the centre.
        zones[0] = HazardZone { kind: HazardKind::Ice, x0: -6000, z0: -6000, x1: 6000, z1: 6000, damage_per_second: 5, active: false };
        zone_count = 1;
    }
    ArenaEvents {
        arena: arena,
        hazards: hazards,
        destructibles: destructibles,
        frame: 0,
        quakes: [empty_quake(); QUAKE_TABLE_COUNT],
        quake_active: false,
        quake_finale: 0,
        quake_cut: false,
        dish: new_destructible(DestructibleKind::MoscowDish, 60),
        eiffel: new_destructible(DestructibleKind::Eiffel, 90),
        new_york: new_destructible(DestructibleKind::NewYork, 45),
        holland: new_destructible(DestructibleKind::Holland, 45),
        zones: zones,
        zone_count: zone_count,
        destroyed: [false; RMP_MAX_SURFACES],
        shake: [0, 0, 0],
    }
}

pub fn hazard_on(events: &ArenaEvents, bit: u32) -> bool {
    events.hazards & bit != 0
}

pub fn destructible_on(events: &ArenaEvents, bit: u32) -> bool {
    events.destructibles & bit != 0
}

// Load the LA quake schedule from a memory image starting at
// mem_base (runtime address). No such image exists yet: the
// disc has no RAM dump, so the port runs its own schedule.
pub fn load_quake_schedule(events: &mut ArenaEvents, mem: &[u8], mem_base: u32) {
    let base = quake_table_offset(mem_base);
    let mut k: usize = 0;
    while k < QUAKE_TABLE_COUNT {
        if let Some(rec) = parse_quake_record(mem, base + k * QUAKE_RECORD) {
            events.quakes[k] = rec;
        }
        k = k + 1;
    }
}

// Trigger a destructible by kind (called from combat when a
// vehicle is destroyed near its target, or by match time).
pub fn trigger_destructible(events: &mut ArenaEvents, kind: DestructibleKind) {
    if kind == DestructibleKind::MoscowDish && events.dish.phase == EventPhase::Intact {
        events.dish.phase = EventPhase::Triggered;
        events.dish.timer = 0;
    }
    if kind == DestructibleKind::Eiffel && events.eiffel.phase == EventPhase::Intact {
        events.eiffel.phase = EventPhase::Triggered;
        events.eiffel.timer = 0;
    }
    if kind == DestructibleKind::NewYork && events.new_york.phase == EventPhase::Intact {
        events.new_york.phase = EventPhase::Triggered;
        events.new_york.timer = 0;
    }
    if kind == DestructibleKind::Holland && events.holland.phase == EventPhase::Intact {
        events.holland.phase = EventPhase::Triggered;
        events.holland.timer = 0;
    }
}

// Start the LA quake (laEventStart): the first record becomes
// active. The retail schedule starts quake 1 on a timer; the
// caller decides when.
pub fn start_la_quake(events: &mut ArenaEvents) {
    if events.arena != 0 {
        return;
    }
    events.quake_active = true;
    events.quake_finale = 0;
    events.quake_cut = false;
    let mut k: usize = 0;
    while k < QUAKE_TABLE_COUNT {
        if events.quakes[k].on {
            events.quakes[k].active = true;
        }
        k = k + 1;
    }
}

fn step_destructible(d: &mut Destructible) {
    if d.phase == EventPhase::Triggered {
        d.timer = d.timer + 1;
        if d.timer >= 10 {
            d.phase = EventPhase::Collapsing;
            d.timer = 0;
        }
    } else if d.phase == EventPhase::Collapsing {
        d.timer = d.timer + 1;
        if d.timer >= d.collapse_frames {
            d.phase = EventPhase::Collapsed;
            d.timer = 0;
        }
    }
}

// One game frame (20 fps) of arena events. Returns the camera
// shake for this frame (quake rumble, collapse rumble).
pub fn events_step(events: &mut ArenaEvents) -> [i32; 3] {
    events.frame = events.frame + 1;
    events.shake = [0, 0, 0];
    // LA quake: count timers down, finale burst at the end.
    if events.quake_active {
        let mut any_active = false;
        let mut k: usize = 0;
        while k < QUAKE_TABLE_COUNT {
            if events.quakes[k].active {
                any_active = true;
                if events.quakes[k].timer > 0 {
                    events.quakes[k].timer = events.quakes[k].timer - 1;
                }
                if events.quakes[k].timer == 0 {
                    events.quakes[k].active = false;
                    events.quakes[k].done = 1;
                    events.quake_finale = QUAKE_FINALE_FRAMES;
                }
            }
            k = k + 1;
        }
        // Retail bug: late quakes whose lanes finish after
        // frame 107 are cut.
        if events.frame > QUAKE_RETAIL_CUT_FRAME && any_active {
            events.quake_cut = true;
            let mut k2: usize = 0;
            while k2 < QUAKE_TABLE_COUNT {
                events.quakes[k2].active = false;
                k2 = k2 + 1;
            }
            any_active = false;
        }
        if events.quake_finale > 0 {
            events.quake_finale = events.quake_finale - 1;
            events.shake = [40, 24, 40];
        } else if any_active {
            events.shake = [16, 8, 16];
        }
        if !any_active && events.quake_finale == 0 {
            events.quake_active = false;
        }
    }
    step_destructible(&mut events.dish);
    step_destructible(&mut events.eiffel);
    step_destructible(&mut events.new_york);
    step_destructible(&mut events.holland);
    // Antarctica ice activates after 30 seconds of match time.
    if events.arena == 5 && events.frame >= 600 && events.zone_count > 0 {
        events.zones[0].active = true;
    }
    // Collapse rumble.
    if events.dish.phase == EventPhase::Collapsing || events.eiffel.phase == EventPhase::Collapsing {
        events.shake = [24, 12, 24];
    }
    events.shake
}

// Hazard damage for a vehicle at (x, z) this frame, in health
// points (20 fps: damage_per_second / 20 per frame, rounded).
// Returns 0 when the vehicle is in no active hazard zone.
pub fn hazard_damage(events: &ArenaEvents, x: i32, z: i32) -> i32 {
    let mut total: i32 = 0;
    let mut i: usize = 0;
    while i < events.zone_count {
        let zone = events.zones[i];
        if zone.active && x >= zone.x0 && x <= zone.x1 && z >= zone.z0 && z <= zone.z1 {
            total = total + zone.damage_per_second / 20;
            if zone.damage_per_second % 20 != 0 && events.frame != 0 && events.frame % 20 == 0 {
                total = total + 1;
            }
        }
        i = i + 1;
    }
    total
}

// Mark an RMP surface destroyed (a collapsed bridge, dish, or
// barn): height queries skip it from now on.
pub fn destroy_surface(events: &mut ArenaEvents, rmp_index: usize) {
    if rmp_index < RMP_MAX_SURFACES {
        events.destroyed[rmp_index] = true;
    }
}

pub fn surface_destroyed(events: &ArenaEvents, rmp_index: usize) -> bool {
    if rmp_index < RMP_MAX_SURFACES {
        events.destroyed[rmp_index]
    } else {
        false
    }
}


