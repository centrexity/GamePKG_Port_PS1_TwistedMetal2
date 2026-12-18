// PlayStation 1 Hardware Runtime for Statically Recompiled Twisted Metal 2 (USA).
// Owns 2 MiB main RAM, 1 KiB scratchpad, CPU registers (driven exclusively by
// statically recompiled Rust in crate::recomp — zero opcode fetch/decode),
// all 7 DMA channels, 3 Root Counters, Interrupt Controller, GTE, GPU, SPU,
// MDEC, CD-ROM, SIO0 Joypad, and BIOS HLE.
// 100% pure Rust, zero crates, GamePKG-scanner-clean.

pub mod bios;
pub mod cdrom;
pub mod disc;
pub mod gpu;
pub mod gte;
pub mod mdec;
pub mod pad;
pub mod spu;

use crate::psx::bios::Bios;
use crate::psx::cdrom::Cdrom;
use crate::psx::disc::Disc;
use crate::psx::gpu::Gpu;
use crate::psx::gte::Gte;
use crate::psx::mdec::Mdec;
use crate::psx::pad::Pad;
use crate::psx::spu::Spu;

pub const RAM_BYTES: usize = 2 * 1024 * 1024;
pub const RAM_WORDS: usize = RAM_BYTES / 4;
pub const SCRATCHPAD_BYTES: usize = 1024;
pub const SCRATCHPAD_WORDS: usize = SCRATCHPAD_BYTES / 4;

// PS1 NTSC timing: 33,868,800 Hz / 59.94 Hz = 565,045 cycles/frame (263 scanlines)
pub const CYCLES_PER_SCANLINE: u64 = 2148;
pub const SCANLINES_PER_FRAME: u32 = 263;
pub const VBLANK_SCANLINE: u32 = 240;

pub struct DmaChan {
    pub madr: u32,
    pub bcr: u32,
    pub chcr: u32,
}

impl DmaChan {
    pub fn new() -> DmaChan {
        DmaChan { madr: 0, bcr: 0, chcr: 0 }
    }
}

pub struct Timer {
    pub count: u32,
    pub mode: u32,
    pub target: u32,
    pub div_acc: u64,
}

impl Timer {
    pub fn new() -> Timer {
        Timer { count: 0, mode: 0, target: 0, div_acc: 0 }
    }
}

pub struct Psx {
    // R3000A CPU state (statically compiled code operates directly on these fields)
    pub r: [u32; 32],
    pub hi: u32,
    pub lo: u32,
    pub pc: u32,
    pub cop0_sr: u32,
    pub cop0_cause: u32,
    pub cop0_epc: u32,
    pub cycles: u64,
    pub next_event: u64,

    // Memory (fixed-size word arrays eliminate bounds checks and byte-packing)
    pub ram: Box<[u32; RAM_WORDS]>,
    pub scratchpad: [u32; SCRATCHPAD_WORDS],

    // Interrupt Controller
    pub i_stat: u32,
    pub i_mask: u32,

    // DMA Controller
    pub dma: [DmaChan; 7],
    pub dpcr: u32,
    pub dicr: u32,

    // Root Counters (Timers 0, 1, 2)
    pub timers: [Timer; 3],

    // Subsystems
    pub gte: Gte,
    pub gpu: Gpu,
    pub spu: Spu,
    pub mdec: Mdec,
    pub cdrom: Cdrom,
    pub pad: Pad,
    pub bios: Bios,
    pub disc: Disc,

    // Frame / execution diagnostics
    pub total_frames: u64,
    pub scanline: u32,
    pub halted: bool,
    pub uncompiled_pc: u32,
    pub unhandled_op_pc: u32,
}

fn rd32_le(b: &[u8], off: usize) -> u32 {
    (b[off] as u32)
        | ((b[off + 1] as u32) << 8)
        | ((b[off + 2] as u32) << 16)
        | ((b[off + 3] as u32) << 24)
}

