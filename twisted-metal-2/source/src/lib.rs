// Twisted Metal 2 to GamePKG, Rust native port skeleton.
// 100 percent Rust. No Cargo dependencies. No build script.
// No unsafe code, no direct std::fs, std::net, std::env, std::process
// or OS APIs in this file. All system access goes through the
// GamePKG compatibility layer, here represented by the local dev shim
// in gamepkg.rs. In a real GamePKG package that shim is removed and
// the host injects the gamepkg module.

pub mod input;
pub mod overlay;
pub mod render;
pub mod simd;
pub mod tm2;

pub const INTERNAL_WIDTH: u32 = 320;
pub const INTERNAL_HEIGHT: u32 = 240;
pub const DEFAULT_RESOLUTION_SCALE: u32 = 1;

pub struct LaunchOptions {
    pub resolution_scale: u32,
    pub fullscreen: bool,
    pub frames: u64,
    pub show_stats: bool,
    pub players: usize,
    // Arena index (0..7 tournament order), dev launcher only:
    // --bundle/--splitdemo set it from the command line so the
    // match knows its arena without running the menu. The host
    // never sets this (the menu selects the arena); the menu
    // path overwrites game.selected_arena at battle entry.
    pub arena: usize,
    pub skip_menu: bool,
    // Scripted player-0 inputs, dev launcher only: (first
    // loop frame, last loop frame, input mask). On the listed
    // loop frames player 0's pad is replaced by the scripted
    // mask. The host never sets this. It exists so the dev
    // launcher can drive the menu and demo-drive a match,
    // because the dev shim's gamepad(0) is always 0. Game
    // frames are every 3rd loop frame (VBLANKS_PER_FRAME),
    // so a menu press must span 3 loop frames to contain
    // exactly one game frame.
    pub scripted: [(u64, u64, u32); 32],
    pub scripted_len: usize,
    // Demo autopilot for split-screen verification (dev
    // launcher only, --splitdemo): human cars are driven by
    // input::demo_drive_pad toward the nearest opponent, so a
    // 2-4 player match can complete without real controllers.
    // The host never sets this.
    pub demo_drive: bool,
    // Dev-run extras (dev launcher only; the host never
    // sets these). ai_extra adds computer opponents on top
    // of the match's normal count; all_ai runs a match with
    // no human cars at all (every car is AI-driven, for
    // verifying AI-vs-AI damage); dev_weapon seeds player
    // 0's starting weapon at battle entry (-1: none, 0-5:
    // the weapon kinds, 6: Mega Napalm - napalm with the
    // mega flag set).
    pub ai_extra: usize,
    pub all_ai: bool,
    pub dev_weapon: i32,
    // Dev-run car override (dev launcher only, --dev-car):
    // forces slot 0 to this car type at battle entry
    // (-1: none), bypassing the menu's 14-car limit so a
    // run can drive Dark Tooth (14).
    pub dev_car: i32,
}

pub fn default_options() -> LaunchOptions {
    LaunchOptions {
        resolution_scale: DEFAULT_RESOLUTION_SCALE,
        fullscreen: false,
        frames: 0,
        show_stats: false,
        players: 1,
        arena: 0,
        skip_menu: false,
        scripted: [(0, 0, 0); 32],
        scripted_len: 0,
        demo_drive: false,
        ai_extra: 0,
        all_ai: false,
        dev_weapon: -1,
        dev_car: -1,
    }
}

// Cars in a match. Retail (MATCH_START.md): the tournament
// / attract demo runs 1 human + 4 computer opponents; the
// two-player Deathmatch (mode 4) runs 2 humans + 0
// opponents. So 1 player gets 4 AI opponents (5 cars),
// 2 players get none, 3-4 players get one car each. The
// old port value (1 AI for 1 player) was a simplification,
// not retail.
pub fn vehicle_count_for(players: usize) -> usize {
    if players <= 1 { 5 } else if players == 2 { 2 } else { players }
}

// The match's car count with the dev-run extras applied:
// ai_extra adds opponents; all_ai drops the humans (the
// count is then 2 base AI cars plus the extras, so an
// all-AI run has at least 2 cars to fight each other).
// Capped at the match's 16-car array.
pub fn match_vehicle_count(players: usize, ai_extra: usize, all_ai: bool) -> usize {
    let base = if all_ai { 2 } else { vehicle_count_for(players) };
    let mut n = base + ai_extra;
    if n > tm2::game::MAX_CARS_IN_MATCH {
        n = tm2::game::MAX_CARS_IN_MATCH;
    }
    n
}

// AI victim damage gate (carApplyDamage 800E585C,
// AI_VS_AI.md section 2): a computer car takes damage only
// while it is within 4320 of its own target (+0x034
// in_range, set by aiUpdateTargetRange 800E8604), or while
// it is driving a route towards its target (+0x455 set and
// +0x468 > 0). The port maps the route condition to the
// AI's Route/Chase states (driving toward a goal) and the
// distance to the victim's own target in port units
// (4320 x 1.4747 = 6371). A waiting AI is gated on distance
// only. Humans are always damageable. The victim's target
// and distance are read live from the vehicles list.
fn ai_victim_damageable(ai_cars: &[tm2::ai::AiCar; 16], victim: usize, vehicles: &[tm2::game::Vehicle; tm2::game::MAX_CARS_IN_MATCH]) -> bool {
    if victim >= vehicles.len() || vehicles[victim].is_human {
        return true;
    }
    if ai_cars[victim].state == tm2::ai::AiState::Route || ai_cars[victim].state == tm2::ai::AiState::Chase {
        return true;
    }
    let t = ai_cars[victim].target;
    if t < 0 || t as usize >= vehicles.len() {
        return false;
    }
    let dx = vehicles[victim].position[0] - vehicles[t as usize].position[0];
    let dz = vehicles[victim].position[2] - vehicles[t as usize].position[2];
    let d = tm2::combat::isqrt((dx as i64 * dx as i64 + dz as i64 * dz as i64) as u32) as i32;
    d < 6371
}

// Seed player 0's starting weapon (dev launcher only,
// --dev-weapon): the weapon kind and a full stock of its
// ammo. Kind 6 is Mega Napalm: napalm with the mega flag
// set, so the next napalm shot deals 30. Anything else
// leaves the car on its default machine gun.
fn seed_dev_weapon(vehicles: &mut [tm2::game::Vehicle; tm2::game::MAX_CARS_IN_MATCH], kind: i32) {
    if kind < 0 || kind > 6 || vehicles.is_empty() {
        return;
    }
    let wkind = if kind == 6 { tm2::combat::WeaponKind::Napalm } else { tm2::combat::weapon_kind_from_u32(kind as u32) };
    if let Some(slot) = tm2::combat::weapon_ammo_slot(wkind) {
        vehicles[0].weapon = wkind as u32;
        vehicles[0].ammo[slot] = 99;
    }
    if kind == 6 {
        vehicles[0].mega_napalm = true;
    }
}

pub fn parse_launch_options(args: &[&str]) -> LaunchOptions {
    let mut options = default_options();
    let mut i: usize = 0;
    while i < args.len() {
        let arg = args[i];
        if arg == "--resolution-scale" {
            if i + 1 < args.len() {
                options.resolution_scale = parse_scale(args[i + 1]);
                i = i + 1;
            }
        } else if arg == "--fullscreen" {
            options.fullscreen = true;
        } else if arg == "--stats" {
            options.show_stats = true;
        } else if arg == "--players" {
            if i + 1 < args.len() {
                options.players = parse_scale(args[i + 1]) as usize;
                i = i + 1;
            }
        } else if arg == "--skip-menu" {
            options.skip_menu = true;
        } else if arg == "--menu" {
            options.skip_menu = false;
        } else if arg == "--ai-extra" {
            if i + 1 < args.len() {
                options.ai_extra = parse_scale(args[i + 1]) as usize;
                i = i + 1;
            }
        } else if arg == "--dev-weapon" {
            if i + 1 < args.len() {
                options.dev_weapon = parse_scale(args[i + 1]) as i32;
                i = i + 1;
            }
        } else if arg == "--all-ai" {
            options.all_ai = true;
        } else if arg == "--dev-car" {
            if i + 1 < args.len() {
                options.dev_car = parse_scale(args[i + 1]) as i32;
                i = i + 1;
            }
        } else if arg == "--frames" {
            if i + 1 < args.len() {
                options.frames = parse_u64(args[i + 1]);
                i = i + 1;
            }
        } else if arg == "--resolution-scale=2" {
            options.resolution_scale = 2;
        } else if arg == "--resolution-scale=1" {
            options.resolution_scale = 1;
        } else if arg == "--resolution-scale=4" {
            options.resolution_scale = 4;
        } else if arg == "--resolution-scale=8" {
            options.resolution_scale = 8;
        }
        i = i + 1;
    }
    if options.resolution_scale == 0 {
        options.resolution_scale = 1;
    }
    if options.resolution_scale > 8 {
        options.resolution_scale = 8;
    }
    if options.players == 0 {
        options.players = 1;
    }
    if options.players > 4 {
        options.players = 4;
    }
    options
}

pub fn parse_scale(text: &str) -> u32 {
    let mut value: u32 = 0;
    let bytes = text.as_bytes();
    let mut i: usize = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b >= 48 && b <= 57 {
            value = value * 10 + (b - 48) as u32;
        }
        i = i + 1;
    }
    value
}

pub fn parse_u64(text: &str) -> u64 {
    let mut value: u64 = 0;
    let bytes = text.as_bytes();
    let mut i: usize = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b >= 48 && b <= 57 {
            value = value * 10 + (b - 48) as u64;
        }
        i = i + 1;
    }
    value
}

pub struct GameState {
    pub tick: u64,
    pub frame: u64,
    pub stats_visible: bool,
    pub fullscreen: bool,
    pub quit: bool,
    pub resolution_scale: u32,
    pub window_width: u32,
    pub window_height: u32,
}

pub fn new_state(options: &LaunchOptions) -> GameState {
    GameState {
        tick: 0,
        frame: 0,
        stats_visible: options.show_stats,
        fullscreen: options.fullscreen,
        quit: false,
        resolution_scale: options.resolution_scale,
        window_width: 0,
        window_height: 0,
    }
}

pub fn pack_state(state: &GameState) -> u64 {
    let mut packed: u64 = state.tick & 0xffff;
    packed = packed | ((state.frame & 0xffff) << 16);
    if state.stats_visible {
        packed = packed | (1 << 32);
    }
    if state.fullscreen {
        packed = packed | (1 << 33);
    }
    if state.quit {
        packed = packed | (1 << 34);
    }
    packed
}

pub fn unpack_state(packed: u64, options: &LaunchOptions) -> GameState {
    GameState {
        tick: packed & 0xffff,
        frame: (packed >> 16) & 0xffff,
        stats_visible: (packed >> 32) & 1 == 1,
        fullscreen: (packed >> 33) & 1 == 1,
        quit: (packed >> 34) & 1 == 1,
        resolution_scale: options.resolution_scale,
        window_width: 0,
        window_height: 0,
    }
}

pub fn handle_key_events(state: &mut GameState) {
    // input_events() is Option: None means no events this tick
    // (or no host input); the guest-visible events are the
    // tick2d.rs ones (kind 5/6 physical key-down/up).
    let events = match gamepkg::input_events() {
        Some(e) => e,
        None => return,
    };
    let mut i: usize = 0;
    while i < events.len() {
        let action = input::key_action_for_event(&events[i]);
        if action.toggle_stats {
            state.stats_visible = !state.stats_visible;
        }
        i = i + 1;
    }
}

// Fold the host's op-67 launch settings into the running
// state/options. Called once at GameLoop creation; applies
// only on change. The dev shim returns Err, so this is a
// no-op on the box and CLI options win there. Render scale
// from the host is 1-4 (the host client validates the
// range); the port's --resolution-scale 1-8 is dev-launcher
// only - 5-8x cannot come from launch settings. Fullscreen
// has no host "set" operation: window_control operation 2
// toggles, so read the live state first and toggle only on
// a mismatch.
fn apply_launch_settings(state: &mut GameState, options: &mut LaunchOptions) {
    if let Ok(settings) = gamepkg::launch_settings() {
        if let Some(scale) = settings.render_scale {
            let scale = scale as u32;
            if scale != state.resolution_scale {
                state.resolution_scale = scale;
                options.resolution_scale = scale;
            }
        }
        if let Some(full) = settings.fullscreen {
            let current = gamepkg::window_fullscreen().unwrap_or(state.fullscreen);
            if full != current {
                if gamepkg::window_control(2, 0) {
                    state.fullscreen = full;
                }
            } else {
                state.fullscreen = full;
            }
        }
    }
}

