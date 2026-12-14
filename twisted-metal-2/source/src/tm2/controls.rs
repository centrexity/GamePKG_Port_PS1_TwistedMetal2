// Button bindings, in pure Rust. From reference/OpenTM2
// src/controls/bindings.c and bindings.h (read as reference,
// not copied): 12 rebindable driving actions, the game's four
// layouts (Standard, Run 'N Gun, Control Freak, Deadly Force),
// per-player custom buttons, extras, and the 9 energy attacks.
//
// Action 8, fire weapon (code 0x1F), is the special weapon
// (bindings.c: "the special weapon (L2 in Standard)"); the
// match loop fires try_fire_special on it when a charge is
// held, else the pickup weapon (see lib.rs).
// Button numbers are the game's 1..25: 1 SELECT, 2 START, 3 L1,
// 4 L2, 5 UP, 6 DOWN, 7 LEFT, 8 RIGHT, 9 R1, 10 R2,
// 11 TRIANGLE, 12 CROSS, 13 SQUARE, 14 CIRCLE, 15 L3, 16 R3,
// 17-20 right stick, 21-24 left stick, 25 TOUCHPAD.
// The port's input.rs maps the GamePKG mask to Pad fields; this
// module maps actions to the game's buttons for the Controls
// page and for remapping. The two meet at bind_action_code.

pub const ACTION_COUNT: usize = 12;
pub const BUTTON_COUNT: usize = 25;
pub const LAYOUT_COUNT: usize = 4;
pub const BIND_NONE: u8 = 0xFF;
pub const ENERGY_COUNT: usize = 9;
pub const EXTRA_COUNT: usize = 6;

pub const ACTION_NAMES: [&str; ACTION_COUNT] = [
    "Accelerate", "Brake", "Steer left", "Steer right", "Forward", "Reverse",
    "Tight turn", "Turbo", "Fire weapon", "Machine gun", "Previous weapon", "Next weapon",
];

// The game's action numbers (0x18 accelerate, ...).
pub const ACTION_CODES: [u8; ACTION_COUNT] = [0x18, 0x19, 0x17, 0x16, 0x1A, 0x1B, 0x1C, 0x1D, 0x1F, 0x1E, 0x21, 0x20];

// Button per action in each layout: Standard, Run 'N Gun,
// Control Freak, Deadly Force (bindings.c actions table).
pub const LAYOUT_BUTTONS: [[u8; LAYOUT_COUNT]; ACTION_COUNT] = [
    [13, 10, 12, 12],
    [14, 9, 10, 10],
    [7, 7, 7, 7],
    [8, 8, 8, 8],
    [5, 5, 5, 5],
    [6, 6, 6, 6],
    [12, 4, 4, 4],
    [11, 3, 11, 11],
    [4, 12, 14, 13],
    [10, 13, 13, 14],
    [3, 14, 3, 3],
    [9, 11, 9, 9],
];

pub const LAYOUT_NAMES: [&str; LAYOUT_COUNT] = ["standard", "run_n_gun", "control_freak", "deadly_force"];

pub const BUTTON_NAMES_PS: [&str; BUTTON_COUNT + 1] = [
    "-", "SELECT", "START", "L1", "L2", "UP", "DOWN", "LEFT", "RIGHT",
    "R1", "R2", "TRIANGLE", "CROSS", "SQUARE", "CIRCLE", "L3", "R3", "RS UP", "RS DOWN", "RS LEFT", "RS RIGHT",
    "LS UP", "LS DOWN", "LS LEFT", "LS RIGHT", "TOUCHPAD",
];

pub const BUTTON_NAMES_XBOX: [&str; BUTTON_COUNT + 1] = [
    "-", "VIEW", "MENU", "LB", "LT", "UP", "DOWN", "LEFT", "RIGHT",
    "RB", "RT", "Y", "A", "X", "B", "LS", "RS", "RS UP", "RS DOWN", "RS LEFT", "RS RIGHT",
    "LS UP", "LS DOWN", "LS LEFT", "LS RIGHT", "SHARE",
];

pub fn layout_button(layout: usize, action: usize) -> u8 {
    if layout >= LAYOUT_COUNT || action >= ACTION_COUNT {
        return 0;
    }
    LAYOUT_BUTTONS[action][layout]
}

pub fn bind_action_code(action: usize) -> u8 {
    if action < ACTION_COUNT {
        ACTION_CODES[action]
    } else {
        0
    }
}

