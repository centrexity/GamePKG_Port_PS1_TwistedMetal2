// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8015AF70 {
        if v_pc >= 0x8015A050 && v_pc <= 0x8015A2A4 { f_8015a050(p); return; }
        if v_pc >= 0x8015A2AC && v_pc <= 0x8015A4A8 { f_8015a2ac(p); return; }
        if v_pc >= 0x8015A4CC && v_pc <= 0x8015A670 { f_8015a4cc(p); return; }
        if v_pc >= 0x8015A730 && v_pc <= 0x8015AA18 { f_8015a730(p); return; }
        if v_pc >= 0x8015AA28 && v_pc <= 0x8015ACE4 { f_8015aa28(p); return; }
        if v_pc >= 0x8015AD0C && v_pc <= 0x8015AF60 { f_8015ad0c(p); return; }
    } else {
        if v_pc >= 0x8015AF70 && v_pc <= 0x8015B258 { f_8015af70(p); return; }
        if v_pc >= 0x8015B260 && v_pc <= 0x8015B568 { f_8015b260(p); return; }
        if v_pc >= 0x8015B570 && v_pc <= 0x8015B78C { f_8015b570(p); return; }
        if v_pc >= 0x8015B790 && v_pc <= 0x8015B978 { f_8015b790(p); return; }
        if v_pc >= 0x8015B9BC && v_pc <= 0x8015BC94 { f_8015b9bc(p); return; }
        if v_pc >= 0x8015BCBC && v_pc <= 0x8015BF48 { f_8015bcbc(p); return; }
        if v_pc >= 0x8015BF4C && v_pc <= 0x8015BFD8 { f_8015bf4c(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_8015a050(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015A050 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[10] << 16;
                cur_pc = if b_taken { 0x8015A070 } else { 0x8015A058 };
            }
            0x8015A058 => {
                cyc += 2;
                p.r[4] = p.r[8] << 16;
                cur_pc = 0x8015A110;
            }
            0x8015A060 => {
                cyc += 4;
                p.r[2] = p.r[6].wrapping_sub(p.r[5]);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[10] << 16;
                cur_pc = if b_taken { 0x8015A10C } else { 0x8015A070 };
            }
            0x8015A070 => {
                cyc += 9;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[3] = p.r[8] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[9] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.op_div(p.r[4], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x8015A098 } else { 0x8015A094 };
            }
            0x8015A094 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015A094); return;
            }
            0x8015A098 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x8015A0B0 } else { 0x8015A0A4 };
            }
            0x8015A0A4 => {
                cyc += 2;
                let b_taken = p.r[4] != p.r[1];
                cur_pc = if b_taken { 0x8015A0B0 } else { 0x8015A0AC };
            }
            0x8015A0AC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015A0AC); return;
            }
            0x8015A0B0 => {
                cyc += 23;
                p.r[4] = p.lo;
                p.r[3] = p.r[11] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x00000001;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53C2;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[3] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53C4;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[4] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53C6;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[4] as u16);
                cur_pc = 0x8015A190;
            }
            0x8015A10C => {
                cyc += 1;
                p.r[4] = p.r[8] << 16;
                cur_pc = 0x8015A110;
            }
            0x8015A110 => {
                cyc += 9;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[9] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r[10] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[4], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8015A138 } else { 0x8015A134 };
            }
            0x8015A134 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015A134); return;
            }
            0x8015A138 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x8015A150 } else { 0x8015A144 };
            }
            0x8015A144 => {
                cyc += 2;
                let b_taken = p.r[4] != p.r[1];
                cur_pc = if b_taken { 0x8015A150 } else { 0x8015A14C };
            }
            0x8015A14C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015A14C); return;
            }
            0x8015A150 => {
                cyc += 16;
                p.r[4] = p.lo;
                p.r[3] = p.r[11] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53C4;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53C2;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[4] as u16);
                cur_pc = 0x8015A190;
            }
            0x8015A190 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015A198 => {
                cyc += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[3] = p.r[4] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[5] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53C4;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = (p.r16(p.r[1]) as i16 as i32) as u32;
                p.r[9] = p.r[3] << 3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[4];
                cur_pc = if b_taken { 0x8015A22C } else { 0x8015A1D4 };
            }
            0x8015A1D4 => {
                cyc += 13;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53C6;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = p.r16(p.r[1]) as u32;
                                p.r[3] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53C6;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w16(p.r[1], p.r[3] as u16);
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                if b_taken { p.cycles = cyc; p.pc = 0x8015A558; return; }
                cur_pc = 0x8015A208;
            }
            0x8015A208 => {
                cyc += 9;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53C4;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = p.r16(p.r[1]) as u32;
                                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53C6;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w16(p.r[1], p.r[2] as u16);
                cur_pc = 0x8015A22C;
            }
            0x8015A22C => {
                cyc += 19;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53C8;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[3] = p.r16(p.r[1]) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53C2;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = p.r16(p.r[1]) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53C2;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[4] = (p.r16(p.r[1]) as i16 as i32) as u32;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53C8;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w16(p.r[1], p.r[2] as u16);
                let b_taken = (p.r[4] as i32) <= 0;
                cur_pc = if b_taken { 0x8015A2A4 } else { 0x8015A278 };
            }
            0x8015A278 => {
                cyc += 9;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53CA;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[3] = (p.r16(p.r[1]) as i16 as i32) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x8015A2F4; return; }
                cur_pc = 0x8015A29C;
            }
            0x8015A29C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8015A2D4; return;
            }
            0x8015A2A4 => {
                cyc += 2;
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[3] = p.r[8] << 16;
                p.cycles = cyc; p.pc = if b_taken { 0x8015A2F8 } else { 0x8015A2AC }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015a2ac(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015A2AC => {
                cyc += 10;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53CA;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[3] = (p.r16(p.r[1]) as i16 as i32) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[3];
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.r[3] = p.r[8] << 16;
                cur_pc = if b_taken { 0x8015A2F8 } else { 0x8015A2D4 };
            }
            0x8015A2D4 => {
                cyc += 8;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53C8;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w16(p.r[1], p.r[4] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53C0;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w16(p.r[1], 0u32 as u16);
                cur_pc = 0x8015A2F4;
            }
            0x8015A2F4 => {
                cyc += 1;
                p.r[3] = p.r[8] << 16;
                cur_pc = 0x8015A2F8;
            }
            0x8015A2F8 => {
                cyc += 26;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53C8;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[7] = p.r8(p.r[1]) as u32;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CAC4];
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB55, 8, p.r[7] as u8);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000018)) as u32;
                p.r[4] = 0x801B0000;
                p.r[4] = p.ram[0x6CB55] & 0xFF;
                p.r[2] = p.r[3] << 14;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[4], p.r[2]);
                p.r[2] = p.lo;
                                p.r[4] = 0x00003F01;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x8015A364 } else { 0x8015A360 };
            }
            0x8015A360 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015A360); return;
            }
            0x8015A364 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x8015A37C } else { 0x8015A370 };
            }
            0x8015A370 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x8015A37C } else { 0x8015A378 };
            }
            0x8015A378 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015A378); return;
            }
            0x8015A37C => {
                cyc += 17;
                p.r[2] = p.lo;
                p.r[3] = 0x801B0000;
                p.r[3] = (p.ram[0x6CB56] >> 16) & 0xFF;
                                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = 0x801B0000;
                p.r[2] = (p.ram[0x6CB57] >> 8) & 0xFF;
                p.r[3] = p.lo;
                                                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_divu(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x8015A3C4 } else { 0x8015A3C0 };
            }
            0x8015A3C0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015A3C0); return;
            }
            0x8015A3C4 => {
                cyc += 7;
                p.r[3] = p.lo;
                p.r[4] = 0x801B0000;
                p.r[4] = (p.ram[0x6CB57] >> 16) & 0xFF;
                                p.r[2] = if p.r[4] < 0x00000040 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.op_mult(p.r[3], p.r[4]);
                cur_pc = if b_taken { 0x8015A3F4 } else { 0x8015A3E0 };
            }
            0x8015A3E0 => {
                cyc += 5;
                p.r[2] = p.lo;
                                p.r[5] = p.r[3];
                p.r[6] = p.r[2] >> 6;
                cur_pc = 0x8015A410;
            }
            0x8015A3F4 => {
                cyc += 7;
                p.r[2] = 0x0000007F;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                p.r[6] = p.r[3];
                p.r[5] = p.r[2] >> 6;
                cur_pc = 0x8015A410;
            }
            0x8015A410 => {
                cyc += 6;
                p.r[4] = 0x801B0000;
                p.r[4] = (p.ram[0x6CB56] >> 24) & 0xFF;
                                p.r[2] = if p.r[4] < 0x00000040 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[6] & 0xFFFF;
                cur_pc = if b_taken { 0x8015A44C } else { 0x8015A428 };
            }
            0x8015A428 => {
                cyc += 6;
                p.op_mult(p.r[2], p.r[4]);
                p.r[2] = p.lo;
                                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = p.r[7];
                cur_pc = if b_taken { 0x8015A444 } else { 0x8015A440 };
            }
            0x8015A440 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x0000003F);
                cur_pc = 0x8015A444;
            }
            0x8015A444 => {
                cyc += 2;
                p.r[6] = p.r[2] >> 6;
                cur_pc = 0x8015A478;
            }
            0x8015A44C => {
                cyc += 9;
                p.r[3] = p.r[5] & 0xFFFF;
                p.r[2] = 0x0000007F;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = p.r[7];
                cur_pc = if b_taken { 0x8015A474 } else { 0x8015A470 };
            }
            0x8015A470 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x0000003F);
                cur_pc = 0x8015A474;
            }
            0x8015A474 => {
                cyc += 1;
                p.r[5] = p.r[2] >> 6;
                cur_pc = 0x8015A478;
            }
            0x8015A478 => {
                cyc += 3;
                p.r[2] = if p.r[4] < 0x00000040 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[6] & 0xFFFF;
                cur_pc = if b_taken { 0x8015A4A8 } else { 0x8015A484 };
            }
            0x8015A484 => {
                cyc += 6;
                p.op_mult(p.r[2], p.r[4]);
                p.r[2] = p.lo;
                                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[6] = p.r[2] >> 6;
                if b_taken { p.cycles = cyc; p.pc = 0x8015A4D4; return; }
                cur_pc = 0x8015A49C;
            }
            0x8015A49C => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_add(0x0000003F);
                p.r[6] = p.r[2] >> 6;
                p.cycles = cyc; p.pc = 0x8015A4D4; return;
            }
            0x8015A4A8 => {
                cyc += 9;
                p.r[3] = p.r[5] & 0xFFFF;
                p.r[2] = 0x0000007F;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[5] = p.r[2] >> 6;
                p.cycles = cyc; p.pc = if b_taken { 0x8015A4D4 } else { 0x8015A4CC }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015a4cc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015A4CC => {
                cyc += 2;
                p.r[2] = p.r[2].wrapping_add(0x0000003F);
                p.r[5] = p.r[2] >> 6;
                cur_pc = 0x8015A4D4;
            }
            0x8015A4D4 => {
                cyc += 5;
                p.r[3] = 0x801B0000;
                p.r[3] = (p.ram[0x6AE4F] as i16 as i32) as u32;
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] != p.r[2];
                p.r[4] = p.r[9] << 16;
                cur_pc = if b_taken { 0x8015A508 } else { 0x8015A4E8 };
            }
            0x8015A4E8 => {
                cyc += 5;
                p.r[3] = p.r[6] & 0xFFFF;
                p.r[2] = p.r[5] & 0xFFFF;
                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8015A504 } else { 0x8015A4FC };
            }
            0x8015A4FC => {
                cyc += 2;
                p.r[5] = p.r[6];
                cur_pc = 0x8015A508;
            }
            0x8015A504 => {
                cyc += 1;
                p.r[6] = p.r[5];
                cur_pc = 0x8015A508;
            }
            0x8015A508 => {
                cyc += 20;
                p.r[4] = ((p.r[4] as i32) >> 15) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5202;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w16(p.r[1], p.r[6] as u16);
                p.r[3] = p.r[8] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5380;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r8(p.r[1]) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5200;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w16(p.r[1], p.r[5] as u16);
                p.r[2] = p.r[2] | 0x3;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5380;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1], p.r[2] as u8);
                cur_pc = 0x8015A558;
            }
            0x8015A558 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015A560 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[17] = p.r[4];
                p.r[31] = 0x8015A57C;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80148290; return;
            }
            0x8015A57C => {
                cyc += 8;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CB50, 0, 0u32 as u16);
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6AE33, 0, 0u32 as u16);
                p.r[5] = 0x801A0000;
                p.r[5] = 0x801A58C8;
                p.r[31] = 0x8015A59C;
                p.r[4] = 0x00000020;
                p.cycles = cyc; p.pc = 0x8015D4C4; return;
            }
            0x8015A59C => {
                cyc += 4;
                p.r[16] = 0x00000000;
                p.r[3] = 0x801A0000;
                p.r[3] = 0x801A5200;
                p.r[2] = 0x00000000;
                cur_pc = 0x8015A5AC;
            }
            0x8015A5AC => {
                cyc += 8;
                p.r[2] = p.r[2] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[2], 0u32 as u16);
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = p.r[16] & 0xFFFF;
                p.r[2] = if p.r[2] < 0x000000C0 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[16] & 0xFFFF;
                cur_pc = if b_taken { 0x8015A5AC } else { 0x8015A5CC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015A5CC => {
                cyc += 2;
                p.r[16] = 0x00000000;
                p.r[2] = 0x00000000;
                cur_pc = 0x8015A5D4;
            }
            0x8015A5D4 => {
                cyc += 9;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5380;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1], 0u32 as u8);
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = p.r[16] & 0xFFFF;
                p.r[2] = if p.r[2] < 0x00000018 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[16] & 0xFFFF;
                cur_pc = if b_taken { 0x8015A5D4 } else { 0x8015A5F8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015A5F8 => {
                cyc += 4;
                p.r[1] = 0x80200000;
                p.w16_ram(0x7EB2A, 0, 0u32 as u16);
                p.r[16] = 0x00000000;
                p.r[2] = 0x00000000;
                cur_pc = 0x8015A608;
            }
            0x8015A608 => {
                cyc += 9;
                p.r[1] = 0x801B0000;
                p.r[1] = 0x801B2D70;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1], 0u32 as u8);
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = p.r[16] & 0xFFFF;
                p.r[2] = if p.r[2] < 0x00000010 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[16] & 0xFFFF;
                cur_pc = if b_taken { 0x8015A608 } else { 0x8015A62C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015A62C => {
                cyc += 4;
                p.r[4] = p.r[17] & 0xFF;
                p.r[2] = if p.r[4] < 0x00000018 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000018;
                cur_pc = if b_taken { 0x8015A64C } else { 0x8015A63C };
            }
            0x8015A63C => {
                cyc += 4;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB44, 0, p.r[2] as u8);
                cur_pc = 0x8015A654;
            }
            0x8015A64C => {
                cyc += 2;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB44, 0, p.r[4] as u8);
                cur_pc = 0x8015A654;
            }
            0x8015A654 => {
                cyc += 5;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CB44] & 0xFF;
                                let b_taken = p.r[2] == 0u32;
                p.r[16] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8015A84C; return; }
                cur_pc = 0x8015A668;
            }
            0x8015A668 => {
                cyc += 2;
                p.r[17] = 0x000000FF;
                p.r[3] = p.r[16] & 0xFFFF;
                cur_pc = 0x8015A670;
            }
            0x8015A670 => {
                cyc += 48;
                p.r[5] = p.r[3] << 3;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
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
                p.r[3] = 0xFFFFFFFF;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53A6;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[3] as u16);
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
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53A0;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], 0u32 as u16);
                p.cycles = cyc; p.pc = 0x8015A730; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015a730(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015A730 => {
                cyc += 64;
                p.r[3] = 0x00000040;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53A2;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1], p.r[3] as u8);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53B4;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53B6;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53B8;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53BA;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53C0;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53C2;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53C4;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53C6;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53C8;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53BC;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], 0u32 as u16);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5FC13];
                p.r[5] = p.r[5] & 0xFFFF;
                p.r[5] = p.r[5] << 1;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.w16(p.r[5], 0u32 as u16);
                p.w16(p.r[5].wrapping_add(0x00000002), 0u32 as u16);
                p.r[2] = 0x00000200;
                p.w16(p.r[5].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[2] = 0x00001000;
                p.w16(p.r[5].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = 0x000080FF;
                p.w16(p.r[5].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0x00004000;
                p.w16(p.r[5].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CB5A, 16, p.r[16] as u16);
                p.r[31] = 0x8015A830;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80158B90; return;
            }
            0x8015A830 => {
                cyc += 7;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6CB44] & 0xFF;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = p.r[16] & 0xFFFF;
                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[16] & 0xFFFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8015A670; return; }
                cur_pc = 0x8015A84C;
            }
            0x8015A84C => {
                cyc += 28;
                p.r[1] = 0x801A0000;
                p.w16_ram(0x696B9, 0, 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.w16_ram(0x696BB, 0, 0u32 as u16);
                p.r[1] = 0x80200000;
                p.w16_ram(0x7EB4E, 0, 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.w16_ram(0x696BD, 0, 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.w16_ram(0x696BF, 0, 0u32 as u16);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6AC10, 0u32);
                p.r[2] = 0x00003FFF;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6AC12, 0, p.r[2] as u16);
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6AC12, 16, p.r[2] as u16);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6AC11, 0u32);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB81, 0, 0u32 as u8);
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6AE4F, 0, 0u32 as u16);
                p.r[2] = 0x00000080;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6C72D, 0, p.r[2] as u16);
                p.r[31] = 0x8015A8BC;
                p.cycles = cyc; p.pc = 0x8015AD64; return;
            }
            0x8015A8BC => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015A8D0 => {
                cyc += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[17] = p.r[4];
                p.r[18] = p.r[5];
                p.r[19] = p.r[6];
                p.r[16] = p.r[7];
                p.r[2] = 0x0000007F;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB57, 24, p.r[2] as u8);
                p.r[31] = 0x8015A90C;
                p.r[4] = 0x000000FF;
                p.cycles = cyc; p.pc = 0x80158400; return;
            }
            0x8015A90C => {
                cyc += 9;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6CB44] & 0xFF;
                p.r[2] = p.r[2] & 0xFF;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CB5A, 16, p.r[2] as u16);
                p.r[4] = p.r[2];
                p.r[3] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[2] = p.r[16] & 0xFFFF;
                cur_pc = if b_taken { 0x8015A944 } else { 0x8015A930 };
            }
            0x8015A930 => {
                cyc += 5;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[5] = p.r[17] & 0xFFFF;
                p.r[6] = p.r[18] & 0xFFFF;
                p.r[31] = 0x8015A944;
                p.r[7] = p.r[19] & 0xFFFF;
                p.cycles = cyc; p.pc = 0x80159424; return;
            }
            0x8015A944 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015A960 => {
                cyc += 8;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CB44] & 0xFF;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                let b_taken = p.r[2] == 0u32;
                p.r[16] = 0x00000000;
                cur_pc = if b_taken { 0x8015A9E8 } else { 0x8015A980 };
            }
            0x8015A980 => {
                cyc += 2;
                p.r[17] = 0x00000002;
                p.r[2] = p.r[16] << 16;
                cur_pc = 0x8015A988;
            }
            0x8015A988 => {
                cyc += 13;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53B3;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[1]) as u32;
                                let b_taken = p.r[2] != p.r[17];
                p.r[2] = p.r[16].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8015A9C8 } else { 0x8015A9BC };
            }
            0x8015A9BC => {
                cyc += 2;
                p.r[31] = 0x8015A9C4;
                p.cycles = cyc; p.pc = 0x801595E4; return;
            }
            0x8015A9C4 => {
                cyc += 1;
                p.r[2] = p.r[16].wrapping_add(0x00000001);
                cur_pc = 0x8015A9C8;
            }
            0x8015A9C8 => {
                cyc += 8;
                p.r[16] = p.r[2];
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6CB44] & 0xFF;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[16] << 16;
                cur_pc = if b_taken { 0x8015A988 } else { 0x8015A9E8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015A9E8 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015A9FC => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r[4] & 0xFFFF;
                p.r[5] = p.r[5] & 0xFFFF;
                p.r[6] = 0x000080FF;
                p.r[31] = 0x8015AA18;
                p.r[7] = 0x00005FC8;
                p.cycles = cyc; p.pc = 0x8015A8D0; return;
            }
            0x8015AA18 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015aa28(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015AA28 => {
                cyc += 23;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[2] = p.r[4] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[8] = p.r[6];
                p.r[16] = p.r[4];
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[2] = 0x0000FFC0;
                p.r[4] = p.r[3] << 2;
                p.r[6] = p.r[6].wrapping_add(p.r[2]);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53A6;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = (p.r16(p.r[1]) as i16 as i32) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[5];
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x8015AC68 } else { 0x8015AA84 };
            }
            0x8015AA84 => {
                cyc += 8;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53AE;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = (p.r16(p.r[1]) as i16 as i32) as u32;
                p.r[2] = p.r[8] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x8015AC68 } else { 0x8015AAA4 };
            }
            0x8015AAA4 => {
                cyc += 8;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53AA;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = (p.r16(p.r[1]) as i16 as i32) as u32;
                p.r[2] = p.r[7] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x8015AC68 } else { 0x8015AAC4 };
            }
            0x8015AAC4 => {
                cyc += 16;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53AC;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r16(p.r[1]) as u32;
                p.r[2] = 0x801B0000;
                p.r[2] = (p.ram[0x6CB55] >> 24) & 0xFF;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53A4;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[4] = p.r16(p.r[1]) as u32;
                p.r[2] = p.r[2] << 4;
                p.r[7] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[6] << 16;
                p.r[5] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[5] as i32) <= 0;
                p.r[2] = p.r[7] & 0xFFFF;
                cur_pc = if b_taken { 0x8015AB68 } else { 0x8015AB04 };
            }
            0x8015AB04 => {
                cyc += 13;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6CAC7];
                p.r[2] = p.r[2] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x0000000D)) as u32;
                                p.op_mult(p.r[5], p.r[2]);
                p.r[2] = p.lo;
                                p.r[3] = 0x0000003F;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x8015AB3C } else { 0x8015AB38 };
            }
            0x8015AB38 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015AB38); return;
            }
            0x8015AB3C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x8015AB54 } else { 0x8015AB48 };
            }
            0x8015AB48 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x8015AB54 } else { 0x8015AB50 };
            }
            0x8015AB50 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015AB50); return;
            }
            0x8015AB54 => {
                cyc += 5;
                p.r[2] = p.lo;
                p.r[3] = p.hi;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[5] = p.r[3] << 1;
                cur_pc = 0x8015ABD8;
            }
            0x8015AB68 => {
                cyc += 2;
                let b_taken = (p.r[5] as i32) >= 0;
                p.r[3] = p.r[7] & 0xFFFF;
                cur_pc = if b_taken { 0x8015ABD4 } else { 0x8015AB70 };
            }
            0x8015AB70 => {
                cyc += 12;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CAC7];
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x0000000C)) as u32;
                                p.op_mult(p.r[5], p.r[2]);
                p.r[3] = p.lo;
                                                let b_taken = (p.r[3] as i32) >= 0;
                p.r[2] = p.r[3];
                cur_pc = if b_taken { 0x8015ABA4 } else { 0x8015ABA0 };
            }
            0x8015ABA0 => {
                cyc += 1;
                p.r[2] = p.r[3].wrapping_add(0x0000003F);
                cur_pc = 0x8015ABA4;
            }
            0x8015ABA4 => {
                cyc += 5;
                p.r[2] = ((p.r[2] as i32) >> 6) as u32;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[2].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[2] = p.r[3];
                cur_pc = if b_taken { 0x8015ABBC } else { 0x8015ABB8 };
            }
            0x8015ABB8 => {
                cyc += 1;
                p.r[2] = p.r[3].wrapping_add(0x0000003F);
                cur_pc = 0x8015ABBC;
            }
            0x8015ABBC => {
                cyc += 6;
                p.r[2] = ((p.r[2] as i32) >> 6) as u32;
                p.r[2] = p.r[2] << 6;
                p.r[2] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = p.r[2] << 1;
                p.r[5] = p.r[2].wrapping_add(0x0000007F);
                cur_pc = 0x8015ABD8;
            }
            0x8015ABD4 => {
                cyc += 1;
                p.r[5] = 0x00000000;
                cur_pc = 0x8015ABD8;
            }
            0x8015ABD8 => {
                cyc += 18;
                p.r[3] = p.r[16] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53AC;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[1]) as u32;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CB5A, 16, p.r[16] as u16);
                p.r[4] = p.r[4] & 0xFFFF;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB57, 0, p.r[2] as u8);
                p.r[31] = 0x8015AC20;
                p.r[5] = p.r[5] & 0xFFFF;
                p.cycles = cyc; p.pc = 0x801596EC; return;
            }
            0x8015AC20 => {
                cyc += 18;
                p.r[4] = p.r[16] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[3] = p.r[4] << 4;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5204;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1], p.r[2] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5380;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r8(p.r[1]) as u32;
                                p.r[3] = p.r[3] | 0x4;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5380;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1], p.r[3] as u8);
                p.r[2] = 0x00000001;
                cur_pc = 0x8015AC68;
            }
            0x8015AC68 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015AC78 => {
                cyc += 18;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[2] = p.r[5];
                p.r[18] = p.r[4];
                p.r[4] = p.r[2] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[6] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[21] = p.r[2];
                p.r[20] = p.r[6];
                p.r[31] = 0x8015ACC0;
                p.r[19] = p.r[7];
                p.cycles = cyc; p.pc = 0x8015D334; return;
            }
            0x8015ACC0 => {
                cyc += 8;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CB44] & 0xFF;
                p.r[17] = 0x00000000;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CB59, 16, p.r[18] as u16);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[16] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8015AD3C; return; }
                cur_pc = 0x8015ACE0;
            }
            0x8015ACE0 => {
                cyc += 1;
                p.r[2] = p.r[19] & 0xFFFF;
                cur_pc = 0x8015ACE4;
            }
            0x8015ACE4 => {
                cyc += 10;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r[16] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[18] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[6] = p.r[21] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.r[7] = p.r[20] << 16;
                p.r[31] = 0x8015AD0C;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8015AA28; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015ad0c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015AD0C => {
                cyc += 12;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[17] = p.r[17].wrapping_add(p.r[2]);
                p.r[2] = p.r[16].wrapping_add(0x00000001);
                p.r[16] = p.r[2];
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6CB44] & 0xFF;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[19] & 0xFFFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8015ACE4; return; }
                cur_pc = 0x8015AD3C;
            }
            0x8015AD3C => {
                cyc += 10;
                p.r[2] = p.r[17];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015AD64 => {
                cyc += 22;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = 0x00000000;
                p.r[2] = 0x801A0000;
                p.r[2] = p.ram[0x6961E];
                p.r[3] = 0x801A0000;
                p.r[3] = 0x801A5880;
                p.r[4] = 0x801B0000;
                p.r[4] = p.ram[0x6CB44] & 0xFF;
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = p.r[2] & 0xF;
                p.r[1] = 0x801A0000;
                p.w32_ram(0x6961E, p.r[2]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[4] as i32) <= 0;
                p.w32(p.r[2], 0u32);
                cur_pc = if b_taken { 0x8015AE18 } else { 0x8015ADBC };
            }
            0x8015ADBC => {
                cyc += 7;
                p.r[6] = p.r[2];
                p.r[8] = 0x00000001;
                p.r[7] = p.r[4];
                p.r[4] = 0x801A0000;
                p.r[4] = 0x801A539E;
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x5FC13];
                cur_pc = 0x8015ADD8;
            }
            0x8015ADD8 => {
                cyc += 8;
                                p.r[2] = p.r16(p.r[5].wrapping_add(0x0000000C)) as u32;
                                p.w16(p.r[4], p.r[2] as u16);
                p.r[2] = p.r16(p.r[4]) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000034);
                cur_pc = if b_taken { 0x8015AE08 } else { 0x8015ADF8 };
            }
            0x8015ADF8 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[6]);
                p.r[2] = p.r[8] << (p.r[16] & 31);
                p.r[2] = p.r[2] | p.r[3];
                p.w32(p.r[6], p.r[2]);
                cur_pc = 0x8015AE08;
            }
            0x8015AE08 => {
                cyc += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x8015ADD8 } else { 0x8015AE18 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015AE18 => {
                cyc += 5;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CB81] & 0xFF;
                                let b_taken = p.r[2] != 0u32;
                p.r[16] = 0x00000000;
                cur_pc = if b_taken { 0x8015AED4 } else { 0x8015AE2C };
            }
            0x8015AE2C => {
                cyc += 3;
                p.r[18] = 0xFFFFFFFF;
                p.r[3] = 0x801A0000;
                p.r[3] = 0x801A5880;
                cur_pc = 0x8015AE38;
            }
            0x8015AE38 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[3]);
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[18] = p.r[18] & p.r[2];
                p.r[2] = if (p.r[16] as i32) < 15 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8015AE38 } else { 0x8015AE50 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015AE50 => {
                cyc += 5;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CB44] & 0xFF;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[16] = 0x00000000;
                cur_pc = if b_taken { 0x8015AED0 } else { 0x8015AE64 };
            }
            0x8015AE64 => {
                cyc += 3;
                p.r[20] = 0x00000001;
                p.r[19] = 0x00000002;
                p.r[17] = 0x00000000;
                cur_pc = 0x8015AE70;
            }
            0x8015AE70 => {
                cyc += 4;
                p.r[2] = p.r[20] << (p.r[16] & 31);
                p.r[2] = p.r[18] & p.r[2];
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8015AEB8 } else { 0x8015AE80 };
            }
            0x8015AE80 => {
                cyc += 7;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53B3;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r8(p.r[1]) as u32;
                                let b_taken = p.r[2] != p.r[19];
                p.r[4] = 0x00000000;
                cur_pc = if b_taken { 0x8015AEA8 } else { 0x8015AE9C };
            }
            0x8015AE9C => {
                cyc += 3;
                p.r[5] = 0x00FF0000;
                p.r[31] = 0x8015AEA8;
                p.r[5] = 0x00FFFFFF;
                p.cycles = cyc; p.pc = 0x8015D518; return;
            }
            0x8015AEA8 => {
                cyc += 4;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53B3;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w8(p.r[1], 0u32 as u8);
                cur_pc = 0x8015AEB8;
            }
            0x8015AEB8 => {
                cyc += 6;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CB44] & 0xFF;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000034);
                cur_pc = if b_taken { 0x8015AE70 } else { 0x8015AED0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015AED0 => {
                cyc += 1;
                p.r[16] = 0x00000000;
                cur_pc = 0x8015AED4;
            }
            0x8015AED4 => {
                cyc += 17;
                p.r[17] = 0x00000000;
                p.r[2] = 0x80200000;
                p.r[2] = p.ram[0x7EB4E] & 0xFFFF;
                p.r[3] = 0x801A0000;
                p.r[3] = p.ram[0x696B9] & 0xFFFF;
                p.r[4] = 0x80200000;
                p.r[4] = p.ram[0x7EB50] & 0xFFFF;
                p.r[5] = 0x801A0000;
                p.r[5] = p.ram[0x696BB] & 0xFFFF;
                p.r[2] = !p.r[2];
                p.r[3] = p.r[3] & p.r[2];
                p.r[1] = 0x801A0000;
                p.w16_ram(0x696B9, 0, p.r[3] as u16);
                p.r[4] = !p.r[4];
                p.r[5] = p.r[5] & p.r[4];
                p.r[1] = 0x801A0000;
                p.w16_ram(0x696BB, 0, p.r[5] as u16);
                cur_pc = 0x8015AF18;
            }
            0x8015AF18 => {
                cyc += 7;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53B4;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = (p.r16(p.r[1]) as i16 as i32) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8015AF3C } else { 0x8015AF34 };
            }
            0x8015AF34 => {
                cyc += 2;
                p.r[31] = 0x8015AF3C;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80159BF4; return;
            }
            0x8015AF3C => {
                cyc += 7;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53C0;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = (p.r16(p.r[1]) as i16 as i32) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000034);
                cur_pc = if b_taken { 0x8015AF60 } else { 0x8015AF58 };
            }
            0x8015AF58 => {
                cyc += 2;
                p.r[31] = 0x8015AF60;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8015A198; return;
            }
            0x8015AF60 => {
                cyc += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < 24 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x00000000;
                if !b_taken { p.cycles = cyc; p.pc = 0x8015AF70; return; }
                cur_pc = 0x8015AF18;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015af70(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015AF70 => {
                cyc += 8;
                p.r[5] = 0x801A0000;
                p.r[5] = 0x801A5380;
                p.r[2] = 0x801A0000;
                p.r[2] = 0x801A5200;
                p.r[9] = 0x801A520A;
                p.r[8] = 0x801A5208;
                p.r[7] = 0x801A5202;
                p.r[6] = 0x801A5200;
                cur_pc = 0x8015AF90;
            }
            0x8015AF90 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[5]) as u32;
                                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8015AFC4 } else { 0x8015AFA4 };
            }
            0x8015AFA4 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5FC13];
                p.r[3] = p.r16(p.r[6]) as u32;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.w16(p.r[2], p.r[3] as u16);
                p.r[3] = p.r16(p.r[7]) as u32;
                                p.w16(p.r[2].wrapping_add(0x00000002), p.r[3] as u16);
                cur_pc = 0x8015AFC4;
            }
            0x8015AFC4 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[5]) as u32;
                                p.r[2] = p.r[2] & 0x4;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8015AFF8 } else { 0x8015AFD8 };
            }
            0x8015AFD8 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5FC13];
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5204;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r16(p.r[1]) as u32;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.w16(p.r[2].wrapping_add(0x00000004), p.r[3] as u16);
                cur_pc = 0x8015AFF8;
            }
            0x8015AFF8 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[5]) as u32;
                                p.r[2] = p.r[2] & 0x8;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8015B02C } else { 0x8015B00C };
            }
            0x8015B00C => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5FC13];
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5206;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r16(p.r[1]) as u32;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.w16(p.r[2].wrapping_add(0x00000006), p.r[3] as u16);
                cur_pc = 0x8015B02C;
            }
            0x8015B02C => {
                cyc += 5;
                p.r[2] = p.r8(p.r[5]) as u32;
                                p.r[2] = p.r[2] & 0x10;
                let b_taken = p.r[2] == 0u32;
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x8015B060 } else { 0x8015B040 };
            }
            0x8015B040 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5FC13];
                p.r[3] = p.r16(p.r[8]) as u32;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[3] as u16);
                p.r[3] = p.r16(p.r[9]) as u32;
                                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[3] as u16);
                cur_pc = 0x8015B060;
            }
            0x8015B060 => {
                cyc += 10;
                p.w8(p.r[5], 0u32 as u8);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[9] = p.r[9].wrapping_add(0x00000010);
                p.r[8] = p.r[8].wrapping_add(0x00000010);
                p.r[4] = p.r[4].wrapping_add(0x00000010);
                p.r[2] = 0x801A0000;
                p.r[2] = 0x801A5398;
                p.r[2] = if (p.r[5] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x8015AF90 } else { 0x8015B088 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015B088 => {
                cyc += 36;
                p.r[8] = 0x80200000;
                p.r[8] = p.ram[0x7EB4E] & 0xFFFF;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5FC13];
                p.r[3] = 0x80200000;
                p.r[3] = p.ram[0x7EB50] & 0xFFFF;
                p.r[4] = 0x801A0000;
                p.r[4] = p.ram[0x696B9] & 0xFFFF;
                p.r[5] = 0x801A0000;
                p.r[5] = p.ram[0x696BB] & 0xFFFF;
                p.r[6] = 0x801A0000;
                p.r[6] = p.ram[0x696BD] & 0xFFFF;
                p.r[7] = 0x801A0000;
                p.r[7] = p.ram[0x696BF] & 0xFFFF;
                p.r[1] = 0x80200000;
                p.w16_ram(0x7EB4E, 0, 0u32 as u16);
                p.r[1] = 0x80200000;
                p.w16_ram(0x7EB50, 0, 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.w16_ram(0x696B9, 0, 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.w16_ram(0x696BB, 0, 0u32 as u16);
                p.w16(p.r[2].wrapping_add(0x0000018C), p.r[8] as u16);
                p.w16(p.r[2].wrapping_add(0x0000018E), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x00000188), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x0000018A), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x00000198), p.r[6] as u16);
                p.w16(p.r[2].wrapping_add(0x0000019A), p.r[7] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015B118 => {
                cyc += 27;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFEC0);
                p.w32(p.r[29].wrapping_add(0x0000013C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000138), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000134), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000130), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000012C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000128), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000124), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000120), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000011C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000118), p.r[16]);
                p.r[3] = p.r[4];
                p.r[18] = 0x00000000;
                p.r[5] = p.r[5] << 16;
                p.r[17] = ((p.r[5] as i32) >> 16) as u32;
                p.r[4] = p.r[17];
                p.r[2] = p.r[6] << 16;
                p.r[16] = ((p.r[2] as i32) >> 16) as u32;
                p.r[5] = p.r[16];
                p.r[20] = p.r[3];
                p.w16(p.r[29].wrapping_add(0x00000110), p.r[6] as u16);
                p.r[22] = p.r[7];
                p.r[21] = p.r16(p.r[29].wrapping_add(0x00000150)) as u32;
                p.r[30] = p.r16(p.r[29].wrapping_add(0x00000154)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[31] = 0x8015B184;
                p.r[19] = ((p.r[3] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8015D334; return;
            }
            0x8015B184 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0xFFFFFFFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8015B5B4; return; }
                cur_pc = 0x8015B18C;
            }
            0x8015B18C => {
                cyc += 35;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6C778];
                p.r[23] = 0x801B0000;
                p.r[23] = 0x801B2D66;
                p.w16_ram(0x6CB59, 16, p.r[20] as u16);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB54, 16, p.r[22] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB54, 24, 0u32 as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB55, 0, p.r[21] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB55, 8, p.r[30] as u8);
                p.r[2] = p.r[16] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB56, 16, p.r[3] as u8);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000004)) as u32;
                                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB56, 24, p.r[3] as u8);
                p.r[2] = p.r8(p.r[2]) as u32;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6CAC4];
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB54, 0, p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = (p.ram[0x6CB55] >> 24) & 0xFF;
                p.r[3] = p.r16(p.r[3].wrapping_add(0x00000012)) as u32;
                                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFFFFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8015B5B4; return; }
                cur_pc = 0x8015B218;
            }
            0x8015B218 => {
                cyc += 2;
                let b_taken = p.r[21] != 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000090);
                cur_pc = if b_taken { 0x8015B23C } else { 0x8015B220 };
            }
            0x8015B220 => {
                cyc += 5;
                p.r[4] = p.r[19];
                p.r[5] = p.r[17];
                p.r[6] = p.r[16];
                p.r[31] = 0x8015B234;
                p.r[7] = p.r[22] & 0xFFFF;
                p.cycles = cyc; p.pc = 0x8015B5E4; return;
            }
            0x8015B234 => {
                cyc += 2;
                p.r[18] = p.r[2];
                p.cycles = cyc; p.pc = 0x8015B5B0; return;
            }
            0x8015B23C => {
                cyc += 2;
                p.r[31] = 0x8015B244;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x80158C6C; return;
            }
            0x8015B244 => {
                cyc += 5;
                p.r[19] = p.r[2];
                p.r[2] = p.r[19] & 0xFF;
                p.r[2] = if p.r[18] < p.r[2] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[17] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8015B5B0; return; }
                cur_pc = 0x8015B258;
            }
            0x8015B258 => {
                cyc += 2;
                p.r[16] = p.r[23].wrapping_add(0x00000002);
                p.r[3] = p.r[17] & 0xFF;
                p.cycles = cyc; p.pc = 0x8015B260; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015b260(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015B260 => {
                cyc += 40;
                p.r[2] = p.r[29].wrapping_add(p.r[3]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000010)) as u32;
                                p.w16(p.r[16], p.r[2] as u16);
                p.r[2] = p.r[29].wrapping_add(p.r[3]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000090)) as u32;
                p.r[2] = p.r8(p.r[16].wrapping_add(0xFFFFFFEF)) as u32;
                p.w8(p.r[16].wrapping_add(0xFFFFFFF4), p.r[3] as u8);
                p.r[3] = p.r8(p.r[16].wrapping_add(0xFFFFFFF4)) as u32;
                p.r[2] = p.r[2] << 4;
                p.r[4] = 0x801B0000;
                p.r[4] = p.ram[0x6CAC7];
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[3]) as u32;
                                p.w8(p.r[16].wrapping_add(0xFFFFFFF7), p.r[2] as u8);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000002)) as u32;
                                p.w8(p.r[16].wrapping_add(0xFFFFFFF5), p.r[2] as u8);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000003)) as u32;
                                p.w8(p.r[16].wrapping_add(0xFFFFFFF6), p.r[2] as u8);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000004)) as u32;
                                p.w8(p.r[16].wrapping_add(0xFFFFFFF8), p.r[2] as u8);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000005)) as u32;
                                p.w8(p.r[16].wrapping_add(0xFFFFFFF9), p.r[2] as u8);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[16].wrapping_add(0xFFFFFFFC), p.r[2] as u8);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000006)) as u32;
                                p.w8(p.r[16].wrapping_add(0xFFFFFFFA), p.r[2] as u8);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000007)) as u32;
                p.r[4] = 0x00000000;
                p.r[31] = 0x8015B300;
                p.w8(p.r[16].wrapping_add(0xFFFFFFFB), p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x80158400; return;
            }
            0x8015B300 => {
                cyc += 7;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6CB44] & 0xFF;
                p.r[2] = p.r[2] & 0xFF;
                p.r[4] = p.r[2];
                p.r[3] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.w16(p.r[16].wrapping_add(0x00000002), p.r[2] as u16);
                if b_taken { p.cycles = cyc; p.pc = 0x8015B594; return; }
                cur_pc = 0x8015B31C;
            }
            0x8015B31C => {
                cyc += 48;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x00000001;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53B3;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1], p.r[3] as u8);
                p.r[3] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A539A;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], 0u32 as u16);
                p.r[3] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53A6;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[20] as u16);
                p.r[3] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[4] = p.r8(p.r[16].wrapping_add(0xFFFFFFE9)) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53AE;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[4] as u16);
                p.r[3] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[4] = p.r8(p.r[16].wrapping_add(0xFFFFFFEF)) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                cur_pc = 0x8015B3DC;
            }
            0x8015B3DC => {
                cyc += 22;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53A8;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[4] as u16);
                p.r[3] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000110)) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53AA;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[8] as u16);
                p.r[2] = p.r[20] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = 0x00000021;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x8015B460 } else { 0x8015B434 };
            }
            0x8015B434 => {
                cyc += 11;
                p.r[3] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53A0;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[21] as u16);
                cur_pc = 0x8015B460;
            }
            0x8015B460 => {
                cyc += 48;
                p.r[3] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53A2;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1], p.r[30] as u8);
                p.r[3] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[4] = p.r8(p.r[16].wrapping_add(0xFFFFFFF4)) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53AC;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[4] as u16);
                p.r[3] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53A4;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[22] as u16);
                p.r[3] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[4] = p.r8(p.r[16].wrapping_add(0xFFFFFFF7)) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53B0;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[4] as u16);
                p.r[3] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[4] = p.r16(p.r[16]) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                cur_pc = 0x8015B520;
            }
            0x8015B520 => {
                cyc += 9;
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5398;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[4] as u16);
                p.r[31] = 0x8015B544;
                p.cycles = cyc; p.pc = 0x80158D1C; return;
            }
            0x8015B544 => {
                cyc += 4;
                p.r[3] = (p.r16(p.r[16]) as i16 as i32) as u32;
                p.r[2] = 0x000000FF;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x8015B568 } else { 0x8015B554 };
            }
            0x8015B554 => {
                cyc += 3;
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[31] = 0x8015B560;
                p.cycles = cyc; p.pc = 0x80158F54; return;
            }
            0x8015B560 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8015B57C; return;
            }
            0x8015B568 => {
                cyc += 2;
                p.r[31] = 0x8015B570;
                p.cycles = cyc; p.pc = 0x80159630; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015b570(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015B570 => {
                cyc += 3;
                p.r[4] = p.r[19] & 0xFF;
                p.r[31] = 0x8015B57C;
                p.r[5] = p.r[2] & 0xFFFF;
                p.cycles = cyc; p.pc = 0x801586A4; return;
            }
            0x8015B57C => {
                cyc += 6;
                p.r[3] = 0x801B0000;
                p.r[3] = ((p.ram[0x6CB5A] >> 16) as i16 as i32) as u32;
                p.r[2] = 0x00000001;
                p.r[2] = p.r[2] << (p.r[3] & 31);
                p.r[18] = p.r[18] | p.r[2];
                cur_pc = 0x8015B598;
            }
            0x8015B594 => {
                cyc += 1;
                p.r[18] = 0xFFFFFFFF;
                cur_pc = 0x8015B598;
            }
            0x8015B598 => {
                cyc += 6;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = p.r[17] & 0xFF;
                p.r[3] = p.r[19] & 0xFF;
                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[17] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8015B260; return; }
                cur_pc = 0x8015B5B0;
            }
            0x8015B5B0 => {
                cyc += 1;
                p.r[2] = p.r[18];
                cur_pc = 0x8015B5B4;
            }
            0x8015B5B4 => {
                cyc += 12;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000013C));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000138));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000134));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000130));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000012C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000128));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000124));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000120));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000011C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000118));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000140);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015B5E4 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = 0x00000000;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CB44] & 0xFF;
                p.r[17] = 0x00000000;
                let b_taken = p.r[2] == 0u32;
                p.r[21] = p.r[7];
                cur_pc = if b_taken { 0x8015B718 } else { 0x8015B61C };
            }
            0x8015B61C => {
                cyc += 6;
                p.r[2] = p.r[6] << 16;
                p.r[20] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[4] << 16;
                p.r[19] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[5] << 16;
                p.r[18] = ((p.r[2] as i32) >> 16) as u32;
                cur_pc = 0x8015B634;
            }
            0x8015B634 => {
                cyc += 13;
                p.r[4] = p.r[16] & 0xFF;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[5] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53A4;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[3] = (p.r16(p.r[1]) as i16 as i32) as u32;
                p.r[2] = p.r[21] & 0xFFFF;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x8015B6FC } else { 0x8015B668 };
            }
            0x8015B668 => {
                cyc += 7;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53AA;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = (p.r16(p.r[1]) as i16 as i32) as u32;
                                let b_taken = p.r[2] != p.r[20];
                cur_pc = if b_taken { 0x8015B6FC } else { 0x8015B684 };
            }
            0x8015B684 => {
                cyc += 7;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53A6;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = (p.r16(p.r[1]) as i16 as i32) as u32;
                                let b_taken = p.r[2] != p.r[19];
                cur_pc = if b_taken { 0x8015B6FC } else { 0x8015B6A0 };
            }
            0x8015B6A0 => {
                cyc += 7;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53AE;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = (p.r16(p.r[1]) as i16 as i32) as u32;
                                let b_taken = p.r[2] != p.r[18];
                p.r[2] = 0x000000FF;
                cur_pc = if b_taken { 0x8015B6FC } else { 0x8015B6BC };
            }
            0x8015B6BC => {
                cyc += 7;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5398;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[3] = (p.r16(p.r[1]) as i16 as i32) as u32;
                                let b_taken = p.r[3] != p.r[2];
                p.r[2] = p.r[16] & 0xFF;
                cur_pc = if b_taken { 0x8015B6E8 } else { 0x8015B6D8 };
            }
            0x8015B6D8 => {
                cyc += 2;
                p.r[31] = 0x8015B6E0;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x801595E4; return;
            }
            0x8015B6E0 => {
                cyc += 2;
                cur_pc = 0x8015B6FC;
            }
            0x8015B6E8 => {
                cyc += 4;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CB5A, 16, p.r[2] as u16);
                p.r[31] = 0x8015B6F8;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80158B90; return;
            }
            0x8015B6F8 => {
                cyc += 1;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                cur_pc = 0x8015B6FC;
            }
            0x8015B6FC => {
                cyc += 7;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6CB44] & 0xFF;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = p.r[16] & 0xFF;
                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8015B634 } else { 0x8015B718 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015B718 => {
                cyc += 10;
                p.r[2] = p.r[17];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015B740 => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[9] = p.r[5];
                p.r[7] = p.r[6];
                p.r[5] = p.r16(p.r[29].wrapping_add(0x00000030)) as u32;
                p.r[6] = p.r16(p.r[29].wrapping_add(0x00000034)) as u32;
                p.r[8] = p.r[4];
                p.r[4] = p.r[5] & 0xFFFF;
                p.r[3] = p.r[6] & 0xFFFF;
                let b_taken = p.r[4] != p.r[3];
                p.r[2] = if p.r[3] < p.r[4] { 1 } else { 0 };
                cur_pc = if b_taken { 0x8015B778 } else { 0x8015B76C };
            }
            0x8015B76C => {
                cyc += 3;
                p.r[3] = 0x00000040;
                p.r[4] = p.r[5];
                p.cycles = cyc; p.pc = 0x8015B7F4; return;
            }
            0x8015B778 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 6;
                if b_taken { p.cycles = cyc; p.pc = 0x8015B7B8; return; }
                cur_pc = 0x8015B780;
            }
            0x8015B780 => {
                cyc += 3;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8015B790; return; }
                cur_pc = 0x8015B78C;
            }
            0x8015B78C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015B78C); return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015b790(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015B790 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x8015B7A8 } else { 0x8015B79C };
            }
            0x8015B79C => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x8015B7A8 } else { 0x8015B7A4 };
            }
            0x8015B7A4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015B7A4); return;
            }
            0x8015B7A8 => {
                cyc += 4;
                p.r[2] = p.lo;
                p.r[4] = p.r[5];
                p.r[3] = p.r[2];
                cur_pc = 0x8015B7F4;
            }
            0x8015B7B8 => {
                cyc += 4;
                p.r[2] = p.r[4] << 6;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x8015B7CC } else { 0x8015B7C8 };
            }
            0x8015B7C8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015B7C8); return;
            }
            0x8015B7CC => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x8015B7E4 } else { 0x8015B7D8 };
            }
            0x8015B7D8 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x8015B7E4 } else { 0x8015B7E0 };
            }
            0x8015B7E0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015B7E0); return;
            }
            0x8015B7E4 => {
                cyc += 4;
                p.r[2] = p.lo;
                p.r[4] = p.r[6];
                p.r[3] = 0x0000007F;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                cur_pc = 0x8015B7F4;
            }
            0x8015B7F4 => {
                cyc += 11;
                p.r[2] = p.r[4] & 0xFFFF;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r[3] & 0xFFFF;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[4] = 0x00000021;
                p.r[5] = p.r[8] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[6] = p.r[9] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.r[31] = 0x8015B820;
                p.r[7] = p.r[7] & 0xFFFF;
                p.cycles = cyc; p.pc = 0x8015B118; return;
            }
            0x8015B820 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015B830 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r[4] << 16;
                p.r[4] = 0x00000021;
                p.r[3] = p.r[5] << 16;
                p.r[5] = ((p.r[2] as i32) >> 16) as u32;
                p.r[7] = p.r[6] & 0xFFFF;
                p.r[31] = 0x8015B854;
                p.r[6] = ((p.r[3] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8015B5E4; return;
            }
            0x8015B854 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015B864 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015B86C => {
                cyc += 25;
                p.r[9] = p.r[4] << 16;
                p.r[8] = p.r[9] >> 24;
                p.r[3] = p.r[8] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[8]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[8]);
                p.r[2] = p.r[4] & 0xFF;
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80200000;
                p.r[1] = 0x801FA3C4;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[8]);
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CB59, 16, p.r[4] as u16);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[3].wrapping_add(0x00000074), p.r[5] as u16);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000074)) as u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.r[9] = ((p.r[9] as i32) >> 16) as u32;
                p.r[2] = if p.r[2] < 0x00000080 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w16(p.r[3].wrapping_add(0x00000076), p.r[6] as u16);
                cur_pc = if b_taken { 0x8015B8D8 } else { 0x8015B8D0 };
            }
            0x8015B8D0 => {
                cyc += 2;
                p.r[2] = 0x0000007F;
                p.w16(p.r[3].wrapping_add(0x00000074), p.r[2] as u16);
                cur_pc = 0x8015B8D8;
            }
            0x8015B8D8 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000076)) as u32;
                                p.r[2] = if p.r[2] < 0x00000080 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000007F;
                cur_pc = if b_taken { 0x8015B8F0 } else { 0x8015B8EC };
            }
            0x8015B8EC => {
                cyc += 1;
                p.w16(p.r[3].wrapping_add(0x00000076), p.r[2] as u16);
                cur_pc = 0x8015B8F0;
            }
            0x8015B8F0 => {
                cyc += 11;
                p.r[3] = p.r[5] & 0xFFFF;
                p.r[2] = p.r[3] << 7;
                p.r[10] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r[6] & 0xFFFF;
                p.r[2] = p.r[3] << 7;
                p.r[8] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[7] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x8015B9DC; return; }
                cur_pc = 0x8015B91C;
            }
            0x8015B91C => {
                cyc += 5;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CB44] & 0xFF;
                                let b_taken = p.r[2] == 0u32;
                p.r[5] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8015B9DC; return; }
                cur_pc = 0x8015B930;
            }
            0x8015B930 => {
                cyc += 5;
                p.r[9] = p.r[9] & 0xFFFF;
                p.r[6] = 0x801A0000;
                p.r[6] = 0x801A5200;
                p.r[7] = 0x801A5202;
                p.r[2] = p.r[5] << 16;
                cur_pc = 0x8015B944;
            }
            0x8015B944 => {
                cyc += 13;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53A6;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[1]) as u32;
                                let b_taken = p.r[2] != p.r[9];
                p.r[2] = p.r[5].wrapping_add(0x00000001);
                if b_taken { p.cycles = cyc; p.pc = 0x8015B9BC; return; }
                cur_pc = 0x8015B978;
            }
            0x8015B978 => {
                cyc += 17;
                p.r[2] = p.r[4] << 19;
                p.r[2] = ((p.r[2] as i32) >> 15) as u32;
                p.r[3] = p.r[2].wrapping_add(p.r[6]);
                p.w16(p.r[3], p.r[10] as u16);
                p.r[2] = p.r[2].wrapping_add(p.r[7]);
                p.w16(p.r[2], p.r[8] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5380;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1]) as u32;
                                p.r[2] = p.r[2] | 0x3;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5380;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1], p.r[2] as u8);
                p.r[2] = p.r[5].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x8015B9BC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015b9bc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015B9BC => {
                cyc += 8;
                p.r[5] = p.r[2];
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6CB44] & 0xFF;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[5] << 16;
                if b_taken { p.cycles = cyc; p.pc = 0x8015B944; return; }
                cur_pc = 0x8015B9DC;
            }
            0x8015B9DC => {
                cyc += 4;
                p.r[2] = 0x801B0000;
                p.r[2] = ((p.ram[0x6CB59] >> 16) as i16 as i32) as u32;
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015B9EC => {
                cyc += 28;
                p.r[7] = p.r[4] & 0xFF00;
                p.r[7] = ((p.r[7] as i32) >> 8) as u32;
                p.r[2] = p.r[7] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[7]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[7]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[4] & 0xFF;
                p.r[3] = p.r[3] << 2;
                p.r[1] = 0x80200000;
                p.r[1] = 0x801FA3C4;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[1]);
                p.r[2] = p.r[2].wrapping_sub(p.r[7]);
                p.r[7] = 0x801B0000;
                p.r[7] = 0x801B2D66;
                p.w16_ram(0x6CB59, 16, p.r[4] as u16);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r16(p.r[2].wrapping_add(0x00000074)) as u32;
                                p.w16(p.r[5], p.r[3] as u16);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000076)) as u32;
                                p.w16(p.r[6], p.r[2] as u16);
                p.r[2] = ((p.ram[0x6CB59] >> 16) as i16 as i32) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015BA5C => {
                cyc += 21;
                p.r[5] = p.r[4] & 0xFF00;
                p.r[5] = ((p.r[5] as i32) >> 8) as u32;
                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                p.r[3] = p.r[4] & 0xFF;
                p.r[3] = p.r[3] << 2;
                p.r[1] = 0x80200000;
                p.r[1] = 0x801FA3C4;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[1]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CB59, 16, p.r[4] as u16);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = (p.r16(p.r[2].wrapping_add(0x00000074)) as i16 as i32) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015BAB0 => {
                cyc += 21;
                p.r[5] = p.r[4] & 0xFF00;
                p.r[5] = ((p.r[5] as i32) >> 8) as u32;
                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                p.r[3] = p.r[4] & 0xFF;
                p.r[3] = p.r[3] << 2;
                p.r[1] = 0x80200000;
                p.r[1] = 0x801FA3C4;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[1]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CB59, 16, p.r[4] as u16);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = (p.r16(p.r[2].wrapping_add(0x00000076)) as i16 as i32) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015BB04 => {
                cyc += 8;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CB44] & 0xFF;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                let b_taken = p.r[2] == 0u32;
                p.r[16] = 0x00000000;
                cur_pc = if b_taken { 0x8015BB8C } else { 0x8015BB24 };
            }
            0x8015BB24 => {
                cyc += 3;
                p.r[2] = p.r[4] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[16] & 0xFF;
                cur_pc = 0x8015BB30;
            }
            0x8015BB30 => {
                cyc += 12;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53A6;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = (p.r16(p.r[1]) as i16 as i32) as u32;
                                let b_taken = p.r[2] != p.r[17];
                p.r[2] = p.r[16] & 0xFF;
                cur_pc = if b_taken { 0x8015BB70 } else { 0x8015BB60 };
            }
            0x8015BB60 => {
                cyc += 4;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CB5A, 16, p.r[2] as u16);
                p.r[31] = 0x8015BB70;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80158B90; return;
            }
            0x8015BB70 => {
                cyc += 7;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6CB44] & 0xFF;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = p.r[16] & 0xFF;
                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[16] & 0xFF;
                cur_pc = if b_taken { 0x8015BB30 } else { 0x8015BB8C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015BB8C => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015BBA0 => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[17] = p.r[6];
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[16] = ((p.r[5] as i32) >> 16) as u32;
                p.r[31] = 0x8015BBCC;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x8015D334; return;
            }
            0x8015BBCC => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x8015BBFC } else { 0x8015BBD4 };
            }
            0x8015BBD4 => {
                cyc += 10;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6C778];
                p.r[3] = p.r[16] << 4;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[2].wrapping_add(0x00000001), p.r[17] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6C778];
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000001)) as u32;
                cur_pc = 0x8015BBFC;
            }
            0x8015BBFC => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015BC10 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[16] = ((p.r[5] as i32) >> 16) as u32;
                p.r[31] = 0x8015BC34;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x8015D334; return;
            }
            0x8015BC34 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x8015BC50 } else { 0x8015BC3C };
            }
            0x8015BC3C => {
                cyc += 5;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6C778];
                p.r[2] = p.r[16] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                cur_pc = 0x8015BC50;
            }
            0x8015BC50 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015BC60 => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[17] = p.r[6];
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[16] = ((p.r[5] as i32) >> 16) as u32;
                p.r[31] = 0x8015BC8C;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x8015D334; return;
            }
            0x8015BC8C => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0xFFFFFFFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8015BCBC; return; }
                cur_pc = 0x8015BC94;
            }
            0x8015BC94 => {
                cyc += 10;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6C778];
                p.r[3] = p.r[16] << 4;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[2].wrapping_add(0x00000004), p.r[17] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6C778];
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000004)) as u32;
                p.cycles = cyc; p.pc = 0x8015BCBC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015bcbc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015BCBC => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015BCD0 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[16] = ((p.r[5] as i32) >> 16) as u32;
                p.r[31] = 0x8015BCF4;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x8015D334; return;
            }
            0x8015BCF4 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x8015BD10 } else { 0x8015BCFC };
            }
            0x8015BCFC => {
                cyc += 5;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6C778];
                p.r[2] = p.r[16] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000004)) as u32;
                cur_pc = 0x8015BD10;
            }
            0x8015BD10 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015BD20 => {
                cyc += 37;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[8] = p.r[4] << 16;
                p.r[3] = p.r[8] >> 24;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[16] = p.r[4];
                p.r[23] = p.r[5];
                p.r[20] = p.r[7];
                p.r[4] = p.r[4] & 0xFF;
                p.r[4] = p.r[4] << 2;
                p.r[18] = ((p.r[8] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 2;
                p.r[5] = p.r[5] << 16;
                p.r[1] = 0x80200000;
                p.r[1] = 0x801FA3C4;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r32(p.r[1]);
                p.r[6] = p.r[6] << 16;
                p.r[17] = ((p.r[6] as i32) >> 16) as u32;
                p.r[4] = ((p.r[5] as i32) >> 16) as u32;
                p.r[22] = p.r16(p.r[29].wrapping_add(0x00000050)) as u32;
                p.r[5] = p.r[17];
                p.r[31] = 0x8015BDB4;
                p.r[19] = p.r[2].wrapping_add(p.r[3]);
                p.cycles = cyc; p.pc = 0x8015D334; return;
            }
            0x8015BDB4 => {
                cyc += 8;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CB44] & 0xFF;
                p.r[21] = 0x00000000;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CB59, 16, p.r[16] as u16);
                p.r[2] = if p.r[21] < p.r[2] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[11] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8015C27C; return; }
                cur_pc = 0x8015BDD4;
            }
            0x8015BDD4 => {
                cyc += 11;
                p.r[8] = p.r[18];
                p.r[7] = p.r[20] & 0xFFFF;
                p.r[14] = 0x00003F01;
                p.r[6] = p.r[17];
                p.r[15] = p.r[6] << 4;
                p.r[13] = 0x0000007F;
                p.r[12] = 0x0000003F;
                p.r[16] = 0x801A0000;
                p.r[16] = 0x801A5200;
                p.r[17] = 0x801A5202;
                p.r[2] = p.r[11] & 0xFF;
                cur_pc = 0x8015BE00;
            }
            0x8015BE00 => {
                cyc += 12;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[4] = p.r[3] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53A6;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = (p.r16(p.r[1]) as i16 as i32) as u32;
                                let b_taken = p.r[2] != p.r[8];
                if b_taken { p.cycles = cyc; p.pc = 0x8015C260; return; }
                cur_pc = 0x8015BE30;
            }
            0x8015BE30 => {
                cyc += 7;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53AA;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = (p.r16(p.r[1]) as i16 as i32) as u32;
                                let b_taken = p.r[2] != p.r[6];
                p.r[2] = p.r[23] << 16;
                if b_taken { p.cycles = cyc; p.pc = 0x8015C260; return; }
                cur_pc = 0x8015BE4C;
            }
            0x8015BE4C => {
                cyc += 7;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53AE;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = (p.r16(p.r[1]) as i16 as i32) as u32;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x8015C260; return; }
                cur_pc = 0x8015BE68;
            }
            0x8015BE68 => {
                cyc += 8;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000012)) as u32;
                                p.r[2] = p.r[2] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.r[2] = (p.r16(p.r[2].wrapping_add(0x0000004E)) as i16 as i32) as u32;
                                let b_taken = p.r[2] != p.r[7];
                cur_pc = if b_taken { 0x8015BEAC } else { 0x8015BE88 };
            }
            0x8015BE88 => {
                cyc += 9;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CAC4];
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53A0;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = (p.r16(p.r[1]) as i16 as i32) as u32;
                p.r[4] = p.r8(p.r[2].wrapping_add(0x00000018)) as u32;
                p.r[2] = p.r[3] << 14;
                cur_pc = 0x8015BF10;
            }
            0x8015BEAC => {
                cyc += 3;
                p.op_div(p.r[7], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8015BEBC } else { 0x8015BEB8 };
            }
            0x8015BEB8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015BEB8); return;
            }
            0x8015BEBC => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x8015BED4 } else { 0x8015BEC8 };
            }
            0x8015BEC8 => {
                cyc += 2;
                let b_taken = p.r[7] != p.r[1];
                cur_pc = if b_taken { 0x8015BED4 } else { 0x8015BED0 };
            }
            0x8015BED0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015BED0); return;
            }
            0x8015BED4 => {
                cyc += 15;
                p.r[3] = p.lo;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53A0;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = (p.r16(p.r[1]) as i16 as i32) as u32;
                                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CAC4];
                                p.r[4] = p.r8(p.r[2].wrapping_add(0x00000018)) as u32;
                p.r[3] = p.lo;
                                                p.r[2] = p.r[3] << 14;
                cur_pc = 0x8015BF10;
            }
            0x8015BF10 => {
                cyc += 8;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[4], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[14]);
                let b_taken = p.r[14] != 0u32;
                cur_pc = if b_taken { 0x8015BF34 } else { 0x8015BF30 };
            }
            0x8015BF30 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015BF30); return;
            }
            0x8015BF34 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[14] != p.r[1];
                p.r[1] = 0x80000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8015BF4C; return; }
                cur_pc = 0x8015BF40;
            }
            0x8015BF40 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                if b_taken { p.cycles = cyc; p.pc = 0x8015BF4C; return; }
                cur_pc = 0x8015BF48;
            }
            0x8015BF48 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015BF48); return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015bf4c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015BF4C => {
                cyc += 34;
                p.r[9] = p.lo;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6C778];
                                p.r[2] = p.r[15].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                                p.op_mult(p.r[9], p.r[2]);
                p.r[3] = p.r[11] & 0xFF;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53AC;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = (p.r16(p.r[1]) as i16 as i32) as u32;
                p.r[5] = 0x801B0000;
                p.r[5] = p.ram[0x6CAC7];
                p.r[2] = p.r[15].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000002)) as u32;
                p.r[3] = p.lo;
                                                p.op_mult(p.r[3], p.r[2]);
                p.r[3] = p.lo;
                                                p.op_divu(p.r[3], p.r[14]);
                let b_taken = p.r[14] != 0u32;
                cur_pc = if b_taken { 0x8015BFD8 } else { 0x8015BFD4 };
            }
            0x8015BFD4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015BFD4); return;
            }
            0x8015BFD8 => {
                cyc += 10;
                p.r[3] = p.lo;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000074)) as u32;
                                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_divu(p.r[2], p.r[13]);
                let b_taken = p.r[13] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x8015C004 } else { 0x8015C000 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