pub fn update_window(state: &mut GameState) {
    if let Some(size) = gamepkg::window_size() {
        state.window_width = size[0];
        state.window_height = size[1];
    }
    if let Some(full) = gamepkg::window_fullscreen() {
        state.fullscreen = full;
    }
}

// The match loop, persistent across host ticks. The host
// threads only a u64 state word through game_tick, so the
// GameLoop itself lives in the host-injected game_state.rs
// cell (gamepkg::GameState), created on the first tick from
// the default options: the menu drives arena/players, and
// the op-67 launch settings apply once at creation inside
// GameLoop::new. The dev launcher never calls this; it
// drives its own GameLoop through game_main. If the cell is
// already borrowed (re-entrant tick, which the host never
// does), the tick is skipped and the state word is returned
// unchanged.
static TICK_LOOP: gamepkg::GameState<Option<GameLoop>> = gamepkg::GameState::new(None);

pub fn game_tick(input: u32, state: u64) -> u64 {
    let mut guard = match TICK_LOOP.try_lock() {
        Some(g) => g,
        None => return state,
    };
    if guard.is_none() {
        let options = default_options();
        *guard = Some(GameLoop::new(&options, None));
    }
    let lo = match guard.as_mut() {
        Some(l) => l,
        None => return state,
    };
    if lo.state.quit {
        return pack_state(&lo.state);
    }
    let _ = lo.step_with_input(input);
    lo.present();
    pack_state(&lo.state)
}

// (Re)start the CD-DA player for the music state's current
// track, when the track is set to Disc and the ROM grant has
// the track. Anything else stops the player (silence).
fn start_cdda_for_music(cdda: &mut tm2::music::CddaPlayer, music: &tm2::music::MusicState) {
    if music.setting != tm2::music::TrackSetting::Disc {
        cdda.stop();
        return;
    }
    let stem = tm2::music::MUSIC_TRACKS[music.current].da_stem;
    let track = match tm2::music::cd_track_for_da(stem.as_bytes()) {
        Some(t) => t,
        None => {
            cdda.stop();
            return;
        }
    };
    let size = rom_size(track - 1);
    if size == 0 {
        cdda.stop();
        return;
    }
    cdda.start(track, size / tm2::music::CDDA_SECTOR_BYTES as u64);
}

// One 60 Hz audio tick: feed the CD-DA player sectors from
// the ROM grant until it has 800 frames at 48 kHz, then
// submit them. A ROM read of 0 bytes (the dev shim) stops
// the player instead of spinning.
fn audio_tick(cdda: &mut tm2::music::CddaPlayer) {
    let mut buf = [0i16; tm2::music::AUDIO_FRAMES_PER_TICK * 2];
    let mut produced: usize = 0;
    while produced < tm2::music::AUDIO_FRAMES_PER_TICK {
        while cdda.needs_sector && !cdda.is_ended() {
            let mut sector = [0u8; tm2::music::CDDA_SECTOR_BYTES];
            let got = rom_read(cdda.rom_index(), cdda.next_sector_offset(), &mut sector);
            if got == 0 {
                cdda.stop();
                break;
            }
            if !cdda.feed_sector(&sector) {
                break;
            }
        }
        if cdda.is_ended() {
            break;
        }
        let n = cdda.fill_tick(&mut buf[produced * 2..]);
        if n == 0 {
            break;
        }
        produced = produced + n;
    }
    if produced > 0 {
        let _ = gamepkg::audio_submit_stereo(&buf[..produced * 2]);
    }
}

// Load the saved session through the GamePKG save grant:
// the 256-byte save record plus the 128-byte profile blob.
// save_read(offset, out) returns None with no host save (the
// dev shim) or no save yet, and Some(0) for an empty save;
// either means a fresh session.
pub fn load_save_from_host() -> (tm2::save::SaveData, [u8; tm2::profile::PROFILE_BLOB_SIZE], Option<tm2::profile::Profile>) {
    let mut buf = [0u8; tm2::save::HOST_SAVE_SIZE];
    let got = match gamepkg::save_read(0, &mut buf) {
        Some(n) => n as u64,
        None => 0,
    };
    if got == 0 {
        return (tm2::save::new_save(), [0u8; tm2::profile::PROFILE_BLOB_SIZE], None);
    }
    let take = if (got as usize) < tm2::save::HOST_SAVE_SIZE { got as usize } else { tm2::save::HOST_SAVE_SIZE };
    let (save, blob) = tm2::save::split_host_save(&buf[..take]);
    let save = match save {
        Some(s) => s,
        None => tm2::save::new_save(),
    };
    let blob = match blob {
        Some(b) => b,
        None => [0u8; tm2::profile::PROFILE_BLOB_SIZE],
    };
    let profile = tm2::profile::deserialize_profile(&blob);
    (save, blob, profile)
}

// Store the session through the save grant. One write: the
// combined blob is 384 bytes, far under the 1 MiB/tick limit.
// Returns false under the dev shim (no host save there).
pub fn store_save_to_host(save: &tm2::save::SaveData, profile_blob: &[u8; tm2::profile::PROFILE_BLOB_SIZE]) -> bool {
    let combined = tm2::save::combine_host_save(save, profile_blob);
    gamepkg::save_write(&combined)
}

// The loaded arena: real terrain (RMP/PTS/GRP), the arena and
// owner-car DMD scenes with their raw bytes, and the arena +
// car textures in one set. MeshSet borrows the scene and the
// bytes, so it is built per frame from the bundle instead of
// stored in it.
pub struct ArenaBundle {
    pub terrain: tm2::terrain::Terrain,
    pub arena_scene: tm2::dmd::DmdScene,
    pub arena_bytes: Vec<u8>,
    pub car_scene: tm2::dmd::DmdScene,
    pub car_bytes: Vec<u8>,
    pub textures: tm2::texture::TextureSet,
    // Decoded in-battle font (glyph tables + UAFONT1 sheet),
    // loaded with the arena; None means the HUD draws bars
    // and radar only, no text.
    pub ui: Option<tm2::ui::UiAssets>,
}

// ROM grants (host grants(), op 13, kind 3: one per
// player-selected disc file, in grants() order). ROM index N
// is the Nth kind-3 grant - the same index the old rom_*
// helpers used (ROM 0 is Track 01, the data track; ROM N is
// CD track N+1).
pub const ROM_GRANT_KIND: u32 = 3;

// The grant id for ROM index, or None with no such grant
// (the dev shim has none).
fn rom_grant(index: u32) -> Option<u64> {
    let grants = match gamepkg::grants() {
        Ok(g) => g,
        Err(_) => return None,
    };
    let mut seen: u32 = 0;
    let mut i: usize = 0;
    while i < grants.len() {
        if grants[i].kind == ROM_GRANT_KIND {
            if seen == index {
                return Some(grants[i].id);
            }
            seen = seen + 1;
        }
        i = i + 1;
    }
    None
}

// Size of ROM index, in bytes (0 with no grant). The host
// reports a ROM grant's file size through file_size (op 5).
fn rom_size(index: u32) -> u64 {
    let grant = match rom_grant(index) {
        Some(g) => g,
        None => return 0,
    };
    match gamepkg::file_size(grant) {
        Ok(n) => n,
        Err(_) => 0,
    }
}

// Read bytes from ROM index at an absolute byte offset, up to
// out.len(), through one host ROM view (file_rom_view, op 19,
// plus scoped_file_read / scoped_file_close, ops 2/4). The
// view is clamped to the ROM's end, so a read past EOF is a
// short read, never an error. Returns bytes read; 0 with no
// grant (the dev shim) or at EOF.
fn rom_read(index: u32, offset: u64, out: &mut [u8]) -> u64 {
    if out.is_empty() {
        return 0;
    }
    let grant = match rom_grant(index) {
        Some(g) => g,
        None => return 0,
    };
    let size = match gamepkg::file_size(grant) {
        Ok(n) => n,
        Err(_) => return 0,
    };
    if offset >= size {
        return 0;
    }
    let mut len = out.len() as u64;
    if offset + len > size {
        len = size - offset;
    }
    let view = match gamepkg::file_rom_view(grant, offset, len) {
        Ok(v) => v,
        Err(_) => return 0,
    };
    let got = match gamepkg::scoped_file_read(view, 0, &mut out[..len as usize]) {
        Ok(n) => n as u64,
        Err(_) => 0,
    };
    let _ = gamepkg::scoped_file_close(view);
    got
}

// Read bytes from a ROM through the ROM grant, in 2048-byte
// chunks. A short read ends the stream. Under the dev shim
// every read returns 0, so this returns an empty Vec.
fn host_rom_bytes(index: u32, offset: u64, len: usize) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut remaining = len;
    let mut off = offset;
    while remaining > 0 {
        let take = if remaining < 2048 { remaining } else { 2048 };
        let mut chunk = [0u8; 2048];
        let got = rom_read(index, off, &mut chunk[..take]);
        if got == 0 {
            break;
        }
        let got = got as usize;
        let mut i: usize = 0;
        while i < got {
            out.push(chunk[i]);
            i = i + 1;
        }
        off = off + (got as u64);
        remaining = remaining - got;
        if got < take {
            break;
        }
    }
    out
}

// Parse the ISO9660 directory records in one directory
// extent read through the ROM grant. Returns (name, entry)
// pairs; the name is the raw record name (e.g. "FWY.RMP;1").
fn host_dir_entries(index: u32, extent: u32, size: u32) -> Vec<(Vec<u8>, tm2::cd::DirEntry)> {
    let data = host_rom_bytes(index, tm2::cd::sector_data_offset(extent) as u64, size as usize);
    let mut out: Vec<(Vec<u8>, tm2::cd::DirEntry)> = Vec::new();
    let mut off: usize = 0;
    while off < data.len() {
        let len = data[off] as usize;
        if len == 0 {
            break;
        }
        if off + len > data.len() {
            break;
        }
        if let Some(e) = tm2::cd::parse_dir_record(&data[off..off + len]) {
            let name = tm2::cd::record_name(&data[off..off + len]);
            let mut v: Vec<u8> = Vec::new();
            let mut i: usize = 0;
            while i < e.name_len && i < 32 {
                v.push(name[i]);
                i = i + 1;
            }
            out.push((v, e));
        }
        off = off + len;
    }
    out
}

fn name_is(name: &[u8], wanted: &[u8]) -> bool {
    if name.len() != wanted.len() {
        return false;
    }
    let mut i: usize = 0;
    while i < name.len() {
        if name[i] != wanted[i] {
            return false;
        }
        i = i + 1;
    }
    true
}

fn host_find_file(entries: &[(Vec<u8>, tm2::cd::DirEntry)], wanted: &[u8]) -> Option<tm2::cd::DirEntry> {
    let mut i: usize = 0;
    while i < entries.len() {
        if name_is(&entries[i].0, wanted) {
            return Some(entries[i].1);
        }
        i = i + 1;
    }
    None
}

// "STEM.EXT;1" as bytes, for finding a file in a directory
// listing read through the ROM grant.
fn iso_file_name(stem: &str, ext: &str) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut i: usize = 0;
    while i < stem.len() {
        out.push(stem.as_bytes()[i]);
        i = i + 1;
    }
    out.push(b'.');
    let mut j: usize = 0;
    while j < ext.len() {
        out.push(ext.as_bytes()[j]);
        j = j + 1;
    }
    out.push(b';');
    out.push(b'1');
    out
}

fn host_file_bytes(index: u32, entry: tm2::cd::DirEntry) -> Vec<u8> {
    host_rom_bytes(index, tm2::cd::sector_data_offset(entry.extent) as u64, entry.size as usize)
}

