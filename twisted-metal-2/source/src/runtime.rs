// GamePKG 0.4.x `game_main` native services loop for Twisted Metal 2 (USA).
//
// Features:
// - Player-supplied Twisted Metal 2 (USA).zip (all 12 tracks) or Track 01 .bin via ROM grant
// - 100% Rust, statically compiled MIPS R3000A execution (zero runtime emulation)
// - Launch options via `launch_settings()` (`--render-scale 1..4`, `--fullscreen`,
//   `--windowed`, `--aspect-ratio 4:3|16:9`, `--antialiasing off|fxaa|smaa`)
// - Independently resizable window scaling cleanly from the internal render
// - Backtick (`) stats overlay persisted in `settings.bin`
// - Alt+Enter fullscreen toggle, Alt+F4 clean immediate exit
// - Keyboard + Dual Controller (Gamepad 0 & 1) support
// - Exact 59.94 Hz NTSC PS1 pacing (`16_683_333 ns`)
// - 48 kHz stereo SPU + XA-ADPCM FMV + Red Book CD-DA audio

use crate::gamepkg;

const FRAME_NS: u64 = 16_683_333; // 59.94 Hz NTSC
const NS_PER_SEC: u64 = 1_000_000_000;

fn run_error_screen(msg1: &[u8], msg2: &[u8]) {
    let mut inp_state = crate::input::InputState::new();
    let mut buf = Vec::with_capacity(320 * 240 * 4);
    buf.resize(320 * 240 * 4, 0u8);
    crate::video::clear_rgba(&mut buf, 320, 240, 0x101218FF);
    crate::overlay::draw_text_in(&mut buf, 320, 240, 28, 88, b"TWISTED METAL 2 (PS1)", 250, 180, 50);
    crate::overlay::draw_text_in(&mut buf, 320, 240, 28, 114, msg1, 255, 95, 95);
    crate::overlay::draw_text_in(&mut buf, 320, 240, 28, 134, msg2, 220, 220, 220);

    let (mut now_ns, mut clock_gen) = match gamepkg::monotonic() {
        Ok(v) => v,
        Err(_) => (0, 0),
    };
    loop {
        if let Ok(ws) = gamepkg::window_state() {
            if ws.closed {
                break;
            }
            let inp = inp_state.sample();
            if inp.toggle_fullscreen {
                crate::native::toggle_fullscreen();
            }
            if inp.quit_now {
                break;
            }
            if let Ok(img) = gamepkg::image_create(320, 240, &buf) {
                let rect = crate::video::fit_aspect_rect(ws.width, ws.height, false);
                let draws = [gamepkg::ImageDraw {
                    image: img,
                    rect,
                    linear: false,
                    shader: None,
                }];
                let _ = gamepkg::present(0x080A0EFF, &draws);
                let _ = gamepkg::image_release(img);
            }
        }
        let deadline = now_ns.saturating_add(FRAME_NS);
        match gamepkg::wait_until(deadline, clock_gen) {
            Ok((next_ns, next_gen, _)) => {
                now_ns = next_ns;
                clock_gen = next_gen;
            }
            Err(_) => break,
        }
    }
}

