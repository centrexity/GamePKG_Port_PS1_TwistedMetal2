// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8015C644 {
        if v_pc >= 0x8015B5B4 && v_pc <= 0x8015B790 { f_8015b5b4(p); return; }
        if v_pc >= 0x8015B79C && v_pc <= 0x8015B91C { f_8015b79c(p); return; }
        if v_pc >= 0x8015B930 && v_pc <= 0x8015BBCC { f_8015b930(p); return; }
        if v_pc >= 0x8015BBD4 && v_pc <= 0x8015BE4C { f_8015bbd4(p); return; }
        if v_pc >= 0x8015BE68 && v_pc <= 0x8015C030 { f_8015be68(p); return; }
        if v_pc >= 0x8015C050 && v_pc <= 0x8015C1A8 { f_8015c050(p); return; }
        if v_pc >= 0x8015C1AC && v_pc <= 0x8015C394 { f_8015c1ac(p); return; }
        if v_pc >= 0x8015C3A0 && v_pc <= 0x8015C63C { f_8015c3a0(p); return; }
    } else {
        if v_pc >= 0x8015C644 && v_pc <= 0x8015C7D0 { f_8015c644(p); return; }
        if v_pc >= 0x8015C834 && v_pc <= 0x8015C954 { f_8015c834(p); return; }
        if v_pc >= 0x8015CA14 && v_pc <= 0x8015CC78 { f_8015ca14(p); return; }
        if v_pc >= 0x8015CCA8 && v_pc <= 0x8015CF30 { f_8015cca8(p); return; }
        if v_pc >= 0x8015CF38 && v_pc <= 0x8015D094 { f_8015cf38(p); return; }
        if v_pc >= 0x8015D09C && v_pc <= 0x8015D320 { f_8015d09c(p); return; }
        if v_pc >= 0x8015D334 && v_pc <= 0x8015D4D8 { f_8015d334(p); return; }
        if v_pc >= 0x8015D510 && v_pc <= 0x8015D69C { f_8015d510(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_8015b5b4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015B5B4 => {
                p.cycles += 12;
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
                p.pc = j_tgt;
                return;
            }
            0x8015B5E4 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002D10)) as u32;
                p.r[17] = 0u32.wrapping_add(0u32);
                let b_taken = p.r[2] == 0u32;
                p.r[21] = p.r[7].wrapping_add(0u32);
                p.pc = if b_taken { 0x8015B718 } else { 0x8015B61C };
            }
            0x8015B61C => {
                p.cycles += 6;
                p.r[2] = p.r[6] << 16;
                p.r[20] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[4] << 16;
                p.r[19] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[5] << 16;
                p.r[18] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x8015B634;
            }
            0x8015B634 => {
                p.cycles += 13;
                p.r[4] = p.r[16] & 0xFF;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[5] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053A4);
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[2] = p.r[21] & 0xFFFF;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x8015B6FC } else { 0x8015B668 };
            }
            0x8015B668 => {
                p.cycles += 7;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053AA);
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                                let b_taken = p.r[2] != p.r[20];
                p.pc = if b_taken { 0x8015B6FC } else { 0x8015B684 };
            }
            0x8015B684 => {
                p.cycles += 7;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053A6);
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                                let b_taken = p.r[2] != p.r[19];
                p.pc = if b_taken { 0x8015B6FC } else { 0x8015B6A0 };
            }
            0x8015B6A0 => {
                p.cycles += 7;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053AE);
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                                let b_taken = p.r[2] != p.r[18];
                p.r[2] = 0u32 | 0xFF;
                p.pc = if b_taken { 0x8015B6FC } else { 0x8015B6BC };
            }
            0x8015B6BC => {
                p.cycles += 7;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005398);
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                                let b_taken = p.r[3] != p.r[2];
                p.r[2] = p.r[16] & 0xFF;
                p.pc = if b_taken { 0x8015B6E8 } else { 0x8015B6D8 };
            }
            0x8015B6D8 => {
                p.cycles += 2;
                p.r[31] = 0x8015B6E0;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = 0x801595E4;
                return;
            }
            0x8015B6E0 => {
                p.cycles += 2;
                p.pc = 0x8015B6FC;
            }
            0x8015B6E8 => {
                p.cycles += 4;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002D6A), p.r[2] as u16);
                p.r[31] = 0x8015B6F8;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80158B90;
                return;
            }
            0x8015B6F8 => {
                p.cycles += 1;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = 0x8015B6FC;
            }
            0x8015B6FC => {
                p.cycles += 7;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00002D10)) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = p.r[16] & 0xFF;
                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8015B634 } else { 0x8015B718 };
                if p.cycles >= p.next_event { return; }
            }
            0x8015B718 => {
                p.cycles += 10;
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                p.pc = j_tgt;
                return;
            }
            0x8015B740 => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[9] = p.r[5].wrapping_add(0u32);
                p.r[7] = p.r[6].wrapping_add(0u32);
                p.r[5] = p.r16(p.r[29].wrapping_add(0x00000030)) as u32;
                p.r[6] = p.r16(p.r[29].wrapping_add(0x00000034)) as u32;
                p.r[8] = p.r[4].wrapping_add(0u32);
                p.r[4] = p.r[5] & 0xFFFF;
                p.r[3] = p.r[6] & 0xFFFF;
                let b_taken = p.r[4] != p.r[3];
                p.r[2] = if p.r[3] < p.r[4] { 1 } else { 0 };
                p.pc = if b_taken { 0x8015B778 } else { 0x8015B76C };
            }
            0x8015B76C => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x40;
                p.r[4] = p.r[5].wrapping_add(0u32);
                p.pc = 0x8015B7F4;
                return;
            }
            0x8015B778 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 6;
                p.pc = if b_taken { 0x8015B7B8 } else { 0x8015B780 };
                if b_taken { return; }
            }
            0x8015B780 => {
                p.cycles += 3;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x8015B790 } else { 0x8015B78C };
            }
            0x8015B78C => {
                p.cycles += 1;
                p.on_break(0x8015B78C);
                return;
            }
            0x8015B790 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8015B7A8 } else { 0x8015B79C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015b79c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015B79C => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x8015B7A8 } else { 0x8015B7A4 };
            }
            0x8015B7A4 => {
                p.cycles += 1;
                p.on_break(0x8015B7A4);
                return;
            }
            0x8015B7A8 => {
                p.cycles += 4;
                p.r[2] = p.lo;
                p.r[4] = p.r[5].wrapping_add(0u32);
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8015B7F4;
            }
            0x8015B7B8 => {
                p.cycles += 4;
                p.r[2] = p.r[4] << 6;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x8015B7CC } else { 0x8015B7C8 };
            }
            0x8015B7C8 => {
                p.cycles += 1;
                p.on_break(0x8015B7C8);
                return;
            }
            0x8015B7CC => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8015B7E4 } else { 0x8015B7D8 };
            }
            0x8015B7D8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x8015B7E4 } else { 0x8015B7E0 };
            }
            0x8015B7E0 => {
                p.cycles += 1;
                p.on_break(0x8015B7E0);
                return;
            }
            0x8015B7E4 => {
                p.cycles += 4;
                p.r[2] = p.lo;
                p.r[4] = p.r[6].wrapping_add(0u32);
                p.r[3] = 0u32 | 0x7F;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.pc = 0x8015B7F4;
            }
            0x8015B7F4 => {
                p.cycles += 11;
                p.r[2] = p.r[4] & 0xFFFF;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r[3] & 0xFFFF;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[4] = 0u32 | 0x21;
                p.r[5] = p.r[8] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[6] = p.r[9] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.r[31] = 0x8015B820;
                p.r[7] = p.r[7] & 0xFFFF;
                p.pc = 0x8015B118;
                return;
            }
            0x8015B820 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                p.pc = j_tgt;
                return;
            }
            0x8015B830 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r[4] << 16;
                p.r[4] = 0u32 | 0x21;
                p.r[3] = p.r[5] << 16;
                p.r[5] = ((p.r[2] as i32) >> 16) as u32;
                p.r[7] = p.r[6] & 0xFFFF;
                p.r[31] = 0x8015B854;
                p.r[6] = ((p.r[3] as i32) >> 16) as u32;
                p.pc = 0x8015B5E4;
                return;
            }
            0x8015B854 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x8015B864 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015B86C => {
                p.cycles += 25;
                p.r[9] = p.r[4] << 16;
                p.r[8] = p.r[9] >> 24;
                p.r[3] = p.r[8] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[8]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[8]);
                p.r[2] = p.r[4] & 0xFF;
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80200000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFA3C4);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[8]);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002D66), p.r[4] as u16);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[3].wrapping_add(0x00000074), p.r[5] as u16);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000074)) as u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.r[9] = ((p.r[9] as i32) >> 16) as u32;
                p.r[2] = if p.r[2] < 0x00000080 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w16(p.r[3].wrapping_add(0x00000076), p.r[6] as u16);
                p.pc = if b_taken { 0x8015B8D8 } else { 0x8015B8D0 };
            }
            0x8015B8D0 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x7F;
                p.w16(p.r[3].wrapping_add(0x00000074), p.r[2] as u16);
                p.pc = 0x8015B8D8;
            }
            0x8015B8D8 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000076)) as u32;
                                p.r[2] = if p.r[2] < 0x00000080 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x7F;
                p.pc = if b_taken { 0x8015B8F0 } else { 0x8015B8EC };
            }
            0x8015B8EC => {
                p.cycles += 1;
                p.w16(p.r[3].wrapping_add(0x00000076), p.r[2] as u16);
                p.pc = 0x8015B8F0;
            }
            0x8015B8F0 => {
                p.cycles += 11;
                p.r[3] = p.r[5] & 0xFFFF;
                p.r[2] = p.r[3] << 7;
                p.r[10] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r[6] & 0xFFFF;
                p.r[2] = p.r[3] << 7;
                p.r[8] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[7] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8015B9DC } else { 0x8015B91C };
                if b_taken { return; }
            }
            0x8015B91C => {
                p.cycles += 5;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002D10)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8015B9DC } else { 0x8015B930 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015b930(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015B930 => {
                p.cycles += 5;
                p.r[9] = p.r[9] & 0xFFFF;
                p.r[6] = 0x801A0000;
                p.r[6] = p.r[6].wrapping_add(0x00005200);
                p.r[7] = p.r[6].wrapping_add(0x00000002);
                p.r[2] = p.r[5] << 16;
                p.pc = 0x8015B944;
            }
            0x8015B944 => {
                p.cycles += 13;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053A6);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != p.r[9];
                p.r[2] = p.r[5].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8015B9BC } else { 0x8015B978 };
            }
            0x8015B978 => {
                p.cycles += 17;
                p.r[2] = p.r[4] << 19;
                p.r[2] = ((p.r[2] as i32) >> 15) as u32;
                p.r[3] = p.r[2].wrapping_add(p.r[6]);
                p.w16(p.r[3].wrapping_add(0x00000000), p.r[10] as u16);
                p.r[2] = p.r[2].wrapping_add(p.r[7]);
                p.w16(p.r[2].wrapping_add(0x00000000), p.r[8] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005380);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] | 0x3;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005380);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = p.r[5].wrapping_add(0x00000001);
                p.pc = 0x8015B9BC;
            }
            0x8015B9BC => {
                p.cycles += 8;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.r[3] = 0x801B0000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00002D10)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[5] << 16;
                p.pc = if b_taken { 0x8015B944 } else { 0x8015B9DC };
                if p.cycles >= p.next_event { return; }
            }
            0x8015B9DC => {
                p.cycles += 4;
                p.r[2] = 0x801B0000;
                p.r[2] = (p.r16(p.r[2].wrapping_add(0x00002D66)) as i16 as i32) as u32;
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                p.pc = j_tgt;
                return;
            }
            0x8015B9EC => {
                p.cycles += 28;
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
                p.r[1] = p.r[1].wrapping_add(0xFFFFA3C4);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.r[2] = p.r[2].wrapping_sub(p.r[7]);
                p.r[7] = 0x801B0000;
                p.r[7] = p.r[7].wrapping_add(0x00002D66);
                p.w16(p.r[7].wrapping_add(0x00000000), p.r[4] as u16);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r16(p.r[2].wrapping_add(0x00000074)) as u32;
                                p.w16(p.r[5].wrapping_add(0x00000000), p.r[3] as u16);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000076)) as u32;
                                p.w16(p.r[6].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = (p.r16(p.r[7].wrapping_add(0x00000000)) as i16 as i32) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015BA5C => {
                p.cycles += 21;
                p.r[5] = p.r[4] & 0xFF00;
                p.r[5] = ((p.r[5] as i32) >> 8) as u32;
                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                p.r[3] = p.r[4] & 0xFF;
                p.r[3] = p.r[3] << 2;
                p.r[1] = 0x80200000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFA3C4);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002D66), p.r[4] as u16);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = (p.r16(p.r[2].wrapping_add(0x00000074)) as i16 as i32) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015BAB0 => {
                p.cycles += 21;
                p.r[5] = p.r[4] & 0xFF00;
                p.r[5] = ((p.r[5] as i32) >> 8) as u32;
                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                p.r[3] = p.r[4] & 0xFF;
                p.r[3] = p.r[3] << 2;
                p.r[1] = 0x80200000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFA3C4);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002D66), p.r[4] as u16);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = (p.r16(p.r[2].wrapping_add(0x00000076)) as i16 as i32) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015BB04 => {
                p.cycles += 8;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002D10)) as u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                let b_taken = p.r[2] == 0u32;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8015BB8C } else { 0x8015BB24 };
            }
            0x8015BB24 => {
                p.cycles += 3;
                p.r[2] = p.r[4] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[16] & 0xFF;
                p.pc = 0x8015BB30;
            }
            0x8015BB30 => {
                p.cycles += 12;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053A6);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                                let b_taken = p.r[2] != p.r[17];
                p.r[2] = p.r[16] & 0xFF;
                p.pc = if b_taken { 0x8015BB70 } else { 0x8015BB60 };
            }
            0x8015BB60 => {
                p.cycles += 4;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002D6A), p.r[2] as u16);
                p.r[31] = 0x8015BB70;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80158B90;
                return;
            }
            0x8015BB70 => {
                p.cycles += 7;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00002D10)) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = p.r[16] & 0xFF;
                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[16] & 0xFF;
                p.pc = if b_taken { 0x8015BB30 } else { 0x8015BB8C };
                if p.cycles >= p.next_event { return; }
            }
            0x8015BB8C => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                p.pc = j_tgt;
                return;
            }
            0x8015BBA0 => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[17] = p.r[6].wrapping_add(0u32);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[16] = ((p.r[5] as i32) >> 16) as u32;
                p.r[31] = 0x8015BBCC;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8015D334;
                return;
            }
            0x8015BBCC => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8015BBFC } else { 0x8015BBD4 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015bbd4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015BBD4 => {
                p.cycles += 10;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00001DE0));
                p.r[3] = p.r[16] << 4;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[2].wrapping_add(0x00000001), p.r[17] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00001DE0));
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000001)) as u32;
                p.pc = 0x8015BBFC;
            }
            0x8015BBFC => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                p.pc = j_tgt;
                return;
            }
            0x8015BC10 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[16] = ((p.r[5] as i32) >> 16) as u32;
                p.r[31] = 0x8015BC34;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8015D334;
                return;
            }
            0x8015BC34 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8015BC50 } else { 0x8015BC3C };
            }
            0x8015BC3C => {
                p.cycles += 5;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00001DE0));
                p.r[2] = p.r[16] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                p.pc = 0x8015BC50;
            }
            0x8015BC50 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x8015BC60 => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[17] = p.r[6].wrapping_add(0u32);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[16] = ((p.r[5] as i32) >> 16) as u32;
                p.r[31] = 0x8015BC8C;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8015D334;
                return;
            }
            0x8015BC8C => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8015BCBC } else { 0x8015BC94 };
            }
            0x8015BC94 => {
                p.cycles += 10;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00001DE0));
                p.r[3] = p.r[16] << 4;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[2].wrapping_add(0x00000004), p.r[17] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00001DE0));
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000004)) as u32;
                p.pc = 0x8015BCBC;
            }
            0x8015BCBC => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                p.pc = j_tgt;
                return;
            }
            0x8015BCD0 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[16] = ((p.r[5] as i32) >> 16) as u32;
                p.r[31] = 0x8015BCF4;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8015D334;
                return;
            }
            0x8015BCF4 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8015BD10 } else { 0x8015BCFC };
            }
            0x8015BCFC => {
                p.cycles += 5;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00001DE0));
                p.r[2] = p.r[16] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000004)) as u32;
                p.pc = 0x8015BD10;
            }
            0x8015BD10 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x8015BD20 => {
                p.cycles += 37;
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
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[23] = p.r[5].wrapping_add(0u32);
                p.r[20] = p.r[7].wrapping_add(0u32);
                p.r[4] = p.r[4] & 0xFF;
                p.r[4] = p.r[4] << 2;
                p.r[18] = ((p.r[8] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 2;
                p.r[5] = p.r[5] << 16;
                p.r[1] = 0x80200000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFA3C4);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.r[6] = p.r[6] << 16;
                p.r[17] = ((p.r[6] as i32) >> 16) as u32;
                p.r[4] = ((p.r[5] as i32) >> 16) as u32;
                p.r[22] = p.r16(p.r[29].wrapping_add(0x00000050)) as u32;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8015BDB4;
                p.r[19] = p.r[2].wrapping_add(p.r[3]);
                p.pc = 0x8015D334;
                return;
            }
            0x8015BDB4 => {
                p.cycles += 8;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002D10)) as u32;
                p.r[21] = 0u32.wrapping_add(0u32);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002D66), p.r[16] as u16);
                p.r[2] = if p.r[21] < p.r[2] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[11] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8015C27C } else { 0x8015BDD4 };
                if b_taken { return; }
            }
            0x8015BDD4 => {
                p.cycles += 11;
                p.r[8] = p.r[18].wrapping_add(0u32);
                p.r[7] = p.r[20] & 0xFFFF;
                p.r[14] = 0u32 | 0x3F01;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[15] = p.r[6] << 4;
                p.r[13] = 0u32 | 0x7F;
                p.r[12] = 0u32 | 0x3F;
                p.r[16] = 0x801A0000;
                p.r[16] = p.r[16].wrapping_add(0x00005200);
                p.r[17] = p.r[16].wrapping_add(0x00000002);
                p.r[2] = p.r[11] & 0xFF;
                p.pc = 0x8015BE00;
            }
            0x8015BE00 => {
                p.cycles += 12;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[4] = p.r[3] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053A6);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                                let b_taken = p.r[2] != p.r[8];
                p.pc = if b_taken { 0x8015C260 } else { 0x8015BE30 };
                if b_taken { return; }
            }
            0x8015BE30 => {
                p.cycles += 7;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053AA);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                                let b_taken = p.r[2] != p.r[6];
                p.r[2] = p.r[23] << 16;
                p.pc = if b_taken { 0x8015C260 } else { 0x8015BE4C };
                if b_taken { return; }
            }
            0x8015BE4C => {
                p.cycles += 7;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053AE);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x8015C260 } else { 0x8015BE68 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015be68(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015BE68 => {
                p.cycles += 8;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000012)) as u32;
                                p.r[2] = p.r[2] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.r[2] = (p.r16(p.r[2].wrapping_add(0x0000004E)) as i16 as i32) as u32;
                                let b_taken = p.r[2] != p.r[7];
                p.pc = if b_taken { 0x8015BEAC } else { 0x8015BE88 };
            }
            0x8015BE88 => {
                p.cycles += 9;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002B10));
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053A0);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[4] = p.r8(p.r[2].wrapping_add(0x00000018)) as u32;
                p.r[2] = p.r[3] << 14;
                p.pc = 0x8015BF10;
            }
            0x8015BEAC => {
                p.cycles += 3;
                p.op_div(p.r[7], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8015BEBC } else { 0x8015BEB8 };
            }
            0x8015BEB8 => {
                p.cycles += 1;
                p.on_break(0x8015BEB8);
                return;
            }
            0x8015BEBC => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8015BED4 } else { 0x8015BEC8 };
            }
            0x8015BEC8 => {
                p.cycles += 2;
                let b_taken = p.r[7] != p.r[1];
                p.pc = if b_taken { 0x8015BED4 } else { 0x8015BED0 };
            }
            0x8015BED0 => {
                p.cycles += 1;
                p.on_break(0x8015BED0);
                return;
            }
            0x8015BED4 => {
                p.cycles += 15;
                p.r[3] = p.lo;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053A0);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002B10));
                                p.r[4] = p.r8(p.r[2].wrapping_add(0x00000018)) as u32;
                p.r[3] = p.lo;
                                                p.r[2] = p.r[3] << 14;
                p.pc = 0x8015BF10;
            }
            0x8015BF10 => {
                p.cycles += 8;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[4], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[14]);
                let b_taken = p.r[14] != 0u32;
                p.pc = if b_taken { 0x8015BF34 } else { 0x8015BF30 };
            }
            0x8015BF30 => {
                p.cycles += 1;
                p.on_break(0x8015BF30);
                return;
            }
            0x8015BF34 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[14] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8015BF4C } else { 0x8015BF40 };
            }
            0x8015BF40 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x8015BF4C } else { 0x8015BF48 };
            }
            0x8015BF48 => {
                p.cycles += 1;
                p.on_break(0x8015BF48);
                return;
            }
            0x8015BF4C => {
                p.cycles += 34;
                p.r[9] = p.lo;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00001DE0));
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
                p.r[1] = p.r[1].wrapping_add(0x000053AC);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[5] = 0x801B0000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00002B1C));
                p.r[2] = p.r[15].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000002)) as u32;
                p.r[3] = p.lo;
                                                p.op_mult(p.r[3], p.r[2]);
                p.r[3] = p.lo;
                                                p.op_divu(p.r[3], p.r[14]);
                let b_taken = p.r[14] != 0u32;
                p.pc = if b_taken { 0x8015BFD8 } else { 0x8015BFD4 };
            }
            0x8015BFD4 => {
                p.cycles += 1;
                p.on_break(0x8015BFD4);
                return;
            }
            0x8015BFD8 => {
                p.cycles += 10;
                p.r[3] = p.lo;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000074)) as u32;
                                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_divu(p.r[2], p.r[13]);
                let b_taken = p.r[13] != 0u32;
                p.pc = if b_taken { 0x8015C004 } else { 0x8015C000 };
            }
            0x8015C000 => {
                p.cycles += 1;
                p.on_break(0x8015C000);
                return;
            }
            0x8015C004 => {
                p.cycles += 10;
                p.r[9] = p.lo;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000076)) as u32;
                                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_divu(p.r[2], p.r[13]);
                let b_taken = p.r[13] != 0u32;
                p.pc = if b_taken { 0x8015C030 } else { 0x8015C02C };
            }
            0x8015C02C => {
                p.cycles += 1;
                p.on_break(0x8015C02C);
                return;
            }
            0x8015C030 => {
                p.cycles += 8;
                p.r[10] = p.lo;
                p.r[4] = p.r[4] << 5;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.r[3] = p.r8(p.r[4].wrapping_add(0x00000003)) as u32;
                                p.r[2] = if p.r[3] < 0x00000040 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.op_mult(p.r[10], p.r[3]);
                p.pc = if b_taken { 0x8015C078 } else { 0x8015C050 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015c050(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015C050 => {
                p.cycles += 6;
                p.r[2] = p.lo;
                                                p.op_divu(p.r[2], p.r[12]);
                let b_taken = p.r[12] != 0u32;
                p.pc = if b_taken { 0x8015C06C } else { 0x8015C068 };
            }
            0x8015C068 => {
                p.cycles += 1;
                p.on_break(0x8015C068);
                return;
            }
            0x8015C06C => {
                p.cycles += 3;
                p.r[10] = p.lo;
                p.r[5] = p.r[9].wrapping_add(0u32);
                p.pc = 0x8015C0A0;
            }
            0x8015C078 => {
                p.cycles += 8;
                p.r[2] = p.r[13].wrapping_sub(p.r[3]);
                p.op_mult(p.r[9], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_divu(p.r[2], p.r[12]);
                let b_taken = p.r[12] != 0u32;
                p.pc = if b_taken { 0x8015C09C } else { 0x8015C098 };
            }
            0x8015C098 => {
                p.cycles += 1;
                p.on_break(0x8015C098);
                return;
            }
            0x8015C09C => {
                p.cycles += 1;
                p.r[5] = p.lo;
                p.pc = 0x8015C0A0;
            }
            0x8015C0A0 => {
                p.cycles += 19;
                p.r[3] = p.r[11] & 0xFF;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053A8);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00001DE0));
                p.r[2] = p.r[2] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000004)) as u32;
                                p.r[2] = if p.r[3] < 0x00000040 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.op_mult(p.r[10], p.r[3]);
                p.pc = if b_taken { 0x8015C114 } else { 0x8015C0EC };
            }
            0x8015C0EC => {
                p.cycles += 6;
                p.r[2] = p.lo;
                                                p.op_divu(p.r[2], p.r[12]);
                let b_taken = p.r[12] != 0u32;
                p.pc = if b_taken { 0x8015C108 } else { 0x8015C104 };
            }
            0x8015C104 => {
                p.cycles += 1;
                p.on_break(0x8015C104);
                return;
            }
            0x8015C108 => {
                p.cycles += 3;
                p.r[10] = p.lo;
                p.r[2] = p.r[11] & 0xFF;
                p.pc = 0x8015C140;
            }
            0x8015C114 => {
                p.cycles += 8;
                p.r[2] = p.r[13].wrapping_sub(p.r[3]);
                p.op_mult(p.r[5], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_divu(p.r[2], p.r[12]);
                let b_taken = p.r[12] != 0u32;
                p.pc = if b_taken { 0x8015C138 } else { 0x8015C134 };
            }
            0x8015C134 => {
                p.cycles += 1;
                p.on_break(0x8015C134);
                return;
            }
            0x8015C138 => {
                p.cycles += 2;
                p.r[5] = p.lo;
                p.r[2] = p.r[11] & 0xFF;
                p.pc = 0x8015C140;
            }
            0x8015C140 => {
                p.cycles += 7;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[22] & 0xFF;
                p.r[2] = if p.r[3] < 0x00000040 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.op_mult(p.r[10], p.r[3]);
                p.pc = if b_taken { 0x8015C184 } else { 0x8015C15C };
            }
            0x8015C15C => {
                p.cycles += 6;
                p.r[2] = p.lo;
                                                p.op_divu(p.r[2], p.r[12]);
                let b_taken = p.r[12] != 0u32;
                p.pc = if b_taken { 0x8015C178 } else { 0x8015C174 };
            }
            0x8015C174 => {
                p.cycles += 1;
                p.on_break(0x8015C174);
                return;
            }
            0x8015C178 => {
                p.cycles += 3;
                p.r[10] = p.lo;
                p.pc = 0x8015C1AC;
                return;
            }
            0x8015C184 => {
                p.cycles += 8;
                p.r[2] = p.r[13].wrapping_sub(p.r[3]);
                p.op_mult(p.r[5], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_divu(p.r[2], p.r[12]);
                let b_taken = p.r[12] != 0u32;
                p.pc = if b_taken { 0x8015C1A8 } else { 0x8015C1A4 };
            }
            0x8015C1A4 => {
                p.cycles += 1;
                p.on_break(0x8015C1A4);
                return;
            }
            0x8015C1A8 => {
                p.cycles += 1;
                p.r[5] = p.lo;
                p.pc = 0x8015C1AC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015c1ac(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015C1AC => {
                p.cycles += 5;
                p.r[3] = 0x801B0000;
                p.r[3] = (p.r16(p.r[3].wrapping_add(0xFFFFB93C)) as i16 as i32) as u32;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] != p.r[2];
                p.op_mult(p.r[5], p.r[5]);
                p.pc = if b_taken { 0x8015C1DC } else { 0x8015C1C0 };
            }
            0x8015C1C0 => {
                p.cycles += 3;
                p.r[2] = if p.r[5] < p.r[10] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015C1D4 } else { 0x8015C1CC };
            }
            0x8015C1CC => {
                p.cycles += 2;
                p.r[5] = p.r[10].wrapping_add(0u32);
                p.pc = 0x8015C1D8;
            }
            0x8015C1D4 => {
                p.cycles += 1;
                p.r[10] = p.r[5].wrapping_add(0u32);
                p.pc = 0x8015C1D8;
            }
            0x8015C1D8 => {
                p.cycles += 1;
                p.op_mult(p.r[5], p.r[5]);
                p.pc = 0x8015C1DC;
            }
            0x8015C1DC => {
                p.cycles += 6;
                p.r[2] = p.lo;
                                p.r[3] = 0u32 | 0x3FFF;
                p.op_divu(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x8015C1F8 } else { 0x8015C1F4 };
            }
            0x8015C1F4 => {
                p.cycles += 1;
                p.on_break(0x8015C1F4);
                return;
            }
            0x8015C1F8 => {
                p.cycles += 8;
                p.r[5] = p.lo;
                p.op_mult(p.r[10], p.r[10]);
                p.r[2] = p.lo;
                                                p.op_divu(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x8015C21C } else { 0x8015C218 };
            }
            0x8015C218 => {
                p.cycles += 1;
                p.on_break(0x8015C218);
                return;
            }
            0x8015C21C => {
                p.cycles += 17;
                p.r[10] = p.lo;
                p.r[4] = p.r[11] & 0xFF;
                p.r[3] = p.r[4] << 4;
                p.r[2] = p.r[3].wrapping_add(p.r[16]);
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.w16(p.r[2].wrapping_add(0x00000000), p.r[5] as u16);
                p.w16(p.r[3].wrapping_add(0x00000000), p.r[10] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005380);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[21] = p.r[21].wrapping_add(0x00000001);
                p.r[2] = p.r[2] | 0x3;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005380);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0x00000000), p.r[2] as u8);
                p.pc = 0x8015C260;
            }
            0x8015C260 => {
                p.cycles += 7;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00002D10)) as u32;
                p.r[11] = p.r[11].wrapping_add(0x00000001);
                p.r[2] = p.r[11] & 0xFF;
                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[11] & 0xFF;
                p.pc = if b_taken { 0x8015BE00 } else { 0x8015C27C };
                if b_taken { return; }
            }
            0x8015C27C => {
                p.cycles += 12;
                p.r[2] = p.r[21].wrapping_add(0u32);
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
                p.pc = j_tgt;
                return;
            }
            0x8015C2AC => {
                p.cycles += 24;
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
                p.r[30] = p.r[4].wrapping_add(0u32);
                p.r[22] = p.r[5].wrapping_add(0u32);
                p.r[19] = p.r[6].wrapping_add(0u32);
                p.r[21] = p.r[7].wrapping_add(0u32);
                p.r[3] = 0u32 | 0x1;
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[23] = p.r16(p.r[29].wrapping_add(0x00000048)) as u32;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFEB10));
                p.r[18] = p.r[17].wrapping_add(0u32);
                let b_taken = p.r[2] != p.r[3];
                p.r[20] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x8015C314 } else { 0x8015C30C };
            }
            0x8015C30C => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8015C674;
                return;
            }
            0x8015C314 => {
                p.cycles += 7;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFEB10), p.r[3]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x8015C330;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x8015D334;
                return;
            }
            0x8015C330 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x21;
                p.pc = if b_taken { 0x8015C544 } else { 0x8015C338 };
                if b_taken { return; }
            }
            0x8015C338 => {
                p.cycles += 14;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002D66), p.r[2] as u16);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D52), p.r[21] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D53), p.r[23] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D5C), p.r[19] as u8);
                p.r[2] = p.r[17] << 16;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[16] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[4] != p.r[3];
                p.r[2] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x8015C38C } else { 0x8015C370 };
            }
            0x8015C370 => {
                p.cycles += 7;
                p.r[2] = 0u32 | 0x40;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D55), p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D54), p.r[18] as u8);
                p.pc = 0x8015C420;
                return;
            }
            0x8015C38C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 6;
                p.pc = if b_taken { 0x8015C3D8 } else { 0x8015C394 };
                if b_taken { return; }
            }
            0x8015C394 => {
                p.cycles += 3;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x8015C3A4 } else { 0x8015C3A0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015c3a0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015C3A0 => {
                p.cycles += 1;
                p.on_break(0x8015C3A0);
                return;
            }
            0x8015C3A4 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8015C3BC } else { 0x8015C3B0 };
            }
            0x8015C3B0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x8015C3BC } else { 0x8015C3B8 };
            }
            0x8015C3B8 => {
                p.cycles += 1;
                p.on_break(0x8015C3B8);
                return;
            }
            0x8015C3BC => {
                p.cycles += 7;
                p.r[2] = p.lo;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D54), p.r[18] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D55), p.r[2] as u8);
                p.pc = 0x8015C420;
            }
            0x8015C3D8 => {
                p.cycles += 4;
                p.r[2] = p.r[4] << 6;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x8015C3EC } else { 0x8015C3E8 };
            }
            0x8015C3E8 => {
                p.cycles += 1;
                p.on_break(0x8015C3E8);
                return;
            }
            0x8015C3EC => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8015C404 } else { 0x8015C3F8 };
            }
            0x8015C3F8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x8015C404 } else { 0x8015C400 };
            }
            0x8015C400 => {
                p.cycles += 1;
                p.on_break(0x8015C400);
                return;
            }
            0x8015C404 => {
                p.cycles += 7;
                p.r[2] = p.lo;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D54), p.r[20] as u8);
                p.r[3] = 0u32 | 0x7F;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D55), p.r[3] as u8);
                p.pc = 0x8015C420;
            }
            0x8015C420 => {
                p.cycles += 48;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00001DE0));
                p.r[2] = p.r[22] << 16;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D5A), p.r[3] as u8);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000004)) as u32;
                                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D5B), p.r[3] as u8);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00002D57)) as u32;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D50), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002D5C)) as u32;
                p.r[4] = 0x801B0000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00002B1C));
                p.r[3] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D5F), p.r[3] as u8);
                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000016)) as u32;
                                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002D68), p.r[4] as u16);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000002)) as u32;
                                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D5D), p.r[3] as u8);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000003)) as u32;
                                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D5E), p.r[3] as u8);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000004)) as u32;
                                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D60), p.r[3] as u8);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000005)) as u32;
                                p.pc = 0x8015C4E0;
            }
            0x8015C4E0 => {
                p.cycles += 17;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D61), p.r[3] as u8);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D64), p.r[3] as u8);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000006)) as u32;
                                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D62), p.r[3] as u8);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000007)) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D63), p.r[2] as u8);
                let b_taken = p.r[4] == 0u32;
                p.pc = if b_taken { 0x8015C544 } else { 0x8015C524 };
            }
            0x8015C524 => {
                p.cycles += 2;
                p.r[31] = 0x8015C52C;
                p.pc = 0x80158400;
                return;
            }
            0x8015C52C => {
                p.cycles += 6;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00002D10)) as u32;
                p.r[17] = p.r[2] & 0xFF;
                p.r[16] = p.r[17].wrapping_add(0u32);
                let b_taken = p.r[16] != p.r[3];
                p.r[2] = p.r[16] << 1;
                p.pc = if b_taken { 0x8015C554 } else { 0x8015C544 };
            }
            0x8015C544 => {
                p.cycles += 4;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFEB10), 0u32);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8015C674;
                return;
            }
            0x8015C554 => {
                p.cycles += 48;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002D6A), p.r[17] as u16);
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0u32 | 0x21;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053A6);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[3] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053AE);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[30] as u16);
                p.r[3] = 0x801B0000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00002D57)) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053AA);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[22] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053A8);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[3] as u16);
                p.r[3] = 0x801B0000;
                p.r[3] = p.r16(p.r[3].wrapping_add(0x00002D68)) as u32;
                                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005398);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[3] as u16);
                p.r[4] = 0x801B0000;
                p.r[4] = p.r8(p.r[4].wrapping_add(0x00002D5C)) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053A4);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[21] as u16);
                p.r[3] = 0u32 | 0x1;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053B3);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1].wrapping_add(0x00000000), p.r[3] as u8);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x0000539A);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.pc = 0x8015C614;
            }
            0x8015C614 => {
                p.cycles += 5;
                p.r[1] = p.r[1].wrapping_add(0x000053AC);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[4] as u16);
                p.r[31] = 0x8015C628;
                p.pc = 0x80158D1C;
                return;
            }
            0x8015C628 => {
                p.cycles += 5;
                p.r[3] = 0x801B0000;
                p.r[3] = (p.r16(p.r[3].wrapping_add(0x00002D68)) as i16 as i32) as u32;
                p.r[2] = 0u32 | 0xFF;
                let b_taken = p.r[3] != p.r[2];
                p.r[4] = p.r[21] << 16;
                p.pc = if b_taken { 0x8015C64C } else { 0x8015C63C };
                if b_taken { return; }
            }
            0x8015C63C => {
                p.cycles += 2;
                p.r[31] = 0x8015C644;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80158F54;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015c644(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015C644 => {
                p.cycles += 2;
                p.pc = 0x8015C668;
            }
            0x8015C64C => {
                p.cycles += 4;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[23] << 16;
                p.r[31] = 0x8015C65C;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x801596EC;
                return;
            }
            0x8015C65C => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x1;
                p.r[31] = 0x8015C668;
                p.r[5] = p.r[2] & 0xFFFF;
                p.pc = 0x801586A4;
                return;
            }
            0x8015C668 => {
                p.cycles += 3;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFEB10), 0u32);
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8015C674;
            }
            0x8015C674 => {
                p.cycles += 12;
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
                p.pc = j_tgt;
                return;
            }
            0x8015C6A4 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFEB10));
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] == p.r[3];
                p.r[9] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x8015C7BC } else { 0x8015C6C4 };
            }
            0x8015C6C4 => {
                p.cycles += 6;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFEB10), p.r[3]);
                p.r[2] = p.r[9] & 0xFFFF;
                p.r[2] = if p.r[2] < 0x00000018 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 16;
                p.pc = if b_taken { 0x8015C7B4 } else { 0x8015C6DC };
            }
            0x8015C6DC => {
                p.cycles += 14;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[8] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053AE);
                p.r[1] = p.r[1].wrapping_add(p.r[8]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[2] = p.r[5] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = p.r[6] << 16;
                p.pc = if b_taken { 0x8015C7B4 } else { 0x8015C714 };
            }
            0x8015C714 => {
                p.cycles += 7;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053AA);
                p.r[1] = p.r[1].wrapping_add(p.r[8]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = p.r[7] << 16;
                p.pc = if b_taken { 0x8015C7B4 } else { 0x8015C730 };
            }
            0x8015C730 => {
                p.cycles += 7;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053AC);
                p.r[1] = p.r[1].wrapping_add(p.r[8]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = p.r[10] << 16;
                p.pc = if b_taken { 0x8015C7B4 } else { 0x8015C74C };
            }
            0x8015C74C => {
                p.cycles += 7;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053A4);
                p.r[1] = p.r[1].wrapping_add(p.r[8]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0u32 | 0xFF;
                p.pc = if b_taken { 0x8015C7B4 } else { 0x8015C768 };
            }
            0x8015C768 => {
                p.cycles += 7;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005398);
                p.r[1] = p.r[1].wrapping_add(p.r[8]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x8015C794 } else { 0x8015C784 };
            }
            0x8015C784 => {
                p.cycles += 2;
                p.r[31] = 0x8015C78C;
                p.pc = 0x801595E4;
                return;
            }
            0x8015C78C => {
                p.cycles += 2;
                p.pc = 0x8015C7A4;
            }
            0x8015C794 => {
                p.cycles += 4;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002D6A), p.r[9] as u16);
                p.r[31] = 0x8015C7A4;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80158B90;
                return;
            }
            0x8015C7A4 => {
                p.cycles += 4;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFEB10), 0u32);
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015C7C0;
            }
            0x8015C7B4 => {
                p.cycles += 2;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFEB10), 0u32);
                p.pc = 0x8015C7BC;
            }
            0x8015C7BC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8015C7C0;
            }
            0x8015C7C0 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x8015C7D0 => {
                p.cycles += 25;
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
                p.r[20] = p.r[4].wrapping_add(0u32);
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[5] as u16);
                p.r[23] = p.r[6].wrapping_add(0u32);
                p.r[19] = p.r[7].wrapping_add(0u32);
                p.r[3] = 0u32 | 0x1;
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[21] = p.r16(p.r[29].wrapping_add(0x00000050)) as u32;
                p.r[30] = p.r16(p.r[29].wrapping_add(0x00000054)) as u32;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFEB10));
                p.r[18] = p.r[17].wrapping_add(0u32);
                let b_taken = p.r[2] != p.r[3];
                p.r[22] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x8015C83C } else { 0x8015C834 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015c834(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015C834 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8015CB98;
                return;
            }
            0x8015C83C => {
                p.cycles += 6;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFEB10), p.r[3]);
                p.r[2] = p.r[20] & 0xFFFF;
                p.r[2] = if p.r[2] < 0x00000018 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[5] << 16;
                p.pc = if b_taken { 0x8015CA54 } else { 0x8015C854 };
                if b_taken { return; }
            }
            0x8015C854 => {
                p.cycles += 4;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[6] << 16;
                p.r[31] = 0x8015C864;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x8015D334;
                return;
            }
            0x8015C864 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x21;
                p.pc = if b_taken { 0x8015CA54 } else { 0x8015C86C };
                if b_taken { return; }
            }
            0x8015C86C => {
                p.cycles += 14;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002D66), p.r[2] as u16);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D52), p.r[21] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D53), p.r[30] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D5C), p.r[19] as u8);
                p.r[2] = p.r[17] << 16;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[16] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[4] != p.r[3];
                p.r[2] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x8015C8C0 } else { 0x8015C8A4 };
            }
            0x8015C8A4 => {
                p.cycles += 7;
                p.r[2] = 0u32 | 0x40;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D55), p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D54), p.r[18] as u8);
                p.pc = 0x8015C954;
            }
            0x8015C8C0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 6;
                p.pc = if b_taken { 0x8015C90C } else { 0x8015C8C8 };
            }
            0x8015C8C8 => {
                p.cycles += 3;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x8015C8D8 } else { 0x8015C8D4 };
            }
            0x8015C8D4 => {
                p.cycles += 1;
                p.on_break(0x8015C8D4);
                return;
            }
            0x8015C8D8 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8015C8F0 } else { 0x8015C8E4 };
            }
            0x8015C8E4 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x8015C8F0 } else { 0x8015C8EC };
            }
            0x8015C8EC => {
                p.cycles += 1;
                p.on_break(0x8015C8EC);
                return;
            }
            0x8015C8F0 => {
                p.cycles += 7;
                p.r[2] = p.lo;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D54), p.r[18] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D55), p.r[2] as u8);
                p.pc = 0x8015C954;
            }
            0x8015C90C => {
                p.cycles += 4;
                p.r[2] = p.r[4] << 6;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x8015C920 } else { 0x8015C91C };
            }
            0x8015C91C => {
                p.cycles += 1;
                p.on_break(0x8015C91C);
                return;
            }
            0x8015C920 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8015C938 } else { 0x8015C92C };
            }
            0x8015C92C => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x8015C938 } else { 0x8015C934 };
            }
            0x8015C934 => {
                p.cycles += 1;
                p.on_break(0x8015C934);
                return;
            }
            0x8015C938 => {
                p.cycles += 7;
                p.r[2] = p.lo;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D54), p.r[22] as u8);
                p.r[3] = 0u32 | 0x7F;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D55), p.r[3] as u8);
                p.pc = 0x8015C954;
            }
            0x8015C954 => {
                p.cycles += 48;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00001DE0));
                p.r[2] = p.r[23] << 16;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D5A), p.r[3] as u8);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000004)) as u32;
                                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D5B), p.r[3] as u8);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00002D57)) as u32;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D50), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002D5C)) as u32;
                p.r[4] = 0x801B0000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00002B1C));
                p.r[3] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D5F), p.r[3] as u8);
                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000016)) as u32;
                                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002D68), p.r[4] as u16);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000002)) as u32;
                                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D5D), p.r[3] as u8);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000003)) as u32;
                                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D5E), p.r[3] as u8);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000004)) as u32;
                                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D60), p.r[3] as u8);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000005)) as u32;
                                p.pc = 0x8015CA14;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015ca14(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015CA14 => {
                p.cycles += 16;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D61), p.r[3] as u8);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D64), p.r[3] as u8);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000006)) as u32;
                                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D62), p.r[3] as u8);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000007)) as u32;
                                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D63), p.r[2] as u8);
                let b_taken = p.r[4] != 0u32;
                p.r[2] = p.r[20] << 16;
                p.pc = if b_taken { 0x8015CA64 } else { 0x8015CA54 };
            }
            0x8015CA54 => {
                p.cycles += 4;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFEB10), 0u32);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8015CB98;
            }
            0x8015CA64 => {
                p.cycles += 48;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002D6A), p.r[20] as u16);
                p.r[16] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[16] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0u32 | 0x21;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053A6);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[3] as u16);
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000010)) as u32;
                                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053AE);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[8] as u16);
                p.r[3] = 0x801B0000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00002D57)) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053AA);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[23] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053A8);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[3] as u16);
                p.r[3] = 0x801B0000;
                p.r[3] = p.r16(p.r[3].wrapping_add(0x00002D68)) as u32;
                                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005398);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[3] as u16);
                p.r[4] = 0x801B0000;
                p.r[4] = p.r8(p.r[4].wrapping_add(0x00002D5C)) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053A4);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[21] as u16);
                p.r[3] = 0u32 | 0x1;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053B3);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1].wrapping_add(0x00000000), p.r[3] as u8);
                p.r[1] = 0x801A0000;
                p.pc = 0x8015CB24;
            }
            0x8015CB24 => {
                p.cycles += 9;
                p.r[1] = p.r[1].wrapping_add(0x0000539A);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053AC);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[4] as u16);
                p.r[31] = 0x8015CB48;
                p.pc = 0x80158D1C;
                return;
            }
            0x8015CB48 => {
                p.cycles += 5;
                p.r[3] = 0x801B0000;
                p.r[3] = (p.r16(p.r[3].wrapping_add(0x00002D68)) as i16 as i32) as u32;
                p.r[2] = 0u32 | 0xFF;
                let b_taken = p.r[3] != p.r[2];
                p.r[4] = p.r[21] << 16;
                p.pc = if b_taken { 0x8015CB6C } else { 0x8015CB5C };
            }
            0x8015CB5C => {
                p.cycles += 2;
                p.r[31] = 0x8015CB64;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80158F54;
                return;
            }
            0x8015CB64 => {
                p.cycles += 2;
                p.pc = 0x8015CB88;
            }
            0x8015CB6C => {
                p.cycles += 4;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[30] << 16;
                p.r[31] = 0x8015CB7C;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x801596EC;
                return;
            }
            0x8015CB7C => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x1;
                p.r[31] = 0x8015CB88;
                p.r[5] = p.r[2] & 0xFFFF;
                p.pc = 0x801586A4;
                return;
            }
            0x8015CB88 => {
                p.cycles += 4;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFEB10), 0u32);
                p.r[2] = p.r[20] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x8015CB98;
            }
            0x8015CB98 => {
                p.cycles += 12;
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
                p.pc = j_tgt;
                return;
            }
            0x8015CBC8 => {
                p.cycles += 6;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFEB10));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] != p.r[3];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.pc = if b_taken { 0x8015CBE8 } else { 0x8015CBE0 };
            }
            0x8015CBE0 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8015CC2C;
            }
            0x8015CBE8 => {
                p.cycles += 6;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFEB10), p.r[3]);
                p.r[2] = p.r[4] & 0xFFFF;
                p.r[2] = if p.r[2] < 0x00000018 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8015CC10 } else { 0x8015CC00 };
            }
            0x8015CC00 => {
                p.cycles += 4;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFEB10), 0u32);
                p.pc = 0x8015CC2C;
            }
            0x8015CC10 => {
                p.cycles += 4;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002D6A), p.r[4] as u16);
                p.r[31] = 0x8015CC20;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80158B90;
                return;
            }
            0x8015CC20 => {
                p.cycles += 3;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFEB10), 0u32);
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015CC2C;
            }
            0x8015CC2C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x8015CC3C => {
                p.cycles += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[19] = p.r[4].wrapping_add(0u32);
                p.r[18] = p.r[5] << 16;
                p.r[18] = ((p.r[18] as i32) >> 16) as u32;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[17] = p.r[6] << 16;
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[17] = ((p.r[17] as i32) >> 16) as u32;
                p.r[31] = 0x8015CC78;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8015D334;
                return;
            }
            0x8015CC78 => {
                p.cycles += 12;
                p.r[2] = 0u32 | 0x21;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002D66), p.r[2] as u16);
                p.r[19] = p.r[19] << 16;
                p.r[4] = ((p.r[19] as i32) >> 16) as u32;
                p.r[5] = 0u32 | 0x21;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = p.r[17].wrapping_add(0u32);
                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.r[31] = 0x8015CCA8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x8015AA28;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015cca8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015CCA8 => {
                p.cycles += 10;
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
                p.pc = j_tgt;
                return;
            }
            0x8015CCD0 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[18] = p.r[4].wrapping_add(0u32);
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[2] = p.r[18] & 0xFFFF;
                p.r[2] = if p.r[2] < 0x00000018 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 16;
                p.pc = if b_taken { 0x8015CE0C } else { 0x8015CD08 };
            }
            0x8015CD08 => {
                p.cycles += 14;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[17] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[16] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053AE);
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[2] = p.r[5] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[4] != p.r[2];
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8015CE10 } else { 0x8015CD40 };
            }
            0x8015CD40 => {
                p.cycles += 8;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053AA);
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[5] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[2] = p.r[6] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[5] != p.r[2];
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8015CE10 } else { 0x8015CD60 };
            }
            0x8015CD60 => {
                p.cycles += 8;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053A4);
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[2] = p.r[7] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x8015CE0C } else { 0x8015CD80 };
            }
            0x8015CD80 => {
                p.cycles += 2;
                p.r[31] = 0x8015CD88;
                p.pc = 0x8015D334;
                return;
            }
            0x8015CD88 => {
                p.cycles += 16;
                p.r[2] = 0u32 | 0x21;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002D66), p.r[2] as u16);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002D6A), p.r[18] as u16);
                p.r[4] = p.r[19] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053AC);
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[5] = p.r[20] << 16;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D5C), p.r[2] as u8);
                p.r[31] = 0x8015CDC8;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x801596EC;
                return;
            }
            0x8015CDC8 => {
                p.cycles += 17;
                p.r[3] = p.r[17] << 4;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005204);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005380);
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = p.r8(p.r[1].wrapping_add(0x00000000)) as u32;
                                p.r[3] = p.r[3] | 0x4;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005380);
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w8(p.r[1].wrapping_add(0x00000000), p.r[3] as u8);
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015CE10;
            }
            0x8015CE0C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8015CE10;
            }
            0x8015CE10 => {
                p.cycles += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                p.pc = j_tgt;
                return;
            }
            0x8015CE30 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.r[9] = p.r16(p.r[29].wrapping_add(0x00000018)) as u32;
                p.r[10] = p.r16(p.r[29].wrapping_add(0x0000001C)) as u32;
                p.r[2] = p.r[4] & 0xFFFF;
                p.r[2] = if p.r[2] < 0x00000018 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 16;
                p.pc = if b_taken { 0x8015CF14 } else { 0x8015CE4C };
            }
            0x8015CE4C => {
                p.cycles += 14;
                p.r[8] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[8] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[8]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[8]);
                p.r[4] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053AE);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[2] = p.r[5] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8015CF18 } else { 0x8015CE84 };
            }
            0x8015CE84 => {
                p.cycles += 8;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053AA);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[2] = p.r[6] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8015CF18 } else { 0x8015CEA4 };
            }
            0x8015CEA4 => {
                p.cycles += 8;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053A4);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[2] = p.r[7] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = p.r[8] << 4;
                p.pc = if b_taken { 0x8015CF14 } else { 0x8015CEC4 };
            }
            0x8015CEC4 => {
                p.cycles += 20;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005208);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[9] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x0000520A);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[10] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005380);
                p.r[1] = p.r[1].wrapping_add(p.r[8]);
                p.r[3] = p.r8(p.r[1].wrapping_add(0x00000000)) as u32;
                                p.r[3] = p.r[3] | 0x30;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005380);
                p.r[1] = p.r[1].wrapping_add(p.r[8]);
                p.w8(p.r[1].wrapping_add(0x00000000), p.r[3] as u8);
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015CF18;
            }
            0x8015CF14 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8015CF18;
            }
            0x8015CF18 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                p.pc = j_tgt;
                return;
            }
            0x8015CF20 => {
                p.cycles += 4;
                p.r[2] = p.r[4] & 0xFFFF;
                p.r[2] = if p.r[2] < 0x00000018 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[4] << 16;
                p.pc = if b_taken { 0x8015CF38 } else { 0x8015CF30 };
                if b_taken { return; }
            }
            0x8015CF30 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8015CF70;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015cf38(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015CF38 => {
                p.cycles += 14;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFF04C));
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.w16(p.r[5].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFF04C));
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r16(p.r[3].wrapping_add(0x00000002)) as u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.w16(p.r[6].wrapping_add(0x00000000), p.r[3] as u16);
                p.pc = 0x8015CF70;
            }
            0x8015CF70 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015CF78 => {
                p.cycles += 4;
                p.r[2] = p.r[4] & 0xFFFF;
                p.r[2] = if p.r[2] < 0x00000018 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.pc = if b_taken { 0x8015CF90 } else { 0x8015CF88 };
            }
            0x8015CF88 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8015CFE4;
            }
            0x8015CF90 => {
                p.cycles += 21;
                p.r[3] = p.r[4] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 4;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005202);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[6] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005380);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[4] = p.r8(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005200);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[5] as u16);
                p.r[2] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r[4] | 0x3;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005380);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00000000), p.r[4] as u8);
                p.pc = 0x8015CFE4;
            }
            0x8015CFE4 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                p.pc = j_tgt;
                return;
            }
            0x8015CFEC => {
                p.cycles += 4;
                p.r[2] = p.r[4] & 0xFFFF;
                p.r[2] = if p.r[2] < 0x00000018 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = p.r[5].wrapping_add(0u32);
                p.pc = if b_taken { 0x8015D004 } else { 0x8015CFFC };
            }
            0x8015CFFC => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8015D094;
            }
            0x8015D004 => {
                p.cycles += 10;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFF04C));
                p.r[2] = p.r[4] << 16;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[5] = (p.r16(p.r[2].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[4] = 0u32 | 0x81;
                p.op_div(p.r[5], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x8015D030 } else { 0x8015D02C };
            }
            0x8015D02C => {
                p.cycles += 1;
                p.on_break(0x8015D02C);
                return;
            }
            0x8015D030 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8015D048 } else { 0x8015D03C };
            }
            0x8015D03C => {
                p.cycles += 2;
                let b_taken = p.r[5] != p.r[1];
                p.pc = if b_taken { 0x8015D048 } else { 0x8015D044 };
            }
            0x8015D044 => {
                p.cycles += 1;
                p.on_break(0x8015D044);
                return;
            }
            0x8015D048 => {
                p.cycles += 8;
                p.r[5] = p.lo;
                p.r[3] = p.r16(p.r[2].wrapping_add(0x00000002)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_div(p.r[3], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x8015D06C } else { 0x8015D068 };
            }
            0x8015D068 => {
                p.cycles += 1;
                p.on_break(0x8015D068);
                return;
            }
            0x8015D06C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8015D084 } else { 0x8015D078 };
            }
            0x8015D078 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x8015D084 } else { 0x8015D080 };
            }
            0x8015D080 => {
                p.cycles += 1;
                p.on_break(0x8015D080);
                return;
            }
            0x8015D084 => {
                p.cycles += 4;
                p.r[3] = p.lo;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.w16(p.r[7].wrapping_add(0x00000000), p.r[5] as u16);
                p.w16(p.r[6].wrapping_add(0x00000000), p.r[3] as u16);
                p.pc = 0x8015D094;
            }
            0x8015D094 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015d09c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015D09C => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.r[2] = p.r[4] & 0xFFFF;
                p.r[2] = if p.r[2] < 0x00000018 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = p.r[5].wrapping_add(0u32);
                p.pc = if b_taken { 0x8015D0B8 } else { 0x8015D0B0 };
            }
            0x8015D0B0 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8015D12C;
            }
            0x8015D0B8 => {
                p.cycles += 29;
                p.r[2] = p.r[6] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 7;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[5] = p.r[4] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[6] = p.r[5] << 4;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005202);
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[3] as u16);
                p.r[3] = p.r[7] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005380);
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[4] = p.r8(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[3] << 7;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005200);
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r[4] | 0x3;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005380);
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w8(p.r[1].wrapping_add(0x00000000), p.r[4] as u8);
                p.pc = 0x8015D12C;
            }
            0x8015D12C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                p.pc = j_tgt;
                return;
            }
            0x8015D134 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = p.r[4] & 0xFFFF;
                p.r[2] = if p.r[2] < 0x00000018 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.pc = if b_taken { 0x8015D150 } else { 0x8015D148 };
            }
            0x8015D148 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8015D178;
            }
            0x8015D150 => {
                p.cycles += 9;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[6] = p.r[6] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.r[7] = p.r[7] << 16;
                p.r[31] = 0x8015D174;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.pc = 0x80159A24;
                return;
            }
            0x8015D174 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015D178;
            }
            0x8015D178 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x8015D188 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = p.r[4] & 0xFFFF;
                p.r[2] = if p.r[2] < 0x00000018 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.pc = if b_taken { 0x8015D1A4 } else { 0x8015D19C };
            }
            0x8015D19C => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8015D1CC;
            }
            0x8015D1A4 => {
                p.cycles += 9;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[6] = p.r[6] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.r[7] = p.r[7] << 16;
                p.r[31] = 0x8015D1C8;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.pc = 0x80159FC8;
                return;
            }
            0x8015D1C8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015D1CC;
            }
            0x8015D1CC => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x8015D1DC => {
                p.cycles += 8;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002D10)) as u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                let b_taken = p.r[2] == 0u32;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8015D320 } else { 0x8015D1FC };
            }
            0x8015D1FC => {
                p.cycles += 2;
                p.r[17] = 0u32 | 0xFF;
                p.r[4] = p.r[16] << 16;
                p.pc = 0x8015D204;
            }
            0x8015D204 => {
                p.cycles += 48;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0u32 | 0x18;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x0000539A);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[3] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005398);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[17] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053B3);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1].wrapping_add(0x00000000), 0u32 as u8);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x0000539C);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x0000539E);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053A6);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[17] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053A8);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053AA);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053AC);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[17] as u16);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFF04C));
                p.r[4] = p.r[4] << 19;
                p.r[4] = ((p.r[4] as i32) >> 15) as u32;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.pc = 0x8015D2C4;
            }
            0x8015D2C4 => {
                p.cycles += 14;
                p.w16(p.r[4].wrapping_add(0x00000000), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000002), 0u32 as u16);
                p.r[2] = 0u32 | 0x200;
                p.w16(p.r[4].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1000;
                p.w16(p.r[4].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = 0u32 | 0x80FF;
                p.w16(p.r[4].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0u32 | 0x4000;
                p.w16(p.r[4].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002D6A), p.r[16] as u16);
                p.r[31] = 0x8015D2FC;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x80158B90;
                return;
            }
            0x8015D2FC => {
                p.cycles += 9;
                p.r[2] = p.r[16].wrapping_add(0x00000001);
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[3] = 0x801B0000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00002D10)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16] << 16;
                p.pc = if b_taken { 0x8015D204 } else { 0x8015D320 };
                if p.cycles >= p.next_event { return; }
            }
            0x8015D320 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015d334(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015D334 => {
                p.cycles += 5;
                p.r[6] = p.r[4].wrapping_add(0u32);
                p.r[2] = p.r[6] & 0xFFFF;
                p.r[2] = if p.r[2] < 0x00000010 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[7] = p.r[5].wrapping_add(0u32);
                p.pc = if b_taken { 0x8015D388 } else { 0x8015D348 };
            }
            0x8015D348 => {
                p.cycles += 9;
                p.r[2] = p.r[4] << 16;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(0x00002D70);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r8(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8015D400 } else { 0x8015D36C };
            }
            0x8015D36C => {
                p.cycles += 7;
                p.r[2] = 0x801B0000;
                p.r[2] = (p.r16(p.r[2].wrapping_add(0x00001CB4)) as i16 as i32) as u32;
                p.r[3] = p.r[5] << 16;
                p.r[5] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = if (p.r[5] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[4] << 2;
                p.pc = if b_taken { 0x8015D390 } else { 0x8015D388 };
            }
            0x8015D388 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8015D400;
            }
            0x8015D390 => {
                p.cycles += 28;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFB88C);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFB848);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFB8D4);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D51), p.r[6] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D56), p.r[7] as u8);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002B10), p.r[3]);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00001DE0), p.r[4]);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002B1C), p.r[2]);
                p.r[2] = p.r[5] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D57), p.r[3] as u8);
                p.pc = 0x8015D400;
            }
            0x8015D400 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015D408 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8015D418;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80147C20;
                return;
            }
            0x8015D418 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015D428 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE594));
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] != p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.pc = if b_taken { 0x8015D494 } else { 0x8015D440 };
            }
            0x8015D440 => {
                p.cycles += 4;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE594), 0u32);
                p.r[31] = 0x8015D450;
                p.pc = 0x80145E80;
                return;
            }
            0x8015D450 => {
                p.cycles += 7;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE110), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE114), 0u32);
                p.r[31] = 0x8015D46C;
                p.pc = 0x80147D68;
                return;
            }
            0x8015D46C => {
                p.cycles += 4;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFE190));
                p.r[31] = 0x8015D47C;
                p.pc = 0x80155424;
                return;
            }
            0x8015D47C => {
                p.cycles += 4;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFE190));
                p.r[31] = 0x8015D48C;
                p.pc = 0x80155434;
                return;
            }
            0x8015D48C => {
                p.cycles += 2;
                p.r[31] = 0x8015D494;
                p.pc = 0x80145E90;
                return;
            }
            0x8015D494 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015D4A4 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8015D4B4;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x80147C20;
                return;
            }
            0x8015D4B4 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015D4C4 => {
                p.cycles += 3;
                p.r[2] = p.r[4].wrapping_add(0u32);
                let b_taken = (p.r[2] as i32) > 0;
                p.r[3] = 0x40000000;
                p.pc = if b_taken { 0x8015D4D8 } else { 0x8015D4D0 };
            }
            0x8015D4D0 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015D510;
                return;
            }
            0x8015D4D8 => {
                p.cycles += 14;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFE100));
                p.r[3] = p.r[3] | 0x1010;
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[3]);
                p.r[3] = 0x00010000;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE5A0), p.r[5]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE59C), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE598), p.r[2]);
                p.r[3] = p.r[3] << (p.r[4] & 31);
                p.r[3] = p.r[3].wrapping_add(0xFFFFEFF0);
                p.w32(p.r[5].wrapping_add(0x00000004), p.r[3]);
                p.pc = 0x8015D510;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015d510(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015D510 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015D518 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[6] = 0u32 | 0xCA;
                p.r[31] = 0x8015D52C;
                p.r[7] = 0u32 | 0xCB;
                p.pc = 0x8015D53C;
                return;
            }
            0x8015D52C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015D53C => {
                p.cycles += 12;
                p.r[7] = p.r[7] << 1;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE0DC));
                p.r[6] = p.r[6] << 1;
                p.r[7] = p.r[7].wrapping_add(p.r[3]);
                p.r[6] = p.r[6].wrapping_add(p.r[3]);
                p.r[2] = p.r16(p.r[7].wrapping_add(0x00000000)) as u32;
                p.r[3] = p.r16(p.r[6].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[2] & 0xFF;
                p.r[2] = p.r[2] << 16;
                let b_taken = p.r[4] == 0u32;
                p.r[8] = p.r[3] | p.r[2];
                p.pc = if b_taken { 0x8015D5A4 } else { 0x8015D56C };
            }
            0x8015D56C => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[4] != p.r[2];
                p.r[3] = 0x00FF0000;
                p.pc = if b_taken { 0x8015D5E0 } else { 0x8015D578 };
            }
            0x8015D578 => {
                p.cycles += 11;
                p.r[3] = p.r[3] | 0xFFFF;
                p.r[3] = p.r[5] & p.r[3];
                p.r[2] = p.r16(p.r[6].wrapping_add(0x00000000)) as u32;
                p.r[8] = p.r[8] | p.r[3];
                p.r[2] = p.r[2] | p.r[5];
                p.w16(p.r[6].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = p.r[5] >> 16;
                p.r[3] = p.r16(p.r[7].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[2] & 0xFF;
                p.r[3] = p.r[3] | p.r[2];
                p.pc = 0x8015D5DC;
            }
            0x8015D5A4 => {
                p.cycles += 14;
                p.r[2] = 0x00FF0000;
                p.r[2] = p.r[2] | 0xFFFF;
                p.r[2] = p.r[5] & p.r[2];
                p.r[2] = !(0u32 | p.r[2]);
                p.r[8] = p.r[8] & p.r[2];
                p.r[2] = p.r16(p.r[6].wrapping_add(0x00000000)) as u32;
                p.r[3] = !(0u32 | p.r[5]);
                p.r[2] = p.r[2] & p.r[3];
                p.w16(p.r[6].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = p.r[5] >> 16;
                p.r[2] = p.r[2] & 0xFF;
                p.r[3] = p.r16(p.r[7].wrapping_add(0x00000000)) as u32;
                p.r[2] = !(0u32 | p.r[2]);
                p.r[3] = p.r[3] & p.r[2];
                p.pc = 0x8015D5DC;
            }
            0x8015D5DC => {
                p.cycles += 1;
                p.w16(p.r[7].wrapping_add(0x00000000), p.r[3] as u16);
                p.pc = 0x8015D5E0;
            }
            0x8015D5E0 => {
                p.cycles += 4;
                p.r[2] = 0x00FF0000;
                p.r[2] = p.r[2] | 0xFFFF;
                let j_tgt = p.r[31];
                p.r[2] = p.r[8] & p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x8015D5F0 => {
                p.cycles += 3;
                p.r[2] = p.r[4].wrapping_add(0u32);
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x8015D604 } else { 0x8015D5FC };
            }
            0x8015D5FC => {
                p.cycles += 2;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015D614;
            }
            0x8015D604 => {
                p.cycles += 3;
                p.r[2] = if (p.r[5] as i32) < 64 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8015D614 } else { 0x8015D610 };
            }
            0x8015D610 => {
                p.cycles += 1;
                p.r[5] = 0u32 | 0x3F;
                p.pc = 0x8015D614;
            }
            0x8015D614 => {
                p.cycles += 11;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFE0DC));
                p.r[2] = p.r[5] & 0x3F;
                p.r[3] = p.r16(p.r[4].wrapping_add(0x000001AA)) as u32;
                p.r[2] = p.r[2] << 8;
                p.r[3] = p.r[3] & 0xC0FF;
                p.r[3] = p.r[3] | p.r[2];
                p.r[2] = p.r[5].wrapping_add(0u32);
                p.w16(p.r[4].wrapping_add(0x000001AA), p.r[3] as u16);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015D640 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                let b_taken = p.r[16] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.pc = if b_taken { 0x8015D668 } else { 0x8015D654 };
            }
            0x8015D654 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[16] == p.r[2];
                p.pc = if b_taken { 0x8015D688 } else { 0x8015D660 };
            }
            0x8015D660 => {
                p.cycles += 2;
                p.pc = 0x8015D6F4;
                return;
            }
            0x8015D668 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0DC));
                                p.r[3] = p.r16(p.r[2].wrapping_add(0x000001AA)) as u32;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE13C), 0u32);
                p.r[3] = p.r[3] & 0xFF7F;
                p.pc = 0x8015D6F0;
                return;
            }
            0x8015D688 => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE140));
                                let b_taken = p.r[2] == p.r[16];
                p.pc = if b_taken { 0x8015D6D4 } else { 0x8015D69C };
                if b_taken { return; }
            }
            0x8015D69C => {
                p.cycles += 4;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFE158));
                p.r[31] = 0x8015D6AC;
                p.pc = 0x8015D780;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

