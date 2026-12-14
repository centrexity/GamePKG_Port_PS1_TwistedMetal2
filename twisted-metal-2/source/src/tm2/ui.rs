use core::fmt;

// UI text, fonts and HUD, in pure Rust. From reference/OpenTM2
// src/ui/gamefont.h, draw.h and docs (read as reference, not
// copied): the game's in-battle fonts come from UAFONT1.TIM and
// its glyph tables (ui/gamefont.bmp and .txt in the OpenTM2
// tree). gfont_width measures text in game pixels; gfont_draw
// draws it with its left at x and its baseline at y, tinted as
// color / 128.
//
// The UAFONT1 glyph tables ARE on the disc: they live in the
// EXE (SCUS_943.06), 77 glyphs x 6 bytes each (u, v, w, h,
// yoff i16) at 0x8016297C (fonts 0, 1 and 5), 0x80162B4C
// (font 6) and 0x80162D58 (font 2), per reference/OpenTM2
// src/assets/uibuild.c game_font(). The EXE loads at
// 0x800CDC54 with an 0x800-byte header, so a table's file
// offset is addr - 0x800CDC54 + 0x800. Spacing per font
// (uibuild FONTS): font 0 -1, font 1 -1, font 5 7, font 6 -1,
// font 2 0; font 2 is the shell font, whose sheet starts at
// v = UAFONT1.TIM's height. load_font_tables decodes them;
// gfont_width_table measures with the real widths; draw_text
// plots the glyphs from a decoded UAFONT1 sheet (tim_rgba
// pixels, colour 0 transparent), tinted texel * colour / 128
// as the game's fontPrint does. The fallback Font (8 px
// monospace) stays for callers with no EXE bytes. The HUD
// element rectangles are the port's own 320x240 layout,
// documented as such until the retail HUD is measured from a
// frame capture. The HUD structure (which elements, what
// values, split-screen placement) follows the game's
// hudDrawSplitVertical / hudDrawSplitHorizontal split from
// decomp port_views.c.

pub const SCREEN_W: i32 = 320;
pub const SCREEN_H: i32 = 240;
pub const FONT_DEFAULT_ADVANCE: i32 = 8;
pub const FONT_HEIGHT: i32 = 12;

pub struct Font {
    pub advance: [i32; 96],
    pub height: i32,
}

// Manual Clone / Copy / Debug impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for Font {
    fn clone(&self) -> Self {
        Self { advance: self.advance.clone(), height: self.height.clone() }
    }
}

impl Copy for Font {}

impl fmt::Debug for Font {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Font")
            .field("advance", &self.advance)
            .field("height", &self.height)
            .finish()
    }
}


pub fn new_font() -> Font {
    let mut advance = [FONT_DEFAULT_ADVANCE; 96];
    // Narrow glyphs in the game's font are slimmer; these are
    // the port's fallback widths, not measured glyph data.
    let narrow = [b' ', b'.', b',', b'!', b':', b';', b'\'', b'i', b'l', b'|'];
    let mut n: usize = 0;
    while n < narrow.len() {
        let idx = (narrow[n] as usize).saturating_sub(32);
        if idx < 96 {
            advance[idx] = 4;
        }
        n = n + 1;
    }
    Font { advance: advance, height: FONT_HEIGHT }
}

// Width of text in game pixels, as fontStringWidth.
pub fn text_width(font: &Font, text: &[u8]) -> i32 {
    let mut w: i32 = 0;
    let mut i: usize = 0;
    while i < text.len() {
        let c = text[i] as usize;
        if c >= 32 && c < 128 {
            w = w + font.advance[c - 32];
        }
        i = i + 1;
    }
    w
}

pub const FONT_GLYPHS: usize = 77;
pub const EXE_BASE: u32 = 0x800CDC54;
pub const EXE_HEADER: usize = 0x800;

pub struct Glyph {
    pub u: u8,
    pub v: u8,
    pub w: u8,
    pub h: u8,
    pub yoff: i16,
}

// Manual Clone / Copy / Debug / PartialEq impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for Glyph {
    fn clone(&self) -> Self {
        Self { u: self.u.clone(), v: self.v.clone(), w: self.w.clone(), h: self.h.clone(), yoff: self.yoff.clone() }
    }
}

impl Copy for Glyph {}

