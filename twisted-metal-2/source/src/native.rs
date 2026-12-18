// Thin safe wrappers over GamePKG 0.4.x native services.
// Game code never sees host paths, process handles, or raw OS APIs.

use crate::gamepkg;

pub const GRANT_KIND_SAVE: u32 = 2;
pub const GRANT_KIND_ROM: u32 = 3;

pub struct Grants {
    pub rom: u64,
    pub save: u64,
}

pub fn collect_grants() -> Grants {
    let list = match gamepkg::grants() {
        Ok(value) => value,
        Err(_) => return Grants { rom: 0, save: 0 },
    };
    let mut rom_grant = 0u64;
    let mut save_grant = 0u64;
    let mut idx = 0usize;
    while idx < list.len() {
        let g = list[idx];
        if g.kind == GRANT_KIND_ROM && rom_grant == 0 {
            rom_grant = g.id;
        }
        if g.kind == GRANT_KIND_SAVE && save_grant == 0 {
            save_grant = g.id;
        }
        idx += 1;
    }
    Grants {
        rom: rom_grant,
        save: save_grant,
    }
}

pub fn load_settings(grant: u64) -> u8 {
    if grant == 0 {
        return 0;
    }
    let handle = match gamepkg::file_open_existing(grant, "settings.bin") {
        Ok(h) => h,
        Err(_) => return 0,
    };
    let mut blob = [0u8; 8];
    let got = match gamepkg::file_read(handle, 0, &mut blob) {
        Ok(n) => n,
        Err(_) => 0,
    };
    let _ = gamepkg::file_close(handle);
    if got > 0 {
        blob[0]
    } else {
        0
    }
}

pub fn save_settings(grant: u64, stats_flag: u8) -> bool {
    if grant == 0 {
        return false;
    }
    let handle = match gamepkg::file_open(grant, true, "settings.bin") {
        Ok(h) => h,
        Err(_) => return false,
    };
    let blob = [stats_flag, 0, 0, 0, 0, 0, 0, 0];
    let w_ok = gamepkg::file_write(handle, 0, &blob).is_ok();
    let c_ok = gamepkg::file_close(handle).is_ok();
    w_ok && c_ok
}

pub fn toggle_fullscreen() {
    if let Ok(ws) = gamepkg::window_state() {
        let _ = gamepkg::fullscreen(!ws.fullscreen);
    }
}

pub fn submit_stereo_audio(pcm: &[i16]) {
    if pcm.len() < 2 {
        return;
    }
    let mut off = 0usize;
    while off + 2 <= pcm.len() {
        let rem = pcm.len() - off;
        let take = if rem > 3200 { 3200 } else { rem & !1usize };
        if take >= 2 {
            let _ = gamepkg::audio(&pcm[off..off + take], 2);
        }
        off += take;
    }
}
