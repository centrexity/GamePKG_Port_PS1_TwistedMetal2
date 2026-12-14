use core::fmt;

// Twisted Metal 2 game logic, in Rust. Modes, cars, arenas, weapons,
// vehicle physics, damage and split-screen. Car and arena names come
// from the disc layout in INVENTORY.md (BIOS/*.TIM, DMD/, .DA files).
// Physics is fixed point (12-bit fraction, as the GTE uses) and the
// game runs at 20 fps. Vanilla Plus changes are out of scope.

pub const CAR_COUNT: usize = 14;
pub const ARENA_COUNT: usize = 8;
pub const MAX_CARS_IN_MATCH: usize = 16;
pub const FIXED_ONE: i32 = 4096;

// Car names in the port's car order: the car-select order
// [HH, OT, WH, MG, PV, TH, SP, RK, IR, AX, FL, HS, ST, MN, BB]
// (reference/OpenTM2 src/mods/mods.c), the same order as every
// per-car stat table in this file (CAR_TOP_SPEED, CAR_MAX_HP, ...)
// and in combat.rs / ai.rs. The 14 selectable cars only: Dark
// Tooth is index 14 in the stat tables and is not selectable.
// (The old table was an Axel-first order that matched nothing
// else in the port; it made lib.rs read Hammerhead as index 2.)
pub const CAR_NAMES: [[u8; 12]; CAR_COUNT] = [
    [b'H', b'a', b'm', b'm', b'e', b'r', b'h', b'e', b'a', b'd', 0, 0],
    [b'O', b'u', b't', b'l', b'a', b'w', b' ', b'2', 0, 0, 0, 0],
    [b'W', b'a', b'r', b't', b'h', b'o', b'g', 0, 0, 0, 0, 0],
    [b'M', b'r', b'.', b' ', b'G', b'r', b'i', b'm', b'm', 0, 0, 0],
    [b'G', b'r', b'a', b's', b's', b'h', b'o', b'p', b'p', b'e', b'r', 0],
    [b'T', b'h', b'u', b'm', b'p', b'e', b'r', 0, 0, 0, 0, 0],
    [b'S', b'p', b'e', b'c', b't', b'r', b'e', 0, 0, 0, 0, 0],
    [b'R', b'o', b'a', b'd', b'k', b'i', b'l', b'l', 0, 0, 0, 0],
    [b'T', b'w', b'i', b's', b't', b'e', b'r', 0, 0, 0, 0, 0],
    [b'A', b'x', b'e', b'l', 0, 0, 0, 0, 0, 0, 0, 0],
    [b'M', b'r', b'.', b' ', b'S', b'l', b'a', b'm', 0, 0, 0, 0],
    [b'S', b'h', b'a', b'd', b'o', b'w', 0, 0, 0, 0, 0, 0],
    [b'S', b'w', b'e', b'e', b't', b' ', b'T', b'o', b'o', b't', b'h', 0],
    [b'M', b'i', b'n', b'i', b'o', b'n', 0, 0, 0, 0, 0, 0],
];

