// AI opponents, in pure Rust. Computer cars follow the arena's
// route points (TERRAIN/*.PTS, see terrain.rs), chase the nearest
// human car when close, and fire on the original's schedule.
// Formulas from reference/OpenTM2 docs/ARENA_LOADING.md and
// src/mods/mod_arena.c / decomp notes:
//   AI strength = 3 * level
//   AI wait     = (8 - level) * 60 frames
//   weapon fire interval = (80 - 4 * level) >> difficulty
// Levels are 1..8 for the main arenas (tournament order), 10..12
// for the secret arenas. No original code is copied.
//
// The mood machine is retail ai_steps.c 800E8A84 (aiUpdateMood):
// state 0 idle, 1 hunt, 2 attack, 3 flee. When a state's time
// is up the next state is rolled from the per-car hunt/attack
// chances (+124..+130), blended by health percentage; the
// remainder flees. Durations are +134/+136/+138. Damage taken
// subtracts from the retaliation budget (+140 = max HP * +142
// / 100); while the budget is below 0 an idle/hunting AI is
// forced into attack. See the tables below (CAR_STATS.md).

use crate::tm2::game::{Vehicle, max_health, new_vehicle, top_speed};
use crate::tm2::terrain::{Grp, RoutePoint, grp_next_node, section_lookup};

use core::fmt;
pub const AI_MAX: usize = 16;

// Mood states (ai_steps.c 800E8A84): 0 idle, 1 hunt, 2 attack,
// 3 flee. This is a separate axis from AiState (Route/Chase/
// Wait/Dead), which is what the car is doing on the route.
pub enum AiMood {
    Idle,
    Hunt,
    Attack,
    Flee,
}

// Manual Clone / Copy / PartialEq / Debug impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for AiMood {
    fn clone(&self) -> Self {
        match self {
            Self::Idle => Self::Idle,
            Self::Hunt => Self::Hunt,
            Self::Attack => Self::Attack,
            Self::Flee => Self::Flee,
        }
    }
}

impl Copy for AiMood {}

impl PartialEq for AiMood {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Idle, Self::Idle) => true,
            (Self::Hunt, Self::Hunt) => true,
            (Self::Attack, Self::Attack) => true,
            (Self::Flee, Self::Flee) => true,
            _ => false,
        }
    }
}

impl fmt::Debug for AiMood {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Idle => f.write_str("Idle"),
            Self::Hunt => f.write_str("Hunt"),
            Self::Attack => f.write_str("Attack"),
            Self::Flee => f.write_str("Flee"),
        }
    }
}


pub enum AiState {
    Route,
    Chase,
    Wait,
    Dead,
}

// Manual Clone / Copy / PartialEq / Debug impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for AiState {
    fn clone(&self) -> Self {
        match self {
            Self::Route => Self::Route,
            Self::Chase => Self::Chase,
            Self::Wait => Self::Wait,
            Self::Dead => Self::Dead,
        }
    }
}

impl Copy for AiState {}

impl PartialEq for AiState {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Route, Self::Route) => true,
            (Self::Chase, Self::Chase) => true,
            (Self::Wait, Self::Wait) => true,
            (Self::Dead, Self::Dead) => true,
            _ => false,
        }
    }
}

impl fmt::Debug for AiState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Route => f.write_str("Route"),
            Self::Chase => f.write_str("Chase"),
            Self::Wait => f.write_str("Wait"),
            Self::Dead => f.write_str("Dead"),
        }
    }
}


