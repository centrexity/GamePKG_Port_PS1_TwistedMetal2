# Twisted Metal 2 → GamePKG (Rust port)

Dependency-free Rust port of Twisted Metal 2 (PlayStation, 1996) on
GamePKG native services.

## Status — in the catalog; signed package not yet built

Retargeting to the real GamePKG 0.1.38 host API is done
(SirDorksAlot/tm2, commits `4a87220` + `51d16e0`):

- `game_tick` drives a persistent `GameLoop` via
  `gamepkg::GameState` (it was a stub that only ticked the
  CPU/GPU/SPU clocks and packed state).
- All 8 `gamepkg::` call-site groups retargeted to the
  host-injected surface (input, ROM grants, audio, fullscreen,
  saves).
- Present path: `game_tick` presents the 320×240 framebuffer to
  the host each tick via one tick2d `draw_image` over the host's
  640×480 logical canvas (nearest-neighbour). The `` ` `` stats
  overlay is not yet drawn — the toggle is a bit only; nothing
  renders it into the framebuffer.

Verified (port repository, dev harness — no signed package has
been built or run in the real host):

- Host-faithful stub check (GamePKG 0.1.38 `preparation.rs`
  surface): 0 errors.
- `cargo test --release`: 230 passed / 0 failed.
- Dev launcher `--frames 5` output byte-identical vs the
  pre-retarget tree.

**Framehash caveat:** the 8 arena framehashes from the f5c1807
sweep cannot be re-confirmed against the retargeted tree on this
machine — the user's disc is not available here, and
`--framehash` fails at disc load. The only framehash-path changes
in the retarget are provably-identical rewrites, each covered by a
unit test, and the dev-launcher run is byte-identical. Re-run
pending a disc.

## Known items (not blockers for the catalog entry)

- **Source scan:** the real `gamepkg pack` source scan rejects all
  `#[derive]` attributes; this recipe's source still carries 71
  derives in packaged code. Derive removal is follow-up work; the
  recipe copy will be updated when it lands. `gamepkg pack` also
  hard-requires a `LICENSE` file, and this recipe has none (license
  undecided).
- **No LICENSE** — same as the Blast Corps recipe.
- **Recipe copies are the working space:** fixes land in the recipe
  copies in this repo first, so a recipe copy may diverge from
  SirDorksAlot/tm2.

## Layout

```
twisted-metal-2/
  manifest.toml          native_services = true, [[roms]]
  source/
    Cargo.toml / Cargo.lock
    src/                 game_tick entry, 100% Rust, no dependencies
  assets/
  shaders/main.slang
  thumbnail.png / CREDITS.md
```

## Build (after the known items above are resolved)

Pack with a GamePKG creator key (the maintainer release key signs
catalog packages):

```
gamepkg pack twisted-metal-2 -o tm2.gamepkg --key <creator.key>
gamepkg verify tm2.gamepkg
gamepkg install tm2.gamepkg --trust-creator
gamepkg build com.sirdorksalot.tm2
```

## Rules

- 100% Rust source, no crates beyond the injected GamePKG
  compatibility module.
- No ROM data in the package; players select their own USA PS1 disc
  in GamePKG.
- Native compiled guest, not an emulator.
- No GamePKG source was changed.
