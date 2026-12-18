// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800E3174 {
        if v_pc >= 0x800E201C && v_pc <= 0x800E2248 { f_800e201c(p); return; }
        if v_pc >= 0x800E2250 && v_pc <= 0x800E23F0 { f_800e2250(p); return; }
        if v_pc >= 0x800E2410 && v_pc <= 0x800E2650 { f_800e2410(p); return; }
        if v_pc >= 0x800E2670 && v_pc <= 0x800E28BC { f_800e2670(p); return; }
        if v_pc >= 0x800E28DC && v_pc <= 0x800E2AF8 { f_800e28dc(p); return; }
        if v_pc >= 0x800E2AFC && v_pc <= 0x800E2CAC { f_800e2afc(p); return; }
        if v_pc >= 0x800E2CD0 && v_pc <= 0x800E2F04 { f_800e2cd0(p); return; }
        if v_pc >= 0x800E2F14 && v_pc <= 0x800E3164 { f_800e2f14(p); return; }
    } else {
        if v_pc >= 0x800E3174 && v_pc <= 0x800E329C { f_800e3174(p); return; }
        if v_pc >= 0x800E32A4 && v_pc <= 0x800E3448 { f_800e32a4(p); return; }
        if v_pc >= 0x800E3454 && v_pc <= 0x800E364C { f_800e3454(p); return; }
        if v_pc >= 0x800E3654 && v_pc <= 0x800E3884 { f_800e3654(p); return; }
        if v_pc >= 0x800E3894 && v_pc <= 0x800E3A8C { f_800e3894(p); return; }
        if v_pc >= 0x800E3AAC && v_pc <= 0x800E3C8C { f_800e3aac(p); return; }
        if v_pc >= 0x800E3C9C && v_pc <= 0x800E3E58 { f_800e3c9c(p); return; }
        if v_pc >= 0x800E3E5C && v_pc <= 0x800E3FDC { f_800e3e5c(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800e201c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E201C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E201C); return;
            }
            0x800E2020 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[21] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E2038 } else { 0x800E202C };
            }
            0x800E202C => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800E2038 } else { 0x800E2034 };
            }
            0x800E2034 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E2034); return;
            }
            0x800E2038 => {
                cyc += 2;
                p.r[20] = p.lo;
                p.r[21] = 0x00000064;
                cur_pc = 0x800E2040;
            }
            0x800E2040 => {
                cyc += 41;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000F0));
                                p.r[2] = p.r32(p.r[9].wrapping_add(0x0000000C));
                                p.op_mult(p.r[2], p.r[20]);
                p.r[2] = p.r32(p.r[9].wrapping_add(0x00000010));
                p.r[4] = p.lo;
                                                p.op_mult(p.r[2], p.r[20]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000F8));
                                p.r[2] = p.r32(p.r[8].wrapping_add(0x0000000C));
                p.r[5] = p.lo;
                                                p.op_mult(p.r[2], p.r[21]);
                p.r[2] = p.r32(p.r[8].wrapping_add(0x00000010));
                p.r[10] = p.lo;
                                                p.op_mult(p.r[2], p.r[21]);
                p.r[22] = 0x51EB0000;
                p.r[3] = p.lo;
                p.r[22] = 0x51EB851F;
                p.r[2] = p.r[4].wrapping_add(p.r[10]);
                p.op_mult(p.r[2], p.r[22]);
                p.r[10] = p.hi;
                p.r[3] = p.r[5].wrapping_add(p.r[3]);
                                p.op_mult(p.r[3], p.r[22]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[4] = ((p.r[10] as i32) >> 6) as u32;
                p.r[17] = p.r[4].wrapping_sub(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[4] = p.r[17];
                p.r[5] = p.hi;
                p.r[2] = ((p.r[5] as i32) >> 6) as u32;
                p.r[16] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800E20E4;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x800E20E4 => {
                cyc += 10;
                p.op_mult(p.r[17], p.r[17]);
                p.r[3] = p.lo;
                                                p.op_mult(p.r[16], p.r[16]);
                p.w16(p.r[18].wrapping_add(0x00000008), p.r[2] as u16);
                p.w16(p.r[19].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[10] = p.lo;
                p.r[31] = 0x800E210C;
                p.r[4] = p.r[3].wrapping_add(p.r[10]);
                p.cycles = cyc; p.pc = 0x8013FC44; return;
            }
            0x800E210C => {
                cyc += 2;
                p.r[31] = 0x800E2114;
                p.r[16] = p.r[2] << 5;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E2114 => {
                cyc += 16;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.op_mult(p.r[3], p.r[22]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[10] = p.hi;
                p.r[2] = ((p.r[10] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[21].wrapping_add(0x0000000A);
                cur_pc = if b_taken { 0x800E2194 } else { 0x800E2154 };
            }
            0x800E2154 => {
                cyc += 2;
                p.r[31] = 0x800E215C;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E215C => {
                cyc += 14;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.op_mult(p.r[3], p.r[22]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[16] = p.r[2] << 5;
                p.r[2] = p.r[21].wrapping_add(0x0000000A);
                cur_pc = 0x800E2194;
            }
            0x800E2194 => {
                cyc += 5;
                p.r[2] = if (p.r[2] as i32) < (p.r[20] as i32) { 1 } else { 0 };
                p.w16(p.r[18].wrapping_add(0x00000006), p.r[16] as u16);
                p.w16(p.r[19].wrapping_add(0x00000006), p.r[16] as u16);
                let b_taken = p.r[2] == 0u32;
                p.op_mult(p.r[16], p.r[20]);
                cur_pc = if b_taken { 0x800E2210 } else { 0x800E21A8 };
            }
            0x800E21A8 => {
                cyc += 6;
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[21]);
                let b_taken = p.r[21] != 0u32;
                cur_pc = if b_taken { 0x800E21C4 } else { 0x800E21C0 };
            }
            0x800E21C0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E21C0); return;
            }
            0x800E21C4 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[21] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E21DC } else { 0x800E21D0 };
            }
            0x800E21D0 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800E21DC } else { 0x800E21D8 };
            }
            0x800E21D8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E21D8); return;
            }
            0x800E21DC => {
                cyc += 10;
                p.r[2] = p.lo;
                                p.w16(p.r[19].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r[16] << 1;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E2280; return; }
                cur_pc = 0x800E2204;
            }
            0x800E2204 => {
                cyc += 3;
                p.w16(p.r[19].wrapping_add(0x00000006), p.r[3] as u16);
                p.cycles = cyc; p.pc = 0x800E2280; return;
            }
            0x800E2210 => {
                cyc += 4;
                p.r[2] = p.r[20].wrapping_add(0x0000000A);
                p.r[2] = if (p.r[2] as i32) < (p.r[21] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.op_mult(p.r[16], p.r[21]);
                if b_taken { p.cycles = cyc; p.pc = 0x800E2280; return; }
                cur_pc = 0x800E2220;
            }
            0x800E2220 => {
                cyc += 6;
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[20]);
                let b_taken = p.r[20] != 0u32;
                cur_pc = if b_taken { 0x800E223C } else { 0x800E2238 };
            }
            0x800E2238 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E2238); return;
            }
            0x800E223C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[20] != p.r[1];
                p.r[1] = 0x80000000;
                if b_taken { p.cycles = cyc; p.pc = 0x800E2254; return; }
                cur_pc = 0x800E2248;
            }
            0x800E2248 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                p.cycles = cyc; p.pc = if b_taken { 0x800E2254 } else { 0x800E2250 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e2250(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E2250 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E2250); return;
            }
            0x800E2254 => {
                cyc += 10;
                p.r[2] = p.lo;
                                p.w16(p.r[18].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r[16] << 1;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E2280 } else { 0x800E227C };
            }
            0x800E227C => {
                cyc += 1;
                p.w16(p.r[18].wrapping_add(0x00000006), p.r[3] as u16);
                cur_pc = 0x800E2280;
            }
            0x800E2280 => {
                cyc += 7;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000C0));
                p.r[2] = p.r32(p.r[30].wrapping_add(0x000000B8));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x000000B8));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E22A8 } else { 0x800E229C };
            }
            0x800E229C => {
                cyc += 3;
                p.r[3] = p.r32(p.r[8].wrapping_add(0x000000B8));
                p.r[2] = p.r[16] << 4;
                cur_pc = 0x800E22B0;
            }
            0x800E22A8 => {
                cyc += 2;
                p.r[3] = p.r32(p.r[30].wrapping_add(0x000000B8));
                p.r[2] = p.r[16] << 4;
                cur_pc = 0x800E22B0;
            }
            0x800E22B0 => {
                cyc += 5;
                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.r[2] = p.r[2] << 3;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800E22C8 } else { 0x800E22C4 };
            }
            0x800E22C4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E22C4); return;
            }
            0x800E22C8 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E22E0 } else { 0x800E22D4 };
            }
            0x800E22D4 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800E22E0 } else { 0x800E22DC };
            }
            0x800E22DC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E22DC); return;
            }
            0x800E22E0 => {
                cyc += 14;
                p.r[2] = p.lo;
                                p.r[2] = p.r[2].wrapping_add(0x00000028);
                p.w16(p.r[18].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000012)) as u32;
                                p.w16(p.r[19].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r32(p.r[30].wrapping_add(0x000000B8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x800E2324 } else { 0x800E2318 };
            }
            0x800E2318 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[30].wrapping_add(0x000000B8));
                cur_pc = 0x800E2350;
            }
            0x800E2324 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r32(p.r[30].wrapping_add(0x000000B8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E2354 } else { 0x800E2344 };
            }
            0x800E2344 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[30].wrapping_add(0x000000B8));
                                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800E2350;
            }
            0x800E2350 => {
                cyc += 1;
                p.w16(p.r[18].wrapping_add(0x00000006), p.r[2] as u16);
                cur_pc = 0x800E2354;
            }
            0x800E2354 => {
                cyc += 8;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000C0));
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r32(p.r[9].wrapping_add(0x000000B8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x800E2380 } else { 0x800E2374 };
            }
            0x800E2374 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[9].wrapping_add(0x000000B8));
                cur_pc = 0x800E23B0;
            }
            0x800E2380 => {
                cyc += 9;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000C0));
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r32(p.r[8].wrapping_add(0x000000B8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E23B4 } else { 0x800E23A4 };
            }
            0x800E23A4 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[8].wrapping_add(0x000000B8));
                                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800E23B0;
            }
            0x800E23B0 => {
                cyc += 1;
                p.w16(p.r[19].wrapping_add(0x00000006), p.r[2] as u16);
                cur_pc = 0x800E23B4;
            }
            0x800E23B4 => {
                cyc += 6;
                p.w16(p.r[18].wrapping_add(0x00000010), 0u32 as u16);
                p.w16(p.r[19].wrapping_add(0x00000010), 0u32 as u16);
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000078)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E2634; return; }
                cur_pc = 0x800E23CC;
            }
            0x800E23CC => {
                cyc += 9;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000C8));
                                p.r[3] = p.r32(p.r[9].wrapping_add(0x00000034));
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r[19].wrapping_add(0x00000010);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[19].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[31] = 0x800E23F0;
                p.cycles = cyc; p.pc = 0x80156B1C; return;
            }
            0x800E23F0 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000010)) as u32;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000A0));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[8], p.r[2]);
                p.r[9] = p.lo;
                let b_taken = (p.r[9] as i32) <= 0;
                p.cycles = cyc; p.pc = if b_taken { 0x800E247C } else { 0x800E2410 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e2410(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E2410 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E242C } else { 0x800E2428 };
            }
            0x800E2428 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800E242C;
            }
            0x800E242C => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 512 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E2464 } else { 0x800E2438 };
            }
            0x800E2438 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E2458 } else { 0x800E244C };
            }
            0x800E244C => {
                cyc += 3;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000400);
                cur_pc = 0x800E2470;
            }
            0x800E2458 => {
                cyc += 3;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFC00);
                cur_pc = 0x800E2470;
            }
            0x800E2464 => {
                cyc += 3;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000800);
                cur_pc = 0x800E2470;
            }
            0x800E2470 => {
                cyc += 3;
                p.w16(p.r[19].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[31] = 0x800E247C;
                p.r[4] = p.r[19].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x80156B1C; return;
            }
            0x800E247C => {
                cyc += 6;
                p.r[2] = p.r16(p.r[23].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r[20] << 1;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E2498 } else { 0x800E2494 };
            }
            0x800E2494 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800E2498;
            }
            0x800E2498 => {
                cyc += 8;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.r32(p.r[30].wrapping_add(0x000000B8));
                p.r[3] = p.lo;
                                                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E24BC } else { 0x800E24B8 };
            }
            0x800E24B8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E24B8); return;
            }
            0x800E24BC => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E24D4 } else { 0x800E24C8 };
            }
            0x800E24C8 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x800E24D4 } else { 0x800E24D0 };
            }
            0x800E24D0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E24D0); return;
            }
            0x800E24D4 => {
                cyc += 5;
                p.r[3] = p.lo;
                                p.r[2] = if (p.r[3] as i32) < 101 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E24FC } else { 0x800E24E8 };
            }
            0x800E24E8 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000012)) as u32;
                p.r[3] = 0x00000064;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 15) as u32;
                p.w16(p.r[19].wrapping_add(0x00000012), p.r[2] as u16);
                cur_pc = 0x800E24FC;
            }
            0x800E24FC => {
                cyc += 18;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                p.r[3] = 0x51EB0000;
                p.r[3] = 0x51EB851F;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[19].wrapping_add(0x00000010), p.r[3] as u16);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000A0));
                                let b_taken = (p.r[9] as i32) >= 0;
                p.r[3] = p.r[9];
                cur_pc = if b_taken { 0x800E2548 } else { 0x800E2544 };
            }
            0x800E2544 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800E2548;
            }
            0x800E2548 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 227 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E25C8 } else { 0x800E2554 };
            }
            0x800E2554 => {
                cyc += 29;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                p.r[3] = 0x24160000;
                p.r[3] = 0x24168E19;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[19].wrapping_add(0x00000010), p.r[3] as u16);
                p.r[4] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[3] = 0x66660000;
                p.r[3] = 0x66666667;
                p.r[4] = p.r[4] << 16;
                p.r[2] = ((p.r[4] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 3) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[19].wrapping_add(0x00000006), p.r[3] as u16);
                p.cycles = cyc; p.pc = 0x800E289C; return;
            }
            0x800E25C8 => {
                cyc += 27;
                p.r[4] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[5] = 0x66660000;
                p.r[5] = 0x66666667;
                p.r[4] = p.r[4] << 16;
                p.r[2] = ((p.r[4] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[5]);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[9] = p.hi;
                p.r[2] = ((p.r[9] as i32) >> 3) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[19].wrapping_add(0x00000006), p.r[3] as u16);
                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000006)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[2] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[5]);
                p.r[4] = p.r16(p.r[18].wrapping_add(0x00000006)) as u32;
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 3) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w16(p.r[18].wrapping_add(0x00000006), p.r[4] as u16);
                p.cycles = cyc; p.pc = 0x800E289C; return;
            }
            0x800E2634 => {
                cyc += 7;
                p.r[3] = p.r32(p.r[23].wrapping_add(0x00000034));
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r[18].wrapping_add(0x00000010);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[18].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[31] = 0x800E2650;
                p.cycles = cyc; p.pc = 0x80156B1C; return;
            }
            0x800E2650 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000010)) as u32;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000A8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[9], p.r[2]);
                p.r[8] = p.lo;
                let b_taken = (p.r[8] as i32) <= 0;
                p.cycles = cyc; p.pc = if b_taken { 0x800E26DC } else { 0x800E2670 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e2670(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E2670 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E268C } else { 0x800E2688 };
            }
            0x800E2688 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800E268C;
            }
            0x800E268C => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 512 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E26C4 } else { 0x800E2698 };
            }
            0x800E2698 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E26B8 } else { 0x800E26AC };
            }
            0x800E26AC => {
                cyc += 3;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000400);
                cur_pc = 0x800E26D0;
            }
            0x800E26B8 => {
                cyc += 3;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFC00);
                cur_pc = 0x800E26D0;
            }
            0x800E26C4 => {
                cyc += 3;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000800);
                cur_pc = 0x800E26D0;
            }
            0x800E26D0 => {
                cyc += 3;
                p.w16(p.r[18].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[31] = 0x800E26DC;
                p.r[4] = p.r[18].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x80156B1C; return;
            }
            0x800E26DC => {
                cyc += 8;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000C8));
                                p.r[2] = p.r16(p.r[9].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r[21] << 1;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E2700 } else { 0x800E26FC };
            }
            0x800E26FC => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800E2700;
            }
            0x800E2700 => {
                cyc += 10;
                p.op_mult(p.r[2], p.r[3]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000C0));
                                p.r[2] = p.r32(p.r[8].wrapping_add(0x000000B8));
                p.r[3] = p.lo;
                                                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E272C } else { 0x800E2728 };
            }
            0x800E2728 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E2728); return;
            }
            0x800E272C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E2744 } else { 0x800E2738 };
            }
            0x800E2738 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x800E2744 } else { 0x800E2740 };
            }
            0x800E2740 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E2740); return;
            }
            0x800E2744 => {
                cyc += 5;
                p.r[3] = p.lo;
                                p.r[2] = if (p.r[3] as i32) < 101 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E276C } else { 0x800E2758 };
            }
            0x800E2758 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000012)) as u32;
                p.r[3] = 0x00000064;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 15) as u32;
                p.w16(p.r[18].wrapping_add(0x00000012), p.r[2] as u16);
                cur_pc = 0x800E276C;
            }
            0x800E276C => {
                cyc += 18;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                p.r[3] = 0x51EB0000;
                p.r[3] = 0x51EB851F;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[18].wrapping_add(0x00000010), p.r[3] as u16);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000A8));
                                let b_taken = (p.r[9] as i32) >= 0;
                p.r[3] = p.r[9];
                cur_pc = if b_taken { 0x800E27B8 } else { 0x800E27B4 };
            }
            0x800E27B4 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800E27B8;
            }
            0x800E27B8 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 227 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E2838 } else { 0x800E27C4 };
            }
            0x800E27C4 => {
                cyc += 29;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                p.r[3] = 0x24160000;
                p.r[3] = 0x24168E19;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[18].wrapping_add(0x00000010), p.r[3] as u16);
                p.r[4] = p.r16(p.r[18].wrapping_add(0x00000006)) as u32;
                p.r[3] = 0x66660000;
                p.r[3] = 0x66666667;
                p.r[4] = p.r[4] << 16;
                p.r[2] = ((p.r[4] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000006)) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 3) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[18].wrapping_add(0x00000006), p.r[3] as u16);
                cur_pc = 0x800E289C;
            }
            0x800E2838 => {
                cyc += 25;
                p.r[4] = p.r16(p.r[18].wrapping_add(0x00000006)) as u32;
                p.r[5] = 0x66660000;
                p.r[5] = 0x66666667;
                p.r[4] = p.r[4] << 16;
                p.r[2] = ((p.r[4] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[5]);
                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000006)) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[9] = p.hi;
                p.r[2] = ((p.r[9] as i32) >> 3) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[18].wrapping_add(0x00000006), p.r[3] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[2] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[5]);
                p.r[4] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 3) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w16(p.r[19].wrapping_add(0x00000006), p.r[4] as u16);
                cur_pc = 0x800E289C;
            }
            0x800E289C => {
                cyc += 8;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000D0));
                                p.r[2] = p.r16(p.r[9].wrapping_add(0x0000000C)) as u32;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000088));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[8];
                if b_taken { p.cycles = cyc; p.pc = 0x800E2930; return; }
                cur_pc = 0x800E28BC;
            }
            0x800E28BC => {
                cyc += 8;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000D8));
                                p.r[2] = p.r16(p.r[9].wrapping_add(0x0000000C)) as u32;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000080));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[8];
                p.cycles = cyc; p.pc = if b_taken { 0x800E2930 } else { 0x800E28DC }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e28dc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E28DC => {
                cyc += 9;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000D0));
                                p.r[2] = p.r16(p.r[9].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E2930 } else { 0x800E2900 };
            }
            0x800E2900 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[9].wrapping_add(0x00000012)) as u32;
                p.r[8] = 0x00000001;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 80 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w8(p.r[29].wrapping_add(0x00000070), p.r[8] as u8);
                cur_pc = if b_taken { 0x800E2930 } else { 0x800E291C };
            }
            0x800E291C => {
                cyc += 5;
                p.r[2] = 0x00000050;
                p.w16(p.r[9].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000D8));
                                p.w16(p.r[9].wrapping_add(0x00000012), p.r[2] as u16);
                cur_pc = 0x800E2930;
            }
            0x800E2930 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000070)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E2C40; return; }
                cur_pc = 0x800E2940;
            }
            0x800E2940 => {
                cyc += 8;
                p.w16(p.r[29].wrapping_add(0x00000018), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x0000001A), 0u32 as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[20] = p.r[29].wrapping_add(0x00000040);
                p.r[5] = p.r[20];
                p.r[31] = 0x800E2960;
                p.w16(p.r[29].wrapping_add(0x0000001C), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x800E2960 => {
                cyc += 7;
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E2980 } else { 0x800E297C };
            }
            0x800E297C => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x0000001F);
                cur_pc = 0x800E2980;
            }
            0x800E2980 => {
                cyc += 9;
                p.r[4] = p.r[20];
                p.r[22] = p.r[29].wrapping_add(0x00000020);
                p.r[5] = p.r[22];
                p.r[21] = p.r[29].wrapping_add(0x00000030);
                p.r[6] = p.r[21];
                p.r[2] = ((p.r[2] as i32) >> 5) as u32;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.r[31] = 0x800E29A4;
                p.w32(p.r[29].wrapping_add(0x00000028), 0u32);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x800E29A4 => {
                cyc += 15;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000F0));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x0000000C));
                                p.r[17] = p.r[3].wrapping_sub(p.r[2]);
                p.op_mult(p.r[17], p.r[17]);
                p.r[3] = p.r32(p.r[8].wrapping_add(0x00000010));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[4] = p.lo;
                p.r[16] = p.r[3].wrapping_sub(p.r[2]);
                                p.op_mult(p.r[16], p.r[16]);
                p.r[3] = p.lo;
                p.r[31] = 0x800E29E0;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.cycles = cyc; p.pc = 0x8013FC44; return;
            }
            0x800E29E0 => {
                cyc += 9;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000C0));
                p.r[16] = p.r[2] << 5;
                p.r[3] = p.r32(p.r[8].wrapping_add(0x000000B8));
                p.r[2] = p.r[16] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800E2A08 } else { 0x800E2A04 };
            }
            0x800E2A04 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E2A04); return;
            }
            0x800E2A08 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E2A20 } else { 0x800E2A14 };
            }
            0x800E2A14 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800E2A20 } else { 0x800E2A1C };
            }
            0x800E2A1C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E2A1C); return;
            }
            0x800E2A20 => {
                cyc += 10;
                p.r[2] = p.lo;
                                p.w16(p.r[18].wrapping_add(0x00000004), p.r[2] as u16);
                p.w16(p.r[29].wrapping_add(0x00000018), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x0000001A), 0u32 as u16);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[5] = p.r[20];
                p.r[31] = 0x800E2A48;
                p.w16(p.r[29].wrapping_add(0x0000001C), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x800E2A48 => {
                cyc += 7;
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E2A68 } else { 0x800E2A64 };
            }
            0x800E2A64 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x0000001F);
                cur_pc = 0x800E2A68;
            }
            0x800E2A68 => {
                cyc += 7;
                p.r[4] = p.r[20];
                p.r[5] = p.r[22];
                p.r[6] = p.r[21];
                p.r[2] = ((p.r[2] as i32) >> 5) as u32;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.r[31] = 0x800E2A84;
                p.w32(p.r[29].wrapping_add(0x00000028), 0u32);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x800E2A84 => {
                cyc += 15;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000F8));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x0000000C));
                                p.r[17] = p.r[3].wrapping_sub(p.r[2]);
                p.op_mult(p.r[17], p.r[17]);
                p.r[3] = p.r32(p.r[8].wrapping_add(0x00000010));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[4] = p.lo;
                p.r[16] = p.r[3].wrapping_sub(p.r[2]);
                                p.op_mult(p.r[16], p.r[16]);
                p.r[3] = p.lo;
                p.r[31] = 0x800E2AC0;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.cycles = cyc; p.pc = 0x8013FC44; return;
            }
            0x800E2AC0 => {
                cyc += 8;
                p.r[16] = p.r[2] << 5;
                p.r[3] = p.r32(p.r[30].wrapping_add(0x000000B8));
                p.r[2] = p.r[16] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800E2AE4 } else { 0x800E2AE0 };
            }
            0x800E2AE0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E2AE0); return;
            }
            0x800E2AE4 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                if b_taken { p.cycles = cyc; p.pc = 0x800E2AFC; return; }
                cur_pc = 0x800E2AF0;
            }
            0x800E2AF0 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                if b_taken { p.cycles = cyc; p.pc = 0x800E2AFC; return; }
                cur_pc = 0x800E2AF8;
            }
            0x800E2AF8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E2AF8); return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e2afc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E2AFC => {
                cyc += 7;
                p.r[2] = p.lo;
                                p.w16(p.r[19].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000078)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E2B54 } else { 0x800E2B18 };
            }
            0x800E2B18 => {
                cyc += 15;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w16(p.r[18].wrapping_add(0x00000004), p.r[3] as u16);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 15) as u32;
                p.w16(p.r[19].wrapping_add(0x00000004), p.r[2] as u16);
                cur_pc = 0x800E2B88;
            }
            0x800E2B54 => {
                cyc += 13;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w16(p.r[19].wrapping_add(0x00000004), p.r[3] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 15) as u32;
                p.w16(p.r[18].wrapping_add(0x00000004), p.r[2] as u16);
                cur_pc = 0x800E2B88;
            }
            0x800E2B88 => {
                cyc += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000A0));
                                let b_taken = (p.r[8] as i32) >= 0;
                cur_pc = if b_taken { 0x800E2B9C } else { 0x800E2B98 };
            }
            0x800E2B98 => {
                cyc += 1;
                p.r[8] = 0u32.wrapping_sub(p.r[8]);
                cur_pc = 0x800E2B9C;
            }
            0x800E2B9C => {
                cyc += 3;
                p.r[2] = if (p.r[8] as i32) < 1024 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x000000A0), p.r[8]);
                cur_pc = if b_taken { 0x800E2BD4 } else { 0x800E2BA8 };
            }
            0x800E2BA8 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[8]);
                p.r[2] = p.lo;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E2BCC } else { 0x800E2BC8 };
            }
            0x800E2BC8 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x000003FF);
                cur_pc = 0x800E2BCC;
            }
            0x800E2BCC => {
                cyc += 2;
                p.r[2] = ((p.r[2] as i32) >> 10) as u32;
                p.w16(p.r[18].wrapping_add(0x00000004), p.r[2] as u16);
                cur_pc = 0x800E2BD4;
            }
            0x800E2BD4 => {
                cyc += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000A8));
                                let b_taken = (p.r[8] as i32) >= 0;
                cur_pc = if b_taken { 0x800E2BE8 } else { 0x800E2BE4 };
            }
            0x800E2BE4 => {
                cyc += 1;
                p.r[8] = 0u32.wrapping_sub(p.r[8]);
                cur_pc = 0x800E2BE8;
            }
            0x800E2BE8 => {
                cyc += 3;
                p.r[2] = if (p.r[8] as i32) < 1024 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x000000A8), p.r[8]);
                cur_pc = if b_taken { 0x800E2C20 } else { 0x800E2BF4 };
            }
            0x800E2BF4 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[8]);
                p.r[2] = p.lo;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E2C18 } else { 0x800E2C14 };
            }
            0x800E2C14 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x000003FF);
                cur_pc = 0x800E2C18;
            }
            0x800E2C18 => {
                cyc += 2;
                p.r[2] = ((p.r[2] as i32) >> 10) as u32;
                p.w16(p.r[19].wrapping_add(0x00000004), p.r[2] as u16);
                cur_pc = 0x800E2C20;
            }
            0x800E2C20 => {
                cyc += 8;
                p.r[9] = p.r16(p.r[29].wrapping_add(0x00000088)) as u32;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000D0));
                                p.w16(p.r[8].wrapping_add(0x0000000C), p.r[9] as u16);
                p.r[9] = p.r16(p.r[29].wrapping_add(0x00000080)) as u32;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000D8));
                                p.w16(p.r[8].wrapping_add(0x0000000C), p.r[9] as u16);
                cur_pc = 0x800E2C40;
            }
            0x800E2C40 => {
                cyc += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000B0));
                                let b_taken = p.r[8] == 0u32;
                cur_pc = if b_taken { 0x800E2C9C } else { 0x800E2C50 };
            }
            0x800E2C50 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r32(p.r[23].wrapping_add(0x00000040));
                p.r[4] = p.r[29].wrapping_add(0x00000064);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[31] = 0x800E2C70;
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[3]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800E2C70 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000064));
                                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E2C84 } else { 0x800E2C80 };
            }
            0x800E2C80 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800E2C84;
            }
            0x800E2C84 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 513 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800E2C9C } else { 0x800E2C90 };
            }
            0x800E2C90 => {
                cyc += 3;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000B0));
                                p.w8(p.r[9].wrapping_add(0x0000000B), p.r[2] as u8);
                cur_pc = 0x800E2C9C;
            }
            0x800E2C9C => {
                cyc += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000B8));
                                let b_taken = p.r[8] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E2CFC; return; }
                cur_pc = 0x800E2CAC;
            }
            0x800E2CAC => {
                cyc += 9;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000C8));
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r32(p.r[9].wrapping_add(0x00000040));
                p.r[4] = p.r[29].wrapping_add(0x00000064);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[31] = 0x800E2CD0;
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[3]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e2cd0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E2CD0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000064));
                                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E2CE4 } else { 0x800E2CE0 };
            }
            0x800E2CE0 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800E2CE4;
            }
            0x800E2CE4 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 513 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800E2CFC } else { 0x800E2CF0 };
            }
            0x800E2CF0 => {
                cyc += 3;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000B8));
                                p.w8(p.r[8].wrapping_add(0x0000000B), p.r[2] as u8);
                cur_pc = 0x800E2CFC;
            }
            0x800E2CFC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000070)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E2D5C } else { 0x800E2D0C };
            }
            0x800E2D0C => {
                cyc += 20;
                p.w8(p.r[18], 0u32 as u8);
                p.w8(p.r[19], 0u32 as u8);
                p.w16(p.r[18].wrapping_add(0x0000000C), 0u32 as u16);
                p.w16(p.r[19].wrapping_add(0x0000000C), 0u32 as u16);
                p.r[2] = p.r32(p.r[23].wrapping_add(0x00000040));
                                p.w16(p.r[18].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000C8));
                                p.r[2] = p.r32(p.r[9].wrapping_add(0x00000040));
                                p.w16(p.r[19].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = p.r16(p.r[23].wrapping_add(0x0000000A)) as u32;
                                p.w16(p.r[18].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[2] = p.r16(p.r[9].wrapping_add(0x0000000A)) as u32;
                                p.w16(p.r[19].wrapping_add(0x00000006), p.r[2] as u16);
                cur_pc = 0x800E2D90;
            }
            0x800E2D5C => {
                cyc += 13;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000E0));
                                p.w8(p.r[8].wrapping_add(0x00000019), 0u32 as u8);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000E8));
                p.r[2] = 0x00000001;
                p.w8(p.r[9].wrapping_add(0x00000019), 0u32 as u8);
                p.w8(p.r[18], p.r[2] as u8);
                p.w8(p.r[19], p.r[2] as u8);
                p.r[2] = 0xFFFFFFFF;
                p.w8(p.r[18].wrapping_add(0x00000001), 0u32 as u8);
                p.w8(p.r[19].wrapping_add(0x00000001), 0u32 as u8);
                p.w8(p.r[18].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[19].wrapping_add(0x00000003), p.r[2] as u8);
                cur_pc = 0x800E2D90;
            }
            0x800E2D90 => {
                cyc += 16;
                p.r[8] = p.r8(p.r[29].wrapping_add(0x00000070)) as u32;
                                p.r[2] = p.r[8];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000124));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000120));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000011C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000118));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000114));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000110));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000010C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000108));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000104));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000100));
                p.r[29] = p.r[29].wrapping_add(0x00000128);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800E2DD0 => {
                cyc += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFA0);
                p.w8(p.r[29].wrapping_add(0x00000018), p.r[5] as u8);
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[20]);
                p.r[20] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[16]);
                cur_pc = if b_taken { 0x800E2E38 } else { 0x800E2E0C };
            }
            0x800E2E0C => {
                cyc += 9;
                p.r[17] = p.r[20].wrapping_add(0x00000234);
                p.r[4] = p.r16(p.r[20]) as u32;
                p.r[22] = p.r[20].wrapping_add(0x0000014C);
                p.r[19] = p.r[20].wrapping_add(0x000006DC);
                p.r[8] = p.r[20].wrapping_add(0x0000009C);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[8]);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800E2E30;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            0x800E2E30 => {
                cyc += 2;
                p.r[23] = p.r[2];
                cur_pc = 0x800E2E60;
            }
            0x800E2E38 => {
                cyc += 9;
                p.r[17] = p.r[20].wrapping_add(0x000000D8);
                p.r[4] = p.r16(p.r[20].wrapping_add(0x00000004)) as u32;
                p.r[22] = p.r[20].wrapping_add(0x000004FC);
                p.r[19] = p.r[20].wrapping_add(0x0000071C);
                p.r[8] = p.r[20].wrapping_add(0x0000006C);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[8]);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800E2E5C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CB70; return;
            }
            0x800E2E5C => {
                cyc += 1;
                p.r[23] = p.r[2];
                cur_pc = 0x800E2E60;
            }
            0x800E2E60 => {
                cyc += 5;
                p.w8(p.r[17].wrapping_add(0x0000034C), 0u32 as u8);
                p.r[2] = p.r32(p.r[23].wrapping_add(0x000000B4));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[18] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x800E3144; return; }
                cur_pc = 0x800E2E74;
            }
            0x800E2E74 => {
                cyc += 2;
                p.r[16] = p.r[17];
                p.r[21] = 0x00000000;
                cur_pc = 0x800E2E7C;
            }
            0x800E2E7C => {
                cyc += 6;
                p.r[2] = p.r[18] << 5;
                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000001C));
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E312C; return; }
                cur_pc = 0x800E2E94;
            }
            0x800E2E94 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000019E)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E312C; return; }
                cur_pc = 0x800E2EA4;
            }
            0x800E2EA4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000019D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E312C; return; }
                cur_pc = 0x800E2EB4;
            }
            0x800E2EB4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000034C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E2ED4 } else { 0x800E2EC4 };
            }
            0x800E2EC4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000034E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E2EF4 } else { 0x800E2ED4 };
            }
            0x800E2ED4 => {
                cyc += 4;
                p.r[4] = p.r[17].wrapping_add(0x0000034C);
                p.r[5] = p.r[16].wrapping_add(0x0000019C);
                p.r[31] = 0x800E2EE4;
                p.r[6] = 0x00000024;
                p.cycles = cyc; p.pc = 0x80138878; return;
            }
            0x800E2EE4 => {
                cyc += 4;
                p.r[2] = 0x00000001;
                p.w8(p.r[17].wrapping_add(0x0000034C), p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x800E312C; return;
            }
            0x800E2EF4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000034D)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800E2F18; return; }
                cur_pc = 0x800E2F04;
            }
            0x800E2F04 => {
                cyc += 4;
                p.r[4] = p.r[17].wrapping_add(0x0000034C);
                p.r[5] = p.r[21].wrapping_add(0x0000019C);
                p.r[31] = 0x800E2F14;
                p.r[5] = p.r[17].wrapping_add(p.r[5]);
                p.cycles = cyc; p.pc = 0x800E35F4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e2f14(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E2F14 => {
                cyc += 1;
                p.r[2] = 0x00000000;
                cur_pc = 0x800E2F18;
            }
            0x800E2F18 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0x0000034C);
                cur_pc = if b_taken { 0x800E2F38 } else { 0x800E2F24 };
            }
            0x800E2F24 => {
                cyc += 3;
                p.r[5] = p.r[16].wrapping_add(0x0000019C);
                p.r[31] = 0x800E2F30;
                p.r[6] = 0x00000024;
                p.cycles = cyc; p.pc = 0x80138878; return;
            }
            0x800E2F30 => {
                cyc += 2;
                cur_pc = 0x800E312C;
            }
            0x800E2F38 => {
                cyc += 9;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000034F)) as u32;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x0000019F)) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = p.r[3] << 24;
                p.r[3] = ((p.r[3] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E2F68 } else { 0x800E2F5C };
            }
            0x800E2F5C => {
                cyc += 3;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000019F)) as u32;
                cur_pc = 0x800E2F6C;
            }
            0x800E2F68 => {
                cyc += 1;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000034F)) as u32;
                cur_pc = 0x800E2F6C;
            }
            0x800E2F6C => {
                cyc += 33;
                                p.w8(p.r[17].wrapping_add(0x0000034F), p.r[2] as u8);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000001A0)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000350)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w16(p.r[17].wrapping_add(0x00000350), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000001A2)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000352)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w16(p.r[17].wrapping_add(0x00000352), p.r[2] as u16);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000354)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000001A4)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[2] = p.r[3];
                cur_pc = if b_taken { 0x800E2FF4 } else { 0x800E2FF0 };
            }
            0x800E2FF0 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800E2FF4;
            }
            0x800E2FF4 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 2049 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                cur_pc = if b_taken { 0x800E3008 } else { 0x800E3000 };
            }
            0x800E3000 => {
                cyc += 2;
                p.r[2] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800E3024;
            }
            0x800E3008 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000354)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x000001A4)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                cur_pc = 0x800E3024;
            }
            0x800E3024 => {
                cyc += 13;
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w16(p.r[17].wrapping_add(0x00000354), p.r[2] as u16);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000358)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000001A8)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[2] = p.r[3];
                cur_pc = if b_taken { 0x800E305C } else { 0x800E3058 };
            }
            0x800E3058 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800E305C;
            }
            0x800E305C => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 2049 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                cur_pc = if b_taken { 0x800E3070 } else { 0x800E3068 };
            }
            0x800E3068 => {
                cyc += 2;
                p.r[2] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800E308C;
            }
            0x800E3070 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000358)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x000001A8)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                cur_pc = 0x800E308C;
            }
            0x800E308C => {
                cyc += 13;
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w16(p.r[17].wrapping_add(0x00000358), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000035A)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x000001AA)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E30CC } else { 0x800E30C0 };
            }
            0x800E30C0 => {
                cyc += 3;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000001AA)) as u32;
                                p.w16(p.r[17].wrapping_add(0x0000035A), p.r[2] as u16);
                cur_pc = 0x800E30CC;
            }
            0x800E30CC => {
                cyc += 24;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000364));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000001B4));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w32(p.r[17].wrapping_add(0x00000364), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000368));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000001B8));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w32(p.r[17].wrapping_add(0x00000368), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000036C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000001BC));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w32(p.r[17].wrapping_add(0x0000036C), p.r[2]);
                cur_pc = 0x800E312C;
            }
            0x800E312C => {
                cyc += 6;
                p.r[2] = p.r32(p.r[23].wrapping_add(0x000000B4));
                p.r[16] = p.r[16].wrapping_add(0x00000024);
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[21] = p.r[21].wrapping_add(0x00000024);
                if b_taken { p.cycles = cyc; p.pc = 0x800E2E7C; return; }
                cur_pc = 0x800E3144;
            }
            0x800E3144 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000034C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E330C; return; }
                cur_pc = 0x800E3154;
            }
            0x800E3154 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E3174; return; }
                cur_pc = 0x800E3164;
            }
            0x800E3164 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000356)) as u32;
                p.r[2] = p.r32(p.r[20].wrapping_add(0x000007A0));
                p.cycles = cyc; p.pc = 0x800E317C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e3174(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E3174 => {
                cyc += 2;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000356)) as u32;
                p.r[2] = p.r32(p.r[20].wrapping_add(0x000007E0));
                cur_pc = 0x800E317C;
            }
            0x800E317C => {
                cyc += 7;
                p.r[4] = p.r16(p.r[20].wrapping_add(0x000006F4)) as u32;
                p.r[3] = p.r16(p.r[20].wrapping_add(0x000006F6)) as u32;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x000006F8)) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x800E319C } else { 0x800E3198 };
            }
            0x800E3198 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x800E319C;
            }
            0x800E319C => {
                cyc += 4;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800E31B0 } else { 0x800E31AC };
            }
            0x800E31AC => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800E31B0;
            }
            0x800E31B0 => {
                cyc += 5;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E31C8 } else { 0x800E31C4 };
            }
            0x800E31C4 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800E31C8;
            }
            0x800E31C8 => {
                cyc += 2;
                p.r[31] = 0x800E31D0;
                p.r[18] = p.r[4].wrapping_add(p.r[2]);
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x800E31D0 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[19].wrapping_add(0x00000020);
                cur_pc = if b_taken { 0x800E31E8 } else { 0x800E31D8 };
            }
            0x800E31D8 => {
                cyc += 2;
                p.r[31] = 0x800E31E0;
                p.r[4] = p.r[19].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x800E31E0 => {
                cyc += 2;
                cur_pc = 0x800E31F0;
            }
            0x800E31E8 => {
                cyc += 2;
                p.r[31] = 0x800E31F0;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x800E31F0 => {
                cyc += 6;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r8(p.r[8]) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[18].wrapping_add(0xFFFFFC18);
                if b_taken { p.cycles = cyc; p.pc = 0x800E330C; return; }
                cur_pc = 0x800E3208;
            }
            0x800E3208 => {
                cyc += 3;
                p.r[2] = if p.r[2] < 0x000003E8 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E3260 } else { 0x800E3214 };
            }
            0x800E3214 => {
                cyc += 2;
                p.r[31] = 0x800E321C;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x800E321C => {
                cyc += 2;
                p.r[31] = 0x800E3224;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x800E3224 => {
                cyc += 15;
                p.r[4] = 0x10620000;
                p.r[4] = 0x10624DD3;
                p.r[3] = p.r[18] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[18]);
                p.r[3] = p.r[3] << 4;
                p.op_mult(p.r[3], p.r[4]);
                p.r[4] = 0x00000005;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[7] = ((p.r[8] as i32) >> 7) as u32;
                p.r[7] = p.r[7].wrapping_sub(p.r[3]);
                p.r[7] = p.r[7].wrapping_add(0x00000033);
                cur_pc = 0x800E3280;
            }
            0x800E3260 => {
                cyc += 2;
                p.r[31] = 0x800E3268;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x800E3268 => {
                cyc += 2;
                p.r[31] = 0x800E3270;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x800E3270 => {
                cyc += 4;
                p.r[4] = 0x00000005;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[7] = 0x00000063;
                cur_pc = 0x800E3280;
            }
            0x800E3280 => {
                cyc += 2;
                p.r[31] = 0x800E3288;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x800E3288 => {
                cyc += 3;
                p.r[2] = if (p.r[18] as i32) < 1000 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E32E4; return; }
                cur_pc = 0x800E3294;
            }
            0x800E3294 => {
                cyc += 2;
                p.r[31] = 0x800E329C;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x800E329C => {
                cyc += 2;
                p.r[31] = 0x800E32A4;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e32a4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E32A4 => {
                cyc += 16;
                p.r[4] = 0x10620000;
                p.r[4] = 0x10624DD3;
                p.r[3] = p.r[18] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[18]);
                p.r[3] = p.r[3] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[18]);
                p.op_mult(p.r[3], p.r[4]);
                p.r[4] = 0x00000003;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[7] = ((p.r[8] as i32) >> 6) as u32;
                p.r[7] = p.r[7].wrapping_sub(p.r[3]);
                p.r[7] = p.r[7].wrapping_add(0x00000032);
                cur_pc = 0x800E3304;
            }
            0x800E32E4 => {
                cyc += 2;
                p.r[31] = 0x800E32EC;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x800E32EC => {
                cyc += 2;
                p.r[31] = 0x800E32F4;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x800E32F4 => {
                cyc += 4;
                p.r[4] = 0x00000003;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[7] = 0x00000063;
                cur_pc = 0x800E3304;
            }
            0x800E3304 => {
                cyc += 2;
                p.r[31] = 0x800E330C;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x800E330C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000034C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E332C } else { 0x800E331C };
            }
            0x800E331C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000034E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E3584; return; }
                cur_pc = 0x800E332C;
            }
            0x800E332C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[23].wrapping_add(0x000000B4));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[18] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x800E3584; return; }
                cur_pc = 0x800E333C;
            }
            0x800E333C => {
                cyc += 3;
                p.r[30] = 0x00000001;
                p.r[21] = 0x00000274;
                p.r[16] = p.r[17];
                cur_pc = 0x800E3348;
            }
            0x800E3348 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000274)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E3584; return; }
                cur_pc = 0x800E3358;
            }
            0x800E3358 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000034C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0x0000034C);
                cur_pc = if b_taken { 0x800E3378 } else { 0x800E3368 };
            }
            0x800E3368 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000034E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E351C; return; }
                cur_pc = 0x800E3378;
            }
            0x800E3378 => {
                cyc += 3;
                p.r[5] = p.r[16].wrapping_add(0x00000274);
                p.r[31] = 0x800E3384;
                p.r[6] = 0x00000024;
                p.cycles = cyc; p.pc = 0x80138878; return;
            }
            0x800E3384 => {
                cyc += 11;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000035E)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000360)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000014), p.r[2] as u16);
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000360)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800E33B0;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CFD0; return;
            }
            0x800E33B0 => {
                cyc += 3;
                p.r[3] = p.r[2];
                let b_taken = p.r[3] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E356C; return; }
                cur_pc = 0x800E33BC;
            }
            0x800E33BC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[3].wrapping_add(0x0000014C);
                cur_pc = if b_taken { 0x800E33D4 } else { 0x800E33CC };
            }
            0x800E33CC => {
                cyc += 2;
                p.r[5] = p.r[3].wrapping_add(0x000006DC);
                cur_pc = 0x800E33DC;
            }
            0x800E33D4 => {
                cyc += 2;
                p.r[4] = p.r[3].wrapping_add(0x000004FC);
                p.r[5] = p.r[3].wrapping_add(0x0000071C);
                cur_pc = 0x800E33DC;
            }
            0x800E33DC => {
                cyc += 7;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[22].wrapping_add(0x000000C8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E356C; return; }
                cur_pc = 0x800E33F8;
            }
            0x800E33F8 => {
                cyc += 9;
                p.r[3] = p.r16(p.r[4].wrapping_add(0x0000007A)) as u32;
                p.r[2] = p.r16(p.r[22].wrapping_add(0x0000007A)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E356C; return; }
                cur_pc = 0x800E341C;
            }
            0x800E341C => {
                cyc += 6;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000034));
                p.r[4] = p.r[29].wrapping_add(0x00000014);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800E3434;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800E3434 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000014));
                                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E3448 } else { 0x800E3444 };
            }
            0x800E3444 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800E3448;
            }
            0x800E3448 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 1480 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = if b_taken { 0x800E356C } else { 0x800E3454 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e3454(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E3454 => {
                cyc += 6;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.w8(p.r[8].wrapping_add(0x00000020), p.r[30] as u8);
                p.w8(p.r[8].wrapping_add(0x00000001), p.r[30] as u8);
                p.r[31] = 0x800E346C;
                p.cycles = cyc; p.pc = 0x800DFDF0; return;
            }
            0x800E346C => {
                cyc += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000358)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x800E3498 } else { 0x800E3480 };
            }
            0x800E3480 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000040));
                                p.r[2] = p.r[2].wrapping_add(0x000000AA);
                p.w16(p.r[17].wrapping_add(0x00000354), p.r[2] as u16);
                p.r[2] = 0x000000AA;
                cur_pc = 0x800E34AC;
            }
            0x800E3498 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000040));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFF56);
                p.w16(p.r[17].wrapping_add(0x00000354), p.r[2] as u16);
                p.r[2] = 0xFFFFFF56;
                cur_pc = 0x800E34AC;
            }
            0x800E34AC => {
                cyc += 11;
                p.w16(p.r[17].wrapping_add(0x00000358), p.r[2] as u16);
                p.r[2] = p.r32(p.r[22].wrapping_add(0x000000C8));
                                p.w16(p.r[17].wrapping_add(0x00000352), p.r[2] as u16);
                p.w16(p.r[17].wrapping_add(0x0000035E), 0u32 as u16);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000040));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.w16(p.r[19].wrapping_add(0x00000002), p.r[2] as u16);
                p.w16(p.r[22].wrapping_add(0x00000020), 0u32 as u16);
                let b_taken = (p.r[3] as i32) <= 0;
                cur_pc = if b_taken { 0x800E34E8 } else { 0x800E34D8 };
            }
            0x800E34D8 => {
                cyc += 4;
                p.w16(p.r[19].wrapping_add(0x00000012), p.r[30] as u16);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000040));
                p.r[2] = p.r[2].wrapping_add(0x00000400);
                cur_pc = 0x800E34FC;
            }
            0x800E34E8 => {
                cyc += 5;
                p.r[2] = 0xFFFFFFFF;
                p.w16(p.r[19].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000040));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFC00);
                cur_pc = 0x800E34FC;
            }
            0x800E34FC => {
                cyc += 6;
                p.w16(p.r[19].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[5] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                p.r[4] = p.r[20];
                p.r[6] = 0x0000000A;
                p.r[31] = 0x800E3514;
                p.r[7] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800E5FFC; return;
            }
            0x800E3514 => {
                cyc += 2;
                cur_pc = 0x800E356C;
            }
            0x800E351C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000034D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17].wrapping_add(p.r[21]);
                cur_pc = if b_taken { 0x800E353C } else { 0x800E352C };
            }
            0x800E352C => {
                cyc += 2;
                p.r[31] = 0x800E3534;
                p.r[5] = p.r[17].wrapping_add(0x0000034C);
                p.cycles = cyc; p.pc = 0x800E35F4; return;
            }
            0x800E3534 => {
                cyc += 2;
                cur_pc = 0x800E356C;
            }
            0x800E353C => {
                cyc += 9;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000282)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000035A)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0x0000034C);
                cur_pc = if b_taken { 0x800E356C } else { 0x800E3560 };
            }
            0x800E3560 => {
                cyc += 3;
                p.r[5] = p.r[16].wrapping_add(0x00000274);
                p.r[31] = 0x800E356C;
                p.r[6] = 0x00000024;
                p.cycles = cyc; p.pc = 0x80138878; return;
            }
            0x800E356C => {
                cyc += 6;
                p.r[2] = p.r32(p.r[23].wrapping_add(0x000000B4));
                p.r[21] = p.r[21].wrapping_add(0x00000024);
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000024);
                if b_taken { p.cycles = cyc; p.pc = 0x800E3348; return; }
                cur_pc = 0x800E3584;
            }
            0x800E3584 => {
                cyc += 7;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000034C)) as u32;
                                p.w8(p.r[17].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E35AC } else { 0x800E35A0 };
            }
            0x800E35A0 => {
                cyc += 3;
                p.w16(p.r[17].wrapping_add(0x00000010), 0u32 as u16);
                cur_pc = 0x800E35C0;
            }
            0x800E35AC => {
                cyc += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[17].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000010)) as u32;
                cur_pc = 0x800E35C0;
            }
            0x800E35C0 => {
                cyc += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[29] = p.r[29].wrapping_add(0x00000060);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800E35F4 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[4] = p.r16(p.r[4].wrapping_add(0x00000014)) as u32;
                p.r[19] = p.r[5];
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800E3628;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CFD0; return;
            }
            0x800E3628 => {
                cyc += 3;
                p.r[3] = p.r[2];
                let b_taken = p.r[3] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E37DC; return; }
                cur_pc = 0x800E3634;
            }
            0x800E3634 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[20] = p.r[3].wrapping_add(0x00000234);
                cur_pc = if b_taken { 0x800E364C } else { 0x800E3644 };
            }
            0x800E3644 => {
                cyc += 2;
                p.r[18] = p.r[3].wrapping_add(0x000006DC);
                p.cycles = cyc; p.pc = 0x800E3654; return;
            }
            0x800E364C => {
                cyc += 2;
                p.r[20] = p.r[3].wrapping_add(0x000000D8);
                p.r[18] = p.r[3].wrapping_add(0x0000071C);
                p.cycles = cyc; p.pc = 0x800E3654; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e3654(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E3654 => {
                cyc += 9;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x000000C4));
                p.r[3] = p.r16(p.r[18].wrapping_add(0x0000001A)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[4].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 16;
                let b_taken = (p.r[3] as i32) >= 0;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                cur_pc = if b_taken { 0x800E3680 } else { 0x800E3678 };
            }
            0x800E3678 => {
                cyc += 2;
                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                cur_pc = 0x800E3680;
            }
            0x800E3680 => {
                cyc += 2;
                p.r[31] = 0x800E3688;
                p.r[4] = p.r[29].wrapping_add(0x00000014);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800E3688 => {
                cyc += 7;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = 0x00000800;
                p.r[3] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800E36A4;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800E36A4 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[4] = p.r[29].wrapping_add(0x0000001C);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800E36BC;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800E36BC => {
                cyc += 5;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000001C));
                                p.r[2] = if (p.r[3] as i32) < 1025 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[3] as i32) < -1024 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800E36D8 } else { 0x800E36D0 };
            }
            0x800E36D0 => {
                cyc += 2;
                p.r[17] = 0x00000001;
                cur_pc = 0x800E36F4;
            }
            0x800E36D8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E36E8 } else { 0x800E36E0 };
            }
            0x800E36E0 => {
                cyc += 2;
                p.r[17] = 0x00000000;
                cur_pc = 0x800E36F4;
            }
            0x800E36E8 => {
                cyc += 2;
                let b_taken = (p.r[3] as i32) <= 0;
                p.r[17] = 0x00000003;
                cur_pc = if b_taken { 0x800E36F4 } else { 0x800E36F0 };
            }
            0x800E36F0 => {
                cyc += 1;
                p.r[17] = 0x00000002;
                cur_pc = 0x800E36F4;
            }
            0x800E36F4 => {
                cyc += 8;
                p.r[16] = p.r[17] << 3;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[20]);
                p.r[4] = p.r[16].wrapping_add(0x0000019C);
                p.r[5] = p.r[19];
                p.r[31] = 0x800E3714;
                p.r[6] = 0x00000024;
                p.cycles = cyc; p.pc = 0x80138878; return;
            }
            0x800E3714 => {
                cyc += 5;
                p.r[2] = 0x00000001;
                p.w8(p.r[16].wrapping_add(0x0000019D), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x0000019F), p.r[17] as u8);
                p.r[31] = 0x800E3728;
                p.r[19] = 0x51EB0000;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E3728 => {
                cyc += 20;
                p.r[19] = p.r[19] | 0x851F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.op_mult(p.r[3], p.r[19]);
                p.r[4] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[7] = p.hi;
                p.r[2] = ((p.r[7] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E3784 } else { 0x800E3778 };
            }
            0x800E3778 => {
                cyc += 3;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                cur_pc = 0x800E37C0;
            }
            0x800E3784 => {
                cyc += 2;
                p.r[31] = 0x800E378C;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E378C => {
                cyc += 13;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.op_mult(p.r[3], p.r[19]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[7] = p.hi;
                p.r[2] = ((p.r[7] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                cur_pc = 0x800E37C0;
            }
            0x800E37C0 => {
                cyc += 7;
                p.w16(p.r[16].wrapping_add(0x000001A2), p.r[2] as u16);
                p.r[2] = p.r[17] << 3;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[20].wrapping_add(p.r[2]);
                p.w16(p.r[2].wrapping_add(0x000001A8), p.r[3] as u16);
                cur_pc = 0x800E37DC;
            }
            0x800E37DC => {
                cyc += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800E3800 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF68);
                p.w32(p.r[29].wrapping_add(0x00000074), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[16]);
                p.r[16] = p.r[5];
                p.r[2] = p.r[16] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000090), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000008C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000088), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000084), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000080), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000007C), p.r[19]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000078), p.r[18]);
                cur_pc = if b_taken { 0x800E3854 } else { 0x800E3838 };
            }
            0x800E3838 => {
                cyc += 7;
                p.r[19] = p.r[17].wrapping_add(0x00000234);
                p.r[23] = p.r[17].wrapping_add(0x0000009C);
                p.r[2] = p.r16(p.r[17]) as u32;
                p.r[22] = p.r[17].wrapping_add(0x0000014C);
                p.r[20] = p.r[17].wrapping_add(0x000006DC);
                p.r[18] = p.r[17].wrapping_add(0x000005A4);
                cur_pc = 0x800E386C;
            }
            0x800E3854 => {
                cyc += 6;
                p.r[19] = p.r[17].wrapping_add(0x000000D8);
                p.r[23] = p.r[17].wrapping_add(0x0000006C);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[22] = p.r[17].wrapping_add(0x000004FC);
                p.r[20] = p.r[17].wrapping_add(0x0000071C);
                p.r[18] = p.r[17].wrapping_add(0x000005E4);
                cur_pc = 0x800E386C;
            }
            0x800E386C => {
                cyc += 6;
                p.r[2] = p.r[2] << 16;
                p.r[21] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000034C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E3898; return; }
                cur_pc = 0x800E3884;
            }
            0x800E3884 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000034E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800E3898 } else { 0x800E3894 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e3894(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E3894 => {
                cyc += 1;
                p.w8(p.r[19].wrapping_add(0x0000034C), 0u32 as u8);
                cur_pc = 0x800E3898;
            }
            0x800E3898 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000034C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E402C; return; }
                cur_pc = 0x800E38A8;
            }
            0x800E38A8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000034D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800E39A0 } else { 0x800E38B8 };
            }
            0x800E38B8 => {
                cyc += 6;
                p.w8(p.r[19].wrapping_add(0x00000005), 0u32 as u8);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000350)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = p.r[16] & 0xFF;
                cur_pc = if b_taken { 0x800E3920 } else { 0x800E38D0 };
            }
            0x800E38D0 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000350)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x800E391C } else { 0x800E38E4 };
            }
            0x800E38E4 => {
                cyc += 3;
                p.r[5] = p.r[16] & 0xFF;
                let b_taken = p.r[5] == 0u32;
                cur_pc = if b_taken { 0x800E3928 } else { 0x800E38F0 };
            }
            0x800E38F0 => {
                cyc += 2;
                p.r[31] = 0x800E38F8;
                p.r[4] = p.r[21];
                p.cycles = cyc; p.pc = 0x8011D280; return;
            }
            0x800E38F8 => {
                cyc += 9;
                p.r[4] = p.r[2];
                p.r[5] = p.r16(p.r[19].wrapping_add(0x00000350)) as u32;
                p.r[6] = p.r[19].wrapping_add(0x00000364);
                p.r[7] = 0x00000000;
                p.r[2] = 0xFFFFFFFF;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800E391C;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800E5628; return;
            }
            0x800E391C => {
                cyc += 1;
                p.r[2] = p.r[16] & 0xFF;
                cur_pc = 0x800E3920;
            }
            0x800E3920 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x800E3970 } else { 0x800E3928 };
            }
            0x800E3928 => {
                cyc += 2;
                p.r[31] = 0x800E3930;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800E17DC; return;
            }
            0x800E3930 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000358)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 1707 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000006AA;
                cur_pc = if b_taken { 0x800E3968 } else { 0x800E394C };
            }
            0x800E394C => {
                cyc += 7;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000358)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < -1706 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFF956;
                cur_pc = if b_taken { 0x800E396C } else { 0x800E3968 };
            }
            0x800E3968 => {
                cyc += 1;
                p.w16(p.r[19].wrapping_add(0x00000358), p.r[2] as u16);
                cur_pc = 0x800E396C;
            }
            0x800E396C => {
                cyc += 1;
                p.r[4] = p.r[17];
                cur_pc = 0x800E3970;
            }
            0x800E3970 => {
                cyc += 10;
                p.r[7] = p.r16(p.r[19].wrapping_add(0x00000358)) as u32;
                p.r[5] = p.r[16] & 0xFF;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000034F)) as u32;
                p.r[6] = 0x00000000;
                p.r[7] = p.r[7] << 16;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[31] = 0x800E3998;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x800E4754; return;
            }
            0x800E3998 => {
                cyc += 2;
                p.w16(p.r[29].wrapping_add(0x00000018), 0u32 as u16);
                cur_pc = 0x800E3A70;
            }
            0x800E39A0 => {
                cyc += 18;
                p.w8(p.r[19].wrapping_add(0x00000005), p.r[2] as u8);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000354)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[20].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000352)) as u32;
                p.r[4] = p.r[17];
                p.r[16] = p.r[16] & 0xFF;
                p.w16(p.r[20].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[7] = p.r16(p.r[19].wrapping_add(0x00000358)) as u32;
                p.r[5] = p.r[16];
                p.r[6] = 0x00000001;
                p.r[2] = 0xFFFFFFFF;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[7] = p.r[7] << 16;
                p.r[31] = 0x800E39E8;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800E4754; return;
            }
            0x800E39E8 => {
                cyc += 3;
                p.r[4] = p.r[21];
                p.r[31] = 0x800E39F4;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x8011D280; return;
            }
            0x800E39F4 => {
                cyc += 11;
                p.r[4] = p.r[2];
                p.r[5] = p.r16(p.r[19].wrapping_add(0x00000350)) as u32;
                p.r[6] = p.r[19].wrapping_add(0x00000364);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000360)) as u32;
                p.r[7] = 0x00000000;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[31] = 0x800E3A20;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x800E5628; return;
            }
            0x800E3A20 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800E3A2C;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x800E46F4; return;
            }
            0x800E3A2C => {
                cyc += 17;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000350)) as u32;
                p.r[4] = 0x2AAA0000;
                p.r[4] = 0x2AAAAAAB;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.op_mult(p.r[2], p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 1) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = 0x0000001E;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[19].wrapping_add(0x0000000A), p.r[2] as u16);
                p.w16(p.r[29].wrapping_add(0x00000018), 0u32 as u16);
                cur_pc = 0x800E3A70;
            }
            0x800E3A70 => {
                cyc += 7;
                p.w16(p.r[29].wrapping_add(0x0000001A), 0u32 as u16);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000356)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[16] = p.r[29].wrapping_add(0x00000050);
                p.r[5] = p.r[16];
                p.r[31] = 0x800E3A8C;
                p.w16(p.r[29].wrapping_add(0x0000001C), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x800E3A8C => {
                cyc += 8;
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.r[2] = p.r16(p.r[20].wrapping_add(0x0000001A)) as u32;
                p.r[3] = p.r32(p.r[22].wrapping_add(0x000000B8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 14) as u32;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800E3AB0 } else { 0x800E3AAC }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e3aac(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E3AAC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E3AAC); return;
            }
            0x800E3AB0 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E3AC8 } else { 0x800E3ABC };
            }
            0x800E3ABC => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800E3AC8 } else { 0x800E3AC4 };
            }
            0x800E3AC4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E3AC4); return;
            }
            0x800E3AC8 => {
                cyc += 13;
                p.r[17] = p.lo;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000035A)) as u32;
                p.r[4] = p.r[16];
                p.r[5] = p.r[29].wrapping_add(0x00000020);
                p.r[6] = p.r[29].wrapping_add(0x00000030);
                p.w32(p.r[29].wrapping_add(0x00000028), 0u32);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[17] = p.r[17].wrapping_add(0x00000002);
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[31] = 0x800E3AFC;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x800E3AFC => {
                cyc += 25;
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000030));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[20].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[20].wrapping_add(0x00000024), p.r[2]);
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000038));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[20].wrapping_add(0x00000028), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), 0u32);
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000034F)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[3] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if p.r[3] < 0x00000006 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x800E3D60; return; }
                cur_pc = 0x800E3B60;
            }
            0x800E3B60 => {
                cyc += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFEB10));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800E3B78 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000001F)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_sub(p.r[17]);
                cur_pc = if b_taken { 0x800E3B90 } else { 0x800E3B88 };
            }
            0x800E3B88 => {
                cyc += 2;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                cur_pc = 0x800E3B94;
            }
            0x800E3B90 => {
                cyc += 1;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[17]);
                cur_pc = 0x800E3B94;
            }
            0x800E3B94 => {
                cyc += 10;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000054));
                                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000058));
                                p.w32(p.r[29].wrapping_add(0x00000044), p.r[2]);
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000042)) as u32;
                p.r[3] = p.r32(p.r[18].wrapping_add(0x0000005C));
                p.r[2] = p.r[2] << 16;
                p.cycles = cyc; p.pc = 0x800E3CCC; return;
            }
            0x800E3BBC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000001F)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_sub(p.r[17]);
                cur_pc = if b_taken { 0x800E3BD4 } else { 0x800E3BCC };
            }
            0x800E3BCC => {
                cyc += 2;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[17]);
                cur_pc = 0x800E3BD8;
            }
            0x800E3BD4 => {
                cyc += 1;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                cur_pc = 0x800E3BD8;
            }
            0x800E3BD8 => {
                cyc += 10;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000009C));
                                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000A0));
                                p.w32(p.r[29].wrapping_add(0x00000044), p.r[2]);
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000042)) as u32;
                p.r[3] = p.r32(p.r[18].wrapping_add(0x000000A4));
                p.r[2] = p.r[2] << 16;
                p.cycles = cyc; p.pc = 0x800E3CCC; return;
            }
            0x800E3C00 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[23].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E3C24 } else { 0x800E3C10 };
            }
            0x800E3C10 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.r[2] = p.r[2] << 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                cur_pc = 0x800E3C24;
            }
            0x800E3C24 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000001F)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_sub(p.r[17]);
                cur_pc = if b_taken { 0x800E3C3C } else { 0x800E3C34 };
            }
            0x800E3C34 => {
                cyc += 2;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[17]);
                cur_pc = 0x800E3C40;
            }
            0x800E3C3C => {
                cyc += 1;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                cur_pc = 0x800E3C40;
            }
            0x800E3C40 => {
                cyc += 10;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000012C));
                                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000130));
                                p.w32(p.r[29].wrapping_add(0x00000044), p.r[2]);
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000042)) as u32;
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000134));
                p.r[2] = p.r[2] << 16;
                p.cycles = cyc; p.pc = 0x800E3CCC; return;
            }
            0x800E3C68 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[23].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E3C8C } else { 0x800E3C78 };
            }
            0x800E3C78 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.r[2] = p.r[2] << 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                cur_pc = 0x800E3C8C;
            }
            0x800E3C8C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000001F)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_sub(p.r[17]);
                p.cycles = cyc; p.pc = if b_taken { 0x800E3CA4 } else { 0x800E3C9C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e3c9c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E3C9C => {
                cyc += 2;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                cur_pc = 0x800E3CA8;
            }
            0x800E3CA4 => {
                cyc += 1;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[17]);
                cur_pc = 0x800E3CA8;
            }
            0x800E3CA8 => {
                cyc += 9;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000E4));
                                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000E8));
                                p.w32(p.r[29].wrapping_add(0x00000044), p.r[2]);
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000042)) as u32;
                p.r[3] = p.r32(p.r[18].wrapping_add(0x000000EC));
                p.r[2] = p.r[2] << 16;
                cur_pc = 0x800E3CCC;
            }
            0x800E3CCC => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[3]);
                p.cycles = cyc; p.pc = 0x800E3ECC; return;
            }
            0x800E3CDC => {
                cyc += 33;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.r[2] = p.r[2] << 1;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000054));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x0000009C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000058));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x000000A0));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000005C));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x000000A4));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r16(p.r[22].wrapping_add(0x00000042)) as u32;
                p.r[4] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.cycles = cyc; p.pc = 0x800E3ECC; return;
            }
            0x800E3D60 => {
                cyc += 15;
                p.r[2] = p.r[17] << 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000040), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000044), 0u32);
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000046)) as u32;
                p.r[3] = p.r32(p.r[20].wrapping_add(0x00000028));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[3]);
                p.r[2] = p.r8(p.r[23].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E3ECC; return; }
                cur_pc = 0x800E3D9C;
            }
            0x800E3D9C => {
                cyc += 2;
                p.r[31] = 0x800E3DA4;
                p.r[16] = 0xFFFFFD80;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E3DA4 => {
                cyc += 5;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[16], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E3DBC } else { 0x800E3DB8 };
            }
            0x800E3DB8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E3DB8); return;
            }
            0x800E3DBC => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E3DD4 } else { 0x800E3DC8 };
            }
            0x800E3DC8 => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[1];
                cur_pc = if b_taken { 0x800E3DD4 } else { 0x800E3DD0 };
            }
            0x800E3DD0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E3DD0); return;
            }
            0x800E3DD4 => {
                cyc += 5;
                p.r[2] = p.lo;
                                p.w16(p.r[18].wrapping_add(0x0000002C), p.r[2] as u16);
                p.r[31] = 0x800E3DE8;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E3DE8 => {
                cyc += 5;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[16], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E3E00 } else { 0x800E3DFC };
            }
            0x800E3DFC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E3DFC); return;
            }
            0x800E3E00 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E3E18 } else { 0x800E3E0C };
            }
            0x800E3E0C => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[1];
                cur_pc = if b_taken { 0x800E3E18 } else { 0x800E3E14 };
            }
            0x800E3E14 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E3E14); return;
            }
            0x800E3E18 => {
                cyc += 5;
                p.r[2] = p.lo;
                                p.w16(p.r[18].wrapping_add(0x00000074), p.r[2] as u16);
                p.r[31] = 0x800E3E2C;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E3E2C => {
                cyc += 5;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[16], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E3E44 } else { 0x800E3E40 };
            }
            0x800E3E40 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E3E40); return;
            }
            0x800E3E44 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                if b_taken { p.cycles = cyc; p.pc = 0x800E3E5C; return; }
                cur_pc = 0x800E3E50;
            }
            0x800E3E50 => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[1];
                if b_taken { p.cycles = cyc; p.pc = 0x800E3E5C; return; }
                cur_pc = 0x800E3E58;
            }
            0x800E3E58 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E3E58); return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e3e5c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E3E5C => {
                cyc += 5;
                p.r[2] = p.lo;
                                p.w16(p.r[18].wrapping_add(0x000000BC), p.r[2] as u16);
                p.r[31] = 0x800E3E70;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E3E70 => {
                cyc += 5;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[16], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E3E88 } else { 0x800E3E84 };
            }
            0x800E3E84 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E3E84); return;
            }
            0x800E3E88 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E3EA0 } else { 0x800E3E94 };
            }
            0x800E3E94 => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[1];
                cur_pc = if b_taken { 0x800E3EA0 } else { 0x800E3E9C };
            }
            0x800E3E9C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E3E9C); return;
            }
            0x800E3EA0 => {
                cyc += 11;
                p.r[16] = p.lo;
                                p.w16(p.r[18].wrapping_add(0x00000104), p.r[16] as u16);
                p.r[2] = p.r16(p.r[20].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w16(p.r[20].wrapping_add(0x0000000A), p.r[3] as u16);
                cur_pc = 0x800E3ECC;
            }
            0x800E3ECC => {
                cyc += 6;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E3EE8 } else { 0x800E3EE4 };
            }
            0x800E3EE4 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800E3EE8;
            }
            0x800E3EE8 => {
                cyc += 10;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[20].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r[3] << 5;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r32(p.r[22].wrapping_add(0x000000B8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E3F14 } else { 0x800E3F10 };
            }
            0x800E3F10 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800E3F14;
            }
            0x800E3F14 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E3F2C } else { 0x800E3F20 };
            }
            0x800E3F20 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[22].wrapping_add(0x000000B8));
                cur_pc = 0x800E3F48;
            }
            0x800E3F2C => {
                cyc += 6;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E3F48 } else { 0x800E3F44 };
            }
            0x800E3F44 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800E3F48;
            }
            0x800E3F48 => {
                cyc += 3;
                p.op_div(p.r[4], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E3F58 } else { 0x800E3F54 };
            }
            0x800E3F54 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E3F54); return;
            }
            0x800E3F58 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E3F70 } else { 0x800E3F64 };
            }
            0x800E3F64 => {
                cyc += 2;
                let b_taken = p.r[4] != p.r[1];
                cur_pc = if b_taken { 0x800E3F70 } else { 0x800E3F6C };
            }
            0x800E3F6C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E3F6C); return;
            }
            0x800E3F70 => {
                cyc += 7;
                p.r[2] = p.lo;
                p.r[4] = p.r[20].wrapping_add(0x00000050);
                p.r[5] = p.r[29].wrapping_add(0x00000020);
                p.r[6] = p.r[29].wrapping_add(0x00000030);
                p.w16(p.r[19].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[31] = 0x800E3F8C;
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x800E3F8C => {
                cyc += 20;
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000030));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[20].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[20].wrapping_add(0x00000024), p.r[2]);
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000038));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[20].wrapping_add(0x00000028), p.r[2]);
                p.r[16] = p.r16(p.r[20].wrapping_add(0x0000001A)) as u32;
                                p.r[16] = p.r[16] << 16;
                p.r[31] = 0x800E3FDC;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E3FDC => {
                cyc += 18;
                p.r[4] = 0x51EB0000;
                p.r[4] = 0x51EB851F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.op_mult(p.r[3], p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000040);
                p.cycles = cyc; p.pc = if b_taken { 0x800E402C } else { 0x800E4024 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