pub struct AiCar {
    pub vehicle: Vehicle,
    pub state: AiState,
    pub route_node: usize,
    pub wait_frames: i32,
    pub fire_timer: i32,
    pub target: i32,
    // Mood machine (ai_steps.c 800E8A84): the current mood,
    // frames spent in it (advances 3 per game frame, retail
    // state_clock += timerGetFrameTicks()), its duration, the
    // retaliation budget (+140, drops below 0 to force an
    // attack), and the deterministic roll state (retail uses
    // rand(); the port uses a fixed LCG so matches stay
    // reproducible and unit tests can pin the rolls).
    pub mood: AiMood,
    pub mood_clock: i32,
    pub mood_time: i32,
    pub retaliate: i32,
    pub roll_state: u32,
    // Steering goal for this frame (ai_step output, read by the
    // match loop): the chase target, the route node (via the +42
    // turn range), or away from the target while fleeing.
    pub goal: [i32; 2],
    // Chase patience (+36): frames the current chase target has
    // kept pulling away, and its distance on the last frame.
    pub chase_clock: i32,
    pub chase_dist: u32,
    // Route-based chase (aiTryRouteToTarget 800E97B0): f455 is
    // set while the AI is chasing via the route link toward
    // the target's section, and f468 is the exit route point
    // (grp.next_node[my_sect][tgt_sect]) it steers to.
    pub route_chase: bool,
    pub route_chase_node: usize,
    // Diagnostic: why the last Chase frame did not route-chase
    // (0 = routed, 1 = my section None, 2 = target section None,
    // 3 = same section, 4 = no link, 5 = roll said no,
    // 6 = distance gate). Tallied by the match loop.
    pub route_miss: u32,
}

// Manual Clone / Copy impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for AiCar {
    fn clone(&self) -> Self {
        Self { vehicle: self.vehicle.clone(), state: self.state.clone(), route_node: self.route_node.clone(), wait_frames: self.wait_frames.clone(), fire_timer: self.fire_timer.clone(), target: self.target.clone(), mood: self.mood.clone(), mood_clock: self.mood_clock.clone(), mood_time: self.mood_time.clone(), retaliate: self.retaliate.clone(), roll_state: self.roll_state.clone(), goal: self.goal.clone(), chase_clock: self.chase_clock.clone(), chase_dist: self.chase_dist.clone(), route_chase: self.route_chase.clone(), route_chase_node: self.route_chase_node.clone(), route_miss: self.route_miss.clone() }
    }
}

impl Copy for AiCar {}


// Per-car AI tables, grounded in CAR_STATS.md section 2
// (stats-block fields +124..+144, +36, +42), port car order
// [HH, OT, WH, MG, PV, TH, SP, RK, IR, AX, FL, HS, ST, MN, BB].
pub const CAR_HUNT_FULL: [i32; 15] = [100, 20, 60, 90, 50, 50, 30, 75, 50, 65, 100, 50, 75, 100, 100];
pub const CAR_HUNT_LOW: [i32; 15] = [0, 0, 0, 60, 50, 10, 30, 30, 50, 35, 100, 50, 75, 100, 100];
pub const CAR_ATTACK_FULL: [i32; 15] = [0, 80, 40, 10, 50, 20, 60, 15, 50, 65, 0, 45, 25, 0, 0];
pub const CAR_ATTACK_LOW: [i32; 15] = [10, 100, 100, 30, 50, 40, 60, 70, 50, 35, 0, 45, 25, 0, 0];
pub const CAR_HUNT_TIME: [i32; 15] = [3600, 900, 300, 300, 600, 600, 900, 600, 600, 600, 600, 600, 600, 600, 600];
pub const CAR_ATTACK_TIME: [i32; 15] = [300, 900, 300, 1800, 600, 1200, 900, 600, 600, 600, 600, 600, 600, 600, 600];
pub const CAR_FLEE_TIME: [i32; 15] = [600, 300, 300, 300, 600, 600, 300, 600, 600, 600, 600, 600, 600, 600, 600];
pub const CAR_RETALIATE_PCT: [i32; 15] = [80, 20, 100, 7, 80, 80, 20, 80, 20, 50, 100, 40, 100, 90, 100];
pub const CAR_PASS_CHANCE: [i32; 15] = [10, 70, 30, 80, 80, 70, 70, 50, 90, 10, 10, 80, 80, 10, 0];
// +42 AI turning range (distance from the next node at which
// the AI turns toward the following node) and +36 AI chase
// patience (frames the target can keep pulling away before
// the AI re-plans its route to it).
pub const CAR_AI_TURN_RANGE: [i32; 15] = [520, 600, 440, 640, 480, 560, 560, 600, 640, 480, 440, 560, 600, 600, 880];
pub const CAR_CHASE_PATIENCE: [i32; 15] = [90, 40, 60, 75, 60, 110, 15, 25, 12, 25, 180, 40, 25, 40, 25];