// Load an arena bundle from the GamePKG ROM grant. ROM 0 is
// Track 01, the raw MODE2/2352 image (see music.rs for the
// ROM-index convention: ROM index = CD track number - 1).
// Reads the ISO9660 volume descriptor and directories, then
// the arena files (RMP/PTS/GRP/DMD/TMS). Returns None when
// the host has no ROM (the dev shim), the arena or car index
// is out of range, or a required file is missing — in that
// case game_main runs on the empty terrain as before.
pub fn bundle_from_host(arena: usize, car: usize) -> Option<ArenaBundle> {
    if arena >= tm2::arena::TERRAIN_PREFIXES.len() {
        return None;
    }
    if car >= tm2::dmd::CAR_SELECT_DMD.len() {
        return None;
    }
    let pvd = host_rom_bytes(0, tm2::cd::sector_data_offset(16) as u64, 2048);
    if pvd.len() < 2048 || !tm2::cd::is_iso9660(&pvd) {
        return None;
    }
    let root_extent = tm2::cd::read_u32_le(&pvd, 158);
    let root_size = tm2::cd::read_u32_le(&pvd, 166);
    if root_size == 0 || root_size > 1048576 {
        return None;
    }
    let root = host_dir_entries(0, root_extent, root_size);
    let terrain_dir = match host_find_file(&root, b"TERRAIN") {
        Some(e) => e,
        None => return None,
    };
    let dmd_dir = match host_find_file(&root, b"DMD") {
        Some(e) => e,
        None => return None,
    };
    let tms_dir = match host_find_file(&root, b"TMS") {
        Some(e) => e,
        None => return None,
    };
    let terr = host_dir_entries(0, terrain_dir.extent, terrain_dir.size);
    let dmds = host_dir_entries(0, dmd_dir.extent, dmd_dir.size);
    let tmss = host_dir_entries(0, tms_dir.extent, tms_dir.size);
    let prefix = tm2::arena::TERRAIN_PREFIXES[arena];
    let arena_stem = tm2::arena::ARENA_DMD_FILES[arena];
    let car_stem = tm2::dmd::CAR_SELECT_DMD[car];
    let rmp_name = iso_file_name(prefix, "RMP");
    let pts_name = iso_file_name(prefix, "PTS");
    let grp_name = iso_file_name(prefix, "GRP");
    let rmp_e = match host_find_file(&terr, &rmp_name) {
        Some(e) => e,
        None => return None,
    };
    let pts_e = match host_find_file(&terr, &pts_name) {
        Some(e) => e,
        None => return None,
    };
    let rmp_bytes = host_file_bytes(0, rmp_e);
    let pts_bytes = host_file_bytes(0, pts_e);
    let grp_bytes = match host_find_file(&terr, &grp_name) {
        Some(e) => host_file_bytes(0, e),
        None => Vec::new(),
    };
    let terrain = tm2::terrain::load_terrain_full(&rmp_bytes, &pts_bytes, &grp_bytes);
    let arena_name = iso_file_name(arena_stem, "DMD");
    let car_name = iso_file_name(car_stem, "DMD");
    let arena_e = match host_find_file(&dmds, &arena_name) {
        Some(e) => e,
        None => return None,
    };
    let car_e = match host_find_file(&dmds, &car_name) {
        Some(e) => e,
        None => return None,
    };
    let arena_bytes = host_file_bytes(0, arena_e);
    let car_bytes = host_file_bytes(0, car_e);
    let arena_scene = match tm2::dmd::walk_dmd(&arena_bytes) {
        Some(s) => s,
        None => return None,
    };
    let car_scene = match tm2::dmd::walk_dmd(&car_bytes) {
        Some(s) => s,
        None => return None,
    };
    let mut textures = tm2::texture::TextureSet::new();
    let arena_tms = iso_file_name(arena_stem, "TMS");
    let car_tms = iso_file_name(car_stem, "TMS");
    match host_find_file(&tmss, &arena_tms) {
        Some(e) => {
            let t = host_file_bytes(0, e);
            let _ = textures.add_tms(&t);
        }
        None => return None,
    }
    // Second texture file when the arena has one
    // (PARIS2/ROOF2/GLACIER2): same stem with a "2" before
    // the extension, e.g. "PARIS2.TMS;1".
    let mut second: Vec<u8> = Vec::new();
    let mut i: usize = 0;
    while i < arena_stem.len() {
        second.push(arena_stem.as_bytes()[i]);
        i = i + 1;
    }
    second.push(b'2');
    second.push(b'.');
    second.push(b'T');
    second.push(b'M');
    second.push(b'S');
    second.push(b';');
    second.push(b'1');
    if let Some(e) = host_find_file(&tmss, &second) {
        let t = host_file_bytes(0, e);
        let _ = textures.add_tms(&t);
    }
    match host_find_file(&tmss, &car_tms) {
        Some(e) => {
            let t = host_file_bytes(0, e);
            let _ = textures.add_tms(&t);
        }
        None => return None,
    }
    // Place the car's (0,0) images where the car DMD's prims
    // sample them (car boxes only; arena images are positioned).
    let car_uvb = tm2::texture::uv_boxes_for_scene(&car_scene, &car_bytes);
    textures.place_unpositioned(&car_uvb);
    textures.build_index();
    // In-battle font: glyph tables from the EXE (root) and the
    // UAFONT1 sheet (SCREEN dir). Optional — a missing font
    // only drops the HUD text, not the arena.
    let ui = match host_find_file(&root, b"SCUS_943.06;1") {
        Some(exe_e) => {
            let exe = host_file_bytes(0, exe_e);
            match host_find_file(&root, b"SCREEN") {
                Some(screen_e) => {
                    let screen = host_dir_entries(0, screen_e.extent, screen_e.size);
                    match host_find_file(&screen, b"UAFONT1.TIM;1") {
                        Some(tim_e) => {
                            let tim = host_file_bytes(0, tim_e);
                            tm2::ui::load_ui_assets(&exe, &tim)
                        }
                        None => None,
                    }
                }
                None => None,
            }
        }
        None => None,
    };
    Some(ArenaBundle { terrain: terrain, arena_scene: arena_scene, arena_bytes: arena_bytes, car_scene: car_scene, car_bytes: car_bytes, textures: textures, ui: ui })
}

// Heading (0..4095) from one world point toward another, in
// the game's 12-bit angle units. Same math as the dev
// launcher's heading_toward.
fn heading_toward(from_x: i32, from_z: i32, to_x: i32, to_z: i32) -> i32 {
    let dx = (to_x - from_x) as f64;
    let dz = (to_z - from_z) as f64;
    let h = dx.atan2(dz) * 4096.0 / (2.0 * std::f64::consts::PI);
    let mut v = h as i32 % 4096;
    if v < 0 {
        v = v + 4096;
    }
    v
}

// Place every vehicle on a route point of the loaded arena,
// facing the next point, at the terrain height there — and
// revive it for the new match (full health, no speed, full
// turbo). The revive matters: without it a car that died in
// the previous match starts the next one dead, so the match
// ends on its first Battle frame (alive <= 1) and the session
// spins through phantom matches, counting a loss each time.
// With no route points (empty terrain) this still revives
// the cars, but leaves their positions alone.
// Apply the menu-selected car to the physics cars at
// battle entry: slot 0 becomes the selected car (see
// game::assign_selected_car) and the AI spawn records
// are rebuilt from the slots' cars, so their per-car
// tables (turn range, chase patience, mood) match.
fn apply_selected_car(game: &mut tm2::game::Game, ai_cars: &mut [tm2::ai::AiCar; 16]) {
    tm2::game::assign_selected_car(&mut game.vehicles, game.vehicle_count, game.selected_car);
    let mut j: usize = 0;
    while j < game.vehicle_count && j < ai_cars.len() {
        ai_cars[j] = tm2::ai::new_ai_car(game.vehicles[j].car);
        j = j + 1;
    }
}

fn place_vehicles_on_routes(vehicles: &mut [tm2::game::Vehicle], count: usize, terrain: &tm2::terrain::Terrain) {
    let mut v: usize = 0;
    while v < count && v < vehicles.len() {
        vehicles[v].alive = true;
        vehicles[v].health = tm2::game::max_health(vehicles[v].car);
        vehicles[v].speed = 0;
        vehicles[v].velocity = [0, 0, 0];
        vehicles[v].turbo = 3;
        v = v + 1;
    }
    if terrain.route_count < 2 {
        return;
    }
    let mut w: usize = 0;
    while w < count && w < vehicles.len() {
        let rp = terrain.routes[w % terrain.route_count];
        let next = terrain.routes[(w + 1) % terrain.route_count];
        vehicles[w].position[0] = rp.x;
        vehicles[w].position[2] = rp.z;
        if let Some(h) = tm2::terrain::height_at(terrain, rp.x, rp.z) {
            vehicles[w].position[1] = h;
        }
        vehicles[w].heading = heading_toward(rp.x, rp.z, next.x, next.z);
        w = w + 1;
    }
}

// Draw one viewport from the 3D chase camera: the arena terrain
// surfaces and each alive car as a 3D box, seen from behind the
// viewport owner's car. The view is centred on the viewport
// owner's vehicle, so each pad sees its own view, not a shared
// one. Terrain comes from the disc (ROM grant in a package, dev
// launcher in --render); with an empty terrain only the cars
// draw, over the cleared background. shake is the arena-event
// camera shake for this frame.
pub fn draw_viewport(gpu: &mut tm2::gpu::Gpu, viewport: [u32; 4], vehicles: &[tm2::game::Vehicle], count: usize, owner: usize, terrain: &tm2::terrain::Terrain, shake: [i32; 3]) -> tm2::camera::SceneStats {
    tm2::camera::render_scene(gpu, terrain, vehicles, count, owner, viewport, shake)
}

// As draw_viewport, plus real DMD geometry. arena_meshes and
// car_mesh are MeshSets walked from DMD bytes the caller owns
// (dev launcher: from the disc; package: from the GamePKG ROM
// grant via bundle_from_host). With no bundle, game_main
// passes None and the placeholder boxes are drawn.
pub fn draw_viewport_ex(gpu: &mut tm2::gpu::Gpu, viewport: [u32; 4], vehicles: &[tm2::game::Vehicle], count: usize, owner: usize, terrain: &tm2::terrain::Terrain, shake: [i32; 3], arena_meshes: Option<tm2::camera::MeshSet>, car_mesh: Option<tm2::camera::MeshSet>, textures: Option<&tm2::texture::TextureSet>) -> tm2::camera::SceneStats {
    tm2::camera::render_scene_ex(gpu, terrain, vehicles, count, owner, viewport, shake, arena_meshes, car_mesh, textures)
}