impl Psx {
    pub fn new(disc: Disc, render_scale: u32) -> Psx {
        let mut ram_vec = Vec::with_capacity(RAM_WORDS);
        ram_vec.resize(RAM_WORDS, 0u32);
        let mut ram: Box<[u32; RAM_WORDS]> = match ram_vec.into_boxed_slice().try_into() {
            Ok(b) => b,
            Err(_) => loop {},
        };

        // Load SCUS_943.06 PS-X EXE into Main RAM (word-aligned fast path + byte fallback)
        let pc0 = rd32_le(&disc.exe_bytes, 0x10);
        let init_gp = rd32_le(&disc.exe_bytes, 0x14);
        let t_addr = rd32_le(&disc.exe_bytes, 0x18) & 0x001F_FFFF;
        let t_size = rd32_le(&disc.exe_bytes, 0x1C) as usize;
        let sp_addr = rd32_le(&disc.exe_bytes, 0x30);
        let sp_off = rd32_le(&disc.exe_bytes, 0x34);

        let dst = t_addr as usize;
        let avail = disc.exe_bytes.len().saturating_sub(2048);
        let copy_len = if t_size < avail { t_size } else { avail };
        if dst + copy_len <= RAM_BYTES {
            let mut off = 0usize;
            if (dst & 3) == 0 {
                let words = copy_len >> 2;
                let mut w_i = 0usize;
                let base_w = dst >> 2;
                while w_i < words {
                    ram[base_w + w_i] = rd32_le(&disc.exe_bytes, 2048 + (w_i << 2));
                    w_i += 1;
                }
                off = words << 2;
            }
            while off < copy_len {
                let b_addr = dst + off;
                let w_idx = (b_addr >> 2) & 0x7_FFFF;
                let sh = ((b_addr & 3) as u32) << 3;
                let b_val = disc.exe_bytes[2048 + off] as u32;
                ram[w_idx] = (ram[w_idx] & !(0xFFu32 << sh)) | (b_val << sh);
                off += 1;
            }
        }

        // Write standard PS1 BIOS RAM info words (0x8000_0060..0x8000_00FF) expected by PsyQ
        // RAM size = 2 MiB at 0x60
        ram[0x60 >> 2] = 2u32 * 1024 * 1024;

        let mut r = [0u32; 32];
        r[28] = init_gp;
        let sp = if sp_addr != 0 { sp_addr.wrapping_add(sp_off) } else { 0x801F_FFF0 };
        r[29] = sp;
        r[30] = sp;

        Psx {
            r,
            hi: 0,
            lo: 0,
            pc: pc0,
            cop0_sr: 0x1000_0401, // CU0 + IM2 + IEc enabled (post-BIOS boot state)
            cop0_cause: 0,
            cop0_epc: 0,
            cycles: 0,
            next_event: CYCLES_PER_SCANLINE,
            ram,
            scratchpad: [0u32; SCRATCHPAD_WORDS],
            i_stat: 0,
            i_mask: 0,
            dma: [
                DmaChan::new(),
                DmaChan::new(),
                DmaChan::new(),
                DmaChan::new(),
                DmaChan::new(),
                DmaChan::new(),
                DmaChan::new(),
            ],
            dpcr: 0x0765_4321,
            dicr: 0,
            timers: [Timer::new(), Timer::new(), Timer::new()],
            gte: Gte::new(),
            gpu: Gpu::new(render_scale),
            spu: Spu::new(),
            mdec: Mdec::new(),
            cdrom: Cdrom::new(),
            pad: Pad::new(),
            bios: Bios::new(),
            disc,
            total_frames: 0,
            scanline: 0,
            halted: false,
            uncompiled_pc: 0,
            unhandled_op_pc: 0,
        }
    }

    pub fn set_pad_buttons(&mut self, port: usize, mask: u16) {
        self.pad.buttons[port & 1] = mask;
    }

    // ---- CPU ALU / Unaligned Memory Helpers called by statically recompiled code ----

    pub fn op_mult(&mut self, a: u32, b: u32) {
        let prod = ((a as i32) as i64).wrapping_mul((b as i32) as i64) as u64;
        self.lo = prod as u32;
        self.hi = (prod >> 32) as u32;
    }

    pub fn op_multu(&mut self, a: u32, b: u32) {
        let prod = (a as u64).wrapping_mul(b as u64);
        self.lo = prod as u32;
        self.hi = (prod >> 32) as u32;
    }

    pub fn op_div(&mut self, a: u32, b: u32) {
        let n = a as i32;
        let d = b as i32;
        if d == 0 {
            self.lo = if n >= 0 { 0xFFFF_FFFF } else { 1 };
            self.hi = a;
        } else if n == i32::MIN && d == -1 {
            self.lo = 0x8000_0000;
            self.hi = 0;
        } else {
            self.lo = (n / d) as u32;
            self.hi = (n % d) as u32;
        }
    }

    pub fn op_divu(&mut self, a: u32, b: u32) {
        if b == 0 {
            self.lo = 0xFFFF_FFFF;
            self.hi = a;
        } else {
            self.lo = a / b;
            self.hi = a % b;
        }
    }

    pub fn op_lwl(&mut self, addr: u32, cur: u32) -> u32 {
        let aligned = addr & !3;
        let word = self.r32(aligned);
        match addr & 3 {
            0 => (cur & 0x00FF_FFFF) | (word << 24),
            1 => (cur & 0x0000_FFFF) | (word << 16),
            2 => (cur & 0x0000_00FF) | (word << 8),
            _ => word,
        }
    }

