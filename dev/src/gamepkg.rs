// Local dev-harness shim matching GamePKG 0.4.2 native-services `client.rs` surface.
// NEVER packaged inside twisted-metal-2/ (only used by dev/ tests and tm2-dev).

use std::cell::RefCell;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug)]
pub struct Grant {
    pub id: u64,
    pub kind: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct WindowState {
    pub width: u32,
    pub height: u32,
    pub fullscreen: bool,
    pub focused: bool,
    pub closed: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct InputEvent {
    pub device: u64,
    pub timestamp_ns: u64,
    pub kind: u32,
    pub code: u32,
    pub x: f32,
    pub y: f32,
    pub contact: u64,
}

#[derive(Clone, Copy, Debug)]
pub struct Gamepad {
    pub device: u64,
    pub timestamp_ns: u64,
    pub buttons: u32,
    pub left_x: i16,
    pub left_y: i16,
    pub right_x: i16,
    pub right_y: i16,
    pub left_trigger: u16,
    pub right_trigger: u16,
}

#[derive(Clone, Copy, Debug)]
pub struct LaunchSettings {
    pub render_scale: Option<u8>,
    pub fullscreen: Option<bool>,
    pub widescreen: Option<bool>,
    pub antialiasing: Option<u8>,
}

#[derive(Clone, Copy, Debug)]
pub struct ImageDraw {
    pub image: u64,
    pub rect: [f32; 4],
    pub linear: bool,
    pub shader: Option<u32>,
}

struct RomSlot {
    file: File,
    size: u64,
    start: u64,
    len: u64,
}

struct DevHost {
    rom_path: Option<PathBuf>,
    rom_size: u64,
    views: Vec<Option<RomSlot>>,
    events: Vec<InputEvent>,
    gamepads: [Gamepad; 2],
}

fn empty_gamepad() -> Gamepad {
    Gamepad {
        device: 0,
        timestamp_ns: 0,
        buttons: 0,
        left_x: 0,
        left_y: 0,
        right_x: 0,
        right_y: 0,
        left_trigger: 0,
        right_trigger: 0,
    }
}

thread_local! {
    static HOST: RefCell<DevHost> = RefCell::new(DevHost {
        rom_path: None,
        rom_size: 0,
        views: Vec::new(),
        events: Vec::new(),
        gamepads: [empty_gamepad(), empty_gamepad()],
    });
}

pub fn dev_push_key(code: u32, down: bool) {
    HOST.with(|h| {
        h.borrow_mut().events.push(InputEvent {
            device: 1,
            timestamp_ns: 0,
            kind: if down { 1 } else { 2 },
            code,
            x: 0.0,
            y: 0.0,
            contact: 0,
        });
    });
}

pub fn dev_set_gamepad(player: usize, gp: Gamepad) {
    HOST.with(|h| {
        if player < 2 {
            h.borrow_mut().gamepads[player] = gp;
        }
    });
}

pub fn dev_set_rom(path: PathBuf) -> Result<u64, String> {
    let meta = std::fs::metadata(&path).map_err(|e| format!("stat {}: {}", path.display(), e))?;
    let sz = meta.len();
    HOST.with(|h| {
        let mut h = h.borrow_mut();
        h.rom_path = Some(path);
        h.rom_size = sz;
        h.views.clear();
    });
    Ok(sz)
}

pub fn grants() -> Result<Vec<Grant>, i32> {
    HOST.with(|h| {
        let h = h.borrow();
        let mut out = Vec::new();
        if h.rom_path.is_some() {
            out.push(Grant { id: 100, kind: 3 });
        }
        Ok(out)
    })
}

pub fn file_size(handle: u64) -> Result<u64, i32> {
    HOST.with(|h| {
        let h = h.borrow();
        if handle == 100 && h.rom_path.is_some() {
            return Ok(h.rom_size);
        }
        let idx = handle.saturating_sub(200) as usize;
        if let Some(Some(slot)) = h.views.get(idx) {
            return Ok(slot.len);
        }
        Err(-1)
    })
}

pub fn file_rom_view(grant: u64, start: u64, length: u64) -> Result<u64, i32> {
    HOST.with(|h| {
        let mut h = h.borrow_mut();
        if grant != 100 {
            return Err(-1);
        }
        let path = h.rom_path.clone().ok_or(-1)?;
        if start.saturating_add(length) > h.rom_size {
            return Err(-1);
        }
        let file = File::open(path).map_err(|_| -2)?;
        let rom_size = h.rom_size;
        let id = 200u64 + (h.views.len() as u64);
        h.views.push(Some(RomSlot {
            file,
            size: rom_size,
            start,
            len: length,
        }));
        Ok(id)
    })
}

pub fn file_read(handle: u64, offset: u64, reply: &mut [u8]) -> Result<usize, i32> {
    HOST.with(|h| {
        let mut h = h.borrow_mut();
        let idx = handle.saturating_sub(200) as usize;
        let slot = h.views.get_mut(idx).and_then(|s| s.as_mut()).ok_or(-1)?;
        if offset >= slot.len {
            return Ok(0);
        }
        let avail = (slot.len - offset).min(reply.len() as u64) as usize;
        let abs = slot.start + offset;
        if abs + (avail as u64) > slot.size {
            return Err(-1);
        }
        slot.file.seek(SeekFrom::Start(abs)).map_err(|_| -2)?;
        let mut total = 0usize;
        while total < avail {
            let n = slot.file.read(&mut reply[total..avail]).map_err(|_| -2)?;
            if n == 0 {
                break;
            }
            total += n;
        }
        Ok(total)
    })
}

pub fn file_close(handle: u64) -> Result<(), i32> {
    HOST.with(|h| {
        let mut h = h.borrow_mut();
        let idx = handle.saturating_sub(200) as usize;
        if let Some(slot) = h.views.get_mut(idx) {
            *slot = None;
        }
        Ok(())
    })
}

pub fn file_open(_grant: u64, _writable: bool, _name: &str) -> Result<u64, i32> { Err(-1) }
pub fn file_open_existing(_grant: u64, _name: &str) -> Result<u64, i32> { Err(-1) }
pub fn file_write(_handle: u64, _offset: u64, _bytes: &[u8]) -> Result<(), i32> { Err(-1) }
pub fn file_sync(_handle: u64) -> Result<(), i32> { Err(-1) }
pub fn file_replace(_grant: u64, _src: &str, _dst: &str, _overwrite: bool) -> Result<(), i32> { Err(-1) }

pub fn launch_settings() -> Result<LaunchSettings, i32> {
    Ok(LaunchSettings {
        render_scale: Some(2),
        fullscreen: Some(false),
        widescreen: Some(false),
        antialiasing: Some(0),
    })
}

pub fn window_state() -> Result<WindowState, i32> {
    Ok(WindowState {
        width: 1280,
        height: 960,
        fullscreen: false,
        focused: true,
        closed: false,
    })
}

pub fn fullscreen(_enabled: bool) -> Result<(), i32> { Ok(()) }
pub fn input_events() -> Result<Vec<InputEvent>, i32> {
    HOST.with(|h| Ok(std::mem::take(&mut h.borrow_mut().events)))
}
pub fn gamepad(player: u32) -> Result<Gamepad, i32> {
    HOST.with(|h| {
        let h = h.borrow();
        if (player as usize) < 2 {
            Ok(h.gamepads[player as usize])
        } else {
            Ok(empty_gamepad())
        }
    })
}

pub fn image_create(_w: u32, _h: u32, _rgba: &[u8]) -> Result<u64, i32> { Ok(1) }
pub fn image_release(_handle: u64) -> Result<(), i32> { Ok(()) }
pub fn present(_clear: u32, _draws: &[ImageDraw]) -> Result<(), i32> { Ok(()) }
pub fn audio(_samples: &[i16], _channels: u32) -> Result<(), i32> { Ok(()) }
pub fn monotonic() -> Result<(u64, u64), i32> { Ok((0, 0)) }
pub fn wait_until(deadline: u64, generation: u64) -> Result<(u64, u64, u32), i32> { Ok((deadline, generation, 0)) }
pub fn diagnostic_bytes(_level: u32, _code: u32, _bytes: &[u8]) -> Result<u64, i32> { Ok(0) }

// Portable scalar equivalents of GamePKG 0.4.2 SIMD helpers (real host compiles AVX2/SSE2/NEON)
pub fn simd_u32x8_add(a: [u32; 8], b: [u32; 8]) -> [u32; 8] {
    let mut o = [0u32; 8];
    let mut i = 0;
    while i < 8 { o[i] = a[i].wrapping_add(b[i]); i += 1; }
    o
}
pub fn simd_u32x8_and(a: [u32; 8], b: [u32; 8]) -> [u32; 8] {
    let mut o = [0u32; 8];
    let mut i = 0;
    while i < 8 { o[i] = a[i] & b[i]; i += 1; }
    o
}
pub fn simd_u32x8_or(a: [u32; 8], b: [u32; 8]) -> [u32; 8] {
    let mut o = [0u32; 8];
    let mut i = 0;
    while i < 8 { o[i] = a[i] | b[i]; i += 1; }
    o
}
pub fn simd_u32x8_shl(v: [u32; 8], bits: u32) -> [u32; 8] {
    let mut o = [0u32; 8];
    let mut i = 0;
    while i < 8 { o[i] = v[i] << (bits & 31); i += 1; }
    o
}
pub fn simd_u32x8_shr(v: [u32; 8], bits: u32) -> [u32; 8] {
    let mut o = [0u32; 8];
    let mut i = 0;
    while i < 8 { o[i] = v[i] >> (bits & 31); i += 1; }
    o
}
pub fn simd_f32x8_mul_add(a: [f32; 8], b: [f32; 8], c: [f32; 8]) -> [f32; 8] {
    let mut o = [0.0f32; 8];
    let mut i = 0;
    while i < 8 { o[i] = a[i] * b[i] + c[i]; i += 1; }
    o
}
