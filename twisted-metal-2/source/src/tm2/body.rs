//! Car body pose: pitch and roll from the four wheel contact
//! heights, body height from their average, and cornering lean.
//!
//! Grounded in the decomp, not invented:
//! - `carBodyPoseUpdate` 80114F24 (`car_body_pose.c`): the body
//!   object's pitch/roll come from the wheel-height differences
//!   (the lateral axle vector wheel3 - wheel2 gives pitch, the
//!   longitudinal vector wheel0 - wheel2 gives roll), the body
//!   height is the average of the four wheel heights, +3 for
//!   type ids 0x40 Warthog, 0x60 Thumper, 0xA0 Crimson Fury,
//!   0xB0 Axel, 0xC0 Twister. Wheel layout: wheel0 front-left,
//!   wheel1 front-right, wheel2 rear-left, wheel3 rear-right.
//! - `CAR_STATS.md` (+106 body_lean, +52 pitch travel, +72 track
//!   width, +74 wheelbase, +78 front axle, +80 rear axle):
//!   lean_angle = body_lean * 682 / 100 (682 = 60 degrees in
//!   12-bit angle units); pitch travel and wheelbase bound the
//!   sway pitch.
//! - `carBodySwayUpdate` 800E5134 (`ai_route_nodes.c:216`):
//!   lean_roll eases (mathBlendValue, 90%) toward
//!   steer * lean_max / steer_limit * |speed| / reverse_cap,
//!   clamped to +-lean_max, where steer_limit is divided by 10
//!   for AI cars; lean_pitch eases toward -lim, where lim is
//!   the speed change clamped to +-ratan2(pitch_travel +52,
//!   wheelbase +74), human only (AI lim = 0).
//!
//! Port adaptations, stated plainly:
//! - The port's steer input is -4096..4096 (full lock = 4096),
//!   so steer_limit is the full-lock value 4096 and the AI's
//!   /10 becomes a x10 multiplier on the lock fraction.
//! - reverse_cap is top_speed * 3/4 (CAR_STATS.md +84).
//! - The sway pitch (speed-change nose dive/lift) is not
//!   modelled: the port does not track per-frame speed change,
//!   and the AI target is 0 anyway. Terrain pitch is modelled.
//! - Wheel heights come from terrain.height_at at the four
//!   wheel positions; a wheel with no surface under it falls
//!   back to the car's current height.
//! - All retail distances are scaled x14747/10000 to port units.

use crate::tm2::game::{cos_fixed, sin_fixed, top_speed, Vehicle, FIXED_ONE};
use crate::tm2::terrain::{height_at, Terrain};

// Per-car tables in PORT car order
// [HH, OT, WH, MG, GH, TH, SP, RK, TW, AX, MS, SH, ST, MN, BB]
// (type ids 0x20, 0x30, 0x40, 0x50, 0x60, 0x70, 0x80, 0x90,
//  0xA0, 0xB0, 0xC0, 0xD0, 0x10, 0xE0, 0xF0).
/// body_lean (+106), percent of 60 degrees.
pub const BODY_LEAN: [i32; 15] = [40, 20, 15, -70, 40, 60, 15, 25, 20, 55, 40, 35, 75, 20, 75];
/// Track width (+72), retail units.
pub const TRACK_WIDTH: [i32; 15] = [86, 52, 56, 53, 73, 52, 52, 52, 72, 116, 74, 50, 66, 108, 173];
/// Front axle offset (+78), retail units, forward positive.
pub const FRONT_AXLE: [i32; 15] = [64, 58, 64, 50, 41, 59, 48, 52, 56, 56, 61, 60, 56, 126, 216];
/// Rear axle offset (+80), retail units, forward positive.
pub const REAR_AXLE: [i32; 15] = [-76, -62, -61, -41, -54, -75, -62, -64, -70, -56, -79, -105, -33, -126, -269];
/// +3 body height (car_body_pose.c): Warthog, Grasshopper,
/// Twister, Axel, Mr. Slam (port indices 2, 4, 8, 9, 10).
pub const BODY_HEIGHT_PLUS3: [bool; 15] = [false, false, true, false, true, false, false, false, true, true, true, false, false, false, false];

/// lean_angle = body_lean * 682 / 100 (CAR_STATS.md +106).
pub fn lean_angle(car: usize) -> i32 {
    if car < BODY_LEAN.len() { BODY_LEAN[car] * 682 / 100 } else { 0 }
}

/// 12-bit atan(n/d): 1024 = 90 degrees, signed. Same
/// first-octant approximation as ai::atan_oct_ratio
/// (t*(pi/4 + 0.273*(1-t))), extended past 45 degrees by
/// atan(n/d) = 1024 - atan(d/n) and to all signs by symmetry.
pub fn atan_ratio(n: i32, d: i32) -> i32 {
    if d == 0 {
        return if n >= 0 { 1024 } else { -1024 };
    }
    if n == 0 {
        return 0;
    }
    let sign: i32 = if (n < 0) != (d < 0) { -1 } else { 1 };
    let an = n.abs();
    let ad = d.abs();
    let a: i32 = if an <= ad { atan_oct(an, ad) } else { 1024 - atan_oct(ad, an) };
    sign * a
}