// Tournament order (CUSTOM_TOURNAMENT.md): Los Angeles, Moscow,
// Paris, Amazonia, New York, Antarctica, Holland, Hong Kong.
pub const ARENA_NAMES: [[u8; 16]; ARENA_COUNT] = [
    [b'L', b'o', b's', b' ', b'A', b'n', b'g', b'e', b'l', b'e', b's', 0, 0, 0, 0, 0],
    [b'M', b'o', b's', b'c', b'o', b'w', 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [b'P', b'a', b'r', b'i', b's', 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [b'A', b'm', b'a', b'z', b'o', b'n', b'i', b'a', 0, 0, 0, 0, 0, 0, 0, 0],
    [b'N', b'e', b'w', b' ', b'Y', b'o', b'r', b'k', 0, 0, 0, 0, 0, 0, 0, 0],
    [b'A', b'n', b't', b'a', b'r', b'c', b't', b'i', b'c', b'a', 0, 0, 0, 0, 0, 0],
    [b'H', b'o', b'l', b'l', b'a', b'n', b'd', 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [b'H', b'o', b'n', b'g', b' ', b'K', b'o', b'n', b'g', 0, 0, 0, 0, 0, 0, 0],
];

pub enum Mode {
    Title,
    CarSelect,
    ArenaSelect,
    Battle,
    Results,
    Options,
}

// Manual Clone / Copy / PartialEq / Debug impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for Mode {
    fn clone(&self) -> Self {
        match self {
            Self::Title => Self::Title,
            Self::CarSelect => Self::CarSelect,
            Self::ArenaSelect => Self::ArenaSelect,
            Self::Battle => Self::Battle,
            Self::Results => Self::Results,
            Self::Options => Self::Options,
        }
    }
}

impl Copy for Mode {}

impl PartialEq for Mode {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Title, Self::Title) => true,
            (Self::CarSelect, Self::CarSelect) => true,
            (Self::ArenaSelect, Self::ArenaSelect) => true,
            (Self::Battle, Self::Battle) => true,
            (Self::Results, Self::Results) => true,
            (Self::Options, Self::Options) => true,
            _ => false,
        }
    }
}

impl fmt::Debug for Mode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Title => f.write_str("Title"),
            Self::CarSelect => f.write_str("CarSelect"),
            Self::ArenaSelect => f.write_str("ArenaSelect"),
            Self::Battle => f.write_str("Battle"),
            Self::Results => f.write_str("Results"),
            Self::Options => f.write_str("Options"),
        }
    }
}


pub struct Vehicle {
    pub car: usize,
    pub health: i32,
    pub position: [i32; 3],
    pub velocity: [i32; 3],
    pub heading: i32,
    pub speed: i32,
    pub turbo: i32,
    pub weapon: u32,
    // Human-driven (slot < players) vs AI. Damage modifiers
    // (carApplyDamage 800E5628) need it: a human Dark Tooth
    // (mass +122 == 100) deals double damage, AI-vs-AI damage
    // is quartered. Set by the match loop at battle start;
    // respawn preserves it (battlematch resets fields one by
    // one and never touches this one).
    pub is_human: bool,
    // Above the car's slide speed (+86) while steering: the
    // body drifts and grip slowdown applies (car_motion.c
    // 800DFB28 / 800DFDFC). Set by vehicle_step.
    pub drifting: bool,
    // Last steer input (-4096..4096), stored by vehicle_step
    // for the body sway (body.rs).
    pub steer: i32,
    // Body pose (car_body_pose.c 80114F24): pitch/roll from
    // the wheel heights, body height from their average,
    // cornering lean eased per frame. Set once per game frame
    // by body::update_body_poses, after ground_follow.
    pub body_pitch: i32,
    pub body_roll: i32,
    pub body_y: i32,
    pub lean_roll: i32,
    // Stats +60 shield flag: damage halved (800E5628). No
    // pickup or special sets it in the port yet, so it is
    // unit-tested only; see TESTS.md.
    pub shield: bool,
    // Energy shield state (+0x0E: no damage at all while
    // active). Separate from the +60 halving flag above: the
    // energy shield is a timed state, granted for 2 seconds
    // on respawn (VANILLA_PLUS.md: carRestart, +0xAA shield;
    // CUSTOM_BATTLE.md: spawn shield, 2 s default) and by
    // the shield energy attack (801046FC, kind 103). Frames
    // remaining; 0 means no shield. Decremented once per
    // game frame by combat::shield_tick.
    pub shield_frames: i32,
    // Weapon ammo counts, retail weapon-block layout
    // (weapon_tick.c 8010388C, pickup_apply.c 8010AFC8):
    // [0] specials held (starts 2, recharged every
    // +0x2C frames, capped at the per-car max), [1] missiles,
    // [2] homing, [3] napalm, [4] power missiles,
    // [5] remote bombs, [6..7] unused. The machine gun is
    // not ammo-tracked (infinite, as in retail UpdateGuns).
    pub ammo: [i32; 8],
    // Remote bomb state (portSpecialBomb): bomb_out is
    // whether the car's bomb is placed, bomb_pos where it
    // sits. Placement is free, the detonation spends the
    // round (the pickup's round is refunded on placement).
    pub bomb_out: bool,
    pub bomb_pos: [i32; 3],
    // Mega Napalm flag (weap->mega_napalm, weapon_launch.c
    // 801052BC): set by the MEGA pickup, makes the next
    // napalm shot deal 30 instead of 10, consumed by the
    // shot. The port's (synthesized) pickup set has no MEGA
    // pickup, so only the dev launcher's --dev-weapon 6
    // sets it; see TESTS.md.
    pub mega_napalm: bool,
    // Frames since the last special recharge (retail
    // weap+0x2E, f2E in weaponTick 8010388C).
    pub special_timer: i32,
    // Vehicle slot that last damaged this car (-1: none).
    // Set by weapon fire and collisions; the match loop
    // credits kills to it instead of guessing. Reset to -1
    // on respawn (battlematch::record_kill).
    pub last_attacker: i32,
    pub alive: bool,
    // Fall state (tm2::fall, retail car_tick.c / ai_driver.c):
    // falling is the +0x1F "below level" flag, fall_speed the
    // port's accelerating fall speed. sinking is the deep-water
    // state (carGroundEffects 800ED128). died_by_level is set
    // when the car dies by falling or drowning: retail records
    // killer -1 for those, so the match loop credits no kill
    // (battlematch::record_level_death). All reset on respawn.
    pub falling: bool,
    pub fall_speed: i32,
    pub sinking: bool,
    pub died_by_level: bool,
}