impl PartialEq for Glyph {
    fn eq(&self, other: &Self) -> bool {
        self.u == other.u && self.v == other.v && self.w == other.w && self.h == other.h && self.yoff == other.yoff
    }
}

impl fmt::Debug for Glyph {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Glyph")
            .field("u", &self.u)
            .field("v", &self.v)
            .field("w", &self.w)
            .field("h", &self.h)
            .field("yoff", &self.yoff)
            .finish()
    }
}


pub struct FontTable {
    pub spacing: i32,
    pub shell: bool,
    pub glyphs: [Glyph; FONT_GLYPHS],
}

// Manual Clone / Copy / Debug impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for FontTable {
    fn clone(&self) -> Self {
        Self { spacing: self.spacing.clone(), shell: self.shell.clone(), glyphs: self.glyphs.clone() }
    }
}

impl Copy for FontTable {}

impl fmt::Debug for FontTable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FontTable")
            .field("spacing", &self.spacing)
            .field("shell", &self.shell)
            .field("glyphs", &self.glyphs)
            .finish()
    }
}


pub struct FontTables {
    pub fonts: [Option<FontTable>; 7],
    // v offset of the shell font's sheet (UAFONT1 height),
    // set by the caller once the sheet TIM is parsed.
    pub shell_v: i32,
}

// Manual Clone / Debug impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for FontTables {
    fn clone(&self) -> Self {
        Self { fonts: self.fonts.clone(), shell_v: self.shell_v.clone() }
    }
}

impl fmt::Debug for FontTables {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FontTables")
            .field("fonts", &self.fonts)
            .field("shell_v", &self.shell_v)
            .finish()
    }
}


// (font index, EXE table address, spacing, shell font)
const FONT_TABLE_DEFS: [(usize, u32, i32, bool); 5] = [
    (0, 0x8016297C, -1, false),
    (1, 0x8016297C, -1, false),
    (5, 0x8016297C, 7, false),
    (6, 0x80162B4C, -1, false),
    (2, 0x80162D58, 0, true),
];

fn empty_glyph() -> Glyph {
    Glyph { u: 0, v: 0, w: 0, h: 0, yoff: 0 }
}

pub fn load_font_tables(exe: &[u8]) -> Option<FontTables> {
    let mut fonts: [Option<FontTable>; 7] = [None, None, None, None, None, None, None];
    let mut d: usize = 0;
    while d < FONT_TABLE_DEFS.len() {
        let (idx, addr, spacing, shell) = FONT_TABLE_DEFS[d];
        let off = (addr - EXE_BASE) as usize + EXE_HEADER;
        if off + FONT_GLYPHS * 6 > exe.len() {
            return None;
        }
        let mut glyphs = [empty_glyph(); FONT_GLYPHS];
        let mut g: usize = 0;
        while g < FONT_GLYPHS {
            let e = off + g * 6;
            let yoff = (exe[e + 4] as i16) | ((exe[e + 5] as i16) << 8);
            glyphs[g] = Glyph { u: exe[e], v: exe[e + 1], w: exe[e + 2], h: exe[e + 3], yoff: yoff };
            g = g + 1;
        }
        fonts[idx] = Some(FontTable { spacing: spacing, shell: shell, glyphs: glyphs });
        d = d + 1;
    }
    Some(FontTables { fonts: fonts, shell_v: 0 })
}

// Character -> glyph index, as gamefont.c glyph_of: '.' ';',
// '!' '\\', ',' '^', '\'' '`', '*' '{', '(' '[', ')' ']';
// codes '0'..'|' are glyphs 0..76, everything else glyph 47.
pub fn glyph_of(c: u8) -> usize {
    let mut ch = c;
    if ch == b'.' {
        ch = 0x3b;
    } else if ch == b'!' {
        ch = 0x5c;
    } else if ch == b',' {
        ch = 0x5e;
    } else if ch == b'\'' {
        ch = 0x60;
    } else if ch == b'*' {
        ch = 0x7b;
    } else if ch == b'(' {
        ch = b'[';
    } else if ch == b')' {
        ch = b']';
    }
    if ch >= 48 && ch < 125 {
        (ch - 48) as usize
    } else {
        47
    }
}

