// Full-match loop and results, in pure Rust.
// A match: RoundStart -> Battle -> RoundEnd -> MatchEnd.
// Lives: each car starts with 3 lives in a Deathmatch (the
// original's tournament Deathmatch). When a car is killed it
// loses a life and respawns if lives remain; at 0 lives it is
// out. The match ends when one car remains alive, or when the
// human player is out. Results record kills, deaths and the
// winner per car. Scoring: 1 point per kill.

use crate::tm2::game::{max_health, Vehicle, MAX_CARS_IN_MATCH};

use core::fmt;
pub const START_LIVES: i32 = 3;

pub enum MatchPhase {
    RoundStart,
    Battle,
    RoundEnd,
    MatchEnd,
}

// Manual Clone / Copy / PartialEq / Debug impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for MatchPhase {
    fn clone(&self) -> Self {
        match self {
            Self::RoundStart => Self::RoundStart,
            Self::Battle => Self::Battle,
            Self::RoundEnd => Self::RoundEnd,
            Self::MatchEnd => Self::MatchEnd,
        }
    }
}

impl Copy for MatchPhase {}

impl PartialEq for MatchPhase {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::RoundStart, Self::RoundStart) => true,
            (Self::Battle, Self::Battle) => true,
            (Self::RoundEnd, Self::RoundEnd) => true,
            (Self::MatchEnd, Self::MatchEnd) => true,
            _ => false,
        }
    }
}

impl fmt::Debug for MatchPhase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RoundStart => f.write_str("RoundStart"),
            Self::Battle => f.write_str("Battle"),
            Self::RoundEnd => f.write_str("RoundEnd"),
            Self::MatchEnd => f.write_str("MatchEnd"),
        }
    }
}


pub struct MatchResult {
    pub car: usize,
    pub kills: i32,
    pub deaths: i32,
    pub lives_left: i32,
    pub winner: bool,
}

// Manual Clone / Copy impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for MatchResult {
    fn clone(&self) -> Self {
        Self { car: self.car.clone(), kills: self.kills.clone(), deaths: self.deaths.clone(), lives_left: self.lives_left.clone(), winner: self.winner.clone() }
    }
}

impl Copy for MatchResult {}


pub struct Match {
    pub phase: MatchPhase,
    pub lives: [i32; MAX_CARS_IN_MATCH],
    pub kills: [i32; MAX_CARS_IN_MATCH],
    pub deaths: [i32; MAX_CARS_IN_MATCH],
    pub frame: u64,
    pub round: u32,
    pub winner: i32,
}

// Manual Clone / Copy impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for Match {
    fn clone(&self) -> Self {
        Self { phase: self.phase.clone(), lives: self.lives.clone(), kills: self.kills.clone(), deaths: self.deaths.clone(), frame: self.frame.clone(), round: self.round.clone(), winner: self.winner.clone() }
    }
}

impl Copy for Match {}


pub fn new_match(vehicle_count: usize) -> Match {
    let mut m = Match { phase: MatchPhase::RoundStart, lives: [0; MAX_CARS_IN_MATCH], kills: [0; MAX_CARS_IN_MATCH], deaths: [0; MAX_CARS_IN_MATCH], frame: 0, round: 1, winner: -1 };
    let mut i: usize = 0;
    while i < MAX_CARS_IN_MATCH {
        if i < vehicle_count {
            m.lives[i] = START_LIVES;
        }
        i = i + 1;
    }
    m
}

pub fn alive_count(vehicles: &[Vehicle], count: usize) -> usize {
    let mut n: usize = 0;
    let mut i: usize = 0;
    while i < count && i < vehicles.len() {
        if vehicles[i].alive {
            n = n + 1;
        }
        i = i + 1;
    }
    n
}

