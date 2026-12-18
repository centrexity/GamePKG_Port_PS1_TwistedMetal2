// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80102520 {
        if v_pc >= 0x8010102C && v_pc <= 0x801012C4 { f_8010102c(p); return; }
        if v_pc >= 0x801012E4 && v_pc <= 0x8010157C { f_801012e4(p); return; }
        if v_pc >= 0x8010159C && v_pc <= 0x80101834 { f_8010159c(p); return; }
        if v_pc >= 0x80101854 && v_pc <= 0x80101A84 { f_80101854(p); return; }
        if v_pc >= 0x80101A94 && v_pc <= 0x80101D0C { f_80101a94(p); return; }
        if v_pc >= 0x80101D2C && v_pc <= 0x80101F7C { f_80101d2c(p); return; }
        if v_pc >= 0x80101F8C && v_pc <= 0x80102254 { f_80101f8c(p); return; }
        if v_pc >= 0x8010225C && v_pc <= 0x80102508 { f_8010225c(p); return; }
    } else {
        if v_pc >= 0x80102520 && v_pc <= 0x8010278C { f_80102520(p); return; }
        if v_pc >= 0x8010279C && v_pc <= 0x80102A38 { f_8010279c(p); return; }
        if v_pc >= 0x80102A64 && v_pc <= 0x80102C90 { f_80102a64(p); return; }
        if v_pc >= 0x80102CA4 && v_pc <= 0x80102EAC { f_80102ca4(p); return; }
        if v_pc >= 0x80102EB4 && v_pc <= 0x8010306C { f_80102eb4(p); return; }
        if v_pc >= 0x8010307C && v_pc <= 0x801031A0 { f_8010307c(p); return; }
        if v_pc >= 0x801031BC && v_pc <= 0x801033B4 { f_801031bc(p); return; }
        if v_pc >= 0x801033BC && v_pc <= 0x80103490 { f_801033bc(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_8010102c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010102C => {
                p.cycles += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x8010102C } else { 0x80101078 };
                if p.cycles >= p.next_event { return; }
            }
            0x80101078 => {
                p.cycles += 2;
                p.pc = 0x801010AC;
            }
            0x80101080 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80101080 } else { 0x801010AC };
                if p.cycles >= p.next_event { return; }
            }
            0x801010AC => {
                p.cycles += 8;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x801010CC => {
                p.cycles += 10;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000D58));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0xC;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFEF54);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000100), p.r[2]);
                p.r[31] = 0x801010F4;
                p.pc = 0x8014DA30;
                return;
            }
            0x801010F4 => {
                p.cycles += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00000D58));
                p.r[7] = 0x801B0000;
                p.r[7] = p.r[7].wrapping_add(0xFFFF9848);
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001790);
                p.pc = if b_taken { 0x80101168 } else { 0x80101114 };
            }
            0x80101114 => {
                p.cycles += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80101114 } else { 0x80101160 };
                if p.cycles >= p.next_event { return; }
            }
            0x80101160 => {
                p.cycles += 2;
                p.pc = 0x80101194;
            }
            0x80101168 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80101168 } else { 0x80101194 };
                if p.cycles >= p.next_event { return; }
            }
            0x80101194 => {
                p.cycles += 8;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x801011B4 => {
                p.cycles += 10;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000D58));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x23;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFEF68);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000100), p.r[2]);
                p.r[31] = 0x801011DC;
                p.pc = 0x8014DA30;
                return;
            }
            0x801011DC => {
                p.cycles += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00000D58));
                p.r[7] = 0x801B0000;
                p.r[7] = p.r[7].wrapping_add(0xFFFF9848);
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001790);
                p.pc = if b_taken { 0x80101250 } else { 0x801011FC };
            }
            0x801011FC => {
                p.cycles += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x801011FC } else { 0x80101248 };
                if p.cycles >= p.next_event { return; }
            }
            0x80101248 => {
                p.cycles += 2;
                p.pc = 0x8010127C;
            }
            0x80101250 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80101250 } else { 0x8010127C };
                if p.cycles >= p.next_event { return; }
            }
            0x8010127C => {
                p.cycles += 8;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x8010129C => {
                p.cycles += 10;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000D58));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x17;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFEF78);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000100), p.r[2]);
                p.r[31] = 0x801012C4;
                p.pc = 0x8014DA30;
                return;
            }
            0x801012C4 => {
                p.cycles += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00000D58));
                p.r[7] = 0x801B0000;
                p.r[7] = p.r[7].wrapping_add(0xFFFF9848);
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001790);
                p.pc = if b_taken { 0x80101338 } else { 0x801012E4 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801012e4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801012E4 => {
                p.cycles += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x801012E4 } else { 0x80101330 };
                if p.cycles >= p.next_event { return; }
            }
            0x80101330 => {
                p.cycles += 2;
                p.pc = 0x80101364;
            }
            0x80101338 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80101338 } else { 0x80101364 };
                if p.cycles >= p.next_event { return; }
            }
            0x80101364 => {
                p.cycles += 8;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x80101384 => {
                p.cycles += 10;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000D58));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x16;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFEF8C);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000100), p.r[2]);
                p.r[31] = 0x801013AC;
                p.pc = 0x8014DA30;
                return;
            }
            0x801013AC => {
                p.cycles += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00000D58));
                p.r[7] = 0x801B0000;
                p.r[7] = p.r[7].wrapping_add(0xFFFF9848);
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001790);
                p.pc = if b_taken { 0x80101420 } else { 0x801013CC };
            }
            0x801013CC => {
                p.cycles += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x801013CC } else { 0x80101418 };
                if p.cycles >= p.next_event { return; }
            }
            0x80101418 => {
                p.cycles += 2;
                p.pc = 0x8010144C;
            }
            0x80101420 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80101420 } else { 0x8010144C };
                if p.cycles >= p.next_event { return; }
            }
            0x8010144C => {
                p.cycles += 8;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x8010146C => {
                p.cycles += 10;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000D58));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x19;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFEFA0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000100), p.r[2]);
                p.r[31] = 0x80101494;
                p.pc = 0x8014DA30;
                return;
            }
            0x80101494 => {
                p.cycles += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00000D58));
                p.r[7] = 0x801B0000;
                p.r[7] = p.r[7].wrapping_add(0xFFFF9848);
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001790);
                p.pc = if b_taken { 0x80101508 } else { 0x801014B4 };
            }
            0x801014B4 => {
                p.cycles += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x801014B4 } else { 0x80101500 };
                if p.cycles >= p.next_event { return; }
            }
            0x80101500 => {
                p.cycles += 2;
                p.pc = 0x80101534;
            }
            0x80101508 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80101508 } else { 0x80101534 };
                if p.cycles >= p.next_event { return; }
            }
            0x80101534 => {
                p.cycles += 8;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x80101554 => {
                p.cycles += 10;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000D58));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x18;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFEFB4);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000100), p.r[2]);
                p.r[31] = 0x8010157C;
                p.pc = 0x8014DA30;
                return;
            }
            0x8010157C => {
                p.cycles += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00000D58));
                p.r[7] = 0x801B0000;
                p.r[7] = p.r[7].wrapping_add(0xFFFF9848);
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001790);
                p.pc = if b_taken { 0x801015F0 } else { 0x8010159C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010159c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010159C => {
                p.cycles += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x8010159C } else { 0x801015E8 };
                if p.cycles >= p.next_event { return; }
            }
            0x801015E8 => {
                p.cycles += 2;
                p.pc = 0x8010161C;
            }
            0x801015F0 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x801015F0 } else { 0x8010161C };
                if p.cycles >= p.next_event { return; }
            }
            0x8010161C => {
                p.cycles += 8;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x8010163C => {
                p.cycles += 10;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000D58));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x7;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFEFC8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000100), p.r[2]);
                p.r[31] = 0x80101664;
                p.pc = 0x8014DA30;
                return;
            }
            0x80101664 => {
                p.cycles += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00000D58));
                p.r[7] = 0x801B0000;
                p.r[7] = p.r[7].wrapping_add(0xFFFF9848);
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001790);
                p.pc = if b_taken { 0x801016D8 } else { 0x80101684 };
            }
            0x80101684 => {
                p.cycles += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80101684 } else { 0x801016D0 };
                if p.cycles >= p.next_event { return; }
            }
            0x801016D0 => {
                p.cycles += 2;
                p.pc = 0x80101704;
            }
            0x801016D8 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x801016D8 } else { 0x80101704 };
                if p.cycles >= p.next_event { return; }
            }
            0x80101704 => {
                p.cycles += 8;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x80101724 => {
                p.cycles += 10;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000D58));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x2;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFEFD8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000100), p.r[2]);
                p.r[31] = 0x8010174C;
                p.pc = 0x8014DA30;
                return;
            }
            0x8010174C => {
                p.cycles += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00000D58));
                p.r[7] = 0x801B0000;
                p.r[7] = p.r[7].wrapping_add(0xFFFF9848);
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001790);
                p.pc = if b_taken { 0x801017C0 } else { 0x8010176C };
            }
            0x8010176C => {
                p.cycles += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x8010176C } else { 0x801017B8 };
                if p.cycles >= p.next_event { return; }
            }
            0x801017B8 => {
                p.cycles += 2;
                p.pc = 0x801017EC;
            }
            0x801017C0 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x801017C0 } else { 0x801017EC };
                if p.cycles >= p.next_event { return; }
            }
            0x801017EC => {
                p.cycles += 8;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x8010180C => {
                p.cycles += 10;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000D58));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x2;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFEFEC);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000100), p.r[2]);
                p.r[31] = 0x80101834;
                p.pc = 0x8014DA30;
                return;
            }
            0x80101834 => {
                p.cycles += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00000D58));
                p.r[7] = 0x801B0000;
                p.r[7] = p.r[7].wrapping_add(0xFFFF9848);
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001790);
                p.pc = if b_taken { 0x801018A8 } else { 0x80101854 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80101854(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80101854 => {
                p.cycles += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80101854 } else { 0x801018A0 };
                if p.cycles >= p.next_event { return; }
            }
            0x801018A0 => {
                p.cycles += 2;
                p.pc = 0x801018D4;
            }
            0x801018A8 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x801018A8 } else { 0x801018D4 };
                if p.cycles >= p.next_event { return; }
            }
            0x801018D4 => {
                p.cycles += 8;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x801018F4 => {
                p.cycles += 10;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000D58));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0xE;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFEFFC);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000100), p.r[2]);
                p.r[31] = 0x8010191C;
                p.pc = 0x8014DA30;
                return;
            }
            0x8010191C => {
                p.cycles += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00000D58));
                p.r[7] = 0x801B0000;
                p.r[7] = p.r[7].wrapping_add(0xFFFF9848);
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001790);
                p.pc = if b_taken { 0x80101990 } else { 0x8010193C };
            }
            0x8010193C => {
                p.cycles += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x8010193C } else { 0x80101988 };
                if p.cycles >= p.next_event { return; }
            }
            0x80101988 => {
                p.cycles += 2;
                p.pc = 0x801019BC;
            }
            0x80101990 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80101990 } else { 0x801019BC };
                if p.cycles >= p.next_event { return; }
            }
            0x801019BC => {
                p.cycles += 8;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x801019DC => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = 0x801019E0;
            }
            0x801019E0 => {
                p.cycles += 7;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00002B46), 0u32 as u8);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 15 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801019E0 } else { 0x801019FC };
                if p.cycles >= p.next_event { return; }
            }
            0x801019FC => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80101A04 => {
                p.cycles += 6;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r[3].wrapping_add(0x00002B55);
                p.r[2] = (p.r8(p.r[3].wrapping_add(0x00000000)) as i8 as i32) as u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80101AA8 } else { 0x80101A1C };
                if b_taken { return; }
            }
            0x80101A1C => {
                p.cycles += 4;
                p.r[11] = p.r[3].wrapping_add(0xFFFFFFD5);
                p.r[10] = p.r[3].wrapping_add(0u32);
                p.r[9] = p.r[10].wrapping_add(0xFFFFFFD3);
                p.r[8] = p.r[9].wrapping_add(0u32);
                p.pc = 0x80101A2C;
            }
            0x80101A2C => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[8].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[4];
                p.r[3] = p.r[7] << 1;
                p.pc = if b_taken { 0x80101A94 } else { 0x80101A44 };
                if b_taken { return; }
            }
            0x80101A44 => {
                p.cycles += 5;
                p.r[2] = (p.r8(p.r[9].wrapping_add(0x0000002D)) as i8 as i32) as u32;
                                p.r[2] = if (p.r[7] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[6] = p.r[7].wrapping_add(0u32);
                p.pc = if b_taken { 0x80101A84 } else { 0x80101A58 };
            }
            0x80101A58 => {
                p.cycles += 2;
                p.r[5] = p.r[3].wrapping_add(p.r[9]);
                p.r[3] = p.r[3].wrapping_add(p.r[11]);
                p.pc = 0x80101A60;
            }
            0x80101A60 => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                                p.w16(p.r[5].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = (p.r8(p.r[9].wrapping_add(0x0000002D)) as i8 as i32) as u32;
                p.r[3] = p.r[3].wrapping_add(0x00000002);
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[2] = if (p.r[6] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x00000002);
                p.pc = if b_taken { 0x80101A60 } else { 0x80101A84 };
                if p.cycles >= p.next_event { return; }
            }
            0x80101A84 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[10].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[10].wrapping_add(0x00000000), p.r[2] as u8);
                p.pc = 0x80101A94;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80101a94(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80101A94 => {
                p.cycles += 5;
                p.r[2] = (p.r8(p.r[10].wrapping_add(0x00000000)) as i8 as i32) as u32;
                p.r[7] = p.r[7].wrapping_add(0x00000001);
                p.r[2] = if (p.r[7] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[8] = p.r[8].wrapping_add(0x00000002);
                p.pc = if b_taken { 0x80101A2C } else { 0x80101AA8 };
                if b_taken { return; }
            }
            0x80101AA8 => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80101AB4 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80101AC4;
                p.pc = 0x801019DC;
                return;
            }
            0x80101AC4 => {
                p.cycles += 37;
                p.r[2] = 0u32 | 0xA;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002B55), p.r[2] as u8);
                p.r[2] = 0u32 | 0x6;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B28), p.r[2] as u16);
                p.r[2] = 0u32 | 0xA;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B2A), p.r[2] as u16);
                p.r[2] = 0u32 | 0xF;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B2C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x15;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B2E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x18;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B30), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1C;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B32), p.r[2] as u16);
                p.r[2] = 0u32 | 0x27;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B34), p.r[2] as u16);
                p.r[2] = 0u32 | 0x32;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B36), p.r[2] as u16);
                p.r[2] = 0u32 | 0x37;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B38), p.r[2] as u16);
                p.r[2] = 0u32 | 0x40;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B3A), p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80101B58 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x4F;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000104), p.r[2]);
                p.r[31] = 0x80101B70;
                p.pc = 0x80101AB4;
                return;
            }
            0x80101B70 => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000D58));
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFF010);
                p.r[31] = 0x80101B88;
                p.pc = 0x8014DA30;
                return;
            }
            0x80101B88 => {
                p.cycles += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00000D58));
                p.r[7] = 0x801B0000;
                p.r[7] = p.r[7].wrapping_add(0x00001DE8);
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00000D20);
                p.pc = if b_taken { 0x80101BFC } else { 0x80101BA8 };
            }
            0x80101BA8 => {
                p.cycles += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80101BA8 } else { 0x80101BF4 };
                if p.cycles >= p.next_event { return; }
            }
            0x80101BF4 => {
                p.cycles += 2;
                p.pc = 0x80101C28;
            }
            0x80101BFC => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80101BFC } else { 0x80101C28 };
                if p.cycles >= p.next_event { return; }
            }
            0x80101C28 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80101C38 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80101C48;
                p.pc = 0x801019DC;
                return;
            }
            0x80101C48 => {
                p.cycles += 37;
                p.r[2] = 0u32 | 0xA;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002B55), p.r[2] as u8);
                p.r[2] = 0u32 | 0x5;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B28), p.r[2] as u16);
                p.r[2] = 0u32 | 0x6;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B2A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x7;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B2C), p.r[2] as u16);
                p.r[2] = 0u32 | 0xC;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B2E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x11;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B30), p.r[2] as u16);
                p.r[2] = 0u32 | 0x13;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B32), p.r[2] as u16);
                p.r[2] = 0u32 | 0x15;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B34), p.r[2] as u16);
                p.r[2] = 0u32 | 0x17;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B36), p.r[2] as u16);
                p.r[2] = 0u32 | 0x19;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B38), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1B;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B3A), p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80101CDC => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x21;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000104), p.r[2]);
                p.r[31] = 0x80101CF4;
                p.pc = 0x80101C38;
                return;
            }
            0x80101CF4 => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000D58));
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFF020);
                p.r[31] = 0x80101D0C;
                p.pc = 0x8014DA30;
                return;
            }
            0x80101D0C => {
                p.cycles += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00000D58));
                p.r[7] = 0x801B0000;
                p.r[7] = p.r[7].wrapping_add(0x00001DE8);
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00000D20);
                p.pc = if b_taken { 0x80101D80 } else { 0x80101D2C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80101d2c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80101D2C => {
                p.cycles += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80101D2C } else { 0x80101D78 };
                if p.cycles >= p.next_event { return; }
            }
            0x80101D78 => {
                p.cycles += 2;
                p.pc = 0x80101DAC;
            }
            0x80101D80 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80101D80 } else { 0x80101DAC };
                if p.cycles >= p.next_event { return; }
            }
            0x80101DAC => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80101DBC => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80101DCC;
                p.pc = 0x801019DC;
                return;
            }
            0x80101DCC => {
                p.cycles += 48;
                p.r[2] = 0u32 | 0xF;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002B55), p.r[2] as u8);
                p.r[2] = 0u32 | 0x41;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B28), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3F;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B2A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3D;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B2C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3B;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B2E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x39;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B30), p.r[2] as u16);
                p.r[2] = 0u32 | 0x36;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B32), p.r[2] as u16);
                p.r[2] = 0u32 | 0x34;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B34), p.r[2] as u16);
                p.r[2] = 0u32 | 0x33;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B36), p.r[2] as u16);
                p.r[2] = 0u32 | 0x31;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B38), p.r[2] as u16);
                p.r[2] = 0u32 | 0x28;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B3A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x24;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B3C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1F;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B3E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x13;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B40), p.r[2] as u16);
                p.r[2] = 0u32 | 0xE;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B42), p.r[2] as u16);
                p.r[2] = 0u32 | 0x8;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B44), p.r[2] as u16);
                p.pc = 0x80101E8C;
            }
            0x80101E8C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80101E9C => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x4F;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000104), p.r[2]);
                p.r[31] = 0x80101EB4;
                p.pc = 0x80101DBC;
                return;
            }
            0x80101EB4 => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000D58));
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFF034);
                p.r[31] = 0x80101ECC;
                p.pc = 0x8014DA30;
                return;
            }
            0x80101ECC => {
                p.cycles += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00000D58));
                p.r[7] = 0x801B0000;
                p.r[7] = p.r[7].wrapping_add(0x00001DE8);
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00000D20);
                p.pc = if b_taken { 0x80101F40 } else { 0x80101EEC };
            }
            0x80101EEC => {
                p.cycles += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80101EEC } else { 0x80101F38 };
                if p.cycles >= p.next_event { return; }
            }
            0x80101F38 => {
                p.cycles += 2;
                p.pc = 0x80101F6C;
            }
            0x80101F40 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80101F40 } else { 0x80101F6C };
                if p.cycles >= p.next_event { return; }
            }
            0x80101F6C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80101F7C => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80101F8C;
                p.pc = 0x801019DC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80101f8c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80101F8C => {
                p.cycles += 40;
                p.r[2] = 0u32 | 0xB;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002B55), p.r[2] as u8);
                p.r[2] = 0u32 | 0x2;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B28), p.r[2] as u16);
                p.r[2] = 0u32 | 0x4;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B2A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x6;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B2C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x9;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B2E), p.r[2] as u16);
                p.r[2] = 0u32 | 0xB;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B30), p.r[2] as u16);
                p.r[2] = 0u32 | 0xE;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B32), p.r[2] as u16);
                p.r[2] = 0u32 | 0x25;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B34), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2C;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B36), p.r[2] as u16);
                p.r[2] = 0u32 | 0x37;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B38), p.r[2] as u16);
                p.r[2] = 0u32 | 0x39;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B3A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x52;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B3C), p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8010202C => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x5E;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000104), p.r[2]);
                p.r[31] = 0x80102044;
                p.pc = 0x80101F7C;
                return;
            }
            0x80102044 => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000D58));
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFF044);
                p.r[31] = 0x8010205C;
                p.pc = 0x8014DA30;
                return;
            }
            0x8010205C => {
                p.cycles += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00000D58));
                p.r[7] = 0x801B0000;
                p.r[7] = p.r[7].wrapping_add(0x00001DE8);
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00000D20);
                p.pc = if b_taken { 0x801020D0 } else { 0x8010207C };
            }
            0x8010207C => {
                p.cycles += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x8010207C } else { 0x801020C8 };
                if p.cycles >= p.next_event { return; }
            }
            0x801020C8 => {
                p.cycles += 2;
                p.pc = 0x801020FC;
            }
            0x801020D0 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x801020D0 } else { 0x801020FC };
                if p.cycles >= p.next_event { return; }
            }
            0x801020FC => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8010210C => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8010211C;
                p.pc = 0x801019DC;
                return;
            }
            0x8010211C => {
                p.cycles += 39;
                p.r[2] = 0u32 | 0xB;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002B55), p.r[2] as u8);
                p.r[2] = 0u32 | 0xD;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B2A), p.r[2] as u16);
                p.r[2] = 0u32 | 0xF;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B2C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1F;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B2E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x24;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B30), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2C;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B32), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3A;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B34), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3E;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B36), p.r[2] as u16);
                p.r[2] = 0u32 | 0x48;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B38), p.r[2] as u16);
                p.r[2] = 0u32 | 0x5B;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B3A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x60;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B28), 0u32 as u16);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B3C), p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801021B8 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x76;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000104), p.r[2]);
                p.r[31] = 0x801021D0;
                p.pc = 0x8010210C;
                return;
            }
            0x801021D0 => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000D58));
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFF058);
                p.r[31] = 0x801021E8;
                p.pc = 0x8014DA30;
                return;
            }
            0x801021E8 => {
                p.cycles += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00000D58));
                p.r[7] = 0x801B0000;
                p.r[7] = p.r[7].wrapping_add(0x00001DE8);
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00000D20);
                p.pc = if b_taken { 0x8010225C } else { 0x80102208 };
                if b_taken { return; }
            }
            0x80102208 => {
                p.cycles += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80102208 } else { 0x80102254 };
                if p.cycles >= p.next_event { return; }
            }
            0x80102254 => {
                p.cycles += 2;
                p.pc = 0x80102288;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010225c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010225C => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x8010225C } else { 0x80102288 };
                if p.cycles >= p.next_event { return; }
            }
            0x80102288 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80102298 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x801022A8;
                p.pc = 0x801019DC;
                return;
            }
            0x801022A8 => {
                p.cycles += 49;
                p.r[2] = 0u32 | 0xE;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002B55), p.r[2] as u8);
                p.r[2] = 0u32 | 0x2;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B28), p.r[2] as u16);
                p.r[2] = 0u32 | 0x4;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B2A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x9;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B2C), p.r[2] as u16);
                p.r[2] = 0u32 | 0xB;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B2E), p.r[2] as u16);
                p.r[2] = 0u32 | 0xE;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B30), p.r[2] as u16);
                p.r[2] = 0u32 | 0x14;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B32), p.r[2] as u16);
                p.r[2] = 0u32 | 0x16;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B34), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1C;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B36), p.r[2] as u16);
                p.r[2] = 0u32 | 0x24;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B38), p.r[2] as u16);
                p.r[2] = 0u32 | 0x31;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B3A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x35;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B3C), p.r[2] as u16);
                p.r[2] = 0u32 | 0xD;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B3E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x17;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B40), p.r[2] as u16);
                p.r[2] = 0u32 | 0x30;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B42), p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8010236C => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x8C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000104), p.r[2]);
                p.r[31] = 0x80102384;
                p.pc = 0x80102298;
                return;
            }
            0x80102384 => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000D58));
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFF06C);
                p.r[31] = 0x8010239C;
                p.pc = 0x8014DA30;
                return;
            }
            0x8010239C => {
                p.cycles += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00000D58));
                p.r[7] = 0x801B0000;
                p.r[7] = p.r[7].wrapping_add(0x00001DE8);
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00000D20);
                p.pc = if b_taken { 0x80102410 } else { 0x801023BC };
            }
            0x801023BC => {
                p.cycles += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x801023BC } else { 0x80102408 };
                if p.cycles >= p.next_event { return; }
            }
            0x80102408 => {
                p.cycles += 2;
                p.pc = 0x8010243C;
            }
            0x80102410 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80102410 } else { 0x8010243C };
                if p.cycles >= p.next_event { return; }
            }
            0x8010243C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8010244C => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8010245C;
                p.pc = 0x801019DC;
                return;
            }
            0x8010245C => {
                p.cycles += 37;
                p.r[2] = 0u32 | 0xA;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002B55), p.r[2] as u8);
                p.r[2] = 0u32 | 0x1;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B28), p.r[2] as u16);
                p.r[2] = 0u32 | 0x11;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B2A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1B;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B2C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x25;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B2E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2D;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B30), p.r[2] as u16);
                p.r[2] = 0u32 | 0x37;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B32), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3F;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B34), p.r[2] as u16);
                p.r[2] = 0u32 | 0x43;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B36), p.r[2] as u16);
                p.r[2] = 0u32 | 0x48;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B38), p.r[2] as u16);
                p.r[2] = 0u32 | 0x4E;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B3A), p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801024F0 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x65;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000104), p.r[2]);
                p.r[31] = 0x80102508;
                p.pc = 0x8010244C;
                return;
            }
            0x80102508 => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000D58));
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFF080);
                p.r[31] = 0x80102520;
                p.pc = 0x8014DA30;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80102520(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80102520 => {
                p.cycles += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00000D58));
                p.r[7] = 0x801B0000;
                p.r[7] = p.r[7].wrapping_add(0x00001DE8);
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00000D20);
                p.pc = if b_taken { 0x80102594 } else { 0x80102540 };
            }
            0x80102540 => {
                p.cycles += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80102540 } else { 0x8010258C };
                if p.cycles >= p.next_event { return; }
            }
            0x8010258C => {
                p.cycles += 2;
                p.pc = 0x801025C0;
            }
            0x80102594 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80102594 } else { 0x801025C0 };
                if p.cycles >= p.next_event { return; }
            }
            0x801025C0 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801025D0 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x801025E0;
                p.pc = 0x801019DC;
                return;
            }
            0x801025E0 => {
                p.cycles += 48;
                p.r[2] = 0u32 | 0xF;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002B55), p.r[2] as u8);
                p.r[2] = 0u32 | 0x2;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B2A), p.r[2] as u16);
                p.r[2] = 0u32 | 0xD;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B2C), p.r[2] as u16);
                p.r[2] = 0u32 | 0xF;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B2E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x11;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B30), p.r[2] as u16);
                p.r[2] = 0u32 | 0x13;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B32), p.r[2] as u16);
                p.r[2] = 0u32 | 0x15;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B34), p.r[2] as u16);
                p.r[2] = 0u32 | 0x19;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B36), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1B;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B38), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1E;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B3A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x22;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B3C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2B;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B3E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2D;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B40), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2E;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B42), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2F;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B28), 0u32 as u16);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B44), p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.pc = 0x801026A0;
            }
            0x801026A0 => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801026AC => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x3A;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000104), p.r[2]);
                p.r[31] = 0x801026C4;
                p.pc = 0x801025D0;
                return;
            }
            0x801026C4 => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000D58));
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFF094);
                p.r[31] = 0x801026DC;
                p.pc = 0x8014DA30;
                return;
            }
            0x801026DC => {
                p.cycles += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00000D58));
                p.r[7] = 0x801B0000;
                p.r[7] = p.r[7].wrapping_add(0x00001DE8);
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00000D20);
                p.pc = if b_taken { 0x80102750 } else { 0x801026FC };
            }
            0x801026FC => {
                p.cycles += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x801026FC } else { 0x80102748 };
                if p.cycles >= p.next_event { return; }
            }
            0x80102748 => {
                p.cycles += 2;
                p.pc = 0x8010277C;
            }
            0x80102750 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80102750 } else { 0x8010277C };
                if p.cycles >= p.next_event { return; }
            }
            0x8010277C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8010278C => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8010279C;
                p.pc = 0x801019DC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010279c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010279C => {
                p.cycles += 30;
                p.r[2] = 0u32 | 0x8;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002B55), p.r[2] as u8);
                p.r[2] = 0u32 | 0x1;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B2A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B2C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B2E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x4;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B30), p.r[2] as u16);
                p.r[2] = 0u32 | 0x5;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B32), p.r[2] as u16);
                p.r[2] = 0u32 | 0x6;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B34), p.r[2] as u16);
                p.r[2] = 0u32 | 0x7;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B28), 0u32 as u16);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B36), p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80102814 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000104), p.r[2]);
                p.r[31] = 0x8010282C;
                p.pc = 0x8010278C;
                return;
            }
            0x8010282C => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000D58));
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFF0A4);
                p.r[31] = 0x80102844;
                p.pc = 0x8014DA30;
                return;
            }
            0x80102844 => {
                p.cycles += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00000D58));
                p.r[7] = 0x801B0000;
                p.r[7] = p.r[7].wrapping_add(0x00001DE8);
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00000D20);
                p.pc = if b_taken { 0x801028B8 } else { 0x80102864 };
            }
            0x80102864 => {
                p.cycles += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80102864 } else { 0x801028B0 };
                if p.cycles >= p.next_event { return; }
            }
            0x801028B0 => {
                p.cycles += 2;
                p.pc = 0x801028E4;
            }
            0x801028B8 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x801028B8 } else { 0x801028E4 };
                if p.cycles >= p.next_event { return; }
            }
            0x801028E4 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801028F4 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80102904;
                p.pc = 0x801019DC;
                return;
            }
            0x80102904 => {
                p.cycles += 36;
                p.r[2] = 0u32 | 0xA;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002B55), p.r[2] as u8);
                p.r[2] = 0u32 | 0x1;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B2A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B2C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B2E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x4;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B30), p.r[2] as u16);
                p.r[2] = 0u32 | 0x5;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B32), p.r[2] as u16);
                p.r[2] = 0u32 | 0x6;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B34), p.r[2] as u16);
                p.r[2] = 0u32 | 0x7;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B36), p.r[2] as u16);
                p.r[2] = 0u32 | 0x8;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B38), p.r[2] as u16);
                p.r[2] = 0u32 | 0x9;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B28), 0u32 as u16);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B3A), p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80102994 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0xA;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000104), p.r[2]);
                p.r[31] = 0x801029AC;
                p.pc = 0x801028F4;
                return;
            }
            0x801029AC => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000D58));
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFF0B8);
                p.r[31] = 0x801029C4;
                p.pc = 0x8014DA30;
                return;
            }
            0x801029C4 => {
                p.cycles += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00000D58));
                p.r[7] = 0x801B0000;
                p.r[7] = p.r[7].wrapping_add(0x00001DE8);
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00000D20);
                p.pc = if b_taken { 0x80102A38 } else { 0x801029E4 };
            }
            0x801029E4 => {
                p.cycles += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x801029E4 } else { 0x80102A30 };
                if p.cycles >= p.next_event { return; }
            }
            0x80102A30 => {
                p.cycles += 2;
                p.pc = 0x80102A64;
                return;
            }
            0x80102A38 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80102A38 } else { 0x80102A64 };
                if !b_taken { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80102a64(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80102A64 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80102A74 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80102A84;
                p.pc = 0x801019DC;
                return;
            }
            0x80102A84 => {
                p.cycles += 33;
                p.r[2] = 0u32 | 0x9;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002B55), p.r[2] as u8);
                p.r[2] = 0u32 | 0x1;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B2A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B2C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B2E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x4;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B30), p.r[2] as u16);
                p.r[2] = 0u32 | 0x5;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B32), p.r[2] as u16);
                p.r[2] = 0u32 | 0x6;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B34), p.r[2] as u16);
                p.r[2] = 0u32 | 0x7;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B36), p.r[2] as u16);
                p.r[2] = 0u32 | 0x8;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B28), 0u32 as u16);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002B38), p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80102B08 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x9;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000104), p.r[2]);
                p.r[31] = 0x80102B20;
                p.pc = 0x80102A74;
                return;
            }
            0x80102B20 => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000D58));
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFF0C8);
                p.r[31] = 0x80102B38;
                p.pc = 0x8014DA30;
                return;
            }
            0x80102B38 => {
                p.cycles += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00000D58));
                p.r[7] = 0x801B0000;
                p.r[7] = p.r[7].wrapping_add(0x00001DE8);
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00000D20);
                p.pc = if b_taken { 0x80102BAC } else { 0x80102B58 };
            }
            0x80102B58 => {
                p.cycles += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80102B58 } else { 0x80102BA4 };
                if p.cycles >= p.next_event { return; }
            }
            0x80102BA4 => {
                p.cycles += 2;
                p.pc = 0x80102BD8;
            }
            0x80102BAC => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80102BAC } else { 0x80102BD8 };
                if p.cycles >= p.next_event { return; }
            }
            0x80102BD8 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80102BE8 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x80102C04;
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.pc = 0x801551E8;
                return;
            }
            0x80102C04 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000010C));
                                p.r[3] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[3] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                p.pc = if b_taken { 0x80102C7C } else { 0x80102C1C };
            }
            0x80102C1C => {
                p.cycles += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFF0DC));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x80102C34 => {
                p.cycles += 6;
                p.r[5] = 0x80160000;
                p.r[5] = p.r[5].wrapping_add(0x00002920);
                p.r[6] = 0x80180000;
                p.r[6] = p.r[6].wrapping_add(0x00000ADC);
                p.r[31] = 0x80102C4C;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011D388;
                return;
            }
            0x80102C4C => {
                p.cycles += 2;
                p.r[31] = 0x80102C54;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80102CC4;
                return;
            }
            0x80102C54 => {
                p.cycles += 2;
                p.pc = 0x80102C7C;
            }
            0x80102C5C => {
                p.cycles += 6;
                p.r[5] = 0x80160000;
                p.r[5] = p.r[5].wrapping_add(0x00002920);
                p.r[6] = 0x80180000;
                p.r[6] = p.r[6].wrapping_add(0x00000ADC);
                p.r[31] = 0x80102C74;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011D388;
                return;
            }
            0x80102C74 => {
                p.cycles += 2;
                p.r[31] = 0x80102C7C;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8010353C;
                return;
            }
            0x80102C7C => {
                p.cycles += 5;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[4] = p.r[16].wrapping_add(0x0000000C);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80102C90;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x801564D8;
                return;
            }
            0x80102C90 => {
                p.cycles += 5;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[4] = p.r[16].wrapping_add(0x00000014);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80102CA4;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80156528;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80102ca4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80102CA4 => {
                p.cycles += 2;
                p.r[31] = 0x80102CAC;
                p.pc = 0x801551E8;
                return;
            }
            0x80102CAC => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80102CC4 => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF40);
                p.w32(p.r[29].wrapping_add(0x000000AC), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x000000BC), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x000000B8), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x000000B4), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x000000B0), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x000000A8), p.r[16]);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000010C));
                p.r[2] = 0u32 | 0x7;
                let b_taken = p.r[3] != p.r[2];
                p.r[19] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80102D54 } else { 0x80102CF4 };
            }
            0x80102CF4 => {
                p.cycles += 2;
                p.r[31] = 0x80102CFC;
                p.pc = 0x8011D128;
                return;
            }
            0x80102CFC => {
                p.cycles += 22;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000748));
                                p.w16(p.r[29].wrapping_add(0x00000038), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000074C));
                                p.w16(p.r[29].wrapping_add(0x0000003A), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000750));
                                p.w16(p.r[29].wrapping_add(0x0000003C), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000073C));
                                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000740));
                                p.w32(p.r[29].wrapping_add(0x00000044), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000744));
                p.r[20] = p.r[4].wrapping_add(0x0000006C);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[19] = p.r8(p.r[4].wrapping_add(0x0000008B)) as u32;
                p.pc = 0x80102E18;
            }
            0x80102D54 => {
                p.cycles += 22;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000708));
                                p.w16(p.r[29].wrapping_add(0x00000038), p.r[2] as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000070C));
                                p.w16(p.r[29].wrapping_add(0x0000003A), p.r[2] as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000710));
                                p.w16(p.r[29].wrapping_add(0x0000003C), p.r[2] as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000006FC));
                                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000700));
                                p.w32(p.r[29].wrapping_add(0x00000044), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000704));
                                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000BB)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[20] = p.r[17].wrapping_add(0x0000009C);
                p.pc = if b_taken { 0x80102DCC } else { 0x80102DAC };
            }
            0x80102DAC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000B9)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x62;
                p.pc = if b_taken { 0x80102DD0 } else { 0x80102DBC };
            }
            0x80102DBC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000BC)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80102DE0 } else { 0x80102DCC };
            }
            0x80102DCC => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x62;
                p.pc = 0x80102DD0;
            }
            0x80102DD0 => {
                p.cycles += 4;
                p.w16(p.r[28].wrapping_add(0x00000110), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[19] = 0u32 | 0x1;
                p.pc = 0x80102E18;
            }
            0x80102DE0 => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[28].wrapping_add(0x00000110)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[28].wrapping_add(0x00000110), p.r[2] as u16);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 41 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80102E18 } else { 0x80102E04 };
            }
            0x80102E04 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000A8)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80102E18 } else { 0x80102E14 };
            }
            0x80102E14 => {
                p.cycles += 1;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000A9)) as u32;
                p.pc = 0x80102E18;
            }
            0x80102E18 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000014));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00003F14), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000018));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00003F18), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000001C));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00003F1C), p.r[2]);
                let b_taken = p.r[19] != 0u32;
                p.r[4] = 0x55550000;
                p.pc = if b_taken { 0x8010306C } else { 0x80102E44 };
                if b_taken { return; }
            }
            0x80102E44 => {
                p.cycles += 16;
                p.r[3] = p.r16(p.r[29].wrapping_add(0x00000038)) as u32;
                p.r[4] = p.r[4] | 0x5556;
                p.r[3] = p.r[3] << 16;
                p.r[2] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[4]);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x0000003C)) as u32;
                p.r[16] = p.r[29].wrapping_add(0x00000060);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.w16(p.r[29].wrapping_add(0x00000022), 0u32 as u16);
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.w16(p.r[29].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[8] = p.hi;
                p.r[3] = p.r[8].wrapping_sub(p.r[3]);
                p.r[31] = 0x80102E84;
                p.w16(p.r[29].wrapping_add(0x00000020), p.r[3] as u16);
                p.pc = 0x801409D4;
                return;
            }
            0x80102E84 => {
                p.cycles += 2;
                p.r[31] = 0x80102E8C;
                p.pc = 0x800D1C18;
                return;
            }
            0x80102E8C => {
                p.cycles += 4;
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 2 { 1 } else { 0 };
                p.pc = if b_taken { 0x80102F94 } else { 0x80102E9C };
                if b_taken { return; }
            }
            0x80102E9C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80102EB4 } else { 0x80102EA4 };
                if b_taken { return; }
            }
            0x80102EA4 => {
                p.cycles += 2;
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x80102EC8 } else { 0x80102EAC };
                if b_taken { return; }
            }
            0x80102EAC => {
                p.cycles += 2;
                p.pc = 0x80102FAC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80102eb4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80102EB4 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[3] == p.r[2];
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x80102FA0 } else { 0x80102EC0 };
            }
            0x80102EC0 => {
                p.cycles += 2;
                p.pc = 0x80102FAC;
            }
            0x80102EC8 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000010C));
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x80102EE8 } else { 0x80102ED8 };
            }
            0x80102ED8 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000010C));
                p.r[2] = 0u32 | 0x7;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x80102F74 } else { 0x80102EE8 };
            }
            0x80102EE8 => {
                p.cycles += 13;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000044));
                                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000048));
                                p.w32(p.r[29].wrapping_add(0x00000054), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000004C));
                                p.w32(p.r[29].wrapping_add(0x00000058), p.r[2]);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000010C));
                p.r[2] = 0u32 | 0x7;
                let b_taken = p.r[3] != p.r[2];
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x80102F6C } else { 0x80102F1C };
            }
            0x80102F1C => {
                p.cycles += 2;
                p.r[31] = 0x80102F24;
                p.pc = 0x8011D128;
                return;
            }
            0x80102F24 => {
                p.cycles += 18;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000054C)) as u32;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[3]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000053E)) as u32;
                p.r[3] = p.r16(p.r[4].wrapping_add(0x00000542)) as u32;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[4]);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80102F6C;
            }
            0x80102F6C => {
                p.cycles += 2;
                p.r[5] = p.r[29].wrapping_add(0x00000050);
                p.pc = 0x80102FA4;
            }
            0x80102F74 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000010C));
                p.r[2] = 0u32 | 0x3;
                let b_taken = p.r[3] != p.r[2];
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x80102F8C } else { 0x80102F84 };
            }
            0x80102F84 => {
                p.cycles += 2;
                p.r[5] = p.r[17].wrapping_add(0x00000050);
                p.pc = 0x80102FA4;
            }
            0x80102F8C => {
                p.cycles += 2;
                p.r[5] = p.r[17].wrapping_add(0x0000005C);
                p.pc = 0x80102FA4;
            }
            0x80102F94 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[17].wrapping_add(0x00000068);
                p.pc = 0x80102FA4;
            }
            0x80102FA0 => {
                p.cycles += 1;
                p.r[5] = p.r[17].wrapping_add(0x00000074);
                p.pc = 0x80102FA4;
            }
            0x80102FA4 => {
                p.cycles += 2;
                p.r[31] = 0x80102FAC;
                p.r[6] = p.r[17].wrapping_add(0x0000002C);
                p.pc = 0x80154118;
                return;
            }
            0x80102FAC => {
                p.cycles += 19;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000040));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000044));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000048));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000034), p.r[2]);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000010C));
                p.r[2] = 0u32 | 0x7;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x8010306C } else { 0x80102FF8 };
            }
            0x80102FF8 => {
                p.cycles += 7;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000006E6)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = p.r[17].wrapping_add(0x0000072C);
                p.pc = if b_taken { 0x80103018 } else { 0x80103014 };
            }
            0x80103014 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x0000001F);
                p.pc = 0x80103018;
            }
            0x80103018 => {
                p.cycles += 6;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = p.r[29].wrapping_add(0x00000028);
                p.r[2] = ((p.r[2] as i32) >> 5) as u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[31] = 0x80103030;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.pc = 0x80154118;
                return;
            }
            0x80103030 => {
                p.cycles += 15;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000014));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000002C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000001C));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000030));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x0000001C), p.r[2]);
                p.pc = 0x8010306C;
            }
            0x8010306C => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000010C));
                p.r[2] = 0u32 | 0x7;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x801030B0 } else { 0x8010307C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010307c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010307C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x0000000C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801030B0 } else { 0x8010308C };
            }
            0x8010308C => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000001C));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000704));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801030B0 } else { 0x801030A4 };
            }
            0x801030A4 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000704));
                                p.w32(p.r[17].wrapping_add(0x0000001C), p.r[2]);
                p.pc = 0x801030B0;
            }
            0x801030B0 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000010C));
                p.r[2] = 0u32 | 0x4;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32 | 0x5A;
                p.pc = if b_taken { 0x80103168 } else { 0x801030C0 };
            }
            0x801030C0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000A2)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[5] = 0u32 | 0x28;
                p.pc = if b_taken { 0x80103154 } else { 0x801030D0 };
            }
            0x801030D0 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000006DC)) as u32;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x000001B0)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x801030EC } else { 0x801030E8 };
            }
            0x801030E8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x801030EC;
            }
            0x801030EC => {
                p.cycles += 8;
                p.r[3] = p.r[2] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.op_div(p.r[3], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x80103110 } else { 0x8010310C };
            }
            0x8010310C => {
                p.cycles += 1;
                p.on_break(0x8010310C);
                return;
            }
            0x80103110 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80103128 } else { 0x8010311C };
            }
            0x8010311C => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x80103128 } else { 0x80103124 };
            }
            0x80103124 => {
                p.cycles += 1;
                p.on_break(0x80103124);
                return;
            }
            0x80103128 => {
                p.cycles += 6;
                p.r[3] = p.lo;
                p.r[2] = 0u32 | 0x46;
                p.r[5] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[5] as i32) < 99 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[5] as i32) < 40 { 1 } else { 0 };
                p.pc = if b_taken { 0x80103148 } else { 0x80103140 };
            }
            0x80103140 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0x62;
                p.pc = 0x80103154;
            }
            0x80103148 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80103154 } else { 0x80103150 };
            }
            0x80103150 => {
                p.cycles += 1;
                p.r[5] = 0u32 | 0x28;
                p.pc = 0x80103154;
            }
            0x80103154 => {
                p.cycles += 5;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                p.r[6] = 0u32 | 0x5F;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80103168;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x80103840;
                return;
            }
            0x80103168 => {
                p.cycles += 7;
                p.w16(p.r[17].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[6] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000014));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x0000002C));
                p.r[6] = p.r[6] << 16;
                p.r[31] = 0x80103184;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.pc = 0x80103840;
                return;
            }
            0x80103184 => {
                p.cycles += 7;
                p.w32(p.r[17].wrapping_add(0x00000014), p.r[2]);
                p.r[6] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000018));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[6] = p.r[6] << 16;
                p.r[31] = 0x801031A0;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.pc = 0x80103840;
                return;
            }
            0x801031A0 => {
                p.cycles += 7;
                p.w32(p.r[17].wrapping_add(0x00000018), p.r[2]);
                p.r[6] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000001C));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[6] = p.r[6] << 16;
                p.r[31] = 0x801031BC;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.pc = 0x80103840;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801031bc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801031BC => {
                p.cycles += 5;
                p.w32(p.r[17].wrapping_add(0x0000001C), p.r[2]);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000010C));
                p.r[2] = 0u32 | 0x7;
                let b_taken = p.r[3] == p.r[2];
                p.r[18] = p.r[17].wrapping_add(0x0000072C);
                p.pc = if b_taken { 0x801032B4 } else { 0x801031D0 };
            }
            0x801031D0 => {
                p.cycles += 18;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000014));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000040));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000044));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000001C));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[16] = p.r[29].wrapping_add(0x00000080);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x80103218;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x80140984;
                return;
            }
            0x80103218 => {
                p.cycles += 5;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[16] = p.r[29].wrapping_add(0x00000028);
                p.r[31] = 0x8010322C;
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80154118;
                return;
            }
            0x8010322C => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000002C));
                                p.r[2] = if (p.r[2] as i32) < -40 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x801032A0 } else { 0x80103240 };
            }
            0x80103240 => {
                p.cycles += 9;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.r[31] = 0x80103264;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[7]);
                p.pc = 0x80154118;
                return;
            }
            0x80103264 => {
                p.cycles += 15;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000002C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000030));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x0000001C), p.r[2]);
                p.pc = 0x801032A0;
            }
            0x801032A0 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000084));
                p.r[5] = 0u32 | 0x28;
                p.r[31] = 0x801032B0;
                p.r[6] = 0u32 | 0x62;
                p.pc = 0x80103840;
                return;
            }
            0x801032B0 => {
                p.cycles += 1;
                p.w32(p.r[17].wrapping_add(0x00000084), p.r[2]);
                p.pc = 0x801032B4;
            }
            0x801032B4 => {
                p.cycles += 4;
                p.r[4] = p.r[17].wrapping_add(0x0000072C);
                p.r[5] = p.r[17].wrapping_add(0x00000080);
                p.r[31] = 0x801032C4;
                p.r[6] = p.r[17].wrapping_add(0x00000038);
                p.pc = 0x80154118;
                return;
            }
            0x801032C4 => {
                p.cycles += 36;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000040));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000038), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000003C));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000044));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x0000003C), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000040));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000048));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000014));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[2], p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000003C));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000018));
                p.r[4] = p.lo;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                                p.op_mult(p.r[2], p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000040));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000001C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[7] = p.lo;
                p.r[31] = 0x80103354;
                p.r[4] = p.r[4].wrapping_add(p.r[7]);
                p.pc = 0x8013FC44;
                return;
            }
            0x80103354 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                let b_taken = p.r[3] != 0u32;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x8010336C } else { 0x80103364 };
            }
            0x80103364 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x8010336C;
            }
            0x8010336C => {
                p.cycles += 2;
                let b_taken = p.r[16] != 0u32;
                p.pc = if b_taken { 0x80103378 } else { 0x80103374 };
            }
            0x80103374 => {
                p.cycles += 1;
                p.r[16] = 0u32 | 0x1;
                p.pc = 0x80103378;
            }
            0x80103378 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[31] = 0x80103388;
                p.pc = 0x80140E04;
                return;
            }
            0x80103388 => {
                p.cycles += 2;
                p.r[31] = 0x80103390;
                p.w16(p.r[29].wrapping_add(0x000000A0), p.r[2] as u16);
                p.pc = 0x800D1C18;
                return;
            }
            0x80103390 => {
                p.cycles += 4;
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x80103448 } else { 0x801033A0 };
                if b_taken { return; }
            }
            0x801033A0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801033BC } else { 0x801033AC };
                if b_taken { return; }
            }
            0x801033AC => {
                p.cycles += 2;
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x801033D0 } else { 0x801033B4 };
                if b_taken { return; }
            }
            0x801033B4 => {
                p.cycles += 2;
                p.pc = 0x80103478;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801033bc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801033BC => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x80103460 } else { 0x801033C8 };
            }
            0x801033C8 => {
                p.cycles += 2;
                p.pc = 0x80103478;
            }
            0x801033D0 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000010C));
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x801033F0 } else { 0x801033E0 };
            }
            0x801033E0 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000010C));
                p.r[2] = 0u32 | 0x7;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x80103408 } else { 0x801033F0 };
            }
            0x801033F0 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[31] = 0x801033FC;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80140E04;
                return;
            }
            0x801033FC => {
                p.cycles += 3;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFF61);
                p.pc = 0x80103474;
            }
            0x80103408 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000010C));
                p.r[2] = 0u32 | 0x3;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x80103430 } else { 0x80103418 };
            }
            0x80103418 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[31] = 0x80103424;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80140E04;
                return;
            }
            0x80103424 => {
                p.cycles += 3;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFF34);
                p.pc = 0x80103474;
            }
            0x80103430 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[31] = 0x8010343C;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80140E04;
                return;
            }
            0x8010343C => {
                p.cycles += 3;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFF1D);
                p.pc = 0x80103474;
            }
            0x80103448 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[31] = 0x80103454;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80140E04;
                return;
            }
            0x80103454 => {
                p.cycles += 3;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFF3F);
                p.pc = 0x80103474;
            }
            0x80103460 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[31] = 0x8010346C;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80140E04;
                return;
            }
            0x8010346C => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFF9A);
                p.pc = 0x80103474;
            }
            0x80103474 => {
                p.cycles += 1;
                p.w16(p.r[29].wrapping_add(0x000000A2), p.r[2] as u16);
                p.pc = 0x80103478;
            }
            0x80103478 => {
                p.cycles += 2;
                p.r[31] = 0x80103480;
                p.r[4] = p.r[29].wrapping_add(0x000000A0);
                p.pc = 0x80156B1C;
                return;
            }
            0x80103480 => {
                p.cycles += 2;
                p.r[31] = 0x80103488;
                p.r[4] = p.r[29].wrapping_add(0x000000A2);
                p.pc = 0x80156B1C;
                return;
            }
            0x80103488 => {
                p.cycles += 2;
                let b_taken = p.r[19] == 0u32;
                p.r[6] = 0u32 | 0x46;
                p.pc = if b_taken { 0x801034E0 } else { 0x80103490 };
                if b_taken { return; }
            }
            0x80103490 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x0000001F)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801034B0 } else { 0x801034A0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