// Ground-follow and AI terrain collision: every vehicle rests
// on the topmost live surface under it (roofs over streets),
// takes hazard damage from its zone, and is flagged off-terrain
// when no surface is under it. With an empty terrain this is a
// no-op: the terrain arrives with the disc.
//
// Boundary containment (tm2::fall): retail has no walls, so a
// car that drives off the edge falls and dies by the retail
// rule instead of driving on forever at a fixed height. Each
// frame: a car over a surface falls toward it (or rests on it);
// a car over no surface falls freely; then the retail fall
// state machine runs (fall_step) and a car past the death
// floor dies with killer -1 (died_by_level, no kill credit).
// A car on Hong Kong's harbour section 23 sinks and drowns
// (carGroundEffects 800ED128) instead of resting on the water.
// level is the retail level id (fall::level_id), humans the
// number of human-controlled vehicles (slots 0..humans).
pub fn ground_follow(vehicles: &mut [tm2::game::Vehicle], count: usize, terrain: &tm2::terrain::Terrain, events: &mut tm2::events::ArenaEvents, level: usize, humans: usize) {
    let mut v: usize = 0;
    while v < count && v < vehicles.len() {
        if vehicles[v].alive {
            let pos = vehicles[v].position;
            let human = v < humans;
            // Deep water: Hong Kong harbour, GRP section 23.
            // Retail sets sinking and +0x1F here, drains 1 HP
            // per frame, halves speed, and sinks the wheels.
            // Entry uses the retail section test (section_lookup,
            // floor gate included): a car entering the water at
            // quay height matches it. Once sinking, the latch
            // below keeps it sinking while it is still inside
            // section 23's rectangle with no surface under it:
            // the harbour has no RMP surface at all (probed
            // 2026-11-29: height_at is None at five points in
            // section 23), and section_lookup's floor gate
            // (floor 0) stops matching once the car has sunk
            // 80 below the floor.
            let in_harbour = level == tm2::fall::DEEP_WATER_LEVEL
                && tm2::terrain::section_contains(&terrain.grp, tm2::fall::DEEP_WATER_SECTION, pos[0], pos[2]);
            let no_surface = tm2::terrain::height_at(terrain, pos[0], pos[2]).is_none();
            let on_deep_water = if vehicles[v].sinking {
                in_harbour && no_surface
            } else {
                tm2::terrain::section_lookup(&terrain.grp, pos[0], pos[2], pos[1]) == Some(tm2::fall::DEEP_WATER_SECTION)
            };
            if on_deep_water {
                vehicles[v].sinking = true;
                vehicles[v].falling = true;
                vehicles[v].speed = vehicles[v].speed / 2;
                vehicles[v].position[1] = pos[1] - tm2::fall::SINK_RATE;
                tm2::game::damage(&mut vehicles[v], tm2::fall::SINK_DAMAGE_PER_FRAME);
                if !vehicles[v].alive {
                    vehicles[v].died_by_level = true;
                }
            } else {
                vehicles[v].sinking = false;
                let ground = tm2::terrain::collide_ground(terrain, pos[0], pos[1], pos[2]);
                if ground[1] == 1 {
                    vehicles[v].position[1] = ground[0];
                    vehicles[v].fall_speed = 0;
                } else if tm2::terrain::height_at(terrain, pos[0], pos[2]).is_some() {
                    // Airborne above a surface (drove off a
                    // roof edge): fall toward it, land on it.
                    vehicles[v].fall_speed = tm2::fall::fall_speed_next(vehicles[v].fall_speed);
                    let mut y = pos[1] - vehicles[v].fall_speed;
                    let h = tm2::terrain::height_at(terrain, pos[0], pos[2]).unwrap();
                    if y <= h {
                        y = h;
                        vehicles[v].fall_speed = 0;
                    }
                    vehicles[v].position[1] = y;
                } else {
                    // No surface under the car at all: free fall.
                    vehicles[v].fall_speed = tm2::fall::fall_speed_next(vehicles[v].fall_speed);
                    vehicles[v].position[1] = pos[1] - vehicles[v].fall_speed;
                }
                // Retail fall state machine (car_tick.c /
                // ai_driver.c), FALL_Z = body height = y.
                let (falling, dead) = tm2::fall::fall_step(vehicles[v].falling, vehicles[v].position[1], level, human, vehicles[v].position[2]);
                vehicles[v].falling = falling;
                if dead {
                    let hp = vehicles[v].health;
                    tm2::game::damage(&mut vehicles[v], hp + 1);
                    if !vehicles[v].alive {
                        vehicles[v].died_by_level = true;
                    }
                }
            }
            let dmg = tm2::events::hazard_damage(events, pos[0], pos[2]);
            if dmg > 0 {
                tm2::game::damage(&mut vehicles[v], dmg);
            }
        }
        v = v + 1;
    }
}

// HUD for one viewport: health and turbo bars plus the radar
// dots, in the port's 320x240 layout (ui.rs). Radar dots come
// from radar.rs: the owner's radar shows the other players and,
// on radars 3+ (or player 2 in co-op), the computer cars. The
// radar rect is 48x48; a dot 8000 world units out sits at its
// edge. When the decoded font is passed (ui), the match timer
// and the owner's speed are drawn in the real UAFONT1 glyphs
// (font 0) at the layout's timer and speed rects; without it
// the HUD is bars and radar only. Returns the number of text
// pixels plotted (0 without the font).
pub fn draw_hud(gpu: &mut tm2::gpu::Gpu, viewport: [u32; 4], owner: usize, vehicles: &[tm2::game::Vehicle], humans_count: usize, ai_count: usize, frame: u64, ui: Option<&tm2::ui::UiAssets>) -> usize {
    let layout = tm2::ui::hud_layout(viewport);
    let v = &vehicles[owner];
    let hf = tm2::ui::bar_fill(v.health, tm2::game::max_health(v.car), layout.health_bar.w);
    gpu.fill_rect(layout.health_bar.x, layout.health_bar.y, hf, layout.health_bar.h, 0x03e0);
    let tf = tm2::ui::bar_fill(v.turbo, 3, layout.turbo_bar.w);
    gpu.fill_rect(layout.turbo_bar.x, layout.turbo_bar.y, tf, layout.turbo_bar.h, 0x7c00);
    let mut humans = [[0i32; 3]; 4];
    let mut hcars = [0usize; 4];
    let mut halive = [false; 4];
    let mut ai = [[0i32; 3]; 9];
    let mut acars = [0usize; 9];
    let mut aalive = [false; 9];
    // Vehicles 0..humans_count are the human players; the next
    // ai_count are the computer cars.
    let mut i: usize = 0;
    while i < humans_count && i < 4 && i < vehicles.len() {
        humans[i] = vehicles[i].position;
        hcars[i] = vehicles[i].car;
        halive[i] = vehicles[i].alive;
        i = i + 1;
    }
    let mut k: usize = 0;
    while k < ai_count && k < 9 && humans_count + k < vehicles.len() {
        ai[k] = vehicles[humans_count + k].position;
        acars[k] = vehicles[humans_count + k].car;
        aalive[k] = vehicles[humans_count + k].alive;
        k = k + 1;
    }
    let mut dots = [tm2::radar::RadarDot { car: 0, is_ai: false, dx: 0, dz: 0, faint: false }; tm2::radar::RADAR_MAX_DOTS];
    let n = tm2::radar::radar_dots(owner, &humans, &hcars, &halive, humans_count, &ai, &acars, &aalive, ai_count, 1, frame as u32, false, &mut dots);
    let radar = layout.radar;
    let cx = radar.x + radar.w / 2;
    let cy = radar.y + radar.h / 2;
    let mut d: usize = 0;
    while d < n {
        let mut px = cx + dots[d].dx * (radar.w / 2) / 8000;
        let mut py = cy + dots[d].dz * (radar.h / 2) / 8000;
        if px < radar.x { px = radar.x; }
        if px > radar.x + radar.w - 1 { px = radar.x + radar.w - 1; }
        if py < radar.y { py = radar.y; }
        if py > radar.y + radar.h - 1 { py = radar.y + radar.h - 1; }
        let colour: u16 = if dots[d].faint { 0x18c6 } else if dots[d].is_ai { 0x001f } else { 0x7fff };
        gpu.plot(px, py, colour);
        d = d + 1;
    }
    let mut plotted: usize = 0;
    if let Some(assets) = ui {
        // Match timer, top centre (frame is display frames
        // at 60 fps); speed, top left, in the layout rects.
        let mut tbuf = [0u8; 8];
        let tn = tm2::ui::format_time((frame / 60) as u32, &mut tbuf);
        plotted = plotted + tm2::ui::draw_text(gpu, &assets.tables, &assets.sheet, assets.sheet_w, 0, &tbuf[..tn], layout.timer.x, layout.timer.y + layout.timer.h, [128, 128, 128]);
        let mut sbuf = [0u8; 12];
        let speed = if v.speed < 0 { 0 } else { v.speed as u32 };
        let sn = tm2::ui::format_u32(speed, &mut sbuf);
        plotted = plotted + tm2::ui::draw_text(gpu, &assets.tables, &assets.sheet, assets.sheet_w, 0, &sbuf[..sn], layout.speed.x, layout.speed.y + layout.speed.h, [128, 128, 128]);
    }
    plotted
}

// What a run of game_main ended with, for the dev launcher
// to report (the guest library itself never prints). The
// match arrays are per car in the match (MAX_CARS_IN_MATCH).
pub struct GameSummary {
    pub exit_code: i32,
    pub mode: tm2::game::Mode,
    pub phase: tm2::battlematch::MatchPhase,
    pub winner: i32,
    pub kills: [i32; tm2::game::MAX_CARS_IN_MATCH],
    pub deaths: [i32; tm2::game::MAX_CARS_IN_MATCH],
    // Deaths by falling off the level or drowning (killer -1,
    // battlematch::record_level_death): a subset of deaths,
    // reported so fall rates are measurable in dev runs.
    pub level_deaths: [i32; tm2::game::MAX_CARS_IN_MATCH],
    // AI state histogram for the fall-rate work: frames spent in
    // each AiState per slot (Route/Chase/Wait/Dead), frames spent
    // route-chasing, and level deaths by the state at death.
    pub ai_frames: [[u32; 4]; tm2::game::MAX_CARS_IN_MATCH],
    pub ai_route_chase_frames: [u32; tm2::game::MAX_CARS_IN_MATCH],
    pub ai_falls_by_state: [[u32; 4]; tm2::game::MAX_CARS_IN_MATCH],
    // Route-chase miss reasons per slot, over Chase frames only
    // (see AiCar.route_miss: 0 routed, 1 my None, 2 tgt None,
    // 3 same section, 4 no link, 5 roll no, 6 dist gate).
    pub ai_route_miss: [[u32; 7]; tm2::game::MAX_CARS_IN_MATCH],
    // Level deaths while in Chase, by the route_miss code at death.
    pub ai_falls_by_miss: [[u32; 7]; tm2::game::MAX_CARS_IN_MATCH],
    pub lives: [i32; tm2::game::MAX_CARS_IN_MATCH],
    pub wins: u32,
    pub losses: u32,
    // Final vehicle state, for dev-run diagnostics
    // (--splitdemo prints positions/health/speed).
    pub positions: [[i32; 3]; tm2::game::MAX_CARS_IN_MATCH],
    pub health: [i32; tm2::game::MAX_CARS_IN_MATCH],
    pub speeds: [i32; tm2::game::MAX_CARS_IN_MATCH],
    // Weapon damage dealt per slot and the number of
    // damaging weapon hits, for dev-run verification of the
    // damage modifiers (--bundle/--splitdemo print them):
    // mean damage per hit is the base damage times the
    // modifier (human Dark Tooth x2, AI-vs-AI /4). Ram
    // damage is not counted (it is not a weapon hit).
    pub weapon_damage: [i32; tm2::game::MAX_CARS_IN_MATCH],
    pub weapon_hits: [i32; tm2::game::MAX_CARS_IN_MATCH],
}

pub fn game_main(options: &LaunchOptions) -> i32 {
    game_main_with_bundle(options, None).exit_code
}

// As game_main, with a pre-loaded arena bundle (from the dev
// launcher's --bundle command). When no bundle is passed, the
// arena is loaded from the ROM grant on battle entry
// (bundle_from_host); under the dev shim that returns None
// and the match runs on the empty terrain as before.
// The match loop as a steppable object. The dev launcher's
// per-frame sweep times one vblank at a time with a wall
// clock, which game source cannot do (no clock in game
// source -- see PORT_RULES); game_main and
// game_main_with_bundle run the same steps in a loop, so the
// stepped and unstepped runs are the same code path.
pub struct GameLoop {
    options: LaunchOptions,
    state: GameState,
    gpu: tm2::gpu::Gpu,
    clock: tm2::cpu::CpuClock,
    bios: tm2::bios::Bios,
    spu: tm2::spu::Spu,
    game: tm2::game::Game,
    menu: tm2::menu::Menu,
    music: tm2::music::MusicState,
    cdda: tm2::music::CddaPlayer,
    profile: tm2::profile::Profile,
    save: tm2::save::SaveData,
    saved_profile: [u8; tm2::profile::PROFILE_BLOB_SIZE],
    turbo_armed: [bool; 4],
    battle: tm2::battlematch::Match,
    empty_terrain: tm2::terrain::Terrain,
    events: tm2::events::ArenaEvents,
    ai_cars: [tm2::ai::AiCar; 16],
    weapon_damage: [i32; tm2::game::MAX_CARS_IN_MATCH],
    weapon_hits: [i32; tm2::game::MAX_CARS_IN_MATCH],
    level_deaths: [i32; tm2::game::MAX_CARS_IN_MATCH],
    ai_frames: [[u32; 4]; tm2::game::MAX_CARS_IN_MATCH],
    ai_route_chase_frames: [u32; tm2::game::MAX_CARS_IN_MATCH],
    ai_falls_by_state: [[u32; 4]; tm2::game::MAX_CARS_IN_MATCH],
    ai_route_miss: [[u32; 7]; tm2::game::MAX_CARS_IN_MATCH],
    ai_falls_by_miss: [[u32; 7]; tm2::game::MAX_CARS_IN_MATCH],
    fire_cooldown: [u32; 16],
    special_fx: [Option<tm2::combat::SpecialFx>; 16],
    hh_armed: [bool; 16],
    pickups: [tm2::combat::Pickup; 8],
    framebuffer: Vec<u32>,
    // Reused RGBA scratch for present(): one 320x240x4 buffer,
    // allocated once so no per-tick allocation happens on the
    // present path.
    present_rgba: Vec<u8>,
    frame: u64,
    // Stats overlay (backtick): host tick clock of the previous
    // present(), the last measured frame interval in us, and the
    // scene stats summed over this frame's viewports. All three
    // are display-only; nothing in the game reads them.
    last_tick_us: u64,
    frame_time_us: u64,
    last_scene_stats: tm2::camera::SceneStats,
    bundle: Option<ArenaBundle>,
    last_game_frame: bool,
    last_mode: tm2::game::Mode,
    // Previous raw gamepad base masks (one per player), for
    // synthesising pressed edges in pad_word: the host only
    // tracks edges for pad 0 (in its tick input word), so
    // players 1-3 need their own previous mask.
    prev_pad_base: [u32; 4],
}

