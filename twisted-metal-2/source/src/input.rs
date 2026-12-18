// Keyboard (USB HID) and Dual Controller (Gamepad 0 & 1) input for Twisted Metal 2
// on GamePKG 0.4.x native services.
//
// Hotkeys:
//   ` (backtick, HID 0x35) -> toggle stats overlay
//   Alt + Enter            -> toggle fullscreen (Start suppressed while Alt held)
//   Alt + F4               -> clean immediate exit
//
// PS1 Digital Controller Mapping (Player 1 = Keyboard + Gamepad 0, Player 2 = Gamepad 1):
//   D-Pad     : Arrow keys / WASD / Gamepad D-Pad & Left Stick
//   Cross     : Z / Space / J / Gamepad A (bit 12)
//   Square    : X / K / Gamepad X (bit 14)
//   Triangle  : C / U / Gamepad Y (bit 15)
//   Circle    : V / I / Gamepad B (bit 13)
//   L1        : Q / [ / Gamepad LB (bit 8)
//   R1        : E / ] / Gamepad RB (bit 9)
//   L2        : Left Shift / Left Ctrl / Gamepad LT
//   R2        : Right Shift / Right Ctrl / F / Gamepad RT
//   Start     : Enter (without Alt) / Gamepad Start (bit 4)
//   Select    : Backspace / Tab / Gamepad Select (bit 5)

use crate::gamepkg;
use crate::psx::pad;

pub const HID_A: u32 = 0x04;
pub const HID_C: u32 = 0x06;
pub const HID_D: u32 = 0x07;
pub const HID_E: u32 = 0x08;
pub const HID_F: u32 = 0x09;
pub const HID_I: u32 = 0x0C;
pub const HID_J: u32 = 0x0D;
pub const HID_K: u32 = 0x0E;
pub const HID_Q: u32 = 0x14;
pub const HID_S: u32 = 0x16;
pub const HID_U: u32 = 0x18;
pub const HID_V: u32 = 0x19;
pub const HID_W: u32 = 0x1A;
pub const HID_X: u32 = 0x1B;
pub const HID_Z: u32 = 0x1D;

pub const HID_ENTER: u32 = 0x28;
pub const HID_BACKSPACE: u32 = 0x2A;
pub const HID_TAB: u32 = 0x2B;
pub const HID_SPACE: u32 = 0x2C;
pub const HID_LBRACKET: u32 = 0x2F;
pub const HID_RBRACKET: u32 = 0x30;
pub const HID_BACKQUOTE: u32 = 0x35;
pub const HID_F4: u32 = 0x3D;

pub const HID_RIGHT: u32 = 0x4F;
pub const HID_LEFT: u32 = 0x50;
pub const HID_DOWN: u32 = 0x51;
pub const HID_UP: u32 = 0x52;
pub const HID_KP_ENTER: u32 = 0x58;

pub const HID_LEFT_CTRL: u32 = 0xE0;
pub const HID_LEFT_SHIFT: u32 = 0xE1;
pub const HID_LEFT_ALT: u32 = 0xE2;
pub const HID_RIGHT_CTRL: u32 = 0xE4;
pub const HID_RIGHT_SHIFT: u32 = 0xE5;
pub const HID_RIGHT_ALT: u32 = 0xE6;

pub const STICK_DEAD_ZONE: i16 = 10500;
pub const TRIGGER_THRESHOLD: u16 = 8000;

pub struct InputState {
    pub keys: [bool; 512],
    pub left_alt: bool,
    pub right_alt: bool,
}

pub struct InputSample {
    pub pad1: u16,
    pub pad2: u16,
    pub toggle_stats: bool,
    pub toggle_fullscreen: bool,
    pub quit_now: bool,
}

impl InputState {
    pub const fn new() -> InputState {
        InputState {
            keys: [false; 512],
            left_alt: false,
            right_alt: false,
        }
    }

    pub fn alt_held(&self) -> bool {
        self.left_alt || self.right_alt
    }

    pub fn clear_all(&mut self) {
        let mut i = 0usize;
        while i < 512 {
            self.keys[i] = false;
            i += 1;
        }
        self.left_alt = false;
        self.right_alt = false;
    }