    pub fn op_lwr(&mut self, addr: u32, cur: u32) -> u32 {
        let aligned = addr & !3;
        let word = self.r32(aligned);
        match addr & 3 {
            0 => word,
            1 => (cur & 0xFF00_0000) | (word >> 8),
            2 => (cur & 0xFFFF_0000) | (word >> 16),
            _ => (cur & 0xFFFF_FF00) | (word >> 24),
        }
    }

    pub fn op_swl(&mut self, addr: u32, val: u32) {
        let aligned = addr & !3;
        let cur = self.r32(aligned);
        let out = match addr & 3 {
            0 => (cur & 0xFFFF_FF00) | (val >> 24),
            1 => (cur & 0xFFFF_0000) | (val >> 16),
            2 => (cur & 0xFF00_0000) | (val >> 8),
            _ => val,
        };
        self.w32(aligned, out);
    }

    pub fn op_swr(&mut self, addr: u32, val: u32) {
        let aligned = addr & !3;
        let cur = self.r32(aligned);
        let out = match addr & 3 {
            0 => val,
            1 => (cur & 0x0000_00FF) | (val << 8),
            2 => (cur & 0x0000_FFFF) | (val << 16),
            _ => (cur & 0x00FF_FFFF) | (val << 24),
        };
        self.w32(aligned, out);
    }

    // ---- COP0 ----

    pub fn cop0_read(&self, reg: u32) -> u32 {
        match reg & 31 {
            12 => self.cop0_sr,
            13 => {
                let irq_bit = if (self.i_stat & self.i_mask) != 0 { 0x0400 } else { 0 };
                (self.cop0_cause & !0x0400) | irq_bit
            }
            14 => self.cop0_epc,
            15 => 0x0000_0002, // R3000A PRId
            _ => 0,
        }
    }

    pub fn cop0_write(&mut self, reg: u32, val: u32) {
        match reg & 31 {
            12 => { self.cop0_sr = val; }
            13 => { self.cop0_cause = (self.cop0_cause & !0x0300) | (val & 0x0300); }
            _ => {}
        }
    }

    pub fn cop0_rfe(&mut self) {
        let mode = self.cop0_sr & 0x3F;
        self.cop0_sr = (self.cop0_sr & !0x0F) | (mode >> 2);
    }

    // ---- BIOS / Exception Hooks ----

    pub fn bios_call(&mut self, vec: u32) {
        crate::psx::bios::handle_bios_call(self, vec);
    }

    pub fn bios_exception_return(&mut self) {
        // Sentinel reached by nested BIOS callback
    }

    pub fn on_syscall(&mut self, va: u32) {
        crate::psx::bios::handle_syscall(self, va);
    }

    pub fn on_break(&mut self, va: u32) {
        self.pc = va.wrapping_add(4);
    }

    pub fn on_uncompiled(&mut self) {
        self.uncompiled_pc = self.pc;
        self.halted = true;
    }

    pub fn on_unhandled_op(&mut self, va: u32, _w: u32) {
        self.unhandled_op_pc = va;
        self.halted = true;
    }

    // ---- Memory Bus (2 MiB Main RAM + 1 KiB Scratchpad + Full PS1 MMIO) ----

    pub fn w32_ram(&mut self, word_idx: usize, val: u32) {
        if (self.cop0_sr & 0x0001_0000) == 0 {
            self.ram[word_idx & 0x7_FFFF] = val;
        }
    }

    pub fn w16_ram(&mut self, word_idx: usize, sh: u32, val: u16) {
        if (self.cop0_sr & 0x0001_0000) == 0 {
            let idx = word_idx & 0x7_FFFF;
            self.ram[idx] = (self.ram[idx] & !(0xFFFFu32 << sh)) | ((val as u32) << sh);
        }
    }

    pub fn w8_ram(&mut self, word_idx: usize, sh: u32, val: u8) {
        if (self.cop0_sr & 0x0001_0000) == 0 {
            let idx = word_idx & 0x7_FFFF;
            self.ram[idx] = (self.ram[idx] & !(0xFFu32 << sh)) | ((val as u32) << sh);
        }
    }

    pub fn r8(&mut self, addr: u32) -> u8 {
        let phys = addr & 0x1FFF_FFFF;
        if phys < 0x0080_0000 {
            let w = self.ram[((phys >> 2) & 0x7_FFFF) as usize];
            return ((w >> ((phys & 3) << 3)) & 0xFF) as u8;
        }
        if phys >= 0x1F80_0000 && phys < 0x1F80_0400 {
            let w = self.scratchpad[((phys >> 2) & 0xFF) as usize];
            return ((w >> ((phys & 3) << 3)) & 0xFF) as u8;
        }
        if phys >= 0x1F80_1000 && phys < 0x1F80_2000 {
            return self.mmio_r8(phys);
        }
        if phys >= 0x1FC0_0000 && phys < 0x1FC8_0000 {
            // Minimal BIOS ROM version string at 0xBFC7_FF32 if ever probed
            return 0;
        }
        0
    }

