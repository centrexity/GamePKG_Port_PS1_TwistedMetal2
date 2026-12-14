// Twisted Metal 2 gameplay systems. Each module maps to an OpenTM2
// runtime area. No original game code is copied here. No game assets
// are in this repo. The port re-implements each system in Rust against
// the user's own USA PS1 disc, read only through GamePKG rom /
// game-data grants. See INVENTORY.md and PLAN.md.

pub mod ai;
pub mod arena;
pub mod assets;
pub mod battlematch;
pub mod bios;
pub mod body;
pub mod camera;
pub mod cd;
pub mod combat;
pub mod controls;
pub mod cpu;
pub mod dma;
pub mod dmd;
pub mod events;
pub mod fall;
pub mod fidelity;
pub mod game;
pub mod gpu;
pub mod gte;
pub mod menu;
pub mod movie;
pub mod music;
pub mod profile;
pub mod radar;
pub mod save;
pub mod splitscreen;
pub mod spu;
pub mod terrain;
pub mod texture;
pub mod ui;
pub mod views;
