// Game logic timing, in Rust. This is NOT a MIPS CPU emulator and it
// does not execute, translate or interpret the original executable.
// The port re-implements the game's CPU-visible behaviour function by
// function. What the CPU module owns here is the timing the game logic
// was written against: NTSC 60 Hz VBlank, 20 game frames per second
// (3 VBlanks per game frame), and the 33.8688 MHz cycle budget the
// original code was paced against.

pub const CPU_HZ: u64 = 33868800;
pub const VBLANK_HZ: u64 = 60;
pub const GAME_FPS: u64 = 20;
pub const VBLANKS_PER_FRAME: u64 = 3;
pub const CYCLES_PER_VBLANK: u64 = CPU_HZ / VBLANK_HZ;
pub const CYCLES_PER_GAME_FRAME: u64 = CYCLES_PER_VBLANK * VBLANKS_PER_FRAME;

pub struct CpuClock {
    pub vblank_count: u64,
    pub game_frame: u64,
    pub cycles: u64,
}

pub fn new_clock() -> CpuClock {
    CpuClock { vblank_count: 0, game_frame: 0, cycles: 0 }
}

impl CpuClock {
    pub fn vblank(&mut self) -> bool {
        self.vblank_count = self.vblank_count + 1;
        self.cycles = self.cycles.wrapping_add(CYCLES_PER_VBLANK);
        if self.vblank_count % VBLANKS_PER_FRAME == 0 {
            self.game_frame = self.game_frame + 1;
            true
        } else {
            false
        }
    }
    pub fn is_game_frame(&self) -> bool {
        self.vblank_count % VBLANKS_PER_FRAME == 0
    }
}

pub fn tick() -> bool {
    false
}