// Idle -> attack proximity distance, squared, in the
// dist2 scale (each axis divided by 16). 1201 retail world
// units at the port scale x1.4747 (as ai_turn_range) is
// 1771 port units; (1771 / 16)^2 = 12255. The 1201 value
// is VERIFIED retail (aiUpdateMood 800E8A84, in the
// TM2-Decomp clone): the full rule also has the f024 angle
// gate, implemented in idle_attack_gate below. This
// constant is kept for the distance scale, not the mood
// rule itself.
pub const IDLE_ATTACK_DIST2: u32 = 12255;

// atan in the first octant: the angle (0..512, 4096 = full
// turn) whose tangent is n/d, n <= d. atan(t) ~= t * (pi/4
// + 0.273 * (1 - t)) is good to ~2 angle units, far inside
// the idle gate's tolerance (lim >= 113).
fn atan_oct_ratio(n: i32, d: i32) -> i32 {
    let t = n * 1024 / d;
    t * (512 + 178 * (1024 - t) / 1024) / 1024
}

// 12-bit atan2: the bearing from (0,0) to (dx, dz) in the
// port's heading convention (0 = +z, 1024 = +x, 4096 = full
// turn), matching retail ratan2(dx, dy) in
// aiUpdateTargetBearing (800EC3A4), where the second axis
// is the ground-plane z. Returns 0..4095.
pub fn atan2_12(dx: i32, dz: i32) -> i32 {
    if dx == 0 && dz == 0 {
        return 0;
    }
    let ax = if dx < 0 { -dx } else { dx };
    let az = if dz < 0 { -dz } else { dz };
    let base = if az >= ax { atan_oct_ratio(ax, az) } else { 1024 - atan_oct_ratio(az, ax) };
    if dx >= 0 && dz >= 0 {
        base
    } else if dx >= 0 {
        2048 - base
    } else if dz < 0 {
        2048 + base
    } else {
        4096 - base
    }
}

// Bound a 12-bit angle to [-2048, 2047] (mathBoundSAngle).
pub fn bound_s_angle(a: i32) -> i32 {
    let mut x = a % 4096;
    if x >= 2048 {
        x = x - 4096;
    } else if x < -2048 {
        x = x + 4096;
    }
    x
}

// Full idle -> attack rule (aiUpdateMood 800E8A84,
// aiUpdateTargetBearing 800EC3A4, TM2-Decomp clone).
// Retail: lim = 0 unless dist < 1201, then 2048 at dist 0
// else 136000/dist; attack iff |f024| < lim, where f024
// is the bearing to the target minus the target's heading
// minus 2048, angle-bounded: 0 means the target faces this
// car, so the tolerance tightens with distance (lim 113
// at 1201, 1360 at 100). Distances convert at the port's
// x1.4747 scale (dist_retail = dist_port / 1.4747).
pub fn idle_attack_gate(dist_port: i32, f024: i32) -> bool {
    let dist_retail = dist_port * 10000 / 14747;
    if dist_retail >= 1201 {
        return false;
    }
    let lim = if dist_retail <= 0 { 2048 } else { 136000 / dist_retail };
    let a = if f024 < 0 { -f024 } else { f024 };
    a < lim
}

// Cars with a melee special (carHasMeleeSpecial 8011D854:
// type ids 0x30 Outlaw 2, 0x70 Thumper, 0xA0 Twister, 0xB0 Axel,
// 0xC0 Mr. Slam; 0x00 is not a car type). Port car order.
pub const MELEE_SPECIAL: [bool; 15] = [false, true, false, false, false, true, false, false, true, true, true, false, false, false, false];

