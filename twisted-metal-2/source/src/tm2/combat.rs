// Weapons, pickups and collisions, in pure Rust.
// Weapons in Twisted Metal 2, by kind: machine gun (weak, fast),
// missiles (straight), homing missiles (track a target), napalm
// (area fire), remote bombs, power missiles (heavy), and turbo
// (a pickup, not a weapon). Pickups on an arena are fixed slots:
// Holland has 25 pickup slots (reference/OpenTM2
// docs/ARENA_LOADING.md); other arenas have their own counts.
// Collision is sphere-based in fixed-point world units: two
// vehicles collide when their centres are within 512 units on
// the ground plane. Damage is applied through game::damage.
// No original code is copied.

use crate::tm2::game::{damage, mass, max_health, Vehicle, MAX_CARS_IN_MATCH};

use core::fmt;
pub const COLLIDE_DIST: i32 = 512;
pub const PICKUP_MAX: usize = 32;

pub enum WeaponKind {
    MachineGun,
    Missiles,
    Homing,
    Napalm,
    RemoteBomb,
    PowerMissiles,
    None,
}

// Manual Clone / Copy / PartialEq / Debug impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for WeaponKind {
    fn clone(&self) -> Self {
        match self {
            Self::MachineGun => Self::MachineGun,
            Self::Missiles => Self::Missiles,
            Self::Homing => Self::Homing,
            Self::Napalm => Self::Napalm,
            Self::RemoteBomb => Self::RemoteBomb,
            Self::PowerMissiles => Self::PowerMissiles,
            Self::None => Self::None,
        }
    }
}

impl Copy for WeaponKind {}

impl PartialEq for WeaponKind {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::MachineGun, Self::MachineGun) => true,
            (Self::Missiles, Self::Missiles) => true,
            (Self::Homing, Self::Homing) => true,
            (Self::Napalm, Self::Napalm) => true,
            (Self::RemoteBomb, Self::RemoteBomb) => true,
            (Self::PowerMissiles, Self::PowerMissiles) => true,
            (Self::None, Self::None) => true,
            _ => false,
        }
    }
}

impl fmt::Debug for WeaponKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MachineGun => f.write_str("MachineGun"),
            Self::Missiles => f.write_str("Missiles"),
            Self::Homing => f.write_str("Homing"),
            Self::Napalm => f.write_str("Napalm"),
            Self::RemoteBomb => f.write_str("RemoteBomb"),
            Self::PowerMissiles => f.write_str("PowerMissiles"),
            Self::None => f.write_str("None"),
        }
    }
}


pub struct Weapon {
    pub kind: WeaponKind,
    pub damage: i32,
    pub range: i32,
    pub ammo: i32,
}

// Manual Clone / Copy impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for Weapon {
    fn clone(&self) -> Self {
        Self { kind: self.kind.clone(), damage: self.damage.clone(), range: self.range.clone(), ammo: self.ammo.clone() }
    }
}

impl Copy for Weapon {}