    pub fn sample(&mut self) -> InputSample {
        let mut want_stats = false;
        let mut want_fullscreen = false;
        let mut want_quit = false;

        if let Ok(events) = gamepkg::input_events() {
            let mut idx = 0usize;
            while idx < events.len() {
                let ev = events[idx];
                if ev.kind == 0 {
                    self.clear_all();
                } else if ev.kind == 1 || ev.kind == 2 {
                    let down = ev.kind == 1;
                    if ev.code == HID_LEFT_ALT {
                        self.left_alt = down;
                    } else if ev.code == HID_RIGHT_ALT {
                        self.right_alt = down;
                    }
                    if down {
                        if ev.code == HID_BACKQUOTE {
                            want_stats = true;
                        } else if ev.code == HID_F4 && self.alt_held() {
                            want_quit = true;
                        } else if (ev.code == HID_ENTER || ev.code == HID_KP_ENTER)
                            && self.alt_held()
                        {
                            want_fullscreen = true;
                        } else if (ev.code as usize) < 512 {
                            self.keys[ev.code as usize] = true;
                        }
                    } else if (ev.code as usize) < 512 {
                        self.keys[ev.code as usize] = false;
                    }
                }
                idx += 1;
            }
        }

        let mut pad1 = self.keyboard_psx_mask();
        let mut pad2 = 0u16;

        if let Ok(pad_a) = gamepkg::gamepad(0) {
            if pad_a.device != 0 {
                pad1 |= gamepad_psx_mask(&pad_a);
            }
        }
        if let Ok(pad_b) = gamepkg::gamepad(1) {
            if pad_b.device != 0 {
                pad2 |= gamepad_psx_mask(&pad_b);
            }
        }

        InputSample {
            pad1,
            pad2,
            toggle_stats: want_stats,
            toggle_fullscreen: want_fullscreen,
            quit_now: want_quit,
        }
    }

    pub fn keyboard_psx_mask(&self) -> u16 {
        let mut mask = 0u16;
        if self.keys[HID_UP as usize] || self.keys[HID_W as usize] {
            mask |= pad::BTN_UP;
        }
        if self.keys[HID_DOWN as usize] || self.keys[HID_S as usize] {
            mask |= pad::BTN_DOWN;
        }
        if self.keys[HID_LEFT as usize] || self.keys[HID_A as usize] {
            mask |= pad::BTN_LEFT;
        }
        if self.keys[HID_RIGHT as usize] || self.keys[HID_D as usize] {
            mask |= pad::BTN_RIGHT;
        }
        if self.keys[HID_Z as usize] || self.keys[HID_SPACE as usize] || self.keys[HID_J as usize] {
            mask |= pad::BTN_CROSS;
        }
        if self.keys[HID_X as usize] || self.keys[HID_K as usize] {
            mask |= pad::BTN_SQUARE;
        }
        if self.keys[HID_C as usize] || self.keys[HID_U as usize] {
            mask |= pad::BTN_TRIANGLE;
        }
        if self.keys[HID_V as usize] || self.keys[HID_I as usize] {
            mask |= pad::BTN_CIRCLE;
        }
        if self.keys[HID_Q as usize] || self.keys[HID_LBRACKET as usize] {
            mask |= pad::BTN_L1;
        }
        if self.keys[HID_E as usize] || self.keys[HID_RBRACKET as usize] {
            mask |= pad::BTN_R1;
        }
        if self.keys[HID_LEFT_SHIFT as usize] || self.keys[HID_LEFT_CTRL as usize] {
            mask |= pad::BTN_L2;
        }
        if self.keys[HID_RIGHT_SHIFT as usize]
            || self.keys[HID_RIGHT_CTRL as usize]
            || self.keys[HID_F as usize]
        {
            mask |= pad::BTN_R2;
        }
        if !self.alt_held()
            && (self.keys[HID_ENTER as usize] || self.keys[HID_KP_ENTER as usize])
        {
            mask |= pad::BTN_START;
        }
        if self.keys[HID_BACKSPACE as usize] || self.keys[HID_TAB as usize] {
            mask |= pad::BTN_SELECT;
        }
        mask
    }
}

pub fn gamepad_psx_mask(gp: &gamepkg::Gamepad) -> u16 {
    let mut mask = 0u16;
    let b = gp.buttons;
    if (b & 1) != 0 || gp.left_y > STICK_DEAD_ZONE {
        mask |= pad::BTN_UP;
    }
    if (b & 2) != 0 || gp.left_y < -STICK_DEAD_ZONE {
        mask |= pad::BTN_DOWN;
    }
    if (b & 4) != 0 || gp.left_x < -STICK_DEAD_ZONE {
        mask |= pad::BTN_LEFT;
    }
    if (b & 8) != 0 || gp.left_x > STICK_DEAD_ZONE {
        mask |= pad::BTN_RIGHT;
    }
    if (b & (1 << 4)) != 0 {
        mask |= pad::BTN_START;
    }
    if (b & (1 << 5)) != 0 {
        mask |= pad::BTN_SELECT;
    }
    if (b & (1 << 8)) != 0 {
        mask |= pad::BTN_L1;
    }
    if (b & (1 << 9)) != 0 {
        mask |= pad::BTN_R1;
    }
    if gp.left_trigger > TRIGGER_THRESHOLD {
        mask |= pad::BTN_L2;
    }
    if gp.right_trigger > TRIGGER_THRESHOLD {
        mask |= pad::BTN_R2;
    }
    if (b & (1 << 12)) != 0 {
        mask |= pad::BTN_CROSS;
    }
    if (b & (1 << 13)) != 0 {
        mask |= pad::BTN_CIRCLE;
    }
    if (b & (1 << 14)) != 0 {
        mask |= pad::BTN_SQUARE;
    }
    if (b & (1 << 15)) != 0 {
        mask |= pad::BTN_TRIANGLE;
    }
    mask
}
