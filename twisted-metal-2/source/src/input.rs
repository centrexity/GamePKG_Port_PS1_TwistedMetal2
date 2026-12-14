// Keyboard and controller input, mapped through the GamePKG input mask.
// One u32 per tick covers keyboard, controller and touch. No device
// is opened here. GamePKG maps D-pad and left stick to directions,
// face buttons by position, bumpers and triggers to L and R, and
// Start and Select by name. See vendor/GamePKG/docs/DEVELOPING_GAMES.md.

use crate::gamepkg;
use crate::tm2::combat;

// USB HID usage IDs for the special keys, VERIFIED against the
// GamePKG host input provider: src/port_host/physical_key.rs
// scancode() maps winit KeyCode::Backquote to 53 (0x35), Enter
// to 40 (0x28) and F4 to 61 (0x3D), and winit_input.rs emits
// those codes in op-40 input events. The guest-visible tick
// event kinds (tick2d.rs) are NOT the native op-40 kinds: the
// native kind 1 (pressed) / 2 (released) become tick kind 5
// (physical key-down) / 6 (physical key-up), with the same code.
// There is NO modifier field in any host InputEvent definition
// (native-services client.rs, tick2d.rs), so the guest can never
// see Alt held. Alt+Enter and Alt+F4 are host-owned: Alt+Enter
// makes the host itself toggle fullscreen (it returns
// WindowCommand::Fullscreen and also emits a kind-2/code-40
// event), Alt+F4 closes the game window at the OS/window level.
// The guest must NOT act on Enter/F4 events: acting on the
// kind-6 Enter event the host emits for Alt+Enter would toggle
// fullscreen a second time and cancel the host's toggle.
pub const HID_BACKTICK: u32 = 0x35;
pub const HID_ENTER: u32 = 0x28;
pub const HID_F4: u32 = 0x3d;

// Host tick input-event kinds for physical keys (tick2d.rs).
pub const KEY_PRESS: u32 = 5;
pub const KEY_RELEASE: u32 = 6;

// Button bits of the host's u32 tick input word. The host does
// NOT inject these constants for a native game_tick package
// (input_buttons.rs is only included by the wasm build path),
// so the port defines them itself from the host's own layout:
// tick2d.rs __gamepkg_tick_input builds this exact word from
// the keyboard and gamepad(0), and gamepad_mask below builds
// the same word for players 1-3. Low bits (0-7, 16-19) are the
// newly-pressed buttons this tick; the held bits sit 8 higher.
pub const LEFT: u32 = 1;
pub const RIGHT: u32 = 1 << 1;
pub const UP: u32 = 1 << 2;
pub const DOWN: u32 = 1 << 3;
pub const B: u32 = 1 << 4;
pub const Y: u32 = 1 << 5;
pub const START: u32 = 1 << 6;
pub const SELECT: u32 = 1 << 7;
pub const A: u32 = 1 << 16;
pub const X: u32 = 1 << 17;
pub const L: u32 = 1 << 18;
pub const R: u32 = 1 << 19;

pub const PRESSED_MASK: u32 = 0x000f00ff;
pub const HELD_MASK: u32 = 0x00f0ff00;

// Convert press bits to corresponding held bits; ignore
// undefined bits.
pub fn held_bits(buttons: u32) -> u32 {
    ((buttons & 0xff) << 8) | ((buttons & 0x000f0000) << 4)
}

// True on the tick when any selected button is first pressed.
pub fn pressed(input: u32, buttons: u32) -> bool {
    input & buttons & PRESSED_MASK != 0
}

// True while any selected button is held, regardless of input
// device.
pub fn held(input: u32, buttons: u32) -> bool {
    input & held_bits(buttons) != 0
}

// Convert one host gamepad (op 41, Gamepad) to the port's u32
// input word, base bits only (no edge/held synthesis; the
// caller adds those from the previous base, as the host does
// for pad 0 in tick2d.rs __gamepkg_tick_input). The mapping is
// copied from that function: D-pad bits 0-3 and left-stick
// dead-zone (+/-10500) drive directions, face buttons by
// position, START/SELECT by name, L/R from the bumpers.
pub fn gamepad_mask(pad: &gamepkg::Gamepad) -> u32 {
    let b = pad.buttons;
    let left = b & 4 != 0 || pad.left_x < -10500;
    let right = b & 8 != 0 || pad.left_x > 10500;
    let up = b & 1 != 0 || pad.left_y > 10500;
    let down = b & 2 != 0 || pad.left_y < -10500;
    let mut mask: u32 = 0;
    if left {
        mask = mask | LEFT;
    }
    if right {
        mask = mask | RIGHT;
    }
    if up {
        mask = mask | UP;
    }
    if down {
        mask = mask | DOWN;
    }
    mask = mask | ((b >> 9) & (16 | 32));
    mask = mask | ((b & 0x30) << 2);
    mask = mask | ((b & (1 << 12)) << 4);
    mask = mask | ((b & (1 << 15)) << 2);
    mask = mask | ((b & 0x300) << 10);
    mask
}

pub struct Pad {
    pub accelerate: bool,
    pub brake: bool,
    pub steer_left: bool,
    pub steer_right: bool,
    pub forward: bool,
    pub reverse: bool,
    pub tight_turn: bool,
    pub turbo: bool,
    pub machine_gun: bool,
    pub fire_weapon: bool,
    pub prev_weapon: bool,
    pub next_weapon: bool,
    pub start: bool,
    pub select: bool,
}

