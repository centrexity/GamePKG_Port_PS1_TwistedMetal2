// Menus, in pure Rust: title, car select, arena select, results.
// State machine only; drawing is the GPU / GamePKG textured-v1
// path, fed by TIM plates from the user's disc (SHELLDB1/TITLE.TIM
// and SCREEN/*PLATE.TIM, 320x240 16bpp direct, verified on-disc).
// Navigation uses the same Pad as gameplay: up/down/left/right to
// move, fire/start to confirm, select to go back. Car and arena
// choices wrap around. No assets are in the repo; plate file names
// below are disc paths, read only through GamePKG ROM grants.
//
// Arena order is the tournament order (reference/OpenTM2
// docs/CUSTOM_TOURNAMENT.md: "its 8 arenas in order", and
// docs/CUSTOM_BATTLE.md start points): Los Angeles, Moscow,
// Paris, Amazonia, New York, Antarctica, Holland, Hong Kong.
// The .DA files are NOT arena data: they are CD-DA music tracks,
// one per audio track (reference/OpenTM2 src/runtime/cd_audio.c
// and src/music/music.c). ARENA_MUSIC_DA below is the music
// track for each arena, not a data file.

use crate::input::Pad;
use crate::tm2::game::Mode;
use crate::tm2::game::CAR_COUNT;
use crate::tm2::game::ARENA_COUNT;

pub const TITLE_FILE: &str = "SHELLDB1/TITLE.TIM";
pub const CARSEL_FILE: &str = "SHELLDB1/CARSEL.TIM";
pub const LEVELSEL_FILE: &str = "SHELLDB1/LEVELSEL.TIM";
pub const PLATE_WIDTH: u32 = 320;
pub const PLATE_HEIGHT: u32 = 240;
pub const PLATE_BPP: u32 = 16;

// Arena index -> music .DA file on the disc (music.c slots).
pub const ARENA_MUSIC_DA: [&str; 8] = [
    "FRWYSUB.DA",
    "DISH.DA",
    "PARIS.DA",
    "LAVA.DA",
    "RFNEW.DA",
    "GLACIER.DA",
    "DNMSWP.DA",
    "HONG.DA",
];

// Backwards-compatible name: this returns the arena's music .DA,
// not an arena data file. Arena data is DMD/TMS + TERRAIN.
pub const ARENA_DA_FILES: [&str; 8] = ARENA_MUSIC_DA;

pub struct Menu {
    pub screen: Mode,
    pub car: usize,
    pub arena: usize,
    pub players: usize,
    pub confirmed: bool,
}

pub fn new_menu() -> Menu {
    Menu { screen: Mode::Title, car: 0, arena: 0, players: 1, confirmed: false }
}

pub fn arena_da_file(arena: usize) -> &'static str {
    if arena < ARENA_COUNT {
        ARENA_MUSIC_DA[arena]
    } else {
        ARENA_MUSIC_DA[0]
    }
}

pub fn arena_music_da(arena: usize) -> &'static str {
    arena_da_file(arena)
}

// One navigation step. Returns true when the screen changed.
pub fn navigate(menu: &mut Menu, pad: &Pad) -> bool {
    if menu.screen == Mode::Title {
        if pad.start || pad.fire_weapon {
            menu.screen = Mode::CarSelect;
            menu.confirmed = false;
            return true;
        }
        return false;
    }
    if menu.screen == Mode::CarSelect {
        if pad.steer_left || pad.reverse {
            menu.car = if menu.car == 0 { CAR_COUNT - 1 } else { menu.car - 1 };
            return true;
        }
        if pad.steer_right || pad.forward {
            menu.car = (menu.car + 1) % CAR_COUNT;
            return true;
        }
        if pad.select {
            menu.screen = Mode::Title;
            return true;
        }
        if pad.start || pad.fire_weapon {
            menu.screen = Mode::ArenaSelect;
            menu.confirmed = false;
            return true;
        }
        return false;
    }
    if menu.screen == Mode::ArenaSelect {
        if pad.steer_left || pad.reverse {
            menu.arena = if menu.arena == 0 { ARENA_COUNT - 1 } else { menu.arena - 1 };
            return true;
        }
        if pad.steer_right || pad.forward {
            menu.arena = (menu.arena + 1) % ARENA_COUNT;
            return true;
        }
        if pad.select {
            menu.screen = Mode::CarSelect;
            return true;
        }
        if pad.start || pad.fire_weapon {
            menu.screen = Mode::Battle;
            menu.confirmed = true;
            return true;
        }
        return false;
    }
    if menu.screen == Mode::Results {
        if pad.start || pad.fire_weapon {
            menu.screen = Mode::Title;
            menu.confirmed = false;
            return true;
        }
        return false;
    }
    false
}