// Width of text in game pixels with the real glyph table:
// each glyph's width plus the font's spacing; a space is
// glyph 47's width.
pub fn gfont_width_table(tables: &FontTables, font: usize, text: &[u8]) -> i32 {
    if font >= tables.fonts.len() {
        return 0;
    }
    let ft = match tables.fonts[font] {
        Some(f) => f,
        None => return 0,
    };
    let mut w: i32 = 0;
    let mut i: usize = 0;
    while i < text.len() {
        let g = if text[i] == b' ' { 47 } else { glyph_of(text[i]) };
        w = w + ft.glyphs[g].w as i32 + ft.spacing;
        i = i + 1;
    }
    w
}

// The decoded in-battle font: glyph tables from the EXE plus
// the UAFONT1 sheet pixels (tim_rgba, 0xRRGGBBAA, colour 0
// transparent). Loaded once per session from the disc (dev)
// or the ROM grant (package); when it is missing the HUD
// draws bars and radar only, no text.
pub struct UiAssets {
    pub tables: FontTables,
    pub sheet: Vec<u32>,
    pub sheet_w: u32,
}

// Manual Clone / Debug impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for UiAssets {
    fn clone(&self) -> Self {
        Self { tables: self.tables.clone(), sheet: self.sheet.clone(), sheet_w: self.sheet_w.clone() }
    }
}

impl fmt::Debug for UiAssets {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UiAssets")
            .field("tables", &self.tables)
            .field("sheet", &self.sheet)
            .field("sheet_w", &self.sheet_w)
            .finish()
    }
}


pub fn load_ui_assets(exe: &[u8], tim_bytes: &[u8]) -> Option<UiAssets> {
    let mut tables = match load_font_tables(exe) {
        Some(t) => t,
        None => return None,
    };
    let tim = match crate::tm2::assets::parse_tim(tim_bytes, 0) {
        Some(t) => t,
        None => return None,
    };
    let total = (tim.width * tim.height) as usize;
    let mut sheet: Vec<u32> = Vec::new();
    let mut i: usize = 0;
    while i < total {
        sheet.push(0);
        i = i + 1;
    }
    crate::tm2::assets::tim_rgba(&tim, tim_bytes, &mut sheet);
    tables.shell_v = tim.height as i32;
    Some(UiAssets { tables: tables, sheet: sheet, sheet_w: tim.width })
}

// Format a small unsigned integer as decimal ASCII into out,
// returning the byte count. No allocation, no format! macro.
pub fn format_u32(mut value: u32, out: &mut [u8; 12]) -> usize {
    let mut tmp = [0u8; 12];
    let mut n: usize = 0;
    if value == 0 {
        tmp[0] = b'0';
        n = 1;
    } else {
        while value > 0 {
            tmp[n] = b'0' + (value % 10) as u8;
            value = value / 10;
            n = n + 1;
        }
    }
    let mut i: usize = 0;
    while i < n {
        out[i] = tmp[n - 1 - i];
        i = i + 1;
    }
    n
}

// Format seconds as "M:SS" into out, returning the byte count.
pub fn format_time(seconds: u32, out: &mut [u8; 8]) -> usize {
    let mins = seconds / 60;
    let secs = seconds % 60;
    let mut mbuf = [0u8; 12];
    let n = format_u32(mins, &mut mbuf);
    let mut i: usize = 0;
    while i < n {
        out[i] = mbuf[i];
        i = i + 1;
    }
    out[n] = b':';
    out[n + 1] = b'0' + (secs / 10) as u8;
    out[n + 2] = b'0' + (secs % 10) as u8;
    n + 3
}

