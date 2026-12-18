// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80145198 {
        if v_pc >= 0x80144020 && v_pc <= 0x801442E8 { f_80144020(p); return; }
        if v_pc >= 0x801442F0 && v_pc <= 0x801444AC { f_801442f0(p); return; }
        if v_pc >= 0x801444C0 && v_pc <= 0x801446D4 { f_801444c0(p); return; }
        if v_pc >= 0x801446F0 && v_pc <= 0x80144874 { f_801446f0(p); return; }
        if v_pc >= 0x80144878 && v_pc <= 0x80144A80 { f_80144878(p); return; }
        if v_pc >= 0x80144A8C && v_pc <= 0x80144CE0 { f_80144a8c(p); return; }
        if v_pc >= 0x80144CF4 && v_pc <= 0x80144EE0 { f_80144cf4(p); return; }
        if v_pc >= 0x80144F18 && v_pc <= 0x80145190 { f_80144f18(p); return; }
    } else {
        if v_pc >= 0x80145198 && v_pc <= 0x80145370 { f_80145198(p); return; }
        if v_pc >= 0x80145380 && v_pc <= 0x80145564 { f_80145380(p); return; }
        if v_pc >= 0x80145598 && v_pc <= 0x801457DC { f_80145598(p); return; }
        if v_pc >= 0x80145804 && v_pc <= 0x801459C0 { f_80145804(p); return; }
        if v_pc >= 0x801459C4 && v_pc <= 0x80145B78 { f_801459c4(p); return; }
        if v_pc >= 0x80145B90 && v_pc <= 0x80145DCC { f_80145b90(p); return; }
        if v_pc >= 0x80145DDC && v_pc <= 0x80145F14 { f_80145ddc(p); return; }
        if v_pc >= 0x80145F28 && v_pc <= 0x80145FFC { f_80145f28(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_80144020(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80144020 => {
                cyc += 2;
                p.r[2] = 0x00000400;
                p.r[18] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x80144028;
            }
            0x80144028 => {
                cyc += 14;
                p.r[17] = 0x80180000;
                p.r[17] = 0x8017C44C;
                p.r[4] = p.r[4].wrapping_add(p.r[17]);
                p.r[2] = 0x00000100;
                p.w16(p.r[29].wrapping_add(0x0000001C), p.r[2] as u16);
                p.w16(p.r[29].wrapping_add(0x0000001E), p.r[2] as u16);
                p.r[2] = p.r[29].wrapping_add(0x00000018);
                p.r[7] = 0x80190000;
                p.r[7] = p.ram[0x65F94] & 0xFFFF;
                p.r[6] = 0x00000000;
                p.w16(p.r[29].wrapping_add(0x00000018), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x0000001A), 0u32 as u16);
                p.r[31] = 0x80144060;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x8014215C; return;
            }
            0x80144060 => {
                cyc += 2;
                let b_taken = p.r[22] == 0u32;
                p.r[16] = p.r[17].wrapping_add(0xFFFFFFF0);
                cur_pc = if b_taken { 0x80144108 } else { 0x80144068 };
            }
            0x80144068 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F16F];
                                p.r[4] = p.r[2] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] << 4;
                p.r[31] = 0x80144088;
                p.r[4] = p.r[4].wrapping_add(p.r[16]);
                p.cycles = cyc; p.pc = 0x80144DBC; return;
            }
            0x80144088 => {
                cyc += 32;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F16F];
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F16F];
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w8(p.r[2].wrapping_add(0x00000005), 0u32 as u8);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F16F];
                p.r[5] = p.r[22] ^ 0x2;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w8(p.r[2].wrapping_add(0x00000006), 0u32 as u8);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F16F];
                p.r[5] = if p.r[5] < 0x00000001 { 1 } else { 0 };
                p.r[4] = p.r[2] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] << 4;
                p.r[31] = 0x80144108;
                p.r[4] = p.r[4].wrapping_add(p.r[16]);
                p.cycles = cyc; p.pc = 0x80144C54; return;
            }
            0x80144108 => {
                cyc += 48;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F16F];
                p.r[2] = p.r[17].wrapping_add(0xFFFFFFF0);
                p.r[3] = p.r[4] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 4;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F3F1];
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[20] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[21] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000C), p.r[19] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000E), p.r[23] as u16);
                p.r[2] = 0x80190000;
                p.r[2] = 0x80193A50;
                p.r[1] = 0x80180000;
                p.r[1] = 0x8017C458;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1], p.r[18]);
                p.r[1] = 0x80180000;
                p.r[1] = 0x8017C464;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1], 0u32);
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] << 4;
                p.r[1] = 0x80180000;
                p.r[1] = 0x8017C460;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1], p.r[2]);
                p.r[2] = 0x80190000;
                p.r[2] = 0x80193E50;
                p.r[1] = 0x80180000;
                p.r[1] = 0x8017C460;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[5] = p.r32(p.r[1]);
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = 0x8017C45C;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1], p.r[4]);
                p.w8(p.r[5], 0u32 as u8);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F16F];
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 4;
                p.r[1] = 0x80180000;
                cur_pc = 0x801441C8;
            }
            0x801441C8 => {
                cyc += 5;
                p.r[1] = p.r[1].wrapping_add(0xFFFFC45C);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[16] = p.r32(p.r[1]);
                let b_taken = (p.r[18] as i32) <= 0;
                p.r[17] = 0x00000000;
                cur_pc = if b_taken { 0x80144200 } else { 0x801441DC };
            }
            0x801441DC => {
                cyc += 2;
                p.r[31] = 0x801441E4;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80144D44; return;
            }
            0x801441E4 => {
                cyc += 7;
                p.r[2] = 0x80190000;
                p.r[2] = p.ram[0x65F95] & 0xFFFF;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = if (p.r[17] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x801441DC } else { 0x80144200 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80144200 => {
                cyc += 10;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F3F1];
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F16F];
                p.r[3] = p.r[18].wrapping_add(p.r[3]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F3F1, p.r[3]);
                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F16F, p.r[3]);
                cur_pc = 0x80144228;
            }
            0x80144228 => {
                cyc += 12;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[29] = p.r[29].wrapping_add(0x00000050);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144258 => {
                cyc += 17;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF98);
                p.r[6] = 0x00000080;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[6]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[6]);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                let b_taken = (p.r[4] as i32) < 0;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[6]);
                cur_pc = if b_taken { 0x801442B4 } else { 0x8014429C };
            }
            0x8014429C => {
                cyc += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F16F];
                                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[4] << 1;
                if b_taken { p.cycles = cyc; p.pc = 0x801442F0; return; }
                cur_pc = 0x801442B4;
            }
            0x801442B4 => {
                cyc += 13;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F170];
                                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 4;
                p.r[1] = 0x80180000;
                p.r[1] = 0x8017C460;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1]);
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[4] << 1;
                if b_taken { p.cycles = cyc; p.pc = 0x801442F0; return; }
                cur_pc = 0x801442E8;
            }
            0x801442E8 => {
                cyc += 2;
                p.r[2] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8014454C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801442f0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801442F0 => {
                cyc += 21;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 4;
                p.r[3] = 0x80180000;
                p.r[3] = 0x8017C43C;
                p.r[19] = p.r[2].wrapping_add(p.r[3]);
                p.r[6] = p.r[19].wrapping_add(0x00000010);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[6]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[16] = p.r32(p.r[19].wrapping_add(0x00000024));
                p.r[30] = p.r32(p.r[19].wrapping_add(0x0000001C));
                p.r[17] = (p.r16(p.r[19].wrapping_add(0x00000008)) as i16 as i32) as u32;
                p.r[21] = (p.r16(p.r[19].wrapping_add(0x0000000A)) as i16 as i32) as u32;
                p.r[2] = (p.r16(p.r[19].wrapping_add(0x0000000C)) as i16 as i32) as u32;
                p.r[3] = (p.r16(p.r[19].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                                p.r[3] = p.r[21].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[3]);
                p.r[18] = p.r32(p.r[19].wrapping_add(0x00000020));
                p.r[22] = p.r32(p.r[19].wrapping_add(0x0000002C));
                p.r[31] = 0x80144344;
                p.r[23] = p.r[17].wrapping_add(p.r[2]);
                p.cycles = cyc; p.pc = 0x80144C3C; return;
            }
            0x80144344 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16]) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801444EC; return; }
                cur_pc = 0x80144354;
            }
            0x80144354 => {
                cyc += 2;
                let b_taken = p.r[30] == 0u32;
                p.r[2] = 0x00000020;
                if b_taken { p.cycles = cyc; p.pc = 0x801444EC; return; }
                cur_pc = 0x8014435C;
            }
            0x8014435C => {
                cyc += 4;
                p.r[3] = p.r8(p.r[16]) as u32;
                                let b_taken = p.r[3] == p.r[2];
                p.r[20] = 0x00000000;
                cur_pc = if b_taken { 0x80144488 } else { 0x8014436C };
            }
            0x8014436C => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 33 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000009;
                cur_pc = if b_taken { 0x80144390 } else { 0x80144378 };
            }
            0x80144378 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x0000000A;
                cur_pc = if b_taken { 0x801443F0 } else { 0x80144380 };
            }
            0x80144380 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x801444A0 } else { 0x80144388 };
            }
            0x80144388 => {
                cyc += 2;
                cur_pc = 0x801443F8;
            }
            0x80144390 => {
                cyc += 3;
                p.r[2] = 0x0000007E;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0x00000063;
                cur_pc = if b_taken { 0x801443F8 } else { 0x8014439C };
            }
            0x8014439C => {
                cyc += 5;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[3] = p.r8(p.r[16]) as u32;
                                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x801444A4 } else { 0x801443B0 };
            }
            0x801443B0 => {
                cyc += 16;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = p.r8(p.r[16]) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[3] = p.r8(p.r[16]) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFD0);
                p.r[2] = p.r[2] << 4;
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r8(p.r[16]) as u32;
                p.r[3] = p.r[3] << 4;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[3]);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFD0);
                p.r[2] = p.r[2] << 4;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                cur_pc = 0x801444A4;
            }
            0x801443F0 => {
                cyc += 2;
                p.r[17] = p.r[17].wrapping_add(0x00000020);
                cur_pc = 0x8014448C;
            }
            0x801443F8 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[16]) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFF9F);
                p.r[2] = if p.r[2] < 0x0000001A { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8014441C } else { 0x80144410 };
            }
            0x80144410 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[16]) as u32;
                p.r[3] = p.r[2].wrapping_add(0xFFFFFFC0);
                cur_pc = 0x80144428;
            }
            0x8014441C => {
                cyc += 3;
                p.r[2] = p.r8(p.r[16]) as u32;
                                p.r[3] = p.r[2].wrapping_add(0xFFFFFFE0);
                cur_pc = 0x80144428;
            }
            0x80144428 => {
                cyc += 2;
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[2] = p.r[3];
                cur_pc = if b_taken { 0x80144434 } else { 0x80144430 };
            }
            0x80144430 => {
                cyc += 1;
                p.r[2] = p.r[3].wrapping_add(0x0000000F);
                cur_pc = 0x80144434;
            }
            0x80144434 => {
                cyc += 21;
                p.r[5] = ((p.r[2] as i32) >> 4) as u32;
                p.r[2] = p.r[5] << 4;
                p.r[2] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[2] << 3;
                p.r[2] = p.r[5] << 3;
                p.w8(p.r[18].wrapping_add(0x0000000C), p.r[4] as u8);
                p.w8(p.r[18].wrapping_add(0x0000000D), p.r[2] as u8);
                p.w16(p.r[18].wrapping_add(0x00000008), p.r[17] as u16);
                p.w16(p.r[18].wrapping_add(0x0000000A), p.r[21] as u16);
                p.r[6] = p.r8(p.r[29].wrapping_add(0x00000028)) as u32;
                p.r[5] = p.r[18];
                p.w8(p.r[18].wrapping_add(0x00000004), p.r[6] as u8);
                p.r[6] = p.r8(p.r[29].wrapping_add(0x00000030)) as u32;
                                p.w8(p.r[18].wrapping_add(0x00000005), p.r[6] as u8);
                p.r[6] = p.r8(p.r[29].wrapping_add(0x00000038)) as u32;
                                p.w8(p.r[18].wrapping_add(0x00000006), p.r[6] as u8);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[31] = 0x80144488;
                p.r[18] = p.r[18].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x80144488 => {
                cyc += 1;
                p.r[17] = p.r[17].wrapping_add(0x00000008);
                cur_pc = 0x8014448C;
            }
            0x8014448C => {
                cyc += 3;
                p.r[2] = if (p.r[17] as i32) < (p.r[23] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801444A4 } else { 0x80144498 };
            }
            0x80144498 => {
                cyc += 2;
                let b_taken = p.r[22] != 0u32;
                cur_pc = if b_taken { 0x801444A4 } else { 0x801444A0 };
            }
            0x801444A0 => {
                cyc += 1;
                p.r[20] = 0x00000001;
                cur_pc = 0x801444A4;
            }
            0x801444A4 => {
                cyc += 2;
                let b_taken = p.r[20] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801444D8; return; }
                cur_pc = 0x801444AC;
            }
            0x801444AC => {
                cyc += 5;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = if (p.r[6] as i32) < (p.r[17] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[21] = p.r[21].wrapping_add(0x00000008);
                p.cycles = cyc; p.pc = if b_taken { 0x801444C4 } else { 0x801444C0 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801444c0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801444C0 => {
                cyc += 1;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[17]);
                cur_pc = 0x801444C4;
            }
            0x801444C4 => {
                cyc += 5;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = (p.r16(p.r[19].wrapping_add(0x00000008)) as i16 as i32) as u32;
                p.r[2] = if (p.r[21] as i32) < (p.r[6] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801444EC } else { 0x801444D8 };
            }
            0x801444D8 => {
                cyc += 5;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = p.r8(p.r[16]) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[30] = p.r[30].wrapping_add(0xFFFFFFFF);
                if b_taken { p.cycles = cyc; p.pc = 0x80144354; return; }
                cur_pc = 0x801444EC;
            }
            0x801444EC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80144530 } else { 0x801444FC };
            }
            0x801444FC => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[31] = 0x80144508;
                p.r[5] = p.r[19];
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x80144508 => {
                cyc += 2;
                let b_taken = p.r[22] == 0u32;
                cur_pc = if b_taken { 0x80144530 } else { 0x80144510 };
            }
            0x80144510 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000008)) as u32;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r[6].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFF8);
                p.r[3] = p.r[21].wrapping_sub(p.r[3]);
                p.w16(p.r[19].wrapping_add(0x0000000C), p.r[2] as u16);
                p.w16(p.r[19].wrapping_add(0x0000000E), p.r[3] as u16);
                cur_pc = 0x80144530;
            }
            0x80144530 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[31] = 0x8014453C;
                p.cycles = cyc; p.pc = 0x80141A30; return;
            }
            0x8014453C => {
                cyc += 4;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000024));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.w32(p.r[19].wrapping_add(0x00000028), 0u32);
                p.w8(p.r[3], 0u32 as u8);
                cur_pc = 0x8014454C;
            }
            0x8014454C => {
                cyc += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[29] = p.r[29].wrapping_add(0x00000068);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144580 => {
                cyc += 16;
                p.w32(p.r[29], p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000004), p.r[5]);
                p.w32(p.r[29].wrapping_add(0x00000008), p.r[6]);
                p.w32(p.r[29].wrapping_add(0x0000000C), p.r[7]);
                p.r[29] = p.r[29].wrapping_add(0xFFFFFDC8);
                p.r[2] = p.r[29].wrapping_add(0x0000023C);
                p.w32(p.r[29].wrapping_add(0x00000230), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000022C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000228), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000224), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000220), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000021C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000218), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000238), p.r[4]);
                let b_taken = (p.r[4] as i32) < 0;
                p.w32(p.r[29].wrapping_add(0x00000210), p.r[2]);
                cur_pc = if b_taken { 0x801445D8 } else { 0x801445C0 };
            }
            0x801445C0 => {
                cyc += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F16F];
                                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[29].wrapping_add(0x00000240);
                cur_pc = if b_taken { 0x80144614 } else { 0x801445D8 };
            }
            0x801445D8 => {
                cyc += 13;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F170];
                                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 4;
                p.r[1] = 0x80180000;
                p.r[1] = 0x8017C460;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[1]);
                p.r[19] = p.r[4];
                let b_taken = p.r[3] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000238), p.r[2]);
                cur_pc = if b_taken { 0x8014461C } else { 0x8014460C };
            }
            0x8014460C => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x80144940; return;
            }
            0x80144614 => {
                cyc += 2;
                p.w32(p.r[29].wrapping_add(0x00000210), p.r[2]);
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000023C));
                cur_pc = 0x8014461C;
            }
            0x8014461C => {
                cyc += 14;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000238));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 4;
                p.r[3] = 0x80180000;
                p.r[3] = 0x8017C43C;
                p.r[17] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000001C));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8014460C } else { 0x80144654 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80144654 => {
                cyc += 4;
                p.r[5] = p.r8(p.r[19]) as u32;
                                let b_taken = p.r[5] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80144928; return; }
                cur_pc = 0x80144664;
            }
            0x80144664 => {
                cyc += 3;
                p.r[21] = 0x00000025;
                p.r[20] = 0xCCCC0000;
                p.r[20] = 0xCCCCCCCD;
                cur_pc = 0x80144670;
            }
            0x80144670 => {
                cyc += 2;
                let b_taken = p.r[5] != p.r[21];
                cur_pc = if b_taken { 0x8014468C } else { 0x80144678 };
            }
            0x80144678 => {
                cyc += 5;
                p.r[19] = p.r[19].wrapping_add(0x00000001);
                p.r[5] = p.r8(p.r[19]) as u32;
                                let b_taken = p.r[5] != p.r[21];
                p.r[18] = 0x00000000;
                cur_pc = if b_taken { 0x801446C4 } else { 0x8014468C };
            }
            0x8014468C => {
                cyc += 12;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000024));
                p.r[2] = p.r[4].wrapping_add(0x00000001);
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w32(p.r[17].wrapping_add(0x00000028), p.r[2]);
                p.w8(p.r[3], p.r[5] as u8);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000001C));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[19] = p.r[19].wrapping_add(0x00000001);
                if b_taken { p.cycles = cyc; p.pc = 0x80144918; return; }
                cur_pc = 0x801446BC;
            }
            0x801446BC => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x80144940; return;
            }
            0x801446C4 => {
                cyc += 4;
                p.r[2] = p.r[5] ^ 0x30;
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[7] = p.r[2];
                p.cycles = cyc; p.pc = 0x801446F0; return;
            }
            0x801446D4 => {
                cyc += 7;
                p.r[2] = p.r[18] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.r[2] = p.r[2] << 1;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFD0);
                p.r[18] = p.r[2].wrapping_add(p.r[5]);
                p.r[19] = p.r[19].wrapping_add(0x00000001);
                p.r[5] = p.r8(p.r[19]) as u32;
                p.cycles = cyc; p.pc = 0x801446F0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801446f0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801446F0 => {
                cyc += 5;
                                p.r[2] = p.r[5].wrapping_add(0xFFFFFFD0);
                p.r[2] = if p.r[2] < 0x0000000A { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801446D4; return; }
                cur_pc = 0x80144704;
            }
            0x80144704 => {
                cyc += 2;
                let b_taken = (p.r[18] as i32) > 0;
                p.r[16] = p.r[29].wrapping_add(0x00000210);
                cur_pc = if b_taken { 0x80144710 } else { 0x8014470C };
            }
            0x8014470C => {
                cyc += 1;
                p.r[18] = 0x00000001;
                cur_pc = 0x80144710;
            }
            0x80144710 => {
                cyc += 4;
                p.r[3] = p.r[5].wrapping_add(0xFFFFFFA8);
                p.r[2] = if p.r[3] < 0x00000021 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                cur_pc = if b_taken { 0x80144874 } else { 0x80144720 };
            }
            0x80144720 => {
                cyc += 7;
                p.r[1] = 0x800D0000;
                p.r[1] = 0x800D0B9C;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1]);
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014473C => {
                cyc += 8;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000210));
                                p.r[2] = p.r[3].wrapping_add(0x00000004);
                p.w32(p.r[29].wrapping_add(0x00000210), p.r[2]);
                p.r[4] = p.r32(p.r[3]);
                                let b_taken = (p.r[4] as i32) >= 0;
                p.r[5] = 0x00000000;
                cur_pc = if b_taken { 0x80144764 } else { 0x8014475C };
            }
            0x8014475C => {
                cyc += 2;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.r[5] = 0x0000002D;
                cur_pc = 0x80144764;
            }
            0x80144764 => {
                cyc += 1;
                p.r[6] = 0x00000000;
                cur_pc = 0x80144768;
            }
            0x80144768 => {
                cyc += 13;
                p.op_multu(p.r[4], p.r[20]);
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[3] = p.hi;
                p.r[3] = p.r[3] >> 3;
                p.r[2] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.r[2] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r[2].wrapping_add(0x00000030);
                p.w8(p.r[16], p.r[2] as u8);
                let b_taken = p.r[6] == 0u32;
                p.r[4] = p.r[3];
                cur_pc = if b_taken { 0x80144768 } else { 0x8014479C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014479C => {
                cyc += 2;
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x80144768 } else { 0x801447A4 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801447A4 => {
                cyc += 2;
                let b_taken = p.r[5] == 0u32;
                p.r[2] = if (p.r[6] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x80144878; return; }
                cur_pc = 0x801447AC;
            }
            0x801447AC => {
                cyc += 4;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[16], p.r[5] as u8);
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                cur_pc = 0x80144874;
            }
            0x801447BC => {
                cyc += 5;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000210));
                p.r[6] = 0x00000000;
                p.r[2] = p.r[3].wrapping_add(0x00000004);
                p.w32(p.r[29].wrapping_add(0x00000210), p.r[2]);
                p.r[4] = p.r32(p.r[3]);
                cur_pc = 0x801447D0;
            }
            0x801447D0 => {
                cyc += 1;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                cur_pc = 0x801447D4;
            }
            0x801447D4 => {
                cyc += 9;
                p.r[2] = p.r[4] & 0xF;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F3F2];
                p.r[4] = p.r[4] >> 4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[3]) as u32;
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                let b_taken = p.r[6] == 0u32;
                p.w8(p.r[16], p.r[2] as u8);
                cur_pc = if b_taken { 0x801447D0 } else { 0x801447F8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801447F8 => {
                cyc += 2;
                let b_taken = p.r[4] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                cur_pc = if b_taken { 0x801447D4 } else { 0x80144800 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80144800 => {
                cyc += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = p.r[7] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[6] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                cur_pc = if b_taken { 0x80144874 } else { 0x80144810 };
            }
            0x80144810 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00000030;
                if b_taken { p.cycles = cyc; p.pc = 0x801448C0; return; }
                cur_pc = 0x80144818;
            }
            0x80144818 => {
                cyc += 5;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[2] = if (p.r[6] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w8(p.r[16], p.r[3] as u8);
                cur_pc = if b_taken { 0x80144818 } else { 0x8014482C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014482C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80144878; return;
            }
            0x80144834 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000210));
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.r[3] = p.r[2].wrapping_add(0x00000004);
                p.w32(p.r[29].wrapping_add(0x00000210), p.r[3]);
                p.r[2] = p.r8(p.r[2]) as u32;
                p.r[6] = 0x00000001;
                p.w8(p.r[16], p.r[2] as u8);
                cur_pc = 0x80144874;
            }
            0x80144854 => {
                cyc += 7;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000210));
                                p.r[2] = p.r[3].wrapping_add(0x00000004);
                p.w32(p.r[29].wrapping_add(0x00000210), p.r[2]);
                p.r[16] = p.r32(p.r[3]);
                p.r[31] = 0x80144870;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x801393F8; return;
            }
            0x80144870 => {
                cyc += 1;
                p.r[6] = p.r[2];
                cur_pc = 0x80144874;
            }
            0x80144874 => {
                cyc += 1;
                p.r[2] = if (p.r[6] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                p.cycles = cyc; p.pc = 0x80144878; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80144878(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80144878 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801448C0 } else { 0x80144880 };
            }
            0x80144880 => {
                cyc += 1;
                p.r[5] = 0x00000020;
                cur_pc = 0x80144884;
            }
            0x80144884 => {
                cyc += 12;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000024));
                p.r[2] = p.r[4].wrapping_add(0x00000001);
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w32(p.r[17].wrapping_add(0x00000028), p.r[2]);
                p.w8(p.r[3], p.r[5] as u8);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000001C));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = p.r[18].wrapping_add(0xFFFFFFFF);
                if b_taken { p.cycles = cyc; p.pc = 0x8014460C; return; }
                cur_pc = 0x801448B4;
            }
            0x801448B4 => {
                cyc += 3;
                p.r[2] = if (p.r[6] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80144884 } else { 0x801448C0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801448C0 => {
                cyc += 4;
                p.r[6] = p.r[6].wrapping_add(0xFFFFFFFF);
                p.r[2] = 0xFFFFFFFF;
                let b_taken = p.r[6] == p.r[2];
                p.r[5] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x80144914 } else { 0x801448D0 };
            }
            0x801448D0 => {
                cyc += 14;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000028));
                                p.r[2] = p.r[4].wrapping_add(0x00000001);
                p.w32(p.r[17].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000024));
                p.r[3] = p.r8(p.r[16]) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w8(p.r[2], p.r[3] as u8);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000001C));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                if b_taken { p.cycles = cyc; p.pc = 0x8014460C; return; }
                cur_pc = 0x80144908;
            }
            0x80144908 => {
                cyc += 3;
                p.r[6] = p.r[6].wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[6] != p.r[5];
                cur_pc = if b_taken { 0x801448D0 } else { 0x80144914 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80144914 => {
                cyc += 1;
                p.r[19] = p.r[19].wrapping_add(0x00000001);
                cur_pc = 0x80144918;
            }
            0x80144918 => {
                cyc += 4;
                p.r[5] = p.r8(p.r[19]) as u32;
                                let b_taken = p.r[5] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80144670; return; }
                cur_pc = 0x80144928;
            }
            0x80144928 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w8(p.r[2], 0u32 as u8);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000028));
                cur_pc = 0x80144940;
            }
            0x80144940 => {
                cyc += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000230));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000022C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000228));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000224));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000220));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000021C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000218));
                p.r[29] = p.r[29].wrapping_add(0x00000238);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144968 => {
                cyc += 3;
                p.r[10] = 0x000000A0;
                let j_tgt = p.r[10];
                p.r[9] = 0x0000002B;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144978 => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x801449A4;
                p.r[17] = p.r[7];
                p.cycles = cyc; p.pc = 0x801413B4; return;
            }
            0x801449A4 => {
                cyc += 3;
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] == p.r[3];
                p.r[3] = p.r[16] & 0x3;
                cur_pc = if b_taken { 0x801449C4 } else { 0x801449B0 };
            }
            0x801449B0 => {
                cyc += 2;
                p.r[31] = 0x801449B8;
                p.cycles = cyc; p.pc = 0x801413B4; return;
            }
            0x801449B8 => {
                cyc += 3;
                p.r[3] = 0x00000002;
                let b_taken = p.r[2] != p.r[3];
                p.r[3] = p.r[16] & 0x3;
                cur_pc = if b_taken { 0x801449EC } else { 0x801449C4 };
            }
            0x801449C4 => {
                cyc += 10;
                p.r[3] = p.r[3] << 9;
                p.r[2] = p.r[18] & 0x3;
                p.r[2] = p.r[2] << 7;
                p.r[3] = p.r[3] | p.r[2];
                p.r[2] = p.r[17] & 0x300;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[3] = p.r[3] | p.r[2];
                p.r[2] = p.r[19] & 0x3FF;
                p.r[2] = ((p.r[2] as i32) >> 6) as u32;
                cur_pc = 0x80144A1C;
            }
            0x801449EC => {
                cyc += 12;
                p.r[3] = p.r[3] << 7;
                p.r[2] = p.r[18] & 0x3;
                p.r[2] = p.r[2] << 5;
                p.r[3] = p.r[3] | p.r[2];
                p.r[2] = p.r[17] & 0x100;
                p.r[2] = ((p.r[2] as i32) >> 4) as u32;
                p.r[3] = p.r[3] | p.r[2];
                p.r[2] = p.r[19] & 0x3FF;
                p.r[2] = ((p.r[2] as i32) >> 6) as u32;
                p.r[3] = p.r[3] | p.r[2];
                p.r[2] = p.r[17] & 0x200;
                p.r[2] = p.r[2] << 2;
                cur_pc = 0x80144A1C;
            }
            0x80144A1C => {
                cyc += 9;
                p.r[2] = p.r[3] | p.r[2];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144A40 => {
                cyc += 6;
                p.r[2] = p.r[5] << 6;
                p.r[4] = ((p.r[4] as i32) >> 4) as u32;
                p.r[4] = p.r[4] & 0x3F;
                p.r[2] = p.r[2] | p.r[4];
                let j_tgt = p.r[31];
                p.r[2] = p.r[2] & 0xFFFF;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144A58 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[31] = 0x80144A6C;
                p.r[16] = p.r[4];
                p.cycles = cyc; p.pc = 0x801413B4; return;
            }
            0x80144A6C => {
                cyc += 3;
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] == p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x80144A8C; return; }
                cur_pc = 0x80144A78;
            }
            0x80144A78 => {
                cyc += 2;
                p.r[31] = 0x80144A80;
                p.cycles = cyc; p.pc = 0x801413B4; return;
            }
            0x80144A80 => {
                cyc += 3;
                p.r[3] = 0x00000002;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[16] & 0xFFFF;
                p.cycles = cyc; p.pc = if b_taken { 0x80144AD0 } else { 0x80144A8C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80144a8c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80144A8C => {
                cyc += 15;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0C20;
                p.r[2] = p.r[16] & 0xFFFF;
                p.r[5] = p.r[2] >> 9;
                p.r[5] = p.r[5] & 0x3;
                p.r[6] = p.r[2] >> 7;
                p.r[6] = p.r[6] & 0x3;
                p.r[7] = p.r[2] << 6;
                p.r[7] = p.r[7] & 0x7C0;
                p.r[2] = p.r[2] << 3;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0C6];
                p.r[2] = p.r[2] & 0x300;
                let j_tgt = p.r[3];
                p.r[31] = 0x80144AC8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144AC8 => {
                cyc += 2;
                cur_pc = 0x80144B14;
            }
            0x80144AD0 => {
                cyc += 17;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0C20;
                p.r[5] = p.r[2] >> 7;
                p.r[5] = p.r[5] & 0x3;
                p.r[6] = p.r[2] >> 5;
                p.r[6] = p.r[6] & 0x3;
                p.r[7] = p.r[2] << 6;
                p.r[7] = p.r[7] & 0x7C0;
                p.r[3] = p.r[2] << 4;
                p.r[3] = p.r[3] & 0x100;
                p.r[2] = p.r[2] >> 2;
                p.r[2] = p.r[2] & 0x200;
                p.r[8] = 0x80180000;
                p.r[8] = p.ram[0x5F0C6];
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                let j_tgt = p.r[8];
                p.r[31] = 0x80144B14;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144B14 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144B28 => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[6] = p.r[4];
                p.r[5] = p.r[6] & 0x3F;
                p.r[6] = p.r[6] & 0xFFFF;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0C38;
                p.r[5] = p.r[5] << 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0C6];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                let j_tgt = p.r[2];
                p.r[31] = 0x80144B58;
                p.r[6] = p.r[6] >> 6;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144B58 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144B68 => {
                cyc += 7;
                p.r[3] = 0x00FF0000;
                p.r[2] = p.r32(p.r[4]);
                p.r[3] = 0x00FFFFFF;
                p.r[2] = p.r[2] & p.r[3];
                p.r[3] = 0x80000000;
                let j_tgt = p.r[31];
                p.r[2] = p.r[2] | p.r[3];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144B84 => {
                cyc += 7;
                p.r[3] = 0x00FF0000;
                p.r[2] = p.r32(p.r[4]);
                p.r[3] = 0x00FFFFFF;
                p.r[2] = p.r[2] & p.r[3];
                p.r[2] = p.r[2] ^ p.r[3];
                let j_tgt = p.r[31];
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144BA0 => {
                cyc += 15;
                p.r[6] = 0x00FF0000;
                p.r[6] = 0x00FFFFFF;
                p.r[7] = 0xFF000000;
                p.r[3] = p.r32(p.r[5]);
                p.r[2] = p.r32(p.r[4]);
                p.r[3] = p.r[3] & p.r[7];
                p.r[2] = p.r[2] & p.r[6];
                p.r[3] = p.r[3] | p.r[2];
                p.w32(p.r[5], p.r[3]);
                p.r[2] = p.r32(p.r[4]);
                p.r[5] = p.r[5] & p.r[6];
                p.r[2] = p.r[2] & p.r[7];
                p.r[2] = p.r[2] | p.r[5];
                let j_tgt = p.r[31];
                p.w32(p.r[4], p.r[2]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144BDC => {
                cyc += 15;
                p.r[7] = 0x00FF0000;
                p.r[7] = 0x00FFFFFF;
                p.r[8] = 0xFF000000;
                p.r[3] = p.r32(p.r[6]);
                p.r[2] = p.r32(p.r[4]);
                p.r[3] = p.r[3] & p.r[8];
                p.r[2] = p.r[2] & p.r[7];
                p.r[3] = p.r[3] | p.r[2];
                p.w32(p.r[6], p.r[3]);
                p.r[2] = p.r32(p.r[4]);
                p.r[5] = p.r[5] & p.r[7];
                p.r[2] = p.r[2] & p.r[8];
                p.r[2] = p.r[2] | p.r[5];
                let j_tgt = p.r[31];
                p.w32(p.r[4], p.r[2]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144C18 => {
                cyc += 9;
                p.r[6] = 0x00FF0000;
                p.r[6] = 0x00FFFFFF;
                p.r[3] = 0xFF000000;
                p.r[2] = p.r32(p.r[4]);
                p.r[5] = p.r[5] & p.r[6];
                p.r[2] = p.r[2] & p.r[3];
                p.r[2] = p.r[2] | p.r[5];
                let j_tgt = p.r[31];
                p.w32(p.r[4], p.r[2]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144C3C => {
                cyc += 6;
                p.r[3] = 0x00FF0000;
                p.r[2] = p.r32(p.r[4]);
                p.r[3] = 0x00FFFFFF;
                p.r[2] = p.r[2] | p.r[3];
                let j_tgt = p.r[31];
                p.w32(p.r[4], p.r[2]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144C54 => {
                cyc += 2;
                let b_taken = p.r[5] == 0u32;
                cur_pc = if b_taken { 0x80144C68 } else { 0x80144C5C };
            }
            0x80144C5C => {
                cyc += 3;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000007)) as u32;
                p.r[2] = p.r[2] | 0x2;
                cur_pc = 0x80144C74;
            }
            0x80144C68 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000007)) as u32;
                                p.r[2] = p.r[2] & 0xFD;
                cur_pc = 0x80144C74;
            }
            0x80144C74 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144C7C => {
                cyc += 2;
                let b_taken = p.r[5] == 0u32;
                cur_pc = if b_taken { 0x80144C90 } else { 0x80144C84 };
            }
            0x80144C84 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000007)) as u32;
                p.r[2] = p.r[2] | 0x1;
                cur_pc = 0x80144C9C;
            }
            0x80144C90 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000007)) as u32;
                                p.r[2] = p.r[2] & 0xFE;
                cur_pc = 0x80144C9C;
            }
            0x80144C9C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144CA4 => {
                cyc += 5;
                p.r[2] = 0x00000004;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x00000020;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144CB8 => {
                cyc += 5;
                p.r[2] = 0x00000007;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x00000024;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144CCC => {
                cyc += 5;
                p.r[2] = 0x00000006;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x00000030;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144CE0 => {
                cyc += 5;
                p.r[2] = 0x00000009;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x00000034;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80144cf4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80144CF4 => {
                cyc += 5;
                p.r[2] = 0x00000005;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x00000028;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144D08 => {
                cyc += 5;
                p.r[2] = 0x00000009;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x0000002C;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144D1C => {
                cyc += 5;
                p.r[2] = 0x00000008;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x00000038;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144D30 => {
                cyc += 5;
                p.r[2] = 0x0000000C;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x0000003C;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144D44 => {
                cyc += 5;
                p.r[2] = 0x00000003;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x00000074;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144D58 => {
                cyc += 5;
                p.r[2] = 0x00000003;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x0000007C;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144D6C => {
                cyc += 5;
                p.r[2] = 0x00000004;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x00000064;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144D80 => {
                cyc += 5;
                p.r[2] = 0x00000002;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x00000068;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144D94 => {
                cyc += 5;
                p.r[2] = 0x00000002;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x00000070;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144DA8 => {
                cyc += 5;
                p.r[2] = 0x00000002;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x00000078;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144DBC => {
                cyc += 5;
                p.r[2] = 0x00000003;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x00000060;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144DD0 => {
                cyc += 5;
                p.r[2] = 0x00000003;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x00000040;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144DE4 => {
                cyc += 5;
                p.r[2] = 0x00000004;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x00000050;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144DF8 => {
                cyc += 8;
                p.r[3] = 0x55550000;
                p.r[3] = 0x55555555;
                p.r[2] = 0x00000005;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x00000048;
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                let j_tgt = p.r[31];
                p.w32(p.r[4].wrapping_add(0x00000014), p.r[3]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144E18 => {
                cyc += 8;
                p.r[3] = 0x55550000;
                p.r[3] = 0x55555555;
                p.r[2] = 0x00000007;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x00000058;
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                let j_tgt = p.r[31];
                p.w32(p.r[4].wrapping_add(0x0000001C), p.r[3]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144E38 => {
                cyc += 8;
                p.r[3] = 0x55550000;
                p.r[3] = 0x55555555;
                p.r[2] = 0x00000006;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x0000004C;
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                let j_tgt = p.r[31];
                p.w32(p.r[4].wrapping_add(0x00000018), p.r[3]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144E58 => {
                cyc += 8;
                p.r[3] = 0x55550000;
                p.r[3] = 0x55555555;
                p.r[2] = 0x00000009;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x0000005C;
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                let j_tgt = p.r[31];
                p.w32(p.r[4].wrapping_add(0x00000024), p.r[3]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144E78 => {
                cyc += 5;
                p.r[2] = 0x00000003;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x00000002;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144E8C => {
                cyc += 7;
                p.r[2] = 0x00000005;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x00000001;
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = 0x80000000;
                let j_tgt = p.r[31];
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144EA8 => {
                cyc += 8;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000003)) as u32;
                p.r[3] = p.r8(p.r[5].wrapping_add(0x00000003)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 33 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x80144ED4 } else { 0x80144EC8 };
            }
            0x80144EC8 => {
                cyc += 3;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[3] as u8);
                p.w32(p.r[5], 0u32);
                cur_pc = 0x80144ED8;
            }
            0x80144ED4 => {
                cyc += 1;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x80144ED8;
            }
            0x80144ED8 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144EE0 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[5] = (p.r16(p.r[16]) as i16 as i32) as u32;
                p.r[6] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[7] = (p.r16(p.r[16].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[2] = (p.r16(p.r[16].wrapping_add(0x00000006)) as i16 as i32) as u32;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0C6];
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0C48;
                let j_tgt = p.r[3];
                p.r[31] = 0x80144F18;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80144f18(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80144F18 => {
                cyc += 8;
                p.r[5] = (p.r16(p.r[16].wrapping_add(0x00000008)) as i16 as i32) as u32;
                p.r[6] = (p.r16(p.r[16].wrapping_add(0x0000000A)) as i16 as i32) as u32;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0C6];
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0C60;
                let j_tgt = p.r[2];
                p.r[31] = 0x80144F38;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144F38 => {
                cyc += 10;
                p.r[5] = (p.r16(p.r[16].wrapping_add(0x0000000C)) as i16 as i32) as u32;
                p.r[6] = (p.r16(p.r[16].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                p.r[7] = (p.r16(p.r[16].wrapping_add(0x00000010)) as i16 as i32) as u32;
                p.r[2] = (p.r16(p.r[16].wrapping_add(0x00000012)) as i16 as i32) as u32;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0C6];
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0C70;
                let j_tgt = p.r[3];
                p.r[31] = 0x80144F60;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144F60 => {
                cyc += 7;
                p.r[5] = p.r8(p.r[16].wrapping_add(0x00000016)) as u32;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0C6];
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0C88;
                let j_tgt = p.r[2];
                p.r[31] = 0x80144F7C;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144F7C => {
                cyc += 7;
                p.r[5] = p.r8(p.r[16].wrapping_add(0x00000017)) as u32;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0C6];
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0C94;
                let j_tgt = p.r[2];
                p.r[31] = 0x80144F98;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144F98 => {
                cyc += 2;
                p.r[31] = 0x80144FA0;
                p.cycles = cyc; p.pc = 0x801413B4; return;
            }
            0x80144FA0 => {
                cyc += 3;
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x80144FC0 } else { 0x80144FAC };
            }
            0x80144FAC => {
                cyc += 2;
                p.r[31] = 0x80144FB4;
                p.cycles = cyc; p.pc = 0x801413B4; return;
            }
            0x80144FB4 => {
                cyc += 3;
                p.r[3] = 0x00000002;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80145004 } else { 0x80144FC0 };
            }
            0x80144FC0 => {
                cyc += 15;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0C20;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000014)) as u32;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0C6];
                p.r[5] = p.r[2] >> 9;
                p.r[5] = p.r[5] & 0x3;
                p.r[6] = p.r[2] >> 7;
                p.r[6] = p.r[6] & 0x3;
                p.r[7] = p.r[2] << 6;
                p.r[7] = p.r[7] & 0x7C0;
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2] & 0x300;
                let j_tgt = p.r[3];
                p.r[31] = 0x80144FFC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80144FFC => {
                cyc += 2;
                cur_pc = 0x8014504C;
            }
            0x80145004 => {
                cyc += 18;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0C20;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000014)) as u32;
                p.r[8] = 0x80180000;
                p.r[8] = p.ram[0x5F0C6];
                p.r[5] = p.r[2] >> 7;
                p.r[5] = p.r[5] & 0x3;
                p.r[6] = p.r[2] >> 5;
                p.r[6] = p.r[6] & 0x3;
                p.r[7] = p.r[2] << 6;
                p.r[7] = p.r[7] & 0x7C0;
                p.r[3] = p.r[2] << 4;
                p.r[3] = p.r[3] & 0x100;
                p.r[2] = p.r[2] >> 2;
                p.r[2] = p.r[2] & 0x200;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                let j_tgt = p.r[8];
                p.r[31] = 0x8014504C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014504C => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145060 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[5] = (p.r16(p.r[16]) as i16 as i32) as u32;
                p.r[6] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[7] = (p.r16(p.r[16].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[2] = (p.r16(p.r[16].wrapping_add(0x00000006)) as i16 as i32) as u32;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0C6];
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0CA0;
                let j_tgt = p.r[3];
                p.r[31] = 0x80145098;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145098 => {
                cyc += 10;
                p.r[5] = (p.r16(p.r[16].wrapping_add(0x00000008)) as i16 as i32) as u32;
                p.r[6] = (p.r16(p.r[16].wrapping_add(0x0000000A)) as i16 as i32) as u32;
                p.r[7] = (p.r16(p.r[16].wrapping_add(0x0000000C)) as i16 as i32) as u32;
                p.r[2] = (p.r16(p.r[16].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0C6];
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0CBC;
                let j_tgt = p.r[3];
                p.r[31] = 0x801450C0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801450C0 => {
                cyc += 7;
                p.r[5] = p.r8(p.r[16].wrapping_add(0x00000010)) as u32;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0C6];
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0CD8;
                let j_tgt = p.r[2];
                p.r[31] = 0x801450DC;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801450DC => {
                cyc += 7;
                p.r[5] = p.r8(p.r[16].wrapping_add(0x00000011)) as u32;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0C6];
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0CE4;
                let j_tgt = p.r[2];
                p.r[31] = 0x801450F8;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801450F8 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014510C => {
                cyc += 16;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F3F3];
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F3F4];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r32(p.r[2]);
                p.r[2] = p.r32(p.r[3]);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F3F5];
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[17] = p.r[2] & 0xFFFF;
                cur_pc = if b_taken { 0x8014515C } else { 0x8014514C };
            }
            0x8014514C => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F826];
                p.cycles = cyc; p.pc = 0x8014523C; return;
            }
            0x8014515C => {
                cyc += 3;
                p.r[2] = 0x00000001;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x8014523C; return; }
                cur_pc = 0x80145168;
            }
            0x80145168 => {
                cyc += 2;
                let b_taken = (p.r[4] as i32) <= 0;
                cur_pc = if b_taken { 0x80145188 } else { 0x80145170 };
            }
            0x80145170 => {
                cyc += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F3F6];
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                cur_pc = 0x80145190;
            }
            0x80145188 => {
                cyc += 2;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F3F6];
                cur_pc = 0x80145190;
            }
            0x80145190 => {
                cyc += 2;
                let b_taken = (p.r[4] as i32) <= 0;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = if b_taken { 0x8014519C } else { 0x80145198 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80145198(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80145198 => {
                cyc += 1;
                p.r[5] = p.r[4].wrapping_add(0xFFFFFFFF);
                cur_pc = 0x8014519C;
            }
            0x8014519C => {
                cyc += 2;
                p.r[31] = 0x801451A4;
                p.r[4] = p.r[2];
                p.cycles = cyc; p.pc = 0x80145254; return;
            }
            0x801451A4 => {
                cyc += 9;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F3F3];
                                p.r[16] = p.r32(p.r[2]);
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F826];
                p.r[5] = 0x00000001;
                p.r[31] = 0x801451C8;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x80145254; return;
            }
            0x801451C8 => {
                cyc += 4;
                p.r[2] = 0x00080000;
                p.r[2] = p.r[16] & p.r[2];
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80145214 } else { 0x801451D8 };
            }
            0x801451D8 => {
                cyc += 8;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F3F3];
                                p.r[2] = p.r32(p.r[3]);
                                p.r[2] = p.r[16] ^ p.r[2];
                let b_taken = (p.r[2] as i32) < 0;
                cur_pc = if b_taken { 0x80145214 } else { 0x801451F8 };
            }
            0x801451F8 => {
                cyc += 1;
                p.r[4] = 0x80000000;
                cur_pc = 0x801451FC;
            }
            0x801451FC => {
                cyc += 6;
                p.r[2] = p.r32(p.r[3]);
                                p.r[2] = p.r[16] ^ p.r[2];
                p.r[2] = p.r[2] & p.r[4];
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801451FC } else { 0x80145214 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80145214 => {
                cyc += 10;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F826];
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F3F4];
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F3F6, p.r[2]);
                p.r[3] = p.r32(p.r[3]);
                p.r[2] = p.r[17];
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F3F5, p.r[3]);
                cur_pc = 0x8014523C;
            }
            0x8014523C => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145254 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[5] = p.r[5] << 15;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[5]);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F826];
                                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                cur_pc = if b_taken { 0x801452E0 } else { 0x80145278 };
            }
            0x80145278 => {
                cyc += 1;
                p.r[3] = 0xFFFFFFFF;
                cur_pc = 0x8014527C;
            }
            0x8014527C => {
                cyc += 8;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x801452C8 } else { 0x8014529C };
            }
            0x8014529C => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0CF0;
                p.r[31] = 0x801452AC;
                p.cycles = cyc; p.pc = 0x8013CF7C; return;
            }
            0x801452AC => {
                cyc += 2;
                p.r[31] = 0x801452B4;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80145EA0; return;
            }
            0x801452B4 => {
                cyc += 3;
                p.r[4] = 0x00000003;
                p.r[31] = 0x801452C0;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80145EB0; return;
            }
            0x801452C0 => {
                cyc += 2;
                cur_pc = 0x801452E0;
            }
            0x801452C8 => {
                cyc += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F826];
                                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8014527C } else { 0x801452E0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801452E0 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801452F0 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F819];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80145310;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145310 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145320 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F819];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80145340;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145340 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145350 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F819];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000004));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80145370;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145370 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80145380(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80145380 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F819];
                p.r[5] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                                let j_tgt = p.r[2];
                p.r[31] = 0x801453A4;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801453A4 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801453B4 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F819];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                                let j_tgt = p.r[2];
                p.r[31] = 0x801453D4;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801453D4 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801453E4 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F819];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000010));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80145404;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145404 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145414 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F819];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000018));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80145434;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145434 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145444 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F3F7] >> 16;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145454 => {
                cyc += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F81B];
                                p.r[2] = p.r16(p.r[2]) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014546C => {
                cyc += 7;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F81B];
                                p.r[2] = p.r16(p.r[3]) as u32;
                p.w16(p.r[3], p.r[4] as u16);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145488 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = 0x8017CFDC;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.ram[0x5F3F7] & 0xFFFF;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x80145550 } else { 0x801454AC };
            }
            0x801454AC => {
                cyc += 15;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F81A];
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F81B];
                p.r[5] = 0x33330000;
                p.w16(p.r[2], 0u32 as u16);
                p.r[2] = p.r16(p.r[2]) as u32;
                p.r[5] = 0x33333333;
                p.w16(p.r[3], p.r[2] as u16);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F81C];
                p.r[4] = p.r[16];
                p.w32(p.r[2], p.r[5]);
                p.r[31] = 0x801454E8;
                p.r[5] = 0x0000041A;
                p.cycles = cyc; p.pc = 0x801459D8; return;
            }
            0x801454E8 => {
                cyc += 2;
                p.r[31] = 0x801454F0;
                p.r[4] = p.r[16].wrapping_add(0x00000038);
                p.cycles = cyc; p.pc = 0x80145A04; return;
            }
            0x801454F0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80145500 } else { 0x801454F8 };
            }
            0x801454F8 => {
                cyc += 2;
                p.r[31] = 0x80145500;
                p.cycles = cyc; p.pc = 0x80145564; return;
            }
            0x80145500 => {
                cyc += 6;
                p.r[16] = 0x80180000;
                p.r[16] = 0x8017D018;
                p.r[4] = 0x8017D014;
                p.r[2] = 0x8017DFF4;
                p.r[31] = 0x80145518;
                p.w32_ram(0x5F406, p.r[2]);
                p.cycles = cyc; p.pc = 0x80145E70; return;
            }
            0x80145518 => {
                cyc += 3;
                p.r[2] = 0x00000001;
                p.r[31] = 0x80145524;
                p.w16(p.r[16].wrapping_add(0xFFFFFFC4), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x80145A14; return;
            }
            0x80145524 => {
                cyc += 4;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F819];
                p.r[31] = 0x80145534;
                p.w32(p.r[3].wrapping_add(0x00000014), p.r[2]);
                p.cycles = cyc; p.pc = 0x80145B40; return;
            }
            0x80145534 => {
                cyc += 4;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F819];
                p.r[31] = 0x80145544;
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[2]);
                p.cycles = cyc; p.pc = 0x80145E40; return;
            }
            0x80145544 => {
                cyc += 2;
                p.r[31] = 0x8014554C;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFC4);
                p.cycles = cyc; p.pc = 0x80145E90; return;
            }
            0x8014554C => {
                cyc += 1;
                p.r[2] = p.r[16];
                cur_pc = 0x80145550;
            }
            0x80145550 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145564 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x80180000;
                p.r[17] = 0x8017CFDC;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[2] = p.ram[0x5F3F7] & 0xFFFF;
                                let b_taken = p.r[2] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x801455C0 } else { 0x80145598 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80145598(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80145598 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F81A];
                                p.r[5] = p.r16(p.r[2]) as u32;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0D34;
                p.r[31] = 0x801455B8;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x801455B8 => {
                cyc += 2;
                p.r[31] = 0x801455C0;
                p.cycles = cyc; p.pc = 0x80145E50; return;
            }
            0x801455C0 => {
                cyc += 15;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F81A];
                p.r[2] = 0x00000001;
                p.r[1] = 0x80180000;
                p.w16_ram(0x5F3F7, 16, p.r[2] as u16);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F403] & 0xFFFF;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F81B];
                p.r[4] = p.r16(p.r[4]) as u32;
                p.r[3] = p.r16(p.r[3]) as u32;
                p.r[2] = p.r[2] & p.r[4];
                p.r[16] = p.r[3] & p.r[2];
                let b_taken = p.r[16] == 0u32;
                cur_pc = if b_taken { 0x80145690 } else { 0x801455FC };
            }
            0x801455FC => {
                cyc += 2;
                p.r[19] = 0x00000001;
                p.r[20] = p.r[17].wrapping_add(0x00000004);
                cur_pc = 0x80145604;
            }
            0x80145604 => {
                cyc += 2;
                let b_taken = p.r[16] == 0u32;
                p.r[17] = 0x00000000;
                cur_pc = if b_taken { 0x80145660 } else { 0x8014560C };
            }
            0x8014560C => {
                cyc += 1;
                p.r[18] = p.r[20];
                cur_pc = 0x80145610;
            }
            0x80145610 => {
                cyc += 3;
                p.r[2] = if (p.r[17] as i32) < 11 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16] & 0x1;
                cur_pc = if b_taken { 0x80145660 } else { 0x8014561C };
            }
            0x8014561C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[19] << (p.r[17] & 31);
                cur_pc = if b_taken { 0x8014564C } else { 0x80145624 };
            }
            0x80145624 => {
                cyc += 8;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F81A];
                p.r[2] = !p.r[2];
                p.w16(p.r[3], p.r[2] as u16);
                p.r[2] = p.r32(p.r[18]);
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8014564C } else { 0x80145644 };
            }
            0x80145644 => {
                cyc += 2;
                let j_tgt = p.r[2];
                p.r[31] = 0x8014564C;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014564C => {
                cyc += 5;
                p.r[18] = p.r[18].wrapping_add(0x00000004);
                p.r[16] = p.r[16] >> 1;
                p.r[2] = p.r[16] & 0xFFFF;
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x80145610 } else { 0x80145660 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80145660 => {
                cyc += 12;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F81A];
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F403] & 0xFFFF;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F81B];
                p.r[4] = p.r16(p.r[4]) as u32;
                p.r[3] = p.r16(p.r[3]) as u32;
                p.r[2] = p.r[2] & p.r[4];
                p.r[16] = p.r[3] & p.r[2];
                let b_taken = p.r[16] != 0u32;
                cur_pc = if b_taken { 0x80145604 } else { 0x80145690 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80145690 => {
                cyc += 10;
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x5F81A];
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x5F81B];
                p.r[2] = p.r16(p.r[5]) as u32;
                p.r[3] = p.r16(p.r[6]) as u32;
                                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80145710 } else { 0x801456B8 };
            }
            0x801456B8 => {
                cyc += 9;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F81D];
                                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = if (p.r[2] as i32) < 2049 { 1 } else { 0 };
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F81D, p.r[3]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80145718 } else { 0x801456DC };
            }
            0x801456DC => {
                cyc += 6;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0D50;
                p.r[5] = p.r16(p.r[5]) as u32;
                p.r[6] = p.r16(p.r[6]) as u32;
                p.r[31] = 0x801456F4;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x801456F4 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F81A];
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F81D, 0u32);
                p.w16(p.r[2], 0u32 as u16);
                cur_pc = 0x80145718;
            }
            0x80145710 => {
                cyc += 2;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F81D, 0u32);
                cur_pc = 0x80145718;
            }
            0x80145718 => {
                cyc += 4;
                p.r[1] = 0x80180000;
                p.w16_ram(0x5F3F7, 16, 0u32 as u16);
                p.r[31] = 0x80145728;
                p.cycles = cyc; p.pc = 0x80145E50; return;
            }
            0x80145728 => {
                cyc += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014574C => {
                cyc += 17;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[5];
                p.r[5] = 0x80180000;
                p.r[5] = 0x8017CFE0;
                p.r[2] = p.r[17] << 2;
                p.r[4] = p.r[2].wrapping_add(p.r[5]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[20] = p.r32(p.r[4]);
                                let b_taken = p.r[18] == p.r[20];
                p.r[2] = p.r[20];
                if b_taken { p.cycles = cyc; p.pc = 0x8014587C; return; }
                cur_pc = 0x80145790;
            }
            0x80145790 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[5].wrapping_add(0xFFFFFFFC)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[20];
                if b_taken { p.cycles = cyc; p.pc = 0x8014587C; return; }
                cur_pc = 0x801457A0;
            }
            0x801457A0 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F81B];
                                p.r[3] = p.r16(p.r[2]) as u32;
                p.w16(p.r[2], 0u32 as u16);
                let b_taken = p.r[18] == 0u32;
                p.r[19] = p.r[3] & 0xFFFF;
                cur_pc = if b_taken { 0x801457DC } else { 0x801457BC };
            }
            0x801457BC => {
                cyc += 8;
                p.r[3] = 0x00000001;
                p.r[3] = p.r[3] << (p.r[17] & 31);
                p.w32(p.r[4], p.r[18]);
                p.r[2] = p.r16(p.r[5].wrapping_add(0x0000002C)) as u32;
                p.r[19] = p.r[19] | p.r[3];
                p.r[2] = p.r[2] | p.r[3];
                p.w16(p.r[5].wrapping_add(0x0000002C), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x80145804; return;
            }
            0x801457DC => {
                cyc += 10;
                p.r[2] = 0x00000001;
                p.r[2] = p.r[2] << (p.r[17] & 31);
                p.r[2] = !p.r[2];
                p.w32(p.r[4], 0u32);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F403] & 0xFFFF;
                p.r[19] = p.r[19] & p.r[2];
                p.r[3] = p.r[3] & p.r[2];
                p.r[1] = 0x80180000;
                p.w16_ram(0x5F403, 0, p.r[3] as u16);
                p.cycles = cyc; p.pc = 0x80145804; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80145804(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80145804 => {
                cyc += 2;
                let b_taken = p.r[17] != 0u32;
                p.r[2] = 0x00000004;
                cur_pc = if b_taken { 0x80145828 } else { 0x8014580C };
            }
            0x8014580C => {
                cyc += 3;
                p.r[16] = if p.r[18] < 0x00000001 { 1 } else { 0 };
                p.r[31] = 0x80145818;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80145EA0; return;
            }
            0x80145818 => {
                cyc += 3;
                p.r[4] = 0x00000003;
                p.r[31] = 0x80145824;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80145EB0; return;
            }
            0x80145824 => {
                cyc += 1;
                p.r[2] = 0x00000004;
                cur_pc = 0x80145828;
            }
            0x80145828 => {
                cyc += 2;
                let b_taken = p.r[17] != p.r[2];
                p.r[2] = 0x00000005;
                cur_pc = if b_taken { 0x80145840 } else { 0x80145830 };
            }
            0x80145830 => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[31] = 0x8014583C;
                p.r[5] = if p.r[18] < 0x00000001 { 1 } else { 0 };
                p.cycles = cyc; p.pc = 0x80145EB0; return;
            }
            0x8014583C => {
                cyc += 1;
                p.r[2] = 0x00000005;
                cur_pc = 0x80145840;
            }
            0x80145840 => {
                cyc += 2;
                let b_taken = p.r[17] != p.r[2];
                p.r[2] = 0x00000006;
                cur_pc = if b_taken { 0x80145858 } else { 0x80145848 };
            }
            0x80145848 => {
                cyc += 3;
                p.r[4] = 0x00000001;
                p.r[31] = 0x80145854;
                p.r[5] = if p.r[18] < 0x00000001 { 1 } else { 0 };
                p.cycles = cyc; p.pc = 0x80145EB0; return;
            }
            0x80145854 => {
                cyc += 1;
                p.r[2] = 0x00000006;
                cur_pc = 0x80145858;
            }
            0x80145858 => {
                cyc += 2;
                let b_taken = p.r[17] != p.r[2];
                p.r[4] = 0x00000002;
                cur_pc = if b_taken { 0x80145868 } else { 0x80145860 };
            }
            0x80145860 => {
                cyc += 2;
                p.r[31] = 0x80145868;
                p.r[5] = if p.r[18] < 0x00000001 { 1 } else { 0 };
                p.cycles = cyc; p.pc = 0x80145EB0; return;
            }
            0x80145868 => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F81B];
                                p.w16(p.r[2], p.r[19] as u16);
                p.r[2] = p.r[20];
                cur_pc = 0x8014587C;
            }
            0x8014587C => {
                cyc += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801458A0 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = 0x8017CFDC;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.ram[0x5F3F7] & 0xFFFF;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x8014593C } else { 0x801458C4 };
            }
            0x801458C4 => {
                cyc += 2;
                p.r[31] = 0x801458CC;
                p.cycles = cyc; p.pc = 0x80145E80; return;
            }
            0x801458CC => {
                cyc += 26;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F81B];
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F81C];
                p.r[3] = p.r16(p.r[2]) as u32;
                                p.r[1] = 0x80180000;
                p.w16_ram(0x5F403, 16, p.r[3] as u16);
                p.r[3] = p.r32(p.r[4]);
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F81A];
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F404, p.r[3]);
                p.w16(p.r[2], 0u32 as u16);
                p.r[2] = p.r16(p.r[2]) as u32;
                                p.w16(p.r[4], p.r[2] as u16);
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F81C];
                p.r[3] = 0x77770000;
                p.r[2] = p.r32(p.r[4]);
                p.r[3] = 0x77777777;
                p.r[2] = p.r[2] & p.r[3];
                p.w32(p.r[4], p.r[2]);
                p.r[31] = 0x80145934;
                p.cycles = cyc; p.pc = 0x80145E60; return;
            }
            0x80145934 => {
                cyc += 2;
                p.r[2] = p.r[16];
                p.w16(p.r[2], 0u32 as u16);
                cur_pc = 0x8014593C;
            }
            0x8014593C => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145950 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = 0x8017CFDC;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.ram[0x5F3F7] & 0xFFFF;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801459C0 } else { 0x80145974 };
            }
            0x80145974 => {
                cyc += 2;
                p.r[31] = 0x8014597C;
                p.r[4] = p.r[16].wrapping_add(0x00000038);
                p.cycles = cyc; p.pc = 0x80145E70; return;
            }
            0x8014597C => {
                cyc += 15;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F81B];
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F403] >> 16;
                p.r[2] = 0x00000001;
                p.w16(p.r[16], p.r[2] as u16);
                p.w16(p.r[4], p.r[3] as u16);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F81C];
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F404];
                                p.w32(p.r[3], p.r[2]);
                p.r[31] = 0x801459B8;
                p.cycles = cyc; p.pc = 0x80145E90; return;
            }
            0x801459B8 => {
                cyc += 2;
                p.r[2] = p.r[16];
                p.cycles = cyc; p.pc = 0x801459C4; return;
            }
            0x801459C0 => {
                cyc += 1;
                p.r[2] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801459C4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801459c4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801459C4 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801459D8 => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                let b_taken = p.r[5] == 0u32;
                p.r[2] = p.r[5].wrapping_add(0xFFFFFFFF);
                cur_pc = if b_taken { 0x801459F8 } else { 0x801459E4 };
            }
            0x801459E4 => {
                cyc += 1;
                p.r[3] = 0xFFFFFFFF;
                cur_pc = 0x801459E8;
            }
            0x801459E8 => {
                cyc += 4;
                p.w32(p.r[4], 0u32);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x801459E8 } else { 0x801459F8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801459F8 => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145A04 => {
                cyc += 3;
                p.r[10] = 0x000000A0;
                let j_tgt = p.r[10];
                p.r[9] = 0x00000013;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145A14 => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[4] = 0x80180000;
                p.r[4] = 0x8017E078;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F827];
                p.r[2] = 0x00000107;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[3], p.r[2]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F826, 0u32);
                p.r[31] = 0x80145A44;
                p.r[5] = 0x00000008;
                p.cycles = cyc; p.pc = 0x80145B14; return;
            }
            0x80145A44 => {
                cyc += 4;
                p.r[5] = 0x80140000;
                p.r[5] = 0x80145A6C;
                p.r[31] = 0x80145A54;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80145320; return;
            }
            0x80145A54 => {
                cyc += 6;
                p.r[2] = 0x80140000;
                p.r[2] = 0x80145AE8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145A6C => {
                cyc += 14;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F826];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = 0x8017E078;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F826, p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F826];
                cur_pc = 0x80145AA4;
            }
            0x80145AA4 => {
                cyc += 5;
                                p.r[2] = p.r32(p.r[16]);
                                let b_taken = p.r[2] == 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80145AC0 } else { 0x80145AB8 };
            }
            0x80145AB8 => {
                cyc += 2;
                let j_tgt = p.r[2];
                p.r[31] = 0x80145AC0;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145AC0 => {
                cyc += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80145AA4 } else { 0x80145AD0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80145AD0 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145AE8 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = 0x8017E078;
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4]);
                                let b_taken = p.r[5] == p.r[2];
                cur_pc = if b_taken { 0x80145B0C } else { 0x80145B08 };
            }
            0x80145B08 => {
                cyc += 1;
                p.w32(p.r[4], p.r[5]);
                cur_pc = 0x80145B0C;
            }
            0x80145B0C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145B14 => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                let b_taken = p.r[5] == 0u32;
                p.r[2] = p.r[5].wrapping_add(0xFFFFFFFF);
                cur_pc = if b_taken { 0x80145B34 } else { 0x80145B20 };
            }
            0x80145B20 => {
                cyc += 1;
                p.r[3] = 0xFFFFFFFF;
                cur_pc = 0x80145B24;
            }
            0x80145B24 => {
                cyc += 4;
                p.w32(p.r[4], 0u32);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80145B24 } else { 0x80145B34 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80145B34 => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145B40 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[4] = 0x80180000;
                p.r[4] = 0x8017E0A4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80145B58;
                p.r[5] = 0x00000008;
                p.cycles = cyc; p.pc = 0x80145DBC; return;
            }
            0x80145B58 => {
                cyc += 8;
                p.r[4] = 0x00000003;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F828];
                p.r[5] = 0x80140000;
                p.r[5] = 0x80145B90;
                p.w32(p.r[2], 0u32);
                p.r[31] = 0x80145B78;
                p.cycles = cyc; p.pc = 0x80145320; return;
            }
            0x80145B78 => {
                cyc += 6;
                p.r[2] = 0x80140000;
                p.r[2] = 0x80145D14;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80145b90(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80145B90 => {
                cyc += 16;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F828];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[2] = p.r32(p.r[2]);
                                p.r[2] = p.r[2] >> 24;
                p.r[17] = p.r[2] & 0x7F;
                let b_taken = p.r[17] == 0u32;
                cur_pc = if b_taken { 0x80145C6C } else { 0x80145BD0 };
            }
            0x80145BD0 => {
                cyc += 5;
                p.r[20] = 0x00000001;
                p.r[19] = 0x00FF0000;
                p.r[19] = 0x00FFFFFF;
                p.r[21] = 0x80180000;
                p.r[21] = 0x8017E0A4;
                cur_pc = 0x80145BE4;
            }
            0x80145BE4 => {
                cyc += 2;
                let b_taken = p.r[17] == 0u32;
                p.r[16] = 0x00000000;
                cur_pc = if b_taken { 0x80145C48 } else { 0x80145BEC };
            }
            0x80145BEC => {
                cyc += 1;
                p.r[18] = p.r[21];
                cur_pc = 0x80145BF0;
            }
            0x80145BF0 => {
                cyc += 3;
                p.r[2] = if (p.r[16] as i32) < 7 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17] & 0x1;
                cur_pc = if b_taken { 0x80145C48 } else { 0x80145BFC };
            }
            0x80145BFC => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16].wrapping_add(0x00000018);
                cur_pc = if b_taken { 0x80145C38 } else { 0x80145C04 };
            }
            0x80145C04 => {
                cyc += 11;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F828];
                p.r[2] = p.r[20] << (p.r[2] & 31);
                p.r[3] = p.r32(p.r[4]);
                p.r[2] = p.r[2] | p.r[19];
                p.r[2] = p.r[2] & p.r[3];
                p.w32(p.r[4], p.r[2]);
                p.r[2] = p.r32(p.r[18]);
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80145C38 } else { 0x80145C30 };
            }
            0x80145C30 => {
                cyc += 2;
                let j_tgt = p.r[2];
                p.r[31] = 0x80145C38;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145C38 => {
                cyc += 4;
                p.r[18] = p.r[18].wrapping_add(0x00000004);
                p.r[17] = p.r[17] >> 1;
                let b_taken = p.r[17] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x80145BF0 } else { 0x80145C48 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80145C48 => {
                cyc += 9;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F828];
                                p.r[2] = p.r32(p.r[2]);
                                p.r[2] = p.r[2] >> 24;
                p.r[17] = p.r[2] & 0x7F;
                let b_taken = p.r[17] != 0u32;
                cur_pc = if b_taken { 0x80145BE4 } else { 0x80145C6C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80145C6C => {
                cyc += 9;
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x5F828];
                                p.r[2] = p.r32(p.r[5]);
                p.r[3] = 0xFF000000;
                p.r[2] = p.r[2] & p.r[3];
                p.r[3] = 0x80000000;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x80145CA4 } else { 0x80145C90 };
            }
            0x80145C90 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[5]);
                                p.r[2] = p.r[2] & 0x8000;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80145CEC } else { 0x80145CA4 };
            }
            0x80145CA4 => {
                cyc += 5;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0D6C;
                p.r[5] = p.r32(p.r[5]);
                p.r[31] = 0x80145CB8;
                p.r[16] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x80145CB8 => {
                cyc += 10;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0D88;
                p.r[5] = p.r[16];
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F831];
                p.r[3] = p.r[16] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[6] = p.r32(p.r[3]);
                p.r[31] = 0x80145CE0;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x80145CE0 => {
                cyc += 3;
                p.r[2] = if (p.r[16] as i32) < 7 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80145CB8 } else { 0x80145CEC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80145CEC => {
                cyc += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145D14 => {
                cyc += 9;
                p.r[6] = p.r[4];
                p.r[3] = 0x80180000;
                p.r[3] = 0x8017E0A4;
                p.r[2] = p.r[6] << 2;
                p.r[3] = p.r[2].wrapping_add(p.r[3]);
                p.r[7] = p.r32(p.r[3]);
                p.r[4] = p.r[5];
                let b_taken = p.r[4] == p.r[7];
                cur_pc = if b_taken { 0x80145DB4 } else { 0x80145D38 };
            }
            0x80145D38 => {
                cyc += 2;
                let b_taken = p.r[4] == 0u32;
                p.r[2] = 0x00FF0000;
                cur_pc = if b_taken { 0x80145D7C } else { 0x80145D40 };
            }
            0x80145D40 => {
                cyc += 15;
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x5F828];
                p.r[2] = p.r[2] | 0xFFFF;
                p.w32(p.r[3], p.r[4]);
                p.r[4] = p.r32(p.r[5]);
                p.r[3] = p.r[6].wrapping_add(0x00000010);
                p.r[4] = p.r[4] & p.r[2];
                p.r[2] = 0x00000001;
                p.r[2] = p.r[2] << (p.r[3] & 31);
                p.r[3] = 0x00800000;
                p.r[2] = p.r[2] | p.r[3];
                p.r[4] = p.r[4] | p.r[2];
                p.w32(p.r[5], p.r[4]);
                cur_pc = 0x80145DB4;
            }
            0x80145D7C => {
                cyc += 14;
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x5F828];
                p.r[2] = p.r[2] | 0xFFFF;
                p.w32(p.r[3], 0u32);
                p.r[3] = p.r32(p.r[5]);
                p.r[4] = p.r[6].wrapping_add(0x00000010);
                p.r[3] = p.r[3] & p.r[2];
                p.r[2] = 0x00800000;
                p.r[3] = p.r[3] | p.r[2];
                p.r[2] = 0x00000001;
                p.r[2] = p.r[2] << (p.r[4] & 31);
                p.r[2] = !p.r[2];
                p.r[3] = p.r[3] & p.r[2];
                p.w32(p.r[5], p.r[3]);
                cur_pc = 0x80145DB4;
            }
            0x80145DB4 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[7];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145DBC => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                let b_taken = p.r[5] == 0u32;
                p.r[2] = p.r[5].wrapping_add(0xFFFFFFFF);
                if b_taken { p.cycles = cyc; p.pc = 0x80145DDC; return; }
                cur_pc = 0x80145DC8;
            }
            0x80145DC8 => {
                cyc += 1;
                p.r[3] = 0xFFFFFFFF;
                cur_pc = 0x80145DCC;
            }
            0x80145DCC => {
                cyc += 4;
                p.w32(p.r[4], 0u32);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                if !b_taken { p.cycles = cyc; p.pc = 0x80145DDC; return; }
                cur_pc = 0x80145DCC;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80145ddc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80145DDC => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145DE8 => {
                cyc += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F832];
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F832, p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145E00 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F832];
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145E10 => {
                cyc += 3;
                p.r[10] = 0x000000A0;
                let j_tgt = p.r[10];
                p.r[9] = 0x00000039;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145E20 => {
                cyc += 3;
                p.r[10] = 0x000000A0;
                let j_tgt = p.r[10];
                p.r[9] = 0x00000044;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145E30 => {
                cyc += 3;
                p.r[10] = 0x000000A0;
                let j_tgt = p.r[10];
                p.r[9] = 0x00000049;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145E40 => {
                cyc += 3;
                p.r[10] = 0x000000A0;
                let j_tgt = p.r[10];
                p.r[9] = 0x00000072;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145E50 => {
                cyc += 3;
                p.r[10] = 0x000000B0;
                let j_tgt = p.r[10];
                p.r[9] = 0x00000017;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145E60 => {
                cyc += 3;
                p.r[10] = 0x000000B0;
                let j_tgt = p.r[10];
                p.r[9] = 0x00000018;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145E70 => {
                cyc += 3;
                p.r[10] = 0x000000B0;
                let j_tgt = p.r[10];
                p.r[9] = 0x00000019;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145E80 => {
                cyc += 2;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.on_syscall(0x80145E84); return;
            }
            0x80145E88 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145E90 => {
                cyc += 2;
                p.r[4] = 0x00000002;
                p.cycles = cyc; p.on_syscall(0x80145E94); return;
            }
            0x80145E98 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145EA0 => {
                cyc += 3;
                p.r[10] = 0x000000B0;
                let j_tgt = p.r[10];
                p.r[9] = 0x0000005B;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145EB0 => {
                cyc += 3;
                p.r[10] = 0x000000C0;
                let j_tgt = p.r[10];
                p.r[9] = 0x0000000A;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145EC0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80145EC0); return;
            }
            0x80145EC4 => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                let b_taken = p.r[4] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                cur_pc = if b_taken { 0x80145ED8 } else { 0x80145ED0 };
            }
            0x80145ED0 => {
                cyc += 2;
                p.r[31] = 0x80145ED8;
                p.cycles = cyc; p.pc = 0x80145EE8; return;
            }
            0x80145ED8 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145EE8 => {
                cyc += 3;
                p.r[10] = 0x000000A0;
                let j_tgt = p.r[10];
                p.r[9] = 0x00000034;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145EF8 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.r[2] = p.r[4] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                if b_taken { p.cycles = cyc; p.pc = 0x80145F3C; return; }
                cur_pc = 0x80145F08;
            }
            0x80145F08 => {
                cyc += 3;
                p.r[3] = p.r[5] & 0xFF;
                let b_taken = p.r[3] != 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x80145F28; return; }
                cur_pc = 0x80145F14;
            }
            0x80145F14 => {
                cyc += 5;
                p.r[2] = 0x00000200;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r[6] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80145F28; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80145f28(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80145F28 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0x00000100;
                cur_pc = if b_taken { 0x80145F3C } else { 0x80145F30 };
            }
            0x80145F30 => {
                cyc += 3;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r[6] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                cur_pc = 0x80145F3C;
            }
            0x80145F3C => {
                cyc += 4;
                p.r[4] = p.r[4] & 0xFF;
                p.r[2] = 0x00000001;
                let b_taken = p.r[4] != p.r[2];
                p.r[5] = p.r[5] & 0xFF;
                cur_pc = if b_taken { 0x80145F74 } else { 0x80145F4C };
            }
            0x80145F4C => {
                cyc += 2;
                let b_taken = p.r[5] != 0u32;
                p.r[2] = 0x00002000;
                cur_pc = if b_taken { 0x80145F60 } else { 0x80145F54 };
            }
            0x80145F54 => {
                cyc += 3;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r[6] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[2]);
                cur_pc = 0x80145F60;
            }
            0x80145F60 => {
                cyc += 2;
                let b_taken = p.r[5] != p.r[4];
                p.r[2] = 0x00001000;
                cur_pc = if b_taken { 0x80145F74 } else { 0x80145F68 };
            }
            0x80145F68 => {
                cyc += 3;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r[6] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                cur_pc = 0x80145F74;
            }
            0x80145F74 => {
                cyc += 2;
                p.r[31] = 0x80145F7C;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x801482CC; return;
            }
            0x80145F7C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80145F8C => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.r[9] = p.r[4];
                p.r[7] = p.r[5];
                p.r[2] = p.r[9] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[8] = p.r[6];
                if b_taken { p.cycles = cyc; p.pc = 0x8014605C; return; }
                cur_pc = 0x80145FA8;
            }
            0x80145FA8 => {
                cyc += 7;
                p.r[2] = 0x000000C0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r[5] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 128 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[6] << 16;
                cur_pc = if b_taken { 0x80145FC8 } else { 0x80145FC4 };
            }
            0x80145FC4 => {
                cyc += 1;
                p.r[7] = 0x0000007F;
                cur_pc = 0x80145FC8;
            }
            0x80145FC8 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 128 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x0000007F;
                cur_pc = if b_taken { 0x80145FDC } else { 0x80145FD8 };
            }
            0x80145FD8 => {
                cyc += 1;
                p.r[8] = 0x0000007F;
                cur_pc = 0x80145FDC;
            }
            0x80145FDC => {
                cyc += 7;
                p.r[2] = p.r[7] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[5] = p.r[2] << 15;
                p.r[5] = p.r[5].wrapping_sub(p.r[2]);
                p.op_div(p.r[5], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x80145FFC } else { 0x80145FF8 };
            }
            0x80145FF8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80145FF8); return;
            }
            0x80145FFC => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.cycles = cyc; p.pc = if b_taken { 0x80146014 } else { 0x80146008 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