// Base damages, retail (TM2-Decomp weapon_launch.c
// 801052BC, `weaponLaunchProjectile`: the damage is the
// last argument of the fire call for the kind). Missiles 7
// / Homing 10 were already retail, grounded in
// VANILLA_PLUS.md `bal_missiles` (the swap sets missile
// 10 / homing 7, zero bits is retail). Napalm 10 (kind 5,
// energy kind 102), 30 for Mega Napalm (`weap->mega_napalm`,
// set by the MEGA pickup); PowerMissiles 15 (kind 4);
// freeze missile 7 (energy kind 100, an energy attack with
// no port weapon kind). Machine gun 2 is the port's
// weak/fast value: retail is 1 per bullet (3 mega), half
// the hits applying (AI_VS_AI.md section 3), but the port
// fires one abstract shot per trigger pull, not per bullet.
// RemoteBomb has no direct damage: retail places a bomb
// and detonates it with area damage (portSpecialBomb +
// areaDamage 8010B5C4, big == 1), so weapon_stats reports
// 0 here and fire_weapon refuses it - see fire_remote_bomb.
pub fn weapon_stats(kind: WeaponKind) -> Weapon {
    if kind == WeaponKind::MachineGun {
        Weapon { kind: kind, damage: 2, range: 4096, ammo: -1 }
    } else if kind == WeaponKind::Missiles {
        Weapon { kind: kind, damage: 7, range: 8192, ammo: 10 }
    } else if kind == WeaponKind::Homing {
        Weapon { kind: kind, damage: 10, range: 8192, ammo: 5 }
    } else if kind == WeaponKind::Napalm {
        Weapon { kind: kind, damage: 10, range: 4096, ammo: 5 }
    } else if kind == WeaponKind::RemoteBomb {
        Weapon { kind: kind, damage: 0, range: 0, ammo: 3 }
    } else if kind == WeaponKind::PowerMissiles {
        Weapon { kind: kind, damage: 15, range: 8192, ammo: 3 }
    } else {
        Weapon { kind: kind, damage: 0, range: 0, ammo: 0 }
    }
}

// Damage modifiers (carApplyDamage 800E5628, car_damage.c),
// applied in retail order: x2 for a human Dark Tooth
// attacker (mass +122 == 100), halved by the target's
// shield flag (stats +60), /4 when attacker and target
// are both AI (1..3 becomes 0 by integer division). The
// energy shield (state +0x0E: no damage at all) is a
// separate timed state on the target (shield_frames);
// target.shield here is only the +60 flag. Returns the
// final damage.
pub fn apply_damage_modifiers(amount: i32, attacker: &Vehicle, target: &Vehicle) -> i32 {
    // Energy shield (+0x0E): no damage at all, before
    // any other modifier.
    if target.shield_frames > 0 {
        return 0;
    }
    let mut a = amount;
    if attacker.is_human && mass(attacker.car) == 100 {
        a = a * 2;
    }
    if target.shield {
        a = a / 2;
    }
    if !attacker.is_human && !target.is_human {
        a = a / 4;
    }
    a
}

// Energy shield (state +0x0E, 801046FC kind 103): while
// shield_frames > 0 the car takes no damage at all.
// Grant it for `frames` (a longer shield is never
// shortened by a shorter grant); tick it once per game
// frame. The spawn shield (40 frames = 2 s at 20 fps)
// is granted by battlematch on respawn.
pub fn grant_energy_shield(v: &mut Vehicle, frames: i32) {
    if frames > v.shield_frames {
        v.shield_frames = frames;
    }
}

pub fn shield_tick(v: &mut Vehicle) {
    if v.shield_frames > 0 {
        v.shield_frames = v.shield_frames - 1;
    }
}

// Ram damage (type 0 in carApplyDamage): hits under 5
// cannot kill - if the modified damage would take the
// target to 0 or below, the target keeps its health.
pub fn ram_damage(target: &mut Vehicle, amount: i32, attacker: &Vehicle) {
    let dealt = apply_damage_modifiers(amount, attacker, target);
    if dealt <= 0 {
        return;
    }
    if dealt < 5 && target.health - dealt <= 0 {
        return;
    }
    damage(target, dealt);
}

// Returns the final damage dealt (0 when the shot is
// refused, out of range, or modified to 0), so the match
// loop can feed it to the AI retaliation budget
// (ai_take_damage). Range and the base damage are the
// port's weapon_stats table; only the modifiers are new.
pub fn fire_weapon(attacker: &Vehicle, target: &mut Vehicle, kind: WeaponKind) -> i32 {
    // Remote bombs have no direct hit: they are placed and
    // detonated with area damage (fire_remote_bomb).
    if kind == WeaponKind::RemoteBomb {
        return 0;
    }
    let w = weapon_stats(kind);
    if w.damage == 0 {
        return 0;
    }
    // Mega Napalm (weapon_launch.c 801052BC): a napalm shot
    // fired with weap->mega_napalm set deals 30, not 10.
    // The flag is consumed by the shot; the match loop
    // clears it on the attacker's record after firing (the
    // decomp restores the flag around the launch call).
    let base = if kind == WeaponKind::Napalm && attacker.mega_napalm { 30 } else { w.damage };
    let dx = target.position[0] - attacker.position[0];
    let dz = target.position[2] - attacker.position[2];
    let d2 = dx * dx + dz * dz;
    if d2 > w.range * w.range {
        return 0;
    }
    let dealt = apply_damage_modifiers(base, attacker, target);
    damage(target, dealt);
    dealt
}