pub fn has_melee_special(car: usize) -> bool {
    if car < MELEE_SPECIAL.len() { MELEE_SPECIAL[car] } else { false }
}

// Distance gate for taking the route toward the target
// (aiTryRouteToTarget 800E97B0: lim 16800 retail units), in
// port units (the port's x1.4747 gate scale, as in
// idle_attack_gate and the 4320 damage gate).
pub const ROUTE_CHASE_LIM: i32 = 16800 * 14747 / 10000; // 24774 (truncated)

// aiRollTakeRoute 800E9A98: decide (partly at random, by level)
// to take the route toward the target. Level 8 always; level 5
// by difficulty (1/16, 1/8, 1/2); level 3 at 50% when elevated
// (height >= 401 retail) and near the target's height
// (|dz| < 400 retail); never for melee-special cars. Heights
// are port units (retail x1.4747): 401 -> 591, 400 -> 590.
// The port's 0..99 LCG roll stands in for retail rand(); the
// bit tests are kept as modulo tests on it.
fn roll_take_route(ai: &mut AiCar, level: usize, difficulty: u32, height: i32, dz: i32) -> bool {
    if level == 8 {
        return true;
    }
    if has_melee_special(ai.vehicle.car) {
        return false;
    }
    if level == 5 {
        let r = next_roll(ai);
        if difficulty == 0 {
            return r % 16 == 1;
        } else if difficulty < 2 {
            return r % 8 == 1;
        } else {
            return r % 2 == 1;
        }
    }
    if level == 3 && height >= 591 && dz.abs() < 590 {
        return next_roll(ai) % 2 == 1;
    }
    false
}

pub fn new_ai_car(car: usize) -> AiCar {
    AiCar { vehicle: new_vehicle(car), state: AiState::Route, route_node: 0, wait_frames: 0, fire_timer: 0, target: -1, mood: AiMood::Idle, mood_clock: 0, mood_time: 0, retaliate: retaliation_budget(car), roll_state: 12345 + (car as u32) * 97, goal: [0, 0], chase_clock: 0, chase_dist: 0, route_chase: false, route_chase_node: 0, route_miss: 0 }
}

pub fn hunt_full(car: usize) -> i32 {
    if car < CAR_HUNT_FULL.len() { CAR_HUNT_FULL[car] } else { 50 }
}

pub fn hunt_low(car: usize) -> i32 {
    if car < CAR_HUNT_LOW.len() { CAR_HUNT_LOW[car] } else { 50 }
}

pub fn attack_full(car: usize) -> i32 {
    if car < CAR_ATTACK_FULL.len() { CAR_ATTACK_FULL[car] } else { 50 }
}

pub fn attack_low(car: usize) -> i32 {
    if car < CAR_ATTACK_LOW.len() { CAR_ATTACK_LOW[car] } else { 50 }
}

pub fn hunt_time(car: usize) -> i32 {
    if car < CAR_HUNT_TIME.len() { CAR_HUNT_TIME[car] } else { 600 }
}

pub fn attack_time(car: usize) -> i32 {
    if car < CAR_ATTACK_TIME.len() { CAR_ATTACK_TIME[car] } else { 600 }
}

pub fn flee_time(car: usize) -> i32 {
    if car < CAR_FLEE_TIME.len() { CAR_FLEE_TIME[car] } else { 600 }
}

pub fn retaliate_pct(car: usize) -> i32 {
    if car < CAR_RETALIATE_PCT.len() { CAR_RETALIATE_PCT[car] } else { 80 }
}

pub fn pass_chance(car: usize) -> i32 {
    if car < CAR_PASS_CHANCE.len() { CAR_PASS_CHANCE[car] } else { 50 }
}

pub fn turn_range_value(car: usize) -> i32 {
    if car < CAR_AI_TURN_RANGE.len() { CAR_AI_TURN_RANGE[car] } else { 600 }
}

