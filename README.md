# PS1 — Twisted Metal 2 (USA)

100% Rust, statically compiled native port of **Twisted Metal 2 (PlayStation, 1996, `SCUS_943.06`)** for **GamePKG 0.4.x** native services.

Package recipe: [twisted-metal-2/](twisted-metal-2/). Package ID: `com.sirdorksalot.tm2`. Credits, upstream attribution, licenses, and publisher identity (`creator-identity.json`) remain preserved in the repository.

## Architecture

- **100% statically compiled — zero runtime emulation**: All 28,067 basic blocks (149,413 instructions across both code regions of `SCUS_943.06`) are statically recompiled offline into 1,445 Rust functions (`twisted-metal-2/source/src/recomp/`) with static R3000A load-delay-slot resolution. There is zero runtime instruction fetch or opcode decoding.
- **100% accurate — no recreations**: Runs the authentic retail game logic, AI, physics, cameras, weapons, arenas, 24-bit MDEC FMVs, SPU ADPCM sound effects, XA-ADPCM FMV audio, and Red Book CD-DA soundtrack directly from your own disc image.
- **Zero Cargo dependencies**: The packaged guest crate (`twisted-metal-2/source/`) uses only Rust `std` and GamePKG's injected native-services compatibility layer (`game_main`, Vulkan presentation, audio, input, capability files, and compile-time SIMD).
- **Compile-time SIMD optimization**: Hot framebuffer RGB15→RGBA8 conversion (`video.rs`) and SPU/CD audio mixing (`psx/spu.rs`) use GamePKG's fixed-width SIMD helpers (`simd_u32x8_*`, `simd_f32x8_*`), which lower at compile time to AVX2/SSE2 on x86-64, NEON on AArch64, and portable scalar elsewhere.
- **Direct `.zip` or `.bin` ROM grant**: Supply your own `Twisted Metal 2 (USA).zip` (all 12 Red Book audio + data tracks streamed via pure-Rust RFC 1951 Inflate with zero extraction) or `Twisted Metal 2 (USA) (Track 01).bin`. No original game data is included in this repository or package.

## Controls & Hotkeys

| Input | Action |
|---|---|
| `` ` `` (Backtick) | Toggle live performance & resolution stats overlay (persisted in save settings) |
| `Alt + Enter` | Toggle fullscreen (suppresses game Start while Alt is held) |
| `Alt + F4` | Exit cleanly immediately |
| Arrow keys / `WASD` / Gamepad D-Pad & Left Stick | Steer / Menu navigation |
| `Z` / `Space` / `J` / Gamepad `A` | Cross (Accelerate / Select) |
| `X` / `K` / Gamepad `X` | Square (Brake / Reverse) |
| `C` / `U` / Gamepad `Y` | Triangle (Tight Turn / Handbrake) |
| `V` / `I` / Gamepad `B` | Circle (Turbo) |
| `Q` / `[` / Gamepad `LB` | L1 (Cycle Weapon Left) |
| `E` / `]` / Gamepad `RB` | R1 (Cycle Weapon Right) |
| `Left Shift` / `Left Ctrl` / Gamepad `LT` | L2 (Fire Machine Gun) |
| `Right Shift` / `Right Ctrl` / `F` / Gamepad `RT` | R2 (Fire Active Weapon) |
| `Enter` / Gamepad `Start` | Start / Pause |
| `Backspace` / `Tab` / Gamepad `Select` | Select / Rear View |

Player 1 supports Keyboard + Gamepad 0; Player 2 supports Gamepad 1 for 2-player split-screen.

## Launch Options & Resizable Window

The window is independently resizable at any time and scales cleanly from the active internal render while preserving aspect ratio (4:3 default or 16:9 widescreen).

Supported GamePKG launch options:
- `--render-scale 1..4`: True native internal 3D resolution (`320x240`, `640x480`, `960x720`, `1280x960`; default `2` = 2x).
- `--fullscreen` / `--windowed`: Initial window mode.
- `--aspect-ratio 4:3|16:9`: Presentation aspect ratio.
- `--antialiasing off|fxaa|smaa`: Presentation filtering preference.

## Build, Verify & Local Testing

### GamePKG 0.4.x

Use the established publisher key identified in `creator-identity.json` for official releases:

```bash
gamepkg pack twisted-metal-2 -o tm2.gamepkg --key /path/to/creator.key
gamepkg verify tm2.gamepkg
gamepkg install tm2.gamepkg --trust-creator
gamepkg build com.sirdorksalot.tm2 --optimized
gamepkg run com.sirdorksalot.tm2 --rom "/path/to/Twisted Metal 2 (USA).zip" --render-scale 2
```

### Local Dev Harness & Unit Tests

```bash
cd dev
cargo test --release
cargo run --release --bin tm2-dev -- "/path/to/Twisted Metal 2 (USA).zip" --frames 2400 --scale 2 --script play
```

## Catalog & Releases

This repository preserves the original package identity (`com.sirdorksalot.tm2`), `migration.json`, `creator-identity.json`, update URL, and licenses from [GamePKG_Ports](https://github.com/centrexity/GamePKG_Ports). Supply your own original Twisted Metal 2 (USA) disc; ROMs, keys, saves, and private artifacts are never committed.