// Remote bomb radius in port units: retail areaDamage
// (8010B5C4) takes radius 100 in >>3 units, i.e. 800 retail
// world units; the port's world-unit scale is x1.4747, so
// 800 x 1.4747 = 1180 port units. Damage is 50 - d/4 on a
// surface (the port's cars are on the surface unless falling
// or sinking), 25 - d/4 airborne, where d is the >>3
// distance (d_port / 11.7976). The blast hits every living
// car in radius, including the firer (retail loops all
// cars); victims spin out in retail (carSpinOut), which the
// port does not model. Placement is free (the round is
// refunded); the detonation spends it (portSpecialBomb).
pub const REMOTE_BOMB_RADIUS: i32 = 1180;

pub fn remote_bomb_damage(dist_port: i32, on_surface: bool) -> i32 {
    let d8 = dist_port * 10000 / 117976;
    let base = if on_surface { 50 } else { 25 };
    let d = base - d8 / 4;
    if d < 0 { 0 } else { d }
}

// Place or detonate the firing car's remote bomb. `dealt`
// is filled per slot with the damage each car took (0 when
// untouched; the caller zeroes it first); returns the total
// damage dealt. Placement (no bomb out) sets the bomb at
// the firer's position and refunds the round the caller
// already spent; detonation clears the bomb and damages
// every living car in radius through the usual modifiers.
pub fn fire_remote_bomb(vehicles: &mut [Vehicle; MAX_CARS_IN_MATCH], count: usize, slot: usize, dealt: &mut [i32; MAX_CARS_IN_MATCH], damageable: &[bool; MAX_CARS_IN_MATCH]) -> i32 {
    if slot >= count || slot >= vehicles.len() {
        return 0;
    }
    if !vehicles[slot].bomb_out {
        let pos = vehicles[slot].position;
        vehicles[slot].bomb_out = true;
        vehicles[slot].bomb_pos = pos;
        if let Some(s) = weapon_ammo_slot(WeaponKind::RemoteBomb) {
            vehicles[slot].ammo[s] = vehicles[slot].ammo[s] + 1;
        }
        return 0;
    }
    let bomb = vehicles[slot].bomb_pos;
    vehicles[slot].bomb_out = false;
    let attacker = vehicles[slot];
    let mut total: i32 = 0;
    let mut o: usize = 0;
    while o < count && o < vehicles.len() {
        if vehicles[o].alive && damageable[o] {
            let dx = vehicles[o].position[0] - bomb[0];
            let dz = vehicles[o].position[2] - bomb[2];
            let adx = if dx < 0 { -dx } else { dx };
            let adz = if dz < 0 { -dz } else { dz };
            let d = if adx > adz { adx } else { adz };
            if d < REMOTE_BOMB_RADIUS {
                let on_surface = !vehicles[o].falling && !vehicles[o].sinking;
                let base = remote_bomb_damage(d, on_surface);
                let hit = apply_damage_modifiers(base, &attacker, &vehicles[o]);
                if hit > 0 {
                    damage(&mut vehicles[o], hit);
                    dealt[o] = hit;
                    total = total + hit;
                }
            }
        }
        o = o + 1;
    }
    total
}

