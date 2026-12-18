// Headless verification, screenshot dump, and benchmark runner for Twisted Metal 2 (USA).

use std::env;
use std::fs;
use std::path::PathBuf;
use std::time::Instant;

use tm2_dev::gamepkg;
use tm2_dev::psx::disc::Disc;
use tm2_dev::psx::pad;
use tm2_dev::psx::Psx;
use tm2_dev::video;

fn save_ppm(path: &PathBuf, w: u32, h: u32, rgba: &[u8]) {
    let mut out = format!("P6\n{} {}\n255\n", w, h).into_bytes();
    out.reserve((w as usize) * (h as usize) * 3);
    let mut i = 0usize;
    while i + 4 <= rgba.len() {
        out.push(rgba[i]);
        out.push(rgba[i + 1]);
        out.push(rgba[i + 2]);
        i += 4;
    }
    fs::write(path, out).expect("write ppm");
}

fn fnv1a_32(data: &[u8]) -> u32 {
    let mut h = 0x811C_9DC5u32;
    for &b in data {
        h ^= b as u32;
        h = h.wrapping_mul(0x0100_0193);
    }
    h
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: tm2-dev <disc.zip or Track01.bin> [--frames N] [--scale 1..4] [--dump-dir DIR] [--script MODE]");
        std::process::exit(1);
    }
    let rom_path = PathBuf::from(&args[1]);
    let mut frames = 300u64;
    let mut scale = 1u32;
    let mut dump_dir: Option<PathBuf> = None;
    let mut script_mode = String::from("boot");

    let mut i = 2usize;
    while i < args.len() {
        match args[i].as_str() {
            "--frames" if i + 1 < args.len() => {
                frames = args[i + 1].parse().unwrap_or(300);
                i += 2;
            }
            "--scale" if i + 1 < args.len() => {
                scale = args[i + 1].parse().unwrap_or(1);
                i += 2;
            }
            "--dump-dir" if i + 1 < args.len() => {
                dump_dir = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            "--script" if i + 1 < args.len() => {
                script_mode = args[i + 1].clone();
                i += 2;
            }
            _ => {
                i += 1;
            }
        }
    }

    if let Some(ref d) = dump_dir {
        fs::create_dir_all(d).expect("create dump dir");
    }

    let t_open = Instant::now();
    gamepkg::dev_set_rom(rom_path.clone()).expect("set rom");
    let grants = tm2_dev::native::collect_grants();
    let disc = Disc::open_from_grant(grants.rom).expect("open disc");
    println!(
        "Opened disc in {:.1} ms (zip={}, tracks={}, total_sectors={}, cached_sectors={})",
        t_open.elapsed().as_secs_f64() * 1000.0,
        disc.is_zip,
        disc.track_count,
        disc.total_sectors,
        disc.cache_sectors,
    );

    let mut psx = Psx::new(disc, scale);
    let mut rgba: Vec<u8> = Vec::with_capacity(1280 * 960 * 4);
    let mut audio_nonzero_frames = 0u64;
    let mut peak_audio = 0i32;
    let mut t_run_ns = 0u128;
    let mut t_vid_ns = 0u128;
    let mut t_battle_run_ns = 0u128;
    let mut t_battle_vid_ns = 0u128;
    let mut battle_frames = 0u64;

    let t_start = Instant::now();
    for f in 0..frames {
        let mut p1 = 0u16;
        if script_mode == "play" {
            if f < 900 && (f % 45 >= 20 && f % 45 < 24) {
                p1 |= pad::BTN_START | pad::BTN_CROSS;
            } else if f >= 900 {
                p1 |= pad::BTN_UP | pad::BTN_R1 | pad::BTN_R2;
                if (f / 60) % 2 == 0 {
                    p1 |= pad::BTN_RIGHT;
                }
            }
        }
        psx.set_pad_buttons(0, p1);
        let tr0 = Instant::now();
        psx.run_frame();
        let tr = tr0.elapsed().as_nanos();
        t_run_ns += tr;

        let tv0 = Instant::now();
        let (w, h) = video::render_gpu_rgba(&psx.gpu, &mut rgba);
        let tv = tv0.elapsed().as_nanos();
        t_vid_ns += tv;

        if script_mode == "play" && f >= 1500 {
            t_battle_run_ns += tr;
            t_battle_vid_ns += tv;
            battle_frames += 1;
        }

        if psx.halted {
            println!(
                "HALTED at frame {}! pc={:#010X} ra={:#010X} sp={:#010X}",
                f, psx.pc, psx.r[31], psx.r[29]
            );
            break;
        }

        let mut frame_peak = 0i32;
        for &s in &psx.spu.pcm_out {
            let a = (s as i32).abs();
            if a > frame_peak { frame_peak = a; }
        }
        if frame_peak > 32 { audio_nonzero_frames += 1; }
        if frame_peak > peak_audio { peak_audio = frame_peak; }

        if f == 0 || (f + 1) % 300 == 0 || f + 1 == frames {
            let mut nonblack = 0usize;
            let mut k = 0usize;
            while k + 4 <= rgba.len() {
                if rgba[k] > 8 || rgba[k + 1] > 8 || rgba[k + 2] > 8 {
                    nonblack += 1;
                }
                k += 4;
            }
            let hash = fnv1a_32(&rgba);
            println!(
                "f={:4} pc={:#010X} disp={}x{}@{}({},{}) 24b={} prims={:4} nb={:6} hash={:08x} aud={:5} lba={}",
                f + 1, psx.pc, w, h, scale, psx.gpu.disp_x, psx.gpu.disp_y,
                psx.gpu.is_24bit as u8, psx.gpu.prims_last_frame, nonblack, hash,
                frame_peak, psx.cdrom.cur_lba
            );
            if let Some(ref d) = dump_dir {
                if nonblack > 500 || f + 1 == frames {
                    let p = d.join(format!("frame_{:04}.ppm", f + 1));
                    save_ppm(&p, w, h, &rgba);
                }
            }
        }
    }

    let elapsed = t_start.elapsed().as_secs_f64();
    let ran = psx.total_frames.max(1) as f64;
    println!(
        "TOTAL {}f: {:.2} ms/f ({:.1} FPS) | run_frame={:.2} ms/f | video_rgba={:.2} ms/f | aud_f={} pk={}",
        psx.total_frames,
        elapsed * 1000.0 / ran,
        ran / elapsed,
        (t_run_ns as f64) / 1e6 / ran,
        (t_vid_ns as f64) / 1e6 / ran,
        audio_nonzero_frames,
        peak_audio,
    );
    if battle_frames > 0 {
        let bf = battle_frames as f64;
        let b_run = (t_battle_run_ns as f64) / 1e6 / bf;
        let b_vid = (t_battle_vid_ns as f64) / 1e6 / bf;
        println!(
            "3D BATTLE ({}f, f=1500..): total={:.2} ms/f ({:.1} FPS) | run_frame={:.2} ms/f | video_rgba={:.2} ms/f",
            battle_frames,
            b_run + b_vid,
            1000.0 / (b_run + b_vid),
            b_run,
            b_vid,
        );
    }
}
