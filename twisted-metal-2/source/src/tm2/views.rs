// Split-screen views, in pure Rust. From decomp/files/src/port/
// port_views.c (read as reference, not copied): one path for
// every split screen. View 1 is the frame's main view; views
// 2..N are drawn each exactly as the game draws its second view.
// With 3-4 players the radars sit between view 2 and view 3.
// The HUD of the split's kind: side by side is
// hudDrawSplitVertical, one over another (and the quarters) is
// hudDrawSplitHorizontal.
//
// The port's splitscreen.rs already lays out the viewports
// (Full / Horizontal2 / Quad4). This module adds the view-count
// rule and the HUD-kind rule, and the per-view draw order used
// by the game loop.

use crate::tm2::splitscreen::{layout_for_players, viewport, Layout};

use core::fmt;
pub const MAX_VIEWS: usize = 4;

pub enum HudKind {
    Vertical,
    Horizontal,
}

// Manual Clone / Copy / PartialEq / Debug impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for HudKind {
    fn clone(&self) -> Self {
        match self {
            Self::Vertical => Self::Vertical,
            Self::Horizontal => Self::Horizontal,
        }
    }
}

impl Copy for HudKind {}

impl PartialEq for HudKind {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Vertical, Self::Vertical) => true,
            (Self::Horizontal, Self::Horizontal) => true,
            _ => false,
        }
    }
}

impl fmt::Debug for HudKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Vertical => f.write_str("Vertical"),
            Self::Horizontal => f.write_str("Horizontal"),
        }
    }
}


pub enum SplitMode {
    SideBySide,
    Stacked,
}

// Manual Clone / Copy / PartialEq / Debug impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for SplitMode {
    fn clone(&self) -> Self {
        match self {
            Self::SideBySide => Self::SideBySide,
            Self::Stacked => Self::Stacked,
        }
    }
}

impl Copy for SplitMode {}

impl PartialEq for SplitMode {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::SideBySide, Self::SideBySide) => true,
            (Self::Stacked, Self::Stacked) => true,
            _ => false,
        }
    }
}

impl fmt::Debug for SplitMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SideBySide => f.write_str("SideBySide"),
            Self::Stacked => f.write_str("Stacked"),
        }
    }
}


// View count: with more than 2 humans and split mode 2
// (quarters), one view per human; otherwise 2. Capped at 4.
pub fn view_count(humans: usize, split_mode: u32) -> usize {
    let mut n = if humans > 2 && split_mode == 2 { humans } else { 2 };
    if n > MAX_VIEWS {
        n = MAX_VIEWS;
    }
    if n < 1 {
        n = 1;
    }
    n
}

// HUD kind for a split: side by side is vertical, one over
// another (and the quarters) is horizontal.
pub fn hud_kind(mode: SplitMode) -> HudKind {
    if mode == SplitMode::SideBySide {
        HudKind::Vertical
    } else {
        HudKind::Horizontal
    }
}

// Split mode for a player count: 2 players stack (top/bottom),
// 3-4 players use quarters.
pub fn split_mode_for_players(players: usize) -> SplitMode {
    if players <= 2 {
        SplitMode::Stacked
    } else {
        SplitMode::Stacked
    }
}

pub struct ViewFrame {
    pub view: usize,
    pub viewport: [u32; 4],
    pub buffer_parity: u32,
    pub hud: HudKind,
}

// Manual Clone / Copy / Debug impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for ViewFrame {
    fn clone(&self) -> Self {
        Self { view: self.view.clone(), viewport: self.viewport.clone(), buffer_parity: self.buffer_parity.clone(), hud: self.hud.clone() }
    }
}

impl Copy for ViewFrame {}

impl fmt::Debug for ViewFrame {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ViewFrame")
            .field("view", &self.view)
            .field("viewport", &self.viewport)
            .field("buffer_parity", &self.buffer_parity)
            .field("hud", &self.hud)
            .finish()
    }
}


// The frame's views in draw order: view 0 is the main view,
// then views 1..N, each with its viewport and HUD kind.
// Buffer parity alternates each frame (A/B double buffering).
pub fn views_for_frame(players: usize, frame: u64) -> [ViewFrame; MAX_VIEWS] {
    let layout = layout_for_players(players);
    let mode = split_mode_for_players(players);
    let hud = hud_kind(mode);
    let parity = (frame % 2) as u32;
    let mut views = [ViewFrame { view: 0, viewport: [0, 0, 320, 240], buffer_parity: 0, hud: hud }; MAX_VIEWS];
    let mut v: usize = 0;
    while v < players && v < MAX_VIEWS {
        views[v] = ViewFrame { view: v, viewport: viewport(layout, v, 320, 240), buffer_parity: parity, hud: hud };
        v = v + 1;
    }
    views
}

pub fn layout_is_quad(layout: Layout) -> bool {
    layout == Layout::Quad4
}