// The nearest living opponent of the vehicle in slot `slot`,
// or None when no other car is alive. Used by the human fire
// path (lib.rs): a human fires at the nearest opponent in
// range, the same target the AI picks by hunting.
pub fn nearest_opponent(vehicles: &[Vehicle], count: usize, slot: usize) -> Option<usize> {
    let mut best: Option<usize> = None;
    let mut best_d2: i64 = 0;
    let mut i: usize = 0;
    while i < count && i < vehicles.len() {
        if i != slot && vehicles[i].alive {
            let dx = vehicles[i].position[0] - vehicles[slot].position[0];
            let dz = vehicles[i].position[2] - vehicles[slot].position[2];
            let d2 = dx as i64 * dx as i64 + dz as i64 * dz as i64;
            if best.is_none() || d2 < best_d2 {
                best = Some(i);
                best_d2 = d2;
            }
        }
        i = i + 1;
    }
    best
}

// Vehicle.weapon stores a WeaponKind discriminant (set by
// collect_pickup from `weapon as u32`). Anything outside the
// table is None, which fire_weapon refuses.
pub fn weapon_kind_from_u32(w: u32) -> WeaponKind {
    if w == 0 { WeaponKind::MachineGun }
    else if w == 1 { WeaponKind::Missiles }
    else if w == 2 { WeaponKind::Homing }
    else if w == 3 { WeaponKind::Napalm }
    else if w == 4 { WeaponKind::RemoteBomb }
    else if w == 5 { WeaponKind::PowerMissiles }
    else { WeaponKind::None }
}

// Special weapons (CAR_STATS.md section 3, weaponBlockInit
// sub_800FDCAC and weaponTick 8010388C), port car order
// [HH, OT, WH, MG, PV, TH, SP, RK, IR, AX, FL, HS, ST, MN, BB].
// Max specials held is weap+0x0B; the recharge period in
// frames is weap+0x2C; specials start at 2 held.
// SPECIAL_DAMAGE is the section 6 max damage of one use on
// one target, traced to the damage call: Sweet Tooth 15 (one
// spiral missile), Hammerhead +15 crush at the mount (his
// fire refunds the charge - see try_fire_special), Outlaw 2
// 20 (10 + 10 after 40 frames), Warthog 18 (3 x 6),
// Mr. Grimm 40, Grasshopper 15, Thumper 47 over the flame's
// life + burn, Spectre 12, Roadkill 40 (10 out, 40 back),
// Twister 28 over up to 7 catches, Axel 15 to every car
// within 800, Mr. Slam 42 (12 lift + 10 per slam),
// Shadow 25 direct hit (splash 25 - d/4, 50 - d/4 on a
// surface), Minion 37 (3 x 10 + 7 freeze), Dark Tooth 0
// (his bonus is x2 on all damage he deals). Only the
// single-hit values can be applied directly by the firing
// hook; the multi-hit / timed ones are the documented max.
pub const SPECIAL_MAX_HELD: [i32; 15] = [5, 3, 5, 3, 5, 5, 4, 5, 3, 5, 3, 5, 5, 5, 5];
pub const SPECIAL_RECHARGE: [i32; 15] = [1200, 1100, 700, 1400, 700, 1600, 700, 700, 360, 700, 1000, 400, 360, 360, 700];
pub const SPECIAL_DAMAGE: [i32; 15] = [15, 20, 18, 40, 15, 47, 12, 40, 28, 15, 42, 25, 15, 37, 0];

pub fn special_max_held(car: usize) -> i32 {
    if car < SPECIAL_MAX_HELD.len() { SPECIAL_MAX_HELD[car] } else { 5 }
}

pub fn special_recharge_frames(car: usize) -> i32 {
    if car < SPECIAL_RECHARGE.len() { SPECIAL_RECHARGE[car] } else { 700 }
}

pub fn special_damage(car: usize) -> i32 {
    if car < SPECIAL_DAMAGE.len() { SPECIAL_DAMAGE[car] } else { 0 }
}