// Manual Clone / Copy impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for Vehicle {
    fn clone(&self) -> Self {
        Self { car: self.car.clone(), health: self.health.clone(), position: self.position.clone(), velocity: self.velocity.clone(), heading: self.heading.clone(), speed: self.speed.clone(), turbo: self.turbo.clone(), weapon: self.weapon.clone(), is_human: self.is_human.clone(), drifting: self.drifting.clone(), steer: self.steer.clone(), body_pitch: self.body_pitch.clone(), body_roll: self.body_roll.clone(), body_y: self.body_y.clone(), lean_roll: self.lean_roll.clone(), shield: self.shield.clone(), shield_frames: self.shield_frames.clone(), ammo: self.ammo.clone(), bomb_out: self.bomb_out.clone(), bomb_pos: self.bomb_pos.clone(), mega_napalm: self.mega_napalm.clone(), special_timer: self.special_timer.clone(), last_attacker: self.last_attacker.clone(), alive: self.alive.clone(), falling: self.falling.clone(), fall_speed: self.fall_speed.clone(), sinking: self.sinking.clone(), died_by_level: self.died_by_level.clone() }
    }
}

impl Copy for Vehicle {}


pub fn new_vehicle(car: usize) -> Vehicle {
    Vehicle { car: car, health: max_health(car), position: [0, 0, 0], velocity: [0, 0, 0], heading: 0, speed: 0, turbo: 3, weapon: 0, is_human: false, drifting: false, shield: false, shield_frames: 0, ammo: [2, 0, 0, 0, 0, 0, 0, 0], special_timer: 0, last_attacker: -1, alive: true, falling: false, fall_speed: 0, sinking: false, died_by_level: false, bomb_out: false, bomb_pos: [0, 0, 0], mega_napalm: false, steer: 0, body_pitch: 0, body_roll: 0, body_y: 0, lean_roll: 0 }
}

pub struct Game {
    pub tick_count: u64,
    pub mode: Mode,
    pub players: usize,
    pub selected_car: usize,
    pub selected_arena: usize,
    pub vehicles: [Vehicle; MAX_CARS_IN_MATCH],
    pub vehicle_count: usize,
}