impl GameLoop {
    pub fn new(options: &LaunchOptions, bundle: Option<ArenaBundle>) -> GameLoop {
    let mut bundle = bundle;
    // Owned copy so the host's op-67 launch settings can
    // override the caller's fullscreen / render scale here.
    let mut options = LaunchOptions {
        resolution_scale: options.resolution_scale,
        fullscreen: options.fullscreen,
        frames: options.frames,
        show_stats: options.show_stats,
        players: options.players,
        arena: options.arena,
        skip_menu: options.skip_menu,
        scripted: options.scripted,
        scripted_len: options.scripted_len,
        demo_drive: options.demo_drive,
        ai_extra: options.ai_extra,
        all_ai: options.all_ai,
        dev_weapon: options.dev_weapon,
        dev_car: options.dev_car,
    };
    let mut state = new_state(&options);
    apply_launch_settings(&mut state, &mut options);
    let internal = render::internal_size(options.resolution_scale);
    let gpu = tm2::gpu::new_gpu();
    let clock = tm2::cpu::new_clock();
    let bios = tm2::bios::new_bios();
    let spu = tm2::spu::new_spu();
    let mut game = tm2::game::new_game();
    // The arena for this match. The menu path overwrites it at
    // battle entry (menu.arena); the skip_menu path (dev --bundle
    // / --splitdemo) never runs the menu, so without this the
    // match always played as arena 0: level-1 AI settings and
    // arena-0 fall/music rules on every arena (found by the
    // route-chase work: the level-8 roll never fired because
    // ai_step always saw level 1).
    game.selected_arena = options.arena;
    let mut menu = tm2::menu::new_menu();
    // Music, profile and save state for this session. The music
    // state machine picks the track and the CD-DA player streams
    // it from the ROM grant (see music.rs): one 800-frame
    // 48 kHz tick per displayed frame, fed sector by sector
    // through rom_read. In the dev shim the ROM read returns 0,
    // so the player stops and stays silent.
    // The profile tracks player 1's feats; the save record holds
    // wins/losses. Both are loaded from the GamePKG save grant
    // at startup and stored back on match end and on exit
    // (load_save_from_host / store_save_to_host); under the dev
    // shim those are no-ops and the session starts fresh.
    let mut music = tm2::music::new_music();
    let mut cdda = tm2::music::new_cdda();
    start_cdda_for_music(&mut cdda, &music);
    let mut profile = tm2::profile::new_profile();
    // Restore the previous session, if the host has one;
    // otherwise start fresh (load_save_from_host returns a
    // fresh save and no profile in that case).
    let save: tm2::save::SaveData;
    let saved_profile: [u8; tm2::profile::PROFILE_BLOB_SIZE];
    let (loaded_save, loaded_blob, loaded_profile) = load_save_from_host();
    save = loaded_save;
    saved_profile = loaded_blob;
    if let Some(p) = loaded_profile {
        profile = p;
    }
    let turbo_armed = [false; 4];

    menu.players = tm2::splitscreen::player_count(options.players);
    game.players = menu.players;
    // All-AI dev runs: no human cars; the match is driven
    // entirely by the AI (the car count still comes from
    // match_vehicle_count, which uses 2 base cars + extras).
    if options.all_ai {
        game.players = 0;
    }
    if options.skip_menu {
        menu.screen = tm2::game::Mode::Battle;
        game.mode = tm2::game::Mode::Battle;
        game.vehicle_count = match_vehicle_count(game.players, options.ai_extra, options.all_ai);
        // Human slots are the first `players` vehicles; the
        // rest are AI. Damage modifiers (carApplyDamage
        // 800E5628) need to know which is which.
        let mut hv: usize = 0;
        while hv < game.vehicle_count {
            game.vehicles[hv].is_human = hv < game.players;
            hv = hv + 1;
        }
        // The menu-selected car becomes the physics car
        // (slot 0); the AI spawn records are synced after
        // ai_cars are created below.
        tm2::game::assign_selected_car(&mut game.vehicles, game.vehicle_count, game.selected_car);
        if options.dev_car >= 0 {
            tm2::game::assign_dev_car(&mut game.vehicles, game.vehicle_count, options.dev_car as usize);
        }
        seed_dev_weapon(&mut game.vehicles, options.dev_weapon);
        tm2::music::play_arena(&mut music, game.selected_arena);
        start_cdda_for_music(&mut cdda, &music);
        if bundle.is_none() {
            bundle = bundle_from_host(game.selected_arena, game.selected_car);
        }
        if let Some(b) = bundle.as_ref() {
            place_vehicles_on_routes(&mut game.vehicles, game.vehicle_count, &b.terrain);
        }
    } else {
        game.mode = tm2::game::Mode::Title;
        game.vehicle_count = 0;
    }
    let battle = tm2::battlematch::new_match(match_vehicle_count(game.players, options.ai_extra, options.all_ai));
    // Empty terrain fallback: used until a bundle is loaded
    // (at battle entry, from the passed-in bundle or the ROM
    // grant). The loop resolves the terrain from the bundle
    // every game frame, so a bundle loaded mid-run takes
    // effect on the next frame.
    let empty_terrain = tm2::terrain::new_terrain();
    let events = tm2::events::new_arena_events(0);
    let mut ai_cars = [tm2::ai::new_ai_car(0); 16];
    let mut ai_n: usize = 0;
    while ai_n < 16 {
        ai_cars[ai_n] = tm2::ai::new_ai_car(ai_n % tm2::game::CAR_COUNT);
        ai_n = ai_n + 1;
    }
    // Skip-menu starts in Battle already: sync the AI
    // spawn records to the selected-car slots (the menu
    // path does this at battle entry, below).
    if game.mode == tm2::game::Mode::Battle {
        let mut j: usize = 0;
        while j < game.vehicle_count && j < ai_cars.len() {
            ai_cars[j] = tm2::ai::new_ai_car(game.vehicles[j].car);
            j = j + 1;
        }
    }
    // Weapon damage tally, for dev-run verification of the
    // damage modifiers (GameSummary.weapon_damage/hits):
    // total damage dealt and damaging hits per slot. Ram
    // damage is not counted (it is not a weapon hit).
    let weapon_damage = [0i32; tm2::game::MAX_CARS_IN_MATCH];
    let weapon_hits = [0i32; tm2::game::MAX_CARS_IN_MATCH];
    // Level deaths (falls/drowns) per slot, for the summary.
    let level_deaths = [0i32; tm2::game::MAX_CARS_IN_MATCH];
    // AI state histogram (fall-rate work).
    let ai_frames = [[0u32; 4]; tm2::game::MAX_CARS_IN_MATCH];
    let ai_route_chase_frames = [0u32; tm2::game::MAX_CARS_IN_MATCH];
    let ai_falls_by_state = [[0u32; 4]; tm2::game::MAX_CARS_IN_MATCH];
    let ai_route_miss = [[0u32; 7]; tm2::game::MAX_CARS_IN_MATCH];
    let ai_falls_by_miss = [[0u32; 7]; tm2::game::MAX_CARS_IN_MATCH];
    // Human fire-rate limiter: one shot per 6 game frames
    // per car (the original's fire rate is not yet grounded;
    // see TESTS.md). Without it a held fire button would land
    // 20 shots a second.
    let fire_cooldown = [0u32; 16];
    // Running multi-hit specials, one per car slot
    // (combat::SpecialFx), and Hammerhead mount-armed
    // flags (set when he fires his special, spent by
    // hammerhead_mount_spend on his next collision).
    let special_fx: [Option<tm2::combat::SpecialFx>; 16] = [None; 16];
    let hh_armed = [false; 16];
    let mut pickups = [tm2::combat::new_pickup(tm2::combat::PickupKind::Health, tm2::combat::WeaponKind::None, 0, 0); 8];
    let mut pk: usize = 0;
    while pk < 8 {
        let kind = if pk % 3 == 0 { tm2::combat::PickupKind::Health } else if pk % 3 == 1 { tm2::combat::PickupKind::Turbo } else { tm2::combat::PickupKind::Weapon };
        let weapon = if kind == tm2::combat::PickupKind::Weapon { tm2::combat::WeaponKind::Missiles } else { tm2::combat::WeaponKind::None };
        pickups[pk] = tm2::combat::new_pickup(kind, weapon, (pk as i32 - 4) * 2048, (pk as i32 % 2) * 2048 - 1024);
        pk = pk + 1;
    }
    let mut framebuffer: Vec<u32> = Vec::new();
    let mut i: usize = 0;
    let total = (internal[0] * internal[1]) as usize;
    while i < total {
        framebuffer.push(0);
        i = i + 1;
    }
    let mut present_rgba: Vec<u8> = Vec::new();
    let mut j: usize = 0;
    while j < render::PRESENT_RGBA_LEN {
        present_rgba.push(0);
        j = j + 1;
    }
    let frame: u64 = 0;
        let last_mode = game.mode;
        GameLoop {
            options, state, gpu, clock, bios, spu, game, menu, music, cdda,
            profile, save, saved_profile, turbo_armed, battle, empty_terrain,
            events, ai_cars, weapon_damage, weapon_hits, level_deaths,
            ai_frames, ai_route_chase_frames, ai_falls_by_state,
            ai_route_miss, ai_falls_by_miss, fire_cooldown, special_fx,
            hh_armed, pickups, framebuffer, present_rgba, frame, bundle,
            last_game_frame: false, last_mode,
            last_tick_us: 0,
            frame_time_us: 0,
            last_scene_stats: tm2::camera::SceneStats {
                collected: 0,
                drawn: 0,
                culled_far: 0,
                culled_back: 0,
                culled_screen: 0,
                dropped_cap: 0,
                textured: 0,
                tex_fallback: 0,
            },
            prev_pad_base: [0; 4],
        }
    }

    // One vblank of the match loop, driven by the dev launcher
    // (game_main) or the frame-time harness. Pads come from the
    // host gamepads.
    pub fn step(&mut self) -> bool {
        self.step_inner(None)
    }

    // One vblank of the match loop, driven by game_tick in a
    // package. Player 0's pad is the host's tick input word
    // (keyboard + gamepad(0), with pressed/held bits already
    // synthesised by the host); players 1-3 come from the
    // host gamepads, as in step().
    pub fn step_with_input(&mut self, host_input: u32) -> bool {
        self.step_inner(Some(host_input))
    }