// Special recharge (weaponTick 8010388C): if the frame
// counter reaches the recharge period, reset it and add
// 1 special, capped at the per-car max. The counter is a
// post-increment in retail (f2E++ >= period), so the
// first grant lands on tick period + 1; this matches it.
// The match loop calls this once per game frame for every
// car, human and AI alike.
pub fn special_tick(v: &mut Vehicle) {
    if v.special_timer >= special_recharge_frames(v.car) {
        v.special_timer = 0;
        if v.ammo[0] < special_max_held(v.car) {
            v.ammo[0] = v.ammo[0] + 1;
        }
    } else {
        v.special_timer = v.special_timer + 1;
    }
}

// Special firing hook (weaponFireSpecial 80105A7C). Spends
// one held special and returns the section 6 damage for
// the car, or None when no charge is held (retail returns
// at once when ammo[0] <= 0). Hammerhead's special is the
// car-mounting ram: retail refunds the charge at fire
// (ammo[0]++ then return), so firing costs nothing here
// and still reports his +15 crush; the charge is spent
// at the mount (800E6D14), spent by hammerhead_mount_spend,
// called by the match loop on a collision while his mount
// is armed (see lib.rs). Twister refunds only while his
// tornado already runs; the port models the tornado as
// a running SpecialFx, so he fires free while one is
// active (try_fire_special_free). The hook is bound in lib.rs to the fire_weapon
// action (bindings.c 0x1F, "the special weapon", L2 in
// Standard): B fires the special when a charge is held,
// else the pickup weapon; the multi-hit specials are
// applied over time by SpecialFx (below): try_fire_special
// only spends the charge and reports the total, and the
// match loop starts the fx instead of dealing the damage
// at once.
pub fn try_fire_special(v: &mut Vehicle) -> Option<i32> {
    if v.ammo[0] <= 0 {
        return None;
    }
    if v.car == 0 {
        // Hammerhead (port car 0): refund, no spend.
        return Some(special_damage(v.car));
    }
    v.ammo[0] = v.ammo[0] - 1;
    Some(special_damage(v.car))
}

// Fire a special without spending the charge: Twister's
// refund while his tornado already runs (the port models
// the tornado as a running SpecialFx, so the refund
// applies while one is active). A charge must still be
// held to fire at all.
pub fn try_fire_special_free(v: &mut Vehicle) -> Option<i32> {
    if v.ammo[0] <= 0 {
        return None;
    }
    Some(special_damage(v.car))
}

// Hammerhead's mount spend (800E6D14): his special fire
// refunds the charge, and the charge is spent when he
// mounts another car. Returns true when a charge was
// spent; the match loop calls this on a collision while
// his mount is armed (see lib.rs).
pub fn hammerhead_mount_spend(v: &mut Vehicle) -> bool {
    if v.car == 0 && v.ammo[0] > 0 {
        v.ammo[0] = v.ammo[0] - 1;
        true
    } else {
        false
    }
}

// Timed / multi-hit specials. A SpecialFx is the running
// effect of one fired special: the per-hit damages, how
// many hits, which hit is next, and the frames until the
// next hit. Single-hit specials return None from
// start_special_fx and are dealt at once by the caller.
// Schedules come from the section 6 maxima in the
// SPECIAL_DAMAGE comment above. Only Outlaw 2's 40-frame
// gap is grounded there; every other interval is
// port-chosen (the decomp comment gives the totals and
// the hit counts, not the spacing), and is recorded as
// such. Minion's 4th hit is his freeze's 7 damage; the
// freeze state itself is not modelled.
pub struct SpecialFx {
    pub car: usize,
    pub target: i32,
    pub hits: [i32; 7],
    pub hit_count: usize,
    pub next_hit: usize,
    pub timer: i32,
    pub interval: i32,
}

// Manual Clone / Copy impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for SpecialFx {
    fn clone(&self) -> Self {
        Self { car: self.car.clone(), target: self.target.clone(), hits: self.hits.clone(), hit_count: self.hit_count.clone(), next_hit: self.next_hit.clone(), timer: self.timer.clone(), interval: self.interval.clone() }
    }
}

impl Copy for SpecialFx {}