// Draw text into the GPU's VRAM with the real glyph table
// and a decoded UAFONT1 sheet (tim_rgba pixels, 0xRRGGBBAA,
// width sheet_w; colour 0 is transparent). Each glyph is
// placed with its bottom at the cursor's y plus its y offset
// (gamefont.c), tinted texel * colour / 128. Returns the
// number of pixels plotted.
pub fn draw_text(gpu: &mut crate::tm2::gpu::Gpu, tables: &FontTables, sheet: &[u32], sheet_w: u32, font: usize, text: &[u8], x: i32, y: i32, colour: [u8; 3]) -> usize {
    if font >= tables.fonts.len() {
        return 0;
    }
    let ft = match tables.fonts[font] {
        Some(f) => f,
        None => return 0,
    };
    let v_base = if ft.shell { tables.shell_v } else { 0 };
    let mut cx = x;
    let mut plotted: usize = 0;
    let mut i: usize = 0;
    while i < text.len() {
        let g = if text[i] == b' ' { 47 } else { glyph_of(text[i]) };
        let gl = ft.glyphs[g];
        if text[i] != b' ' && gl.w > 0 && gl.h > 0 {
            let top = y + (gl.yoff as i32 - gl.h as i32);
            let mut dy: i32 = 0;
            while dy < gl.h as i32 {
                let mut dx: i32 = 0;
                while dx < gl.w as i32 {
                    let su = (gl.u as i32 + dx) as u32;
                    let sv = (gl.v as i32 + v_base + dy) as u32;
                    let si = (sv * sheet_w + su) as usize;
                    if si < sheet.len() {
                        let px = sheet[si];
                        if px & 0xff != 0 {
                            let r = (((px >> 24) & 0xff) as u32 * colour[0] as u32 / 128) as u8;
                            let gg = (((px >> 16) & 0xff) as u32 * colour[1] as u32 / 128) as u8;
                            let b = (((px >> 8) & 0xff) as u32 * colour[2] as u32 / 128) as u8;
                            let c15: u16 = (((b >> 3) as u16) << 10) | (((gg >> 3) as u16) << 5) | ((r >> 3) as u16);
                            gpu.plot(cx + dx, top + dy, c15);
                            plotted = plotted + 1;
                        }
                    }
                    dx = dx + 1;
                }
                dy = dy + 1;
            }
        }
        cx = cx + gl.w as i32 + ft.spacing;
        i = i + 1;
    }
    plotted
}

// Tinted colour, as the game tints the font: color / 128 per
// channel (the tint is a u8 triple, 0..255).
pub fn tinted_colour(colour: [u8; 3], tint: [u8; 3]) -> [u8; 3] {
    [
        ((colour[0] as u32 * tint[0] as u32) / 128) as u8,
        ((colour[1] as u32 * tint[1] as u32) / 128) as u8,
        ((colour[2] as u32 * tint[2] as u32) / 128) as u8,
    ]
}

pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

// Manual Clone / Copy / PartialEq / Debug impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for Rect {
    fn clone(&self) -> Self {
        Self { x: self.x.clone(), y: self.y.clone(), w: self.w.clone(), h: self.h.clone() }
    }
}

impl Copy for Rect {}

impl PartialEq for Rect {
    fn eq(&self, other: &Self) -> bool {
        self.x == other.x && self.y == other.y && self.w == other.w && self.h == other.h
    }
}

impl fmt::Debug for Rect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Rect")
            .field("x", &self.x)
            .field("y", &self.y)
            .field("w", &self.w)
            .field("h", &self.h)
            .finish()
    }
}


// HUD element rectangles inside one viewport, in internal
// 320x240 pixels. Port-chosen layout; the game's own HUD
// positions are not in the decomp and await a frame capture.
pub struct HudLayout {
    pub health_bar: Rect,
    pub turbo_bar: Rect,
    pub weapon: Rect,
    pub lives: Rect,
    pub timer: Rect,
    pub radar: Rect,
    pub speed: Rect,
}

// Manual Clone / Copy / Debug impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for HudLayout {
    fn clone(&self) -> Self {
        Self { health_bar: self.health_bar.clone(), turbo_bar: self.turbo_bar.clone(), weapon: self.weapon.clone(), lives: self.lives.clone(), timer: self.timer.clone(), radar: self.radar.clone(), speed: self.speed.clone() }
    }
}

impl Copy for HudLayout {}

impl fmt::Debug for HudLayout {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HudLayout")
            .field("health_bar", &self.health_bar)
            .field("turbo_bar", &self.turbo_bar)
            .field("weapon", &self.weapon)
            .field("lives", &self.lives)
            .field("timer", &self.timer)
            .field("radar", &self.radar)
            .field("speed", &self.speed)
            .finish()
    }
}


