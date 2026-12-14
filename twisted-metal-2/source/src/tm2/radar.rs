// Radar / minimap, in pure Rust. From decomp/files/src/port/
// port_radar.c (read as reference, not copied): every player's
// radar shows every other player and every computer car, by the
// game's own rule for players 1-2. A car within 400 of the radar
// owner's height shows every frame; one higher or lower shows
// on 1 frame in 5 (rand() % 5 == 0: a faint, twinkling dot).
// The pairs of players 1 and 2, and the computer cars on player
// 1's radar (and player 2's in co-op), are the game's. Order:
// radar by radar, its players, then the computer cars.
// portConfig.radar_solid: every dot every frame.
//
// Coordinate note: the original's motion.pos[2] is its height
// (z-up in the original's record). The port's Vehicle.position
// is [x, y, z] with y-up, so the 400-unit height rule uses
// position[1] here. The radar-space delta is the (x, z) offset
// rotated by the owner's yaw, as hudRadarPlotCar takes it.

use crate::tm2::game::{sin_fixed, cos_fixed, FIXED_ONE};

use core::fmt;
pub const RADAR_HEIGHT_RANGE: i32 = 400;
pub const RADAR_MAX_DOTS: usize = 16;
pub const RADAR_MAX_AI: usize = 9;

pub struct RadarDot {
    pub car: usize,
    pub is_ai: bool,
    pub dx: i32,
    pub dz: i32,
    pub faint: bool,
}

// Manual Clone / Copy / Debug / PartialEq impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for RadarDot {
    fn clone(&self) -> Self {
        Self { car: self.car.clone(), is_ai: self.is_ai.clone(), dx: self.dx.clone(), dz: self.dz.clone(), faint: self.faint.clone() }
    }
}

impl Copy for RadarDot {}

impl PartialEq for RadarDot {
    fn eq(&self, other: &Self) -> bool {
        self.car == other.car && self.is_ai == other.is_ai && self.dx == other.dx && self.dz == other.dz && self.faint == other.faint
    }
}

impl fmt::Debug for RadarDot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RadarDot")
            .field("car", &self.car)
            .field("is_ai", &self.is_ai)
            .field("dx", &self.dx)
            .field("dz", &self.dz)
            .field("faint", &self.faint)
            .finish()
    }
}


// One other car, as the radar sees it. Returns None when the
// car is not shown this frame (height rule + twinkle).
// frame is the game frame counter (20 fps); the original's
// rand() % 5 == 0 becomes frame % 5 == 0 (no rand in the guest).
pub fn radar_dot(owner_pos: [i32; 3], owner_yaw: i32, other_pos: [i32; 3], car: usize, is_ai: bool, frame: u32, solid: bool) -> Option<RadarDot> {
    let dy = other_pos[1] - owner_pos[1];
    let ady = if dy < 0 { -dy } else { dy };
    let mut faint = false;
    if ady >= RADAR_HEIGHT_RANGE && !solid {
        if frame % 5 != 0 {
            return None;
        }
        faint = true;
    }
    let rx = other_pos[0] - owner_pos[0];
    let rz = other_pos[2] - owner_pos[2];
    // Rotate the offset by the owner's yaw into radar space.
    let s = sin_fixed(owner_yaw);
    let c = cos_fixed(owner_yaw);
    let dx = (rx * c - rz * s) / FIXED_ONE;
    let dz = (rx * s + rz * c) / FIXED_ONE;
    Some(RadarDot { car: car, is_ai: is_ai, dx: dx, dz: dz, faint: faint })
}

// Dots for one owner's radar. humans are the player vehicles
// (position, car, alive), ai the computer cars. game_mode 2 is
// co-op: player 2's radar also gets the computer cars. The
// players 1-2 pair rule: each skips the other (the game's own
// radar code draws those). AI cars are drawn on radars of
// players 3+ (and player 2 in co-op), never player 1's.
// Returns the dot count; dots are written into out.
pub fn radar_dots(owner: usize, humans: &[[i32; 3]; 4], human_cars: &[usize; 4], human_alive: &[bool; 4], human_count: usize, ai: &[[i32; 3]; 9], ai_cars: &[usize; 9], ai_alive: &[bool; 9], ai_count: usize, game_mode: u32, frame: u32, solid: bool, out: &mut [RadarDot; RADAR_MAX_DOTS]) -> usize {
    let mut n: usize = 0;
    let mut i: usize = 0;
    while i < human_count && i < 4 {
        if i != owner && !(i < 2 && owner < 2) && human_alive[i] {
            if let Some(d) = radar_dot(humans[owner], 0, humans[i], human_cars[i], false, frame, solid) {
                if n < RADAR_MAX_DOTS {
                    out[n] = d;
                    n = n + 1;
                }
            }
        }
        i = i + 1;
    }
    // AI cars: not on player 1's radar, nor player 2's unless
    // co-op (game_mode 2).
    if owner != 0 && (owner != 1 || game_mode == 2) {
        let mut k: usize = 0;
        while k < ai_count && k < RADAR_MAX_AI {
            if ai_alive[k] {
                if let Some(d) = radar_dot(humans[owner], 0, ai[k], ai_cars[k], true, frame, solid) {
                    if n < RADAR_MAX_DOTS {
                        out[n] = d;
                        n = n + 1;
                    }
                }
            }
            k = k + 1;
        }
    }
    n
}


