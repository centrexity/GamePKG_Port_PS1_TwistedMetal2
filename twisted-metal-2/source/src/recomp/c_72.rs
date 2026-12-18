// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8015D388 {
        if v_pc >= 0x8015C000 && v_pc <= 0x8015C1A8 { f_8015c000(p); return; }
        if v_pc >= 0x8015C1AC && v_pc <= 0x8015C3B8 { f_8015c1ac(p); return; }
        if v_pc >= 0x8015C3BC && v_pc <= 0x8015C6A4 { f_8015c3bc(p); return; }
        if v_pc >= 0x8015C6C4 && v_pc <= 0x8015C8D8 { f_8015c6c4(p); return; }
        if v_pc >= 0x8015C8E4 && v_pc <= 0x8015CBE0 { f_8015c8e4(p); return; }
        if v_pc >= 0x8015CBE8 && v_pc <= 0x8015CEA4 { f_8015cbe8(p); return; }
        if v_pc >= 0x8015CEC4 && v_pc <= 0x8015D084 { f_8015cec4(p); return; }
        if v_pc >= 0x8015D094 && v_pc <= 0x8015D36C { f_8015d094(p); return; }
    } else {
        if v_pc >= 0x8015D388 && v_pc <= 0x8015D5A4 { f_8015d388(p); return; }
        if v_pc >= 0x8015D5DC && v_pc <= 0x8015D76C { f_8015d5dc(p); return; }
        if v_pc >= 0x8015D774 && v_pc <= 0x8015D888 { f_8015d774(p); return; }
        if v_pc >= 0x8015D890 && v_pc <= 0x8015D950 { f_8015d890(p); return; }
        if v_pc >= 0x8015D95C && v_pc <= 0x8015DA7C { f_8015d95c(p); return; }
        if v_pc >= 0x8015DA80 && v_pc <= 0x8015DCD4 { f_8015da80(p); return; }
        if v_pc >= 0x8015DCD8 && v_pc <= 0x8015DE70 { f_8015dcd8(p); return; }
        if v_pc >= 0x8015DE74 && v_pc <= 0x8015DFF4 { f_8015de74(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_8015c000(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015C000 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015C000); return;
            }
            0x8015C004 => {
                cyc += 10;
                p.r[9] = p.lo;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000076)) as u32;
                                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_divu(p.r[2], p.r[13]);
                let b_taken = p.r[13] != 0u32;
                cur_pc = if b_taken { 0x8015C030 } else { 0x8015C02C };
            }
            0x8015C02C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015C02C); return;
            }
            0x8015C030 => {
                cyc += 8;
                p.r[10] = p.lo;
                p.r[4] = p.r[4] << 5;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.r[3] = p.r8(p.r[4].wrapping_add(0x00000003)) as u32;
                                p.r[2] = if p.r[3] < 0x00000040 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.op_mult(p.r[10], p.r[3]);
                cur_pc = if b_taken { 0x8015C078 } else { 0x8015C050 };
            }
            0x8015C050 => {
                cyc += 6;
                p.r[2] = p.lo;
                                                p.op_divu(p.r[2], p.r[12]);
                let b_taken = p.r[12] != 0u32;
                cur_pc = if b_taken { 0x8015C06C } else { 0x8015C068 };
            }
            0x8015C068 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015C068); return;
            }
            0x8015C06C => {
                cyc += 3;
                p.r[10] = p.lo;
                p.r[5] = p.r[9];
                cur_pc = 0x8015C0A0;
            }
            0x8015C078 => {
                cyc += 8;
                p.r[2] = p.r[13].wrapping_sub(p.r[3]);
                p.op_mult(p.r[9], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_divu(p.r[2], p.r[12]);
                let b_taken = p.r[12] != 0u32;
                cur_pc = if b_taken { 0x8015C09C } else { 0x8015C098 };
            }
            0x8015C098 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015C098); return;
            }
            0x8015C09C => {
                cyc += 1;
                p.r[5] = p.lo;
                cur_pc = 0x8015C0A0;
            }
            0x8015C0A0 => {
                cyc += 19;
                p.r[3] = p.r[11] & 0xFF;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53A8;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r16(p.r[1]) as i16 as i32) as u32;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6C778];
                p.r[2] = p.r[2] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000004)) as u32;
                                p.r[2] = if p.r[3] < 0x00000040 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.op_mult(p.r[10], p.r[3]);
                cur_pc = if b_taken { 0x8015C114 } else { 0x8015C0EC };
            }
            0x8015C0EC => {
                cyc += 6;
                p.r[2] = p.lo;
                                                p.op_divu(p.r[2], p.r[12]);
                let b_taken = p.r[12] != 0u32;
                cur_pc = if b_taken { 0x8015C108 } else { 0x8015C104 };
            }
            0x8015C104 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015C104); return;
            }
            0x8015C108 => {
                cyc += 3;
                p.r[10] = p.lo;
                p.r[2] = p.r[11] & 0xFF;
                cur_pc = 0x8015C140;
            }
            0x8015C114 => {
                cyc += 8;
                p.r[2] = p.r[13].wrapping_sub(p.r[3]);
                p.op_mult(p.r[5], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_divu(p.r[2], p.r[12]);
                let b_taken = p.r[12] != 0u32;
                cur_pc = if b_taken { 0x8015C138 } else { 0x8015C134 };
            }
            0x8015C134 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015C134); return;
            }
            0x8015C138 => {
                cyc += 2;
                p.r[5] = p.lo;
                p.r[2] = p.r[11] & 0xFF;
                cur_pc = 0x8015C140;
            }
            0x8015C140 => {
                cyc += 7;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[22] & 0xFF;
                p.r[2] = if p.r[3] < 0x00000040 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.op_mult(p.r[10], p.r[3]);
                cur_pc = if b_taken { 0x8015C184 } else { 0x8015C15C };
            }
            0x8015C15C => {
                cyc += 6;
                p.r[2] = p.lo;
                                                p.op_divu(p.r[2], p.r[12]);
                let b_taken = p.r[12] != 0u32;
                cur_pc = if b_taken { 0x8015C178 } else { 0x8015C174 };
            }
            0x8015C174 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015C174); return;
            }
            0x8015C178 => {
                cyc += 3;
                p.r[10] = p.lo;
                p.cycles = cyc; p.pc = 0x8015C1AC; return;
            }
            0x8015C184 => {
                cyc += 8;
                p.r[2] = p.r[13].wrapping_sub(p.r[3]);
                p.op_mult(p.r[5], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_divu(p.r[2], p.r[12]);
                let b_taken = p.r[12] != 0u32;
                cur_pc = if b_taken { 0x8015C1A8 } else { 0x8015C1A4 };
            }
            0x8015C1A4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015C1A4); return;
            }
            0x8015C1A8 => {
                cyc += 1;
                p.r[5] = p.lo;
                p.cycles = cyc; p.pc = 0x8015C1AC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015c1ac(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015C1AC => {
                cyc += 5;
                p.r[3] = 0x801B0000;
                p.r[3] = (p.ram[0x6AE4F] as i16 as i32) as u32;
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] != p.r[2];
                p.op_mult(p.r[5], p.r[5]);
                cur_pc = if b_taken { 0x8015C1DC } else { 0x8015C1C0 };
            }
            0x8015C1C0 => {
                cyc += 3;
                p.r[2] = if p.r[5] < p.r[10] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8015C1D4 } else { 0x8015C1CC };
            }
            0x8015C1CC => {
                cyc += 2;
                p.r[5] = p.r[10];
                cur_pc = 0x8015C1D8;
            }
            0x8015C1D4 => {
                cyc += 1;
                p.r[10] = p.r[5];
                cur_pc = 0x8015C1D8;
            }
            0x8015C1D8 => {
                cyc += 1;
                p.op_mult(p.r[5], p.r[5]);
                cur_pc = 0x8015C1DC;
            }
            0x8015C1DC => {
                cyc += 6;
                p.r[2] = p.lo;
                                p.r[3] = 0x00003FFF;
                p.op_divu(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x8015C1F8 } else { 0x8015C1F4 };
            }
            0x8015C1F4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015C1F4); return;
            }
            0x8015C1F8 => {
                cyc += 8;
                p.r[5] = p.lo;
                p.op_mult(p.r[10], p.r[10]);
                p.r[2] = p.lo;
                                                p.op_divu(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x8015C21C } else { 0x8015C218 };
            }
            0x8015C218 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015C218); return;
            }
            0x8015C21C => {
                cyc += 17;
                p.r[10] = p.lo;
                p.r[4] = p.r[11] & 0xFF;
                p.r[3] = p.r[4] << 4;
                p.r[2] = p.r[3].wrapping_add(p.r[16]);
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.w16(p.r[2], p.r[5] as u16);
                p.w16(p.r[3], p.r[10] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5380;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1]) as u32;
                p.r[21] = p.r[21].wrapping_add(0x00000001);
                p.r[2] = p.r[2] | 0x3;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5380;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1], p.r[2] as u8);
                cur_pc = 0x8015C260;
            }
            0x8015C260 => {
                cyc += 7;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6CB44] & 0xFF;
                p.r[11] = p.r[11].wrapping_add(0x00000001);
                p.r[2] = p.r[11] & 0xFF;
                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[11] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8015BE00; return; }
                cur_pc = 0x8015C27C;
            }
            0x8015C27C => {
                cyc += 12;
                p.r[2] = p.r[21];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015C2AC => {
                cyc += 24;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[30] = p.r[4];
                p.r[22] = p.r[5];
                p.r[19] = p.r[6];
                p.r[21] = p.r[7];
                p.r[3] = 0x00000001;
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[23] = p.r16(p.r[29].wrapping_add(0x00000048)) as u32;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6BAC4];
                p.r[18] = p.r[17];
                let b_taken = p.r[2] != p.r[3];
                p.r[20] = p.r[16];
                cur_pc = if b_taken { 0x8015C314 } else { 0x8015C30C };
            }
            0x8015C30C => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x8015C674; return;
            }
            0x8015C314 => {
                cyc += 7;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6BAC4, p.r[3]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x8015C330;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8015D334; return;
            }
            0x8015C330 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000021;
                if b_taken { p.cycles = cyc; p.pc = 0x8015C544; return; }
                cur_pc = 0x8015C338;
            }
            0x8015C338 => {
                cyc += 14;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CB59, 16, p.r[2] as u16);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB54, 16, p.r[21] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB54, 24, p.r[23] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB57, 0, p.r[19] as u8);
                p.r[2] = p.r[17] << 16;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[16] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[4] != p.r[3];
                p.r[2] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                cur_pc = if b_taken { 0x8015C38C } else { 0x8015C370 };
            }
            0x8015C370 => {
                cyc += 7;
                p.r[2] = 0x00000040;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB55, 8, p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB55, 0, p.r[18] as u8);
                p.cycles = cyc; p.pc = 0x8015C420; return;
            }
            0x8015C38C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 6;
                if b_taken { p.cycles = cyc; p.pc = 0x8015C3D8; return; }
                cur_pc = 0x8015C394;
            }
            0x8015C394 => {
                cyc += 3;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x8015C3A4 } else { 0x8015C3A0 };
            }
            0x8015C3A0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015C3A0); return;
            }
            0x8015C3A4 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8015C3BC; return; }
                cur_pc = 0x8015C3B0;
            }
            0x8015C3B0 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                if b_taken { p.cycles = cyc; p.pc = 0x8015C3BC; return; }
                cur_pc = 0x8015C3B8;
            }
            0x8015C3B8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015C3B8); return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015c3bc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015C3BC => {
                cyc += 7;
                p.r[2] = p.lo;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB55, 0, p.r[18] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB55, 8, p.r[2] as u8);
                cur_pc = 0x8015C420;
            }
            0x8015C3D8 => {
                cyc += 4;
                p.r[2] = p.r[4] << 6;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x8015C3EC } else { 0x8015C3E8 };
            }
            0x8015C3E8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015C3E8); return;
            }
            0x8015C3EC => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x8015C404 } else { 0x8015C3F8 };
            }
            0x8015C3F8 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x8015C404 } else { 0x8015C400 };
            }
            0x8015C400 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015C400); return;
            }
            0x8015C404 => {
                cyc += 7;
                p.r[2] = p.lo;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB55, 0, p.r[20] as u8);
                p.r[3] = 0x0000007F;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB55, 8, p.r[3] as u8);
                cur_pc = 0x8015C420;
            }
            0x8015C420 => {
                cyc += 48;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6C778];
                p.r[2] = p.r[22] << 16;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB56, 16, p.r[3] as u8);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000004)) as u32;
                                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB56, 24, p.r[3] as u8);
                p.r[2] = p.r8(p.r[2]) as u32;
                p.r[3] = 0x801B0000;
                p.r[3] = (p.ram[0x6CB55] >> 24) & 0xFF;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB54, 0, p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CB57] & 0xFF;
                p.r[4] = 0x801B0000;
                p.r[4] = p.ram[0x6CAC7];
                p.r[3] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = p.r8(p.r[2]) as u32;
                                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB57, 24, p.r[3] as u8);
                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000016)) as u32;
                                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CB5A, 0, p.r[4] as u16);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000002)) as u32;
                                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB57, 8, p.r[3] as u8);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000003)) as u32;
                                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB57, 16, p.r[3] as u8);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000004)) as u32;
                                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB58, 0, p.r[3] as u8);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000005)) as u32;
                                cur_pc = 0x8015C4E0;
            }
            0x8015C4E0 => {
                cyc += 17;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB58, 8, p.r[3] as u8);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB59, 0, p.r[3] as u8);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000006)) as u32;
                                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB58, 16, p.r[3] as u8);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000007)) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB58, 24, p.r[2] as u8);
                let b_taken = p.r[4] == 0u32;
                cur_pc = if b_taken { 0x8015C544 } else { 0x8015C524 };
            }
            0x8015C524 => {
                cyc += 2;
                p.r[31] = 0x8015C52C;
                p.cycles = cyc; p.pc = 0x80158400; return;
            }
            0x8015C52C => {
                cyc += 6;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6CB44] & 0xFF;
                p.r[17] = p.r[2] & 0xFF;
                p.r[16] = p.r[17];
                let b_taken = p.r[16] != p.r[3];
                p.r[2] = p.r[16] << 1;
                cur_pc = if b_taken { 0x8015C554 } else { 0x8015C544 };
            }
            0x8015C544 => {
                cyc += 4;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6BAC4, 0u32);
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x8015C674;
            }
            0x8015C554 => {
                cyc += 48;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CB5A, 16, p.r[17] as u16);
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x00000021;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53A6;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[3] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53AE;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[30] as u16);
                p.r[3] = 0x801B0000;
                p.r[3] = (p.ram[0x6CB55] >> 24) & 0xFF;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53AA;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[22] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53A8;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[3] as u16);
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6CB5A] & 0xFFFF;
                                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5398;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[3] as u16);
                p.r[4] = 0x801B0000;
                p.r[4] = p.ram[0x6CB57] & 0xFF;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53A4;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[21] as u16);
                p.r[3] = 0x00000001;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53B3;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1], p.r[3] as u8);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A539A;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], 0u32 as u16);
                p.r[1] = 0x801A0000;
                cur_pc = 0x8015C614;
            }
            0x8015C614 => {
                cyc += 5;
                p.r[1] = p.r[1].wrapping_add(0x000053AC);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[4] as u16);
                p.r[31] = 0x8015C628;
                p.cycles = cyc; p.pc = 0x80158D1C; return;
            }
            0x8015C628 => {
                cyc += 5;
                p.r[3] = 0x801B0000;
                p.r[3] = (p.ram[0x6CB5A] as i16 as i32) as u32;
                p.r[2] = 0x000000FF;
                let b_taken = p.r[3] != p.r[2];
                p.r[4] = p.r[21] << 16;
                cur_pc = if b_taken { 0x8015C64C } else { 0x8015C63C };
            }
            0x8015C63C => {
                cyc += 2;
                p.r[31] = 0x8015C644;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80158F54; return;
            }
            0x8015C644 => {
                cyc += 2;
                cur_pc = 0x8015C668;
            }
            0x8015C64C => {
                cyc += 4;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[23] << 16;
                p.r[31] = 0x8015C65C;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x801596EC; return;
            }
            0x8015C65C => {
                cyc += 3;
                p.r[4] = 0x00000001;
                p.r[31] = 0x8015C668;
                p.r[5] = p.r[2] & 0xFFFF;
                p.cycles = cyc; p.pc = 0x801586A4; return;
            }
            0x8015C668 => {
                cyc += 3;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6BAC4, 0u32);
                p.r[2] = p.r[17];
                cur_pc = 0x8015C674;
            }
            0x8015C674 => {
                cyc += 12;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015C6A4 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6BAC4];
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] == p.r[3];
                p.r[9] = p.r[4];
                p.cycles = cyc; p.pc = if b_taken { 0x8015C7BC } else { 0x8015C6C4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015c6c4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015C6C4 => {
                cyc += 6;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6BAC4, p.r[3]);
                p.r[2] = p.r[9] & 0xFFFF;
                p.r[2] = if p.r[2] < 0x00000018 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 16;
                cur_pc = if b_taken { 0x8015C7B4 } else { 0x8015C6DC };
            }
            0x8015C6DC => {
                cyc += 14;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[8] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53AE;
                p.r[1] = p.r[1].wrapping_add(p.r[8]);
                p.r[3] = (p.r16(p.r[1]) as i16 as i32) as u32;
                p.r[2] = p.r[5] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = p.r[6] << 16;
                cur_pc = if b_taken { 0x8015C7B4 } else { 0x8015C714 };
            }
            0x8015C714 => {
                cyc += 7;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53AA;
                p.r[1] = p.r[1].wrapping_add(p.r[8]);
                p.r[3] = (p.r16(p.r[1]) as i16 as i32) as u32;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = p.r[7] << 16;
                cur_pc = if b_taken { 0x8015C7B4 } else { 0x8015C730 };
            }
            0x8015C730 => {
                cyc += 7;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53AC;
                p.r[1] = p.r[1].wrapping_add(p.r[8]);
                p.r[3] = (p.r16(p.r[1]) as i16 as i32) as u32;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = p.r[10] << 16;
                cur_pc = if b_taken { 0x8015C7B4 } else { 0x8015C74C };
            }
            0x8015C74C => {
                cyc += 7;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53A4;
                p.r[1] = p.r[1].wrapping_add(p.r[8]);
                p.r[3] = (p.r16(p.r[1]) as i16 as i32) as u32;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0x000000FF;
                cur_pc = if b_taken { 0x8015C7B4 } else { 0x8015C768 };
            }
            0x8015C768 => {
                cyc += 7;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5398;
                p.r[1] = p.r[1].wrapping_add(p.r[8]);
                p.r[3] = (p.r16(p.r[1]) as i16 as i32) as u32;
                                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x8015C794 } else { 0x8015C784 };
            }
            0x8015C784 => {
                cyc += 2;
                p.r[31] = 0x8015C78C;
                p.cycles = cyc; p.pc = 0x801595E4; return;
            }
            0x8015C78C => {
                cyc += 2;
                cur_pc = 0x8015C7A4;
            }
            0x8015C794 => {
                cyc += 4;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CB5A, 16, p.r[9] as u16);
                p.r[31] = 0x8015C7A4;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80158B90; return;
            }
            0x8015C7A4 => {
                cyc += 4;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6BAC4, 0u32);
                p.r[2] = 0x00000000;
                cur_pc = 0x8015C7C0;
            }
            0x8015C7B4 => {
                cyc += 2;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6BAC4, 0u32);
                cur_pc = 0x8015C7BC;
            }
            0x8015C7BC => {
                cyc += 1;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x8015C7C0;
            }
            0x8015C7C0 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015C7D0 => {
                cyc += 25;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[20] = p.r[4];
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[5] as u16);
                p.r[23] = p.r[6];
                p.r[19] = p.r[7];
                p.r[3] = 0x00000001;
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[21] = p.r16(p.r[29].wrapping_add(0x00000050)) as u32;
                p.r[30] = p.r16(p.r[29].wrapping_add(0x00000054)) as u32;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6BAC4];
                p.r[18] = p.r[17];
                let b_taken = p.r[2] != p.r[3];
                p.r[22] = p.r[16];
                cur_pc = if b_taken { 0x8015C83C } else { 0x8015C834 };
            }
            0x8015C834 => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x8015CB98; return;
            }
            0x8015C83C => {
                cyc += 6;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6BAC4, p.r[3]);
                p.r[2] = p.r[20] & 0xFFFF;
                p.r[2] = if p.r[2] < 0x00000018 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[5] << 16;
                if b_taken { p.cycles = cyc; p.pc = 0x8015CA54; return; }
                cur_pc = 0x8015C854;
            }
            0x8015C854 => {
                cyc += 4;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[6] << 16;
                p.r[31] = 0x8015C864;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8015D334; return;
            }
            0x8015C864 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000021;
                if b_taken { p.cycles = cyc; p.pc = 0x8015CA54; return; }
                cur_pc = 0x8015C86C;
            }
            0x8015C86C => {
                cyc += 14;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CB59, 16, p.r[2] as u16);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB54, 16, p.r[21] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB54, 24, p.r[30] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB57, 0, p.r[19] as u8);
                p.r[2] = p.r[17] << 16;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[16] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[4] != p.r[3];
                p.r[2] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                cur_pc = if b_taken { 0x8015C8C0 } else { 0x8015C8A4 };
            }
            0x8015C8A4 => {
                cyc += 7;
                p.r[2] = 0x00000040;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB55, 8, p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB55, 0, p.r[18] as u8);
                p.cycles = cyc; p.pc = 0x8015C954; return;
            }
            0x8015C8C0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 6;
                if b_taken { p.cycles = cyc; p.pc = 0x8015C90C; return; }
                cur_pc = 0x8015C8C8;
            }
            0x8015C8C8 => {
                cyc += 3;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x8015C8D8 } else { 0x8015C8D4 };
            }
            0x8015C8D4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015C8D4); return;
            }
            0x8015C8D8 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.cycles = cyc; p.pc = if b_taken { 0x8015C8F0 } else { 0x8015C8E4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015c8e4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015C8E4 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x8015C8F0 } else { 0x8015C8EC };
            }
            0x8015C8EC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015C8EC); return;
            }
            0x8015C8F0 => {
                cyc += 7;
                p.r[2] = p.lo;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB55, 0, p.r[18] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB55, 8, p.r[2] as u8);
                cur_pc = 0x8015C954;
            }
            0x8015C90C => {
                cyc += 4;
                p.r[2] = p.r[4] << 6;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x8015C920 } else { 0x8015C91C };
            }
            0x8015C91C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015C91C); return;
            }
            0x8015C920 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x8015C938 } else { 0x8015C92C };
            }
            0x8015C92C => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x8015C938 } else { 0x8015C934 };
            }
            0x8015C934 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015C934); return;
            }
            0x8015C938 => {
                cyc += 7;
                p.r[2] = p.lo;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB55, 0, p.r[22] as u8);
                p.r[3] = 0x0000007F;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB55, 8, p.r[3] as u8);
                cur_pc = 0x8015C954;
            }
            0x8015C954 => {
                cyc += 48;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6C778];
                p.r[2] = p.r[23] << 16;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB56, 16, p.r[3] as u8);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000004)) as u32;
                                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB56, 24, p.r[3] as u8);
                p.r[2] = p.r8(p.r[2]) as u32;
                p.r[3] = 0x801B0000;
                p.r[3] = (p.ram[0x6CB55] >> 24) & 0xFF;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB54, 0, p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CB57] & 0xFF;
                p.r[4] = 0x801B0000;
                p.r[4] = p.ram[0x6CAC7];
                p.r[3] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = p.r8(p.r[2]) as u32;
                                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB57, 24, p.r[3] as u8);
                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000016)) as u32;
                                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CB5A, 0, p.r[4] as u16);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000002)) as u32;
                                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB57, 8, p.r[3] as u8);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000003)) as u32;
                                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB57, 16, p.r[3] as u8);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000004)) as u32;
                                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB58, 0, p.r[3] as u8);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000005)) as u32;
                                cur_pc = 0x8015CA14;
            }
            0x8015CA14 => {
                cyc += 16;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB58, 8, p.r[3] as u8);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB59, 0, p.r[3] as u8);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000006)) as u32;
                                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB58, 16, p.r[3] as u8);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000007)) as u32;
                                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB58, 24, p.r[2] as u8);
                let b_taken = p.r[4] != 0u32;
                p.r[2] = p.r[20] << 16;
                cur_pc = if b_taken { 0x8015CA64 } else { 0x8015CA54 };
            }
            0x8015CA54 => {
                cyc += 4;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6BAC4, 0u32);
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x8015CB98;
            }
            0x8015CA64 => {
                cyc += 48;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CB5A, 16, p.r[20] as u16);
                p.r[16] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[16] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x00000021;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53A6;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[3] as u16);
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000010)) as u32;
                                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53AE;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[8] as u16);
                p.r[3] = 0x801B0000;
                p.r[3] = (p.ram[0x6CB55] >> 24) & 0xFF;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53AA;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[23] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53A8;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[3] as u16);
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6CB5A] & 0xFFFF;
                                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5398;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[3] as u16);
                p.r[4] = 0x801B0000;
                p.r[4] = p.ram[0x6CB57] & 0xFF;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53A4;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[21] as u16);
                p.r[3] = 0x00000001;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53B3;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1], p.r[3] as u8);
                p.r[1] = 0x801A0000;
                cur_pc = 0x8015CB24;
            }
            0x8015CB24 => {
                cyc += 9;
                p.r[1] = p.r[1].wrapping_add(0x0000539A);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53AC;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[4] as u16);
                p.r[31] = 0x8015CB48;
                p.cycles = cyc; p.pc = 0x80158D1C; return;
            }
            0x8015CB48 => {
                cyc += 5;
                p.r[3] = 0x801B0000;
                p.r[3] = (p.ram[0x6CB5A] as i16 as i32) as u32;
                p.r[2] = 0x000000FF;
                let b_taken = p.r[3] != p.r[2];
                p.r[4] = p.r[21] << 16;
                cur_pc = if b_taken { 0x8015CB6C } else { 0x8015CB5C };
            }
            0x8015CB5C => {
                cyc += 2;
                p.r[31] = 0x8015CB64;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80158F54; return;
            }
            0x8015CB64 => {
                cyc += 2;
                cur_pc = 0x8015CB88;
            }
            0x8015CB6C => {
                cyc += 4;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[30] << 16;
                p.r[31] = 0x8015CB7C;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x801596EC; return;
            }
            0x8015CB7C => {
                cyc += 3;
                p.r[4] = 0x00000001;
                p.r[31] = 0x8015CB88;
                p.r[5] = p.r[2] & 0xFFFF;
                p.cycles = cyc; p.pc = 0x801586A4; return;
            }
            0x8015CB88 => {
                cyc += 4;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6BAC4, 0u32);
                p.r[2] = p.r[20] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                cur_pc = 0x8015CB98;
            }
            0x8015CB98 => {
                cyc += 12;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015CBC8 => {
                cyc += 6;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6BAC4];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] != p.r[3];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                if b_taken { p.cycles = cyc; p.pc = 0x8015CBE8; return; }
                cur_pc = 0x8015CBE0;
            }
            0x8015CBE0 => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x8015CC2C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015cbe8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015CBE8 => {
                cyc += 6;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6BAC4, p.r[3]);
                p.r[2] = p.r[4] & 0xFFFF;
                p.r[2] = if p.r[2] < 0x00000018 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x8015CC10 } else { 0x8015CC00 };
            }
            0x8015CC00 => {
                cyc += 4;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6BAC4, 0u32);
                cur_pc = 0x8015CC2C;
            }
            0x8015CC10 => {
                cyc += 4;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CB5A, 16, p.r[4] as u16);
                p.r[31] = 0x8015CC20;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80158B90; return;
            }
            0x8015CC20 => {
                cyc += 3;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6BAC4, 0u32);
                p.r[2] = 0x00000000;
                cur_pc = 0x8015CC2C;
            }
            0x8015CC2C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015CC3C => {
                cyc += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[19] = p.r[4];
                p.r[18] = p.r[5] << 16;
                p.r[18] = ((p.r[18] as i32) >> 16) as u32;
                p.r[4] = p.r[18];
                p.r[17] = p.r[6] << 16;
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[17] = ((p.r[17] as i32) >> 16) as u32;
                p.r[31] = 0x8015CC78;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x8015D334; return;
            }
            0x8015CC78 => {
                cyc += 12;
                p.r[2] = 0x00000021;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CB59, 16, p.r[2] as u16);
                p.r[19] = p.r[19] << 16;
                p.r[4] = ((p.r[19] as i32) >> 16) as u32;
                p.r[5] = 0x00000021;
                p.r[6] = p.r[18];
                p.r[7] = p.r[17];
                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.r[31] = 0x8015CCA8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x8015AA28; return;
            }
            0x8015CCA8 => {
                cyc += 10;
                p.r[2] = p.r[2] << 16;
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015CCD0 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[18] = p.r[4];
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[2] = p.r[18] & 0xFFFF;
                p.r[2] = if p.r[2] < 0x00000018 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 16;
                cur_pc = if b_taken { 0x8015CE0C } else { 0x8015CD08 };
            }
            0x8015CD08 => {
                cyc += 14;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[17] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[16] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53AE;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = (p.r16(p.r[1]) as i16 as i32) as u32;
                p.r[2] = p.r[5] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[4] != p.r[2];
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x8015CE10 } else { 0x8015CD40 };
            }
            0x8015CD40 => {
                cyc += 8;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53AA;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[5] = (p.r16(p.r[1]) as i16 as i32) as u32;
                p.r[2] = p.r[6] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[5] != p.r[2];
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x8015CE10 } else { 0x8015CD60 };
            }
            0x8015CD60 => {
                cyc += 8;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53A4;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = (p.r16(p.r[1]) as i16 as i32) as u32;
                p.r[2] = p.r[7] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x8015CE0C } else { 0x8015CD80 };
            }
            0x8015CD80 => {
                cyc += 2;
                p.r[31] = 0x8015CD88;
                p.cycles = cyc; p.pc = 0x8015D334; return;
            }
            0x8015CD88 => {
                cyc += 16;
                p.r[2] = 0x00000021;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CB59, 16, p.r[2] as u16);
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CB5A, 16, p.r[18] as u16);
                p.r[4] = p.r[19] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53AC;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1]) as u32;
                p.r[5] = p.r[20] << 16;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB57, 0, p.r[2] as u8);
                p.r[31] = 0x8015CDC8;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x801596EC; return;
            }
            0x8015CDC8 => {
                cyc += 17;
                p.r[3] = p.r[17] << 4;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5204;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1], p.r[2] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5380;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = p.r8(p.r[1]) as u32;
                                p.r[3] = p.r[3] | 0x4;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5380;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w8(p.r[1], p.r[3] as u8);
                p.r[2] = 0x00000000;
                cur_pc = 0x8015CE10;
            }
            0x8015CE0C => {
                cyc += 1;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x8015CE10;
            }
            0x8015CE10 => {
                cyc += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015CE30 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.r[9] = p.r16(p.r[29].wrapping_add(0x00000018)) as u32;
                p.r[10] = p.r16(p.r[29].wrapping_add(0x0000001C)) as u32;
                p.r[2] = p.r[4] & 0xFFFF;
                p.r[2] = if p.r[2] < 0x00000018 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 16;
                if b_taken { p.cycles = cyc; p.pc = 0x8015CF14; return; }
                cur_pc = 0x8015CE4C;
            }
            0x8015CE4C => {
                cyc += 14;
                p.r[8] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[8] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[8]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[8]);
                p.r[4] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53AE;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = (p.r16(p.r[1]) as i16 as i32) as u32;
                p.r[2] = p.r[5] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0xFFFFFFFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8015CF18; return; }
                cur_pc = 0x8015CE84;
            }
            0x8015CE84 => {
                cyc += 8;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53AA;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = (p.r16(p.r[1]) as i16 as i32) as u32;
                p.r[2] = p.r[6] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0xFFFFFFFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8015CF18; return; }
                cur_pc = 0x8015CEA4;
            }
            0x8015CEA4 => {
                cyc += 8;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53A4;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = (p.r16(p.r[1]) as i16 as i32) as u32;
                p.r[2] = p.r[7] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = p.r[8] << 4;
                p.cycles = cyc; p.pc = if b_taken { 0x8015CF14 } else { 0x8015CEC4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015cec4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015CEC4 => {
                cyc += 20;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5208;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[9] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A520A;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[10] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5380;
                p.r[1] = p.r[1].wrapping_add(p.r[8]);
                p.r[3] = p.r8(p.r[1]) as u32;
                                p.r[3] = p.r[3] | 0x30;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5380;
                p.r[1] = p.r[1].wrapping_add(p.r[8]);
                p.w8(p.r[1], p.r[3] as u8);
                p.r[2] = 0x00000000;
                cur_pc = 0x8015CF18;
            }
            0x8015CF14 => {
                cyc += 1;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x8015CF18;
            }
            0x8015CF18 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015CF20 => {
                cyc += 4;
                p.r[2] = p.r[4] & 0xFFFF;
                p.r[2] = if p.r[2] < 0x00000018 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[4] << 16;
                cur_pc = if b_taken { 0x8015CF38 } else { 0x8015CF30 };
            }
            0x8015CF30 => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x8015CF70;
            }
            0x8015CF38 => {
                cyc += 14;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5FC13];
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[2]) as u32;
                                p.w16(p.r[5], p.r[2] as u16);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5FC13];
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r16(p.r[3].wrapping_add(0x00000002)) as u32;
                p.r[2] = 0x00000000;
                p.w16(p.r[6], p.r[3] as u16);
                cur_pc = 0x8015CF70;
            }
            0x8015CF70 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015CF78 => {
                cyc += 4;
                p.r[2] = p.r[4] & 0xFFFF;
                p.r[2] = if p.r[2] < 0x00000018 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                cur_pc = if b_taken { 0x8015CF90 } else { 0x8015CF88 };
            }
            0x8015CF88 => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x8015CFE4;
            }
            0x8015CF90 => {
                cyc += 21;
                p.r[3] = p.r[4] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 4;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5202;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[6] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5380;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[4] = p.r8(p.r[1]) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5200;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[5] as u16);
                p.r[2] = 0x00000000;
                p.r[4] = p.r[4] | 0x3;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5380;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1], p.r[4] as u8);
                cur_pc = 0x8015CFE4;
            }
            0x8015CFE4 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015CFEC => {
                cyc += 4;
                p.r[2] = p.r[4] & 0xFFFF;
                p.r[2] = if p.r[2] < 0x00000018 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = p.r[5];
                cur_pc = if b_taken { 0x8015D004 } else { 0x8015CFFC };
            }
            0x8015CFFC => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x8015D094; return;
            }
            0x8015D004 => {
                cyc += 10;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5FC13];
                p.r[2] = p.r[4] << 16;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[5] = (p.r16(p.r[2]) as i16 as i32) as u32;
                p.r[4] = 0x00000081;
                p.op_div(p.r[5], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x8015D030 } else { 0x8015D02C };
            }
            0x8015D02C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015D02C); return;
            }
            0x8015D030 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x8015D048 } else { 0x8015D03C };
            }
            0x8015D03C => {
                cyc += 2;
                let b_taken = p.r[5] != p.r[1];
                cur_pc = if b_taken { 0x8015D048 } else { 0x8015D044 };
            }
            0x8015D044 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015D044); return;
            }
            0x8015D048 => {
                cyc += 8;
                p.r[5] = p.lo;
                p.r[3] = p.r16(p.r[2].wrapping_add(0x00000002)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_div(p.r[3], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x8015D06C } else { 0x8015D068 };
            }
            0x8015D068 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015D068); return;
            }
            0x8015D06C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x8015D084 } else { 0x8015D078 };
            }
            0x8015D078 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x8015D084 } else { 0x8015D080 };
            }
            0x8015D080 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015D080); return;
            }
            0x8015D084 => {
                cyc += 4;
                p.r[3] = p.lo;
                p.r[2] = 0x00000000;
                p.w16(p.r[7], p.r[5] as u16);
                p.w16(p.r[6], p.r[3] as u16);
                p.cycles = cyc; p.pc = 0x8015D094; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015d094(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015D094 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015D09C => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.r[2] = p.r[4] & 0xFFFF;
                p.r[2] = if p.r[2] < 0x00000018 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = p.r[5];
                cur_pc = if b_taken { 0x8015D0B8 } else { 0x8015D0B0 };
            }
            0x8015D0B0 => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x8015D12C;
            }
            0x8015D0B8 => {
                cyc += 29;
                p.r[2] = p.r[6] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 7;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[5] = p.r[4] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[6] = p.r[5] << 4;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5202;
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.w16(p.r[1], p.r[3] as u16);
                p.r[3] = p.r[7] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5380;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[4] = p.r8(p.r[1]) as u32;
                p.r[2] = p.r[3] << 7;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5200;
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.w16(p.r[1], p.r[2] as u16);
                p.r[2] = 0x00000000;
                p.r[4] = p.r[4] | 0x3;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5380;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w8(p.r[1], p.r[4] as u8);
                cur_pc = 0x8015D12C;
            }
            0x8015D12C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015D134 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = p.r[4] & 0xFFFF;
                p.r[2] = if p.r[2] < 0x00000018 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                cur_pc = if b_taken { 0x8015D150 } else { 0x8015D148 };
            }
            0x8015D148 => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x8015D178;
            }
            0x8015D150 => {
                cyc += 9;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[6] = p.r[6] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.r[7] = p.r[7] << 16;
                p.r[31] = 0x8015D174;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80159A24; return;
            }
            0x8015D174 => {
                cyc += 1;
                p.r[2] = 0x00000000;
                cur_pc = 0x8015D178;
            }
            0x8015D178 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015D188 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = p.r[4] & 0xFFFF;
                p.r[2] = if p.r[2] < 0x00000018 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                cur_pc = if b_taken { 0x8015D1A4 } else { 0x8015D19C };
            }
            0x8015D19C => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x8015D1CC;
            }
            0x8015D1A4 => {
                cyc += 9;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[6] = p.r[6] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.r[7] = p.r[7] << 16;
                p.r[31] = 0x8015D1C8;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80159FC8; return;
            }
            0x8015D1C8 => {
                cyc += 1;
                p.r[2] = 0x00000000;
                cur_pc = 0x8015D1CC;
            }
            0x8015D1CC => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015D1DC => {
                cyc += 8;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CB44] & 0xFF;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                let b_taken = p.r[2] == 0u32;
                p.r[16] = 0x00000000;
                cur_pc = if b_taken { 0x8015D320 } else { 0x8015D1FC };
            }
            0x8015D1FC => {
                cyc += 2;
                p.r[17] = 0x000000FF;
                p.r[4] = p.r[16] << 16;
                cur_pc = 0x8015D204;
            }
            0x8015D204 => {
                cyc += 48;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x00000018;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A539A;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[3] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5398;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[17] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53B3;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1], 0u32 as u8);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A539C;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A539E;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53A6;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[17] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53A8;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53AA;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53AC;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[17] as u16);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5FC13];
                p.r[4] = p.r[4] << 19;
                p.r[4] = ((p.r[4] as i32) >> 15) as u32;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                cur_pc = 0x8015D2C4;
            }
            0x8015D2C4 => {
                cyc += 14;
                p.w16(p.r[4], 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000002), 0u32 as u16);
                p.r[2] = 0x00000200;
                p.w16(p.r[4].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[2] = 0x00001000;
                p.w16(p.r[4].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = 0x000080FF;
                p.w16(p.r[4].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0x00004000;
                p.w16(p.r[4].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CB5A, 16, p.r[16] as u16);
                p.r[31] = 0x8015D2FC;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80158B90; return;
            }
            0x8015D2FC => {
                cyc += 9;
                p.r[2] = p.r[16].wrapping_add(0x00000001);
                p.r[16] = p.r[2];
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6CB44] & 0xFF;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16] << 16;
                cur_pc = if b_taken { 0x8015D204 } else { 0x8015D320 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015D320 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015D334 => {
                cyc += 5;
                p.r[6] = p.r[4];
                p.r[2] = p.r[6] & 0xFFFF;
                p.r[2] = if p.r[2] < 0x00000010 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[7] = p.r[5];
                if b_taken { p.cycles = cyc; p.pc = 0x8015D388; return; }
                cur_pc = 0x8015D348;
            }
            0x8015D348 => {
                cyc += 9;
                p.r[2] = p.r[4] << 16;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = 0x801B2D70;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r8(p.r[1]) as u32;
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0xFFFFFFFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8015D400; return; }
                cur_pc = 0x8015D36C;
            }
            0x8015D36C => {
                cyc += 7;
                p.r[2] = 0x801B0000;
                p.r[2] = (p.ram[0x6C72D] as i16 as i32) as u32;
                p.r[3] = p.r[5] << 16;
                p.r[5] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = if (p.r[5] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[4] << 2;
                p.cycles = cyc; p.pc = if b_taken { 0x8015D390 } else { 0x8015D388 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015d388(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015D388 => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x8015D400;
            }
            0x8015D390 => {
                cyc += 28;
                p.r[1] = 0x801B0000;
                p.r[1] = 0x801AB88C;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1]);
                p.r[1] = 0x801B0000;
                p.r[1] = 0x801AB848;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[1]);
                p.r[1] = 0x801B0000;
                p.r[1] = 0x801AB8D4;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1]);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB54, 8, p.r[6] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB55, 16, p.r[7] as u8);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CAC4, p.r[3]);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6C778, p.r[4]);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CAC7, p.r[2]);
                p.r[2] = p.r[5] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[2] = 0x00000000;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB55, 24, p.r[3] as u8);
                cur_pc = 0x8015D400;
            }
            0x8015D400 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015D408 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8015D418;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80147C20; return;
            }
            0x8015D418 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015D428 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F965];
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] != p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                cur_pc = if b_taken { 0x8015D494 } else { 0x8015D440 };
            }
            0x8015D440 => {
                cyc += 4;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F965, 0u32);
                p.r[31] = 0x8015D450;
                p.cycles = cyc; p.pc = 0x80145E80; return;
            }
            0x8015D450 => {
                cyc += 7;
                p.r[4] = 0x00000000;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F844, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F845, 0u32);
                p.r[31] = 0x8015D46C;
                p.cycles = cyc; p.pc = 0x80147D68; return;
            }
            0x8015D46C => {
                cyc += 4;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F864];
                p.r[31] = 0x8015D47C;
                p.cycles = cyc; p.pc = 0x80155424; return;
            }
            0x8015D47C => {
                cyc += 4;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F864];
                p.r[31] = 0x8015D48C;
                p.cycles = cyc; p.pc = 0x80155434; return;
            }
            0x8015D48C => {
                cyc += 2;
                p.r[31] = 0x8015D494;
                p.cycles = cyc; p.pc = 0x80145E90; return;
            }
            0x8015D494 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015D4A4 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8015D4B4;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80147C20; return;
            }
            0x8015D4B4 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015D4C4 => {
                cyc += 3;
                p.r[2] = p.r[4];
                let b_taken = (p.r[2] as i32) > 0;
                p.r[3] = 0x40000000;
                cur_pc = if b_taken { 0x8015D4D8 } else { 0x8015D4D0 };
            }
            0x8015D4D0 => {
                cyc += 2;
                p.r[2] = 0x00000000;
                cur_pc = 0x8015D510;
            }
            0x8015D4D8 => {
                cyc += 14;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F840];
                p.r[3] = p.r[3] | 0x1010;
                p.w32(p.r[5], p.r[3]);
                p.r[3] = 0x00010000;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F968, p.r[5]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F967, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F966, p.r[2]);
                p.r[3] = p.r[3] << (p.r[4] & 31);
                p.r[3] = p.r[3].wrapping_add(0xFFFFEFF0);
                p.w32(p.r[5].wrapping_add(0x00000004), p.r[3]);
                cur_pc = 0x8015D510;
            }
            0x8015D510 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015D518 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[6] = 0x000000CA;
                p.r[31] = 0x8015D52C;
                p.r[7] = 0x000000CB;
                p.cycles = cyc; p.pc = 0x8015D53C; return;
            }
            0x8015D52C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015D53C => {
                cyc += 12;
                p.r[7] = p.r[7] << 1;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F837];
                p.r[6] = p.r[6] << 1;
                p.r[7] = p.r[7].wrapping_add(p.r[3]);
                p.r[6] = p.r[6].wrapping_add(p.r[3]);
                p.r[2] = p.r16(p.r[7]) as u32;
                p.r[3] = p.r16(p.r[6]) as u32;
                p.r[2] = p.r[2] & 0xFF;
                p.r[2] = p.r[2] << 16;
                let b_taken = p.r[4] == 0u32;
                p.r[8] = p.r[3] | p.r[2];
                cur_pc = if b_taken { 0x8015D5A4 } else { 0x8015D56C };
            }
            0x8015D56C => {
                cyc += 3;
                p.r[2] = 0x00000001;
                let b_taken = p.r[4] != p.r[2];
                p.r[3] = 0x00FF0000;
                if b_taken { p.cycles = cyc; p.pc = 0x8015D5E0; return; }
                cur_pc = 0x8015D578;
            }
            0x8015D578 => {
                cyc += 11;
                p.r[3] = p.r[3] | 0xFFFF;
                p.r[3] = p.r[5] & p.r[3];
                p.r[2] = p.r16(p.r[6]) as u32;
                p.r[8] = p.r[8] | p.r[3];
                p.r[2] = p.r[2] | p.r[5];
                p.w16(p.r[6], p.r[2] as u16);
                p.r[2] = p.r[5] >> 16;
                p.r[3] = p.r16(p.r[7]) as u32;
                p.r[2] = p.r[2] & 0xFF;
                p.r[3] = p.r[3] | p.r[2];
                p.cycles = cyc; p.pc = 0x8015D5DC; return;
            }
            0x8015D5A4 => {
                cyc += 14;
                p.r[2] = 0x00FF0000;
                p.r[2] = 0x00FFFFFF;
                p.r[2] = p.r[5] & p.r[2];
                p.r[2] = !p.r[2];
                p.r[8] = p.r[8] & p.r[2];
                p.r[2] = p.r16(p.r[6]) as u32;
                p.r[3] = !p.r[5];
                p.r[2] = p.r[2] & p.r[3];
                p.w16(p.r[6], p.r[2] as u16);
                p.r[2] = p.r[5] >> 16;
                p.r[2] = p.r[2] & 0xFF;
                p.r[3] = p.r16(p.r[7]) as u32;
                p.r[2] = !p.r[2];
                p.r[3] = p.r[3] & p.r[2];
                p.cycles = cyc; p.pc = 0x8015D5DC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015d5dc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015D5DC => {
                cyc += 1;
                p.w16(p.r[7], p.r[3] as u16);
                cur_pc = 0x8015D5E0;
            }
            0x8015D5E0 => {
                cyc += 4;
                p.r[2] = 0x00FF0000;
                p.r[2] = 0x00FFFFFF;
                let j_tgt = p.r[31];
                p.r[2] = p.r[8] & p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015D5F0 => {
                cyc += 3;
                p.r[2] = p.r[4];
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[5] = p.r[2];
                cur_pc = if b_taken { 0x8015D604 } else { 0x8015D5FC };
            }
            0x8015D5FC => {
                cyc += 2;
                p.r[5] = 0x00000000;
                cur_pc = 0x8015D614;
            }
            0x8015D604 => {
                cyc += 3;
                p.r[2] = if (p.r[5] as i32) < 64 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8015D614 } else { 0x8015D610 };
            }
            0x8015D610 => {
                cyc += 1;
                p.r[5] = 0x0000003F;
                cur_pc = 0x8015D614;
            }
            0x8015D614 => {
                cyc += 11;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F837];
                p.r[2] = p.r[5] & 0x3F;
                p.r[3] = p.r16(p.r[4].wrapping_add(0x000001AA)) as u32;
                p.r[2] = p.r[2] << 8;
                p.r[3] = p.r[3] & 0xC0FF;
                p.r[3] = p.r[3] | p.r[2];
                p.r[2] = p.r[5];
                p.w16(p.r[4].wrapping_add(0x000001AA), p.r[3] as u16);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015D640 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                let b_taken = p.r[16] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                cur_pc = if b_taken { 0x8015D668 } else { 0x8015D654 };
            }
            0x8015D654 => {
                cyc += 3;
                p.r[2] = 0x00000001;
                let b_taken = p.r[16] == p.r[2];
                cur_pc = if b_taken { 0x8015D688 } else { 0x8015D660 };
            }
            0x8015D660 => {
                cyc += 2;
                cur_pc = 0x8015D6F4;
            }
            0x8015D668 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F837];
                                p.r[3] = p.r16(p.r[2].wrapping_add(0x000001AA)) as u32;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F84F, 0u32);
                p.r[3] = p.r[3] & 0xFF7F;
                cur_pc = 0x8015D6F0;
            }
            0x8015D688 => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F850];
                                let b_taken = p.r[2] == p.r[16];
                cur_pc = if b_taken { 0x8015D6D4 } else { 0x8015D69C };
            }
            0x8015D69C => {
                cyc += 4;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F856];
                p.r[31] = 0x8015D6AC;
                p.cycles = cyc; p.pc = 0x8015D780; return;
            }
            0x8015D6AC => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8015D6D4 } else { 0x8015D6B4 };
            }
            0x8015D6B4 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F837];
                                p.r[3] = p.r16(p.r[2].wrapping_add(0x000001AA)) as u32;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F84F, 0u32);
                p.r[3] = p.r[3] & 0xFF7F;
                cur_pc = 0x8015D6F0;
            }
            0x8015D6D4 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F837];
                                p.r[3] = p.r16(p.r[2].wrapping_add(0x000001AA)) as u32;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F84F, p.r[16]);
                p.r[3] = p.r[3] | 0x80;
                cur_pc = 0x8015D6F0;
            }
            0x8015D6F0 => {
                cyc += 1;
                p.w16(p.r[2].wrapping_add(0x000001AA), p.r[3] as u16);
                cur_pc = 0x8015D6F4;
            }
            0x8015D6F4 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F84F];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015D710 => {
                cyc += 6;
                p.r[8] = 0x80000000;
                p.r[7] = 0x40000000;
                p.r[6] = 0x0FFF0000;
                p.r[6] = 0x0FFFFFFF;
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x5F968];
                cur_pc = 0x8015D728;
            }
            0x8015D728 => {
                cyc += 6;
                                p.r[3] = p.r32(p.r[5]);
                                p.r[2] = p.r[3] & p.r[8];
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3] & p.r[7];
                cur_pc = if b_taken { 0x8015D76C } else { 0x8015D740 };
            }
            0x8015D740 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3] & p.r[6];
                if b_taken { p.cycles = cyc; p.pc = 0x8015D774; return; }
                cur_pc = 0x8015D748;
            }
            0x8015D748 => {
                cyc += 3;
                p.r[2] = if p.r[3] < p.r[4] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x8015D778; return; }
                cur_pc = 0x8015D754;
            }
            0x8015D754 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000004));
                                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = if p.r[4] < p.r[2] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x8015D778; return; }
                cur_pc = 0x8015D76C;
            }
            0x8015D76C => {
                cyc += 2;
                p.r[5] = p.r[5].wrapping_add(0x00000008);
                cur_pc = 0x8015D728;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015d774(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015D774 => {
                cyc += 1;
                p.r[2] = 0x00000000;
                cur_pc = 0x8015D778;
            }
            0x8015D778 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015D780 => {
                cyc += 9;
                p.r[8] = 0x80000000;
                p.r[7] = 0x40000000;
                p.r[6] = 0x0FFF0000;
                p.r[6] = 0x0FFFFFFF;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F840];
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x5F968];
                p.r[4] = p.r[4] << (p.r[2] & 31);
                cur_pc = 0x8015D7A4;
            }
            0x8015D7A4 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[5]);
                                p.r[2] = p.r[3] & p.r[8];
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3] & p.r[7];
                cur_pc = if b_taken { 0x8015D7E4 } else { 0x8015D7B8 };
            }
            0x8015D7B8 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3] & p.r[6];
                cur_pc = if b_taken { 0x8015D7EC } else { 0x8015D7C0 };
            }
            0x8015D7C0 => {
                cyc += 3;
                p.r[2] = if p.r[3] < p.r[4] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8015D7F0 } else { 0x8015D7CC };
            }
            0x8015D7CC => {
                cyc += 6;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000004));
                                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = if p.r[4] < p.r[2] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8015D7F0 } else { 0x8015D7E4 };
            }
            0x8015D7E4 => {
                cyc += 2;
                p.r[5] = p.r[5].wrapping_add(0x00000008);
                cur_pc = 0x8015D7A4;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015D7EC => {
                cyc += 1;
                p.r[2] = 0x00000000;
                cur_pc = 0x8015D7F0;
            }
            0x8015D7F0 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015D7F8 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F837];
                                p.r[7] = p.r16(p.r[2].wrapping_add(0x00000180)) as u32;
                p.r[8] = p.r16(p.r[2].wrapping_add(0x00000182)) as u32;
                p.r[2] = p.r[7] & 0x8000;
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[7] & 0xF000;
                cur_pc = if b_taken { 0x8015D820 } else { 0x8015D818 };
            }
            0x8015D818 => {
                cyc += 2;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8015D8E0; return;
            }
            0x8015D820 => {
                cyc += 3;
                p.r[2] = 0x0000B000;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x8015D8C0; return; }
                cur_pc = 0x8015D82C;
            }
            0x8015D82C => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000D000;
                cur_pc = if b_taken { 0x8015D86C } else { 0x8015D834 };
            }
            0x8015D834 => {
                cyc += 3;
                p.r[2] = 0x00009000;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x8015D8B0; return; }
                cur_pc = 0x8015D840;
            }
            0x8015D840 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000A000;
                cur_pc = if b_taken { 0x8015D85C } else { 0x8015D848 };
            }
            0x8015D848 => {
                cyc += 3;
                p.r[2] = 0x00008000;
                let b_taken = p.r[3] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x8015D8A8; return; }
                cur_pc = 0x8015D854;
            }
            0x8015D854 => {
                cyc += 2;
                p.r[7] = p.r[7] & 0xFFF;
                p.cycles = cyc; p.pc = 0x8015D8E0; return;
            }
            0x8015D85C => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x8015D8B8; return; }
                cur_pc = 0x8015D864;
            }
            0x8015D864 => {
                cyc += 2;
                p.r[7] = p.r[7] & 0xFFF;
                p.cycles = cyc; p.pc = 0x8015D8E0; return;
            }
            0x8015D86C => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x8015D8D0; return; }
                cur_pc = 0x8015D874;
            }
            0x8015D874 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000E000;
                if b_taken { p.cycles = cyc; p.pc = 0x8015D890; return; }
                cur_pc = 0x8015D87C;
            }
            0x8015D87C => {
                cyc += 3;
                p.r[2] = 0x0000C000;
                let b_taken = p.r[3] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x8015D8C8; return; }
                cur_pc = 0x8015D888;
            }
            0x8015D888 => {
                cyc += 2;
                p.r[7] = p.r[7] & 0xFFF;
                p.cycles = cyc; p.pc = 0x8015D8E0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015d890(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015D890 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x0000F000;
                cur_pc = if b_taken { 0x8015D8D8 } else { 0x8015D898 };
            }
            0x8015D898 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x8015D8D8 } else { 0x8015D8A0 };
            }
            0x8015D8A0 => {
                cyc += 2;
                p.r[7] = p.r[7] & 0xFFF;
                cur_pc = 0x8015D8E0;
            }
            0x8015D8A8 => {
                cyc += 2;
                p.r[5] = 0x00000001;
                cur_pc = 0x8015D8DC;
            }
            0x8015D8B0 => {
                cyc += 2;
                p.r[5] = 0x00000002;
                cur_pc = 0x8015D8DC;
            }
            0x8015D8B8 => {
                cyc += 2;
                p.r[5] = 0x00000003;
                cur_pc = 0x8015D8DC;
            }
            0x8015D8C0 => {
                cyc += 2;
                p.r[5] = 0x00000004;
                cur_pc = 0x8015D8DC;
            }
            0x8015D8C8 => {
                cyc += 2;
                p.r[5] = 0x00000005;
                cur_pc = 0x8015D8DC;
            }
            0x8015D8D0 => {
                cyc += 2;
                p.r[5] = 0x00000006;
                cur_pc = 0x8015D8DC;
            }
            0x8015D8D8 => {
                cyc += 1;
                p.r[5] = 0x00000007;
                cur_pc = 0x8015D8DC;
            }
            0x8015D8DC => {
                cyc += 1;
                p.r[7] = p.r[7] & 0xFFF;
                cur_pc = 0x8015D8E0;
            }
            0x8015D8E0 => {
                cyc += 3;
                p.r[2] = p.r[8] & 0x8000;
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[8] & 0xF000;
                cur_pc = if b_taken { 0x8015D8F4 } else { 0x8015D8EC };
            }
            0x8015D8EC => {
                cyc += 2;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8015D9B4; return;
            }
            0x8015D8F4 => {
                cyc += 3;
                p.r[2] = 0x0000B000;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x8015D994; return; }
                cur_pc = 0x8015D900;
            }
            0x8015D900 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000D000;
                cur_pc = if b_taken { 0x8015D940 } else { 0x8015D908 };
            }
            0x8015D908 => {
                cyc += 3;
                p.r[2] = 0x00009000;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x8015D984; return; }
                cur_pc = 0x8015D914;
            }
            0x8015D914 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000A000;
                cur_pc = if b_taken { 0x8015D930 } else { 0x8015D91C };
            }
            0x8015D91C => {
                cyc += 3;
                p.r[2] = 0x00008000;
                let b_taken = p.r[3] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x8015D97C; return; }
                cur_pc = 0x8015D928;
            }
            0x8015D928 => {
                cyc += 2;
                p.r[8] = p.r[8] & 0xFFF;
                p.cycles = cyc; p.pc = 0x8015D9B4; return;
            }
            0x8015D930 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x8015D98C; return; }
                cur_pc = 0x8015D938;
            }
            0x8015D938 => {
                cyc += 2;
                p.r[8] = p.r[8] & 0xFFF;
                p.cycles = cyc; p.pc = 0x8015D9B4; return;
            }
            0x8015D940 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x8015D9A4; return; }
                cur_pc = 0x8015D948;
            }
            0x8015D948 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000E000;
                if b_taken { p.cycles = cyc; p.pc = 0x8015D964; return; }
                cur_pc = 0x8015D950;
            }
            0x8015D950 => {
                cyc += 3;
                p.r[2] = 0x0000C000;
                let b_taken = p.r[3] == p.r[2];
                p.cycles = cyc; p.pc = if b_taken { 0x8015D99C } else { 0x8015D95C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015d95c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015D95C => {
                cyc += 2;
                p.r[8] = p.r[8] & 0xFFF;
                cur_pc = 0x8015D9B4;
            }
            0x8015D964 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x0000F000;
                cur_pc = if b_taken { 0x8015D9AC } else { 0x8015D96C };
            }
            0x8015D96C => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x8015D9AC } else { 0x8015D974 };
            }
            0x8015D974 => {
                cyc += 2;
                p.r[8] = p.r[8] & 0xFFF;
                cur_pc = 0x8015D9B4;
            }
            0x8015D97C => {
                cyc += 2;
                p.r[6] = 0x00000001;
                cur_pc = 0x8015D9B0;
            }
            0x8015D984 => {
                cyc += 2;
                p.r[6] = 0x00000002;
                cur_pc = 0x8015D9B0;
            }
            0x8015D98C => {
                cyc += 2;
                p.r[6] = 0x00000003;
                cur_pc = 0x8015D9B0;
            }
            0x8015D994 => {
                cyc += 2;
                p.r[6] = 0x00000004;
                cur_pc = 0x8015D9B0;
            }
            0x8015D99C => {
                cyc += 2;
                p.r[6] = 0x00000005;
                cur_pc = 0x8015D9B0;
            }
            0x8015D9A4 => {
                cyc += 2;
                p.r[6] = 0x00000006;
                cur_pc = 0x8015D9B0;
            }
            0x8015D9AC => {
                cyc += 1;
                p.r[6] = 0x00000007;
                cur_pc = 0x8015D9B0;
            }
            0x8015D9B0 => {
                cyc += 1;
                p.r[8] = p.r[8] & 0xFFF;
                cur_pc = 0x8015D9B4;
            }
            0x8015D9B4 => {
                cyc += 4;
                p.r[3] = p.r[7] & 0xFFFF;
                p.r[2] = if p.r[3] < 0x00004000 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00008000;
                cur_pc = if b_taken { 0x8015D9CC } else { 0x8015D9C4 };
            }
            0x8015D9C4 => {
                cyc += 2;
                p.w16(p.r[4].wrapping_add(0x00000004), p.r[7] as u16);
                cur_pc = 0x8015D9D4;
            }
            0x8015D9CC => {
                cyc += 2;
                p.r[2] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[4].wrapping_add(0x00000004), p.r[2] as u16);
                cur_pc = 0x8015D9D4;
            }
            0x8015D9D4 => {
                cyc += 4;
                p.r[3] = p.r[8] & 0xFFFF;
                p.r[2] = if p.r[3] < 0x00004000 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00008000;
                cur_pc = if b_taken { 0x8015D9EC } else { 0x8015D9E4 };
            }
            0x8015D9E4 => {
                cyc += 2;
                p.w16(p.r[4].wrapping_add(0x00000006), p.r[8] as u16);
                cur_pc = 0x8015D9F4;
            }
            0x8015D9EC => {
                cyc += 2;
                p.r[2] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[4].wrapping_add(0x00000006), p.r[2] as u16);
                cur_pc = 0x8015D9F4;
            }
            0x8015D9F4 => {
                cyc += 21;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F837];
                p.w16(p.r[4].wrapping_add(0x00000008), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x0000000A), p.r[6] as u16);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x000001B8)) as u32;
                                p.w16(p.r[4].wrapping_add(0x0000000C), p.r[2] as u16);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x000001BA)) as u32;
                                p.w16(p.r[4].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x000001B0)) as u32;
                                p.w16(p.r[4].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x000001B2)) as u32;
                                p.w16(p.r[4].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x000001AA)) as u32;
                                p.r[2] = p.r[2] & 0x4;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8015DA50 } else { 0x8015DA48 };
            }
            0x8015DA48 => {
                cyc += 2;
                p.w32(p.r[4].wrapping_add(0x00000014), p.r[2]);
                cur_pc = 0x8015DA54;
            }
            0x8015DA50 => {
                cyc += 1;
                p.w32(p.r[4].wrapping_add(0x00000014), 0u32);
                cur_pc = 0x8015DA54;
            }
            0x8015DA54 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F837];
                                p.r[2] = p.r16(p.r[2].wrapping_add(0x000001AA)) as u32;
                                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8015DA7C } else { 0x8015DA74 };
            }
            0x8015DA74 => {
                cyc += 2;
                p.w32(p.r[4].wrapping_add(0x00000018), p.r[2]);
                p.cycles = cyc; p.pc = 0x8015DA80; return;
            }
            0x8015DA7C => {
                cyc += 1;
                p.w32(p.r[4].wrapping_add(0x00000018), 0u32);
                p.cycles = cyc; p.pc = 0x8015DA80; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015da80(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015DA80 => {
                cyc += 14;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F837];
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x000001B4)) as u32;
                                p.w16(p.r[4].wrapping_add(0x0000001C), p.r[2] as u16);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x000001B6)) as u32;
                                p.w16(p.r[4].wrapping_add(0x0000001E), p.r[2] as u16);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x000001AA)) as u32;
                                p.r[2] = p.r[2] & 0x8;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8015DAC0 } else { 0x8015DAB8 };
            }
            0x8015DAB8 => {
                cyc += 2;
                p.w32(p.r[4].wrapping_add(0x00000020), p.r[2]);
                cur_pc = 0x8015DAC4;
            }
            0x8015DAC0 => {
                cyc += 1;
                p.w32(p.r[4].wrapping_add(0x00000020), 0u32);
                cur_pc = 0x8015DAC4;
            }
            0x8015DAC4 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F837];
                                p.r[2] = p.r16(p.r[2].wrapping_add(0x000001AA)) as u32;
                                p.r[2] = p.r[2] & 0x2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8015DAEC } else { 0x8015DAE4 };
            }
            0x8015DAE4 => {
                cyc += 2;
                p.w32(p.r[4].wrapping_add(0x00000024), p.r[2]);
                cur_pc = 0x8015DAF0;
            }
            0x8015DAEC => {
                cyc += 1;
                p.w32(p.r[4].wrapping_add(0x00000024), 0u32);
                cur_pc = 0x8015DAF0;
            }
            0x8015DAF0 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015DAF8 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.w32(p.r[29], p.r[30]);
                p.r[30] = p.r[29];
                cur_pc = 0x8015DB14;
            }
            0x8015DB14 => {
                cyc += 5;
                p.r[29] = p.r[30];
                p.r[30] = p.r32(p.r[29]);
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015DB28 => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800D1124;
                p.r[5] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.w32(p.r[16].wrapping_add(0x00000038), p.r[2]);
                p.r[31] = 0x8015DB50;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8015DBB0; return;
            }
            0x8015DB50 => {
                cyc += 6;
                p.r[2] = p.r[16];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015DB68 => {
                cyc += 18;
                p.r[3] = 0x000016B7;
                p.r[2] = 0x00000D1D;
                p.w32(p.r[28].wrapping_add(0x00000484), p.r[2]);
                p.r[2] = 0xFFFFF2E3;
                p.w32(p.r[28].wrapping_add(0x00000480), p.r[2]);
                p.r[2] = 0x00000280;
                p.w32(p.r[28].wrapping_add(0x00000494), p.r[2]);
                p.r[2] = 0xFFFFFD80;
                p.w32(p.r[28].wrapping_add(0x00000490), p.r[2]);
                p.r[2] = 0x00000400;
                p.w32(p.r[28].wrapping_add(0x00000498), p.r[2]);
                p.r[2] = 0x000001F4;
                p.w32(p.r[28].wrapping_add(0x0000048C), p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000488), 0u32);
                p.w32(p.r[28].wrapping_add(0x0000047C), p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000478), p.r[2]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015DBB0 => {
                cyc += 14;
                p.r[2] = 0xFFFFFFFF;
                p.w32(p.r[4].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[4].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[4].wrapping_add(0x00000004), 0u32);
                p.w32(p.r[4].wrapping_add(0x00000008), 0u32);
                p.w32(p.r[4].wrapping_add(0x00000018), p.r[2]);
                p.w32(p.r[4].wrapping_add(0x00000020), 0u32);
                p.w32(p.r[4].wrapping_add(0x00000024), 0u32);
                p.w32(p.r[4].wrapping_add(0x00000028), 0u32);
                p.w32(p.r[4].wrapping_add(0x0000002C), p.r[5]);
                p.w32(p.r[4].wrapping_add(0x00000030), p.r[6]);
                p.w32(p.r[4].wrapping_add(0x00000034), 0u32);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015DBE8 => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5];
                p.r[2] = 0xFFFFFFFF;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                let b_taken = p.r[16] == p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                if b_taken { p.cycles = cyc; p.pc = 0x8015DD94; return; }
                cur_pc = 0x8015DC14;
            }
            0x8015DC14 => {
                cyc += 2;
                p.r[31] = 0x8015DC1C;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80156694; return;
            }
            0x8015DC1C => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x000004A8), p.r[2]);
                p.r[31] = 0x8015DC28;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x801566B0; return;
            }
            0x8015DC28 => {
                cyc += 23;
                p.r[7] = p.r32(p.r[28].wrapping_add(0x000004A8));
                p.r[3] = p.r32(p.r[18]);
                p.r[4] = p.r32(p.r[7]);
                p.r[5] = 0x80180000;
                p.r[5] = 0x8017F1E0;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w32_ram(0x5FC78, p.r[3]);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x00000004));
                p.r[4] = p.r[2];
                p.r[3] = p.r[3].wrapping_add(p.r[6]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5FC79, p.r[3]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000008));
                p.r[16] = 0x80180000;
                p.r[16] = 0x8017F1D4;
                p.w32(p.r[28].wrapping_add(0x000004A4), p.r[4]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5FC7A, p.r[2]);
                p.r[31] = 0x8015DC84;
                p.r[6] = 0x8017F1D4;
                p.cycles = cyc; p.pc = 0x80153FE4; return;
            }
            0x8015DC84 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[16]);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000498));
                                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8015DCA0 } else { 0x8015DC9C };
            }
            0x8015DC9C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015DC9C); return;
            }
            0x8015DCA0 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x8015DCB8 } else { 0x8015DCAC };
            }
            0x8015DCAC => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x8015DCB8 } else { 0x8015DCB4 };
            }
            0x8015DCB4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015DCB4); return;
            }
            0x8015DCB8 => {
                cyc += 7;
                p.r[2] = p.lo;
                p.r[8] = p.r32(p.r[28].wrapping_add(0x00000484));
                p.w32(p.r[28].wrapping_add(0x000004A0), p.r[3]);
                p.r[3] = p.r[2];
                p.r[2] = if (p.r[8] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[16], p.r[3]);
                if b_taken { p.cycles = cyc; p.pc = 0x8015DCD8; return; }
                cur_pc = 0x8015DCD4;
            }
            0x8015DCD4 => {
                cyc += 1;
                p.r[3] = p.r[8];
                p.cycles = cyc; p.pc = 0x8015DCD8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015dcd8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015DCD8 => {
                cyc += 5;
                p.r[7] = p.r32(p.r[28].wrapping_add(0x00000480));
                p.w32(p.r[16], p.r[3]);
                p.r[2] = if (p.r[3] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[7];
                cur_pc = if b_taken { 0x8015DCF0 } else { 0x8015DCEC };
            }
            0x8015DCEC => {
                cyc += 1;
                p.r[4] = p.r[3];
                cur_pc = 0x8015DCF0;
            }
            0x8015DCF0 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.r[2] = if (p.r[8] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[16], p.r[4]);
                cur_pc = if b_taken { 0x8015DD08 } else { 0x8015DD04 };
            }
            0x8015DD04 => {
                cyc += 1;
                p.r[3] = p.r[8];
                cur_pc = 0x8015DD08;
            }
            0x8015DD08 => {
                cyc += 4;
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[3]);
                p.r[2] = if (p.r[3] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[7];
                cur_pc = if b_taken { 0x8015DD1C } else { 0x8015DD18 };
            }
            0x8015DD18 => {
                cyc += 1;
                p.r[6] = p.r[3];
                cur_pc = 0x8015DD1C;
            }
            0x8015DD1C => {
                cyc += 5;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[2] = if (p.r[8] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[6]);
                cur_pc = if b_taken { 0x8015DD34 } else { 0x8015DD30 };
            }
            0x8015DD30 => {
                cyc += 1;
                p.r[5] = p.r[8];
                cur_pc = 0x8015DD34;
            }
            0x8015DD34 => {
                cyc += 4;
                p.r[3] = p.r[7];
                p.r[2] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[5]);
                cur_pc = if b_taken { 0x8015DD48 } else { 0x8015DD44 };
            }
            0x8015DD44 => {
                cyc += 1;
                p.r[3] = p.r[5];
                cur_pc = 0x8015DD48;
            }
            0x8015DD48 => {
                cyc += 16;
                p.op_mult(p.r[4], p.r[4]);
                p.r[4] = p.lo;
                                                p.op_mult(p.r[6], p.r[6]);
                p.r[7] = p.lo;
                                                p.op_mult(p.r[3], p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[3]);
                p.r[4] = p.r[4].wrapping_add(p.r[7]);
                p.r[2] = p.lo;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000004B0), p.r[4]);
                p.r[31] = 0x8015DD88;
                p.cycles = cyc; p.pc = 0x8013FC44; return;
            }
            0x8015DD88 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x000004B0), p.r[2]);
                p.cycles = cyc; p.pc = 0x8015E0B0; return;
            }
            0x8015DD94 => {
                cyc += 2;
                p.r[31] = 0x8015DD9C;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80156694; return;
            }
            0x8015DD9C => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x000004A8), p.r[2]);
                p.r[31] = 0x8015DDA8;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801566B0; return;
            }
            0x8015DDA8 => {
                cyc += 24;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x000004A8));
                p.r[3] = p.r32(p.r[18]);
                p.r[4] = p.r32(p.r[6]);
                p.r[16] = 0x80180000;
                p.r[16] = 0x8017F1E0;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w32_ram(0x5FC78, p.r[3]);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r[2];
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5FC79, p.r[3]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[17] = 0x80180000;
                p.r[17] = 0x8017F1D4;
                p.w32(p.r[28].wrapping_add(0x000004A4), p.r[4]);
                p.r[5] = 0x8017F1E0;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5FC7A, p.r[2]);
                p.r[31] = 0x8015DE08;
                p.r[6] = 0x8017F1D4;
                p.cycles = cyc; p.pc = 0x80153FE4; return;
            }
            0x8015DE08 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[17]);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000498));
                                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8015DE24 } else { 0x8015DE20 };
            }
            0x8015DE20 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015DE20); return;
            }
            0x8015DE24 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x8015DE3C } else { 0x8015DE30 };
            }
            0x8015DE30 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x8015DE3C } else { 0x8015DE38 };
            }
            0x8015DE38 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015DE38); return;
            }
            0x8015DE3C => {
                cyc += 7;
                p.r[2] = p.lo;
                p.r[8] = p.r32(p.r[28].wrapping_add(0x00000484));
                p.w32(p.r[28].wrapping_add(0x000004A0), p.r[3]);
                p.r[3] = p.r[2];
                p.r[2] = if (p.r[8] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[17], p.r[3]);
                cur_pc = if b_taken { 0x8015DE5C } else { 0x8015DE58 };
            }
            0x8015DE58 => {
                cyc += 1;
                p.r[3] = p.r[8];
                cur_pc = 0x8015DE5C;
            }
            0x8015DE5C => {
                cyc += 5;
                p.r[7] = p.r32(p.r[28].wrapping_add(0x00000480));
                p.w32(p.r[17], p.r[3]);
                p.r[2] = if (p.r[3] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[7];
                if b_taken { p.cycles = cyc; p.pc = 0x8015DE74; return; }
                cur_pc = 0x8015DE70;
            }
            0x8015DE70 => {
                cyc += 1;
                p.r[4] = p.r[3];
                p.cycles = cyc; p.pc = 0x8015DE74; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015de74(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015DE74 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[19] = p.r[17].wrapping_add(0x00000004);
                p.r[2] = if (p.r[8] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[17], p.r[4]);
                cur_pc = if b_taken { 0x8015DE8C } else { 0x8015DE88 };
            }
            0x8015DE88 => {
                cyc += 1;
                p.r[3] = p.r[8];
                cur_pc = 0x8015DE8C;
            }
            0x8015DE8C => {
                cyc += 4;
                p.w32(p.r[17].wrapping_add(0x00000004), p.r[3]);
                p.r[2] = if (p.r[3] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[7];
                cur_pc = if b_taken { 0x8015DEA0 } else { 0x8015DE9C };
            }
            0x8015DE9C => {
                cyc += 1;
                p.r[6] = p.r[3];
                cur_pc = 0x8015DEA0;
            }
            0x8015DEA0 => {
                cyc += 5;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[20] = p.r[17].wrapping_add(0x00000008);
                p.r[2] = if (p.r[8] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[17].wrapping_add(0x00000004), p.r[6]);
                cur_pc = if b_taken { 0x8015DEB8 } else { 0x8015DEB4 };
            }
            0x8015DEB4 => {
                cyc += 1;
                p.r[5] = p.r[8];
                cur_pc = 0x8015DEB8;
            }
            0x8015DEB8 => {
                cyc += 4;
                p.r[3] = p.r[7];
                p.r[2] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[17].wrapping_add(0x00000008), p.r[5]);
                cur_pc = if b_taken { 0x8015DECC } else { 0x8015DEC8 };
            }
            0x8015DEC8 => {
                cyc += 1;
                p.r[3] = p.r[5];
                cur_pc = 0x8015DECC;
            }
            0x8015DECC => {
                cyc += 16;
                p.op_mult(p.r[4], p.r[4]);
                p.r[4] = p.lo;
                                                p.op_mult(p.r[6], p.r[6]);
                p.r[7] = p.lo;
                                                p.op_mult(p.r[3], p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000008), p.r[3]);
                p.r[4] = p.r[4].wrapping_add(p.r[7]);
                p.r[2] = p.lo;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000004B0), p.r[4]);
                p.r[31] = 0x8015DF0C;
                p.cycles = cyc; p.pc = 0x8013FC44; return;
            }
            0x8015DF0C => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x000004B0), p.r[2]);
                p.r[31] = 0x8015DF18;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80156694; return;
            }
            0x8015DF18 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x000004A8), p.r[2]);
                p.r[31] = 0x8015DF24;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x801566B0; return;
            }
            0x8015DF24 => {
                cyc += 25;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x000004A8));
                p.r[3] = p.r32(p.r[18]);
                p.r[4] = p.r32(p.r[5]);
                                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w32(p.r[16], p.r[3]);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[6] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[4] = p.r[2];
                p.w32(p.r[28].wrapping_add(0x000004A4), p.r[4]);
                p.r[3] = p.r[3].wrapping_add(p.r[6]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5FC79, p.r[3]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[5] = p.r[16];
                p.r[16] = p.r[17];
                p.w32(p.r[16], 0u32);
                p.w32(p.r[19], 0u32);
                p.w32(p.r[20], 0u32);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5FC7A, p.r[2]);
                p.r[31] = 0x8015DF88;
                p.r[6] = p.r[16];
                p.cycles = cyc; p.pc = 0x80153FE4; return;
            }
            0x8015DF88 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[16]);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000498));
                                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8015DFA4 } else { 0x8015DFA0 };
            }
            0x8015DFA0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015DFA0); return;
            }
            0x8015DFA4 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x8015DFBC } else { 0x8015DFB0 };
            }
            0x8015DFB0 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x8015DFBC } else { 0x8015DFB8 };
            }
            0x8015DFB8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015DFB8); return;
            }
            0x8015DFBC => {
                cyc += 7;
                p.r[2] = p.lo;
                p.r[8] = p.r32(p.r[28].wrapping_add(0x00000484));
                p.w32(p.r[28].wrapping_add(0x0000049C), p.r[3]);
                p.r[3] = p.r[2];
                p.r[2] = if (p.r[8] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[16], p.r[3]);
                cur_pc = if b_taken { 0x8015DFDC } else { 0x8015DFD8 };
            }
            0x8015DFD8 => {
                cyc += 1;
                p.r[3] = p.r[8];
                cur_pc = 0x8015DFDC;
            }
            0x8015DFDC => {
                cyc += 5;
                p.r[7] = p.r32(p.r[28].wrapping_add(0x00000480));
                p.w32(p.r[17], p.r[3]);
                p.r[2] = if (p.r[3] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[7];
                cur_pc = if b_taken { 0x8015DFF4 } else { 0x8015DFF0 };
            }
            0x8015DFF0 => {
                cyc += 1;
                p.r[4] = p.r[3];
                cur_pc = 0x8015DFF4;
            }
            0x8015DFF4 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[19]);
                                p.r[2] = if (p.r[8] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[17], p.r[4]);
                p.cycles = cyc; p.pc = if b_taken { 0x8015E00C } else { 0x8015E008 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

