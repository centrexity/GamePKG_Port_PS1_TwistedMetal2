// Falling off the arena and drowning in deep water, in pure Rust.
//
// Retail has no boundary walls: a car can drive off the edge of
// any arena. What it does then is fixed by the decomp
// (TM2-Decomp, docs/GAME_EVENTS.md section 6, CONFIRMED, and
// src/semantic/car_tick.c / ai_driver.c / world_fall_limit.c /
// misc_one_liners.c):
//   - worldFallLimitZ (8011EC0C): per level, the height below
//     which the car's +0x1F "below level" flag (state.falling
//     here) is set: default -8000; level 5 New York and level 12
//     Roof Tops 6000; level 6 Antarctica 3840 (0xF00); level 8
//     Hong Kong -8000, except a human car with height < 0 and
//     horizontal y < -13920 gets 0.
//   - worldFallDeathZ (8011ECC4): 80, except level 8: -800.
//   - Per frame, in humanCarTick (800DC88C) and aiCarDrive
//     (800E7EDC): if not falling and height < limit, falling = 1;
//     else if falling and FALL_Z < death, HP = -1 (killer stays
//     -1: "fell off the map"); else if falling and limit < height,
//     falling = 0. Retail measures the body height (FALL_Z =
//     motion.pos[2]); the TM2_PORT_FALL_WHEELS variant that
//     subtracts ride height is a port fix, not retail.
//   - Deep water (ground class 4, carGroundEffects 800ED128):
//     sets sinking and +0x1F, HP -= ticks each frame, speed
//     halved, wheels sink. The harbour is Hong Kong's section 23
//     (GAME_EVENTS.md 1.3 / ARENA_SWITCHES.md: "deep water (Hong
//     Kong section 23, the harbour: a map edge, Q2)").
//
// Port coordinates: position[0] = x, position[1] = height (the
// retail z), position[2] = horizontal z (the retail y). So the
// Hong Kong special case reads height = position[1] and
// horiz = position[2]. Arena index 0..7 is the tournament order
// (arena.rs), which is retail levels 1..8 (ARENA_SWITCHES.md).
// On-disc check (2026-11-29, --terrain route-ground ranges):
// ROOF routes sit at 6400..7640 (above the 6000 limit), ICE at
// 4000..5497 (above 3840), so no arena's cars start below their
// limit. HKONG routes go down to -157 in the harbour.
//
// Fall motion is the one part with no retail constant to copy:
// retail falls the car through its wheels (car_wheels.c), and
// the port has no wheels and no vertical velocity. The port
// falls a car at an accelerating rate (FALL_GRAVITY per frame
// squared, capped at FALL_SPEED_MAX); that is a port choice,
// documented here, not a retail value. The death rule above
// is exact.

// Retail level id for a port arena index (tournament order).
pub fn level_id(arena: usize) -> usize {
    if arena < 8 {
        arena + 1
    } else {
        1
    }
}

// worldFallLimitZ (8011EC0C). height is the car's height
// (port position[1]); horiz is the other horizontal axis
// (port position[2], the retail y).
pub fn fall_limit_z(level: usize, human: bool, height: i32, horiz: i32) -> i32 {
    if level == 8 {
        let mut h: i32 = -8000;
        if human && height < 0 && horiz < -13920 {
            h = 0;
        }
        return h;
    }
    if level == 5 || level == 12 {
        return 6000;
    }
    if level == 6 {
        return 3840;
    }
    -8000
}

// worldFallDeathZ (8011ECC4).
pub fn fall_death_z(level: usize) -> i32 {
    if level == 8 {
        -800
    } else {
        80
    }
}

// One frame of the retail fall state machine (car_tick.c
// 166-174, ai_driver.c 156-163). Returns (falling, dead).
// FALL_Z is the body height, i.e. the port's position[1].
pub fn fall_step(falling: bool, height: i32, level: usize, human: bool, horiz: i32) -> (bool, bool) {
    let limit = fall_limit_z(level, human, height, horiz);
    if !falling {
        if height < limit {
            return (true, false);
        }
        return (false, false);
    }
    if height < fall_death_z(level) {
        return (true, true);
    }
    if limit < height {
        return (false, false);
    }
    (true, false)
}

// Port-chosen fall motion (see the header): accelerating fall,
// units per frame. A car driving off the LA edge at height 0
// reaches the -8000 limit in ~45 frames (~2.2 s at 20 fps).
pub const FALL_GRAVITY: i32 = 8;
pub const FALL_SPEED_MAX: i32 = 320;

pub fn fall_speed_next(speed: i32) -> i32 {
    let mut s = speed + FALL_GRAVITY;
    if s > FALL_SPEED_MAX {
        s = FALL_SPEED_MAX;
    }
    if s < 0 {
        s = 0;
    }
    s
}

// Deep water: Hong Kong harbour, GRP section 23 (see header).
pub const DEEP_WATER_LEVEL: usize = 8;
pub const DEEP_WATER_SECTION: usize = 23;
// Port-chosen sink rate, units per frame (retail sinks the
// wheels 2-4 per frame in carGroundEffects; the port has no
// wheels, so the body sinks 3 per frame while on the section).
pub const SINK_RATE: i32 = 3;
// Retail deep-water HP drain: hp -= timerGetFrameTicks() per
// frame; the port runs the match at 20 fps, so 1 per frame.
pub const SINK_DAMAGE_PER_FRAME: i32 = 1;