    pub fn r16(&mut self, addr: u32) -> u16 {
        let phys = addr & 0x1FFF_FFFE;
        if phys < 0x0080_0000 {
            let w = self.ram[((phys >> 2) & 0x7_FFFF) as usize];
            return ((w >> ((phys & 2) << 3)) & 0xFFFF) as u16;
        }
        if phys >= 0x1F80_0000 && phys < 0x1F80_0400 {
            let w = self.scratchpad[((phys >> 2) & 0xFF) as usize];
            return ((w >> ((phys & 2) << 3)) & 0xFFFF) as u16;
        }
        if phys >= 0x1F80_1000 && phys < 0x1F80_2000 {
            return self.mmio_r16(phys);
        }
        0
    }

    pub fn r32(&mut self, addr: u32) -> u32 {
        let phys = addr & 0x1FFF_FFFC;
        if phys < 0x0080_0000 {
            return self.ram[((phys >> 2) & 0x7_FFFF) as usize];
        }
        if phys >= 0x1F80_0000 && phys < 0x1F80_0400 {
            return self.scratchpad[((phys >> 2) & 0xFF) as usize];
        }
        if phys >= 0x1F80_1000 && phys < 0x1F80_2000 {
            return self.mmio_r32(phys);
        }
        0
    }

    pub fn w8(&mut self, addr: u32, val: u8) {
        if (self.cop0_sr & 0x0001_0000) != 0 {
            return; // Cache isolated
        }
        let phys = addr & 0x1FFF_FFFF;
        if phys < 0x0080_0000 {
            let idx = ((phys >> 2) & 0x7_FFFF) as usize;
            let sh = (phys & 3) << 3;
            self.ram[idx] = (self.ram[idx] & !(0xFFu32 << sh)) | ((val as u32) << sh);
            return;
        }
        if phys >= 0x1F80_0000 && phys < 0x1F80_0400 {
            let idx = ((phys >> 2) & 0xFF) as usize;
            let sh = (phys & 3) << 3;
            self.scratchpad[idx] = (self.scratchpad[idx] & !(0xFFu32 << sh)) | ((val as u32) << sh);
            return;
        }
        if phys >= 0x1F80_1000 && phys < 0x1F80_2000 {
            self.mmio_w8(phys, val);
        }
    }

    pub fn w16(&mut self, addr: u32, val: u16) {
        if (self.cop0_sr & 0x0001_0000) != 0 {
            return;
        }
        let phys = addr & 0x1FFF_FFFE;
        if phys < 0x0080_0000 {
            let idx = ((phys >> 2) & 0x7_FFFF) as usize;
            let sh = (phys & 2) << 3;
            self.ram[idx] = (self.ram[idx] & !(0xFFFFu32 << sh)) | ((val as u32) << sh);
            return;
        }
        if phys >= 0x1F80_0000 && phys < 0x1F80_0400 {
            let idx = ((phys >> 2) & 0xFF) as usize;
            let sh = (phys & 2) << 3;
            self.scratchpad[idx] = (self.scratchpad[idx] & !(0xFFFFu32 << sh)) | ((val as u32) << sh);
            return;
        }
        if phys >= 0x1F80_1000 && phys < 0x1F80_2000 {
            self.mmio_w16(phys, val);
        }
    }

    pub fn w32(&mut self, addr: u32, val: u32) {
        if (self.cop0_sr & 0x0001_0000) != 0 {
            return;
        }
        let phys = addr & 0x1FFF_FFFC;
        if phys < 0x0080_0000 {
            self.ram[((phys >> 2) & 0x7_FFFF) as usize] = val;
            return;
        }
        if phys >= 0x1F80_0000 && phys < 0x1F80_0400 {
            self.scratchpad[((phys >> 2) & 0xFF) as usize] = val;
            return;
        }
        if phys >= 0x1F80_1000 && phys < 0x1F80_2000 {
            self.mmio_w32(phys, val);
        }
    }

    fn mmio_r8(&mut self, phys: u32) -> u8 {
        match phys {
            0x1F80_1040 => self.pad.read_data(),
            0x1F80_1800..=0x1F80_1803 => self.cdrom.read8(phys - 0x1F80_1800),
            _ => {
                let shift = (phys & 3) * 8;
                ((self.mmio_r32(phys & !3) >> shift) & 0xFF) as u8
            }
        }
    }