pub fn hud_layout(viewport: [u32; 4]) -> HudLayout {
    let x = viewport[0] as i32;
    let y = viewport[1] as i32;
    let w = viewport[2] as i32;
    let h = viewport[3] as i32;
    HudLayout {
        health_bar: Rect { x: x + 8, y: y + h - 20, w: 96, h: 8 },
        turbo_bar: Rect { x: x + 8, y: y + h - 10, w: 96, h: 4 },
        weapon: Rect { x: x + w - 40, y: y + h - 20, w: 32, h: 16 },
        lives: Rect { x: x + w - 40, y: y + 8, w: 32, h: 10 },
        timer: Rect { x: x + w / 2 - 20, y: y + 8, w: 40, h: 10 },
        radar: Rect { x: x + w - 56, y: y + 24, w: 48, h: 48 },
        speed: Rect { x: x + 8, y: y + 8, w: 48, h: 10 },
    }
}

// HUD values for one player this frame.
pub struct HudState {
    pub health: i32,
    pub turbo: i32,
    pub weapon: u32,
    pub lives: i32,
    pub time_seconds: u32,
    pub speed: i32,
}

// Manual Clone / Copy / Debug impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for HudState {
    fn clone(&self) -> Self {
        Self { health: self.health.clone(), turbo: self.turbo.clone(), weapon: self.weapon.clone(), lives: self.lives.clone(), time_seconds: self.time_seconds.clone(), speed: self.speed.clone() }
    }
}

impl Copy for HudState {}

impl fmt::Debug for HudState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HudState")
            .field("health", &self.health)
            .field("turbo", &self.turbo)
            .field("weapon", &self.weapon)
            .field("lives", &self.lives)
            .field("time_seconds", &self.time_seconds)
            .field("speed", &self.speed)
            .finish()
    }
}


// Bar fill width for a value 0..max inside a bar of width w.
pub fn bar_fill(value: i32, max: i32, w: i32) -> i32 {
    if max <= 0 || value <= 0 {
        return 0;
    }
    if value >= max {
        return w;
    }
    value * w / max
}

// Options the port exposes (LaunchOptions + audio). The full
// options list lives in reference/OpenTM2 src/ui/options.c;
// these are the ones the port implements today.
pub enum OptionKind {
    ResolutionScale,
    Fullscreen,
    StatsOverlay,
    Players,
    MusicOn,
    SoundOn,
}

// Manual Clone / Copy / PartialEq / Debug impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for OptionKind {
    fn clone(&self) -> Self {
        match self {
            Self::ResolutionScale => Self::ResolutionScale,
            Self::Fullscreen => Self::Fullscreen,
            Self::StatsOverlay => Self::StatsOverlay,
            Self::Players => Self::Players,
            Self::MusicOn => Self::MusicOn,
            Self::SoundOn => Self::SoundOn,
        }
    }
}

impl Copy for OptionKind {}

impl PartialEq for OptionKind {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::ResolutionScale, Self::ResolutionScale) => true,
            (Self::Fullscreen, Self::Fullscreen) => true,
            (Self::StatsOverlay, Self::StatsOverlay) => true,
            (Self::Players, Self::Players) => true,
            (Self::MusicOn, Self::MusicOn) => true,
            (Self::SoundOn, Self::SoundOn) => true,
            _ => false,
        }
    }
}

impl fmt::Debug for OptionKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ResolutionScale => f.write_str("ResolutionScale"),
            Self::Fullscreen => f.write_str("Fullscreen"),
            Self::StatsOverlay => f.write_str("StatsOverlay"),
            Self::Players => f.write_str("Players"),
            Self::MusicOn => f.write_str("MusicOn"),
            Self::SoundOn => f.write_str("SoundOn"),
        }
    }
}


pub const OPTION_KINDS: [OptionKind; 6] = [
    OptionKind::ResolutionScale,
    OptionKind::Fullscreen,
    OptionKind::StatsOverlay,
    OptionKind::Players,
    OptionKind::MusicOn,
    OptionKind::SoundOn,
];

pub fn option_name(kind: OptionKind) -> &'static str {
    if kind == OptionKind::ResolutionScale {
        "Resolution scale"
    } else if kind == OptionKind::Fullscreen {
        "Fullscreen"
    } else if kind == OptionKind::StatsOverlay {
        "Stats overlay"
    } else if kind == OptionKind::Players {
        "Players"
    } else if kind == OptionKind::MusicOn {
        "Music"
    } else {
        "Sound"
    }
}


