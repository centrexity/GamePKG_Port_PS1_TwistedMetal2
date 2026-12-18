// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8014D280 {
        if v_pc >= 0x8014C028 && v_pc <= 0x8014C2EC { f_8014c028(p); return; }
        if v_pc >= 0x8014C2F8 && v_pc <= 0x8014C464 { f_8014c2f8(p); return; }
        if v_pc >= 0x8014C524 && v_pc <= 0x8014C770 { f_8014c524(p); return; }
        if v_pc >= 0x8014C77C && v_pc <= 0x8014C77C { f_8014c77c(p); return; }
        if v_pc >= 0x8014C83C && v_pc <= 0x8014CB50 { f_8014c83c(p); return; }
        if v_pc >= 0x8014CB58 && v_pc <= 0x8014CD88 { f_8014cb58(p); return; }
        if v_pc >= 0x8014CD8C && v_pc <= 0x8014CF9C { f_8014cd8c(p); return; }
        if v_pc >= 0x8014CFA4 && v_pc <= 0x8014D270 { f_8014cfa4(p); return; }
    } else {
        if v_pc >= 0x8014D280 && v_pc <= 0x8014D548 { f_8014d280(p); return; }
        if v_pc >= 0x8014D550 && v_pc <= 0x8014D768 { f_8014d550(p); return; }
        if v_pc >= 0x8014D770 && v_pc <= 0x8014D894 { f_8014d770(p); return; }
        if v_pc >= 0x8014D8A4 && v_pc <= 0x8014D9F4 { f_8014d8a4(p); return; }
        if v_pc >= 0x8014DA04 && v_pc <= 0x8014DB60 { f_8014da04(p); return; }
        if v_pc >= 0x8014DB74 && v_pc <= 0x8014DD20 { f_8014db74(p); return; }
        if v_pc >= 0x8014DD30 && v_pc <= 0x8014DF0C { f_8014dd30(p); return; }
        if v_pc >= 0x8014DF44 && v_pc <= 0x8014DFE0 { f_8014df44(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_8014c028(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014C028 => {
                cyc += 2;
                cur_pc = 0x8014C154;
            }
            0x8014C030 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000010));
                                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x8014C154 } else { 0x8014C044 };
            }
            0x8014C044 => {
                cyc += 2;
                p.r[18] = 0x00000000;
                p.r[16] = p.r[17];
                cur_pc = 0x8014C04C;
            }
            0x8014C04C => {
                cyc += 48;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000044));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000044), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000048));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000018));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000004C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x0000004C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000044));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000EC));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000074), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000048));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000F0));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000078), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000004C));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000F4));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x0000007C), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000000B8)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x000000B0)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[17].wrapping_add(0x000000B8), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000000BA)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x000000B2)) as u32;
                p.r[4] = p.r[17].wrapping_add(0x000000B8);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[17].wrapping_add(0x000000BA), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000000BC)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x000000B4)) as u32;
                p.r[5] = p.r[17].wrapping_add(0x000000C8);
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                cur_pc = 0x8014C10C;
            }
            0x8014C10C => {
                cyc += 5;
                p.r[16] = p.r[16].wrapping_add(0x0000000C);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[17].wrapping_add(0x000000BC), p.r[2] as u16);
                p.r[31] = 0x8014C120;
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x8014C120 => {
                cyc += 3;
                p.r[2] = if (p.r[18] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8014C04C } else { 0x8014C12C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014C12C => {
                cyc += 8;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003E7C));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8014C154 } else { 0x8014C14C };
            }
            0x8014C14C => {
                cyc += 2;
                p.w32(p.r[17], 0u32);
                p.w32(p.r[17].wrapping_add(0x00000004), 0u32);
                cur_pc = 0x8014C154;
            }
            0x8014C154 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[17].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000008));
                cur_pc = 0x8014C168;
            }
            0x8014C168 => {
                cyc += 4;
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.r[2] = if (p.r[20] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[19] = p.r[19].wrapping_add(0x00000228);
                if b_taken { p.cycles = cyc; p.pc = 0x8014BF60; return; }
                cur_pc = 0x8014C178;
            }
            0x8014C178 => {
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
            0x8014C19C => {
                cyc += 26;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFE60);
                p.w32(p.r[29].wrapping_add(0x0000019C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000198), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000194), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000190), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000018C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000188), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000184), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000180), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000017C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000178), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x000000E8), p.r[4]);
                p.w32(p.r[29].wrapping_add(0x000000F0), p.r[5]);
                p.r[11] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[12] = p.r32(p.r[29].wrapping_add(0x000000E8));
                p.r[2] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x000000DC), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000100), p.r[11]);
                p.r[5] = p.r8(p.r[12].wrapping_add(0x00000027)) as u32;
                p.r[6] = p.r8(p.r[12].wrapping_add(0x00000026)) as u32;
                p.r[7] = p.r16(p.r[12].wrapping_add(0x00000024)) as u32;
                p.r[4] = 0x1F800000;
                p.r[4] = 0x1F800060;
                p.r[16] = p.r[12].wrapping_add(0x0000001C);
                p.r[31] = 0x8014C204;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x8014215C; return;
            }
            0x8014C204 => {
                cyc += 9;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x000000E8));
                                p.r[5] = p.r8(p.r[11].wrapping_add(0x00000027)) as u32;
                p.r[7] = p.r16(p.r[11].wrapping_add(0x00000024)) as u32;
                p.r[4] = 0x1F800000;
                p.r[4] = 0x1F80006C;
                p.r[6] = 0x00000001;
                p.r[31] = 0x8014C228;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x8014215C; return;
            }
            0x8014C228 => {
                cyc += 4;
                p.r[1] = 0x1F800000;
                p.w32(0x1F800088, 0u32);
                p.r[31] = 0x8014C238;
                p.cycles = cyc; p.pc = 0x801495F8; return;
            }
            0x8014C238 => {
                cyc += 6;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x000000F0));
                p.r[17] = p.r[29].wrapping_add(0x00000058);
                p.r[5] = p.r[17];
                p.w32(p.r[29].wrapping_add(0x00000138), p.r[2]);
                p.r[31] = 0x8014C250;
                p.r[4] = p.r[12].wrapping_add(0x000000C8);
                p.cycles = cyc; p.pc = 0x80140984; return;
            }
            0x8014C250 => {
                cyc += 3;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000138));
                p.r[31] = 0x8014C25C;
                p.r[4] = p.r[11].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x80140410; return;
            }
            0x8014C25C => {
                cyc += 4;
                p.r[4] = p.r[17];
                p.r[16] = p.r[29].wrapping_add(0x00000078);
                p.r[31] = 0x8014C26C;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80149970; return;
            }
            0x8014C26C => {
                cyc += 2;
                p.r[31] = 0x8014C274;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80140410; return;
            }
            0x8014C274 => {
                cyc += 5;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000138));
                                p.r[4] = p.r32(p.r[12].wrapping_add(0x00000004));
                p.r[31] = 0x8014C288;
                p.r[4] = p.r[4].wrapping_add(0x0000002C);
                p.cycles = cyc; p.pc = 0x80140440; return;
            }
            0x8014C288 => {
                cyc += 5;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000138));
                                p.r[4] = p.r32(p.r[11].wrapping_add(0x00000004));
                p.r[31] = 0x8014C29C;
                p.r[4] = p.r[4].wrapping_add(0x0000000C);
                p.cycles = cyc; p.pc = 0x80140470; return;
            }
            0x8014C29C => {
                cyc += 9;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000138));
                                p.r[2] = p.r32(p.r[12].wrapping_add(0x00000004));
                                p.r[4] = p.r32(p.r[2]);
                p.r[5] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[6] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[31] = 0x8014C2C0;
                p.w32(p.r[29].wrapping_add(0x00000110), 0u32);
                p.cycles = cyc; p.pc = 0x8014A1A8; return;
            }
            0x8014C2C0 => {
                cyc += 5;
                p.r[4] = p.r[17];
                p.w32(p.r[29].wrapping_add(0x0000006C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000070), 0u32);
                p.r[31] = 0x8014C2D4;
                p.w32(p.r[29].wrapping_add(0x00000074), 0u32);
                p.cycles = cyc; p.pc = 0x801404A0; return;
            }
            0x8014C2D4 => {
                cyc += 6;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x000000F0));
                                p.r[2] = p.r32(p.r[11].wrapping_add(0x00000004));
                p.w32(p.r[29].wrapping_add(0x00000130), 0u32);
                let b_taken = (p.r[2] as i32) <= 0;
                p.w32(p.r[29].wrapping_add(0x00000120), 0u32);
                if b_taken { p.cycles = cyc; p.pc = 0x8014D324; return; }
                cur_pc = 0x8014C2EC;
            }
            0x8014C2EC => {
                cyc += 3;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x000000F0));
                p.r[10] = p.r[29].wrapping_add(0x00000098);
                p.w32(p.r[29].wrapping_add(0x00000160), p.r[12]);
                p.cycles = cyc; p.pc = 0x8014C2F8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014c2f8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014C2F8 => {
                cyc += 19;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000160));
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000138));
                p.r[2] = p.r32(p.r[11].wrapping_add(0x000000EC));
                p.r[3] = p.r32(p.r[12].wrapping_add(0x00000014));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[11].wrapping_add(0x000000F0));
                p.r[3] = p.r32(p.r[12].wrapping_add(0x00000018));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[2]);
                p.r[2] = p.r32(p.r[11].wrapping_add(0x000000F4));
                p.r[3] = p.r32(p.r[12].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x000000F0));
                p.r[18] = 0x00000000;
                p.r[17] = p.r[10];
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                cur_pc = 0x8014C344;
            }
            0x8014C344 => {
                cyc += 21;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000044));
                p.r[11] = p.r32(p.r[29].wrapping_add(0x000000F0));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000048));
                p.r[5] = p.r[29].wrapping_add(0x00000048);
                p.r[6] = p.r[17];
                p.r[17] = p.r[17].wrapping_add(0x0000000C);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000004C));
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[4] = p.r[11].wrapping_add(0x000000C8);
                p.r[16] = p.r[16].wrapping_add(0x0000000C);
                p.w32(p.r[29].wrapping_add(0x00000170), p.r[10]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[31] = 0x8014C398;
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                p.cycles = cyc; p.pc = 0x80153FE4; return;
            }
            0x8014C398 => {
                cyc += 4;
                p.r[2] = if (p.r[18] as i32) < 4 { 1 } else { 0 };
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000170));
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8014C344 } else { 0x8014C3A8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014C3A8 => {
                cyc += 17;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000160));
                                p.r[12] = p.r32(p.r[12].wrapping_add(0x000000E8));
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000160));
                p.w32(p.r[29].wrapping_add(0x00000128), p.r[12]);
                p.r[11] = p.r32(p.r[11].wrapping_add(0x000000F8));
                                p.w32(p.r[29].wrapping_add(0x00000140), p.r[11]);
                p.r[9] = p.r32(p.r[12].wrapping_add(0x00000004));
                p.r[12] = p.r32(p.r[12].wrapping_add(0x00000008));
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000128));
                p.w32(p.r[29].wrapping_add(0x000000F8), p.r[12]);
                p.r[19] = p.r32(p.r[11].wrapping_add(0x0000000C));
                p.r[2] = p.r32(p.r[11].wrapping_add(0x00000010));
                                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000118), 0u32);
                if b_taken { p.cycles = cyc; p.pc = 0x8014D2FC; return; }
                cur_pc = 0x8014C3EC;
            }
            0x8014C3EC => {
                cyc += 7;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x000000E8));
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000100));
                p.r[2] = p.r32(p.r[12].wrapping_add(0x0000000C));
                                p.r[2] = if p.r[2] < p.r[11] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8014D32C; return; }
                cur_pc = 0x8014C408;
            }
            0x8014C408 => {
                cyc += 14;
                p.r[3] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x000000F0));
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000160));
                p.r[3] = p.r[3] >> 5;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[12].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000004C));
                p.r[3] = p.r32(p.r[11].wrapping_add(0x000000F4));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) < 0;
                if b_taken { p.cycles = cyc; p.pc = 0x8014D2D4; return; }
                cur_pc = 0x8014C440;
            }
            0x8014C440 => {
                cyc += 9;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000000E)) as u32;
                p.r[3] = p.r8(p.r[19].wrapping_add(0x0000000E)) as u32;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000100));
                p.r[5] = p.r[3] & 0x7;
                p.r[2] = p.r[2] >> 6;
                p.w32(p.r[29].wrapping_add(0x00000108), p.r[2]);
                p.r[2] = 0x00000003;
                let b_taken = p.r[5] != p.r[2];
                p.r[17] = p.r[12].wrapping_add(0x00000008);
                if b_taken { p.cycles = cyc; p.pc = 0x8014C770; return; }
                cur_pc = 0x8014C464;
            }
            0x8014C464 => {
                cyc += 48;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2]);
                p.r[2] = p.r16(p.r[3]) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x00000028), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x0000002C), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.cycles = cyc; p.pc = 0x8014C524; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014c524(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014C524 => {
                cyc += 104;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2]);
                p.r[2] = p.r16(p.r[3]) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x00000030), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x00000032), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x00000034), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2]);
                p.r[2] = p.r16(p.r[3]) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x00000038), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x0000003A), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000008)) as u32;
                p.r[6] = p.r[29].wrapping_add(0x00000038);
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000108));
                p.r[5] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[5] = p.r[5] >> 5;
                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[8] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000004)) as u32;
                p.r[7] = p.r[17];
                p.r[4] = p.r[29].wrapping_add(0x00000028);
                p.r[5] = p.r[29].wrapping_add(0x00000030);
                p.w32(p.r[29].wrapping_add(0x0000016C), p.r[9]);
                p.w32(p.r[29].wrapping_add(0x00000170), p.r[10]);
                p.r[2] = p.r[2].wrapping_add(p.r[8]);
                p.w16(p.r[29].wrapping_add(0x0000003C), p.r[2] as u16);
                p.r[2] = p.r[11] << 2;
                p.r[2] = p.r[7].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r[11] << 3;
                p.r[2] = p.r[7].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r[29].wrapping_add(0x000000C8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r[29].wrapping_add(0x000000CC);
                p.r[31] = 0x8014C6C4;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.cycles = cyc; p.pc = 0x801404F0; return;
            }
            0x8014C6C4 => {
                cyc += 4;
                p.r[4] = p.r[29].wrapping_add(0x000000D0);
                p.r[5] = p.r[29].wrapping_add(0x000000D4);
                p.r[31] = 0x8014C6D4;
                p.r[6] = p.r[29].wrapping_add(0x000000D8);
                p.cycles = cyc; p.pc = 0x8014D600; return;
            }
            0x8014C6D4 => {
                cyc += 7;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000000D0));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x000000D4));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x0000016C));
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000170));
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8014C70C } else { 0x8014C6F0 };
            }
            0x8014C6F0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000000D8));
                                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8014C728 } else { 0x8014C704 };
            }
            0x8014C704 => {
                cyc += 2;
                cur_pc = 0x8014C748;
            }
            0x8014C70C => {
                cyc += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000000D8));
                                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8014C748 } else { 0x8014C720 };
            }
            0x8014C720 => {
                cyc += 2;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000000D0));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x000000D4));
                cur_pc = 0x8014C728;
            }
            0x8014C728 => {
                cyc += 4;
                                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8014C740 } else { 0x8014C738 };
            }
            0x8014C738 => {
                cyc += 2;
                p.w32(p.r[29].wrapping_add(0x000000DC), p.r[4]);
                cur_pc = 0x8014C754;
            }
            0x8014C740 => {
                cyc += 2;
                p.w32(p.r[29].wrapping_add(0x000000DC), p.r[3]);
                cur_pc = 0x8014C754;
            }
            0x8014C748 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000000D8));
                                p.w32(p.r[29].wrapping_add(0x000000DC), p.r[2]);
                cur_pc = 0x8014C754;
            }
            0x8014C754 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000000DC));
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000140));
                p.r[4] = p.r[29].wrapping_add(0x000000DC);
                p.w32(p.r[29].wrapping_add(0x0000016C), p.r[9]);
                p.w32(p.r[29].wrapping_add(0x00000170), p.r[10]);
                p.r[2] = ((p.r[2] as i32) >> (p.r[12] & 31)) as u32;
                p.cycles = cyc; p.pc = 0x8014CBFC; return;
            }
            0x8014C770 => {
                cyc += 3;
                p.r[2] = 0x00000004;
                let b_taken = p.r[5] != p.r[2];
                p.r[2] = if (p.r[5] as i32) < 2 { 1 } else { 0 };
                p.cycles = cyc; p.pc = if b_taken { 0x8014CC14 } else { 0x8014C77C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014c77c(p: &mut Psx) {
    match p.pc {
            0x8014C77C => {
                p.cycles += 48;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2]);
                p.r[2] = p.r16(p.r[3]) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x00000028), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x0000002C), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.pc = 0x8014C83C; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_8014c83c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014C83C => {
                cyc += 155;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2]);
                p.r[2] = p.r16(p.r[3]) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x00000030), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x00000032), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x00000034), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2]);
                p.r[2] = p.r16(p.r[3]) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x00000038), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x0000003A), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x0000003C), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2]);
                p.r[2] = p.r16(p.r[3]) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x00000040), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x00000042), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                p.r[6] = p.r[29].wrapping_add(0x00000038);
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000108));
                p.r[5] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[5] = p.r[5] >> 5;
                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[8] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000004)) as u32;
                p.r[7] = p.r[29].wrapping_add(0x00000040);
                p.r[4] = p.r[29].wrapping_add(0x00000028);
                p.r[5] = p.r[29].wrapping_add(0x00000030);
                p.w32(p.r[29].wrapping_add(0x0000016C), p.r[9]);
                p.r[2] = p.r[2].wrapping_add(p.r[8]);
                p.w16(p.r[29].wrapping_add(0x00000044), p.r[2] as u16);
                p.r[2] = p.r[11] << 2;
                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r[11] << 3;
                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r[11] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[11]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r[29].wrapping_add(0x000000C8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r[29].wrapping_add(0x000000CC);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.r[31] = 0x8014CAA8;
                p.w32(p.r[29].wrapping_add(0x00000170), p.r[10]);
                p.cycles = cyc; p.pc = 0x8014D680; return;
            }
            0x8014CAA8 => {
                cyc += 5;
                p.r[4] = p.r[29].wrapping_add(0x000000D0);
                p.r[5] = p.r[29].wrapping_add(0x000000D4);
                p.r[6] = p.r[29].wrapping_add(0x000000D8);
                p.r[31] = 0x8014CABC;
                p.r[7] = p.r[29].wrapping_add(0x000000E0);
                p.cycles = cyc; p.pc = 0x8014D614; return;
            }
            0x8014CABC => {
                cyc += 7;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000000D0));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x000000D4));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x0000016C));
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000170));
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8014CAF4 } else { 0x8014CAD8 };
            }
            0x8014CAD8 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000000D8));
                                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                cur_pc = if b_taken { 0x8014CB18 } else { 0x8014CAEC };
            }
            0x8014CAEC => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8014CB58; return;
            }
            0x8014CAF4 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000000D8));
                                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8014CB58; return; }
                cur_pc = 0x8014CB08;
            }
            0x8014CB08 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000000D0));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x000000D4));
                                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                cur_pc = 0x8014CB18;
            }
            0x8014CB18 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8014CB3C } else { 0x8014CB20 };
            }
            0x8014CB20 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000000E0));
                                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8014CB70; return; }
                cur_pc = 0x8014CB34;
            }
            0x8014CB34 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8014CBE4; return;
            }
            0x8014CB3C => {
                cyc += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000000E0));
                                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8014CB70; return; }
                cur_pc = 0x8014CB50;
            }
            0x8014CB50 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8014CBE4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014cb58(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014CB58 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000000D8));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x000000E0));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8014CBE8 } else { 0x8014CB70 };
            }
            0x8014CB70 => {
                cyc += 6;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000000D0));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x000000D4));
                                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8014CBA4 } else { 0x8014CB88 };
            }
            0x8014CB88 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000000D8));
                                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8014CBB8 } else { 0x8014CB9C };
            }
            0x8014CB9C => {
                cyc += 2;
                cur_pc = 0x8014CBD8;
            }
            0x8014CBA4 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000000D8));
                                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8014CBD8 } else { 0x8014CBB8 };
            }
            0x8014CBB8 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000000D4));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000000D0));
                p.r[3] = p.r[2];
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8014CBE8 } else { 0x8014CBD0 };
            }
            0x8014CBD0 => {
                cyc += 2;
                p.r[3] = p.r[4];
                cur_pc = 0x8014CBE8;
            }
            0x8014CBD8 => {
                cyc += 3;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x000000D8));
                cur_pc = 0x8014CBE8;
            }
            0x8014CBE4 => {
                cyc += 1;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x000000E0));
                cur_pc = 0x8014CBE8;
            }
            0x8014CBE8 => {
                cyc += 5;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000140));
                p.r[4] = p.r[29].wrapping_add(0x000000DC);
                p.w32(p.r[29].wrapping_add(0x0000016C), p.r[9]);
                p.w32(p.r[29].wrapping_add(0x00000170), p.r[10]);
                p.r[2] = ((p.r[3] as i32) >> (p.r[12] & 31)) as u32;
                cur_pc = 0x8014CBFC;
            }
            0x8014CBFC => {
                cyc += 2;
                p.r[31] = 0x8014CC04;
                p.w32(p.r[29].wrapping_add(0x000000DC), p.r[2]);
                p.cycles = cyc; p.pc = 0x8014D368; return;
            }
            0x8014CC04 => {
                cyc += 4;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x0000016C));
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000170));
                p.cycles = cyc; p.pc = 0x8014CEBC; return;
            }
            0x8014CC14 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8014CEBC; return; }
                cur_pc = 0x8014CC1C;
            }
            0x8014CC1C => {
                cyc += 48;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2]);
                p.r[2] = p.r16(p.r[3]) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x00000028), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000004)) as u32;
                p.r[6] = p.r[29].wrapping_add(0x000000C8);
                p.r[5] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[5] = p.r[5] >> 5;
                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[8] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000004)) as u32;
                p.r[7] = p.r[29].wrapping_add(0x000000CC);
                p.r[4] = p.r[29].wrapping_add(0x00000028);
                p.r[5] = p.r[29].wrapping_add(0x000000E4);
                p.w32(p.r[29].wrapping_add(0x0000016C), p.r[9]);
                p.w32(p.r[29].wrapping_add(0x00000170), p.r[10]);
                cur_pc = 0x8014CCDC;
            }
            0x8014CCDC => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_add(p.r[8]);
                p.r[31] = 0x8014CCE8;
                p.w16(p.r[29].wrapping_add(0x0000002C), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x801404C4; return;
            }
            0x8014CCE8 => {
                cyc += 5;
                p.r[4] = p.r[29].wrapping_add(0x000000D0);
                p.r[5] = p.r[29].wrapping_add(0x000000D4);
                p.r[6] = p.r[29].wrapping_add(0x000000D8);
                p.r[31] = 0x8014CCFC;
                p.r[7] = p.r[29].wrapping_add(0x000000E0);
                p.cycles = cyc; p.pc = 0x8014D614; return;
            }
            0x8014CCFC => {
                cyc += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000000E0));
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000140));
                p.r[4] = p.r[29].wrapping_add(0x000000DC);
                p.r[2] = ((p.r[2] as i32) >> (p.r[11] & 31)) as u32;
                p.r[31] = 0x8014CD14;
                p.w32(p.r[29].wrapping_add(0x000000DC), p.r[2]);
                p.cycles = cyc; p.pc = 0x8014D368; return;
            }
            0x8014CD14 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000000DC));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x0000016C));
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000170));
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[2] < 0x00000FFF { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8014D2D4; return; }
                cur_pc = 0x8014CD30;
            }
            0x8014CD30 => {
                cyc += 4;
                p.r[4] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x0000016C), p.r[9]);
                p.r[31] = 0x8014CD40;
                p.w32(p.r[29].wrapping_add(0x00000170), p.r[10]);
                p.cycles = cyc; p.pc = 0x801555C4; return;
            }
            0x8014CD40 => {
                cyc += 12;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000000E0));
                p.r[3] = p.lo;
                                                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8014CD74 } else { 0x8014CD70 };
            }
            0x8014CD70 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8014CD70); return;
            }
            0x8014CD74 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8014CD8C; return; }
                cur_pc = 0x8014CD80;
            }
            0x8014CD80 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                if b_taken { p.cycles = cyc; p.pc = 0x8014CD8C; return; }
                cur_pc = 0x8014CD88;
            }
            0x8014CD88 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8014CD88); return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014cd8c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014CD8C => {
                cyc += 3;
                p.r[16] = p.lo;
                p.r[31] = 0x8014CD98;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801555C4; return;
            }
            0x8014CD98 => {
                cyc += 12;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000008)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000000E0));
                p.r[3] = p.lo;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x0000016C));
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000170));
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8014CDCC } else { 0x8014CDC8 };
            }
            0x8014CDC8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8014CDC8); return;
            }
            0x8014CDCC => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x8014CDE4 } else { 0x8014CDD8 };
            }
            0x8014CDD8 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x8014CDE4 } else { 0x8014CDE0 };
            }
            0x8014CDE0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8014CDE0); return;
            }
            0x8014CDE4 => {
                cyc += 3;
                p.r[4] = p.lo;
                let b_taken = (p.r[16] as i32) > 0;
                cur_pc = if b_taken { 0x8014CDF4 } else { 0x8014CDF0 };
            }
            0x8014CDF0 => {
                cyc += 1;
                p.r[16] = 0x00000001;
                cur_pc = 0x8014CDF4;
            }
            0x8014CDF4 => {
                cyc += 2;
                let b_taken = (p.r[4] as i32) > 0;
                p.r[2] = if (p.r[16] as i32) < 501 { 1 } else { 0 };
                cur_pc = if b_taken { 0x8014CE00 } else { 0x8014CDFC };
            }
            0x8014CDFC => {
                cyc += 1;
                p.r[4] = 0x00000001;
                cur_pc = 0x8014CE00;
            }
            0x8014CE00 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[4] as i32) < 501 { 1 } else { 0 };
                cur_pc = if b_taken { 0x8014CE0C } else { 0x8014CE08 };
            }
            0x8014CE08 => {
                cyc += 1;
                p.r[16] = 0x000001F4;
                cur_pc = 0x8014CE0C;
            }
            0x8014CE0C => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8014CE18 } else { 0x8014CE14 };
            }
            0x8014CE14 => {
                cyc += 1;
                p.r[4] = 0x000001F4;
                cur_pc = 0x8014CE18;
            }
            0x8014CE18 => {
                cyc += 41;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000000E4));
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000100));
                                p.w32(p.r[11].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r16(p.r[11].wrapping_add(0x00000008)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.w16(p.r[11].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = p.r16(p.r[11].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w16(p.r[11].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000108));
                p.r[2] = p.r16(p.r[11].wrapping_add(0x00000008)) as u32;
                p.r[16] = p.r[16] << 1;
                p.r[3] = p.r[12] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w16(p.r[3], p.r[2] as u16);
                p.r[2] = p.r16(p.r[11].wrapping_add(0x0000000A)) as u32;
                                p.w16(p.r[3].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[2] = p.r16(p.r[11].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r[12] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.w16(p.r[3], p.r[2] as u16);
                p.r[2] = p.r16(p.r[11].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[3].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[3] = p.r[12] << 1;
                p.r[2] = p.r16(p.r[11].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[12]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w16(p.r[3], p.r[2] as u16);
                p.r[2] = p.r16(p.r[11].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[3].wrapping_add(0x00000002), p.r[2] as u16);
                cur_pc = 0x8014CEBC;
            }
            0x8014CEBC => {
                cyc += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000000DC));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[2] < 0x00000FFF { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8014D2D4; return; }
                cur_pc = 0x8014CED4;
            }
            0x8014CED4 => {
                cyc += 10;
                p.r[3] = p.r8(p.r[19].wrapping_add(0x00000001)) as u32;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000100));
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000000E)) as u32;
                p.r[7] = p.r[19].wrapping_add(0x00000010);
                p.r[21] = p.r[7];
                p.r[5] = p.r[3] & 0xFF;
                p.r[2] = p.r[2] >> 3;
                p.r[3] = p.r[2] & 0x7;
                let b_taken = p.r[3] == 0u32;
                p.r[16] = p.r[11].wrapping_add(0x00000004);
                if b_taken { p.cycles = cyc; p.pc = 0x8014CFA4; return; }
                cur_pc = 0x8014CEFC;
            }
            0x8014CEFC => {
                cyc += 12;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000000F)) as u32;
                p.r[18] = p.r[3];
                p.r[2] = p.r[2] & 0xF;
                p.r[2] = p.r[2] << 2;
                p.r[20] = p.r[7].wrapping_add(p.r[2]);
                p.r[2] = p.r[18] ^ 0x1;
                p.r[4] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.r[2] = p.r[5] ^ 0x1;
                p.r[3] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.r[2] = if (p.r[18] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8014CF30 } else { 0x8014CF2C };
            }
            0x8014CF2C => {
                cyc += 1;
                p.r[18] = p.r[5];
                cur_pc = 0x8014CF30;
            }
            0x8014CF30 => {
                cyc += 2;
                let b_taken = p.r[18] == 0u32;
                p.r[17] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8014CFF8; return; }
                cur_pc = 0x8014CF38;
            }
            0x8014CF38 => {
                cyc += 5;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000108));
                p.r[30] = p.r[4] << 1;
                p.r[23] = p.r[3] << 2;
                p.r[22] = p.r[12] << 2;
                p.r[5] = p.r[21];
                cur_pc = 0x8014CF4C;
            }
            0x8014CF4C => {
                cyc += 14;
                p.r[6] = p.r[16];
                p.r[4] = p.r16(p.r[20]) as u32;
                p.r[20] = p.r[20].wrapping_add(p.r[30]);
                p.r[11] = p.r32(p.r[29].wrapping_add(0x000000F8));
                p.r[21] = p.r[21].wrapping_add(p.r[23]);
                p.r[16] = p.r[16].wrapping_add(p.r[22]);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000168), p.r[7]);
                p.w32(p.r[29].wrapping_add(0x0000016C), p.r[9]);
                p.w32(p.r[29].wrapping_add(0x00000170), p.r[10]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 13) as u32;
                p.r[31] = 0x8014CF84;
                p.r[4] = p.r[11].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = 0x80140670; return;
            }
            0x8014CF84 => {
                cyc += 6;
                p.r[2] = if (p.r[17] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000168));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x0000016C));
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000170));
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[21];
                cur_pc = if b_taken { 0x8014CF4C } else { 0x8014CF9C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014CF9C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8014CFF8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014cfa4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014CFA4 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000010));
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000100));
                                p.w32(p.r[12].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = if (p.r[5] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8014CFF8 } else { 0x8014CFC0 };
            }
            0x8014CFC0 => {
                cyc += 11;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000108));
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000014));
                p.r[3] = p.r[11] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[3]);
                p.w32(p.r[16], p.r[2]);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000018));
                p.r[16] = p.r[16].wrapping_add(p.r[3]);
                p.w32(p.r[16], p.r[2]);
                p.r[2] = 0x00000004;
                let b_taken = p.r[5] != p.r[2];
                cur_pc = if b_taken { 0x8014CFF8 } else { 0x8014CFEC };
            }
            0x8014CFEC => {
                cyc += 3;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x0000001C));
                p.r[16] = p.r[16].wrapping_add(p.r[3]);
                p.w32(p.r[16], p.r[2]);
                cur_pc = 0x8014CFF8;
            }
            0x8014CFF8 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[19]) as u32;
                                p.r[5] = p.r[2] & 0x7F;
                let b_taken = p.r[5] == 0u32;
                cur_pc = if b_taken { 0x8014D09C } else { 0x8014D00C };
            }
            0x8014D00C => {
                cyc += 28;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000000F)) as u32;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000100));
                p.r[2] = p.r[2] >> 2;
                p.r[2] = p.r[2] & 0x1C;
                p.r[7] = p.r[7].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000130), p.r[7]);
                p.r[2] = p.r32(p.r[7]);
                p.r[4] = p.r[12].wrapping_add(0x0000000C);
                p.r[11] = p.r[7];
                p.r[11] = p.r[11].wrapping_add(0x00000004);
                p.w32(p.r[12].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = p.r16(p.r[11].wrapping_add(0x00000002)) as u32;
                p.r[3] = p.r32(p.r[11]);
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000108));
                p.r[11] = p.r[11].wrapping_add(0x00000004);
                p.w32(p.r[29].wrapping_add(0x00000130), p.r[11]);
                p.r[6] = p.r[12] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[6]);
                p.w32(p.r[4], p.r[3]);
                p.r[3] = p.r32(p.r[11]);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[4].wrapping_add(p.r[6]);
                p.w32(p.r[29].wrapping_add(0x00000110), p.r[2]);
                p.r[2] = 0x00000004;
                p.w32(p.r[4], p.r[3]);
                let b_taken = p.r[5] != p.r[2];
                p.r[11] = p.r[11].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8014D08C } else { 0x8014D07C };
            }
            0x8014D07C => {
                cyc += 4;
                p.w32(p.r[29].wrapping_add(0x00000130), p.r[11]);
                p.r[2] = p.r32(p.r[11]);
                p.r[4] = p.r[4].wrapping_add(p.r[6]);
                p.w32(p.r[4], p.r[2]);
                cur_pc = 0x8014D08C;
            }
            0x8014D08C => {
                cyc += 4;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000130));
                                p.r[11] = p.r[11].wrapping_add(0x00000004);
                p.w32(p.r[29].wrapping_add(0x00000130), p.r[11]);
                cur_pc = 0x8014D09C;
            }
            0x8014D09C => {
                cyc += 7;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000128));
                                p.r[2] = p.r32(p.r[12].wrapping_add(0x00000018));
                p.r[3] = 0x7FF80000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8014D0CC } else { 0x8014D0B8 };
            }
            0x8014D0B8 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[12].wrapping_add(0x0000001A)) as u32;
                                p.r[2] = p.r[2] >> 3;
                p.r[2] = p.r[2] & 0xFFF;
                p.w32(p.r[29].wrapping_add(0x000000DC), p.r[2]);
                cur_pc = 0x8014D0CC;
            }
            0x8014D0CC => {
                cyc += 5;
                p.r[2] = p.r32(p.r[19]);
                                p.r[2] = p.r[2] & 0x80;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8014D0FC } else { 0x8014D0E0 };
            }
            0x8014D0E0 => {
                cyc += 7;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000128));
                                p.r[2] = p.r32(p.r[11].wrapping_add(0x00000018));
                p.r[3] = 0x00020000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8014D280; return; }
                cur_pc = 0x8014D0FC;
            }
            0x8014D0FC => {
                cyc += 24;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000003)) as u32;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000100));
                p.r[3] = 0x1F800000;
                p.r[3] = p.r32(0x1F800060);
                p.r[2] = p.r[2] << 2;
                p.r[16] = p.r[12].wrapping_add(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[3]);
                p.r[2] = 0x1F800000;
                p.r[2] = p.r32(0x1F800064);
                                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0x1F800000;
                p.r[2] = p.r32(0x1F800068);
                                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[2]);
                p.r[11] = p.r32(p.r[29].wrapping_add(0x000000E8));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000000DC));
                p.r[2] = p.r32(p.r[11]);
                p.r[5] = p.r[16].wrapping_add(0x00000004);
                p.r[4] = p.r[4] << 2;
                p.w32(p.r[29].wrapping_add(0x0000016C), p.r[9]);
                p.w32(p.r[29].wrapping_add(0x00000170), p.r[10]);
                p.r[31] = 0x8014D15C;
                p.r[4] = p.r[2].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x8014D15C => {
                cyc += 10;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000003)) as u32;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000100));
                                p.w8(p.r[5].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[12] = p.r32(p.r[29].wrapping_add(0x000000E8));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000000DC));
                p.r[2] = p.r32(p.r[12]);
                p.r[4] = p.r[4] << 2;
                p.r[31] = 0x8014D184;
                p.r[4] = p.r[2].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x8014D184 => {
                cyc += 9;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000128));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x0000016C));
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000170));
                p.r[3] = p.r32(p.r[11].wrapping_add(0x00000018));
                p.r[12] = p.r[16].wrapping_add(0x00000010);
                p.r[2] = 0x00020000;
                p.r[3] = p.r[3] & p.r[2];
                let b_taken = p.r[3] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000100), p.r[12]);
                cur_pc = if b_taken { 0x8014D1D8 } else { 0x8014D1A8 };
            }
            0x8014D1A8 => {
                cyc += 12;
                p.r[2] = 0x1F800000;
                p.r[2] = p.r32(0x1F80006C);
                                p.w32(p.r[16].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x1F800000;
                p.r[2] = p.r32(0x1F800070);
                                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0x1F800000;
                p.r[2] = p.r32(0x1F800074);
                cur_pc = 0x8014D200;
            }
            0x8014D1D8 => {
                cyc += 10;
                p.r[2] = 0x1F800000;
                p.r[2] = p.r32(0x1F800060);
                                p.w32(p.r[16].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x1F800000;
                p.r[2] = p.r32(0x1F800064);
                                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0x1F800000;
                p.r[2] = p.r32(0x1F800068);
                cur_pc = 0x8014D200;
            }
            0x8014D200 => {
                cyc += 7;
                                p.w32(p.r[16].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[19]);
                                p.r[2] = p.r[2] & 0x80;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8014D240 } else { 0x8014D21C };
            }
            0x8014D21C => {
                cyc += 9;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000130));
                                p.r[2] = p.r32(p.r[11]);
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000100));
                                p.w32(p.r[12].wrapping_add(0x00000008), p.r[2]);
                p.r[11] = p.r8(p.r[29].wrapping_add(0x00000110)) as u32;
                                p.w8(p.r[12].wrapping_add(0x00000004), p.r[11] as u8);
                cur_pc = 0x8014D240;
            }
            0x8014D240 => {
                cyc += 12;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x000000E8));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000100));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000000DC));
                p.r[2] = p.r32(p.r[12]);
                p.r[11] = p.r[5];
                p.r[11] = p.r[11].wrapping_add(0x0000000C);
                p.r[4] = p.r[4] << 2;
                p.w32(p.r[29].wrapping_add(0x00000100), p.r[11]);
                p.w32(p.r[29].wrapping_add(0x0000016C), p.r[9]);
                p.w32(p.r[29].wrapping_add(0x00000170), p.r[10]);
                p.r[31] = 0x8014D270;
                p.r[4] = p.r[2].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x8014D270 => {
                cyc += 4;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x0000016C));
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000170));
                p.cycles = cyc; p.pc = 0x8014D2D4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014d280(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014D280 => {
                cyc += 13;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000003)) as u32;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000100));
                                p.w8(p.r[12].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[11] = p.r32(p.r[29].wrapping_add(0x000000E8));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000000DC));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000100));
                p.r[2] = p.r32(p.r[11]);
                p.r[4] = p.r[4] << 2;
                p.w32(p.r[29].wrapping_add(0x0000016C), p.r[9]);
                p.w32(p.r[29].wrapping_add(0x00000170), p.r[10]);
                p.r[31] = 0x8014D2B4;
                p.r[4] = p.r[2].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x8014D2B4 => {
                cyc += 8;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000003)) as u32;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000100));
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[12].wrapping_add(p.r[2]);
                p.r[2] = p.r[2].wrapping_add(0x00000004);
                p.w32(p.r[29].wrapping_add(0x00000100), p.r[2]);
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000170));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x0000016C));
                cur_pc = 0x8014D2D4;
            }
            0x8014D2D4 => {
                cyc += 10;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000128));
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000118));
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000002)) as u32;
                p.r[3] = p.r32(p.r[11].wrapping_add(0x00000010));
                p.r[12] = p.r[12].wrapping_add(0x00000001);
                p.r[2] = p.r[2] << 2;
                p.r[19] = p.r[19].wrapping_add(p.r[2]);
                p.r[3] = if p.r[12] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000118), p.r[12]);
                if b_taken { p.cycles = cyc; p.pc = 0x8014C3EC; return; }
                cur_pc = 0x8014D2FC;
            }
            0x8014D2FC => {
                cyc += 10;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x000000F0));
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000160));
                p.r[2] = p.r32(p.r[11].wrapping_add(0x00000004));
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000120));
                p.r[12] = p.r[12].wrapping_add(0x00000014);
                p.w32(p.r[29].wrapping_add(0x00000160), p.r[12]);
                p.r[11] = p.r[11].wrapping_add(0x00000001);
                p.r[2] = if (p.r[11] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000120), p.r[11]);
                if b_taken { p.cycles = cyc; p.pc = 0x8014C2F8; return; }
                cur_pc = 0x8014D324;
            }
            0x8014D324 => {
                cyc += 2;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000100));
                p.r[12] = p.r32(p.r[29].wrapping_add(0x000000E8));
                cur_pc = 0x8014D32C;
            }
            0x8014D32C => {
                cyc += 15;
                                p.w32(p.r[12].wrapping_add(0x00000008), p.r[11]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000019C));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000198));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000194));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000190));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000018C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000188));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000184));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000180));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000017C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000178));
                p.r[29] = p.r[29].wrapping_add(0x000001A0);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014D368 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[4]);
                                p.r[2] = if (p.r[2] as i32) < 1024 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8014D3EC } else { 0x8014D37C };
            }
            0x8014D37C => {
                cyc += 5;
                p.r[2] = p.r32(p.r[4]);
                                p.r[2] = if (p.r[2] as i32) < 4096 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8014D3A8 } else { 0x8014D390 };
            }
            0x8014D390 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[4]);
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFC00);
                p.r[2] = ((p.r[2] as i32) >> 2) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000400);
                cur_pc = 0x8014D3E8;
            }
            0x8014D3A8 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[4]);
                                p.r[2] = if (p.r[2] as i32) < 16384 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8014D3D4 } else { 0x8014D3BC };
            }
            0x8014D3BC => {
                cyc += 6;
                p.r[2] = p.r32(p.r[4]);
                                p.r[2] = p.r[2].wrapping_add(0xFFFFF000);
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000700);
                cur_pc = 0x8014D3E8;
            }
            0x8014D3D4 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[4]);
                                p.r[2] = p.r[2].wrapping_add(0xFFFFC000);
                p.r[2] = ((p.r[2] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000D00);
                cur_pc = 0x8014D3E8;
            }
            0x8014D3E8 => {
                cyc += 1;
                p.w32(p.r[4], p.r[2]);
                cur_pc = 0x8014D3EC;
            }
            0x8014D3EC => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014D3F4 => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.r[20] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.r[21] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                let b_taken = (p.r[20] as i32) <= 0;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                cur_pc = if b_taken { 0x8014D4A4 } else { 0x8014D424 };
            }
            0x8014D424 => {
                cyc += 3;
                p.r[19] = 0x000000E8;
                p.r[18] = 0x00000000;
                p.r[16] = p.r[4];
                cur_pc = 0x8014D430;
            }
            0x8014D430 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[16]);
                p.r[2] = if (p.r[17] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8014D48C } else { 0x8014D440 };
            }
            0x8014D440 => {
                cyc += 19;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x0000071C));
                                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[6].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[3] = p.r[6].wrapping_add(p.r[18]);
                p.w32(p.r[3].wrapping_add(0x000000E8), p.r[4]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                p.w32(p.r[3].wrapping_add(0x000000F8), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000018));
                p.r[5] = p.r[16].wrapping_add(0x00000004);
                p.r[6] = p.r[6].wrapping_add(p.r[19]);
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                p.r[4] = p.r[4] << 5;
                p.r[31] = 0x8014D48C;
                p.r[4] = p.r[21].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = 0x80153FE4; return;
            }
            0x8014D48C => {
                cyc += 6;
                p.r[19] = p.r[19].wrapping_add(0x00000014);
                p.r[18] = p.r[18].wrapping_add(0x00000014);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[20] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000020);
                cur_pc = if b_taken { 0x8014D430 } else { 0x8014D4A4 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014D4A4 => {
                cyc += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014D4CC => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF0);
                p.r[10] = 0x00000000;
                p.r[9] = 0x00000001;
                p.r[11] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.r[8] = 0x00000002;
                p.r[7] = 0x00000003;
                let b_taken = p.r[2] == 0u32;
                p.r[6] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8014D5F4; return; }
                cur_pc = 0x8014D4F4;
            }
            0x8014D4F4 => {
                cyc += 19;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 13) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[11]);
                p.r[2] = p.r16(p.r[2]) as u32;
                                p.w16(p.r[29], p.r[2] as u16);
                p.r[2] = p.r16(p.r[5].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 13) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[11]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000002)) as u32;
                                p.w16(p.r[29].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[2] = 0x00000002;
                let b_taken = p.r[6] == p.r[2];
                p.r[2] = 0x00000004;
                if b_taken { p.cycles = cyc; p.pc = 0x8014D550; return; }
                cur_pc = 0x8014D540;
            }
            0x8014D540 => {
                cyc += 2;
                let b_taken = p.r[6] == p.r[2];
                p.r[2] = 0x00000006;
                if b_taken { p.cycles = cyc; p.pc = 0x8014D550; return; }
                cur_pc = 0x8014D548;
            }
            0x8014D548 => {
                cyc += 2;
                let b_taken = p.r[6] != p.r[2];
                p.cycles = cyc; p.pc = if b_taken { 0x8014D560 } else { 0x8014D550 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014d550(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014D550 => {
                cyc += 4;
                p.r[10] = 0x00000003;
                p.r[9] = 0x00000002;
                p.r[8] = 0x00000001;
                p.r[7] = 0x00000000;
                cur_pc = 0x8014D560;
            }
            0x8014D560 => {
                cyc += 4;
                p.r[2] = (p.r16(p.r[29]) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) < 0;
                cur_pc = if b_taken { 0x8014D598 } else { 0x8014D570 };
            }
            0x8014D570 => {
                cyc += 4;
                p.r[2] = (p.r16(p.r[29].wrapping_add(0x00000002)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) < 0;
                cur_pc = if b_taken { 0x8014D58C } else { 0x8014D580 };
            }
            0x8014D580 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[10] << 5;
                cur_pc = 0x8014D5BC;
            }
            0x8014D58C => {
                cyc += 3;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[9] << 5;
                cur_pc = 0x8014D5BC;
            }
            0x8014D598 => {
                cyc += 4;
                p.r[2] = (p.r16(p.r[29].wrapping_add(0x00000002)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) < 0;
                cur_pc = if b_taken { 0x8014D5B4 } else { 0x8014D5A8 };
            }
            0x8014D5A8 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[8] << 5;
                cur_pc = 0x8014D5BC;
            }
            0x8014D5B4 => {
                cyc += 2;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[7] << 5;
                cur_pc = 0x8014D5BC;
            }
            0x8014D5BC => {
                cyc += 14;
                p.r[2] = p.r[2] & 0x1F;
                p.r[2] = p.r[2] | p.r[3];
                p.w8(p.r[5].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[10] = 0x00000000;
                p.r[9] = 0x00000001;
                p.r[8] = 0x00000002;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000002)) as u32;
                p.r[7] = 0x00000003;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[2] = p.r[2] << 2;
                p.r[3] = if p.r[6] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                if b_taken { p.cycles = cyc; p.pc = 0x8014D4F4; return; }
                cur_pc = 0x8014D5F4;
            }
            0x8014D5F4 => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000010);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014D600 => {
                cyc += 5;
                let v_c2 = p.gte.read_data(17); p.w32(p.r[4], v_c2);
                let v_c2 = p.gte.read_data(18); p.w32(p.r[5], v_c2);
                let v_c2 = p.gte.read_data(19); p.w32(p.r[6], v_c2);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014D614 => {
                cyc += 6;
                let v_c2 = p.gte.read_data(16); p.w32(p.r[4], v_c2);
                let v_c2 = p.gte.read_data(17); p.w32(p.r[5], v_c2);
                let v_c2 = p.gte.read_data(18); p.w32(p.r[6], v_c2);
                let v_c2 = p.gte.read_data(19); p.w32(p.r[7], v_c2);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014D62C => {
                cyc += 5;
                let v_c2 = p.gte.read_data(12); p.w32(p.r[4], v_c2);
                let v_c2 = p.gte.read_data(13); p.w32(p.r[5], v_c2);
                let v_c2 = p.gte.read_data(14); p.w32(p.r[6], v_c2);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014D640 => {
                cyc += 5;
                let v_c2 = p.gte.read_data(20); p.w32(p.r[4], v_c2);
                let v_c2 = p.gte.read_data(21); p.w32(p.r[5], v_c2);
                let v_c2 = p.gte.read_data(22); p.w32(p.r[6], v_c2);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014D654 => {
                cyc += 8;
                p.r[8] = p.gte.read_ctrl(24);
                p.r[9] = p.gte.read_ctrl(25);
                p.r[8] = ((p.r[8] as i32) >> 16) as u32;
                p.r[9] = ((p.r[9] as i32) >> 16) as u32;
                p.w32(p.r[4], p.r[8]);
                p.w32(p.r[5], p.r[9]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014D674 => {
                cyc += 3;
                p.r[2] = p.gte.read_ctrl(26);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014D680 => {
                cyc += 30;
                let v_c2 = p.r32(p.r[4]); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                let v_c2 = p.r32(p.r[5]); p.gte.write_data(2, v_c2);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000004)); p.gte.write_data(3, v_c2);
                let v_c2 = p.r32(p.r[6]); p.gte.write_data(4, v_c2);
                let v_c2 = p.r32(p.r[6].wrapping_add(0x00000004)); p.gte.write_data(5, v_c2);
                                p.gte.execute(0x4A280030);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000018));
                let v_c2 = p.gte.read_data(12); p.w32(p.r[8], v_c2);
                let v_c2 = p.gte.read_data(13); p.w32(p.r[9], v_c2);
                let v_c2 = p.gte.read_data(14); p.w32(p.r[10], v_c2);
                p.r[3] = p.gte.read_ctrl(31);
                let v_c2 = p.r32(p.r[7]); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[7].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                                p.gte.execute(0x4A180001);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000024));
                let v_c2 = p.gte.read_data(14); p.w32(p.r[8], v_c2);
                let v_c2 = p.gte.read_data(8); p.w32(p.r[9], v_c2);
                p.r[8] = p.gte.read_ctrl(31);
                p.r[2] = p.gte.read_data(19);
                p.r[8] = p.r[8] | p.r[3];
                p.w32(p.r[10], p.r[8]);
                let j_tgt = p.r[31];
                p.r[2] = ((p.r[2] as i32) >> 2) as u32;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014D700 => {
                cyc += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFA0);
                p.r[6] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[19]);
                p.r[19] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[18]);
                p.r[18] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[16]);
                p.r[16] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[17]);
                p.r[17] = 0x00000000;
                p.r[5] = 0x80180000;
                p.r[5] = 0x80180D4C;
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[31]);
                p.r[31] = 0x8014D73C;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x801388B8; return;
            }
            0x8014D73C => {
                cyc += 2;
                p.r[31] = 0x8014D744;
                p.cycles = cyc; p.pc = 0x8014DB3C; return;
            }
            0x8014D744 => {
                cyc += 3;
                p.r[2] = 0x00000080;
                p.w8(p.r[29].wrapping_add(0x00000040), p.r[2] as u8);
                p.r[4] = 0x0000000E;
                cur_pc = 0x8014D750;
            }
            0x8014D750 => {
                cyc += 3;
                p.r[5] = p.r[29].wrapping_add(0x00000040);
                p.r[31] = 0x8014D75C;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013A72C; return;
            }
            0x8014D75C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x0000000E;
                cur_pc = if b_taken { 0x8014D750 } else { 0x8014D764 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014D764 => {
                cyc += 1;
                p.r[2] = p.r[16] & 0xFF;
                cur_pc = 0x8014D768;
            }
            0x8014D768 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[18] & 0xFF;
                p.cycles = cyc; p.pc = if b_taken { 0x8014D7B8 } else { 0x8014D770 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014d770(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014D770 => {
                cyc += 4;
                p.r[4] = 0x801A0000;
                p.r[4] = 0x801A4710;
                p.r[31] = 0x8014D780;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x8013CF8C; return;
            }
            0x8014D780 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[17] as i32) < 300 { 1 } else { 0 };
                cur_pc = if b_taken { 0x8014D794 } else { 0x8014D788 };
            }
            0x8014D788 => {
                cyc += 3;
                p.r[16] = 0x00000001;
                p.r[18] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8014D764; return;
            }
            0x8014D794 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8014D7A4 } else { 0x8014D79C };
            }
            0x8014D79C => {
                cyc += 2;
                p.r[16] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8014D764; return;
            }
            0x8014D7A4 => {
                cyc += 3;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[31] = 0x8014D7B0;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8014510C; return;
            }
            0x8014D7B0 => {
                cyc += 2;
                p.r[2] = p.r[16] & 0xFF;
                p.cycles = cyc; p.pc = 0x8014D768; return;
            }
            0x8014D7B8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8014D7CC } else { 0x8014D7C0 };
            }
            0x8014D7C0 => {
                cyc += 3;
                p.w32(p.r[19], 0u32);
                p.r[2] = 0x00000000;
                cur_pc = 0x8014D800;
            }
            0x8014D7CC => {
                cyc += 4;
                p.r[2] = 0x801A0000;
                p.r[2] = p.ram[0x691C5];
                                p.w32(p.r[19], p.r[2]);
                cur_pc = 0x8014D7DC;
            }
            0x8014D7DC => {
                cyc += 2;
                p.r[31] = 0x8014D7E4;
                p.cycles = cyc; p.pc = 0x8014DB3C; return;
            }
            0x8014D7E4 => {
                cyc += 5;
                p.r[4] = 0x00000002;
                p.r[5] = 0x801A0000;
                p.r[5] = 0x801A4710;
                p.r[31] = 0x8014D7F8;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013A72C; return;
            }
            0x8014D7F8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8014D7DC } else { 0x8014D800 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014D800 => {
                cyc += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[29] = p.r[29].wrapping_add(0x00000060);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014D820 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8014D830;
                p.cycles = cyc; p.pc = 0x8014D700; return;
            }
            0x8014D830 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014D840 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[5];
                let b_taken = p.r[6] == 0u32;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                cur_pc = if b_taken { 0x8014D85C } else { 0x8014D854 };
            }
            0x8014D854 => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x8014D8AC; return;
            }
            0x8014D85C => {
                cyc += 4;
                p.r[4] = 0x801A0000;
                p.r[4] = 0x801A4710;
                p.r[31] = 0x8014D86C;
                p.cycles = cyc; p.pc = 0x8013AD34; return;
            }
            0x8014D86C => {
                cyc += 3;
                p.r[5] = p.r[16];
                let b_taken = (p.r[5] as i32) >= 0;
                p.r[4] = ((p.r[5] as i32) >> 11) as u32;
                cur_pc = if b_taken { 0x8014D880 } else { 0x8014D878 };
            }
            0x8014D878 => {
                cyc += 2;
                p.r[5] = p.r[5].wrapping_add(0x000007FF);
                p.r[4] = ((p.r[5] as i32) >> 11) as u32;
                cur_pc = 0x8014D880;
            }
            0x8014D880 => {
                cyc += 3;
                p.r[4] = p.r[2].wrapping_add(p.r[4]);
                p.r[31] = 0x8014D88C;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x8013AC30; return;
            }
            0x8014D88C => {
                cyc += 2;
                p.r[31] = 0x8014D894;
                p.cycles = cyc; p.pc = 0x8014DB3C; return;
            }
            0x8014D894 => {
                cyc += 4;
                p.r[4] = 0x00000015;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8014D8A4;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013A9B0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014d8a4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014D8A4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x8014D88C; return; }
                cur_pc = 0x8014D8AC;
            }
            0x8014D8AC => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014D8C0 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = p.r[4];
                p.r[4] = 0x801A0000;
                p.r[4] = 0x801A4710;
                p.r[31] = 0x8014D8DC;
                p.cycles = cyc; p.pc = 0x8013CF8C; return;
            }
            0x8014D8DC => {
                cyc += 2;
                p.r[31] = 0x8014D8E4;
                p.cycles = cyc; p.pc = 0x8014DB3C; return;
            }
            0x8014D8E4 => {
                cyc += 5;
                p.r[4] = 0x00000015;
                p.r[5] = 0x801A0000;
                p.r[5] = 0x801A4710;
                p.r[31] = 0x8014D8F8;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013A72C; return;
            }
            0x8014D8F8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8014D8DC } else { 0x8014D900 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014D900 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = 0x00000000;
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014D910 => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.r[19] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[6];
                p.r[4] = p.r[17].wrapping_add(0x000007FF);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                let b_taken = (p.r[4] as i32) >= 0;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                cur_pc = if b_taken { 0x8014D940 } else { 0x8014D93C };
            }
            0x8014D93C => {
                cyc += 1;
                p.r[4] = p.r[17].wrapping_add(0x00000FFE);
                cur_pc = 0x8014D940;
            }
            0x8014D940 => {
                cyc += 3;
                p.r[18] = ((p.r[4] as i32) >> 11) as u32;
                p.r[16] = 0x00000000;
                p.r[20] = 0x00000022;
                cur_pc = 0x8014D94C;
            }
            0x8014D94C => {
                cyc += 2;
                let b_taken = p.r[16] != 0u32;
                p.r[4] = p.r[18];
                cur_pc = if b_taken { 0x8014D9B0 } else { 0x8014D954 };
            }
            0x8014D954 => {
                cyc += 3;
                p.r[5] = p.r[19];
                p.r[31] = 0x8014D960;
                p.r[6] = 0x00000081;
                p.cycles = cyc; p.pc = 0x8013ABB0; return;
            }
            0x8014D960 => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[31] = 0x8014D96C;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x8013AB90; return;
            }
            0x8014D96C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] != p.r[20];
                p.r[2] = p.r[17];
                cur_pc = if b_taken { 0x8014D984 } else { 0x8014D97C };
            }
            0x8014D97C => {
                cyc += 2;
                p.r[16] = 0x00000001;
                cur_pc = 0x8014D94C;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014D984 => {
                cyc += 2;
                p.r[31] = 0x8014D98C;
                p.cycles = cyc; p.pc = 0x8014DB3C; return;
            }
            0x8014D98C => {
                cyc += 5;
                p.r[4] = 0x00000002;
                p.r[5] = 0x801A0000;
                p.r[5] = 0x801A4710;
                p.r[31] = 0x8014D9A0;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013A72C; return;
            }
            0x8014D9A0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x8014D984 } else { 0x8014D9A8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014D9A8 => {
                cyc += 2;
                cur_pc = 0x8014D94C;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014D9B0 => {
                cyc += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014D9D4 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[4] = p.r[6].wrapping_add(0x000007FF);
                let b_taken = (p.r[4] as i32) >= 0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                cur_pc = if b_taken { 0x8014D9E8 } else { 0x8014D9E4 };
            }
            0x8014D9E4 => {
                cyc += 1;
                p.r[4] = p.r[6].wrapping_add(0x00000FFE);
                cur_pc = 0x8014D9E8;
            }
            0x8014D9E8 => {
                cyc += 3;
                p.r[4] = ((p.r[4] as i32) >> 11) as u32;
                p.r[31] = 0x8014D9F4;
                p.r[6] = 0x00000081;
                p.cycles = cyc; p.pc = 0x8013ABB0; return;
            }
            0x8014D9F4 => {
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

pub fn f_8014da04(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014DA04 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[4] = 0x00000001;
                p.r[31] = 0x8014DA18;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x8013AB90; return;
            }
            0x8014DA18 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014DA28 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[2] = 0x00000000;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014DA30 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[4];
                p.r[4] = p.r[5];
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x8014DA50;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.cycles = cyc; p.pc = 0x8014D700; return;
            }
            0x8014DA50 => {
                cyc += 4;
                p.r[16] = p.r[2];
                p.r[2] = 0xFFFFFFFF;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x8014DA80 } else { 0x8014DA60 };
            }
            0x8014DA60 => {
                cyc += 3;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[31] = 0x8014DA6C;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x8014D910; return;
            }
            0x8014DA6C => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x8014DA78;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8014DA28; return;
            }
            0x8014DA78 => {
                cyc += 2;
                p.r[2] = p.r[16];
                cur_pc = 0x8014DA84;
            }
            0x8014DA80 => {
                cyc += 1;
                p.r[2] = 0x00000000;
                cur_pc = 0x8014DA84;
            }
            0x8014DA84 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014DA9C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014DAA4 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000384), p.r[4]);
                p.w32(p.r[28].wrapping_add(0x00000388), p.r[5]);
                p.r[31] = 0x8014DABC;
                p.cycles = cyc; p.pc = 0x8014DB74; return;
            }
            0x8014DABC => {
                cyc += 2;
                p.r[31] = 0x8014DAC4;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013A61C; return;
            }
            0x8014DAC4 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014DAD4 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[2] = 0x00000001;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014DADC => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[6] = p.r[5];
                p.r[5] = 0x80180000;
                p.r[5] = 0x80180D54;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x8014DAFC;
                p.r[16] = p.r[4];
                p.cycles = cyc; p.pc = 0x801388B8; return;
            }
            0x8014DAFC => {
                cyc += 6;
                p.r[2] = p.r[16];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014DB14 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8014DB24;
                p.cycles = cyc; p.pc = 0x8014DB34; return;
            }
            0x8014DB24 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014DB34 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[2] = 0x00000044;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014DB3C => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = 0x00000002;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[4] = 0x00000001;
                cur_pc = 0x8014DB50;
            }
            0x8014DB50 => {
                cyc += 2;
                p.r[31] = 0x8014DB58;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x8013A6A4; return;
            }
            0x8014DB58 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[16];
                p.r[4] = 0x00000001;
                cur_pc = if b_taken { 0x8014DB50 } else { 0x8014DB60 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014DB60 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014db74(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014DB74 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x00000004;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                cur_pc = 0x8014DB84;
            }
            0x8014DB84 => {
                cyc += 2;
                p.r[31] = 0x8014DB8C;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8013A590; return;
            }
            0x8014DB8C => {
                cyc += 3;
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] != p.r[3];
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                cur_pc = if b_taken { 0x8014DBD0 } else { 0x8014DB98 };
            }
            0x8014DB98 => {
                cyc += 4;
                p.r[4] = 0x80150000;
                p.r[4] = 0x8014DC04;
                p.r[31] = 0x8014DBA8;
                p.cycles = cyc; p.pc = 0x8013A6E4; return;
            }
            0x8014DBA8 => {
                cyc += 4;
                p.r[4] = 0x80150000;
                p.r[4] = 0x8014DC2C;
                p.r[31] = 0x8014DBB8;
                p.cycles = cyc; p.pc = 0x8013A6FC; return;
            }
            0x8014DBB8 => {
                cyc += 4;
                p.r[4] = 0x80150000;
                p.r[4] = 0x8014DC54;
                p.r[31] = 0x8014DBC8;
                p.cycles = cyc; p.pc = 0x8013A714; return;
            }
            0x8014DBC8 => {
                cyc += 2;
                p.r[2] = 0x00000001;
                cur_pc = 0x8014DBF0;
            }
            0x8014DBD0 => {
                cyc += 3;
                p.r[2] = 0xFFFFFFFF;
                let b_taken = p.r[16] != p.r[2];
                cur_pc = if b_taken { 0x8014DB84 } else { 0x8014DBDC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014DBDC => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0FC4;
                p.r[31] = 0x8014DBEC;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x8014DBEC => {
                cyc += 1;
                p.r[2] = 0x00000000;
                cur_pc = 0x8014DBF0;
            }
            0x8014DBF0 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014DC04 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = 0xF0000000;
                p.r[4] = 0xF0000003;
                p.r[31] = 0x8014DC1C;
                p.r[5] = 0x00000020;
                p.cycles = cyc; p.pc = 0x80147C10; return;
            }
            0x8014DC1C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014DC2C => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = 0xF0000000;
                p.r[4] = 0xF0000003;
                p.r[31] = 0x8014DC44;
                p.r[5] = 0x00000040;
                p.cycles = cyc; p.pc = 0x80147C10; return;
            }
            0x8014DC44 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014DC54 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = 0xF0000000;
                p.r[4] = 0xF0000003;
                p.r[31] = 0x8014DC6C;
                p.r[5] = 0x00000040;
                p.cycles = cyc; p.pc = 0x80147C10; return;
            }
            0x8014DC6C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014DC7C => {
                cyc += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[6];
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[5] = p.r[2];
                p.r[2] = 0x00000010;
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[2] as u16);
                p.r[2] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[16] as u16);
                p.w16(p.r[29].wrapping_add(0x00000012), p.r[17] as u16);
                p.r[31] = 0x8014DCBC;
                p.w16(p.r[29].wrapping_add(0x00000016), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x801416F4; return;
            }
            0x8014DCBC => {
                cyc += 2;
                p.r[31] = 0x8014DCC4;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801414CC; return;
            }
            0x8014DCC4 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x8014DCD0;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80144A40; return;
            }
            0x8014DCD0 => {
                cyc += 7;
                p.r[2] = p.r[2] & 0xFFFF;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014DCEC => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[3] = p.r[4];
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[2] = 0x00000001;
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[5] as u16);
                p.r[5] = p.r[3];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w16(p.r[29].wrapping_add(0x00000012), p.r[6] as u16);
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[7] as u16);
                p.r[31] = 0x8014DD18;
                p.w16(p.r[29].wrapping_add(0x00000016), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x801416F4; return;
            }
            0x8014DD18 => {
                cyc += 2;
                p.r[31] = 0x8014DD20;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801414CC; return;
            }
            0x8014DD20 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014dd30(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014DD30 => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[3] = p.r[4];
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[2] = 0x00000001;
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[5] as u16);
                p.r[5] = p.r[3];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w16(p.r[29].wrapping_add(0x00000012), p.r[6] as u16);
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[7] as u16);
                p.r[31] = 0x8014DD5C;
                p.w16(p.r[29].wrapping_add(0x00000016), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x80141758; return;
            }
            0x8014DD5C => {
                cyc += 2;
                p.r[31] = 0x8014DD64;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801414CC; return;
            }
            0x8014DD64 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014DD74 => {
                cyc += 14;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[5], p.r[2] as u16);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000001)) as u32;
                                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[6], p.r[2] as u16);
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = p.r8(p.r[4].wrapping_add(0x00000001)) as u32;
                p.r[8] = p.r[4].wrapping_add(0x00000004);
                p.r[4] = p.r[4].wrapping_add(0x00000010);
                p.r[9] = p.r[2] & 0xFF;
                p.r[10] = p.r[3] & 0xFF;
                cur_pc = 0x8014DDAC;
            }
            0x8014DDAC => {
                cyc += 6;
                p.r[3] = p.r8(p.r[8]) as u32;
                p.r[2] = p.r16(p.r[5]) as u32;
                                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8014DDD0 } else { 0x8014DDC4 };
            }
            0x8014DDC4 => {
                cyc += 3;
                p.r[2] = p.r16(p.r[5]) as u32;
                cur_pc = 0x8014DDDC;
            }
            0x8014DDD0 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[8]) as u32;
                                p.r[2] = p.r[2] & 0xFF;
                cur_pc = 0x8014DDDC;
            }
            0x8014DDDC => {
                cyc += 7;
                p.w16(p.r[5], p.r[2] as u16);
                p.r[3] = p.r8(p.r[8].wrapping_add(0x00000001)) as u32;
                p.r[2] = p.r16(p.r[6]) as u32;
                                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8014DE04 } else { 0x8014DDF8 };
            }
            0x8014DDF8 => {
                cyc += 3;
                p.r[2] = p.r16(p.r[6]) as u32;
                cur_pc = 0x8014DE10;
            }
            0x8014DE04 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[8].wrapping_add(0x00000001)) as u32;
                                p.r[2] = p.r[2] & 0xFF;
                cur_pc = 0x8014DE10;
            }
            0x8014DE10 => {
                cyc += 6;
                p.w16(p.r[6], p.r[2] as u16);
                p.r[2] = p.r8(p.r[8]) as u32;
                                p.r[2] = if (p.r[9] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[9];
                cur_pc = if b_taken { 0x8014DE34 } else { 0x8014DE28 };
            }
            0x8014DE28 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[8]) as u32;
                                p.r[3] = p.r[2] & 0xFF;
                cur_pc = 0x8014DE34;
            }
            0x8014DE34 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[8].wrapping_add(0x00000001)) as u32;
                                p.r[2] = if (p.r[10] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[9] = p.r[3];
                cur_pc = if b_taken { 0x8014DE50 } else { 0x8014DE48 };
            }
            0x8014DE48 => {
                cyc += 2;
                p.r[2] = p.r[10];
                cur_pc = 0x8014DE5C;
            }
            0x8014DE50 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[8].wrapping_add(0x00000001)) as u32;
                                p.r[2] = p.r[2] & 0xFF;
                cur_pc = 0x8014DE5C;
            }
            0x8014DE5C => {
                cyc += 5;
                p.r[10] = p.r[2];
                p.r[8] = p.r[8].wrapping_add(0x00000004);
                p.r[2] = if (p.r[8] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8014DDAC } else { 0x8014DE70 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014DE70 => {
                cyc += 10;
                p.r[2] = p.r16(p.r[5]) as u32;
                                p.r[2] = p.r[9].wrapping_sub(p.r[2]);
                p.w16(p.r[7], p.r[2] as u16);
                p.r[2] = p.r16(p.r[6]) as u32;
                                p.r[2] = p.r[10].wrapping_sub(p.r[2]);
                p.w16(p.r[11], p.r[2] as u16);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014DE98 => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.r[20] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                let b_taken = p.r[4] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                cur_pc = if b_taken { 0x8014DED4 } else { 0x8014DEC4 };
            }
            0x8014DEC4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[4]) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8014DEDC } else { 0x8014DED4 };
            }
            0x8014DED4 => {
                cyc += 2;
                p.r[2] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8014DFE0; return;
            }
            0x8014DEDC => {
                cyc += 7;
                p.r[21] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[18] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.r[6] = p.r[20];
                p.r[2] = if p.r[20] < p.r[2] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[20] = p.r[6];
                cur_pc = if b_taken { 0x8014DF04 } else { 0x8014DEF8 };
            }
            0x8014DEF8 => {
                cyc += 3;
                p.r[6] = p.r32(p.r[4].wrapping_add(0x00000010));
                                p.r[20] = p.r[6];
                cur_pc = 0x8014DF04;
            }
            0x8014DF04 => {
                cyc += 2;
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[19] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8014DFDC; return; }
                cur_pc = 0x8014DF0C;
            }
            0x8014DF0C => {
                cyc += 14;
                p.r[3] = p.r8(p.r[18].wrapping_add(0x0000000F)) as u32;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 13) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[21]);
                p.r[2] = p.r16(p.r[2]) as u32;
                p.r[3] = p.r[3] >> 2;
                p.r[3] = p.r[3] & 0x1C;
                p.r[2] = p.r[2] << 16;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[18].wrapping_add(0x00000010);
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[17] = p.r[2].wrapping_add(p.r[3]);
                p.cycles = cyc; p.pc = if b_taken { 0x8014DF48 } else { 0x8014DF44 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014df44(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014DF44 => {
                cyc += 1;
                p.r[4] = p.r[4].wrapping_add(0x00000007);
                cur_pc = 0x8014DF48;
            }
            0x8014DF48 => {
                cyc += 14;
                p.r[2] = ((p.r[4] as i32) >> 3) as u32;
                p.w16(p.r[16].wrapping_add(0x0000000C), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 13) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[21]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8014DF84 } else { 0x8014DF80 };
            }
            0x8014DF80 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000007);
                cur_pc = 0x8014DF84;
            }
            0x8014DF84 => {
                cyc += 9;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r[16].wrapping_add(0x00000006);
                p.r[4] = p.r[17];
                p.r[5] = p.r[16];
                p.r[6] = p.r[16].wrapping_add(0x00000002);
                p.r[7] = p.r[16].wrapping_add(0x00000004);
                p.r[31] = 0x8014DFA8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x8014DD74; return;
            }
            0x8014DFA8 => {
                cyc += 13;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000002)) as u32;
                p.r[19] = p.r[19].wrapping_add(0x00000001);
                p.r[2] = p.r[2] << 2;
                p.r[18] = p.r[18].wrapping_add(p.r[2]);
                p.r[2] = if (p.r[19] as i32) < (p.r[20] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000010);
                if b_taken { p.cycles = cyc; p.pc = 0x8014DF0C; return; }
                cur_pc = 0x8014DFDC;
            }
            0x8014DFDC => {
                cyc += 1;
                p.r[2] = p.r[20];
                cur_pc = 0x8014DFE0;
            }
            0x8014DFE0 => {
                cyc += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