pub fn new_game() -> Game {
    let mut vehicles = [new_vehicle(0), new_vehicle(0), new_vehicle(0), new_vehicle(0), new_vehicle(0), new_vehicle(0), new_vehicle(0), new_vehicle(0), new_vehicle(0), new_vehicle(0), new_vehicle(0), new_vehicle(0), new_vehicle(0), new_vehicle(0), new_vehicle(0), new_vehicle(0)];
    let mut i: usize = 0;
    while i < MAX_CARS_IN_MATCH {
        vehicles[i] = new_vehicle(i % CAR_COUNT);
        i = i + 1;
    }
    Game { tick_count: 0, mode: Mode::Title, players: 1, selected_car: 0, selected_arena: 0, vehicles: vehicles, vehicle_count: 0 }
}

// Put the menu-selected car in the physics car (slot 0,
// player 1). new_game fills the slots with the car-select
// order, so before this the selected car only chose the
// DMD bundle (bundle_from_host) while slot 0 stayed
// Hammerhead. The selected car is one of the 14 selectable
// cars (CAR_COUNT); Dark Tooth (index 14) is not selectable
// and an out-of-range selection is ignored. A second slot
// that already holds the selected car is swapped to slot
// 0's old car, so no match ever has two of the same car.
// Positions are not set here: place_vehicles_on_routes
// runs after this at battle entry. is_human is preserved
// on both replaced cars.
// Dev-run car override (dev launcher only, --dev-car): the
// same swap as assign_selected_car, but without the
// menu's 14-car limit, so a run can put the human in Dark
// Tooth (car 14, mass 100, the x2 damage car) or any other
// type. Out-of-range values are ignored.
pub fn assign_dev_car(vehicles: &mut [Vehicle; MAX_CARS_IN_MATCH], count: usize, car: usize) {
    if car >= CAR_TOP_SPEED.len() || count == 0 {
        return;
    }
    let old = vehicles[0].car;
    if old == car {
        return;
    }
    let human0 = vehicles[0].is_human;
    vehicles[0] = new_vehicle(car);
    vehicles[0].is_human = human0;
    let mut j: usize = 1;
    while j < count && j < vehicles.len() {
        if vehicles[j].car == car {
            let human_j = vehicles[j].is_human;
            vehicles[j] = new_vehicle(old);
            vehicles[j].is_human = human_j;
        }
        j = j + 1;
    }
}

pub fn assign_selected_car(vehicles: &mut [Vehicle; MAX_CARS_IN_MATCH], count: usize, selected: usize) {
    if selected >= CAR_COUNT || count == 0 {
        return;
    }
    let old = vehicles[0].car;
    if old == selected {
        return;
    }
    let human0 = vehicles[0].is_human;
    vehicles[0] = new_vehicle(selected);
    vehicles[0].is_human = human0;
    let mut j: usize = 1;
    while j < count && j < vehicles.len() {
        if vehicles[j].car == selected {
            let human_j = vehicles[j].is_human;
            vehicles[j] = new_vehicle(old);
            vehicles[j].is_human = human_j;
        }
        j = j + 1;
    }
}