pub fn chase_patience(car: usize) -> i32 {
    if car < CAR_CHASE_PATIENCE.len() { CAR_CHASE_PATIENCE[car] } else { 40 }
}

// Retaliation budget (+140 = max HP * +142 / 100).
// Damage the AI takes is subtracted (carApplyDamage
// 800E5628); below 0 the AI is forced into attack.
pub fn retaliation_budget(car: usize) -> i32 {
    max_health(car) * retaliate_pct(car) / 100
}

// Hunt chance at a health percentage (ai_steps.c 800E8A84):
// hunt = hp% * (+124) + (100 - hp%) * (+126).
// Attack uses the same blend over +128/+130; the
// remainder (100 - hunt - attack) flees.
pub fn hunt_chance(car: usize, hp_pct: i32) -> i32 {
    let hp = if hp_pct < 0 { 0 } else if hp_pct > 100 { 100 } else { hp_pct };
    hp * hunt_full(car) / 100 + (100 - hp) * hunt_low(car) / 100
}

pub fn attack_chance(car: usize, hp_pct: i32) -> i32 {
    let hp = if hp_pct < 0 { 0 } else if hp_pct > 100 { 100 } else { hp_pct };
    hp * attack_full(car) / 100 + (100 - hp) * attack_low(car) / 100
}

// Roll the next mood for a car at a health percentage
// (ai_steps.c 800E8A84): roll < hunt -> hunt, roll < hunt
// + attack -> attack, else flee, with the per-car state
// durations (+134/+136/+138). roll is 0..99.
pub fn choose_mood(car: usize, hp_pct: i32, roll: i32) -> (AiMood, i32) {
    let r = if roll < 0 { 0 } else if roll > 99 { 99 } else { roll };
    let hunt = hunt_chance(car, hp_pct);
    if r < hunt {
        (AiMood::Hunt, hunt_time(car))
    } else if r < hunt + attack_chance(car, hp_pct) {
        (AiMood::Attack, attack_time(car))
    } else {
        (AiMood::Flee, flee_time(car))
    }
}

// Turning range in port distance units (ai_steps.c
// 800EB544 aiUpdateTurnRange): f486 = +42, scaled down
// by speed / top speed while below top speed, at least
// 160 retail world units. +42 and the 160 floor are
// retail world units, x1.4747 port scale (same scale as
// the slide-speed threshold in game.rs).
pub fn ai_turn_range(car: usize, speed: i32) -> i32 {
    let base = turn_range_value(car) * 14747 / 10000;
    let top = top_speed(car);
    if speed < top {
        let scaled = base * speed / top;
        if scaled < 236 { 236 } else { scaled }
    } else {
        base
    }
}

// Steering toward a goal from a heading (the AI steering
// rule). The reference clone holds no ai_driver.c, so the
// retail steering rule could not be re-grounded; the port
// uses the same heading-octant rule as
// input::demo_drive_pad, which already drives matches to
// completion: desired heading in octants (0 = +z,
// 1024 = +x, 2048 = -z, 3072 = -x), steer right when the
// goal is clockwise from the heading, left when
// counter-clockwise, straight when dead ahead. Returns
// 4096 / -4096 / 0, the vehicle_step steer values. This
// replaces the old x-only rule in lib.rs, which compared
// only the goal's x and ignored its z entirely.
pub fn steer_toward_goal(heading: i32, own: [i32; 3], goal: [i32; 2]) -> i32 {
    let dx = goal[0] - own[0];
    let dz = goal[1] - own[2];
    let ax = if dx < 0 { -dx } else { dx };
    let az = if dz < 0 { -dz } else { dz };
    let want: i32 = if az > ax * 2 {
        if dz >= 0 { 0 } else { 2048 }
    } else if ax > az * 2 {
        if dx >= 0 { 1024 } else { 3072 }
    } else if dx >= 0 && dz >= 0 { 512 }
    else if dx >= 0 { 1536 }
    else if dz >= 0 { 3584 }
    else { 2560 };
    let diff = (want - heading) & 4095;
    if diff == 0 { 0 } else if diff < 2048 { 4096 } else { -4096 }
}

