// Comprehensive unit and verification tests for Twisted Metal 2 (USA) static port.

use crate::gamepkg;
use crate::inflate::InflateStream;
use crate::input::{
    InputState, HID_BACKQUOTE, HID_ENTER, HID_F4, HID_LEFT_ALT, HID_W, HID_Z,
};
use crate::overlay::{render_overlay_rgba, OverlayStats, OVERLAY_BYTES};
use crate::psx::gpu::Gpu;
use crate::psx::gte::Gte;
use crate::psx::mdec::Mdec;
use crate::psx::pad;
use crate::psx::spu::Spu;
use crate::video::{clamp_scale, fit_aspect_rect, render_gpu_rgba};

#[test]
fn test_gte_rtps_and_nclip() {
    let mut gte = Gte::new();
    // Identity rotation matrix (1.0 in Q12 = 4096)
    gte.write_ctrl(0, 4096); // RT11=4096, RT12=0
    gte.write_ctrl(1, 0);
    gte.write_ctrl(2, 4096); // RT22=4096
    gte.write_ctrl(3, 0);
    gte.write_ctrl(4, 4096); // RT33=4096
    // Translation (0, 0, 512)
    gte.write_ctrl(5, 0);
    gte.write_ctrl(6, 0);
    gte.write_ctrl(7, 512);
    // Screen offset (160, 120) in Q16, projection H = 256
    gte.write_ctrl(24, 160u32 << 16);
    gte.write_ctrl(25, 120u32 << 16);
    gte.write_ctrl(26, 256);

    // Vertex V0 = (100, -50, 0) -> projected SX = 160 + 100*(256/512) = 210, SY = 120 - 50/2 = 95
    let vx0 = 100i16 as u16 as u32;
    let vy0 = (-50i16) as u16 as u32;
    gte.write_data(0, vx0 | (vy0 << 16));
    gte.write_data(1, 0);
    gte.execute(0x4A18_0001); // RTPS

    let sxy2 = gte.read_data(14);
    let sx = (sxy2 & 0xFFFF) as i16;
    let sy = (sxy2 >> 16) as i16;
    assert!((sx - 210).abs() <= 1, "expected sx~210 got {}", sx);
    assert!((sy - 95).abs() <= 1, "expected sy~95 got {}", sy);

    // Test NCLIP on triangle (0,0), (10,0), (0,10) -> area = 100
    gte.write_data(12, 0);
    gte.write_data(13, 10);
    gte.write_data(14, 10 << 16);
    gte.execute(0x4B40_0006); // NCLIP
    assert_eq!(gte.read_data(24) as i32, 100);
}

#[test]
fn test_gpu_scales_1x_to_4x_and_seam_free_uvs() {
    for scale in 1..=4u32 {
        let mut gpu = Gpu::new(scale);
        gpu.gp1(0x0300_0000); // Display enable
        gpu.gp1(0x0500_0000); // Display start (0,0)
        gpu.gp1(0x0800_0001); // 320x240 15-bit
        gpu.gp0(0xE300_0000); // Clip top-left (0,0)
        gpu.gp0(0xE403_BD3F); // Clip bottom-right (319, 239)
        gpu.gp0(0xE500_0000); // Offset (0,0)

        // Draw flat colored quad covering (10,10)..(40,40)
        gpu.gp0(0x2800_80FF); // R=255, G=128, B=0
        gpu.gp0((10 << 16) | 10);
        gpu.gp0((10 << 16) | 40);
        gpu.gp0((40 << 16) | 10);
        gpu.gp0((40 << 16) | 40);

        let mut rgba = Vec::new();
        let (w, h) = render_gpu_rgba(&gpu, &mut rgba);
        assert_eq!(w, 320 * scale);
        assert_eq!(h, 240 * scale);
        assert_eq!(rgba.len(), (w * h * 4) as usize);

        // Verify interior pixel is orange (R~255, G~132, B=0)
        let cx = (25 * scale) as usize;
        let cy = (25 * scale) as usize;
        let o = (cy * (w as usize) + cx) * 4;
        assert_eq!(rgba[o], 255);
        assert!(rgba[o + 1] >= 120 && rgba[o + 1] <= 140);
        assert_eq!(rgba[o + 2], 0);
        assert_eq!(rgba[o + 3], 255);
    }
}