pub fn special_schedule(car: usize) -> ([i32; 7], usize, i32) {
    if car == 1 {
        ([10, 10, 0, 0, 0, 0, 0], 2, 40)
    } else if car == 2 {
        ([6, 6, 6, 0, 0, 0, 0], 3, 20)
    } else if car == 5 {
        ([10, 10, 10, 10, 7, 0, 0], 5, 15)
    } else if car == 7 {
        ([10, 40, 0, 0, 0, 0, 0], 2, 30)
    } else if car == 8 {
        ([4, 4, 4, 4, 4, 4, 4], 7, 20)
    } else if car == 10 {
        ([12, 10, 10, 10, 0, 0, 0], 4, 20)
    } else if car == 13 {
        ([10, 10, 10, 7, 0, 0, 0], 4, 15)
    } else {
        ([special_damage(car), 0, 0, 0, 0, 0, 0], 1, 0)
    }
}

pub fn special_is_multi_hit(car: usize) -> bool {
    let (_, count, _) = special_schedule(car);
    count > 1
}

pub fn start_special_fx(car: usize, target: i32) -> Option<SpecialFx> {
    if !special_is_multi_hit(car) {
        return None;
    }
    let (hits, count, interval) = special_schedule(car);
    Some(SpecialFx { car: car, target: target, hits: hits, hit_count: count, next_hit: 0, timer: 0, interval: interval })
}

// Advance one game frame; returns the damage of a hit
// landing this frame, or None. The first hit lands on
// the frame the fx is created (timer starts 0); later
// hits land `interval` frames after the previous one.
pub fn special_fx_next_hit(fx: &mut SpecialFx) -> Option<i32> {
    if fx.next_hit >= fx.hit_count {
        return None;
    }
    if fx.timer > 0 {
        fx.timer = fx.timer - 1;
        if fx.timer > 0 {
            return None;
        }
    }
    let dmg = fx.hits[fx.next_hit];
    fx.next_hit = fx.next_hit + 1;
    fx.timer = fx.interval;
    Some(dmg)
}

pub fn special_fx_done(fx: &SpecialFx) -> bool {
    fx.next_hit >= fx.hit_count
}

