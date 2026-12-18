// Twisted Metal 2 (PlayStation, 1996) — 100% Rust Statically Compiled Port for GamePKG.
// Zero Cargo dependencies, zero unsafe, zero C, zero runtime emulation.
// All platform services go through the injected GamePKG 0.4.x compatibility layer.

pub mod inflate;
pub mod input;
pub mod native;
pub mod overlay;
pub mod psx;
pub mod recomp;
pub mod runtime;
pub mod video;

pub fn game_main() {
    runtime::game_main();
}