pub fn game_main() {
    let grants = crate::native::collect_grants();
    let disc = match crate::psx::disc::Disc::open_from_grant(grants.rom) {
        Some(d) => d,
        None => {
            let _ = gamepkg::diagnostic_bytes(
                3,
                1,
                b"Twisted Metal 2: select Twisted Metal 2 (USA).zip or Track 01 .bin via --rom",
            );
            run_error_screen(b"NO VALID PS1 DISC SELECTED", b"SELECT TM2 USA ZIP OR BIN");
            return;
        }
    };

    // Read GamePKG launch options (--render-scale 1..4, --fullscreen/--windowed, --aspect-ratio, --antialiasing)
    let mut render_scale: u32 = 2;
    let mut widescreen = false;
    let mut linear_filter = false;
    if let Ok(ls) = gamepkg::launch_settings() {
        if let Some(s) = ls.render_scale {
            render_scale = crate::video::clamp_scale(s as u32);
        }
        if let Some(ws) = ls.widescreen {
            widescreen = ws;
        }
        if let Some(aa) = ls.antialiasing {
            linear_filter = aa != 0;
        }
        if let Some(want_fs) = ls.fullscreen {
            if let Ok(ws) = gamepkg::window_state() {
                if ws.fullscreen != want_fs {
                    let _ = gamepkg::fullscreen(want_fs);
                }
            }
        }
    }

    let mut stats_visible = crate::native::load_settings(grants.save) != 0;
    let mut settings_dirty = false;

    let mut machine = crate::psx::Psx::new(disc, render_scale);
    let init_rgba_cap = (320 * render_scale * 240 * render_scale * 4) as usize;
    let mut rgba_buf: Vec<u8> = Vec::with_capacity(init_rgba_cap);
    let mut overlay_buf: Vec<u8> = Vec::with_capacity(crate::overlay::OVERLAY_BYTES);
    overlay_buf.resize(crate::overlay::OVERLAY_BYTES, 0u8);

    let mut inp_state = crate::input::InputState::new();
    let (mut now_ns, mut clock_gen) = match gamepkg::monotonic() {
        Ok(v) => v,
        Err(_) => (0, 0),
    };
    let mut next_frame_ns = now_ns;
    let mut fps_window_start = now_ns;
    let mut fps_frames = 0u32;
    let mut fps_display = 60u32;

    loop {
        let ws = match gamepkg::window_state() {
            Ok(v) => v,
            Err(_) => break,
        };
        if ws.closed {
            break;
        }

        let inp = inp_state.sample();
        if inp.toggle_stats {
            stats_visible = !stats_visible;
            settings_dirty = true;
        }
        if inp.toggle_fullscreen {
            crate::native::toggle_fullscreen();
        }
        if inp.quit_now {
            break;
        }

        let work_start_ns = match gamepkg::monotonic() {
            Ok((t, _)) => t,
            Err(_) => now_ns,
        };

        // Run one NTSC frame of statically compiled Twisted Metal 2
        machine.set_pad_buttons(0, inp.pad1);
        machine.set_pad_buttons(1, inp.pad2);
        machine.run_frame();
        if machine.halted {
            break;
        }

        // Submit 48 kHz stereo PCM audio (SPU voices + XA FMV audio + CD-DA music)
        if machine.spu.pcm_out.len() >= 2 {
            crate::native::submit_stereo_audio(&machine.spu.pcm_out);
        }

        // SIMD-convert PS1 GPU framebuffer at internal resolution
        let (int_w, int_h) = crate::video::render_gpu_rgba(&machine.gpu, &mut rgba_buf);

        let work_end_ns = match gamepkg::monotonic() {
            Ok((t, _)) => t,
            Err(_) => work_start_ns,
        };
        let work_ns = work_end_ns.saturating_sub(work_start_ns);
        let frame_ms_tenths = (work_ns / 100_000) as u32;

        fps_frames += 1;
        let fps_elapsed = work_end_ns.saturating_sub(fps_window_start);
        if fps_elapsed >= NS_PER_SEC {
            fps_display = ((fps_frames as u64) * NS_PER_SEC / fps_elapsed) as u32;
            fps_frames = 0;
            fps_window_start = work_end_ns;
        }

        if let Ok(frame_img) = gamepkg::image_create(int_w, int_h, &rgba_buf) {
            let dest_rect = crate::video::fit_aspect_rect(ws.width, ws.height, widescreen);
            let game_draw = gamepkg::ImageDraw {
                image: frame_img,
                rect: dest_rect,
                linear: linear_filter,
                shader: None,
            };

            if stats_visible {
                let stats = crate::overlay::OverlayStats {
                    frame_ms_tenths,
                    fps: fps_display,
                    prims: machine.gpu.prims_last_frame,
                    voices: machine.spu.active_voice_count,
                    frame: machine.total_frames,
                    scale: render_scale,
                    internal_w: int_w,
                    internal_h: int_h,
                    win_w: ws.width,
                    win_h: ws.height,
                };
                crate::overlay::render_overlay_rgba(&stats, &mut overlay_buf);
                if let Ok(ov_img) = gamepkg::image_create(
                    crate::overlay::OVERLAY_W as u32,
                    crate::overlay::OVERLAY_H as u32,
                    &overlay_buf,
                ) {
                    let draws = [
                        game_draw,
                        gamepkg::ImageDraw {
                            image: ov_img,
                            rect: [
                                8.0,
                                8.0,
                                crate::overlay::OVERLAY_W as f32,
                                crate::overlay::OVERLAY_H as f32,
                            ],
                            linear: false,
                            shader: None,
                        },
                    ];
                    let _ = gamepkg::present(0x000000FF, &draws);
                    let _ = gamepkg::image_release(ov_img);
                } else {
                    let draws = [game_draw];
                    let _ = gamepkg::present(0x000000FF, &draws);
                }
            } else {
                let draws = [game_draw];
                let _ = gamepkg::present(0x000000FF, &draws);
            }
            let _ = gamepkg::image_release(frame_img);
        }

        if settings_dirty {
            let flag = if stats_visible { 1u8 } else { 0u8 };
            let _ = crate::native::save_settings(grants.save, flag);
            settings_dirty = false;
        }

        // Exact 59.94 Hz NTSC pacing
        next_frame_ns = next_frame_ns.saturating_add(FRAME_NS);
        if next_frame_ns <= work_end_ns {
            if work_end_ns.saturating_sub(next_frame_ns) > FRAME_NS * 4 {
                next_frame_ns = work_end_ns.saturating_add(FRAME_NS);
            }
        }
        let max_wait = work_end_ns.saturating_add(500_000_000);
        let target = if next_frame_ns > max_wait { max_wait } else { next_frame_ns };
        match gamepkg::wait_until(target, clock_gen) {
            Ok((next_ns, next_gen, _)) => {
                now_ns = next_ns;
                clock_gen = next_gen;
            }
            Err(_) => break,
        }
    }

    machine.disc.close();
}