// Integer square root (floor), for Shadow splash
// distances. Binary search, no floats.
pub fn isqrt(n: u32) -> u32 {
    if n < 2 {
        return n;
    }
    let mut lo: u32 = 1;
    let mut hi: u32 = 65535;
    while lo < hi {
        let mid = lo + (hi - lo + 1) / 2;
        if mid * mid <= n {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    lo
}

// Shadow's splash: 25 - d/4, where d is the distance in
// the /16 units of ai::dist2 (the port's distance scale:
// coordinates divided by 16). A car 1600 port units away
// is d = 100, splash 0 - the splash only reaches close
// cars. The 50 - d/4 "on a surface" variant has no
// surface-hit event in the port and is not modelled.
pub fn shadow_splash_damage(dist_port: i32) -> i32 {
    if dist_port < 0 {
        return 0;
    }
    let d = dist_port / 16;
    let dmg = 25 - d / 4;
    if dmg < 0 { 0 } else { dmg }
}

// Weapon ammo tracking (weapon_tick.c 8010388C,
// pickup_apply.c 8010AFC8, arena_load_register.c
// pickupSlotsReset 8010AE04). The port's ammo slots are
// Vehicle.ammo: [0] specials, [1] missiles, [2] homing,
// [3] napalm, [4] power missiles, [5] remote bombs.
// A pickup adds the table amount, capped by the free
// capacity: pickupAmmoTable is 2 for every weapon except
// index 3, which is 1 - and pickupAmmoAmounts[k] is
// pickupAmmoTable[k + 1], so slot 3 (napalm) gets 1 and
// every other pickup weapon gets 2. Total pickup capacity
// (weap+0x24) is 24 for every real car; held is the sum
// of ammo[1..7]. The machine gun is not ammo-tracked
// (infinite, as in retail UpdateGuns).
pub fn weapon_ammo_slot(kind: WeaponKind) -> Option<usize> {
    if kind == WeaponKind::Missiles { Some(1) }
    else if kind == WeaponKind::Homing { Some(2) }
    else if kind == WeaponKind::Napalm { Some(3) }
    else if kind == WeaponKind::PowerMissiles { Some(4) }
    else if kind == WeaponKind::RemoteBomb { Some(5) }
    else { None }
}

pub fn pickup_ammo_amount(kind: WeaponKind) -> i32 {
    if kind == WeaponKind::Napalm { 1 } else { 2 }
}

pub fn ammo_capacity() -> i32 {
    24
}

pub fn ammo_held(v: &Vehicle) -> i32 {
    let mut held: i32 = 0;
    let mut i: usize = 1;
    while i < 6 {
        held = held + v.ammo[i];
        i = i + 1;
    }
    held
}

// Give a weapon pickup's ammo to a car. Returns false
// when the car is already at capacity (retail: the pickup
// is refused with the "full" message and is not consumed).
// On success the weapon becomes the car's selected weapon,
// as in retail (selected when the selector is empty).
pub fn give_pickup_ammo(v: &mut Vehicle, kind: WeaponKind) -> bool {
    if weapon_ammo_slot(kind).is_none() {
        v.weapon = kind as u32;
        return true;
    }
    let slot = weapon_ammo_slot(kind).unwrap();
    let remaining = ammo_capacity() - ammo_held(v);
    if remaining <= 0 {
        return false;
    }
    let mut amount = pickup_ammo_amount(kind);
    if amount > remaining {
        amount = remaining;
    }
    v.ammo[slot] = v.ammo[slot] + amount;
    v.weapon = kind as u32;
    true
}

// Spend one round of the selected weapon. The machine gun
// is infinite and always fires; other weapons need ammo.
// (weapon_select.c: kind 8 or ammo[kind] <= 0 cannot fire;
// weaponFireSelected decrements ammo[kind] on fire.)
pub fn consume_ammo(v: &mut Vehicle, kind: WeaponKind) -> bool {
    if kind == WeaponKind::MachineGun {
        return true;
    }
    if let Some(slot) = weapon_ammo_slot(kind) {
        if v.ammo[slot] > 0 {
            v.ammo[slot] = v.ammo[slot] - 1;
            return true;
        }
    }
    false
}

// AI weapon tick (weaponTick 8010388C): for AI cars (and
// humans with the infinite flag) every weapon count is
// reset to 1 each tick, with turbo 990 and energy 1000 -
// AI cars effectively never run out. The port resets the
// tracked slots (specials + pickup weapons); turbo and
// energy are separate port systems. Retail resets ammo[0]
// (specials) too, which the port mirrors here; the
// recharge tick after it can raise specials back up.
pub fn ai_ammo_reset(v: &mut Vehicle) {
    let mut i: usize = 0;
    while i < 6 {
        v.ammo[i] = 1;
        i = i + 1;
    }
}

pub enum PickupKind {
    Health,
    Turbo,
    Weapon,
    None,
}

// Manual Clone / Copy / PartialEq / Debug impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for PickupKind {
    fn clone(&self) -> Self {
        match self {
            Self::Health => Self::Health,
            Self::Turbo => Self::Turbo,
            Self::Weapon => Self::Weapon,
            Self::None => Self::None,
        }
    }
}

impl Copy for PickupKind {}

impl PartialEq for PickupKind {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Health, Self::Health) => true,
            (Self::Turbo, Self::Turbo) => true,
            (Self::Weapon, Self::Weapon) => true,
            (Self::None, Self::None) => true,
            _ => false,
        }
    }
}

impl fmt::Debug for PickupKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Health => f.write_str("Health"),
            Self::Turbo => f.write_str("Turbo"),
            Self::Weapon => f.write_str("Weapon"),
            Self::None => f.write_str("None"),
        }
    }
}


pub struct Pickup {
    pub kind: PickupKind,
    pub weapon: WeaponKind,
    pub position: [i32; 3],
    pub taken: bool,
    pub respawn_frames: i32,
}