// Top speed, world units per frame at 20 fps. The old cap was
// 4096, which crossed the Los Angeles arena (16,760 units wide,
// PTS x -8528..8232) in ~4 frames: about 32x too fast. A car at
// 96 units/frame crosses it in ~175 frames (~9 s) and takes
// ~6-11 frames between route points 400-800 apart, which the AI
// route-following can track.
//
// Per-car top speeds, grounded in the retail game (TM2-Decomp
// docs/CAR_STATS.md section 2, per-car init functions
// 800FE62C..800FF4BC, byte-identical decomp verified against the
// disassembly; stats-block field +82, "top speed (base, mph)").
// The values are immediates in the init code, which is why no
// stats table exists in the EXE to scan. Retail mph, car-select
// order [HH, OT, WH, MG, PV, TH, SP, RK, IR, AX, FL, HS, ST, MN,
// BB]: 96, 127, 101, 125, 121, 111, 131, 119, 141, 103, 92,
// 113, 92, 127, 127. Cross-checked three ways: the disc's
// BIOS/xxINFO.TIM speed balls (1-5, --carstats) are monotonic in
// these values (1: 92-96, 2: 101-103, 3: 111-121, 4: 125-131,
// 5: 141); the Twisted Metal Wiki star ratings match the balls;
// the same table's track widths equal mods.c base_track and its
// armor equals the documented 65 (Mr. Grimm) / 210 (Minion) /
// 300 (Dark Tooth).
//
// The port's world-unit scale is kept: port cap =
// round(mph * 96 / 114.21), where 114.21 is the mean retail mph
// of the 14 selectable cars, so the mean port cap stays 96 (the
// old uniform value) and only the true relative spread is added
// (Twister 119 vs Sweet Tooth / Mr. Slam 77, retail ratio
// 141/92 = 1.53). Reverse is 3/4 of top speed, as in retail
// (+84 = 3/4 * +82).
pub const TOP_SPEED: i32 = 96;
pub const CAR_TOP_SPEED_MPH: [i32; 15] = [96, 127, 101, 125, 121, 111, 131, 119, 141, 103, 92, 113, 92, 127, 127];
pub const CAR_TOP_SPEED: [i32; 15] = [81, 107, 85, 105, 102, 93, 110, 100, 119, 87, 77, 95, 77, 107, 107];
// Angle units turned per frame at full speed (12-bit angle,
// 4096 = 360 degrees): ~8 degrees per frame, a full turn in
// ~2.2 s at full speed.
pub const TURN_RATE: i32 = 96;

pub fn top_speed(car: usize) -> i32 {
    if car < CAR_TOP_SPEED.len() {
        CAR_TOP_SPEED[car]
    } else {
        TOP_SPEED
    }
}

pub fn retail_top_speed_mph(car: usize) -> i32 {
    if car < CAR_TOP_SPEED_MPH.len() {
        CAR_TOP_SPEED_MPH[car]
    } else {
        96
    }
}

// Reverse cap: 3/4 of the car's top speed, as in retail
// (stats +84 = 3/4 * +82).
pub fn reverse_speed(car: usize) -> i32 {
    top_speed(car) * 3 / 4
}

// Per-car physics, grounded in the retail game (TM2-Decomp
// docs/CAR_STATS.md section 2, per-car init functions
// 800FE62C..800FF4BC; stats-block fields +172 accel, +58 max
// HP, +122 mass, +76 turning speed, +92 brake multiplier,
// +86 slide speed, +110 handbrake steering-lock multiplier).
// Car order is the port's [HH, OT, WH, MG, PV, TH, SP, RK, IR,
// AX, FL, HS, ST, MN, BB], the same order as CAR_TOP_SPEED.
// Scale note: the +172/+92 values are wired as the port's
// per-frame accel/decel in the same units as the old flat 5,
// so the port's accel(car) is the retail *launch* accel in
// port units (it already reproduces ~10-22 frames 0-to-top,
// vs retail ~15-24 frames in x32 terms). The retail ratios
// are therefore applied on top of it: the accel taper runs
// launch -> launch/5 (retail +180 -> +176, i.e. 5x -> 1x
// of +172; car_control.c 800DD304 step -= (accel - accel_top)
// * speed / cap), and turbo is 4x launch accel (retail
// accel = accel_launch * 4) with a 4/3 top speed capped at
// 140..180 mph (retail maxsp = speed_cap * 4/3, clamped).
// See accel_taper / turbo_top_speed below and TESTS.md.
pub const CAR_ACCEL: [i32; 15] = [8, 6, 6, 11, 5, 5, 10, 6, 9, 6, 4, 6, 5, 6, 6];
pub const CAR_MAX_HP: [i32; 15] = [110, 100, 130, 65, 90, 100, 90, 100, 75, 110, 120, 100, 120, 210, 300];
pub const CAR_MASS: [i32; 15] = [35, 25, 30, 5, 15, 25, 13, 28, 14, 30, 35, 25, 30, 60, 100];
pub const CAR_TURN: [i32; 15] = [100, 75, 90, 65, 65, 85, 70, 80, 70, 100, 90, 105, 80, 75, 80];
pub const CAR_BRAKE: [i32; 15] = [1, 3, 2, 3, 3, 4, 2, 3, 2, 3, 3, 3, 2, 3, 3];
// Slide/drift speed (+86) and handbrake steering-lock
// multiplier (+110), same port car order. +110 is 2 for
// Hammerhead, Warthog and Mr. Slam, 3 for every other car.
pub const CAR_SLIDE: [i32; 15] = [25, 103, 110, 110, 90, 85, 110, 75, 140, 75, 80, 75, 70, 150, 75];
pub const CAR_HANDBRAKE_LOCK: [i32; 15] = [2, 3, 2, 3, 3, 3, 3, 3, 3, 3, 2, 3, 3, 3, 3];