pub fn button_name(button: usize, xbox: bool) -> &'static str {
    if button > BUTTON_COUNT {
        return "-";
    }
    if xbox {
        BUTTON_NAMES_XBOX[button]
    } else {
        BUTTON_NAMES_PS[button]
    }
}

// One player's bindings: layout + their own choices on top.
// chosen[action] is 0 for the layout's button, BIND_NONE for
// no button, else the player's button.
pub struct Bindings {
    pub layout: usize,
    pub chosen: [u8; ACTION_COUNT],
    pub alt: [u8; ACTION_COUNT],
}

// Manual Clone / Copy impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for Bindings {
    fn clone(&self) -> Self {
        Self { layout: self.layout.clone(), chosen: self.chosen.clone(), alt: self.alt.clone() }
    }
}

impl Copy for Bindings {}


pub fn new_bindings(layout: usize) -> Bindings {
    Bindings { layout: if layout < LAYOUT_COUNT { layout } else { 0 }, chosen: [0; ACTION_COUNT], alt: [0; ACTION_COUNT] }
}

pub fn bind_button(b: &Bindings, action: usize) -> u8 {
    if action >= ACTION_COUNT {
        return 0;
    }
    if b.chosen[action] == BIND_NONE {
        return 0;
    }
    if b.chosen[action] != 0 {
        return b.chosen[action];
    }
    layout_button(b.layout, action)
}

// Set a player's button for an action (0: back to the layout's).
// One button, one action: another action holding this button is
// cleared (the original swaps the buttons; this port clears,
// documented as a simplification).
pub fn bind_set(b: &mut Bindings, action: usize, button: u8) {
    if action >= ACTION_COUNT {
        return;
    }
    if button != 0 && button != BIND_NONE {
        let mut a: usize = 0;
        while a < ACTION_COUNT {
            if a != action && bind_button(b, a) == button {
                b.chosen[a] = BIND_NONE;
            }
            a = a + 1;
        }
    }
    if button == layout_button(b.layout, action) {
        b.chosen[action] = 0;
    } else {
        b.chosen[action] = button;
    }
}

pub fn bind_clear(b: &mut Bindings, action: usize) {
    if action < ACTION_COUNT {
        b.chosen[action] = BIND_NONE;
    }
}

pub fn bind_reset(b: &mut Bindings) {
    b.chosen = [0; ACTION_COUNT];
    b.alt = [0; ACTION_COUNT];
}

pub fn bind_is_custom(b: &Bindings) -> bool {
    let mut a: usize = 0;
    while a < ACTION_COUNT {
        if b.chosen[a] != 0 {
            return true;
        }
        a = a + 1;
    }
    false
}

// The left stick's directions used as action buttons (bit d for
// LS direction d): in a battle those stop being the D-pad's.
pub fn bind_lstick_mask(b: &Bindings) -> u32 {
    let mut m: u32 = 0;
    let mut a: usize = 0;
    while a < ACTION_COUNT {
        let btn = bind_button(b, a);
        if btn >= 21 && btn <= 24 {
            m = m | (1 << (btn - 21));
        }
        a = a + 1;
    }
    m
}

// Extra controls: next/previous song, push to talk, scoreboard,
// quit game, in-game chat. Scoreboard defaults to the touchpad;
// the songs and talking have no button by default.
pub const EXTRA_NAMES: [&str; EXTRA_COUNT] = ["Next song", "Previous song", "Push to talk", "Scoreboard", "Quit game", "In-game chat"];
pub const EXTRA_DEFAULT_BUTTONS: [u8; EXTRA_COUNT] = [0, 0, 0, 25, 0, 0];
// SDL scancodes (USB HID usage IDs): PageDown 78, PageUp 75,
// V 25, Tab 43, Escape 41, T 23.
pub const EXTRA_DEFAULT_KEYS: [u32; EXTRA_COUNT] = [78, 75, 25, 43, 41, 23];

// Energy attacks: Freeze, Rear fire, Mines, Shield,
// Invisibility, Jump, Napalm, Minion's volley, Rear freeze.
// None by default; with Easy Energy Attacks on, the first four
// are the D-pad directions (Up freeze, Down rear fire, Left
// mines, Right shield).
pub const ENERGY_NAMES: [&str; ENERGY_COUNT] = ["Freeze", "Rear fire", "Mines", "Shield", "Invisibility", "Jump", "Napalm", "Minion's volley", "Rear freeze"];

pub fn energy_button(button: u8, index: usize, easy: bool) -> u8 {
    if index >= ENERGY_COUNT {
        return 0;
    }
    if button == 0 && index < 4 && easy {
        return (5 + index) as u8;
    }
    button
}