// Deterministic roll 0..99 (retail uses rand() % 100;
// the port's LCG keeps matches reproducible).
pub fn next_roll(ai: &mut AiCar) -> i32 {
    ai.roll_state = ai.roll_state.wrapping_mul(1664525).wrapping_add(1013904223);
    ((ai.roll_state >> 16) % 100) as i32
}

// Damage taken subtracts from the retaliation budget
// (carApplyDamage 800E5628: st->retaliate -= amount).
// Call it from the match loop when a weapon hit lands
// on an AI car; the forced attack fires on the next
// mood update below.
pub fn ai_take_damage(ai: &mut AiCar, amount: i32) {
    ai.retaliate = ai.retaliate - amount;
}

// Mood update (ai_steps.c 800E8A84 aiUpdateMood). hp and
// max_hp are the AI's live values. An idle/hunting AI
// whose retaliation budget dropped below 0 is forced
// into attack for attack_time + attack_time * (roll & 3)
// frames; otherwise the clock advances 3 per game frame
// (timerGetFrameTicks) and a new mood is rolled when it
// passes the current state's time.
pub fn ai_update_mood(ai: &mut AiCar, hp: i32, max_hp: i32) {
    if (ai.mood == AiMood::Idle || ai.mood == AiMood::Hunt) && ai.retaliate < 0 {
        let roll = next_roll(ai);
        let t = attack_time(ai.vehicle.car);
        ai.mood = AiMood::Attack;
        ai.mood_time = t + t * (roll & 3);
        ai.mood_clock = 0;
        return;
    }
    ai.mood_clock = ai.mood_clock + 3;
    if ai.mood_clock > ai.mood_time {
        let hp_pct = if max_hp > 0 { hp * 100 / max_hp } else { 100 };
        let roll = next_roll(ai);
        let (mood, time) = choose_mood(ai.vehicle.car, hp_pct, roll);
        ai.mood = mood;
        ai.mood_time = time;
        ai.mood_clock = 0;
    }
}

pub fn ai_strength(level: usize) -> i32 {
    3 * (level as i32)
}

pub fn ai_wait_frames(level: usize) -> i32 {
    let l = level as i32;
    if l >= 8 { 0 } else { (8 - l) * 60 }
}

pub fn fire_interval(level: usize, difficulty: u32) -> i32 {
    let base = 80 - 4 * (level as i32);
    if difficulty >= 31 { 1 } else { base >> difficulty }
}

pub fn dist2(a: &[i32; 3], b: &[i32; 3]) -> u32 {
    let dx = (a[0] - b[0]) / 16;
    let dz = (a[2] - b[2]) / 16;
    let dxu = if dx < 0 { (-dx) as u32 } else { dx as u32 };
    let dzu = if dz < 0 { (-dz) as u32 } else { dz as u32 };
    dxu * dxu + dzu * dzu
}

pub fn nearest_target(from: &[i32; 3], vehicles: &[Vehicle], count: usize, skip: usize) -> i32 {
    let mut best: i32 = -1;
    let mut best_d: u32 = 0;
    let mut i: usize = 0;
    while i < count && i < vehicles.len() {
        if i != skip && vehicles[i].alive {
            let d = dist2(from, &vehicles[i].position);
            if best < 0 || d < best_d {
                best_d = d;
                best = i as i32;
            }
        }
        i = i + 1;
    }
    best
}