pub fn accel(car: usize) -> i32 {
    if car < CAR_ACCEL.len() { CAR_ACCEL[car] } else { 5 }
}

pub fn max_health(car: usize) -> i32 {
    if car < CAR_MAX_HP.len() { CAR_MAX_HP[car] } else { 100 }
}

pub fn mass(car: usize) -> i32 {
    if car < CAR_MASS.len() { CAR_MASS[car] } else { 25 }
}

pub fn turn_value(car: usize) -> i32 {
    if car < CAR_TURN.len() { CAR_TURN[car] } else { 82 }
}

pub fn brake_mult(car: usize) -> i32 {
    if car < CAR_BRAKE.len() { CAR_BRAKE[car] } else { 1 }
}

pub fn slide_value(car: usize) -> i32 {
    if car < CAR_SLIDE.len() { CAR_SLIDE[car] } else { 75 }
}

pub fn handbrake_lock(car: usize) -> i32 {
    if car < CAR_HANDBRAKE_LOCK.len() { CAR_HANDBRAKE_LOCK[car] } else { 3 }
}

// Grip slowdown magnitude (carGripSlowdown 800DFB28): the
// stats field `slow` (+0xCC) is the same field as
// brake_decel in TM2CarStatsD (hud_radar.c carStatsDerive
// 800FF878): brake_decel = accel_top * brake, where
// accel_top (+176) is +172/5 and brake is +92. In port
// units top_accel = (accel + 2) / 5, so slow = top_accel *
// brake_mult. Per-car (port order): [2,3,2,6,3,4,4,3,4,3,
// 3,3,2,3,3]. The old port value (one top-accel unit) was
// correct only for Hammerhead (2x1); Outlaw 2 was 1 instead
// of 3, Mr. Grimm 2 instead of 6.
pub fn slide_slowdown(car: usize) -> i32 {
    let top_accel = (accel(car) + 2) / 5;
    top_accel * brake_mult(car)
}

// Slide/drift threshold in port speed units (CAR_STATS.md
// section 2: +192 = +86 * 19 * fps/100 * 32 * mult/100 in
// x32 velocity units, fps = 3 ticks/frame; /32 is world
// units/frame, x1.4747 is the port's world-unit scale:
// port cap = round(mph * 96 / 114.21) vs retail world
// mph * 19 * 3 / 100. So threshold = +86 * 0.57 * 1.4747
// = +86 * 0.8406. Cross-check: Minion (+86 = 150) gets
// 126, above its 107 cap, so it never slides in the port
// either - retail top world speed 72.4 is below its 85.5
// slide threshold too; Twister (140) gets 117 against a
// 119 cap, barely reachable, as in retail (79.8 vs 80.4).
pub fn slide_speed(car: usize) -> i32 {
    slide_value(car) * 8406 / 10000
}

// Turning-speed kink threshold in port speed units
// (car_control.c 800DD304: yaw is scaled while
// speed/32 < turn_speed (+76) and full above it; +76 is
// in retail world units/frame, x1.4747 port scale).
pub fn turn_threshold(car: usize) -> i32 {
    turn_value(car) * 14747 / 10000
}