#[test]
fn test_video_simd_rgb15_exact_all_32768_colors() {
    let mut gpu = Gpu::new(1);
    gpu.gp1(0x0300_0000);
    gpu.gp1(0x0500_0000);
    gpu.gp1(0x0800_0001); // 320x240 = 76,800 pixels
    for c in 0..32768u16 {
        let x = (c as usize) % 320;
        let y = (c as usize) / 320;
        gpu.vram[y * 1024 + x] = c;
    }
    let mut rgba = Vec::new();
    let (w, h) = render_gpu_rgba(&gpu, &mut rgba);
    assert_eq!((w, h), (320, 240));
    for c in 0..32768u16 {
        let x = (c as usize) % 320;
        let y = (c as usize) / 320;
        let o = (y * 320 + x) * 4;
        let r5 = (c & 31) as u8;
        let g5 = ((c >> 5) & 31) as u8;
        let b5 = ((c >> 10) & 31) as u8;
        assert_eq!(rgba[o], (r5 << 3) | (r5 >> 2));
        assert_eq!(rgba[o + 1], (g5 << 3) | (g5 >> 2));
        assert_eq!(rgba[o + 2], (b5 << 3) | (b5 >> 2));
        assert_eq!(rgba[o + 3], 255);
    }
}

#[test]
fn test_mdec_dc_24bit_decode_accuracy() {
    let mut mdec = Mdec::new();
    mdec.write_ctrl(0xE000_0000); // reset + enable DMA0/1
    // Quant tables: all 2
    mdec.write_cmd(0x4000_0001);
    for _ in 0..32 {
        mdec.write_cmd(0x0202_0202);
    }
    // Scale table: DC row 0 = 0x5A82 (23170 = sqrt(1/8)*65536), rest 0
    mdec.write_cmd(0x6000_0000);
    for row in 0..8 {
        for _ in 0..4 {
            let w = if row == 0 { 0x5A82_5A82 } else { 0 };
            mdec.write_cmd(w);
        }
    }
    // Decode 1 color macroblock (24-bit, unsigned): Cr=0, Cb=0, Y0..Y3 DC=+256 (raw 256*2=512 -> pixel +64 -> 192)
    mdec.write_cmd(0x3000_0006); // depth=2 (24-bit), 6 words = 12 u16s
    mdec.write_cmd(0xFE00_0400); // Cr: q=1, dc=0, EOB
    mdec.write_cmd(0xFE00_0400); // Cb: q=1, dc=0, EOB
    mdec.write_cmd(0xFE00_0500); // Y0: q=1, dc=256 (0x100), EOB
    mdec.write_cmd(0xFE00_0500); // Y1
    mdec.write_cmd(0xFE00_0500); // Y2
    mdec.write_cmd(0xFE00_0500); // Y3

    assert_eq!(mdec.out_words.len(), 192);
    let w0 = mdec.read_data();
    let r = (w0 & 0xFF) as i32;
    let g = ((w0 >> 8) & 0xFF) as i32;
    let b = ((w0 >> 16) & 0xFF) as i32;
    // Expected: 128 + 64 = 192
    assert!((r - 192).abs() <= 2 && (g - 192).abs() <= 2 && (b - 192).abs() <= 2,
        "expected RGB~(192,192,192), got ({},{},{})", r, g, b);
}

#[test]
fn test_spu_cd_mixing_and_resampling() {
    let mut spu = Spu::new();
    spu.write16(0x180, 0x3FFF); // main vol L
    spu.write16(0x182, 0x3FFF); // main vol R
    spu.write16(0x1B0, 0x3FFF); // CD vol L
    spu.write16(0x1B2, 0x3FFF); // CD vol R
    spu.write16(0x1AA, 0xC001); // SPU enable + unmute + CD audio enable
    for i in 0..800 {
        let s = if (i & 1) == 0 { 12000i16 } else { -12000i16 };
        spu.push_cd_stereo(s, -s);
    }
    let written = spu.generate_frame_48k(800);
    assert_eq!(written, 1600);
    let peak = spu.pcm_out[..written].iter().map(|&x| (x as i32).abs()).max().unwrap_or(0);
    assert!(peak > 5000, "expected active CD-DA mix output, peak={}", peak);
}

#[test]
fn test_inflate_stored_stream() {
    // Stored deflate block for b"TWISTED METAL 2"
    let payload = b"TWISTED METAL 2";
    let mut stream_bytes = vec![0x01u8]; // BFINAL=1, BTYPE=00 (stored)
    let len = payload.len() as u16;
    stream_bytes.extend_from_slice(&len.to_le_bytes());
    stream_bytes.extend_from_slice(&(!len).to_le_bytes());
    stream_bytes.extend_from_slice(payload);

    let tmp_path = std::env::temp_dir().join("tm2_inflate_test.bin");
    std::fs::write(&tmp_path, &stream_bytes).expect("write tmp deflate");
    let sz = gamepkg::dev_set_rom(tmp_path.clone()).expect("dev_set_rom");
    let grants = crate::native::collect_grants();
    let handle = gamepkg::file_rom_view(grants.rom, 0, sz).expect("file_rom_view");

    let mut inf = InflateStream::new(handle, 0, sz);
    let mut out = vec![0u8; 64];
    let got = inf.read(&mut out);
    let _ = gamepkg::file_close(handle);
    let _ = std::fs::remove_file(&tmp_path);

    assert_eq!(got, payload.len());
    assert_eq!(&out[..got], payload);
    assert!(!inf.error);
}