    fn mmio_r16(&mut self, phys: u32) -> u16 {
        if phys >= 0x1F80_1C00 && phys < 0x1F80_2000 {
            return self.spu.read16(phys - 0x1F80_1C00);
        }
        match phys {
            0x1F80_1040 => self.pad.read_data() as u16,
            0x1F80_1044 => self.pad.read_stat() as u16,
            0x1F80_1048 => self.pad.mode,
            0x1F80_104A => self.pad.ctrl,
            0x1F80_104E => self.pad.baud,
            0x1F80_1070 => self.i_stat as u16,
            0x1F80_1074 => self.i_mask as u16,
            0x1F80_1100..=0x1F80_112F => self.timer_read(phys) as u16,
            _ => {
                let shift = (phys & 2) * 8;
                ((self.mmio_r32(phys & !3) >> shift) & 0xFFFF) as u16
            }
        }
    }

    fn mmio_r32(&mut self, phys: u32) -> u32 {
        if phys >= 0x1F80_1C00 && phys < 0x1F80_2000 {
            let lo = self.spu.read16(phys - 0x1F80_1C00) as u32;
            let hi = self.spu.read16(phys - 0x1F80_1C00 + 2) as u32;
            return lo | (hi << 16);
        }
        match phys {
            0x1F80_1040 => self.pad.read_data() as u32,
            0x1F80_1044 => self.pad.read_stat(),
            0x1F80_1070 => self.i_stat,
            0x1F80_1074 => self.i_mask,
            0x1F80_1080..=0x1F80_10EF => {
                let ch = ((phys - 0x1F80_1080) >> 4) as usize;
                match phys & 0xF {
                    0x0 => self.dma[ch].madr,
                    0x4 => self.dma[ch].bcr,
                    0x8 => self.dma[ch].chcr,
                    _ => 0,
                }
            }
            0x1F80_10F0 => self.dpcr,
            0x1F80_10F4 => self.dicr,
            0x1F80_1100..=0x1F80_112F => self.timer_read(phys),
            0x1F80_1800 => {
                let b0 = self.cdrom.read8(0) as u32;
                let b1 = self.cdrom.read8(1) as u32;
                let b2 = self.cdrom.read8(2) as u32;
                let b3 = self.cdrom.read8(3) as u32;
                b0 | (b1 << 8) | (b2 << 16) | (b3 << 24)
            }
            0x1F80_1810 => self.gpu.read_data(),
            0x1F80_1814 => self.gpu.stat(),
            0x1F80_1820 => self.mdec.read_data(),
            0x1F80_1824 => self.mdec.read_stat(),
            _ => 0,
        }
    }

    fn mmio_w8(&mut self, phys: u32, val: u8) {
        match phys {
            0x1F80_1040 => {
                if self.pad.write_tx(val) {
                    self.i_stat |= 1 << 7; // SIO0 IRQ
                }
            }
            0x1F80_10F0..=0x1F80_10F3 => {
                let sh = (phys & 3) * 8;
                self.dpcr = (self.dpcr & !(0xFFu32 << sh)) | ((val as u32) << sh);
            }
            0x1F80_10F4..=0x1F80_10F7 => {
                let lane = phys & 3;
                if lane == 3 {
                    let ack = ((val & 0x7F) as u32) << 24;
                    self.dicr &= !ack;
                } else {
                    let sh = lane * 8;
                    self.dicr = (self.dicr & !(0xFFu32 << sh)) | ((val as u32) << sh);
                }
                self.update_dicr_master();
            }
            0x1F80_1800..=0x1F80_1803 => {
                if self.cdrom.write8(phys - 0x1F80_1800, val, &self.disc) {
                    self.i_stat |= 1 << 2; // CDROM IRQ
                }
            }
            _ => {}
        }
    }

    fn mmio_w16(&mut self, phys: u32, val: u16) {
        if phys >= 0x1F80_1C00 && phys < 0x1F80_2000 {
            self.spu.write16(phys - 0x1F80_1C00, val);
            return;
        }
        match phys {
            0x1F80_1040 => {
                if self.pad.write_tx((val & 0xFF) as u8) {
                    self.i_stat |= 1 << 7;
                }
            }
            0x1F80_1048 => { self.pad.mode = val; }
            0x1F80_104A => { self.pad.write_ctrl(val); }
            0x1F80_104E => { self.pad.baud = val; }
            0x1F80_1070 => { self.i_stat &= val as u32; }
            0x1F80_1074 => { self.i_mask = (val as u32) & 0x7FF; }
            0x1F80_10F0 => { self.dpcr = (self.dpcr & 0xFFFF_0000) | (val as u32); }
            0x1F80_10F2 => { self.dpcr = (self.dpcr & 0x0000_FFFF) | ((val as u32) << 16); }
            0x1F80_10F4 => {
                self.dicr = (self.dicr & 0xFFFF_0000) | (val as u32);
                self.update_dicr_master();
            }
            0x1F80_10F6 => {
                let lo_en = ((val & 0xFF) as u32) << 16;
                let ack = (((val >> 8) & 0x7F) as u32) << 24;
                let kept_flags = (self.dicr & 0x7F00_0000) & !ack;
                self.dicr = (self.dicr & 0x0000_FFFF) | lo_en | kept_flags;
                self.update_dicr_master();
            }
            0x1F80_1100..=0x1F80_112F => { self.timer_write(phys, val as u32); }
            _ => {}
        }
    }

