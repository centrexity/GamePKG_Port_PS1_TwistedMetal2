// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800F988C {
        if v_pc >= 0x800F850C && v_pc <= 0x800F86D8 { f_800f850c(p); return; }
        if v_pc >= 0x800F8758 && v_pc <= 0x800F89E8 { f_800f8758(p); return; }
        if v_pc >= 0x800F8A08 && v_pc <= 0x800F8C98 { f_800f8a08(p); return; }
        if v_pc >= 0x800F8CB4 && v_pc <= 0x800F8F44 { f_800f8cb4(p); return; }
        if v_pc >= 0x800F8F4C && v_pc <= 0x800F9118 { f_800f8f4c(p); return; }
        if v_pc >= 0x800F9120 && v_pc <= 0x800F93CC { f_800f9120(p); return; }
        if v_pc >= 0x800F93DC && v_pc <= 0x800F95EC { f_800f93dc(p); return; }
        if v_pc >= 0x800F95F0 && v_pc <= 0x800F9884 { f_800f95f0(p); return; }
    } else {
        if v_pc >= 0x800F988C && v_pc <= 0x800F9B08 { f_800f988c(p); return; }
        if v_pc >= 0x800F9B14 && v_pc <= 0x800F9DD0 { f_800f9b14(p); return; }
        if v_pc >= 0x800F9DDC && v_pc <= 0x800FA090 { f_800f9ddc(p); return; }
        if v_pc >= 0x800FA0A0 && v_pc <= 0x800FA2B0 { f_800fa0a0(p); return; }
        if v_pc >= 0x800FA2B4 && v_pc <= 0x800FA548 { f_800fa2b4(p); return; }
        if v_pc >= 0x800FA550 && v_pc <= 0x800FA7CC { f_800fa550(p); return; }
        if v_pc >= 0x800FA7D8 && v_pc <= 0x800FAA88 { f_800fa7d8(p); return; }
        if v_pc >= 0x800FAAA0 && v_pc <= 0x800FAD20 { f_800faaa0(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800f850c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F850C => {
                p.cycles += 15;
                p.r[4] = 0x51EB0000;
                p.r[4] = p.r[4] | 0x851F;
                p.r[3] = p.r[20] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[20]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[20]);
                p.r[3] = p.r[3] << 1;
                p.op_mult(p.r[3], p.r[4]);
                p.r[8] = p.r[2].wrapping_add(0u32);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[12] = p.hi;
                p.r[2] = ((p.r[12] as i32) >> 5) as u32;
                p.r[20] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[2] = if (p.r[20] as i32) < 71 { 1 } else { 0 };
                p.pc = if b_taken { 0x800F8558 } else { 0x800F8548 };
            }
            0x800F8548 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32 | 0x46;
                p.pc = if b_taken { 0x800F855C } else { 0x800F8550 };
            }
            0x800F8550 => {
                p.cycles += 2;
                p.r[3] = p.r[20].wrapping_add(0u32);
                p.pc = 0x800F855C;
            }
            0x800F8558 => {
                p.cycles += 1;
                p.r[3] = 0u32 | 0x1;
                p.pc = 0x800F855C;
            }
            0x800F855C => {
                p.cycles += 3;
                p.r[20] = p.r[3].wrapping_add(0u32);
                let b_taken = p.r[20] == 0u32;
                p.r[2] = 0u32 | 0xD7;
                p.pc = if b_taken { 0x800F862C } else { 0x800F8568 };
            }
            0x800F8568 => {
                p.cycles += 38;
                p.r[18] = 0x80180000;
                p.r[18] = p.r[18].wrapping_add(0x00002914);
                p.r[16] = p.r[19] << 4;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 3;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[17] = p.r[16].wrapping_add(p.r[18]);
                p.r[4] = 0u32 | 0xA;
                p.r[3] = 0u32 | 0x50;
                p.w16(p.r[17].wrapping_add(0x00000008), p.r[4] as u16);
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[2] as u16);
                p.w16(p.r[17].wrapping_add(0x00000010), p.r[3] as u16);
                p.w16(p.r[17].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = 0u32 | 0xE1;
                p.w16(p.r[17].wrapping_add(0x00000018), p.r[4] as u16);
                p.w16(p.r[17].wrapping_add(0x0000001A), p.r[2] as u16);
                p.w16(p.r[17].wrapping_add(0x00000020), p.r[3] as u16);
                p.w16(p.r[17].wrapping_add(0x00000022), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x0000291C)) as u32;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0x0000292C)) as u32;
                p.r[4] = p.r[8].wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_add(p.r[20]);
                p.r[3] = p.r[3].wrapping_add(p.r[20]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00002924), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00002934), p.r[3] as u16);
                p.r[31] = 0x800F8600;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800FBD04;
                return;
            }
            0x800F8600 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[31] = 0x800F860C;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80144BA0;
                return;
            }
            0x800F860C => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[18].wrapping_add(0x00000024);
                p.r[31] = 0x800F861C;
                p.r[5] = p.r[16].wrapping_add(p.r[5]);
                p.pc = 0x80144BA0;
                return;
            }
            0x800F861C => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[18] = p.r[18].wrapping_add(0x0000003C);
                p.r[31] = 0x800F862C;
                p.r[5] = p.r[16].wrapping_add(p.r[18]);
                p.pc = 0x80144BA0;
                return;
            }
            0x800F862C => {
                p.cycles += 14;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[3] = p.r16(p.r[11].wrapping_add(0x000007F8)) as u32;
                p.r[4] = 0x66660000;
                p.r[4] = p.r[4] | 0x6667;
                p.r[3] = p.r[3] << 16;
                p.r[2] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[12] = p.hi;
                p.r[2] = ((p.r[12] as i32) >> 2) as u32;
                p.r[20] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800F8664;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.pc = 0x800FBDD4;
                return;
            }
            0x800F8664 => {
                p.cycles += 15;
                p.r[4] = 0x51EB0000;
                p.r[4] = p.r[4] | 0x851F;
                p.r[3] = p.r[20] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[20]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[20]);
                p.r[3] = p.r[3] << 1;
                p.op_mult(p.r[3], p.r[4]);
                p.r[8] = p.r[2].wrapping_add(0u32);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[11] = p.hi;
                p.r[2] = ((p.r[11] as i32) >> 5) as u32;
                p.r[20] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[2] = if (p.r[20] as i32) < 47 { 1 } else { 0 };
                p.pc = if b_taken { 0x800F86B0 } else { 0x800F86A0 };
            }
            0x800F86A0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32 | 0x2E;
                p.pc = if b_taken { 0x800F86B4 } else { 0x800F86A8 };
            }
            0x800F86A8 => {
                p.cycles += 2;
                p.r[3] = p.r[20].wrapping_add(0u32);
                p.pc = 0x800F86B4;
            }
            0x800F86B0 => {
                p.cycles += 1;
                p.r[3] = 0u32 | 0x1;
                p.pc = 0x800F86B4;
            }
            0x800F86B4 => {
                p.cycles += 3;
                p.r[20] = p.r[3].wrapping_add(0u32);
                let b_taken = p.r[20] == 0u32;
                p.pc = if b_taken { 0x800F887C } else { 0x800F86C0 };
                if b_taken { return; }
            }
            0x800F86C0 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000A70)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[19] << 4;
                p.pc = if b_taken { 0x800F8758 } else { 0x800F86D8 };
                if b_taken { return; }
            }
            0x800F86D8 => {
                p.cycles += 32;
                p.r[6] = 0x80180000;
                p.r[6] = p.r[6].wrapping_add(0x000029A4);
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[2].wrapping_add(p.r[6]);
                p.r[7] = 0u32 | 0x10F;
                p.r[4] = 0u32 | 0x96;
                p.r[5] = 0u32 | 0x13D;
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[7] as u16);
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[4] as u16);
                p.w16(p.r[3].wrapping_add(0x00000010), p.r[5] as u16);
                p.w16(p.r[3].wrapping_add(0x00000012), p.r[4] as u16);
                p.r[4] = 0u32 | 0x9B;
                p.r[6] = p.r[6].wrapping_add(0x00000024);
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.w16(p.r[3].wrapping_add(0x00000018), p.r[7] as u16);
                p.w16(p.r[3].wrapping_add(0x0000001A), p.r[4] as u16);
                p.w16(p.r[3].wrapping_add(0x00000020), p.r[5] as u16);
                p.r[5] = 0u32 | 0x10E;
                p.w16(p.r[3].wrapping_add(0x00000022), p.r[4] as u16);
                p.r[3] = 0u32 | 0x95;
                p.r[4] = 0u32 | 0x13E;
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000C), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000E), p.r[3] as u16);
                p.r[3] = 0u32 | 0x9C;
                p.pc = 0x800F87D4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f8758(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F8758 => {
                p.cycles += 31;
                p.r[6] = 0x80180000;
                p.r[6] = p.r[6].wrapping_add(0x000029A4);
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[2].wrapping_add(p.r[6]);
                p.r[7] = 0u32 | 0x10F;
                p.r[4] = 0u32 | 0xB2;
                p.r[5] = 0u32 | 0x13D;
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[7] as u16);
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[4] as u16);
                p.w16(p.r[3].wrapping_add(0x00000010), p.r[5] as u16);
                p.w16(p.r[3].wrapping_add(0x00000012), p.r[4] as u16);
                p.r[4] = 0u32 | 0xB7;
                p.r[6] = p.r[6].wrapping_add(0x00000024);
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.w16(p.r[3].wrapping_add(0x00000018), p.r[7] as u16);
                p.w16(p.r[3].wrapping_add(0x0000001A), p.r[4] as u16);
                p.w16(p.r[3].wrapping_add(0x00000020), p.r[5] as u16);
                p.r[5] = 0u32 | 0x10E;
                p.w16(p.r[3].wrapping_add(0x00000022), p.r[4] as u16);
                p.r[3] = 0u32 | 0xB1;
                p.r[4] = 0u32 | 0x13E;
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000C), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000E), p.r[3] as u16);
                p.r[3] = 0u32 | 0xB8;
                p.pc = 0x800F87D4;
            }
            0x800F87D4 => {
                p.cycles += 31;
                p.w16(p.r[2].wrapping_add(0x00000010), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x00000012), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x00000014), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x00000016), p.r[3] as u16);
                p.r[4] = p.r[8].wrapping_add(0u32);
                p.r[16] = p.r[19] << 4;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 3;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x000029AC)) as u32;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0x000029BC)) as u32;
                p.r[17] = 0x80180000;
                p.r[17] = p.r[17].wrapping_add(0x000029A4);
                p.r[18] = p.r[16].wrapping_add(p.r[17]);
                p.r[2] = p.r[2].wrapping_add(p.r[20]);
                p.r[3] = p.r[3].wrapping_add(p.r[20]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x000029B4), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x000029C4), p.r[3] as u16);
                p.r[31] = 0x800F8850;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800FBD04;
                return;
            }
            0x800F8850 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[31] = 0x800F885C;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = 0x80144BA0;
                return;
            }
            0x800F885C => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[17].wrapping_add(0x00000024);
                p.r[31] = 0x800F886C;
                p.r[5] = p.r[16].wrapping_add(p.r[5]);
                p.pc = 0x80144BA0;
                return;
            }
            0x800F886C => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[17] = p.r[17].wrapping_add(0x0000003C);
                p.r[31] = 0x800F887C;
                p.r[5] = p.r[16].wrapping_add(p.r[17]);
                p.pc = 0x80144BA0;
                return;
            }
            0x800F887C => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000A70)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[19] << 4;
                p.pc = if b_taken { 0x800F8C08 } else { 0x800F8894 };
                if b_taken { return; }
            }
            0x800F8894 => {
                p.cycles += 12;
                p.r[2] = p.r[3].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[5] = p.r[2] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x000029EC)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[21] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800F8BB8 } else { 0x800F88C4 };
                if b_taken { return; }
            }
            0x800F88C4 => {
                p.cycles += 11;
                p.r[18] = 0x80180000;
                p.r[18] = p.r[18].wrapping_add(0x000029F0);
                p.r[22] = 0u32 | 0xA2;
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.r[16] = p.r[17].wrapping_add(0u32);
                p.r[30] = p.r[16].wrapping_add(0u32);
                p.r[23] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000030), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000038), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000040), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000048), 0u32);
                p.pc = 0x800F88F0;
            }
            0x800F88F0 => {
                p.cycles += 10;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r[12].wrapping_add(p.r[11]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x000007D6)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[20] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[20] as i32) <= 0;
                p.pc = if b_taken { 0x800F8B44 } else { 0x800F8918 };
                if b_taken { return; }
            }
            0x800F8918 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[11].wrapping_add(0x000007D5)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[21];
                p.r[2] = p.r[30].wrapping_add(p.r[18]);
                p.pc = if b_taken { 0x800F896C } else { 0x800F8930 };
            }
            0x800F8930 => {
                p.cycles += 15;
                p.r[2] = p.r[3].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[23].wrapping_add(p.r[2]);
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.r[12] = 0u32 | 0x8C;
                p.r[11] = 0u32 | 0xA;
                p.w8(p.r[2].wrapping_add(0x00000005), p.r[12] as u8);
                p.w8(p.r[2].wrapping_add(0x00000006), p.r[11] as u8);
                p.pc = 0x800F8978;
            }
            0x800F896C => {
                p.cycles += 3;
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000005), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000006), 0u32 as u8);
                p.pc = 0x800F8978;
            }
            0x800F8978 => {
                p.cycles += 6;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r8(p.r[12].wrapping_add(0x000007CE)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x800F89A4 } else { 0x800F8990 };
            }
            0x800F8990 => {
                p.cycles += 2;
                let b_taken = p.r[21] != p.r[2];
                p.r[3] = p.r[30].wrapping_add(p.r[18]);
                p.pc = if b_taken { 0x800F89A8 } else { 0x800F8998 };
            }
            0x800F8998 => {
                p.cycles += 3;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x800F89A4;
                p.r[5] = 0u32 | 0x3;
                p.pc = 0x800FB588;
                return;
            }
            0x800F89A4 => {
                p.cycles += 1;
                p.r[3] = p.r[30].wrapping_add(p.r[18]);
                p.pc = 0x800F89A8;
            }
            0x800F89A8 => {
                p.cycles += 10;
                p.r[2] = 0u32 | 0x120;
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[17].wrapping_add(p.r[18]);
                p.r[5] = p.r[5].wrapping_add(p.r[23]);
                p.r[2] = p.r[11].wrapping_add(0x000000A3);
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[31] = 0x800F89D0;
                p.pc = 0x80144BA0;
                return;
            }
            0x800F89D0 => {
                p.cycles += 6;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[18].wrapping_add(0x000000C8);
                p.r[5] = p.r[17].wrapping_add(p.r[5]);
                p.r[31] = 0x800F89E8;
                p.r[5] = p.r[5].wrapping_add(p.r[12]);
                p.pc = 0x80144BA0;
                return;
            }
            0x800F89E8 => {
                p.cycles += 8;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r8(p.r[11].wrapping_add(0x000007D5)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[21];
                p.r[2] = p.r[18].wrapping_add(0x00000280);
                p.pc = if b_taken { 0x800F8A3C } else { 0x800F8A08 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f8a08(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F8A08 => {
                p.cycles += 13;
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.r[12] = 0u32 | 0x8C;
                p.r[11] = 0u32 | 0xA;
                p.w8(p.r[2].wrapping_add(0x00000005), p.r[12] as u8);
                p.w8(p.r[2].wrapping_add(0x00000006), p.r[11] as u8);
                p.r[2] = p.r[18].wrapping_add(0x00000294);
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000005), p.r[12] as u8);
                p.w8(p.r[2].wrapping_add(0x00000006), p.r[11] as u8);
                p.pc = 0x800F8A60;
            }
            0x800F8A3C => {
                p.cycles += 9;
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000005), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000006), 0u32 as u8);
                p.r[2] = p.r[18].wrapping_add(0x00000294);
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000005), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000006), 0u32 as u8);
                p.pc = 0x800F8A60;
            }
            0x800F8A60 => {
                p.cycles += 6;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r8(p.r[12].wrapping_add(0x000007CE)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x800F8A8C } else { 0x800F8A78 };
            }
            0x800F8A78 => {
                p.cycles += 2;
                let b_taken = p.r[21] != p.r[2];
                p.r[2] = if (p.r[20] as i32) < 10 { 1 } else { 0 };
                p.pc = if b_taken { 0x800F8A90 } else { 0x800F8A80 };
            }
            0x800F8A80 => {
                p.cycles += 3;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x800F8A8C;
                p.r[5] = 0u32 | 0x3;
                p.pc = 0x800FB684;
                return;
            }
            0x800F8A8C => {
                p.cycles += 1;
                p.r[2] = if (p.r[20] as i32) < 10 { 1 } else { 0 };
                p.pc = 0x800F8A90;
            }
            0x800F8A90 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F8AD8 } else { 0x800F8A98 };
            }
            0x800F8A98 => {
                p.cycles += 16;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00002C84);
                p.r[5] = p.r[2].wrapping_add(0xFFFFFFEC);
                p.r[5] = p.r[17].wrapping_add(p.r[5]);
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[7] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[12] = 0x80180000;
                p.r[12] = p.r[12].wrapping_add(0x00002F10);
                p.r[6] = p.r[17].wrapping_add(p.r[12]);
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[3] = 0u32 | 0x114;
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[22] as u16);
                p.r[5] = p.r[5].wrapping_add(p.r[11]);
                p.r[5] = p.r[5].wrapping_add(0x00000014);
                p.pc = 0x800F8B20;
            }
            0x800F8AD8 => {
                p.cycles += 18;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00002C70);
                p.r[5] = p.r[17].wrapping_add(p.r[3]);
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[7] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[12] = 0x80180000;
                p.r[12] = p.r[12].wrapping_add(0x00002F10);
                p.r[6] = p.r[17].wrapping_add(p.r[12]);
                p.r[8] = p.r[16].wrapping_add(p.r[3]);
                p.r[2] = 0u32 | 0x110;
                p.r[3] = p.r[3].wrapping_add(0x00000014);
                p.r[3] = p.r[16].wrapping_add(p.r[3]);
                p.w16(p.r[8].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0u32 | 0x114;
                p.w16(p.r[8].wrapping_add(0x0000000A), p.r[22] as u16);
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[2] as u16);
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[22] as u16);
                p.r[5] = p.r[5].wrapping_add(p.r[11]);
                p.pc = 0x800F8B20;
            }
            0x800F8B20 => {
                p.cycles += 2;
                p.r[31] = 0x800F8B28;
                p.pc = 0x8014E194;
                return;
            }
            0x800F8B28 => {
                p.cycles += 7;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0x00002E00);
                p.r[5] = p.r[17].wrapping_add(p.r[5]);
                p.r[31] = 0x800F8B44;
                p.r[5] = p.r[5].wrapping_add(p.r[11]);
                p.pc = 0x80144BA0;
                return;
            }
            0x800F8B44 => {
                p.cycles += 29;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[22] = p.r[22].wrapping_add(0x00000008);
                p.r[16] = p.r[16].wrapping_add(0x00000028);
                p.r[3] = p.r[19] << 4;
                p.r[2] = p.r[3].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[12] = p.r[12].wrapping_add(0x0000000C);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[12]);
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[11] = p.r[11].wrapping_add(0x00000002);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[11]);
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[12] = p.r[12].wrapping_add(0x00000008);
                p.r[11] = p.r[11].wrapping_add(0x00000028);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[12]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[11]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x000029EC)) as i16 as i32) as u32;
                p.r[30] = p.r[30].wrapping_add(0x00000014);
                p.r[21] = p.r[21].wrapping_add(0x00000001);
                p.r[2] = if (p.r[21] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[23] = p.r[23].wrapping_add(0x00000014);
                p.pc = if b_taken { 0x800F88F0 } else { 0x800F8BB8 };
                if b_taken { return; }
            }
            0x800F8BB8 => {
                p.cycles += 13;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[16] = p.r[19] << 4;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 3;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[17] = 0x80180000;
                p.r[17] = p.r[17].wrapping_add(0x00002E78);
                p.r[18] = p.r[16].wrapping_add(p.r[17]);
                p.r[31] = 0x800F8BEC;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = 0x80144BA0;
                return;
            }
            0x800F8BEC => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[31] = 0x800F8BF8;
                p.r[5] = p.r[18].wrapping_add(0x00000018);
                p.pc = 0x80144BA0;
                return;
            }
            0x800F8BF8 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[17] = p.r[17].wrapping_add(0x00000030);
                p.r[5] = p.r[16].wrapping_add(p.r[17]);
                p.pc = 0x800F8E4C;
                return;
            }
            0x800F8C08 => {
                p.cycles += 14;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r8(p.r[12].wrapping_add(0x000007D5)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[21] = ((p.r[2] as i32) >> 24) as u32;
                p.r[22] = p.r[21] << 1;
                p.r[2] = p.r[22].wrapping_add(p.r[12]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x000007D6)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[20] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[17] = p.r[21] << 2;
                p.pc = if b_taken { 0x800F8E54 } else { 0x800F8C40 };
                if b_taken { return; }
            }
            0x800F8C40 => {
                p.cycles += 22;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[18] = 0x80180000;
                p.r[18] = p.r[18].wrapping_add(0x00002B30);
                p.r[17] = p.r[17].wrapping_add(p.r[21]);
                p.r[3] = p.r[17] << 2;
                p.r[16] = p.r[19] << 4;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 3;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[5] = p.r[16].wrapping_add(p.r[18]);
                p.r[5] = p.r[5].wrapping_add(p.r[3]);
                p.r[3] = p.r[3].wrapping_add(p.r[16]);
                p.r[3] = p.r[3].wrapping_add(p.r[18]);
                p.r[2] = 0u32 | 0x11B;
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0u32 | 0xBF;
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[31] = 0x800F8C98;
                p.r[17] = p.r[17] << 3;
                p.pc = 0x80144BA0;
                return;
            }
            0x800F8C98 => {
                p.cycles += 7;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[2] = p.r[18].wrapping_add(0x000000C8);
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[5] = p.r[22].wrapping_add(p.r[21]);
                p.r[5] = p.r[5] << 2;
                p.r[31] = 0x800F8CB4;
                p.r[5] = p.r[2].wrapping_add(p.r[5]);
                p.pc = 0x80144BA0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f8cb4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F8CB4 => {
                p.cycles += 19;
                p.r[2] = p.r[18].wrapping_add(0x00000140);
                p.r[17] = p.r[17].wrapping_add(p.r[16]);
                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.r[4] = 0u32 | 0x8C;
                p.r[3] = 0u32 | 0xA;
                p.r[18] = p.r[18].wrapping_add(0x00000154);
                p.r[17] = p.r[17].wrapping_add(p.r[18]);
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000005), p.r[4] as u8);
                p.w8(p.r[2].wrapping_add(0x00000006), p.r[3] as u8);
                p.w8(p.r[17].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000005), p.r[4] as u8);
                p.w8(p.r[17].wrapping_add(0x00000006), p.r[3] as u8);
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r8(p.r[11].wrapping_add(0x000007CE)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x800F8D20 } else { 0x800F8D00 };
            }
            0x800F8D00 => {
                p.cycles += 2;
                let b_taken = p.r[21] != p.r[2];
                p.r[2] = if (p.r[20] as i32) < 10 { 1 } else { 0 };
                p.pc = if b_taken { 0x800F8D24 } else { 0x800F8D08 };
            }
            0x800F8D08 => {
                p.cycles += 3;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x800F8D14;
                p.r[5] = 0u32 | 0x3;
                p.pc = 0x800FB588;
                return;
            }
            0x800F8D14 => {
                p.cycles += 3;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x800F8D20;
                p.r[5] = 0u32 | 0x3;
                p.pc = 0x800FB684;
                return;
            }
            0x800F8D20 => {
                p.cycles += 1;
                p.r[2] = if (p.r[20] as i32) < 10 { 1 } else { 0 };
                p.pc = 0x800F8D24;
            }
            0x800F8D24 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F8D98 } else { 0x800F8D2C };
            }
            0x800F8D2C => {
                p.cycles += 27;
                p.r[8] = 0x80180000;
                p.r[8] = p.r[8].wrapping_add(0x00002C84);
                p.r[3] = p.r[21] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[21]);
                p.r[3] = p.r[3] << 3;
                p.r[2] = p.r[19] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[5] = p.r[8].wrapping_add(0xFFFFFFEC);
                p.r[5] = p.r[2].wrapping_add(p.r[5]);
                p.r[5] = p.r[5].wrapping_add(p.r[3]);
                p.r[5] = p.r[5].wrapping_add(0x00000014);
                p.r[6] = p.r[8].wrapping_add(0x0000028C);
                p.r[6] = p.r[2].wrapping_add(p.r[6]);
                p.r[7] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3].wrapping_add(p.r[8]);
                p.r[2] = 0u32 | 0x114;
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0u32 | 0xBE;
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[2] as u16);
                p.pc = 0x800F8E08;
            }
            0x800F8D98 => {
                p.cycles += 28;
                p.r[9] = 0x80180000;
                p.r[9] = p.r[9].wrapping_add(0x00002C70);
                p.r[3] = p.r[21] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[21]);
                p.r[3] = p.r[3] << 3;
                p.r[2] = p.r[19] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[5] = p.r[2].wrapping_add(p.r[9]);
                p.r[5] = p.r[5].wrapping_add(p.r[3]);
                p.r[6] = p.r[9].wrapping_add(0x000002A0);
                p.r[6] = p.r[2].wrapping_add(p.r[6]);
                p.r[7] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[8] = p.r[3].wrapping_add(p.r[9]);
                p.r[2] = 0u32 | 0x110;
                p.r[10] = 0u32 | 0xBE;
                p.r[9] = p.r[9].wrapping_add(0x00000014);
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.w16(p.r[8].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0u32 | 0x114;
                p.w16(p.r[8].wrapping_add(0x0000000A), p.r[10] as u16);
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[2] as u16);
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[10] as u16);
                p.pc = 0x800F8E08;
            }
            0x800F8E08 => {
                p.cycles += 2;
                p.r[31] = 0x800F8E10;
                p.pc = 0x8014E194;
                return;
            }
            0x800F8E10 => {
                p.cycles += 15;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[19] << 4;
                p.r[5] = p.r[5].wrapping_sub(p.r[19]);
                p.r[5] = p.r[5] << 3;
                p.r[5] = p.r[5].wrapping_sub(p.r[19]);
                p.r[5] = p.r[5] << 2;
                p.r[5] = p.r[5].wrapping_sub(p.r[19]);
                p.r[5] = p.r[5] << 2;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00002E00);
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[2] = p.r[21] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[21]);
                p.r[2] = p.r[2] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.pc = 0x800F8E4C;
            }
            0x800F8E4C => {
                p.cycles += 2;
                p.r[31] = 0x800F8E54;
                p.pc = 0x80144BA0;
                return;
            }
            0x800F8E54 => {
                p.cycles += 12;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[2] = p.r[19] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[16] = p.r[2] << 2;
                p.r[17] = 0x80180000;
                p.r[17] = p.r[17].wrapping_add(0x00002FA8);
                p.r[31] = 0x800F8E84;
                p.r[5] = p.r[16].wrapping_add(p.r[17]);
                p.pc = 0x80144BA0;
                return;
            }
            0x800F8E84 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[17].wrapping_add(0x00000014);
                p.r[31] = 0x800F8E94;
                p.r[5] = p.r[16].wrapping_add(p.r[5]);
                p.pc = 0x80144BA0;
                return;
            }
            0x800F8E94 => {
                p.cycles += 17;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[3] = p.r16(p.r[12].wrapping_add(0x000007FA)) as u32;
                p.r[4] = 0x66660000;
                p.r[4] = p.r[4] | 0x6667;
                p.r[3] = p.r[3] << 16;
                p.r[2] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[11] = p.hi;
                p.r[2] = ((p.r[11] as i32) >> 2) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 16;
                p.r[20] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[20] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[6] = p.r[17].wrapping_add(0xFFFFFF68);
                p.pc = if b_taken { 0x800F8F0C } else { 0x800F8ED8 };
            }
            0x800F8ED8 => {
                p.cycles += 13;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[5] = p.r[17].wrapping_add(p.r[16]);
                p.r[5] = p.r[5].wrapping_add(0x00000034);
                p.r[6] = p.r[16].wrapping_add(p.r[6]);
                p.r[7] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[2] = p.r[17].wrapping_add(0x00000034);
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[3] = 0u32 | 0xF8;
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[3] as u16);
                p.r[3] = 0u32 | 0xC7;
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[3] as u16);
                p.pc = 0x800F8F44;
            }
            0x800F8F0C => {
                p.cycles += 14;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[5] = p.r[17].wrapping_add(0x00000020);
                p.r[5] = p.r[16].wrapping_add(p.r[5]);
                p.r[7] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[6] = p.r[16].wrapping_add(p.r[6]);
                p.r[2] = 0u32 | 0xF4;
                p.r[8] = 0u32 | 0xC7;
                p.w16(p.r[5].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = p.r[17].wrapping_add(0x00000034);
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[3] = 0u32 | 0xF8;
                p.w16(p.r[5].wrapping_add(0x0000000A), p.r[8] as u16);
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[8] as u16);
                p.pc = 0x800F8F44;
            }
            0x800F8F44 => {
                p.cycles += 2;
                p.r[31] = 0x800F8F4C;
                p.pc = 0x8014E194;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f8f4c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F8F4C => {
                p.cycles += 12;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[2] = p.r[19] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[16] = p.r[2] << 2;
                p.r[17] = 0x80180000;
                p.r[17] = p.r[17].wrapping_add(0x00002FF0);
                p.r[31] = 0x800F8F7C;
                p.r[5] = p.r[16].wrapping_add(p.r[17]);
                p.pc = 0x80144BA0;
                return;
            }
            0x800F8F7C => {
                p.cycles += 2;
                p.r[31] = 0x800F8F84;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x8011CD08;
                return;
            }
            0x800F8F84 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F8F90 } else { 0x800F8F8C };
            }
            0x800F8F8C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800F8F90;
            }
            0x800F8F90 => {
                p.cycles += 14;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xD8;
                p.r[6] = 0u32 | 0xDF;
                p.r[7] = p.r[17].wrapping_add(0xFFFFFF70);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[7] = p.r[16].wrapping_add(p.r[7]);
                p.r[2] = p.r[17].wrapping_add(0xFFFFFED0);
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r[17].wrapping_add(0xFFFFFFAC);
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[31] = 0x800F8FC8;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[3]);
                p.pc = 0x800FB768;
                return;
            }
            0x800F8FC8 => {
                p.cycles += 2;
                p.r[31] = 0x800F8FD0;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80129B20;
                return;
            }
            0x800F8FD0 => {
                p.cycles += 9;
                p.r[4] = 0u32 | 0x2;
                p.r[5] = 0u32 | 0x24;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000000F0));
                p.r[6] = 0u32 | 0x96;
                p.r[7] = 0u32 | 0x24;
                p.r[2] = p.r[2].wrapping_add(0x0000002F);
                p.w8(p.r[3].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[31] = 0x800F8FF4;
                p.pc = 0x80114284;
                return;
            }
            0x800F8FF4 => {
                p.cycles += 13;
                p.r[4] = 0u32 | 0x2;
                p.r[5] = 0u32 | 0x32;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000000F0));
                p.r[8] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[6] = 0u32 | 0xD4;
                p.r[7] = 0x80180000;
                p.r[7] = p.r[7].wrapping_add(0x0000208C);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00002098);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.r[31] = 0x800F9028;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[8]);
                p.pc = 0x80113A14;
                return;
            }
            0x800F9028 => {
                p.cycles += 2;
                p.r[31] = 0x800F9030;
                p.pc = 0x800D1C00;
                return;
            }
            0x800F9030 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F9044 } else { 0x800F9038 };
            }
            0x800F9038 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[31] = 0x800F9044;
                p.pc = 0x800FBB0C;
                return;
            }
            0x800F9044 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[31] = 0x800F9050;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.pc = 0x80141A30;
                return;
            }
            0x800F9050 => {
                p.cycles += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000074));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000070));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000006C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[29] = p.r[29].wrapping_add(0x00000078);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800F9084 => {
                p.cycles += 21;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF88);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[19]);
                p.r[19] = p.r[4].wrapping_add(0u32);
                p.r[4] = p.r[5] << 4;
                p.r[2] = p.r[19] << 3;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x000028D0);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000074), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[16]);
                p.w32(p.r[28].wrapping_add(0x00000538), p.r[4]);
                p.r[31] = 0x800F90D8;
                p.r[5] = 0u32 | 0x2;
                p.pc = 0x80141938;
                return;
            }
            0x800F90D8 => {
                p.cycles += 2;
                p.r[31] = 0x800F90E0;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x800F90E0 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[3] = p.r8(p.r[1].wrapping_add(0x00000A6C)) as u32;
                                let b_taken = p.r[3] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.pc = if b_taken { 0x800F9104 } else { 0x800F90F8 };
            }
            0x800F90F8 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[31] = 0x800F9104;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x800FBE68;
                return;
            }
            0x800F9104 => {
                p.cycles += 2;
                p.r[31] = 0x800F910C;
                p.pc = 0x8011EDAC;
                return;
            }
            0x800F910C => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x2;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800F918C } else { 0x800F9118 };
                if b_taken { return; }
            }
            0x800F9118 => {
                p.cycles += 2;
                let b_taken = p.r[19] != 0u32;
                p.pc = if b_taken { 0x800F9180 } else { 0x800F9120 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f9120(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F9120 => {
                p.cycles += 2;
                p.r[31] = 0x800F9128;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80129B20;
                return;
            }
            0x800F9128 => {
                p.cycles += 9;
                p.r[4] = 0u32 | 0x2;
                p.r[5] = 0u32 | 0x24;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000000F0));
                p.r[6] = 0u32 | 0x96;
                p.r[7] = 0u32 | 0x24;
                p.r[2] = p.r[2].wrapping_add(0x0000002F);
                p.w8(p.r[3].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[31] = 0x800F914C;
                p.pc = 0x80114284;
                return;
            }
            0x800F914C => {
                p.cycles += 13;
                p.r[4] = 0u32 | 0x2;
                p.r[5] = 0u32 | 0xB;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000000F0));
                p.r[8] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[6] = 0u32 | 0xDE;
                p.r[7] = 0x80180000;
                p.r[7] = p.r[7].wrapping_add(0x00002160);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x0000216C);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.r[31] = 0x800F9180;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[8]);
                p.pc = 0x801139D8;
                return;
            }
            0x800F9180 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[31] = 0x800F918C;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x800FD0D0;
                return;
            }
            0x800F918C => {
                p.cycles += 14;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[3] = p.r16(p.r[11].wrapping_add(0x000007F8)) as u32;
                p.r[4] = 0x66660000;
                p.r[4] = p.r[4] | 0x6667;
                p.r[3] = p.r[3] << 16;
                p.r[2] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[12] = p.hi;
                p.r[2] = ((p.r[12] as i32) >> 2) as u32;
                p.r[20] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800F91C4;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.pc = 0x800FBDD4;
                return;
            }
            0x800F91C4 => {
                p.cycles += 15;
                p.r[4] = 0x51EB0000;
                p.r[4] = p.r[4] | 0x851F;
                p.r[3] = p.r[20] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[20]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[20]);
                p.r[3] = p.r[3] << 1;
                p.op_mult(p.r[3], p.r[4]);
                p.r[8] = p.r[2].wrapping_add(0u32);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[11] = p.hi;
                p.r[2] = ((p.r[11] as i32) >> 5) as u32;
                p.r[20] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[2] = if (p.r[20] as i32) < 47 { 1 } else { 0 };
                p.pc = if b_taken { 0x800F9210 } else { 0x800F9200 };
            }
            0x800F9200 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32 | 0x2E;
                p.pc = if b_taken { 0x800F9214 } else { 0x800F9208 };
            }
            0x800F9208 => {
                p.cycles += 2;
                p.r[3] = p.r[20].wrapping_add(0u32);
                p.pc = 0x800F9214;
            }
            0x800F9210 => {
                p.cycles += 1;
                p.r[3] = 0u32 | 0x1;
                p.pc = 0x800F9214;
            }
            0x800F9214 => {
                p.cycles += 3;
                p.r[20] = p.r[3].wrapping_add(0u32);
                let b_taken = p.r[20] == 0u32;
                p.pc = if b_taken { 0x800F93DC } else { 0x800F9220 };
                if b_taken { return; }
            }
            0x800F9220 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000A70)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[19] << 4;
                p.pc = if b_taken { 0x800F92B8 } else { 0x800F9238 };
            }
            0x800F9238 => {
                p.cycles += 32;
                p.r[6] = 0x80180000;
                p.r[6] = p.r[6].wrapping_add(0x000029A4);
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[2].wrapping_add(p.r[6]);
                p.r[7] = 0u32 | 0x70;
                p.r[4] = 0u32 | 0x96;
                p.r[5] = 0u32 | 0x9E;
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[7] as u16);
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[4] as u16);
                p.w16(p.r[3].wrapping_add(0x00000010), p.r[5] as u16);
                p.w16(p.r[3].wrapping_add(0x00000012), p.r[4] as u16);
                p.r[4] = 0u32 | 0x9B;
                p.r[6] = p.r[6].wrapping_add(0x00000024);
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.w16(p.r[3].wrapping_add(0x00000018), p.r[7] as u16);
                p.w16(p.r[3].wrapping_add(0x0000001A), p.r[4] as u16);
                p.w16(p.r[3].wrapping_add(0x00000020), p.r[5] as u16);
                p.r[5] = 0u32 | 0x6F;
                p.w16(p.r[3].wrapping_add(0x00000022), p.r[4] as u16);
                p.r[3] = 0u32 | 0x95;
                p.r[4] = 0u32 | 0x9F;
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000C), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000E), p.r[3] as u16);
                p.r[3] = 0u32 | 0x9C;
                p.pc = 0x800F9334;
            }
            0x800F92B8 => {
                p.cycles += 31;
                p.r[6] = 0x80180000;
                p.r[6] = p.r[6].wrapping_add(0x000029A4);
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[2].wrapping_add(p.r[6]);
                p.r[7] = 0u32 | 0x70;
                p.r[4] = 0u32 | 0xB2;
                p.r[5] = 0u32 | 0x9E;
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[7] as u16);
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[4] as u16);
                p.w16(p.r[3].wrapping_add(0x00000010), p.r[5] as u16);
                p.w16(p.r[3].wrapping_add(0x00000012), p.r[4] as u16);
                p.r[4] = 0u32 | 0xB7;
                p.r[6] = p.r[6].wrapping_add(0x00000024);
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.w16(p.r[3].wrapping_add(0x00000018), p.r[7] as u16);
                p.w16(p.r[3].wrapping_add(0x0000001A), p.r[4] as u16);
                p.w16(p.r[3].wrapping_add(0x00000020), p.r[5] as u16);
                p.r[5] = 0u32 | 0x6F;
                p.w16(p.r[3].wrapping_add(0x00000022), p.r[4] as u16);
                p.r[3] = 0u32 | 0xB1;
                p.r[4] = 0u32 | 0x9F;
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000C), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000E), p.r[3] as u16);
                p.r[3] = 0u32 | 0xB8;
                p.pc = 0x800F9334;
            }
            0x800F9334 => {
                p.cycles += 31;
                p.w16(p.r[2].wrapping_add(0x00000010), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x00000012), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x00000014), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x00000016), p.r[3] as u16);
                p.r[4] = p.r[8].wrapping_add(0u32);
                p.r[16] = p.r[19] << 4;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 3;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x000029AC)) as u32;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0x000029BC)) as u32;
                p.r[17] = 0x80180000;
                p.r[17] = p.r[17].wrapping_add(0x000029A4);
                p.r[18] = p.r[16].wrapping_add(p.r[17]);
                p.r[2] = p.r[2].wrapping_add(p.r[20]);
                p.r[3] = p.r[3].wrapping_add(p.r[20]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x000029B4), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x000029C4), p.r[3] as u16);
                p.r[31] = 0x800F93B0;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800FBD04;
                return;
            }
            0x800F93B0 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[31] = 0x800F93BC;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = 0x80144BA0;
                return;
            }
            0x800F93BC => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[17].wrapping_add(0x00000024);
                p.r[31] = 0x800F93CC;
                p.r[5] = p.r[16].wrapping_add(p.r[5]);
                p.pc = 0x80144BA0;
                return;
            }
            0x800F93CC => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[17] = p.r[17].wrapping_add(0x0000003C);
                p.r[31] = 0x800F93DC;
                p.r[5] = p.r[16].wrapping_add(p.r[17]);
                p.pc = 0x80144BA0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f93dc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F93DC => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000A70)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[19] << 4;
                p.pc = if b_taken { 0x800F9768 } else { 0x800F93F4 };
                if b_taken { return; }
            }
            0x800F93F4 => {
                p.cycles += 12;
                p.r[2] = p.r[3].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[5] = p.r[2] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x000029EC)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[21] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800F9718 } else { 0x800F9424 };
                if b_taken { return; }
            }
            0x800F9424 => {
                p.cycles += 11;
                p.r[18] = 0x80180000;
                p.r[18] = p.r[18].wrapping_add(0x000029F0);
                p.r[22] = 0u32 | 0xA2;
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.r[16] = p.r[17].wrapping_add(0u32);
                p.r[30] = p.r[16].wrapping_add(0u32);
                p.r[23] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000030), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000038), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000040), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000048), 0u32);
                p.pc = 0x800F9450;
            }
            0x800F9450 => {
                p.cycles += 10;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r[12].wrapping_add(p.r[11]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x000007D6)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[20] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[20] as i32) <= 0;
                p.pc = if b_taken { 0x800F96A4 } else { 0x800F9478 };
                if b_taken { return; }
            }
            0x800F9478 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[11].wrapping_add(0x000007D5)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[21];
                p.r[2] = p.r[30].wrapping_add(p.r[18]);
                p.pc = if b_taken { 0x800F94CC } else { 0x800F9490 };
            }
            0x800F9490 => {
                p.cycles += 15;
                p.r[2] = p.r[3].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[23].wrapping_add(p.r[2]);
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.r[12] = 0u32 | 0x8C;
                p.r[11] = 0u32 | 0xA;
                p.w8(p.r[2].wrapping_add(0x00000005), p.r[12] as u8);
                p.w8(p.r[2].wrapping_add(0x00000006), p.r[11] as u8);
                p.pc = 0x800F94D8;
            }
            0x800F94CC => {
                p.cycles += 3;
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000005), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000006), 0u32 as u8);
                p.pc = 0x800F94D8;
            }
            0x800F94D8 => {
                p.cycles += 6;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r8(p.r[12].wrapping_add(0x000007CE)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x800F9504 } else { 0x800F94F0 };
            }
            0x800F94F0 => {
                p.cycles += 2;
                let b_taken = p.r[21] != p.r[2];
                p.r[3] = p.r[30].wrapping_add(p.r[18]);
                p.pc = if b_taken { 0x800F9508 } else { 0x800F94F8 };
            }
            0x800F94F8 => {
                p.cycles += 3;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x800F9504;
                p.r[5] = 0u32 | 0x3;
                p.pc = 0x800FB588;
                return;
            }
            0x800F9504 => {
                p.cycles += 1;
                p.r[3] = p.r[30].wrapping_add(p.r[18]);
                p.pc = 0x800F9508;
            }
            0x800F9508 => {
                p.cycles += 10;
                p.r[2] = 0u32 | 0x80;
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[17].wrapping_add(p.r[18]);
                p.r[5] = p.r[5].wrapping_add(p.r[23]);
                p.r[2] = p.r[11].wrapping_add(0x000000A3);
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[31] = 0x800F9530;
                p.pc = 0x80144BA0;
                return;
            }
            0x800F9530 => {
                p.cycles += 6;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[18].wrapping_add(0x000000C8);
                p.r[5] = p.r[17].wrapping_add(p.r[5]);
                p.r[31] = 0x800F9548;
                p.r[5] = p.r[5].wrapping_add(p.r[12]);
                p.pc = 0x80144BA0;
                return;
            }
            0x800F9548 => {
                p.cycles += 8;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r8(p.r[11].wrapping_add(0x000007D5)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[21];
                p.r[2] = p.r[18].wrapping_add(0x00000280);
                p.pc = if b_taken { 0x800F959C } else { 0x800F9568 };
            }
            0x800F9568 => {
                p.cycles += 13;
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.r[12] = 0u32 | 0x8C;
                p.r[11] = 0u32 | 0xA;
                p.w8(p.r[2].wrapping_add(0x00000005), p.r[12] as u8);
                p.w8(p.r[2].wrapping_add(0x00000006), p.r[11] as u8);
                p.r[2] = p.r[18].wrapping_add(0x00000294);
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000005), p.r[12] as u8);
                p.w8(p.r[2].wrapping_add(0x00000006), p.r[11] as u8);
                p.pc = 0x800F95C0;
            }
            0x800F959C => {
                p.cycles += 9;
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000005), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000006), 0u32 as u8);
                p.r[2] = p.r[18].wrapping_add(0x00000294);
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000005), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000006), 0u32 as u8);
                p.pc = 0x800F95C0;
            }
            0x800F95C0 => {
                p.cycles += 6;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r8(p.r[12].wrapping_add(0x000007CE)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x800F95EC } else { 0x800F95D8 };
            }
            0x800F95D8 => {
                p.cycles += 2;
                let b_taken = p.r[21] != p.r[2];
                p.r[2] = if (p.r[20] as i32) < 10 { 1 } else { 0 };
                p.pc = if b_taken { 0x800F95F0 } else { 0x800F95E0 };
                if b_taken { return; }
            }
            0x800F95E0 => {
                p.cycles += 3;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x800F95EC;
                p.r[5] = 0u32 | 0x3;
                p.pc = 0x800FB684;
                return;
            }
            0x800F95EC => {
                p.cycles += 1;
                p.r[2] = if (p.r[20] as i32) < 10 { 1 } else { 0 };
                p.pc = 0x800F95F0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f95f0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F95F0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F9638 } else { 0x800F95F8 };
            }
            0x800F95F8 => {
                p.cycles += 16;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00002C84);
                p.r[5] = p.r[2].wrapping_add(0xFFFFFFEC);
                p.r[5] = p.r[17].wrapping_add(p.r[5]);
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[7] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[12] = 0x80180000;
                p.r[12] = p.r[12].wrapping_add(0x00002F10);
                p.r[6] = p.r[17].wrapping_add(p.r[12]);
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[3] = 0u32 | 0x74;
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[22] as u16);
                p.r[5] = p.r[5].wrapping_add(p.r[11]);
                p.r[5] = p.r[5].wrapping_add(0x00000014);
                p.pc = 0x800F9680;
            }
            0x800F9638 => {
                p.cycles += 18;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00002C70);
                p.r[5] = p.r[17].wrapping_add(p.r[3]);
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[7] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[12] = 0x80180000;
                p.r[12] = p.r[12].wrapping_add(0x00002F10);
                p.r[6] = p.r[17].wrapping_add(p.r[12]);
                p.r[8] = p.r[16].wrapping_add(p.r[3]);
                p.r[2] = 0u32 | 0x70;
                p.r[3] = p.r[3].wrapping_add(0x00000014);
                p.r[3] = p.r[16].wrapping_add(p.r[3]);
                p.w16(p.r[8].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0u32 | 0x74;
                p.w16(p.r[8].wrapping_add(0x0000000A), p.r[22] as u16);
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[2] as u16);
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[22] as u16);
                p.r[5] = p.r[5].wrapping_add(p.r[11]);
                p.pc = 0x800F9680;
            }
            0x800F9680 => {
                p.cycles += 2;
                p.r[31] = 0x800F9688;
                p.pc = 0x8014E194;
                return;
            }
            0x800F9688 => {
                p.cycles += 7;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0x00002E00);
                p.r[5] = p.r[17].wrapping_add(p.r[5]);
                p.r[31] = 0x800F96A4;
                p.r[5] = p.r[5].wrapping_add(p.r[11]);
                p.pc = 0x80144BA0;
                return;
            }
            0x800F96A4 => {
                p.cycles += 29;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[22] = p.r[22].wrapping_add(0x00000008);
                p.r[16] = p.r[16].wrapping_add(0x00000028);
                p.r[3] = p.r[19] << 4;
                p.r[2] = p.r[3].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[12] = p.r[12].wrapping_add(0x0000000C);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[12]);
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[11] = p.r[11].wrapping_add(0x00000002);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[11]);
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[12] = p.r[12].wrapping_add(0x00000008);
                p.r[11] = p.r[11].wrapping_add(0x00000028);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[12]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[11]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x000029EC)) as i16 as i32) as u32;
                p.r[30] = p.r[30].wrapping_add(0x00000014);
                p.r[21] = p.r[21].wrapping_add(0x00000001);
                p.r[2] = if (p.r[21] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[23] = p.r[23].wrapping_add(0x00000014);
                p.pc = if b_taken { 0x800F9450 } else { 0x800F9718 };
                if b_taken { return; }
            }
            0x800F9718 => {
                p.cycles += 13;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[16] = p.r[19] << 4;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 3;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[17] = 0x80180000;
                p.r[17] = p.r[17].wrapping_add(0x00002E78);
                p.r[18] = p.r[16].wrapping_add(p.r[17]);
                p.r[31] = 0x800F974C;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = 0x80144BA0;
                return;
            }
            0x800F974C => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[31] = 0x800F9758;
                p.r[5] = p.r[18].wrapping_add(0x00000018);
                p.pc = 0x80144BA0;
                return;
            }
            0x800F9758 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[17] = p.r[17].wrapping_add(0x00000030);
                p.r[5] = p.r[16].wrapping_add(p.r[17]);
                p.pc = 0x800F99AC;
                return;
            }
            0x800F9768 => {
                p.cycles += 14;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r8(p.r[12].wrapping_add(0x000007D5)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[21] = ((p.r[2] as i32) >> 24) as u32;
                p.r[22] = p.r[21] << 1;
                p.r[2] = p.r[22].wrapping_add(p.r[12]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x000007D6)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[20] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[17] = p.r[21] << 2;
                p.pc = if b_taken { 0x800F99B8 } else { 0x800F97A0 };
                if b_taken { return; }
            }
            0x800F97A0 => {
                p.cycles += 22;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[18] = 0x80180000;
                p.r[18] = p.r[18].wrapping_add(0x00002B30);
                p.r[17] = p.r[17].wrapping_add(p.r[21]);
                p.r[3] = p.r[17] << 2;
                p.r[16] = p.r[19] << 4;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 3;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[5] = p.r[16].wrapping_add(p.r[18]);
                p.r[5] = p.r[5].wrapping_add(p.r[3]);
                p.r[3] = p.r[3].wrapping_add(p.r[16]);
                p.r[3] = p.r[3].wrapping_add(p.r[18]);
                p.r[2] = 0u32 | 0x7B;
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0u32 | 0xBF;
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[31] = 0x800F97F8;
                p.r[17] = p.r[17] << 3;
                p.pc = 0x80144BA0;
                return;
            }
            0x800F97F8 => {
                p.cycles += 7;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[2] = p.r[18].wrapping_add(0x000000C8);
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[5] = p.r[22].wrapping_add(p.r[21]);
                p.r[5] = p.r[5] << 2;
                p.r[31] = 0x800F9814;
                p.r[5] = p.r[2].wrapping_add(p.r[5]);
                p.pc = 0x80144BA0;
                return;
            }
            0x800F9814 => {
                p.cycles += 19;
                p.r[2] = p.r[18].wrapping_add(0x00000140);
                p.r[17] = p.r[17].wrapping_add(p.r[16]);
                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.r[4] = 0u32 | 0x8C;
                p.r[3] = 0u32 | 0xA;
                p.r[18] = p.r[18].wrapping_add(0x00000154);
                p.r[17] = p.r[17].wrapping_add(p.r[18]);
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000005), p.r[4] as u8);
                p.w8(p.r[2].wrapping_add(0x00000006), p.r[3] as u8);
                p.w8(p.r[17].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000005), p.r[4] as u8);
                p.w8(p.r[17].wrapping_add(0x00000006), p.r[3] as u8);
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r8(p.r[11].wrapping_add(0x000007CE)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x800F9880 } else { 0x800F9860 };
            }
            0x800F9860 => {
                p.cycles += 2;
                let b_taken = p.r[21] != p.r[2];
                p.r[2] = if (p.r[20] as i32) < 10 { 1 } else { 0 };
                p.pc = if b_taken { 0x800F9884 } else { 0x800F9868 };
            }
            0x800F9868 => {
                p.cycles += 3;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x800F9874;
                p.r[5] = 0u32 | 0x3;
                p.pc = 0x800FB588;
                return;
            }
            0x800F9874 => {
                p.cycles += 3;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x800F9880;
                p.r[5] = 0u32 | 0x3;
                p.pc = 0x800FB684;
                return;
            }
            0x800F9880 => {
                p.cycles += 1;
                p.r[2] = if (p.r[20] as i32) < 10 { 1 } else { 0 };
                p.pc = 0x800F9884;
            }
            0x800F9884 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[21] << 2;
                p.pc = if b_taken { 0x800F98F8 } else { 0x800F988C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f988c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F988C => {
                p.cycles += 27;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[8] = 0x80180000;
                p.r[8] = p.r[8].wrapping_add(0x00002C84);
                p.r[3] = p.r[3].wrapping_add(p.r[21]);
                p.r[3] = p.r[3] << 3;
                p.r[2] = p.r[19] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[5] = p.r[8].wrapping_add(0xFFFFFFEC);
                p.r[5] = p.r[2].wrapping_add(p.r[5]);
                p.r[5] = p.r[5].wrapping_add(p.r[3]);
                p.r[5] = p.r[5].wrapping_add(0x00000014);
                p.r[6] = p.r[8].wrapping_add(0x0000028C);
                p.r[6] = p.r[2].wrapping_add(p.r[6]);
                p.r[7] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3].wrapping_add(p.r[8]);
                p.r[2] = 0u32 | 0x74;
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0u32 | 0xBE;
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[2] as u16);
                p.pc = 0x800F9968;
            }
            0x800F98F8 => {
                p.cycles += 28;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[9] = 0x80180000;
                p.r[9] = p.r[9].wrapping_add(0x00002C70);
                p.r[3] = p.r[3].wrapping_add(p.r[21]);
                p.r[3] = p.r[3] << 3;
                p.r[2] = p.r[19] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[5] = p.r[2].wrapping_add(p.r[9]);
                p.r[5] = p.r[5].wrapping_add(p.r[3]);
                p.r[6] = p.r[9].wrapping_add(0x000002A0);
                p.r[6] = p.r[2].wrapping_add(p.r[6]);
                p.r[7] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[8] = p.r[3].wrapping_add(p.r[9]);
                p.r[2] = 0u32 | 0x70;
                p.r[10] = 0u32 | 0xBE;
                p.r[9] = p.r[9].wrapping_add(0x00000014);
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.w16(p.r[8].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0u32 | 0x74;
                p.w16(p.r[8].wrapping_add(0x0000000A), p.r[10] as u16);
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[2] as u16);
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[10] as u16);
                p.pc = 0x800F9968;
            }
            0x800F9968 => {
                p.cycles += 2;
                p.r[31] = 0x800F9970;
                p.pc = 0x8014E194;
                return;
            }
            0x800F9970 => {
                p.cycles += 15;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[19] << 4;
                p.r[5] = p.r[5].wrapping_sub(p.r[19]);
                p.r[5] = p.r[5] << 3;
                p.r[5] = p.r[5].wrapping_sub(p.r[19]);
                p.r[5] = p.r[5] << 2;
                p.r[5] = p.r[5].wrapping_sub(p.r[19]);
                p.r[5] = p.r[5] << 2;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00002E00);
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[2] = p.r[21] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[21]);
                p.r[2] = p.r[2] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.pc = 0x800F99AC;
            }
            0x800F99AC => {
                p.cycles += 2;
                p.r[31] = 0x800F99B4;
                p.pc = 0x80144BA0;
                return;
            }
            0x800F99B4 => {
                p.cycles += 1;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.pc = 0x800F99B8;
            }
            0x800F99B8 => {
                p.cycles += 13;
                                p.r[4] = p.r32(p.r[12].wrapping_add(0x000001F0));
                p.r[3] = p.r16(p.r[12].wrapping_add(0x00000186)) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800F99F0 } else { 0x800F99EC };
            }
            0x800F99EC => {
                p.cycles += 1;
                p.on_break(0x800F99EC);
                return;
            }
            0x800F99F0 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800F9A08 } else { 0x800F99FC };
            }
            0x800F99FC => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800F9A08 } else { 0x800F9A04 };
            }
            0x800F9A04 => {
                p.cycles += 1;
                p.on_break(0x800F9A04);
                return;
            }
            0x800F9A08 => {
                p.cycles += 3;
                p.r[20] = p.lo;
                p.r[31] = 0x800F9A14;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.pc = 0x800FBDD4;
                return;
            }
            0x800F9A14 => {
                p.cycles += 15;
                p.r[4] = 0x51EB0000;
                p.r[4] = p.r[4] | 0x851F;
                p.r[3] = p.r[20] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[20]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[20]);
                p.r[3] = p.r[3] << 1;
                p.op_mult(p.r[3], p.r[4]);
                p.r[8] = p.r[2].wrapping_add(0u32);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[11] = p.hi;
                p.r[2] = ((p.r[11] as i32) >> 5) as u32;
                p.r[20] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[2] = if (p.r[20] as i32) < 71 { 1 } else { 0 };
                p.pc = if b_taken { 0x800F9A60 } else { 0x800F9A50 };
            }
            0x800F9A50 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32 | 0x46;
                p.pc = if b_taken { 0x800F9A64 } else { 0x800F9A58 };
            }
            0x800F9A58 => {
                p.cycles += 2;
                p.r[3] = p.r[20].wrapping_add(0u32);
                p.pc = 0x800F9A64;
            }
            0x800F9A60 => {
                p.cycles += 1;
                p.r[3] = 0u32 | 0x1;
                p.pc = 0x800F9A64;
            }
            0x800F9A64 => {
                p.cycles += 3;
                p.r[20] = p.r[3].wrapping_add(0u32);
                let b_taken = p.r[20] == 0u32;
                p.r[2] = p.r[19] << 4;
                p.pc = if b_taken { 0x800F9B14 } else { 0x800F9A70 };
                if b_taken { return; }
            }
            0x800F9A70 => {
                p.cycles += 38;
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x00002914);
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[16] = p.r[2].wrapping_add(p.r[16]);
                p.r[5] = 0u32 | 0x53;
                p.r[3] = 0u32 | 0x14;
                p.r[4] = 0u32 | 0x99;
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[5] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[3] as u16);
                p.w16(p.r[16].wrapping_add(0x00000010), p.r[4] as u16);
                p.w16(p.r[16].wrapping_add(0x00000012), p.r[3] as u16);
                p.r[3] = 0u32 | 0x1E;
                p.w16(p.r[16].wrapping_add(0x00000018), p.r[5] as u16);
                p.w16(p.r[16].wrapping_add(0x0000001A), p.r[3] as u16);
                p.w16(p.r[16].wrapping_add(0x00000020), p.r[4] as u16);
                p.w16(p.r[16].wrapping_add(0x00000022), p.r[3] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0x0000291C)) as u32;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[6] = p.r16(p.r[1].wrapping_add(0x0000292C)) as u32;
                p.r[4] = p.r[8].wrapping_add(0u32);
                p.r[3] = p.r[3].wrapping_add(p.r[20]);
                p.r[6] = p.r[6].wrapping_add(p.r[20]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00002924), p.r[3] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00002934), p.r[6] as u16);
                p.r[31] = 0x800F9B08;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800FBD04;
                return;
            }
            0x800F9B08 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[31] = 0x800F9B14;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80144BA0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f9b14(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F9B14 => {
                p.cycles += 25;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[17] = 0x80180000;
                p.r[17] = p.r[17].wrapping_add(0x00002938);
                p.r[2] = p.r[19] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[16] = p.r[2] << 2;
                p.r[5] = p.r[16].wrapping_add(p.r[17]);
                p.r[6] = 0u32 | 0x52;
                p.r[2] = 0u32 | 0x13;
                p.r[3] = 0u32 | 0x9A;
                p.w16(p.r[5].wrapping_add(0x00000008), p.r[6] as u16);
                p.w16(p.r[5].wrapping_add(0x0000000A), p.r[2] as u16);
                p.w16(p.r[5].wrapping_add(0x0000000C), p.r[3] as u16);
                p.w16(p.r[5].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1F;
                p.w16(p.r[5].wrapping_add(0x00000010), p.r[6] as u16);
                p.w16(p.r[5].wrapping_add(0x00000012), p.r[2] as u16);
                p.w16(p.r[5].wrapping_add(0x00000014), p.r[3] as u16);
                p.w16(p.r[5].wrapping_add(0x00000016), p.r[2] as u16);
                p.r[31] = 0x800F9B78;
                p.pc = 0x80144BA0;
                return;
            }
            0x800F9B78 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[17].wrapping_add(0x00000018);
                p.r[31] = 0x800F9B88;
                p.r[5] = p.r[16].wrapping_add(p.r[5]);
                p.pc = 0x80144BA0;
                return;
            }
            0x800F9B88 => {
                p.cycles += 9;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[17].wrapping_add(0x00000670);
                p.r[5] = p.r[16].wrapping_add(p.r[5]);
                p.r[2] = 0u32 | 0xB;
                p.w16(p.r[5].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0u32 | 0xCD;
                p.w16(p.r[5].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[31] = 0x800F9BAC;
                p.pc = 0x80144BA0;
                return;
            }
            0x800F9BAC => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[17].wrapping_add(0x00000684);
                p.r[31] = 0x800F9BBC;
                p.r[5] = p.r[16].wrapping_add(p.r[5]);
                p.pc = 0x80144BA0;
                return;
            }
            0x800F9BBC => {
                p.cycles += 17;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[3] = p.r16(p.r[12].wrapping_add(0x000007FA)) as u32;
                p.r[4] = 0x66660000;
                p.r[4] = p.r[4] | 0x6667;
                p.r[3] = p.r[3] << 16;
                p.r[2] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[11] = p.hi;
                p.r[2] = ((p.r[11] as i32) >> 2) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 16;
                p.r[20] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[20] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F9C34 } else { 0x800F9C00 };
            }
            0x800F9C00 => {
                p.cycles += 13;
                p.r[5] = p.r[17].wrapping_add(p.r[16]);
                p.r[5] = p.r[5].wrapping_add(0x000006A4);
                p.r[6] = p.r[17].wrapping_add(0x000005D8);
                p.r[6] = p.r[16].wrapping_add(p.r[6]);
                p.r[7] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[2] = p.r[17].wrapping_add(0x000006A4);
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[3] = 0u32 | 0x26;
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[3] as u16);
                p.r[3] = 0u32 | 0xCC;
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[3] as u16);
                p.pc = 0x800F9C6C;
            }
            0x800F9C34 => {
                p.cycles += 14;
                p.r[5] = p.r[17].wrapping_add(0x00000690);
                p.r[5] = p.r[16].wrapping_add(p.r[5]);
                p.r[7] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[6] = p.r[17].wrapping_add(0x000005D8);
                p.r[6] = p.r[16].wrapping_add(p.r[6]);
                p.r[2] = 0u32 | 0x22;
                p.r[8] = 0u32 | 0xCC;
                p.w16(p.r[5].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = p.r[17].wrapping_add(0x000006A4);
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[3] = 0u32 | 0x26;
                p.w16(p.r[5].wrapping_add(0x0000000A), p.r[8] as u16);
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[8] as u16);
                p.pc = 0x800F9C6C;
            }
            0x800F9C6C => {
                p.cycles += 2;
                p.r[31] = 0x800F9C74;
                p.pc = 0x8014E194;
                return;
            }
            0x800F9C74 => {
                p.cycles += 12;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[19] << 4;
                p.r[5] = p.r[5].wrapping_sub(p.r[19]);
                p.r[5] = p.r[5] << 3;
                p.r[5] = p.r[5].wrapping_sub(p.r[19]);
                p.r[5] = p.r[5] << 2;
                p.r[5] = p.r[5].wrapping_sub(p.r[19]);
                p.r[5] = p.r[5] << 2;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00002FF0);
                p.r[31] = 0x800F9CA4;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.pc = 0x80144BA0;
                return;
            }
            0x800F9CA4 => {
                p.cycles += 2;
                let b_taken = p.r[19] != 0u32;
                p.r[2] = 0u32 | 0x9D;
                p.pc = if b_taken { 0x800F9D08 } else { 0x800F9CAC };
            }
            0x800F9CAC => {
                p.cycles += 23;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0x00003EE8);
                p.r[3] = 0u32 | 0xA3;
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00003EF0), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00003EF2), 0u32 as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00003EF4), p.r[3] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00003EF6), 0u32 as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00003EF8), p.r[2] as u16);
                p.r[2] = 0u32 | 0xF0;
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00003EFA), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00003EFC), p.r[3] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00003EFE), p.r[2] as u16);
                p.r[31] = 0x800F9D08;
                p.pc = 0x80144BA0;
                return;
            }
            0x800F9D08 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[31] = 0x800F9D14;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.pc = 0x80141A30;
                return;
            }
            0x800F9D14 => {
                p.cycles += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000074));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000070));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000006C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[29] = p.r[29].wrapping_add(0x00000078);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800F9D48 => {
                p.cycles += 21;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF88);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[19]);
                p.r[19] = p.r[4].wrapping_add(0u32);
                p.r[4] = p.r[5] << 4;
                p.r[2] = p.r[19] << 3;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x000028D0);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000074), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[16]);
                p.w32(p.r[28].wrapping_add(0x00000538), p.r[4]);
                p.r[31] = 0x800F9D9C;
                p.r[5] = 0u32 | 0x2;
                p.pc = 0x80141938;
                return;
            }
            0x800F9D9C => {
                p.cycles += 2;
                p.r[31] = 0x800F9DA4;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x800F9DA4 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[3] = p.r8(p.r[1].wrapping_add(0x00000A6C)) as u32;
                                let b_taken = p.r[3] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.pc = if b_taken { 0x800F9DC8 } else { 0x800F9DBC };
            }
            0x800F9DBC => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[31] = 0x800F9DC8;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x800FBE68;
                return;
            }
            0x800F9DC8 => {
                p.cycles += 2;
                p.r[31] = 0x800F9DD0;
                p.pc = 0x8011EDAC;
                return;
            }
            0x800F9DD0 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x2;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800F9E50 } else { 0x800F9DDC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f9ddc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F9DDC => {
                p.cycles += 2;
                let b_taken = p.r[19] != 0u32;
                p.pc = if b_taken { 0x800F9E44 } else { 0x800F9DE4 };
            }
            0x800F9DE4 => {
                p.cycles += 2;
                p.r[31] = 0x800F9DEC;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80129B20;
                return;
            }
            0x800F9DEC => {
                p.cycles += 9;
                p.r[4] = 0u32 | 0x2;
                p.r[5] = 0u32 | 0x24;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000000F0));
                p.r[6] = 0u32 | 0x96;
                p.r[7] = 0u32 | 0x24;
                p.r[2] = p.r[2].wrapping_add(0x0000002F);
                p.w8(p.r[3].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[31] = 0x800F9E10;
                p.pc = 0x80114284;
                return;
            }
            0x800F9E10 => {
                p.cycles += 13;
                p.r[4] = 0u32 | 0x2;
                p.r[5] = 0u32 | 0xB;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000000F0));
                p.r[8] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[6] = 0u32 | 0x6B;
                p.r[7] = 0x80180000;
                p.r[7] = p.r[7].wrapping_add(0x00002234);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00002240);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.r[31] = 0x800F9E44;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[8]);
                p.pc = 0x801139D8;
                return;
            }
            0x800F9E44 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[31] = 0x800F9E50;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x800FD0D0;
                return;
            }
            0x800F9E50 => {
                p.cycles += 14;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[3] = p.r16(p.r[11].wrapping_add(0x000007F8)) as u32;
                p.r[4] = 0x66660000;
                p.r[4] = p.r[4] | 0x6667;
                p.r[3] = p.r[3] << 16;
                p.r[2] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[12] = p.hi;
                p.r[2] = ((p.r[12] as i32) >> 2) as u32;
                p.r[20] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800F9E88;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.pc = 0x800FBDD4;
                return;
            }
            0x800F9E88 => {
                p.cycles += 15;
                p.r[4] = 0x51EB0000;
                p.r[4] = p.r[4] | 0x851F;
                p.r[3] = p.r[20] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[20]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[20]);
                p.r[3] = p.r[3] << 1;
                p.op_mult(p.r[3], p.r[4]);
                p.r[8] = p.r[2].wrapping_add(0u32);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[11] = p.hi;
                p.r[2] = ((p.r[11] as i32) >> 5) as u32;
                p.r[20] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[2] = if (p.r[20] as i32) < 47 { 1 } else { 0 };
                p.pc = if b_taken { 0x800F9ED4 } else { 0x800F9EC4 };
            }
            0x800F9EC4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32 | 0x2E;
                p.pc = if b_taken { 0x800F9ED8 } else { 0x800F9ECC };
            }
            0x800F9ECC => {
                p.cycles += 2;
                p.r[3] = p.r[20].wrapping_add(0u32);
                p.pc = 0x800F9ED8;
            }
            0x800F9ED4 => {
                p.cycles += 1;
                p.r[3] = 0u32 | 0x1;
                p.pc = 0x800F9ED8;
            }
            0x800F9ED8 => {
                p.cycles += 3;
                p.r[20] = p.r[3].wrapping_add(0u32);
                let b_taken = p.r[20] == 0u32;
                p.pc = if b_taken { 0x800FA0A0 } else { 0x800F9EE4 };
                if b_taken { return; }
            }
            0x800F9EE4 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000A70)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[19] << 4;
                p.pc = if b_taken { 0x800F9F7C } else { 0x800F9EFC };
            }
            0x800F9EFC => {
                p.cycles += 32;
                p.r[6] = 0x80180000;
                p.r[6] = p.r[6].wrapping_add(0x000029A4);
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[2].wrapping_add(p.r[6]);
                p.r[7] = 0u32 | 0x10F;
                p.r[4] = 0u32 | 0x23;
                p.r[5] = 0u32 | 0x13D;
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[7] as u16);
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[4] as u16);
                p.w16(p.r[3].wrapping_add(0x00000010), p.r[5] as u16);
                p.w16(p.r[3].wrapping_add(0x00000012), p.r[4] as u16);
                p.r[4] = 0u32 | 0x28;
                p.r[6] = p.r[6].wrapping_add(0x00000024);
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.w16(p.r[3].wrapping_add(0x00000018), p.r[7] as u16);
                p.w16(p.r[3].wrapping_add(0x0000001A), p.r[4] as u16);
                p.w16(p.r[3].wrapping_add(0x00000020), p.r[5] as u16);
                p.r[5] = 0u32 | 0x10E;
                p.w16(p.r[3].wrapping_add(0x00000022), p.r[4] as u16);
                p.r[3] = 0u32 | 0x22;
                p.r[4] = 0u32 | 0x13E;
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000C), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000E), p.r[3] as u16);
                p.r[3] = 0u32 | 0x29;
                p.pc = 0x800F9FF8;
            }
            0x800F9F7C => {
                p.cycles += 31;
                p.r[6] = 0x80180000;
                p.r[6] = p.r[6].wrapping_add(0x000029A4);
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[2].wrapping_add(p.r[6]);
                p.r[7] = 0u32 | 0x10F;
                p.r[4] = 0u32 | 0x3F;
                p.r[5] = 0u32 | 0x13D;
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[7] as u16);
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[4] as u16);
                p.w16(p.r[3].wrapping_add(0x00000010), p.r[5] as u16);
                p.w16(p.r[3].wrapping_add(0x00000012), p.r[4] as u16);
                p.r[4] = 0u32 | 0x44;
                p.r[6] = p.r[6].wrapping_add(0x00000024);
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.w16(p.r[3].wrapping_add(0x00000018), p.r[7] as u16);
                p.w16(p.r[3].wrapping_add(0x0000001A), p.r[4] as u16);
                p.w16(p.r[3].wrapping_add(0x00000020), p.r[5] as u16);
                p.r[5] = 0u32 | 0x10E;
                p.w16(p.r[3].wrapping_add(0x00000022), p.r[4] as u16);
                p.r[3] = 0u32 | 0x3E;
                p.r[4] = 0u32 | 0x13E;
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000C), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000E), p.r[3] as u16);
                p.r[3] = 0u32 | 0x45;
                p.pc = 0x800F9FF8;
            }
            0x800F9FF8 => {
                p.cycles += 31;
                p.w16(p.r[2].wrapping_add(0x00000010), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x00000012), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x00000014), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x00000016), p.r[3] as u16);
                p.r[4] = p.r[8].wrapping_add(0u32);
                p.r[16] = p.r[19] << 4;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 3;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x000029AC)) as u32;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0x000029BC)) as u32;
                p.r[17] = 0x80180000;
                p.r[17] = p.r[17].wrapping_add(0x000029A4);
                p.r[18] = p.r[16].wrapping_add(p.r[17]);
                p.r[2] = p.r[2].wrapping_add(p.r[20]);
                p.r[3] = p.r[3].wrapping_add(p.r[20]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x000029B4), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x000029C4), p.r[3] as u16);
                p.r[31] = 0x800FA074;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800FBD04;
                return;
            }
            0x800FA074 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[31] = 0x800FA080;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = 0x80144BA0;
                return;
            }
            0x800FA080 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[17].wrapping_add(0x00000024);
                p.r[31] = 0x800FA090;
                p.r[5] = p.r[16].wrapping_add(p.r[5]);
                p.pc = 0x80144BA0;
                return;
            }
            0x800FA090 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[17] = p.r[17].wrapping_add(0x0000003C);
                p.r[31] = 0x800FA0A0;
                p.r[5] = p.r[16].wrapping_add(p.r[17]);
                p.pc = 0x80144BA0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fa0a0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FA0A0 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000A70)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[19] << 4;
                p.pc = if b_taken { 0x800FA42C } else { 0x800FA0B8 };
                if b_taken { return; }
            }
            0x800FA0B8 => {
                p.cycles += 12;
                p.r[2] = p.r[3].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[5] = p.r[2] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x000029EC)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[21] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800FA3DC } else { 0x800FA0E8 };
                if b_taken { return; }
            }
            0x800FA0E8 => {
                p.cycles += 11;
                p.r[18] = 0x80180000;
                p.r[18] = p.r[18].wrapping_add(0x000029F0);
                p.r[22] = 0u32 | 0x2F;
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.r[16] = p.r[17].wrapping_add(0u32);
                p.r[30] = p.r[16].wrapping_add(0u32);
                p.r[23] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000030), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000038), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000040), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000048), 0u32);
                p.pc = 0x800FA114;
            }
            0x800FA114 => {
                p.cycles += 10;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r[12].wrapping_add(p.r[11]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x000007D6)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[20] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[20] as i32) <= 0;
                p.pc = if b_taken { 0x800FA368 } else { 0x800FA13C };
                if b_taken { return; }
            }
            0x800FA13C => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[11].wrapping_add(0x000007D5)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[21];
                p.r[2] = p.r[30].wrapping_add(p.r[18]);
                p.pc = if b_taken { 0x800FA190 } else { 0x800FA154 };
            }
            0x800FA154 => {
                p.cycles += 15;
                p.r[2] = p.r[3].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[23].wrapping_add(p.r[2]);
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.r[12] = 0u32 | 0x8C;
                p.r[11] = 0u32 | 0xA;
                p.w8(p.r[2].wrapping_add(0x00000005), p.r[12] as u8);
                p.w8(p.r[2].wrapping_add(0x00000006), p.r[11] as u8);
                p.pc = 0x800FA19C;
            }
            0x800FA190 => {
                p.cycles += 3;
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000005), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000006), 0u32 as u8);
                p.pc = 0x800FA19C;
            }
            0x800FA19C => {
                p.cycles += 6;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r8(p.r[12].wrapping_add(0x000007CE)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x800FA1C8 } else { 0x800FA1B4 };
            }
            0x800FA1B4 => {
                p.cycles += 2;
                let b_taken = p.r[21] != p.r[2];
                p.r[3] = p.r[30].wrapping_add(p.r[18]);
                p.pc = if b_taken { 0x800FA1CC } else { 0x800FA1BC };
            }
            0x800FA1BC => {
                p.cycles += 3;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x800FA1C8;
                p.r[5] = 0u32 | 0x3;
                p.pc = 0x800FB588;
                return;
            }
            0x800FA1C8 => {
                p.cycles += 1;
                p.r[3] = p.r[30].wrapping_add(p.r[18]);
                p.pc = 0x800FA1CC;
            }
            0x800FA1CC => {
                p.cycles += 10;
                p.r[2] = 0u32 | 0x120;
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[17].wrapping_add(p.r[18]);
                p.r[5] = p.r[5].wrapping_add(p.r[23]);
                p.r[2] = p.r[11].wrapping_add(0x00000030);
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[31] = 0x800FA1F4;
                p.pc = 0x80144BA0;
                return;
            }
            0x800FA1F4 => {
                p.cycles += 6;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[18].wrapping_add(0x000000C8);
                p.r[5] = p.r[17].wrapping_add(p.r[5]);
                p.r[31] = 0x800FA20C;
                p.r[5] = p.r[5].wrapping_add(p.r[12]);
                p.pc = 0x80144BA0;
                return;
            }
            0x800FA20C => {
                p.cycles += 8;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r8(p.r[11].wrapping_add(0x000007D5)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[21];
                p.r[2] = p.r[18].wrapping_add(0x00000280);
                p.pc = if b_taken { 0x800FA260 } else { 0x800FA22C };
            }
            0x800FA22C => {
                p.cycles += 13;
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.r[12] = 0u32 | 0x8C;
                p.r[11] = 0u32 | 0xA;
                p.w8(p.r[2].wrapping_add(0x00000005), p.r[12] as u8);
                p.w8(p.r[2].wrapping_add(0x00000006), p.r[11] as u8);
                p.r[2] = p.r[18].wrapping_add(0x00000294);
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000005), p.r[12] as u8);
                p.w8(p.r[2].wrapping_add(0x00000006), p.r[11] as u8);
                p.pc = 0x800FA284;
            }
            0x800FA260 => {
                p.cycles += 9;
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000005), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000006), 0u32 as u8);
                p.r[2] = p.r[18].wrapping_add(0x00000294);
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000005), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000006), 0u32 as u8);
                p.pc = 0x800FA284;
            }
            0x800FA284 => {
                p.cycles += 6;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r8(p.r[12].wrapping_add(0x000007CE)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x800FA2B0 } else { 0x800FA29C };
            }
            0x800FA29C => {
                p.cycles += 2;
                let b_taken = p.r[21] != p.r[2];
                p.r[2] = if (p.r[20] as i32) < 10 { 1 } else { 0 };
                p.pc = if b_taken { 0x800FA2B4 } else { 0x800FA2A4 };
                if b_taken { return; }
            }
            0x800FA2A4 => {
                p.cycles += 3;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x800FA2B0;
                p.r[5] = 0u32 | 0x3;
                p.pc = 0x800FB684;
                return;
            }
            0x800FA2B0 => {
                p.cycles += 1;
                p.r[2] = if (p.r[20] as i32) < 10 { 1 } else { 0 };
                p.pc = 0x800FA2B4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fa2b4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FA2B4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.pc = if b_taken { 0x800FA2FC } else { 0x800FA2BC };
            }
            0x800FA2BC => {
                p.cycles += 16;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00002C84);
                p.r[5] = p.r[2].wrapping_add(0xFFFFFFEC);
                p.r[5] = p.r[17].wrapping_add(p.r[5]);
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[7] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[12] = 0x80180000;
                p.r[12] = p.r[12].wrapping_add(0x00002F10);
                p.r[6] = p.r[17].wrapping_add(p.r[12]);
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[3] = 0u32 | 0x114;
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[22] as u16);
                p.r[5] = p.r[5].wrapping_add(p.r[11]);
                p.r[5] = p.r[5].wrapping_add(0x00000014);
                p.pc = 0x800FA344;
            }
            0x800FA2FC => {
                p.cycles += 18;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00002C70);
                p.r[5] = p.r[17].wrapping_add(p.r[3]);
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[7] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[12] = 0x80180000;
                p.r[12] = p.r[12].wrapping_add(0x00002F10);
                p.r[6] = p.r[17].wrapping_add(p.r[12]);
                p.r[8] = p.r[16].wrapping_add(p.r[3]);
                p.r[2] = 0u32 | 0x110;
                p.r[3] = p.r[3].wrapping_add(0x00000014);
                p.r[3] = p.r[16].wrapping_add(p.r[3]);
                p.w16(p.r[8].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0u32 | 0x114;
                p.w16(p.r[8].wrapping_add(0x0000000A), p.r[22] as u16);
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[2] as u16);
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[22] as u16);
                p.r[5] = p.r[5].wrapping_add(p.r[11]);
                p.pc = 0x800FA344;
            }
            0x800FA344 => {
                p.cycles += 2;
                p.r[31] = 0x800FA34C;
                p.pc = 0x8014E194;
                return;
            }
            0x800FA34C => {
                p.cycles += 7;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0x00002E00);
                p.r[5] = p.r[17].wrapping_add(p.r[5]);
                p.r[31] = 0x800FA368;
                p.r[5] = p.r[5].wrapping_add(p.r[11]);
                p.pc = 0x80144BA0;
                return;
            }
            0x800FA368 => {
                p.cycles += 29;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[22] = p.r[22].wrapping_add(0x00000008);
                p.r[16] = p.r[16].wrapping_add(0x00000028);
                p.r[3] = p.r[19] << 4;
                p.r[2] = p.r[3].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[12] = p.r[12].wrapping_add(0x0000000C);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[12]);
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[11] = p.r[11].wrapping_add(0x00000002);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[11]);
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[12] = p.r[12].wrapping_add(0x00000008);
                p.r[11] = p.r[11].wrapping_add(0x00000028);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[12]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[11]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x000029EC)) as i16 as i32) as u32;
                p.r[30] = p.r[30].wrapping_add(0x00000014);
                p.r[21] = p.r[21].wrapping_add(0x00000001);
                p.r[2] = if (p.r[21] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[23] = p.r[23].wrapping_add(0x00000014);
                p.pc = if b_taken { 0x800FA114 } else { 0x800FA3DC };
                if b_taken { return; }
            }
            0x800FA3DC => {
                p.cycles += 13;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[16] = p.r[19] << 4;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 3;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[17] = 0x80180000;
                p.r[17] = p.r[17].wrapping_add(0x00002E78);
                p.r[18] = p.r[16].wrapping_add(p.r[17]);
                p.r[31] = 0x800FA410;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = 0x80144BA0;
                return;
            }
            0x800FA410 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[31] = 0x800FA41C;
                p.r[5] = p.r[18].wrapping_add(0x00000018);
                p.pc = 0x80144BA0;
                return;
            }
            0x800FA41C => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[17] = p.r[17].wrapping_add(0x00000030);
                p.r[5] = p.r[16].wrapping_add(p.r[17]);
                p.pc = 0x800FA670;
                return;
            }
            0x800FA42C => {
                p.cycles += 14;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r8(p.r[12].wrapping_add(0x000007D5)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[21] = ((p.r[2] as i32) >> 24) as u32;
                p.r[22] = p.r[21] << 1;
                p.r[2] = p.r[22].wrapping_add(p.r[12]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x000007D6)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[20] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[17] = p.r[21] << 2;
                p.pc = if b_taken { 0x800FA67C } else { 0x800FA464 };
                if b_taken { return; }
            }
            0x800FA464 => {
                p.cycles += 22;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[18] = 0x80180000;
                p.r[18] = p.r[18].wrapping_add(0x00002B30);
                p.r[17] = p.r[17].wrapping_add(p.r[21]);
                p.r[3] = p.r[17] << 2;
                p.r[16] = p.r[19] << 4;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 3;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[5] = p.r[16].wrapping_add(p.r[18]);
                p.r[5] = p.r[5].wrapping_add(p.r[3]);
                p.r[3] = p.r[3].wrapping_add(p.r[16]);
                p.r[3] = p.r[3].wrapping_add(p.r[18]);
                p.r[2] = 0u32 | 0x11B;
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0u32 | 0x4C;
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[31] = 0x800FA4BC;
                p.r[17] = p.r[17] << 3;
                p.pc = 0x80144BA0;
                return;
            }
            0x800FA4BC => {
                p.cycles += 7;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[2] = p.r[18].wrapping_add(0x000000C8);
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[5] = p.r[22].wrapping_add(p.r[21]);
                p.r[5] = p.r[5] << 2;
                p.r[31] = 0x800FA4D8;
                p.r[5] = p.r[2].wrapping_add(p.r[5]);
                p.pc = 0x80144BA0;
                return;
            }
            0x800FA4D8 => {
                p.cycles += 19;
                p.r[2] = p.r[18].wrapping_add(0x00000140);
                p.r[17] = p.r[17].wrapping_add(p.r[16]);
                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.r[4] = 0u32 | 0x8C;
                p.r[3] = 0u32 | 0xA;
                p.r[18] = p.r[18].wrapping_add(0x00000154);
                p.r[17] = p.r[17].wrapping_add(p.r[18]);
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000005), p.r[4] as u8);
                p.w8(p.r[2].wrapping_add(0x00000006), p.r[3] as u8);
                p.w8(p.r[17].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000005), p.r[4] as u8);
                p.w8(p.r[17].wrapping_add(0x00000006), p.r[3] as u8);
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r8(p.r[11].wrapping_add(0x000007CE)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x800FA544 } else { 0x800FA524 };
            }
            0x800FA524 => {
                p.cycles += 2;
                let b_taken = p.r[21] != p.r[2];
                p.r[2] = if (p.r[20] as i32) < 10 { 1 } else { 0 };
                p.pc = if b_taken { 0x800FA548 } else { 0x800FA52C };
            }
            0x800FA52C => {
                p.cycles += 3;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x800FA538;
                p.r[5] = 0u32 | 0x3;
                p.pc = 0x800FB588;
                return;
            }
            0x800FA538 => {
                p.cycles += 3;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x800FA544;
                p.r[5] = 0u32 | 0x3;
                p.pc = 0x800FB684;
                return;
            }
            0x800FA544 => {
                p.cycles += 1;
                p.r[2] = if (p.r[20] as i32) < 10 { 1 } else { 0 };
                p.pc = 0x800FA548;
            }
            0x800FA548 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[21] << 2;
                p.pc = if b_taken { 0x800FA5BC } else { 0x800FA550 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fa550(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FA550 => {
                p.cycles += 27;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[8] = 0x80180000;
                p.r[8] = p.r[8].wrapping_add(0x00002C84);
                p.r[3] = p.r[3].wrapping_add(p.r[21]);
                p.r[3] = p.r[3] << 3;
                p.r[2] = p.r[19] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[5] = p.r[8].wrapping_add(0xFFFFFFEC);
                p.r[5] = p.r[2].wrapping_add(p.r[5]);
                p.r[5] = p.r[5].wrapping_add(p.r[3]);
                p.r[5] = p.r[5].wrapping_add(0x00000014);
                p.r[6] = p.r[8].wrapping_add(0x0000028C);
                p.r[6] = p.r[2].wrapping_add(p.r[6]);
                p.r[7] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3].wrapping_add(p.r[8]);
                p.r[2] = 0u32 | 0x114;
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0u32 | 0x4B;
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[2] as u16);
                p.pc = 0x800FA62C;
            }
            0x800FA5BC => {
                p.cycles += 28;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[9] = 0x80180000;
                p.r[9] = p.r[9].wrapping_add(0x00002C70);
                p.r[3] = p.r[3].wrapping_add(p.r[21]);
                p.r[3] = p.r[3] << 3;
                p.r[2] = p.r[19] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[5] = p.r[2].wrapping_add(p.r[9]);
                p.r[5] = p.r[5].wrapping_add(p.r[3]);
                p.r[6] = p.r[9].wrapping_add(0x000002A0);
                p.r[6] = p.r[2].wrapping_add(p.r[6]);
                p.r[7] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[8] = p.r[3].wrapping_add(p.r[9]);
                p.r[2] = 0u32 | 0x110;
                p.r[10] = 0u32 | 0x4B;
                p.r[9] = p.r[9].wrapping_add(0x00000014);
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.w16(p.r[8].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0u32 | 0x114;
                p.w16(p.r[8].wrapping_add(0x0000000A), p.r[10] as u16);
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[2] as u16);
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[10] as u16);
                p.pc = 0x800FA62C;
            }
            0x800FA62C => {
                p.cycles += 2;
                p.r[31] = 0x800FA634;
                p.pc = 0x8014E194;
                return;
            }
            0x800FA634 => {
                p.cycles += 15;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[19] << 4;
                p.r[5] = p.r[5].wrapping_sub(p.r[19]);
                p.r[5] = p.r[5] << 3;
                p.r[5] = p.r[5].wrapping_sub(p.r[19]);
                p.r[5] = p.r[5] << 2;
                p.r[5] = p.r[5].wrapping_sub(p.r[19]);
                p.r[5] = p.r[5] << 2;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00002E00);
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[2] = p.r[21] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[21]);
                p.r[2] = p.r[2] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.pc = 0x800FA670;
            }
            0x800FA670 => {
                p.cycles += 2;
                p.r[31] = 0x800FA678;
                p.pc = 0x80144BA0;
                return;
            }
            0x800FA678 => {
                p.cycles += 1;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.pc = 0x800FA67C;
            }
            0x800FA67C => {
                p.cycles += 13;
                                p.r[4] = p.r32(p.r[12].wrapping_add(0x000001F0));
                p.r[3] = p.r16(p.r[12].wrapping_add(0x00000186)) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800FA6B4 } else { 0x800FA6B0 };
            }
            0x800FA6B0 => {
                p.cycles += 1;
                p.on_break(0x800FA6B0);
                return;
            }
            0x800FA6B4 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800FA6CC } else { 0x800FA6C0 };
            }
            0x800FA6C0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800FA6CC } else { 0x800FA6C8 };
            }
            0x800FA6C8 => {
                p.cycles += 1;
                p.on_break(0x800FA6C8);
                return;
            }
            0x800FA6CC => {
                p.cycles += 3;
                p.r[20] = p.lo;
                p.r[31] = 0x800FA6D8;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.pc = 0x800FBDD4;
                return;
            }
            0x800FA6D8 => {
                p.cycles += 15;
                p.r[4] = 0x51EB0000;
                p.r[4] = p.r[4] | 0x851F;
                p.r[3] = p.r[20] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[20]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[20]);
                p.r[3] = p.r[3] << 1;
                p.op_mult(p.r[3], p.r[4]);
                p.r[8] = p.r[2].wrapping_add(0u32);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[11] = p.hi;
                p.r[2] = ((p.r[11] as i32) >> 5) as u32;
                p.r[20] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[2] = if (p.r[20] as i32) < 71 { 1 } else { 0 };
                p.pc = if b_taken { 0x800FA724 } else { 0x800FA714 };
            }
            0x800FA714 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32 | 0x46;
                p.pc = if b_taken { 0x800FA728 } else { 0x800FA71C };
            }
            0x800FA71C => {
                p.cycles += 2;
                p.r[3] = p.r[20].wrapping_add(0u32);
                p.pc = 0x800FA728;
            }
            0x800FA724 => {
                p.cycles += 1;
                p.r[3] = 0u32 | 0x1;
                p.pc = 0x800FA728;
            }
            0x800FA728 => {
                p.cycles += 3;
                p.r[20] = p.r[3].wrapping_add(0u32);
                let b_taken = p.r[20] == 0u32;
                p.r[2] = p.r[19] << 4;
                p.pc = if b_taken { 0x800FA7D8 } else { 0x800FA734 };
                if b_taken { return; }
            }
            0x800FA734 => {
                p.cycles += 38;
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x00002914);
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[16] = p.r[2].wrapping_add(p.r[16]);
                p.r[5] = 0u32 | 0xEF;
                p.r[3] = 0u32 | 0x12;
                p.r[4] = 0u32 | 0x135;
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[5] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[3] as u16);
                p.w16(p.r[16].wrapping_add(0x00000010), p.r[4] as u16);
                p.w16(p.r[16].wrapping_add(0x00000012), p.r[3] as u16);
                p.r[3] = 0u32 | 0x1C;
                p.w16(p.r[16].wrapping_add(0x00000018), p.r[5] as u16);
                p.w16(p.r[16].wrapping_add(0x0000001A), p.r[3] as u16);
                p.w16(p.r[16].wrapping_add(0x00000020), p.r[4] as u16);
                p.w16(p.r[16].wrapping_add(0x00000022), p.r[3] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0x0000291C)) as u32;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[6] = p.r16(p.r[1].wrapping_add(0x0000292C)) as u32;
                p.r[4] = p.r[8].wrapping_add(0u32);
                p.r[3] = p.r[3].wrapping_add(p.r[20]);
                p.r[6] = p.r[6].wrapping_add(p.r[20]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00002924), p.r[3] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00002934), p.r[6] as u16);
                p.r[31] = 0x800FA7CC;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800FBD04;
                return;
            }
            0x800FA7CC => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[31] = 0x800FA7D8;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80144BA0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fa7d8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FA7D8 => {
                p.cycles += 25;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[17] = 0x80180000;
                p.r[17] = p.r[17].wrapping_add(0x00002938);
                p.r[2] = p.r[19] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[16] = p.r[2] << 2;
                p.r[5] = p.r[16].wrapping_add(p.r[17]);
                p.r[6] = 0u32 | 0xEE;
                p.r[2] = 0u32 | 0x11;
                p.r[3] = 0u32 | 0x136;
                p.w16(p.r[5].wrapping_add(0x00000008), p.r[6] as u16);
                p.w16(p.r[5].wrapping_add(0x0000000A), p.r[2] as u16);
                p.w16(p.r[5].wrapping_add(0x0000000C), p.r[3] as u16);
                p.w16(p.r[5].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1D;
                p.w16(p.r[5].wrapping_add(0x00000010), p.r[6] as u16);
                p.w16(p.r[5].wrapping_add(0x00000012), p.r[2] as u16);
                p.w16(p.r[5].wrapping_add(0x00000014), p.r[3] as u16);
                p.w16(p.r[5].wrapping_add(0x00000016), p.r[2] as u16);
                p.r[31] = 0x800FA83C;
                p.pc = 0x80144BA0;
                return;
            }
            0x800FA83C => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[17].wrapping_add(0x00000018);
                p.r[31] = 0x800FA84C;
                p.r[5] = p.r[16].wrapping_add(p.r[5]);
                p.pc = 0x80144BA0;
                return;
            }
            0x800FA84C => {
                p.cycles += 9;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[17].wrapping_add(0x00000670);
                p.r[5] = p.r[16].wrapping_add(p.r[5]);
                p.r[2] = 0u32 | 0xB;
                p.w16(p.r[5].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0u32 | 0x5A;
                p.w16(p.r[5].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[31] = 0x800FA870;
                p.pc = 0x80144BA0;
                return;
            }
            0x800FA870 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[17].wrapping_add(0x00000684);
                p.r[31] = 0x800FA880;
                p.r[5] = p.r[16].wrapping_add(p.r[5]);
                p.pc = 0x80144BA0;
                return;
            }
            0x800FA880 => {
                p.cycles += 17;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[3] = p.r16(p.r[12].wrapping_add(0x000007FA)) as u32;
                p.r[4] = 0x66660000;
                p.r[4] = p.r[4] | 0x6667;
                p.r[3] = p.r[3] << 16;
                p.r[2] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[11] = p.hi;
                p.r[2] = ((p.r[11] as i32) >> 2) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 16;
                p.r[20] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[20] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.pc = if b_taken { 0x800FA8F8 } else { 0x800FA8C4 };
            }
            0x800FA8C4 => {
                p.cycles += 13;
                p.r[5] = p.r[17].wrapping_add(p.r[16]);
                p.r[5] = p.r[5].wrapping_add(0x000006A4);
                p.r[6] = p.r[17].wrapping_add(0x000005D8);
                p.r[6] = p.r[16].wrapping_add(p.r[6]);
                p.r[7] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[2] = p.r[17].wrapping_add(0x000006A4);
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[3] = 0u32 | 0x26;
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[3] as u16);
                p.r[3] = 0u32 | 0x59;
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[3] as u16);
                p.pc = 0x800FA930;
            }
            0x800FA8F8 => {
                p.cycles += 14;
                p.r[5] = p.r[17].wrapping_add(0x00000690);
                p.r[5] = p.r[16].wrapping_add(p.r[5]);
                p.r[7] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[6] = p.r[17].wrapping_add(0x000005D8);
                p.r[6] = p.r[16].wrapping_add(p.r[6]);
                p.r[2] = 0u32 | 0x22;
                p.r[8] = 0u32 | 0x59;
                p.w16(p.r[5].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = p.r[17].wrapping_add(0x000006A4);
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[3] = 0u32 | 0x26;
                p.w16(p.r[5].wrapping_add(0x0000000A), p.r[8] as u16);
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[8] as u16);
                p.pc = 0x800FA930;
            }
            0x800FA930 => {
                p.cycles += 2;
                p.r[31] = 0x800FA938;
                p.pc = 0x8014E194;
                return;
            }
            0x800FA938 => {
                p.cycles += 12;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = p.r[19] << 4;
                p.r[5] = p.r[5].wrapping_sub(p.r[19]);
                p.r[5] = p.r[5] << 3;
                p.r[5] = p.r[5].wrapping_sub(p.r[19]);
                p.r[5] = p.r[5] << 2;
                p.r[5] = p.r[5].wrapping_sub(p.r[19]);
                p.r[5] = p.r[5] << 2;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00002FF0);
                p.r[31] = 0x800FA968;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.pc = 0x80144BA0;
                return;
            }
            0x800FA968 => {
                p.cycles += 2;
                let b_taken = p.r[19] != 0u32;
                p.r[2] = 0u32 | 0x75;
                p.pc = if b_taken { 0x800FA9CC } else { 0x800FA970 };
            }
            0x800FA970 => {
                p.cycles += 23;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0x00003EE8);
                p.r[3] = 0u32 | 0x140;
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00003EF0), 0u32 as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00003EF2), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00003EF4), p.r[3] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00003EF6), p.r[2] as u16);
                p.r[2] = 0u32 | 0x7B;
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00003EF8), 0u32 as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00003EFA), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00003EFC), p.r[3] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00003EFE), p.r[2] as u16);
                p.r[31] = 0x800FA9CC;
                p.pc = 0x80144BA0;
                return;
            }
            0x800FA9CC => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000538));
                p.r[31] = 0x800FA9D8;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.pc = 0x80141A30;
                return;
            }
            0x800FA9D8 => {
                p.cycles += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000074));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000070));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000006C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[29] = p.r[29].wrapping_add(0x00000078);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FAA0C => {
                p.cycles += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF38);
                p.r[8] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x000000C4), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x000000C0), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x000000BC), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x000000B8), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x000000B4), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x000000B0), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x000000AC), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x000000A8), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x000000A4), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x000000A0), p.r[16]);
                p.w16(p.r[29].wrapping_add(0x00000070), p.r[8] as u16);
                let b_taken = p.r[4] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[4]);
                p.pc = if b_taken { 0x800FB07C } else { 0x800FAA48 };
                if b_taken { return; }
            }
            0x800FAA48 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x1;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800FB07C } else { 0x800FAA5C };
                if b_taken { return; }
            }
            0x800FAA5C => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000014)) as u32;
                                p.r[2] = if p.r[2] < 0x00000005 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800FB07C } else { 0x800FAA70 };
                if b_taken { return; }
            }
            0x800FAA70 => {
                p.cycles += 2;
                p.r[31] = 0x800FAA78;
                p.pc = 0x800D1C18;
                return;
            }
            0x800FAA78 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = 0u32 | 0x2;
                p.pc = if b_taken { 0x800FB054 } else { 0x800FAA80 };
                if b_taken { return; }
            }
            0x800FAA80 => {
                p.cycles += 2;
                p.w16(p.r[29].wrapping_add(0x00000070), p.r[8] as u16);
                p.pc = 0x800FB054;
                return;
            }
            0x800FAA88 => {
                p.cycles += 6;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000068));
                                p.r[4] = p.r32(p.r[8].wrapping_add(0x00000018));
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[31] = 0x800FAAA0;
                p.r[6] = 0u32 | 0xA;
                p.pc = 0x8014E130;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800faaa0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FAAA0 => {
                p.cycles += 17;
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000070)) as u32;
                                p.r[22] = p.r[8] << 16;
                p.r[4] = ((p.r[22] as i32) >> 16) as u32;
                p.r[3] = p.r[4] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000029EC), p.r[2] as u16);
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[21] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800FABD4 } else { 0x800FAAE4 };
            }
            0x800FAAE4 => {
                p.cycles += 2;
                p.r[20] = 0u32.wrapping_add(0u32);
                p.r[19] = 0u32.wrapping_add(0u32);
                p.pc = 0x800FAAEC;
            }
            0x800FAAEC => {
                p.cycles += 39;
                p.r[2] = ((p.r[22] as i32) >> 16) as u32;
                p.r[16] = p.r[2] << 4;
                p.r[16] = p.r[16].wrapping_sub(p.r[2]);
                p.r[16] = p.r[16] << 3;
                p.r[16] = p.r[16].wrapping_sub(p.r[2]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_sub(p.r[2]);
                p.r[16] = p.r[16] << 2;
                p.r[8] = 0x80180000;
                p.r[8] = p.r[8].wrapping_add(0x000029F0);
                p.r[2] = p.r[16].wrapping_add(p.r[8]);
                p.r[17] = p.r[2].wrapping_add(p.r[19]);
                p.r[3] = p.r[21] << 3;
                p.r[2] = p.r[29].wrapping_add(0x00000018);
                p.r[18] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = 0u32 | 0x4;
                p.w8(p.r[17].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x64;
                p.w8(p.r[17].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000006)) as u32;
                                p.w16(p.r[17].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000000)) as u32;
                                p.w8(p.r[17].wrapping_add(0x0000000C), p.r[2] as u8);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[17].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[17].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000003)) as u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[17].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[31] = 0x800FAB88;
                p.r[19] = p.r[19].wrapping_add(0x00000014);
                p.pc = 0x80144C7C;
                return;
            }
            0x800FAB88 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800FAB94;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80144C54;
                return;
            }
            0x800FAB94 => {
                p.cycles += 9;
                p.r[8] = 0x80180000;
                p.r[8] = p.r[8].wrapping_add(0x00002AB8);
                p.r[4] = p.r[16].wrapping_add(p.r[8]);
                p.r[7] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r[4].wrapping_add(p.r[20]);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x800FABB8;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x8014215C;
                return;
            }
            0x800FABB8 => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x000029EC)) as i16 as i32) as u32;
                p.r[21] = p.r[21].wrapping_add(0x00000001);
                p.r[2] = if (p.r[21] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[20] = p.r[20].wrapping_add(0x0000000C);
                p.pc = if b_taken { 0x800FAAEC } else { 0x800FABD4 };
                if p.cycles >= p.next_event { return; }
            }
            0x800FABD4 => {
                p.cycles += 6;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000068));
                                p.r[4] = p.r32(p.r[8].wrapping_add(0x0000001C));
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[31] = 0x800FABEC;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x8014E130;
                return;
            }
            0x800FABEC => {
                p.cycles += 47;
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000070)) as u32;
                                p.r[2] = p.r[8] << 16;
                p.r[18] = ((p.r[2] as i32) >> 16) as u32;
                p.r[19] = p.r[18] << 4;
                p.r[16] = p.r[19].wrapping_sub(p.r[18]);
                p.r[16] = p.r[16] << 3;
                p.r[16] = p.r[16].wrapping_sub(p.r[18]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_sub(p.r[18]);
                p.r[16] = p.r[16] << 2;
                p.r[8] = 0x80180000;
                p.r[8] = p.r[8].wrapping_add(0x00002FA8);
                p.r[17] = p.r[16].wrapping_add(p.r[8]);
                p.r[2] = 0u32 | 0x4;
                p.w8(p.r[17].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x64;
                p.w8(p.r[17].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x0000001E)) as u32;
                                p.w16(p.r[17].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                                p.w8(p.r[17].wrapping_add(0x0000000C), p.r[2] as u8);
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000019)) as u32;
                                p.w8(p.r[17].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = p.r8(p.r[29].wrapping_add(0x0000001A)) as u32;
                                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[17].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[2] = p.r8(p.r[29].wrapping_add(0x0000001B)) as u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[3] = 0u32 | 0x24;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[17].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = 0u32 | 0xDD;
                p.w16(p.r[17].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0u32 | 0xC8;
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x96;
                p.w8(p.r[17].wrapping_add(0x00000004), p.r[3] as u8);
                p.w8(p.r[17].wrapping_add(0x00000005), p.r[2] as u8);
                p.w8(p.r[17].wrapping_add(0x00000006), p.r[3] as u8);
                p.r[31] = 0x800FACA8;
                p.r[21] = 0u32.wrapping_add(0u32);
                p.pc = 0x80144C7C;
                return;
            }
            0x800FACA8 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800FACB4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80144C54;
                return;
            }
            0x800FACB4 => {
                p.cycles += 9;
                p.r[8] = 0x80180000;
                p.r[8] = p.r[8].wrapping_add(0x00002FA8);
                p.r[17] = p.r[8].wrapping_add(0x00000014);
                p.r[7] = p.r16(p.r[29].wrapping_add(0x0000001C)) as u32;
                p.r[4] = p.r[16].wrapping_add(p.r[17]);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x800FACD8;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x8014215C;
                return;
            }
            0x800FACD8 => {
                p.cycles += 8;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000068));
                                p.r[4] = p.r32(p.r[8].wrapping_add(0x00000024));
                p.r[6] = 0u32 | 0xA;
                p.r[8] = 0x80180000;
                p.r[8] = p.r[8].wrapping_add(0x00002F10);
                p.r[31] = 0x800FACF8;
                p.r[5] = p.r[16].wrapping_add(p.r[8]);
                p.pc = 0x8014E130;
                return;
            }
            0x800FACF8 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x000029EC)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800FAE4C } else { 0x800FAD10 };
                if b_taken { return; }
            }
            0x800FAD10 => {
                p.cycles += 4;
                p.r[20] = p.r[18].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000080), p.r[19]);
                p.r[30] = 0u32.wrapping_add(0u32);
                p.r[23] = 0u32.wrapping_add(0u32);
                p.pc = 0x800FAD20;
            }
            0x800FAD20 => {
                p.cycles += 15;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000080));
                p.r[22] = 0u32.wrapping_add(0u32);
                p.r[19] = p.r[23].wrapping_add(0u32);
                p.r[18] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000078), p.r[23]);
                p.r[2] = p.r[8].wrapping_sub(p.r[20]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[20]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[20]);
                p.r[17] = p.r[2] << 2;
                p.r[8] = 0x80180000;
                p.r[8] = p.r[8].wrapping_add(0x00002C70);
                p.r[2] = p.r[17].wrapping_add(p.r[8]);
                p.r[16] = p.r[2].wrapping_add(p.r[23]);
                p.pc = 0x800FAD5C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