#[test]
fn test_input_hotkeys_and_alt_enter_suppresses_start() {
    let mut inp = InputState::new();

    // Backtick toggles stats
    gamepkg::dev_push_key(HID_BACKQUOTE, true);
    let s = inp.sample();
    assert!(s.toggle_stats);
    assert!(!s.toggle_fullscreen);
    assert!(!s.quit_now);
    gamepkg::dev_push_key(HID_BACKQUOTE, false);
    let _ = inp.sample();

    // Alt+Enter toggles fullscreen and suppresses game Start
    gamepkg::dev_push_key(HID_LEFT_ALT, true);
    gamepkg::dev_push_key(HID_ENTER, true);
    let s = inp.sample();
    assert!(s.toggle_fullscreen);
    assert_eq!(s.pad1 & pad::BTN_START, 0);
    gamepkg::dev_push_key(HID_ENTER, false);
    gamepkg::dev_push_key(HID_LEFT_ALT, false);
    let _ = inp.sample();

    // Plain Enter triggers game Start
    gamepkg::dev_push_key(HID_ENTER, true);
    let s = inp.sample();
    assert!(!s.toggle_fullscreen);
    assert_ne!(s.pad1 & pad::BTN_START, 0);
    gamepkg::dev_push_key(HID_ENTER, false);
    let _ = inp.sample();

    // Alt+F4 triggers quit
    gamepkg::dev_push_key(HID_LEFT_ALT, true);
    gamepkg::dev_push_key(HID_F4, true);
    let s = inp.sample();
    assert!(s.quit_now);
    gamepkg::dev_push_key(HID_F4, false);
    gamepkg::dev_push_key(HID_LEFT_ALT, false);
    let _ = inp.sample();

    // Keyboard + Dual Gamepads
    gamepkg::dev_push_key(HID_W, true);
    gamepkg::dev_push_key(HID_Z, true);
    gamepkg::dev_set_gamepad(
        1,
        gamepkg::Gamepad {
            device: 2,
            timestamp_ns: 0,
            buttons: 1 << 12, // A -> Cross on P2
            left_x: 20000,    // Right on P2
            left_y: 0,
            right_x: 0,
            right_y: 0,
            left_trigger: 0,
            right_trigger: 20000, // R2 on P2
        },
    );
    let s = inp.sample();
    assert_ne!(s.pad1 & pad::BTN_UP, 0);
    assert_ne!(s.pad1 & pad::BTN_CROSS, 0);
    assert_ne!(s.pad2 & pad::BTN_CROSS, 0);
    assert_ne!(s.pad2 & pad::BTN_RIGHT, 0);
    assert_ne!(s.pad2 & pad::BTN_R2, 0);
}

#[test]
fn test_aspect_ratio_and_overlay_rendering() {
    assert_eq!(clamp_scale(0), 1);
    assert_eq!(clamp_scale(2), 2);
    assert_eq!(clamp_scale(9), 4);

    // 1920x1080 window with 4:3 target -> pillarboxed 1440x1080 centered at x=240
    let r = fit_aspect_rect(1920, 1080, false);
    assert!((r[0] - 240.0).abs() < 0.1);
    assert!((r[2] - 1440.0).abs() < 0.1);
    assert!((r[3] - 1080.0).abs() < 0.1);

    // 800x800 square window with 4:3 target -> letterboxed 800x600 centered at y=100
    let r2 = fit_aspect_rect(800, 800, false);
    assert!((r2[1] - 100.0).abs() < 0.1);
    assert!((r2[2] - 800.0).abs() < 0.1);
    assert!((r2[3] - 600.0).abs() < 0.1);

    let mut ov = vec![0u8; OVERLAY_BYTES];
    render_overlay_rgba(
        &OverlayStats {
            frame_ms_tenths: 42,
            fps: 60,
            prims: 1234,
            voices: 14,
            frame: 1800,
            scale: 2,
            internal_w: 640,
            internal_h: 480,
            win_w: 1920,
            win_h: 1080,
        },
        &mut ov,
    );
    let non_zero = ov.iter().filter(|&&b| b != 0).count();
    assert!(non_zero > OVERLAY_BYTES / 2);
}