    // Present the current framebuffer to the host (package
    // path only; the dev launcher is headless and never calls
    // this). One draw_image of the 320x240 image over the
    // host's 640x480 tick canvas; the host submits the queued
    // draws after game_tick returns. The conversion reuses the
    // scratch buffer, so this allocates nothing per tick.
    // The frame interval comes from the host tick clock
    // (frame_time_us, set by the host each tick window); the
    // first tick has no previous timestamp and shows 0.0ms.
    // When the backtick stats flag is on, the overlay draws
    // on top of the game image afterwards; when it is off,
    // no extra draw is queued and the frame is byte-identical
    // to before this change.
    pub fn present(&mut self) {
        let now = gamepkg::frame_time_us();
        if self.last_tick_us != 0 && now >= self.last_tick_us {
            self.frame_time_us = now - self.last_tick_us;
        }
        self.last_tick_us = now;
        render::framebuffer_to_rgba(&self.framebuffer, &mut self.present_rgba);
        let _ = gamepkg::draw_image(
            0.0,
            0.0,
            640.0,
            480.0,
            render::PRESENT_WIDTH,
            render::PRESENT_HEIGHT,
            &self.present_rgba,
        );
        if self.state.stats_visible {
            let frame_ms_tenths = (self.frame_time_us / 100) as u32;
            let fps = if self.frame_time_us == 0 {
                0
            } else {
                (1_000_000 / self.frame_time_us) as u32
            };
            let culled = self.last_scene_stats.culled_far
                + self.last_scene_stats.culled_back
                + self.last_scene_stats.culled_screen;
            overlay::draw_overlay(&overlay::OverlayStats {
                frame_ms_tenths,
                fps,
                tris_drawn: self.last_scene_stats.drawn as u32,
                culled: culled as u32,
                frame: self.frame,
                scale: self.state.resolution_scale,
                win_w: self.state.window_width,
                win_h: self.state.window_height,
            });
        }
    }

    // One raw gamepad (op 41) as the port's u32 input word:
    // newly-pressed base bits plus held bits, exactly as the
    // host builds pad 0's word in tick2d.rs
    // __gamepkg_tick_input. Err (no controller, or the dev
    // shim) is an empty pad.
    fn pad_word(&mut self, player: u32) -> u32 {
        let base = match gamepkg::gamepad(player) {
            Ok(pad) => input::gamepad_mask(&pad),
            Err(_) => 0,
        };
        let idx = (player as usize) % 4;
        let prev = self.prev_pad_base[idx];
        self.prev_pad_base[idx] = base;
        (base & !prev) | input::held_bits(base)
    }

    // The four players' input words for this game frame.
    // host_input, when given, is player 0's word straight
    // from the host tick.
    fn read_pads(&mut self, host_input: Option<u32>) -> [u32; 4] {
        let mut inputs = [0u32; 4];
        let mut p: usize = 0;
        while p < 4 {
            if p == 0 {
                if let Some(word) = host_input {
                    inputs[0] = word;
                } else {
                    inputs[0] = self.pad_word(0);
                }
            } else {
                inputs[p] = self.pad_word(p as u32);
            }
            p = p + 1;
        }
        inputs
    }