pub fn record_kill(m: &mut Match, killer: usize, victim: usize, vehicles: &mut [Vehicle]) {
    if killer < MAX_CARS_IN_MATCH {
        m.kills[killer] = m.kills[killer] + 1;
    }
    if victim < MAX_CARS_IN_MATCH {
        m.deaths[victim] = m.deaths[victim] + 1;
        m.lives[victim] = m.lives[victim] - 1;
        if m.lives[victim] > 0 {
            vehicles[victim].alive = true;
            vehicles[victim].health = max_health(vehicles[victim].car);
            vehicles[victim].position = [0, 0, 0];
            vehicles[victim].speed = 0;
            vehicles[victim].last_attacker = -1;
            // A respawned car is a fresh record: no drift or
            // +60 shield flag, specials back to 2 held
            // (weaponBlockInit). The energy shield is the
            // separate +0x0E state: 40 frames (2 s at 20 fps)
            // of spawn shield (VANILLA_PLUS.md: carRestart,
            // +0xAA shield; CUSTOM_BATTLE.md spawn shield).
            vehicles[victim].drifting = false;
            vehicles[victim].shield = false;
            vehicles[victim].shield_frames = 40;
            vehicles[victim].ammo = [2, 0, 0, 0, 0, 0, 0, 0];
            vehicles[victim].special_timer = 0;
            // A respawned car starts on the ground, not falling:
            // without this a car that died falling would still
            // have falling set at height 0 and die again at once
            // on a rooftop level (fall_step: 0 < 80 while falling).
            vehicles[victim].falling = false;
            vehicles[victim].fall_speed = 0;
            vehicles[victim].sinking = false;
            vehicles[victim].died_by_level = false;
            vehicles[victim].bomb_out = false;
            vehicles[victim].bomb_pos = [0, 0, 0];
            vehicles[victim].mega_napalm = false;
        }
    }
}

// A death by the level itself: falling off the map or drowning
// (GAME_EVENTS.md 1.3 cases 3-4). Retail records killer -1 for
// these, so no car is credited a kill; the victim still loses a
// life and respawns exactly as in record_kill. The lib.rs death
// loop calls this when the victim's died_by_level flag is set
// instead of guessing a killer from last_attacker.
pub fn record_level_death(m: &mut Match, victim: usize, vehicles: &mut [Vehicle]) {
    if victim < MAX_CARS_IN_MATCH {
        m.deaths[victim] = m.deaths[victim] + 1;
        m.lives[victim] = m.lives[victim] - 1;
        if m.lives[victim] > 0 {
            vehicles[victim].alive = true;
            vehicles[victim].health = max_health(vehicles[victim].car);
            vehicles[victim].position = [0, 0, 0];
            vehicles[victim].speed = 0;
            vehicles[victim].last_attacker = -1;
            // A respawned car is a fresh record: no drift or
            // +60 shield flag, specials back to 2 held
            // (weaponBlockInit). The energy shield is the
            // separate +0x0E state: 40 frames (2 s at 20 fps)
            // of spawn shield (VANILLA_PLUS.md: carRestart,
            // +0xAA shield; CUSTOM_BATTLE.md spawn shield).
            vehicles[victim].drifting = false;
            vehicles[victim].shield = false;
            vehicles[victim].shield_frames = 40;
            vehicles[victim].ammo = [2, 0, 0, 0, 0, 0, 0, 0];
            vehicles[victim].special_timer = 0;
            vehicles[victim].falling = false;
            vehicles[victim].fall_speed = 0;
            vehicles[victim].sinking = false;
            vehicles[victim].died_by_level = false;
            vehicles[victim].bomb_out = false;
            vehicles[victim].bomb_pos = [0, 0, 0];
            vehicles[victim].mega_napalm = false;
        }
    }
}

pub fn match_step(m: &mut Match, vehicles: &[Vehicle], count: usize) {
    m.frame = m.frame + 1;
    if m.phase == MatchPhase::RoundStart {
        if m.frame >= 60 {
            m.phase = MatchPhase::Battle;
        }
        return;
    }
    if m.phase == MatchPhase::Battle {
        let alive = alive_count(vehicles, count);
        if alive <= 1 {
            m.phase = MatchPhase::RoundEnd;
            let mut i: usize = 0;
            while i < count && i < vehicles.len() {
                if vehicles[i].alive {
                    m.winner = i as i32;
                }
                i = i + 1;
            }
        }
        return;
    }
    if m.phase == MatchPhase::RoundEnd {
        if m.frame >= 120 {
            m.phase = MatchPhase::MatchEnd;
        }
        return;
    }
}

pub fn results(m: &Match, count: usize) -> [MatchResult; MAX_CARS_IN_MATCH] {
    let mut out = [MatchResult { car: 0, kills: 0, deaths: 0, lives_left: 0, winner: false }; MAX_CARS_IN_MATCH];
    let mut i: usize = 0;
    while i < MAX_CARS_IN_MATCH {
        out[i] = MatchResult { car: i, kills: m.kills[i], deaths: m.deaths[i], lives_left: m.lives[i], winner: m.winner == i as i32 };
        i = i + 1;
    }
    let _ = count;
    out
}