// Turbo top speed in port units (car_control.c 800DD304:
// maxsp = speed_cap * 4/3, clamped so the mph value sits
// in 140..180). The clamp is in retail mph, converted
// with the port's round(mph * 96 / 114.21) scale.
pub fn turbo_top_speed(car: usize) -> i32 {
    let mph = retail_top_speed_mph(car) * 4 / 3;
    let clamped = if mph < 140 { 140 } else if mph > 180 { 180 } else { mph };
    (clamped * 9600 + 5710) / 11421
}

// Linear accel taper (car_control.c 800DD304: step = accel
// - (accel - accel_top) * speed / cap). launch is the
// accel at rest, top the accel at the cap; speed_abs is
// clamped to the cap. Rounded half-up so a low launch
// still reaches its top value (e.g. Mr. Slam 4 -> 1).
pub fn accel_taper(launch: i32, top: i32, speed_abs: i32, cap: i32) -> i32 {
    if cap <= 0 {
        return launch;
    }
    let s = if speed_abs < 0 { 0 } else if speed_abs > cap { cap } else { speed_abs };
    (launch * cap - (launch - top) * s + cap / 2) / cap
}

// Yaw rate at full lock and full speed, angle units per frame.
// Inverse of the retail turning speed (+76), scaled so the
// mean car (+76 = 82) turns TURN_RATE (96), the old flat
// value. The below/above-speed kink itself lives in
// vehicle_step (turn_threshold), following car_control.c
// 800DD304: yaw = steer * speed / (+76) below the turning
// speed, full steer above it.
pub fn turn_rate(car: usize) -> i32 {
    7872 / turn_value(car)
}