fn atan_oct(n: i32, d: i32) -> i32 {
    // 0 <= n <= d; 12-bit angle, 1024 = 90 degrees.
    let t = n * 1024 / d;
    t * (512 + 178 * (1024 - t) / 1024) / 1024
}

/// Retail distance -> port units (world-unit scale x1.4747).
fn scale(v: i32) -> i32 {
    v * 14747 / 10000
}

/// Wheel contact heights [front-left, front-right, rear-left,
/// rear-right], from terrain.height_at at the four wheel
/// positions (front/rear axle x +-track/2, rotated by heading).
/// A wheel with no surface under it falls back to the car's
/// current height.
pub fn wheel_heights(t: &Terrain, v: &Vehicle) -> [i32; 4] {
    let car = if v.car < 15 { v.car } else { 0 };
    let track = scale(TRACK_WIDTH[car]);
    let front = scale(FRONT_AXLE[car]);
    let rear = scale(REAR_AXLE[car]);
    let fx = sin_fixed(v.heading);
    let fz = cos_fixed(v.heading);
    let rx = fz;
    let rz = -fx;
    let half = track / 2;
    let pts: [[i32; 2]; 4] = [
        [v.position[0] + (fx * front - rx * half) / FIXED_ONE, v.position[2] + (fz * front - rz * half) / FIXED_ONE],
        [v.position[0] + (fx * front + rx * half) / FIXED_ONE, v.position[2] + (fz * front + rz * half) / FIXED_ONE],
        [v.position[0] + (fx * rear - rx * half) / FIXED_ONE, v.position[2] + (fz * rear - rz * half) / FIXED_ONE],
        [v.position[0] + (fx * rear + rx * half) / FIXED_ONE, v.position[2] + (fz * rear + rz * half) / FIXED_ONE],
    ];
    let mut h = [0i32; 4];
    let mut i = 0;
    while i < 4 {
        h[i] = match height_at(t, pts[i][0], pts[i][1]) {
            Some(y) => y,
            None => v.position[1],
        };
        i += 1;
    }
    h
}

/// Update one vehicle's body pose from the terrain and its
/// current steer/speed. Call once per game frame, after
/// ground_follow (the wheels need the car's settled position).
pub fn update_body_pose(t: &Terrain, v: &mut Vehicle) {
    let car = if v.car < 15 { v.car } else { 0 };
    let track = scale(TRACK_WIDTH[car]);
    let wheelbase = scale(FRONT_AXLE[car] - REAR_AXLE[car]);
    let h = wheel_heights(t, v);
    // Terrain pitch: front axle higher than rear lifts the nose.
    let front_avg = (h[0] + h[1]) / 2;
    let rear_avg = (h[2] + h[3]) / 2;
    let pitch = atan_ratio(front_avg - rear_avg, wheelbase.max(1));
    // Terrain roll: right side higher than left rolls right.
    let right_avg = (h[1] + h[3]) / 2;
    let left_avg = (h[0] + h[2]) / 2;
    let terrain_roll = atan_ratio(right_avg - left_avg, track.max(1));
    // Body height: average wheel height, +3 for five types
    // (car_body_pose.c: h = (((w0+w2)>>1)+((w1+w3)>>1))>>1).
    let mut y = (((h[0] + h[2]) >> 1) + ((h[1] + h[3]) >> 1)) >> 1;
    if BODY_HEIGHT_PLUS3[car] {
        y += scale(3);
    }
    v.body_y = y;
    // Cornering lean (carBodySwayUpdate): ease lean_roll toward
    // steer * lean_max / steer_limit * |speed| / reverse_cap,
    // clamped to +-lean_max; AI steer_limit is /10 (x10 here).
    let lean_max = lean_angle(car);
    let reverse_cap = (top_speed(car) * 3 / 4).max(1);
    let mut target = v.steer * lean_max / 4096 * v.speed.abs() / reverse_cap;
    if !v.is_human {
        target = target * 10;
    }
    // Clamp by magnitude: lean_max itself is negative for
    // Mr. Grimm (body_lean -70, he leans INTO the turn).
    let lim = lean_max.abs();
    if target > lim {
        target = lim;
    }
    if target < -lim {
        target = -lim;
    }
    // mathBlendValue(value, target, 90): 90% of the way to target.
    v.lean_roll = v.lean_roll + (target - v.lean_roll) * 90 / 100;
    v.body_pitch = pitch;
    v.body_roll = terrain_roll + v.lean_roll;
}

/// Update every alive vehicle's body pose (one game frame).
pub fn update_body_poses(vehicles: &mut [Vehicle], count: usize, t: &Terrain) {
    let mut i = 0;
    while i < count && i < vehicles.len() {
        if vehicles[i].alive {
            update_body_pose(t, &mut vehicles[i]);
        }
        i += 1;
    }
}