// Manual Clone / Copy impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for Pickup {
    fn clone(&self) -> Self {
        Self { kind: self.kind.clone(), weapon: self.weapon.clone(), position: self.position.clone(), taken: self.taken.clone(), respawn_frames: self.respawn_frames.clone() }
    }
}

impl Copy for Pickup {}


pub fn new_pickup(kind: PickupKind, weapon: WeaponKind, x: i32, z: i32) -> Pickup {
    Pickup { kind: kind, weapon: weapon, position: [x, 0, z], taken: false, respawn_frames: 0 }
}

pub fn collect_pickup(v: &mut Vehicle, p: &mut Pickup) -> bool {
    if p.taken {
        return false;
    }
    let dx = v.position[0] - p.position[0];
    let dz = v.position[2] - p.position[2];
    if dx * dx + dz * dz > COLLIDE_DIST * COLLIDE_DIST {
        return false;
    }
    p.taken = true;
    p.respawn_frames = 600;
    if p.kind == PickupKind::Health {
        v.health = v.health + 25;
        if v.health > max_health(v.car) {
            v.health = max_health(v.car);
        }
    } else if p.kind == PickupKind::Turbo {
        v.turbo = v.turbo + 3;
    } else if p.kind == PickupKind::Weapon {
        // Weapon pickups add ammo (pickup_apply.c 8010AFC8);
        // a full car does not consume the pickup.
        if !give_pickup_ammo(v, p.weapon) {
            p.taken = false;
            p.respawn_frames = 0;
            return false;
        }
    }
    true
}

pub fn pickup_tick(p: &mut Pickup) {
    if p.taken && p.respawn_frames > 0 {
        p.respawn_frames = p.respawn_frames - 1;
        if p.respawn_frames == 0 {
            p.taken = false;
        }
    }
}

pub fn vehicles_collide(a: &Vehicle, b: &Vehicle) -> bool {
    if !a.alive || !b.alive {
        return false;
    }
    let dx = a.position[0] - b.position[0];
    let dz = a.position[2] - b.position[2];
    dx * dx + dz * dz < COLLIDE_DIST * COLLIDE_DIST
}

pub fn collide_vehicles(a: &mut Vehicle, b: &mut Vehicle, a_damageable: bool, b_damageable: bool) -> bool {
    if !vehicles_collide(a, b) {
        return false;
    }
    // Ram hits go through carApplyDamage (type 0): the
    // modifiers apply, and a hit under 5 cannot kill. The
    // attacker copies are the pre-collision cars. The 4320
    // gate (carApplyDamage 800E585C) is applied by the
    // caller per victim: a gated car takes no ram damage,
    // but the velocity exchange below still happens.
    let ac = *a;
    let bc = *b;
    if a_damageable {
        ram_damage(a, 1, &bc);
    }
    if b_damageable {
        ram_damage(b, 1, &ac);
    }
    // Mass-weighted velocity exchange (stats +122: the impulse
    // split is +122/(+122 + other's +122), applied as the 1-D
    // elastic exchange v' = v + 2*other_mass/total*(other_v - v)).
    // Equal masses swap velocities, as before; a heavier car
    // barely changes speed while a lighter one bounces off
    // faster than the other was going.
    let ma = mass(a.car);
    let mb = mass(b.car);
    let total = ma + mb;
    let nax = a.velocity[0] + (b.velocity[0] - a.velocity[0]) * 2 * mb / total;
    let naz = a.velocity[2] + (b.velocity[2] - a.velocity[2]) * 2 * mb / total;
    let nbx = b.velocity[0] + (a.velocity[0] - b.velocity[0]) * 2 * ma / total;
    let nbz = b.velocity[2] + (a.velocity[2] - b.velocity[2]) * 2 * ma / total;
    a.velocity[0] = nax;
    a.velocity[2] = naz;
    b.velocity[0] = nbx;
    b.velocity[2] = nbz;
    true
}