    fn mmio_w32(&mut self, phys: u32, val: u32) {
        if phys >= 0x1F80_1C00 && phys < 0x1F80_2000 {
            self.spu.write16(phys - 0x1F80_1C00, (val & 0xFFFF) as u16);
            self.spu.write16(phys - 0x1F80_1C00 + 2, (val >> 16) as u16);
            return;
        }
        match phys {
            0x1F80_1040 => {
                if self.pad.write_tx((val & 0xFF) as u8) {
                    self.i_stat |= 1 << 7;
                }
            }
            0x1F80_1070 => { self.i_stat &= val; }
            0x1F80_1074 => { self.i_mask = val & 0x7FF; }
            0x1F80_1080..=0x1F80_10EF => {
                let ch = ((phys - 0x1F80_1080) >> 4) as usize;
                match phys & 0xF {
                    0x0 => { self.dma[ch].madr = val & 0x00FF_FFFF; }
                    0x4 => { self.dma[ch].bcr = val; }
                    0x8 => {
                        self.dma[ch].chcr = val;
                        let enabled = (self.dpcr & (1 << (ch * 4 + 3))) != 0;
                        let start = (val & (1 << 24)) != 0;
                        let trigger = (val & (1 << 28)) != 0 || ((val >> 9) & 3) != 0;
                        if enabled && start && trigger {
                            self.exec_dma(ch);
                        }
                    }
                    _ => {}
                }
            }
            0x1F80_10F0 => { self.dpcr = val; }
            0x1F80_10F4 => {
                let ack = val & 0x7F00_0000;
                let kept_flags = (self.dicr & 0x7F00_0000) & !ack;
                self.dicr = (val & 0x00FF_FFFF) | kept_flags;
                self.update_dicr_master();
            }
            0x1F80_1100..=0x1F80_112F => { self.timer_write(phys, val); }
            0x1F80_1810 => { self.gpu.gp0(val); }
            0x1F80_1814 => { self.gpu.gp1(val); }
            0x1F80_1820 => { self.mdec.write_cmd(val); }
            0x1F80_1824 => { self.mdec.write_ctrl(val); }
            _ => {}
        }
    }

    // ---- DMA Controller ----

    fn update_dicr_master(&mut self) {
        let force = (self.dicr & (1 << 15)) != 0;
        let master_en = (self.dicr & (1 << 23)) != 0;
        let irq_en = (self.dicr >> 16) & 0x7F;
        let irq_fl = (self.dicr >> 24) & 0x7F;
        let master = force || (master_en && (irq_en & irq_fl) != 0);
        if master {
            self.dicr |= 1 << 31;
        } else {
            self.dicr &= !(1 << 31);
        }
    }

    fn finish_dma_irq(&mut self, ch: usize) {
        self.dma[ch].chcr &= !((1 << 24) | (1 << 28));
        if (self.dicr & (1 << (16 + ch))) != 0 {
            self.dicr |= 1 << (24 + ch);
            let prev_master = (self.dicr & (1 << 31)) != 0;
            self.update_dicr_master();
            if !prev_master && (self.dicr & (1 << 31)) != 0 {
                self.i_stat |= 1 << 3; // DMA IRQ
            }
        }
    }

