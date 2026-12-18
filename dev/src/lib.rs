// Dev crate mounting the exact packaged twisted-metal-2/source/src/ modules
// against the local GamePKG 0.4.2 dev shim for headless verification & tests.

pub mod gamepkg;

#[path = "../../twisted-metal-2/source/src/inflate.rs"]
pub mod inflate;
#[path = "../../twisted-metal-2/source/src/input.rs"]
pub mod input;
#[path = "../../twisted-metal-2/source/src/native.rs"]
pub mod native;
#[path = "../../twisted-metal-2/source/src/overlay.rs"]
pub mod overlay;
#[path = "../../twisted-metal-2/source/src/psx/mod.rs"]
pub mod psx;
#[path = "../../twisted-metal-2/source/src/recomp/mod.rs"]
pub mod recomp;
#[path = "../../twisted-metal-2/source/src/runtime.rs"]
pub mod runtime;
#[path = "../../twisted-metal-2/source/src/video.rs"]
pub mod video;

#[cfg(test)]
mod tests;
