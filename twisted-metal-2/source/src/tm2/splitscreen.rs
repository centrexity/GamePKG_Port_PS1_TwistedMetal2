use core::fmt;

// Split-screen, in pure Rust. Up to 4 players, up to 16 cars in a
// match. Each player gets a pad (keyboard or controller, via the
// GamePKG input mask) and a viewport inside the 320x240 internal
// render. 1 player: full screen. 2 players: top/bottom halves.
// 3-4 players: four quadrants. Viewports are integer rectangles;
// the host scales each viewport from the internal render to the
// resizeable window. No host calls here; pads are supplied by the
// caller from gamepkg::gamepad(player) / input_events.

pub const MAX_PLAYERS: usize = 4;

pub enum Layout {
    Full,
    Horizontal2,
    Quad4,
}

// Manual Clone / Copy / PartialEq / Debug impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for Layout {
    fn clone(&self) -> Self {
        match self {
            Self::Full => Self::Full,
            Self::Horizontal2 => Self::Horizontal2,
            Self::Quad4 => Self::Quad4,
        }
    }
}

impl Copy for Layout {}

impl PartialEq for Layout {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Full, Self::Full) => true,
            (Self::Horizontal2, Self::Horizontal2) => true,
            (Self::Quad4, Self::Quad4) => true,
            _ => false,
        }
    }
}

impl fmt::Debug for Layout {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Full => f.write_str("Full"),
            Self::Horizontal2 => f.write_str("Horizontal2"),
            Self::Quad4 => f.write_str("Quad4"),
        }
    }
}


pub fn layout_for_players(players: usize) -> Layout {
    if players <= 1 {
        Layout::Full
    } else if players == 2 {
        Layout::Horizontal2
    } else {
        Layout::Quad4
    }
}

// Viewport as [x, y, width, height] inside a width x height render.
pub fn viewport(layout: Layout, player: usize, width: u32, height: u32) -> [u32; 4] {
    if layout == Layout::Full {
        return [0, 0, width, height];
    }
    if layout == Layout::Horizontal2 {
        let half = height / 2;
        if player == 0 {
            return [0, 0, width, half];
        }
        return [0, half, width, height - half];
    }
    let half_w = width / 2;
    let half_h = height / 2;
    if player == 0 {
        [0, 0, half_w, half_h]
    } else if player == 1 {
        [half_w, 0, width - half_w, half_h]
    } else if player == 2 {
        [0, half_h, half_w, height - half_h]
    } else {
        [half_w, half_h, width - half_w, height - half_h]
    }
}

pub fn player_count(players: usize) -> usize {
    if players == 0 {
        1
    } else if players > MAX_PLAYERS {
        MAX_PLAYERS
    } else {
        players
    }
}

// Each split-screen player owns one pad index. Player 0 is the
// keyboard / first controller; players 1-3 are controllers 1-3.
// In a GamePKG package these come from gamepkg::gamepad(player).
pub fn pad_index(player: usize) -> usize {
    if player > MAX_PLAYERS - 1 {
        MAX_PLAYERS - 1
    } else {
        player
    }
}