    fn exec_dma(&mut self, ch: usize) {
        let chcr = self.dma[ch].chcr;
        let to_ram = (chcr & 1) == 0;
        let step: i32 = if (chcr & 2) != 0 { -4 } else { 4 };
        let sync_mode = (chcr >> 9) & 3;
        let mut addr = self.dma[ch].madr & 0x001F_FFFC;

        match ch {
            6 => {
                // OTC: Clear Ordering Table (backwards linked list)
                let mut count = self.dma[6].bcr & 0xFFFF;
                if count == 0 { count = 0x10000; }
                while count > 0 {
                    let next = if count == 1 { 0x00FF_FFFF } else { addr.wrapping_sub(4) & 0x001F_FFFF };
                    self.ram[((addr >> 2) & 0x7_FFFF) as usize] = next;
                    addr = addr.wrapping_sub(4) & 0x001F_FFFC;
                    count -= 1;
                }
            }
            2 => {
                // GPU DMA
                if sync_mode == 2 {
                    // Linked-list Ordering Table
                    let mut guard = 0u32;
                    while guard < 131_072 {
                        let hdr = self.ram[((addr >> 2) & 0x7_FFFF) as usize];
                        let words = (hdr >> 24) & 0xFF;
                        let mut k = 0u32;
                        let mut p_w = ((addr >> 2) + 1) & 0x7_FFFF;
                        while k < words {
                            let w = self.ram[p_w as usize];
                            self.gpu.gp0(w);
                            p_w = (p_w + 1) & 0x7_FFFF;
                            k += 1;
                        }
                        let next = hdr & 0x00FF_FFFF;
                        if (next & 0x0080_0000) != 0 || next == 0x00FF_FFFF {
                            break;
                        }
                        addr = next & 0x001F_FFFC;
                        guard += 1;
                    }
                } else {
                    let words = if sync_mode == 0 {
                        let n = self.dma[2].bcr & 0xFFFF;
                        if n == 0 { 0x10000 } else { n }
                    } else {
                        let bs = self.dma[2].bcr & 0xFFFF;
                        let ba = (self.dma[2].bcr >> 16) & 0xFFFF;
                        bs * ba
                    };
                    let mut k = 0u32;
                    while k < words {
                        let w_idx = ((addr >> 2) & 0x7_FFFF) as usize;
                        if to_ram {
                            self.ram[w_idx] = self.gpu.read_data();
                        } else {
                            let w = self.ram[w_idx];
                            self.gpu.gp0(w);
                        }
                        addr = (addr as i32).wrapping_add(step) as u32 & 0x001F_FFFC;
                        k += 1;
                    }
                }
            }
            3 => {
                // CDROM -> RAM
                let mut words = self.dma[3].bcr & 0xFFFF;
                if words == 0 { words = 0x10000; }
                let mut k = 0u32;
                while k < words {
                    let w = self.cdrom.read_data_u32();
                    self.ram[((addr >> 2) & 0x7_FFFF) as usize] = w;
                    addr = (addr as i32).wrapping_add(step) as u32 & 0x001F_FFFC;
                    k += 1;
                }
            }
            4 => {
                // SPU DMA (RAM <-> SPU RAM)
                let bs = self.dma[4].bcr & 0xFFFF;
                let ba = (self.dma[4].bcr >> 16) & 0xFFFF;
                let words = if sync_mode == 0 {
                    if bs == 0 { 0x10000 } else { bs }
                } else {
                    bs * ba
                };
                let mut k = 0u32;
                while k < words {
                    let w_idx = ((addr >> 2) & 0x7_FFFF) as usize;
                    if to_ram {
                        let lo = self.spu.read_ram_u16() as u32;
                        let hi = self.spu.read_ram_u16() as u32;
                        self.ram[w_idx] = lo | (hi << 16);
                    } else {
                        let w = self.ram[w_idx];
                        self.spu.write_ram_u16((w & 0xFFFF) as u16);
                        self.spu.write_ram_u16((w >> 16) as u16);
                    }
                    addr = (addr as i32).wrapping_add(step) as u32 & 0x001F_FFFC;
                    k += 1;
                }
            }
            0 => {
                // MDEC-in (RAM -> MDEC)
                let bs = self.dma[0].bcr & 0xFFFF;
                let ba = (self.dma[0].bcr >> 16) & 0xFFFF;
                let words = if sync_mode == 0 { bs } else { bs * ba };
                let mut k = 0u32;
                while k < words {
                    let w = self.ram[((addr >> 2) & 0x7_FFFF) as usize];
                    self.mdec.write_cmd(w);
                    addr = (addr as i32).wrapping_add(step) as u32 & 0x001F_FFFC;
                    k += 1;
                }
                self.dma[0].madr = addr;
                self.finish_dma_irq(0);
                // If DMA1 (MDEC-out) was armed before DMA0 ran, fulfill it now!
                if (self.dma[1].chcr & (1 << 24)) != 0
                    && (self.dpcr & (1 << (1 * 4 + 3))) != 0
                    && self.mdec.out_pos < self.mdec.out_words.len()
                {
                    self.exec_dma(1);
                }
                return;
            }
            1 => {
                // MDEC-out (MDEC -> RAM): defer if MDEC has not decoded output yet
                if self.mdec.out_pos >= self.mdec.out_words.len() {
                    return;
                }
                let bs = self.dma[1].bcr & 0xFFFF;
                let ba = (self.dma[1].bcr >> 16) & 0xFFFF;
                let words = if sync_mode == 0 { bs } else { bs * ba };
                let mut k = 0u32;
                while k < words {
                    let w = self.mdec.read_data();
                    self.ram[((addr >> 2) & 0x7_FFFF) as usize] = w;
                    addr = (addr as i32).wrapping_add(step) as u32 & 0x001F_FFFC;
                    k += 1;
                }
            }
            _ => {}
        }

        self.dma[ch].madr = addr;
        self.finish_dma_irq(ch);
    }