// Manual Clone / Copy impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for Pad {
    fn clone(&self) -> Self {
        Self { accelerate: self.accelerate.clone(), brake: self.brake.clone(), steer_left: self.steer_left.clone(), steer_right: self.steer_right.clone(), forward: self.forward.clone(), reverse: self.reverse.clone(), tight_turn: self.tight_turn.clone(), turbo: self.turbo.clone(), machine_gun: self.machine_gun.clone(), fire_weapon: self.fire_weapon.clone(), prev_weapon: self.prev_weapon.clone(), next_weapon: self.next_weapon.clone(), start: self.start.clone(), select: self.select.clone() }
    }
}

impl Copy for Pad {}


pub fn pad_from_input(input: u32) -> Pad {
    Pad {
        accelerate: held(input, UP),
        brake: held(input, DOWN),
        steer_left: held(input, LEFT),
        steer_right: held(input, RIGHT),
        forward: held(input, UP),
        reverse: held(input, DOWN),
        tight_turn: held(input, X),
        turbo: held(input, L),
        machine_gun: held(input, A),
        fire_weapon: pressed(input, B),
        prev_weapon: pressed(input, Y),
        next_weapon: pressed(input, X),
        start: pressed(input, START),
        select: pressed(input, SELECT),
    }
}

pub struct KeyAction {
    pub toggle_stats: bool,
}

// The only guest-owned special key is backtick (stats overlay).
// Press only: the host emits a press (kind 1) and a release
// (kind 2) for every key, and toggling on both would turn the
// overlay on and straight back off again. Enter and F4 are
// deliberately ignored here - the host owns Alt+Enter (fullscreen)
// and Alt+F4 (close window); see the HID note above.
pub fn key_action_for_event(event: &gamepkg::InputEvent) -> KeyAction {
    let mut out = KeyAction { toggle_stats: false };
    if event.kind == KEY_PRESS && event.code == HID_BACKTICK {
        out.toggle_stats = true;
    }
    out
}

// Split-screen pads: one input mask per player. Player 0 is the
// keyboard / first controller; players 1-3 are controllers 1-3.
// In a package the masks come from lib.rs read_pads (player 0's
// word is the host's tick input; players 1-3 are converted from
// gamepkg::gamepad(player), op 41, "Logical player index 0..3");
// in the dev shim gamepad() is Err, so the masks are 0.
pub fn pads_from_inputs(inputs: &[u32; 4]) -> [Pad; 4] {
    [
        pad_from_input(inputs[0]),
        pad_from_input(inputs[1]),
        pad_from_input(inputs[2]),
        pad_from_input(inputs[3]),
    ]
}

pub fn pad_for_player(player: usize, inputs: &[u32; 4]) -> Pad {
    let index = if player > 3 { 3 } else { player };
    pad_from_input(inputs[index])
}

// Scripted player-0 inputs (dev launcher only): on the
// listed loop frames player 0's pad is replaced by the
// scripted mask. Later ranges override earlier ones on
// overlap. Used to drive the menu and demo-drive a match
// in the dev launcher, where gamepad(0) is always 0.
pub fn apply_scripted(pads: [Pad; 4], script: &[(u64, u64, u32)], frame: u64) -> [Pad; 4] {
    apply_scripted_player(pads, script, 0, frame)
}

// As apply_scripted, but the scripted mask replaces the pad
// of the given player instead of player 0. Used by
// --splitdemo to drive players 1-3, whose controllers do
// not exist in the dev shim.
pub fn apply_scripted_player(pads: [Pad; 4], script: &[(u64, u64, u32)], player: usize, frame: u64) -> [Pad; 4] {
    let mut out = pads;
    let mut s: usize = 0;
    while s < script.len() {
        let (from, to, mask) = script[s];
        if frame >= from && frame <= to {
            out[player % 4] = pad_from_input(mask);
        }
        s = s + 1;
    }
    out
}

// Demo autopilot pad (dev launcher only): drives a human car
// toward a target, with the accelerator held and weapons
// fired when the target is in range. Steering is by heading:
// the desired heading is the octant of the target delta (the
// port's heading 0 is +z, 1024 is +x: dx = sin, dz = cos),
// and the car steers toward it. The first version steered on
// the x delta alone and drove cars off the arena (a 1500f
// splitdemo ended with one car at (-8909, 12501), 12000+
// units from its opponent, and no further damage after the
// first kill); heading steering homes in instead. This is
// the dev-shim stand-in for a real human in split-screen
// verification (--splitdemo): the host's gamepad(1..3) are 0
// in the shim, so without it players 1-3 park and a
// split-screen match can never complete. The pad itself goes
// through the real human path in lib.rs (pads -> vehicle_step,
// fire via pv.fire_weapon / pv.machine_gun), so the match loop,
// killer attribution and per-viewport rendering are all
// exercised. The host never sets this.
pub fn demo_drive_pad(own: [i32; 3], heading: i32, target: [i32; 3]) -> Pad {
    let dx = target[0] - own[0];
    let dz = target[2] - own[2];
    let d2 = dx as i64 * dx as i64 + dz as i64 * dz as i64;
    let mg = combat::weapon_stats(combat::WeaponKind::MachineGun).range as i64;
    let ms = combat::weapon_stats(combat::WeaponKind::Missiles).range as i64;
    // Desired heading, nearest octant: 0 = +z, 512 = +x+z,
    // 1024 = +x, 1536 = +x-z, 2048 = -z, 2560 = -x-z,
    // 3072 = -x, 3584 = -x+z.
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
    let steer_right = diff > 0 && diff < 2048;
    let steer_left = diff >= 2048;
    Pad {
        accelerate: true,
        brake: false,
        steer_left: steer_left,
        steer_right: steer_right,
        forward: true,
        reverse: false,
        tight_turn: false,
        turbo: false,
        machine_gun: d2 <= mg * mg,
        fire_weapon: d2 <= ms * ms,
        prev_weapon: false,
        next_weapon: false,
        start: false,
        select: false,
    }
}