    // One vblank of the match loop. False when the loop would
    // exit (quit, or the frame budget reached).
    fn step_inner(&mut self, host_input: Option<u32>) -> bool {
        self.last_mode = self.game.mode;
        if self.state.quit {
            return false;
        }
        if self.options.frames != 0 && self.frame >= self.options.frames {
            return false;
        }
        handle_key_events(&mut self.state);
        update_window(&mut self.state);
        if self.state.quit {
            return false;
        }
        audio_tick(&mut self.cdda);
        if self.cdda.is_ended() && self.music.setting == tm2::music::TrackSetting::Disc {
            // A CD track loops (or advances the order
            // position for Next); restart the current track.
            let _ = tm2::music::at_song_end(&mut self.music);
            start_cdda_for_music(&mut self.cdda, &self.music);
        }
        let is_game_frame = self.clock.vblank();
        self.last_game_frame = is_game_frame;
        self.bios.vblank();
        if is_game_frame {
            // Player 0's word is the host tick input in a
            // package (game_tick), or gamepad(0) converted
            // here in the dev launcher; players 1-3 are the
            // host gamepads (op 41, logical player index
            // 0..3). In the dev shim every gamepad is Err,
            // so the masks are 0, as before.
            let inputs = self.read_pads(host_input);
            let pads = input::pads_from_inputs(&inputs);
            let slen = if self.options.scripted_len > self.options.scripted.len() { self.options.scripted.len() } else { self.options.scripted_len };
            let mut pads = input::apply_scripted(pads, &self.options.scripted[0..slen], self.frame);
            if self.game.mode != tm2::game::Mode::Battle {
                let changed = tm2::menu::navigate(&mut self.menu, &pads[0]);
                let _ = changed;
                self.game.mode = self.menu.screen;
                if self.game.mode == tm2::game::Mode::Battle {
                    self.game.selected_car = self.menu.car;
                    self.game.selected_arena = self.menu.arena;
                    self.game.vehicle_count = match_vehicle_count(self.game.players, self.options.ai_extra, self.options.all_ai);
                    // Human slots are the first `players`
                    // vehicles; the rest are AI (see the
                    // skip_menu branch above).
                    let mut hv: usize = 0;
                    while hv < self.game.vehicle_count {
                        self.game.vehicles[hv].is_human = hv < self.game.players;
                        hv = hv + 1;
                    }
                    // The self.menu-selected car becomes the
                    // physics car (slot 0) and the AI spawn
                    // records follow the slots' cars.
                    apply_selected_car(&mut self.game, &mut self.ai_cars);
                    if self.options.dev_car >= 0 {
                        tm2::game::assign_dev_car(&mut self.game.vehicles, self.game.vehicle_count, self.options.dev_car as usize);
                    }
                    seed_dev_weapon(&mut self.game.vehicles, self.options.dev_weapon);
                    self.battle = tm2::battlematch::new_match(self.game.vehicle_count);
                    self.events = tm2::events::new_arena_events(self.game.selected_arena);
                    tm2::music::play_arena(&mut self.music, self.game.selected_arena);
                    start_cdda_for_music(&mut self.cdda, &self.music);
                    if self.bundle.is_none() {
                        self.bundle = bundle_from_host(self.game.selected_arena, self.game.selected_car);
                    }
                    if let Some(b) = self.bundle.as_ref() {
                        place_vehicles_on_routes(&mut self.game.vehicles, self.game.vehicle_count, &b.terrain);
                    }
                    self.battle.phase = tm2::battlematch::MatchPhase::Battle;
                }
            }
            // The terrain for this frame: the self.bundle's once
            // loaded, the empty fallback before that.
            let terrain: &tm2::terrain::Terrain = match self.bundle.as_ref() {
                Some(b) => &b.terrain,
                None => &self.empty_terrain,
            };
            if self.game.mode == tm2::game::Mode::Battle {
                if self.options.demo_drive {
                    // Split-screen demo: drive every human car
                    // with the autopilot pad (see input.rs). A
                    // car far from every route point (driven
                    // off the arena) steers to its nearest
                    // route point instead of its opponent, or
                    // it would never come back.
                    let mut dp: usize = 0;
                    while dp < self.game.players {
                        let mut goal = [0i32; 3];
                        let mut has_goal = false;
                        if let Some(t) = tm2::combat::nearest_opponent(&self.game.vehicles, self.game.vehicle_count, dp) {
                            goal = self.game.vehicles[t].position;
                            has_goal = true;
                        }
                        let mut ri: usize = 0;
                        let mut best_r: i64 = -1;
                        let mut best_p = [0i32; 3];
                        while ri < terrain.route_count {
                            let rp = terrain.routes[ri];
                            let rdx = rp.x - self.game.vehicles[dp].position[0];
                            let rdz = rp.z - self.game.vehicles[dp].position[2];
                            let rd2 = rdx as i64 * rdx as i64 + rdz as i64 * rdz as i64;
                            if best_r < 0 || rd2 < best_r {
                                best_r = rd2;
                                best_p = [rp.x, 0, rp.z];
                            }
                            ri = ri + 1;
                        }
                        if best_r > 3000 * 3000 {
                            goal = best_p;
                            has_goal = true;
                        }
                        if has_goal {
                            pads[dp] = input::demo_drive_pad(self.game.vehicles[dp].position, self.game.vehicles[dp].heading, goal);
                        }
                        dp = dp + 1;
                    }
                }
                let mut was_alive = [false; 16];
                let mut v: usize = 0;
                while v < self.game.vehicle_count {
                    was_alive[v] = self.game.vehicles[v].alive;
                    v = v + 1;
                }
                let mut v2: usize = 0;
                while v2 < self.game.vehicle_count {
                    if v2 < self.game.players {
                        let pv = pads[v2 % 4];
                        let vaccel = if pv.accelerate { 4096 } else if pv.brake { -4096 } else { 0 };
                        let vsteer = if pv.steer_left { -4096 } else if pv.steer_right { 4096 } else { 0 };
                        tm2::game::vehicle_step(&mut self.game.vehicles[v2], vaccel, vsteer, pv.turbo, pv.tight_turn);
                        // Human weapons: A the machine gun, B the
                        // fire action. B is the special weapon in
                        // retail (bindings.c action 0x1F, "the
                        // special weapon", L2 in Standard; OPTIONS.md
                        // and RUNTIME.md agree, keyboard Left Shift):
                        // when a special charge is held, B fires the
                        // special (try_fire_special, weaponFireSpecial
                        // 80105A7C); when no charge is held it fires
                        // the pickup weapon instead, as the AI's fire
                        // decision does (CUSTOM_BATTLE.md: a level
                        // that is not a special "clears the special
                        // fire bit, fires the pickup weapon instead").
                        // The special's damage goes through the same
                        // modifiers as any weapon hit, to the nearest
                        // opponent within machine-gun range (4096):
                        // the port has no per-special range table, so
                        // specials are close-range here. The charge is
                        // spent at the fire even with no target in
                        // range, as retail spends the round when the
                        // shot is fired, hit or miss.
                        if self.fire_cooldown[v2] > 0 {
                            self.fire_cooldown[v2] = self.fire_cooldown[v2] - 1;
                        }
                        let mut special_fired = false;
                        if pv.fire_weapon && self.fire_cooldown[v2] == 0 {
                            // Twister fires free while his tornado
                            // (a running SpecialFx) is active.
                            let twister_free = self.game.vehicles[v2].car == 8 && self.special_fx[v2].is_some();
                            let fired = if twister_free {
                                tm2::combat::try_fire_special_free(&mut self.game.vehicles[v2])
                            } else {
                                tm2::combat::try_fire_special(&mut self.game.vehicles[v2])
                            };
                            if let Some(dmg) = fired {
                                special_fired = true;
                                self.fire_cooldown[v2] = 6;
                                // Hammerhead's mount is armed at
                                // fire; the charge is spent on his
                                // next collision (see below).
                                if self.game.vehicles[v2].car == 0 {
                                    self.hh_armed[v2] = true;
                                }
                                if let Some(t) = tm2::combat::nearest_opponent(&self.game.vehicles, self.game.vehicle_count, v2) {
                                    // Axel's special hits every car
                                    // within 800, not one target.
                                    if self.game.vehicles[v2].car == 9 {
                                        let mut o: usize = 0;
                                        while o < self.game.vehicle_count {
                                            if o != v2 && self.game.vehicles[o].alive {
                                                let dx = self.game.vehicles[o].position[0] - self.game.vehicles[v2].position[0];
                                                let dz = self.game.vehicles[o].position[2] - self.game.vehicles[v2].position[2];
                                                if dx * dx + dz * dz <= 800 * 800 {
                                                    let attacker = self.game.vehicles[v2];
                                                    let dealt = if ai_victim_damageable(&self.ai_cars, o, &self.game.vehicles) { tm2::combat::apply_damage_modifiers(dmg, &attacker, &self.game.vehicles[o]) } else { 0 };
                                                    if dealt > 0 {
                                                        tm2::game::damage(&mut self.game.vehicles[o], dealt);
                                                        self.game.vehicles[o].last_attacker = v2 as i32;
                                                        self.weapon_damage[v2] = self.weapon_damage[v2] + dealt;
                                                        self.weapon_hits[v2] = self.weapon_hits[v2] + 1;
                                                        if o >= self.game.players {
                                                            tm2::ai::ai_take_damage(&mut self.ai_cars[o], dealt);
                                                        }
                                                    }
                                                }
                                            }
                                            o = o + 1;
                                        }
                                    } else if let Some(fx) = tm2::combat::start_special_fx(self.game.vehicles[v2].car, t as i32) {
                                        // Multi-hit special: the fx
                                        // applies its hits over the
                                        // next frames (see the fx
                                        // tick below); nothing lands
                                        // now.
                                        self.special_fx[v2] = Some(fx);
                                    } else {
                                        let dx = self.game.vehicles[t].position[0] - self.game.vehicles[v2].position[0];
                                        let dz = self.game.vehicles[t].position[2] - self.game.vehicles[v2].position[2];
                                        if dx * dx + dz * dz <= 4096 * 4096 {
                                            let attacker = self.game.vehicles[v2];
                                            let dealt = if ai_victim_damageable(&self.ai_cars, t, &self.game.vehicles) { tm2::combat::apply_damage_modifiers(dmg, &attacker, &self.game.vehicles[t]) } else { 0 };
                                            if dealt > 0 {
                                                tm2::game::damage(&mut self.game.vehicles[t], dealt);
                                                self.game.vehicles[t].last_attacker = v2 as i32;
                                                self.weapon_damage[v2] = self.weapon_damage[v2] + dealt;
                                                self.weapon_hits[v2] = self.weapon_hits[v2] + 1;
                                                if t >= self.game.players {
                                                    tm2::ai::ai_take_damage(&mut self.ai_cars[t], dealt);
                                                }
                                                // Shadow's splash:
                                                // every other living
                                                // car nearby takes
                                                // 25 - d/4.
                                                if self.game.vehicles[v2].car == 11 {
                                                    let mut o: usize = 0;
                                                    while o < self.game.vehicle_count {
                                                        if o != v2 && o != t && self.game.vehicles[o].alive {
                                                            let sx = self.game.vehicles[o].position[0] - self.game.vehicles[v2].position[0];
                                                            let sz = self.game.vehicles[o].position[2] - self.game.vehicles[v2].position[2];
                                                            let sdist = tm2::combat::isqrt((sx as i64 * sx as i64 + sz as i64 * sz as i64) as u32);
                                                            let splash = tm2::combat::shadow_splash_damage(sdist as i32);
                                                            if splash > 0 {
                                                                let sdealt = if ai_victim_damageable(&self.ai_cars, o, &self.game.vehicles) { tm2::combat::apply_damage_modifiers(splash, &attacker, &self.game.vehicles[o]) } else { 0 };
                                                                if sdealt > 0 {
                                                                    tm2::game::damage(&mut self.game.vehicles[o], sdealt);
                                                                    self.game.vehicles[o].last_attacker = v2 as i32;
                                                                    self.weapon_damage[v2] = self.weapon_damage[v2] + sdealt;
                                                                    self.weapon_hits[v2] = self.weapon_hits[v2] + 1;
                                                                    if o >= self.game.players {
                                                                        tm2::ai::ai_take_damage(&mut self.ai_cars[o], sdealt);
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        o = o + 1;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        if (pv.fire_weapon || pv.machine_gun) && self.fire_cooldown[v2] == 0 && !special_fired {
                            let kind = if pv.fire_weapon { tm2::combat::weapon_kind_from_u32(self.game.vehicles[v2].weapon) } else { tm2::combat::WeaponKind::MachineGun };
                            if kind == tm2::combat::WeaponKind::RemoteBomb {
                                // Remote bombs do not aim: firing
                                // places the bomb, firing again
                                // detonates it (fire_remote_bomb).
                                // The round is spent on the
                                // detonation, refunded on placement.
                                if tm2::combat::consume_ammo(&mut self.game.vehicles[v2], kind) {
                                    let mut dealt = [0i32; tm2::game::MAX_CARS_IN_MATCH];
                                    let mut dmg_ok = [true; tm2::game::MAX_CARS_IN_MATCH];
                                    let mut o: usize = 0;
                                    while o < self.game.vehicle_count {
                                        dmg_ok[o] = ai_victim_damageable(&self.ai_cars, o, &self.game.vehicles);
                                        o = o + 1;
                                    }
                                    let total = tm2::combat::fire_remote_bomb(&mut self.game.vehicles, self.game.vehicle_count, v2, &mut dealt, &dmg_ok);
                                    if total > 0 {
                                        self.fire_cooldown[v2] = 6;
                                        let mut o2: usize = 0;
                                        while o2 < self.game.vehicle_count {
                                            if dealt[o2] > 0 {
                                                self.game.vehicles[o2].last_attacker = v2 as i32;
                                                self.weapon_damage[v2] = self.weapon_damage[v2] + dealt[o2];
                                                self.weapon_hits[v2] = self.weapon_hits[v2] + 1;
                                                if o2 >= self.game.players {
                                                    tm2::ai::ai_take_damage(&mut self.ai_cars[o2], dealt[o2]);
                                                }
                                            }
                                            o2 = o2 + 1;
                                        }
                                    }
                                }
                            } else if let Some(t) = tm2::combat::nearest_opponent(&self.game.vehicles, self.game.vehicle_count, v2) {
                                // Ammo: the machine gun is infinite;
                                // other weapons need a round (retail
                                // weapon_select.c: ammo[kind] <= 0
                                // cannot fire). The round is spent when
                                // the shot is fired, hit or miss -
                                // retail launches the projectile.
                                if tm2::combat::consume_ammo(&mut self.game.vehicles[v2], kind) {
                                    // Mega Napalm is consumed by the
                                    // shot (weapon_launch.c), hit or
                                    // miss, gated or not.
                                    let mega = kind == tm2::combat::WeaponKind::Napalm;
                                    if ai_victim_damageable(&self.ai_cars, t, &self.game.vehicles) {
                                        let attacker = self.game.vehicles[v2];
                                        let dealt = tm2::combat::fire_weapon(&attacker, &mut self.game.vehicles[t], kind);
                                        if dealt > 0 {
                                            self.game.vehicles[t].last_attacker = v2 as i32;
                                            self.fire_cooldown[v2] = 6;
                                            self.weapon_damage[v2] = self.weapon_damage[v2] + dealt;
                                            self.weapon_hits[v2] = self.weapon_hits[v2] + 1;
                                            if t >= self.game.players {
                                                tm2::ai::ai_take_damage(&mut self.ai_cars[t], dealt);
                                            }
                                        }
                                    }
                                    if mega {
                                        self.game.vehicles[v2].mega_napalm = false;
                                    }
                                }
                            }
                        }
                    } else {
                        // AI ammo resets to 1 of each weapon every
                        // tick (weaponTick 8010388C), so AI cars
                        // never run out; the reset runs before the
                        // fire, as in retail.
                        tm2::combat::ai_ammo_reset(&mut self.game.vehicles[v2]);
                        let routes_slice = &terrain.routes[0..terrain.route_count];
                        let fired = tm2::ai::ai_step(&mut self.ai_cars[v2], routes_slice, terrain.route_count, &terrain.grp, self.game.selected_arena + 1, 0, &self.game.vehicles, self.game.vehicle_count, v2);
                        // AI self.state histogram (fall-rate work).
                        let si = match self.ai_cars[v2].state {
                            tm2::ai::AiState::Route => 0,
                            tm2::ai::AiState::Chase => 1,
                            tm2::ai::AiState::Wait => 2,
                            tm2::ai::AiState::Dead => 3,
                        };
                        self.ai_frames[v2][si] = self.ai_frames[v2][si] + 1;
                        if self.ai_cars[v2].route_chase {
                            self.ai_route_chase_frames[v2] = self.ai_route_chase_frames[v2] + 1;
                        }
                        if si == 1 {
                            self.ai_route_miss[v2][self.ai_cars[v2].route_miss as usize] = self.ai_route_miss[v2][self.ai_cars[v2].route_miss as usize] + 1;
                        }
                        // The steering goal comes from ai_step: the
                        // target when chasing, the route node (via
                        // the +42 turn range) when routing, and away
                        // from the target when fleeing. Steering is
                        // heading-based now (ai::steer_toward_goal):
                        // the old x-only rule ignored the goal's z.
                        let steer = tm2::ai::steer_toward_goal(self.game.vehicles[v2].heading, self.game.vehicles[v2].position, self.ai_cars[v2].goal);
                        tm2::game::vehicle_step(&mut self.game.vehicles[v2], 4096, steer, false, false);
                        if fired && self.ai_cars[v2].target >= 0 {
                            let t = self.ai_cars[v2].target as usize;
                            if tm2::combat::consume_ammo(&mut self.game.vehicles[v2], tm2::combat::WeaponKind::Missiles) {
                                if ai_victim_damageable(&self.ai_cars, t, &self.game.vehicles) {
                                    let attacker = self.game.vehicles[v2];
                                    let dealt = tm2::combat::fire_weapon(&attacker, &mut self.game.vehicles[t], tm2::combat::WeaponKind::Missiles);
                                    if dealt > 0 {
                                        self.game.vehicles[t].last_attacker = v2 as i32;
                                        self.weapon_damage[v2] = self.weapon_damage[v2] + dealt;
                                        self.weapon_hits[v2] = self.weapon_hits[v2] + 1;
                                        if t >= self.game.players {
                                            tm2::ai::ai_take_damage(&mut self.ai_cars[t], dealt);
                                        }
                                    }
                                }
                            }
                        }
                    }
                    v2 = v2 + 1;
                }
                // Special recharge and the energy-shield timer
                // run once per self.game self.frame for every car
                // (weaponTick 8010388C).
                let mut sv: usize = 0;
                while sv < self.game.vehicle_count {
                    tm2::combat::special_tick(&mut self.game.vehicles[sv]);
                    tm2::combat::shield_tick(&mut self.game.vehicles[sv]);
                    sv = sv + 1;
                }
                // Running multi-hit specials land their hits
                // here. A hit goes through the same modifiers
                // as any weapon hit, to the fx's locked target;
                // the fx is dropped when its target or its
                // firer is dead, or when its hits are spent.
                let mut fx_slot: usize = 0;
                while fx_slot < self.game.vehicle_count {
                    if let Some(fx) = &mut self.special_fx[fx_slot] {
                        let target = fx.target as usize;
                        if !self.game.vehicles[fx_slot].alive || target >= self.game.vehicle_count || !self.game.vehicles[target].alive {
                            self.special_fx[fx_slot] = None;
                        } else if let Some(dmg) = tm2::combat::special_fx_next_hit(fx) {
                            let attacker = self.game.vehicles[fx_slot];
                            let dealt = if ai_victim_damageable(&self.ai_cars, target, &self.game.vehicles) { tm2::combat::apply_damage_modifiers(dmg, &attacker, &self.game.vehicles[target]) } else { 0 };
                            if dealt > 0 {
                                tm2::game::damage(&mut self.game.vehicles[target], dealt);
                                self.game.vehicles[target].last_attacker = fx_slot as i32;
                                self.weapon_damage[fx_slot] = self.weapon_damage[fx_slot] + dealt;
                                self.weapon_hits[fx_slot] = self.weapon_hits[fx_slot] + 1;
                                if target >= self.game.players {
                                    tm2::ai::ai_take_damage(&mut self.ai_cars[target], dealt);
                                }
                            }
                            if tm2::combat::special_fx_done(fx) {
                                self.special_fx[fx_slot] = None;
                            }
                        }
                    }
                    fx_slot = fx_slot + 1;
                }
                let mut c: usize = 0;
                while c < self.game.vehicle_count {
                    let mut d: usize = c + 1;
                    while d < self.game.vehicle_count {
                        let c_ok = ai_victim_damageable(&self.ai_cars, c, &self.game.vehicles);
                        let d_ok = ai_victim_damageable(&self.ai_cars, d, &self.game.vehicles);
                        let (left, right) = self.game.vehicles.split_at_mut(d);
                        if tm2::combat::collide_vehicles(&mut left[c], &mut right[0], c_ok, d_ok) {
                            left[c].last_attacker = d as i32;
                            right[0].last_attacker = c as i32;
                            // Hammerhead's mount spend (800E6D14):
                            // a collision while his mount is armed
                            // spends the charge his fire refunded.
                            if left[c].car == 0 && self.hh_armed[c] && tm2::combat::hammerhead_mount_spend(&mut left[c]) {
                                self.hh_armed[c] = false;
                            }
                            if right[0].car == 0 && self.hh_armed[d] && tm2::combat::hammerhead_mount_spend(&mut right[0]) {
                                self.hh_armed[d] = false;
                            }
                        }
                        d = d + 1;
                    }
                    c = c + 1;
                }
                let mut p: usize = 0;
                while p < 8 {
                    tm2::combat::pickup_tick(&mut self.pickups[p]);
                    let mut v3: usize = 0;
                    while v3 < self.game.vehicle_count {
                        let _ = tm2::combat::collect_pickup(&mut self.game.vehicles[v3], &mut self.pickups[p]);
                        v3 = v3 + 1;
                    }
                    p = p + 1;
                }
                // Top-speed and turbo-emptied feats, per the
                // feat hook: speed within 2 of the cap counts
                // (drag oscillates the stored speed 94-96 at the
                // 96 cap). Hammerhead is car index 0 in the
                // port's car order: the car-select order [HH,
                // OT, WH, MG, PV, TH, SP, RK, IR, AX, FL, HS,
                // ST, MN, BB], the same order as every per-car
                // stat table (self.game.rs, combat.rs, ai.rs). The
                // old comment's "(Axel 0, Grasshopper 1)" came
                // from the stale self.game.rs CAR_NAMES table, fixed
                // to the car-select order in this change.
                let mut f: usize = 0;
                while f < self.game.players {
                    let fv = self.game.vehicles[f];
                    if fv.alive && fv.speed > 0 && fv.speed >= tm2::game::top_speed(fv.car) - 2 {
                        tm2::profile::feat_set(&mut self.profile, tm2::profile::FLAG_TOP_SPEED);
                        if fv.car == 0 {
                            tm2::profile::feat_set(&mut self.profile, tm2::profile::FLAG_TOP_SPEED_HAMMERHEAD);
                        }
                    }
                    if fv.turbo >= 3 {
                        self.turbo_armed[f] = true;
                    } else if fv.turbo <= 0 && self.turbo_armed[f] {
                        self.turbo_armed[f] = false;
                        tm2::profile::feat_set(&mut self.profile, tm2::profile::FLAG_TURBO_EMPTIED);
                    }
                    f = f + 1;
                }
                // Arena self.events run once per self.game self.frame. The LA
                // quake starts at 30 seconds of match time here;
                // the original trigger is in the EXE event code
                // and the schedule comes from the EXE (see
                // events::load_quake_schedule, exercised by the
                // dev launcher --render command with real data).
                if self.events.frame == 600 && self.events.arena == 0 {
                    tm2::events::start_la_quake(&mut self.events);
                }
                let shake = tm2::events::events_step(&mut self.events);
                ground_follow(&mut self.game.vehicles, self.game.vehicle_count, terrain, &mut self.events, tm2::fall::level_id(self.game.selected_arena), self.game.players);
                // Body pose (pitch/roll from the wheel heights,
                // cornering lean) is computed once per self.game
                // self.frame from the settled positions (body.rs).
                tm2::body::update_body_poses(&mut self.game.vehicles, self.game.vehicle_count, terrain);
                // Deaths are recorded here, AFTER ground_follow:
                // combat kills happen before it, but hazard,
                // fall and drowning deaths happen inside it.
                // The loop used to sit before ground_follow, so
                // those deaths were never seen: was_alive was
                // already false by the next self.frame's capture and
                // the match ended with a loss but no death
                // recorded (found by the 9000f FREEWAY menudemo,
                // where the UP-held player drove off the edge
                // and the match ended 0-0 with 4 losses).
                // match_step runs after the loop, as before, so
                // a kill with lives left still respawns before
                // the round-end check.
                let mut k: usize = 0;
                while k < self.game.vehicle_count {
                    if was_alive[k] && !self.game.vehicles[k].alive {
                        if self.game.vehicles[k].died_by_level {
                            // Fell off the map or drowned: retail
                            // records killer -1, so no car is
                            // credited a kill for it.
                            tm2::battlematch::record_level_death(&mut self.battle, k, &mut self.game.vehicles);
                            self.level_deaths[k] = self.level_deaths[k] + 1;
                            if k >= self.game.players {
                                let si = match self.ai_cars[k].state {
                                    tm2::ai::AiState::Route => 0,
                                    tm2::ai::AiState::Chase => 1,
                                    tm2::ai::AiState::Wait => 2,
                                    tm2::ai::AiState::Dead => 3,
                                };
                                self.ai_falls_by_state[k][si] = self.ai_falls_by_state[k][si] + 1;
                                if si == 1 {
                                    self.ai_falls_by_miss[k][self.ai_cars[k].route_miss as usize] = self.ai_falls_by_miss[k][self.ai_cars[k].route_miss as usize] + 1;
                                }
                            }
                        } else {
                            let killer = if self.game.vehicles[k].last_attacker >= 0 { self.game.vehicles[k].last_attacker as usize } else if k == 0 { 1 } else { 0 };
                            tm2::battlematch::record_kill(&mut self.battle, killer, k, &mut self.game.vehicles);
                            if killer < self.game.players {
                                tm2::profile::feat_add(&mut self.profile, tm2::profile::FEAT_KILLS, 1);
                            }
                        }
                        if k < self.game.players {
                            tm2::profile::feat_add(&mut self.profile, tm2::profile::FEAT_DEATHS, 1);
                        }
                    }
                    k = k + 1;
                }
                tm2::battlematch::match_step(&mut self.battle, &self.game.vehicles, self.game.vehicle_count);
                let _ = shake;
                if self.battle.phase == tm2::battlematch::MatchPhase::MatchEnd {
                    tm2::profile::add_seconds(&mut self.profile, (self.game.tick_count / 20) as u32);
                    if self.battle.winner >= 0 && (self.battle.winner as usize) < self.game.players {
                        self.profile.tournaments_won = self.profile.tournaments_won + 1;
                        tm2::profile::feat_set(&mut self.profile, tm2::profile::FLAG_TOURNAMENT_WON);
                        self.save.wins = self.save.wins + 1;
                    } else {
                        self.save.losses = self.save.losses + 1;
                    }
                    self.saved_profile = tm2::profile::serialize_profile(&self.profile);
                    let _ = store_save_to_host(&self.save, &self.saved_profile);
                    // The self.menu must show Results too: self.game.mode is
                    // copied from self.menu.screen every self.frame, and if
                    // the self.menu still says Battle the match restarts
                    // immediately (and the loss is counted again).
                    self.menu.screen = tm2::game::Mode::Results;
                    self.game.mode = tm2::game::Mode::Results;
                }
            }
            self.game.tick_count = self.game.tick_count + 1;
            self.gpu.clear_display(0);
            // Fresh scene stats for this frame; the overlay sums
            // them over the viewports below.
            self.last_scene_stats = tm2::camera::SceneStats {
                collected: 0,
                drawn: 0,
                culled_far: 0,
                culled_back: 0,
                culled_screen: 0,
                dropped_cap: 0,
                textured: 0,
                tex_fallback: 0,
            };
            let views = tm2::views::views_for_frame(self.game.players, self.frame);
            let mut p: usize = 0;
            while p < self.game.players {
                let arena_set = match self.bundle.as_ref() {
                    Some(b) => Some(tm2::camera::MeshSet { meshes: &b.arena_scene.meshes[0..b.arena_scene.mesh_count], data: &b.arena_bytes }),
                    None => None,
                };
                let car_set = match self.bundle.as_ref() {
                    Some(b) => Some(tm2::camera::MeshSet { meshes: &b.car_scene.meshes[0..b.car_scene.mesh_count], data: &b.car_bytes }),
                    None => None,
                };
                let textures = match self.bundle.as_ref() {
                    Some(b) => Some(&b.textures),
                    None => None,
                };
                let stats = draw_viewport_ex(&mut self.gpu, views[p].viewport, &self.game.vehicles, self.game.vehicle_count, p, terrain, self.events.shake, arena_set, car_set, textures);
                self.last_scene_stats.collected = self.last_scene_stats.collected + stats.collected;
                self.last_scene_stats.drawn = self.last_scene_stats.drawn + stats.drawn;
                self.last_scene_stats.culled_far = self.last_scene_stats.culled_far + stats.culled_far;
                self.last_scene_stats.culled_back = self.last_scene_stats.culled_back + stats.culled_back;
                self.last_scene_stats.culled_screen = self.last_scene_stats.culled_screen + stats.culled_screen;
                self.last_scene_stats.dropped_cap = self.last_scene_stats.dropped_cap + stats.dropped_cap;
                self.last_scene_stats.textured = self.last_scene_stats.textured + stats.textured;
                self.last_scene_stats.tex_fallback = self.last_scene_stats.tex_fallback + stats.tex_fallback;
                let ai_n = if self.game.vehicle_count > self.game.players { self.game.vehicle_count - self.game.players } else { 0 };
                let ui_assets = match self.bundle.as_ref() {
                    Some(b) => b.ui.as_ref(),
                    None => None,
                };
                let _hud_text = draw_hud(&mut self.gpu, views[p].viewport, p, &self.game.vehicles, self.game.players, ai_n, self.frame, ui_assets);
                p = p + 1;
            }
            self.gpu.present_to_rgba(&mut self.framebuffer);
            let _ = self.spu.active_voices();
        }
        self.state.tick = self.state.tick.wrapping_add(1);
        self.state.frame = self.state.frame.wrapping_add(1);
        self.frame = self.frame + 1;
        true
    }

    pub fn finish(self) -> GameSummary {
    let _ = self.framebuffer;
    // Store the session once more on exit, so a quit
    // mid-match still keeps the wins/losses so far.
    let _ = store_save_to_host(&self.save, &self.saved_profile);
    let _ = self.music.current;
    let mut positions = [[0i32; 3]; tm2::game::MAX_CARS_IN_MATCH];
    let mut health = [0i32; tm2::game::MAX_CARS_IN_MATCH];
    let mut speeds = [0i32; tm2::game::MAX_CARS_IN_MATCH];
    let mut vi: usize = 0;
    while vi < self.game.vehicle_count && vi < positions.len() {
        positions[vi] = self.game.vehicles[vi].position;
        health[vi] = self.game.vehicles[vi].health;
        speeds[vi] = self.game.vehicles[vi].speed;
        vi = vi + 1;
    }
    GameSummary {
        exit_code: 0,
        mode: self.game.mode,
        phase: self.battle.phase,
        winner: self.battle.winner,
        kills: self.battle.kills,
        deaths: self.battle.deaths,
        level_deaths: self.level_deaths,
        ai_frames: self.ai_frames,
        ai_route_chase_frames: self.ai_route_chase_frames,
        ai_falls_by_state: self.ai_falls_by_state,
        ai_route_miss: self.ai_route_miss,
        ai_falls_by_miss: self.ai_falls_by_miss,
        lives: self.battle.lives,
        wins: self.save.wins,
        losses: self.save.losses,
        positions: positions,
        health: health,
        speeds: speeds,
        weapon_damage: self.weapon_damage,
        weapon_hits: self.weapon_hits,
    }
    }

    // Mode at the start of the last step (the segment the
    // frame's work belongs to; a transition frame is tagged
    // with the mode it started in).
    pub fn mode(&self) -> tm2::game::Mode { self.last_mode }
    pub fn current_mode(&self) -> tm2::game::Mode { self.game.mode }
    pub fn phase(&self) -> tm2::battlematch::MatchPhase { self.battle.phase }
    pub fn frame(&self) -> u64 { self.frame }
    pub fn last_game_frame(&self) -> bool { self.last_game_frame }
    pub fn players(&self) -> usize { self.game.players }
    pub fn selected_arena(&self) -> usize { self.game.selected_arena }
    pub fn winner(&self) -> i32 { self.battle.winner }
    pub fn alive_count(&self) -> usize {
        let mut n: usize = 0;
        let mut i: usize = 0;
        while i < self.game.vehicle_count {
            if self.game.vehicles[i].alive { n = n + 1; }
            i = i + 1;
        }
        n
    }
}

pub fn game_main_with_bundle(options: &LaunchOptions, bundle: Option<ArenaBundle>) -> GameSummary {
    let mut lo = GameLoop::new(options, bundle);
    while lo.step() {
    }
    lo.finish()
}