    // ---- Root Counters / Timers ----

    fn timer_read(&mut self, phys: u32) -> u32 {
        let idx = ((phys - 0x1F80_1100) >> 4) as usize;
        if idx >= 3 {
            return 0;
        }
        match phys & 0xF {
            0x0 => self.timers[idx].count & 0xFFFF,
            0x4 => {
                let m = self.timers[idx].mode;
                // Bits 11 & 12 (reached target / overflow) clear on read
                self.timers[idx].mode &= !0x1800;
                m
            }
            0x8 => self.timers[idx].target & 0xFFFF,
            _ => 0,
        }
    }

    fn timer_write(&mut self, phys: u32, val: u32) {
        let idx = ((phys - 0x1F80_1100) >> 4) as usize;
        if idx >= 3 {
            return;
        }
        match phys & 0xF {
            0x0 => { self.timers[idx].count = val & 0xFFFF; }
            0x4 => {
                self.timers[idx].mode = (val & 0x3FF) | 0x0400;
                self.timers[idx].count = 0;
            }
            0x8 => { self.timers[idx].target = val & 0xFFFF; }
            _ => {}
        }
    }

    fn tick_timers(&mut self, delta: u64, hblank_pulse: bool) {
        let mut idx = 0usize;
        while idx < 3 {
            let mode = self.timers[idx].mode;
            let clk_src = (mode >> 8) & 3;
            let inc = match idx {
                0 => {
                    if (clk_src & 1) != 0 { delta / 4 } else { delta }
                }
                1 => {
                    if (clk_src & 1) != 0 {
                        if hblank_pulse { 1 } else { 0 }
                    } else {
                        delta
                    }
                }
                _ => {
                    if clk_src >= 2 {
                        self.timers[2].div_acc += delta;
                        let q = self.timers[2].div_acc >> 3;
                        self.timers[2].div_acc &= 7;
                        q
                    } else {
                        delta
                    }
                }
            };

            if inc > 0 {
                let old = self.timers[idx].count;
                let mut next = old + (inc as u32);
                let tgt = self.timers[idx].target;
                let reset_on_tgt = (mode & 8) != 0;
                let mut fire_irq = false;

                if tgt > 0 && old < tgt && next >= tgt {
                    self.timers[idx].mode |= 1 << 11;
                    if (mode & (1 << 4)) != 0 {
                        fire_irq = true;
                    }
                    if reset_on_tgt {
                        next %= tgt;
                    }
                }
                if next >= 0x10000 {
                    self.timers[idx].mode |= 1 << 12;
                    if (mode & (1 << 5)) != 0 {
                        fire_irq = true;
                    }
                    next &= 0xFFFF;
                }
                self.timers[idx].count = next;
                if fire_irq {
                    self.i_stat |= 1 << (4 + idx);
                }
            }
            idx += 1;
        }
    }

    fn check_irq(&mut self) {
        if !self.bios.saved_frame.active
            && (self.i_stat & self.i_mask) != 0
            && (self.cop0_sr & 0x0401) == 0x0401
        {
            crate::psx::bios::enter_irq_exception(self);
        }
    }

    // Run exactly one NTSC video frame (263 scanlines = 564,924 CPU cycles)
    // using 100% statically recompiled Rust code. Zero emulation.
    pub fn run_frame(&mut self) {
        if self.gpu.prims_this_frame > 0 {
            self.gpu.prims_last_frame = self.gpu.prims_this_frame;
        } else if (self.total_frames & 3) == 0 {
            self.gpu.prims_last_frame = 0;
        }
        self.gpu.prims_this_frame = 0;

        let mut line = 0u32;
        while line < SCANLINES_PER_FRAME && !self.halted {
            self.scanline = line;
            self.gpu.odd_line = (line & 1) != 0;
            let target_cycles = self.cycles + CYCLES_PER_SCANLINE;
            self.next_event = target_cycles;

            let start_cycles = self.cycles;
            while self.cycles < target_cycles && !self.halted {
                self.check_irq();
                crate::recomp::dispatch::dispatch(self);
            }
            let elapsed = self.cycles.saturating_sub(start_cycles);

            // Advance Root Counters and CD-ROM drive
            self.tick_timers(elapsed, true);
            if self.cdrom.tick(elapsed as i64, &mut self.disc, &mut self.spu) {
                self.i_stat |= 1 << 2; // CDROM IRQ
            }

            if line == VBLANK_SCANLINE {
                self.i_stat |= 1; // VBlank IRQ
            }
            self.check_irq();
            line += 1;
        }

        // Generate 800 stereo frames at 48,000 Hz for this 60 Hz frame
        let _ = self.spu.generate_frame_48k(800);
        self.total_frames += 1;
    }
}