pub fn ai_step(ai: &mut AiCar, routes: &[RoutePoint], route_count: usize, grp: &Grp, level: usize, difficulty: u32, targets: &[Vehicle], target_count: usize, self_index: usize) -> bool {
    // Sync the spawn record to the live car: the caller
    // passes the live vehicles, and ai.vehicle is only a
    // record of the car's type - its position, heading and
    // health were never updated after battle entry, so
    // target selection, the chase range, flee and the route
    // advance all measured from the arena origin [0,0,0]
    // (and a respawned car kept a stale alive flag).
    // Retail reads the live record (ai->pos is the car's
    // position, aiUpdateTargetRange 800E8604).
    if self_index < target_count && self_index < targets.len() {
        ai.vehicle = targets[self_index];
    }
    if !ai.vehicle.alive {
        ai.state = AiState::Dead;
        ai.route_chase = false;
        return false;
    }
    if ai.wait_frames > 0 {
        ai.wait_frames = ai.wait_frames - 1;
        ai.state = AiState::Wait;
        ai.route_chase = false;
        return false;
    }
    // Mood first (ai_steps.c 800E8A84): the AI's own health
    // comes from the live vehicle list (targets[self_index]);
    // ai.vehicle is the spawn record, not the live car.
    // The steering goal is written to ai.goal for the match
    // loop: flee steers away from the target (retail flee,
    // ai_steps.c), hunt/attack chase within the +36 patience,
    // and route-following turns toward the following node
    // inside the +42 turn range (aiUpdateTurnRange 800EB544).
    // The fire schedule is unchanged by mood (see TESTS.md).
    let (hp, max_hp) = if self_index < target_count && self_index < targets.len() {
        (targets[self_index].health, max_health(targets[self_index].car))
    } else {
        (ai.vehicle.health, max_health(ai.vehicle.car))
    };
    ai_update_mood(ai, hp, max_hp);
    let t = nearest_target(&ai.vehicle.position, targets, target_count, self_index);
    ai.target = t;
    // Idle -> attack proximity rule (aiUpdateMood 800E8A84):
    // an idle AI whose nearest target is close AND facing
    // toward it goes straight to attack, and the hunt/attack
    // branch below then chases it. Idle AIs with no target
    // in range, or a target facing away, keep following the
    // route. The distance is the live one (ai.vehicle is
    // synced to the live car at the top of ai_step).
    if ai.mood == AiMood::Idle && t >= 0 {
        let dx = targets[t as usize].position[0] - ai.vehicle.position[0];
        let dz = targets[t as usize].position[2] - ai.vehicle.position[2];
        let dist = crate::tm2::combat::isqrt((dx as i64 * dx as i64 + dz as i64 * dz as i64) as u32) as i32;
        let bearing = atan2_12(dx, dz);
        let f024 = bound_s_angle(bearing - targets[t as usize].heading - 2048);
        if idle_attack_gate(dist, f024) {
            ai.mood = AiMood::Attack;
            ai.mood_time = attack_time(ai.vehicle.car);
            ai.mood_clock = 0;
        }
    }
    // Live speed for the turn range: the live car when the
    // caller passes it, else the spawn record.
    let live_speed = if self_index < target_count && self_index < targets.len() {
        targets[self_index].speed
    } else {
        ai.vehicle.speed
    };
    let mut goal_x: i32 = 0;
    let mut goal_z: i32 = 0;
    let mut has_goal = false;
    if ai.mood == AiMood::Flee && t >= 0 {
        // Retail flee steers away from the target: mirror
        // the target through the car's own position.
        ai.state = AiState::Route;
        ai.route_chase = false;
        goal_x = 2 * ai.vehicle.position[0] - targets[t as usize].position[0];
        goal_z = 2 * ai.vehicle.position[2] - targets[t as usize].position[2];
        has_goal = true;
    } else if (ai.mood == AiMood::Hunt || ai.mood == AiMood::Attack) && t >= 0 {
        let d = dist2(&ai.vehicle.position, &targets[t as usize].position);
        if d < 4096 * 4096 / 256 {
            if ai.state != AiState::Chase {
                // Entering a chase: reset the patience clock
                // and the distance the target is pulling away from.
                ai.chase_clock = 0;
                ai.chase_dist = d;
            } else if d > ai.chase_dist {
                ai.chase_clock = ai.chase_clock + 1;
            } else {
                ai.chase_clock = 0;
            }
            ai.chase_dist = d;
            if ai.chase_clock > chase_patience(ai.vehicle.car) {
                // +36 chase patience spent: the target kept
                // pulling away, so re-plan on the route.
                ai.state = AiState::Route;
                ai.chase_clock = 0;
            } else {
                ai.state = AiState::Chase;
                // Route-based chase (aiTryRouteToTarget 800E97B0):
                // when the target is in a different GRP section,
                // the link table (aiRouteLinkTargetTable, the
                // port's grp.next_node[my_sect][tgt_sect]) gives
                // the exit route point toward the target's
                // section; the AI steers to it instead of
                // directly at the target, so it follows the
                // roads instead of cutting across gaps. Same
                // section: direct chase (the target is on the
                // same road piece; retail's same-section lim is
                // aiRouteFollowRanges[tn]*64, a range the port
                // does not model). Whether the route is taken
                // is rolled once per entry (aiRollTakeRoute);
                // the flag sticks while the link exists and the
                // distance gate holds, and clears otherwise.
                let tgt = &targets[t as usize];
                let my_sect = section_lookup(grp, ai.vehicle.position[0], ai.vehicle.position[2], ai.vehicle.position[1]);
                let tgt_sect = section_lookup(grp, tgt.position[0], tgt.position[2], tgt.position[1]);
                let mut routed = false;
                let mut miss: u32 = 0;
                if let (Some(ms), Some(ts)) = (my_sect, tgt_sect) {
                    if ms != ts {
                        let next = grp_next_node(grp, ms, ts);
                        let dist = crate::tm2::combat::isqrt(d) as i32 * 16;
                        if next >= 0 && (next as usize) < route_count && dist < ROUTE_CHASE_LIM {
                            if !ai.route_chase {
                                let dz = tgt.position[1] - ai.vehicle.position[1];
                                ai.route_chase = roll_take_route(ai, level, difficulty, ai.vehicle.position[1], dz);
                            }
                            if ai.route_chase {
                                ai.route_chase_node = next as usize;
                                goal_x = routes[ai.route_chase_node].x;
                                goal_z = routes[ai.route_chase_node].z;
                                routed = true;
                            } else {
                                miss = 5;
                            }
                        } else if dist >= ROUTE_CHASE_LIM {
                            ai.route_chase = false;
                            miss = 6;
                        } else {
                            ai.route_chase = false;
                            miss = 4;
                        }
                    } else {
                        ai.route_chase = false;
                        miss = 3;
                    }
                } else if my_sect.is_none() {
                    ai.route_chase = false;
                    miss = 1;
                } else {
                    ai.route_chase = false;
                    miss = 2;
                }
                ai.route_miss = miss;
                if !routed {
                    goal_x = tgt.position[0];
                    goal_z = tgt.position[2];
                }
                has_goal = true;
            }
        }
    }
    if !has_goal {
        ai.state = AiState::Route;
        ai.route_chase = false;
        if route_count > 0 {
            // +42 turn range (aiUpdateTurnRange 800EB544):
            // within the range of the next node, turn toward
            // the following node instead of the current one.
            let range = ai_turn_range(ai.vehicle.car, live_speed);
            let node = routes[ai.route_node % route_count];
            let dx = node.x - ai.vehicle.position[0];
            let dz = node.z - ai.vehicle.position[2];
            if dx * dx + dz * dz < range * range {
                ai.route_node = (ai.route_node + 1) % route_count;
                let next = routes[ai.route_node % route_count];
                goal_x = next.x;
                goal_z = next.z;
            } else {
                goal_x = node.x;
                goal_z = node.z;
            }
        }
    }
    ai.goal = [goal_x, goal_z];
    ai.fire_timer = ai.fire_timer - 1;
    if ai.fire_timer <= 0 {
        ai.fire_timer = fire_interval(level, difficulty);
        return true;
    }
    false
}