// Fixed-point vehicle step, 20 fps. accelerate/brake are -1..1 in
// 12-bit fixed point, steer is -1..1, turbo is the boost button
// (held while v.turbo fuel remains), handbrake is the tight-turn
// button (Pad X). Speed is in world units per frame (plain
// integer, not fixed point): position moves by sin/cos * speed /
// FIXED_ONE, so at top speed the car moves TOP_SPEED units per
// frame. Heading is 0..4095 (12-bit angle, 4096 = full turn).
// Full throttle reaches top speed in ~10-25 frames depending on
// the car; turbo raises the cap to 4/3 (clamped 140..180 mph)
// and quadruples the launch accel.
pub fn vehicle_step(v: &mut Vehicle, accelerate: i32, steer: i32, turbo: bool, handbrake: bool) {
    // Remember the steer input for the body sway (body.rs).
    v.steer = steer;
    let base = accel(v.car);
    // Top accel (+176) is +172/5 in the port's scale (see the
    // table comment): launch accel is accel(car) at rest,
    // tapering to (base + 2) / 5 at the cap.
    let top_accel = (base + 2) / 5;
    let turbo_cap = turbo_top_speed(v.car);
    let cap = if turbo && v.turbo > 0 { turbo_cap } else { top_speed(v.car) };
    let speed_abs = if v.speed < 0 { -v.speed } else { v.speed };
    // Per-car acceleration (+172) with the retail taper
    // (car_control.c 800DD304). Turbo is 4x launch accel
    // (retail accel = accel_launch * 4) over the turbo cap.
    // Braking (throttle down while moving forward) uses the
    // retail braking decel +204 = +172 * +92. Retail applies
    // no throttle step at or above the cap.
    let accel_v: i32 = if accelerate < 0 && v.speed > 0 {
        base * brake_mult(v.car)
    } else if accelerate > 0 && v.speed >= cap {
        0
    } else if accelerate < 0 && v.speed <= -reverse_speed(v.car) {
        0
    } else if turbo && v.turbo > 0 {
        accel_taper(base * 4, top_accel, speed_abs, turbo_cap)
    } else {
        accel_taper(base, top_accel, speed_abs, top_speed(v.car))
    };
    v.speed = v.speed + accelerate * accel_v / FIXED_ONE;
    if v.speed > cap { v.speed = cap; }
    if v.speed < -reverse_speed(v.car) { v.speed = -reverse_speed(v.car); }
    // Drag.
    v.speed = v.speed * 63 / 64;
    // Slide/drift (+86, car_motion.c 800DFB28 / 800DFDFC):
    // above the slide speed the body drifts instead of
    // realigning, and grip slowdown bleeds speed by the
    // stats `slow` (+0xCC) - see slide_slowdown. The port
    // has no body-angle / grip model (the motion-stats grip
    // and grip_base values gate the bleed on the body angle
    // in retail), so the bleed is gated on steering like
    // retail's body-angle condition.
    let sliding = speed_abs > slide_speed(v.car) && steer != 0;
    v.drifting = sliding;
    if sliding {
        let slow = slide_slowdown(v.car);
        if v.speed > 0 {
            v.speed = v.speed - slow;
            if v.speed < 0 { v.speed = 0; }
        } else if v.speed < 0 {
            v.speed = v.speed + slow;
            if v.speed > 0 { v.speed = 0; }
        }
    }
    // Steering: the retail kink (car_control.c 800DD304).
    // Below accel_launch the yaw is 0 unless the car is
    // already rolling (f06); the port's gate is |speed| <=
    // accel_launch in port units, accel_launch (x32) =
    // 5 * +172, x32 speed = port speed * 32 / 1.4747, so
    // the gate is about (5 * base) / 22. Below the turning
    // speed (+76) the yaw rate is steer * speed / (+76),
    // i.e. it grows with speed; above it the car takes the
    // full steer. In reverse the yaw flips sign, as retail.
    // The handbrake (tight-turn) multiplies the steer by
    // the +110 lock (retail lim/step *= handbrake_lock).
    let speed_abs2 = if v.speed < 0 { -v.speed } else { v.speed };
    let gate = base * 5 / 22;
    let thr = turn_threshold(v.car);
    let mut turn: i32 = 0;
    if speed_abs2 > gate && steer != 0 {
        if speed_abs2 >= thr {
            turn = steer * turn_rate(v.car) / FIXED_ONE;
            if v.speed < 0 { turn = -turn; }
        } else {
            turn = steer * v.speed * turn_rate(v.car) / thr / FIXED_ONE;
        }
        if handbrake {
            turn = turn * handbrake_lock(v.car);
        }
    }
    v.heading = (v.heading + turn) & 4095;
    // Heading to direction: use the GTE-style fixed-point sine table
    // approximation via integer steps (see sin_fixed in this module).
    let dx = sin_fixed(v.heading) * v.speed / FIXED_ONE;
    let dz = cos_fixed(v.heading) * v.speed / FIXED_ONE;
    v.position[0] = v.position[0] + dx;
    v.position[2] = v.position[2] + dz;
    if turbo && v.turbo > 0 && accelerate > 0 {
        v.turbo = v.turbo - 1;
    }
}

pub fn sin_fixed(angle: i32) -> i32 {
    // 12-bit angle, 4096 = 2*pi. 12-bit fixed-point sine, quadrant table.
    let a = angle & 4095;
    let q = a / 1024;
    let r = a % 1024;
    // sin in first quadrant, linear in r/1024, scaled to 4096.
    let first: i32 = r * 4096 / 1024;
    // Use a two-term correction: sin(x) ~= x - x^3/6, x in [0, pi/2].
    // x = r * 1570 / 1024 (radians * 1000), kept in i64 to avoid overflow.
    let x1000: i64 = (r as i64) * 1570 / 1024;
    let x2 = x1000 * x1000;
    let x3 = x2 * x1000;
    let x5 = x3 * x2;
    let sin1000: i64 = x1000 - x3 / 6000000 + x5 / 120000000000000;
    let value: i32 = (sin1000 * 4096 / 1000) as i32;
    let _ = first;
    if q == 0 { value } else if q == 1 { 4096 - value } else if q == 2 { -value } else { value - 4096 }
}

pub fn cos_fixed(angle: i32) -> i32 {
    sin_fixed(angle + 1024)
}

pub fn damage(v: &mut Vehicle, amount: i32) {
    v.health = v.health - amount;
    if v.health <= 0 {
        v.health = 0;
        v.alive = false;
    }
}


