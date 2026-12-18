// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800DE524 {
        if v_pc >= 0x800DDA1C && v_pc <= 0x800DDB0C { f_800dda1c(p); return; }
        if v_pc >= 0x800DDB30 && v_pc <= 0x800DDC7C { f_800ddb30(p); return; }
        if v_pc >= 0x800DDC84 && v_pc <= 0x800DDE20 { f_800ddc84(p); return; }
        if v_pc >= 0x800DDE28 && v_pc <= 0x800DDF2C { f_800dde28(p); return; }
        if v_pc >= 0x800DDF3C && v_pc <= 0x800DE08C { f_800ddf3c(p); return; }
        if v_pc >= 0x800DE09C && v_pc <= 0x800DE1E0 { f_800de09c(p); return; }
        if v_pc >= 0x800DE1F0 && v_pc <= 0x800DE340 { f_800de1f0(p); return; }
        if v_pc >= 0x800DE350 && v_pc <= 0x800DE514 { f_800de350(p); return; }
    } else {
        if v_pc >= 0x800DE524 && v_pc <= 0x800DE654 { f_800de524(p); return; }
        if v_pc >= 0x800DE668 && v_pc <= 0x800DE7A0 { f_800de668(p); return; }
        if v_pc >= 0x800DE7AC && v_pc <= 0x800DE8D4 { f_800de7ac(p); return; }
        if v_pc >= 0x800DE8E0 && v_pc <= 0x800DE9E8 { f_800de8e0(p); return; }
        if v_pc >= 0x800DE9FC && v_pc <= 0x800DEB20 { f_800de9fc(p); return; }
        if v_pc >= 0x800DEB30 && v_pc <= 0x800DEC4C { f_800deb30(p); return; }
        if v_pc >= 0x800DEC60 && v_pc <= 0x800DEE44 { f_800dec60(p); return; }
        if v_pc >= 0x800DEE48 && v_pc <= 0x800DEF00 { f_800dee48(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800dda1c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DDA1C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[16] = 0u32 | 0x1E;
                p.pc = if b_taken { 0x800DDA28 } else { 0x800DDA24 };
            }
            0x800DDA24 => {
                p.cycles += 1;
                p.r[16] = 0u32 | 0x3C;
                p.pc = 0x800DDA28;
            }
            0x800DDA28 => {
                p.cycles += 2;
                p.r[31] = 0x800DDA30;
                p.pc = 0x80138888;
                return;
            }
            0x800DDA30 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DDA40 } else { 0x800DDA3C };
            }
            0x800DDA3C => {
                p.cycles += 1;
                p.r[16] = p.r[16] << 1;
                p.pc = 0x800DDA40;
            }
            0x800DDA40 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000022)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DDA60 } else { 0x800DDA5C };
            }
            0x800DDA5C => {
                p.cycles += 1;
                p.w8(p.r[17].wrapping_add(0x0000001A), 0u32 as u8);
                p.pc = 0x800DDA60;
            }
            0x800DDA60 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000001A)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DDAAC } else { 0x800DDA70 };
            }
            0x800DDA70 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[30].wrapping_add(0x00000044));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DDA84 } else { 0x800DDA80 };
            }
            0x800DDA80 => {
                p.cycles += 1;
                p.w16(p.r[2].wrapping_add(0x0000000C), 0u32 as u16);
                p.pc = 0x800DDA84;
            }
            0x800DDA84 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[16] = p.r[18].wrapping_add(0x00000020);
                p.pc = if b_taken { 0x800DDAAC } else { 0x800DDA94 };
            }
            0x800DDA94 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800DDAA0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111AB0;
                return;
            }
            0x800DDAA0 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800DDAAC;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80112594;
                return;
            }
            0x800DDAAC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DDAE4 } else { 0x800DDABC };
            }
            0x800DDABC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000001A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DDAE4 } else { 0x800DDACC };
            }
            0x800DDACC => {
                p.cycles += 5;
                p.w8(p.r[17].wrapping_add(0x0000001A), 0u32 as u8);
                p.r[2] = p.r32(p.r[30].wrapping_add(0x00000044));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DDAE4 } else { 0x800DDAE0 };
            }
            0x800DDAE0 => {
                p.cycles += 1;
                p.w16(p.r[2].wrapping_add(0x0000000C), 0u32 as u16);
                p.pc = 0x800DDAE4;
            }
            0x800DDAE4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000003)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x7F;
                p.pc = if b_taken { 0x800DDE64 } else { 0x800DDAF4 };
                if b_taken { return; }
            }
            0x800DDAF4 => {
                p.cycles += 6;
                p.w8(p.r[20].wrapping_add(0x00000012), p.r[2] as u8);
                p.r[2] = p.r16(p.r[30].wrapping_add(0x00000032)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800DDD90 } else { 0x800DDB0C };
                if b_taken { return; }
            }
            0x800DDB0C => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x000000B8));
                p.r[3] = 0x55550000;
                p.r[3] = p.r[3] | 0x5556;
                p.r[2] = p.r[2] << 2;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[31] = 0x800DDB30;
                p.r[22] = p.r[8].wrapping_sub(p.r[2]);
                p.pc = 0x8015531C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ddb30(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DDB30 => {
                p.cycles += 3;
                p.r[3] = p.r[22].wrapping_add(0u32);
                let b_taken = (p.r[22] as i32) >= 0;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x800DDB40 } else { 0x800DDB3C };
            }
            0x800DDB3C => {
                p.cycles += 1;
                p.r[3] = p.r[22].wrapping_add(0x0000001F);
                p.pc = 0x800DDB40;
            }
            0x800DDB40 => {
                p.cycles += 15;
                p.r[2] = ((p.r[3] as i32) >> 5) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[4] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DDB80 } else { 0x800DDB7C };
            }
            0x800DDB7C => {
                p.cycles += 1;
                p.on_break(0x800DDB7C);
                return;
            }
            0x800DDB80 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800DDB98 } else { 0x800DDB8C };
            }
            0x800DDB8C => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x800DDB98 } else { 0x800DDB94 };
            }
            0x800DDB94 => {
                p.cycles += 1;
                p.on_break(0x800DDB94);
                return;
            }
            0x800DDB98 => {
                p.cycles += 5;
                p.r[3] = p.lo;
                                p.r[3] = if (p.r[3] as i32) < 140 { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800DDBF8 } else { 0x800DDBAC };
            }
            0x800DDBAC => {
                p.cycles += 2;
                p.r[31] = 0x800DDBB4;
                p.pc = 0x8015531C;
                return;
            }
            0x800DDBB4 => {
                p.cycles += 17;
                p.r[4] = 0x51EB0000;
                p.r[4] = p.r[4] | 0x851F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = p.r[3] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.op_mult(p.r[2], p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[22] = p.r[3] << 5;
                p.pc = 0x800DDBF8;
            }
            0x800DDBF8 => {
                p.cycles += 2;
                p.r[31] = 0x800DDC00;
                p.pc = 0x8015531C;
                return;
            }
            0x800DDC00 => {
                p.cycles += 3;
                p.r[3] = p.r[22].wrapping_add(0u32);
                let b_taken = (p.r[22] as i32) >= 0;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x800DDC10 } else { 0x800DDC0C };
            }
            0x800DDC0C => {
                p.cycles += 1;
                p.r[3] = p.r[22].wrapping_add(0x0000001F);
                p.pc = 0x800DDC10;
            }
            0x800DDC10 => {
                p.cycles += 15;
                p.r[2] = ((p.r[3] as i32) >> 5) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[4] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DDC50 } else { 0x800DDC4C };
            }
            0x800DDC4C => {
                p.cycles += 1;
                p.on_break(0x800DDC4C);
                return;
            }
            0x800DDC50 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800DDC68 } else { 0x800DDC5C };
            }
            0x800DDC5C => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x800DDC68 } else { 0x800DDC64 };
            }
            0x800DDC64 => {
                p.cycles += 1;
                p.on_break(0x800DDC64);
                return;
            }
            0x800DDC68 => {
                p.cycles += 5;
                p.r[3] = p.lo;
                                p.r[3] = if (p.r[3] as i32) < 181 { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800DDCC8 } else { 0x800DDC7C };
                if b_taken { return; }
            }
            0x800DDC7C => {
                p.cycles += 2;
                p.r[31] = 0x800DDC84;
                p.pc = 0x8015531C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ddc84(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DDC84 => {
                p.cycles += 17;
                p.r[4] = 0x51EB0000;
                p.r[4] = p.r[4] | 0x851F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.op_mult(p.r[2], p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[22] = p.r[3] << 5;
                p.pc = 0x800DDCC8;
            }
            0x800DDCC8 => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x000000B4));
                p.r[3] = p.r16(p.r[30].wrapping_add(0x00000032)) as u32;
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.w16(p.r[30].wrapping_add(0x00000032), p.r[3] as u16);
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800DDF0C } else { 0x800DDCF0 };
                if b_taken { return; }
            }
            0x800DDCF0 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x00000000)) as u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x63;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[31] = 0x800DDD10;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x800D3244;
                return;
            }
            0x800DDD10 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x0000000E)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DDD34 } else { 0x800DDD20 };
            }
            0x800DDD20 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800DDD58 } else { 0x800DDD34 };
            }
            0x800DDD34 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x0000000E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DDF0C } else { 0x800DDD44 };
                if b_taken { return; }
            }
            0x800DDD44 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                p.pc = if b_taken { 0x800DDF0C } else { 0x800DDD58 };
                if b_taken { return; }
            }
            0x800DDD58 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000022)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DDF0C } else { 0x800DDD68 };
                if b_taken { return; }
            }
            0x800DDD68 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000021)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DDF0C } else { 0x800DDD78 };
                if b_taken { return; }
            }
            0x800DDD78 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800DDF0C } else { 0x800DDD88 };
                if b_taken { return; }
            }
            0x800DDD88 => {
                p.cycles += 2;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800DDE50;
                return;
            }
            0x800DDD90 => {
                p.cycles += 11;
                p.r[22] = p.r32(p.r[19].wrapping_add(0x000000B8));
                p.r[8] = p.r32(p.r[19].wrapping_add(0x000000B4));
                                p.w32(p.r[29].wrapping_add(0x00000028), p.r[8]);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000B8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800DDDC0 } else { 0x800DDDBC };
            }
            0x800DDDBC => {
                p.cycles += 1;
                p.w8(p.r[20].wrapping_add(0x00000012), 0u32 as u8);
                p.pc = 0x800DDDC0;
            }
            0x800DDDC0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DDF0C } else { 0x800DDDD0 };
                if b_taken { return; }
            }
            0x800DDDD0 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DDE08 } else { 0x800DDDE0 };
            }
            0x800DDDE0 => {
                p.cycles += 2;
                p.r[31] = 0x800DDDE8;
                p.pc = 0x800D3884;
                return;
            }
            0x800DDDE8 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DDE08 } else { 0x800DDDF4 };
            }
            0x800DDDF4 => {
                p.cycles += 5;
                p.r[5] = p.r16(p.r[21].wrapping_add(0x00000000)) as u32;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800DDE08;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x800D328C;
                return;
            }
            0x800DDE08 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x1;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = 0u32 | 0x3F;
                p.pc = if b_taken { 0x800DDE4C } else { 0x800DDE20 };
                if b_taken { return; }
            }
            0x800DDE20 => {
                p.cycles += 2;
                p.r[31] = 0x800DDE28;
                p.pc = 0x800D3890;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dde28(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DDE28 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x3F;
                p.pc = if b_taken { 0x800DDE4C } else { 0x800DDE34 };
            }
            0x800DDE34 => {
                p.cycles += 5;
                p.r[5] = p.r16(p.r[21].wrapping_add(0x00000000)) as u32;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800DDE48;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x800D328C;
                return;
            }
            0x800DDE48 => {
                p.cycles += 1;
                p.r[4] = 0u32 | 0x3F;
                p.pc = 0x800DDE4C;
            }
            0x800DDE4C => {
                p.cycles += 1;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800DDE50;
            }
            0x800DDE50 => {
                p.cycles += 3;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x800DDE5C;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x800DDE5C => {
                p.cycles += 2;
                p.pc = 0x800DDF0C;
            }
            0x800DDE64 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000B8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800DDE84 } else { 0x800DDE80 };
            }
            0x800DDE80 => {
                p.cycles += 1;
                p.w8(p.r[20].wrapping_add(0x00000012), 0u32 as u8);
                p.pc = 0x800DDE84;
            }
            0x800DDE84 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DDF0C } else { 0x800DDE94 };
            }
            0x800DDE94 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DDECC } else { 0x800DDEA4 };
            }
            0x800DDEA4 => {
                p.cycles += 2;
                p.r[31] = 0x800DDEAC;
                p.pc = 0x800D3884;
                return;
            }
            0x800DDEAC => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DDECC } else { 0x800DDEB8 };
            }
            0x800DDEB8 => {
                p.cycles += 5;
                p.r[5] = p.r16(p.r[21].wrapping_add(0x00000000)) as u32;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800DDECC;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x800D328C;
                return;
            }
            0x800DDECC => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x1;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800DDF0C } else { 0x800DDEE4 };
            }
            0x800DDEE4 => {
                p.cycles += 2;
                p.r[31] = 0x800DDEEC;
                p.pc = 0x800D3890;
                return;
            }
            0x800DDEEC => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DDF0C } else { 0x800DDEF8 };
            }
            0x800DDEF8 => {
                p.cycles += 5;
                p.r[5] = p.r16(p.r[21].wrapping_add(0x00000000)) as u32;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800DDF0C;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x800D328C;
                return;
            }
            0x800DDF0C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000013)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DE010 } else { 0x800DDF1C };
                if b_taken { return; }
            }
            0x800DDF1C => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DDFDC } else { 0x800DDF2C };
                if b_taken { return; }
            }
            0x800DDF2C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DDFDC } else { 0x800DDF3C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ddf3c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DDF3C => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800DDF98 } else { 0x800DDF50 };
            }
            0x800DDF50 => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[19].wrapping_add(0x000000CC));
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000011)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] >> 31;
                p.pc = if b_taken { 0x800DDF6C } else { 0x800DDF64 };
            }
            0x800DDF64 => {
                p.cycles += 2;
                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[5] = ((p.r[2] as i32) >> 1) as u32;
                p.pc = 0x800DDF6C;
            }
            0x800DDF6C => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                p.w16(p.r[18].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                p.pc = if b_taken { 0x800DDFD8 } else { 0x800DDF90 };
            }
            0x800DDF90 => {
                p.cycles += 2;
                p.pc = 0x800DDFDC;
            }
            0x800DDF98 => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[19].wrapping_add(0x000000CC));
                p.r[2] = p.r8(p.r[20].wrapping_add(0x0000000E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] >> 31;
                p.pc = if b_taken { 0x800DDFB4 } else { 0x800DDFAC };
            }
            0x800DDFAC => {
                p.cycles += 2;
                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[5] = ((p.r[2] as i32) >> 1) as u32;
                p.pc = 0x800DDFB4;
            }
            0x800DDFB4 => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.w16(p.r[18].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800DDFDC } else { 0x800DDFD8 };
            }
            0x800DDFD8 => {
                p.cycles += 1;
                p.w16(p.r[18].wrapping_add(0x0000000A), 0u32 as u16);
                p.pc = 0x800DDFDC;
            }
            0x800DDFDC => {
                p.cycles += 7;
                p.w8(p.r[17].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000008), 0u32 as u8);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800DE004 } else { 0x800DDFF8 };
            }
            0x800DDFF8 => {
                p.cycles += 3;
                p.w8(p.r[17].wrapping_add(0x00000007), p.r[2] as u8);
                p.pc = 0x800DE1B0;
                return;
            }
            0x800DE004 => {
                p.cycles += 3;
                p.w8(p.r[17].wrapping_add(0x00000007), 0u32 as u8);
                p.pc = 0x800DE1B0;
                return;
            }
            0x800DE010 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000012)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800DE1AC } else { 0x800DE020 };
                if b_taken { return; }
            }
            0x800DE020 => {
                p.cycles += 6;
                p.w8(p.r[17].wrapping_add(0x00000004), p.r[3] as u8);
                p.w8(p.r[17].wrapping_add(0x00000008), 0u32 as u8);
                p.r[2] = p.r8(p.r[20].wrapping_add(0x0000000E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DE058 } else { 0x800DE038 };
            }
            0x800DE038 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                p.pc = if b_taken { 0x800DE058 } else { 0x800DE04C };
            }
            0x800DE04C => {
                p.cycles += 3;
                p.w8(p.r[17].wrapping_add(0x00000007), p.r[3] as u8);
                p.pc = 0x800DE05C;
            }
            0x800DE058 => {
                p.cycles += 1;
                p.w8(p.r[17].wrapping_add(0x00000007), 0u32 as u8);
                p.pc = 0x800DE05C;
            }
            0x800DE05C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DE08C } else { 0x800DE06C };
            }
            0x800DE06C => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000C8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800DE0B8 } else { 0x800DE08C };
                if b_taken { return; }
            }
            0x800DE08C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DE1B0 } else { 0x800DE09C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800de09c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DE09C => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[22] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DE1B0 } else { 0x800DE0B8 };
            }
            0x800DE0B8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DE1B0 } else { 0x800DE0C8 };
            }
            0x800DE0C8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000028));
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DE0EC } else { 0x800DE0D8 };
            }
            0x800DE0D8 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                p.pc = if b_taken { 0x800DE110 } else { 0x800DE0EC };
            }
            0x800DE0EC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DE16C } else { 0x800DE0FC };
            }
            0x800DE0FC => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800DE16C } else { 0x800DE110 };
            }
            0x800DE110 => {
                p.cycles += 13;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x000000B0));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.r[2] = p.r[8].wrapping_sub(p.r[2]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.op_mult(p.r[2], p.r[8]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[22]);
                let b_taken = p.r[22] != 0u32;
                p.pc = if b_taken { 0x800DE148 } else { 0x800DE144 };
            }
            0x800DE144 => {
                p.cycles += 1;
                p.on_break(0x800DE144);
                return;
            }
            0x800DE148 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[22] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800DE160 } else { 0x800DE154 };
            }
            0x800DE154 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800DE160 } else { 0x800DE15C };
            }
            0x800DE15C => {
                p.cycles += 1;
                p.on_break(0x800DE15C);
                return;
            }
            0x800DE160 => {
                p.cycles += 3;
                p.r[2] = p.lo;
                                p.r[5] = p.r[5].wrapping_sub(p.r[2]);
                p.pc = 0x800DE16C;
            }
            0x800DE16C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DE194 } else { 0x800DE17C };
            }
            0x800DE17C => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                p.w16(p.r[18].wrapping_add(0x0000000A), p.r[2] as u16);
                p.pc = 0x800DE1B0;
            }
            0x800DE194 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.w16(p.r[18].wrapping_add(0x0000000A), p.r[2] as u16);
                p.pc = 0x800DE1B0;
            }
            0x800DE1AC => {
                p.cycles += 1;
                p.w8(p.r[17].wrapping_add(0x00000004), 0u32 as u8);
                p.pc = 0x800DE1B0;
            }
            0x800DE1B0 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DE2C4 } else { 0x800DE1C0 };
                if b_taken { return; }
            }
            0x800DE1C0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000004)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DE2C4 } else { 0x800DE1D0 };
                if b_taken { return; }
            }
            0x800DE1D0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000008)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DE2C4 } else { 0x800DE1E0 };
                if b_taken { return; }
            }
            0x800DE1E0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DE2C4 } else { 0x800DE1F0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800de1f0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DE1F0 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x000000CC));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000B0));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[2], p.r[8]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[22]);
                let b_taken = p.r[22] != 0u32;
                p.pc = if b_taken { 0x800DE220 } else { 0x800DE21C };
            }
            0x800DE21C => {
                p.cycles += 1;
                p.on_break(0x800DE21C);
                return;
            }
            0x800DE220 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[22] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800DE238 } else { 0x800DE22C };
            }
            0x800DE22C => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800DE238 } else { 0x800DE234 };
            }
            0x800DE234 => {
                p.cycles += 1;
                p.on_break(0x800DE234);
                return;
            }
            0x800DE238 => {
                p.cycles += 8;
                p.r[5] = p.lo;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000B0));
                p.r[2] = p.r[5] >> 31;
                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[5] = ((p.r[2] as i32) >> 1) as u32;
                p.r[3] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800DE25C } else { 0x800DE258 };
            }
            0x800DE258 => {
                p.cycles += 1;
                p.r[5] = p.r32(p.r[19].wrapping_add(0x000000B0));
                p.pc = 0x800DE25C;
            }
            0x800DE25C => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800DE29C } else { 0x800DE270 };
            }
            0x800DE270 => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                p.w16(p.r[18].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                p.pc = if b_taken { 0x800DE2C0 } else { 0x800DE294 };
            }
            0x800DE294 => {
                p.cycles += 2;
                p.pc = 0x800DE2C4;
            }
            0x800DE29C => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.w16(p.r[18].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800DE2C4 } else { 0x800DE2C0 };
            }
            0x800DE2C0 => {
                p.cycles += 1;
                p.w16(p.r[18].wrapping_add(0x0000000A), 0u32 as u16);
                p.pc = 0x800DE2C4;
            }
            0x800DE2C4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x0000000E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DE31C } else { 0x800DE2D4 };
            }
            0x800DE2D4 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800DE320 } else { 0x800DE2E8 };
            }
            0x800DE2E8 => {
                p.cycles += 9;
                p.w8(p.r[17].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000C8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800DE320 } else { 0x800DE30C };
            }
            0x800DE30C => {
                p.cycles += 4;
                p.w8(p.r[17].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000008), 0u32 as u8);
                p.pc = 0x800DE320;
            }
            0x800DE31C => {
                p.cycles += 1;
                p.w8(p.r[17].wrapping_add(0x00000007), 0u32 as u8);
                p.pc = 0x800DE320;
            }
            0x800DE320 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DE358 } else { 0x800DE330 };
                if b_taken { return; }
            }
            0x800DE330 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000012)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DE4B4 } else { 0x800DE340 };
                if b_taken { return; }
            }
            0x800DE340 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DE368 } else { 0x800DE350 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800de350(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DE350 => {
                p.cycles += 2;
                p.pc = 0x800DE4B4;
            }
            0x800DE358 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000012)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DE4B4 } else { 0x800DE368 };
            }
            0x800DE368 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000025)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800DE3C8 } else { 0x800DE378 };
            }
            0x800DE378 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DE3B8 } else { 0x800DE388 };
            }
            0x800DE388 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x000000BC));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = if (p.r[8] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DE3B0 } else { 0x800DE3A0 };
            }
            0x800DE3A0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000014)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3] & 0xFF;
                p.pc = if b_taken { 0x800DE3CC } else { 0x800DE3B0 };
            }
            0x800DE3B0 => {
                p.cycles += 2;
                p.r[3] = 0u32 | 0x1;
                p.pc = 0x800DE3C8;
            }
            0x800DE3B8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000000)) as u32;
                                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800DE3C8;
            }
            0x800DE3C8 => {
                p.cycles += 1;
                p.r[2] = p.r[3] & 0xFF;
                p.pc = 0x800DE3CC;
            }
            0x800DE3CC => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DE4B4 } else { 0x800DE3D4 };
            }
            0x800DE3D4 => {
                p.cycles += 2;
                p.r[31] = 0x800DE3DC;
                p.pc = 0x8015531C;
                return;
            }
            0x800DE3DC => {
                p.cycles += 16;
                p.r[4] = p.r32(p.r[19].wrapping_add(0x000000AC));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[4] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 1;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                p.r[17] = 0x66660000;
                p.r[17] = p.r[17] | 0x6667;
                p.op_mult(p.r[2], p.r[17]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.hi;
                p.r[16] = ((p.r[3] as i32) >> 1) as u32;
                p.r[31] = 0x800DE41C;
                p.r[16] = p.r[16].wrapping_sub(p.r[2]);
                p.pc = 0x8015531C;
                return;
            }
            0x800DE41C => {
                p.cycles += 29;
                p.r[4] = p.r32(p.r[19].wrapping_add(0x000000AC));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[4] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[2] = p.lo;
                                                p.op_mult(p.r[16], p.r[3]);
                p.r[16] = p.lo;
                p.r[3] = 0x60600000;
                p.r[3] = p.r[3] | 0x6061;
                p.op_mult(p.r[16], p.r[3]);
                p.r[3] = p.hi;
                                                p.op_mult(p.r[2], p.r[17]);
                p.r[16] = ((p.r[16] as i32) >> 31) as u32;
                p.r[3] = ((p.r[3] as i32) >> 6) as u32;
                p.r[4] = p.r[3].wrapping_sub(p.r[16]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[5] = p.hi;
                p.r[3] = ((p.r[5] as i32) >> 1) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DE4A0 } else { 0x800DE490 };
            }
            0x800DE490 => {
                p.cycles += 4;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DE4A4 } else { 0x800DE4A0 };
            }
            0x800DE4A0 => {
                p.cycles += 1;
                p.r[4] = p.r[3].wrapping_add(0u32);
                p.pc = 0x800DE4A4;
            }
            0x800DE4A4 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[18].wrapping_add(0x0000000A), p.r[2] as u16);
                p.pc = 0x800DE4B4;
            }
            0x800DE4B4 => {
                p.cycles += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[29] = p.r[29].wrapping_add(0x00000058);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800DE4E8 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[2] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = if b_taken { 0x800DE514 } else { 0x800DE500 };
            }
            0x800DE500 => {
                p.cycles += 5;
                p.r[16] = p.r[4].wrapping_add(0x0000009C);
                p.r[6] = p.r[4].wrapping_add(0x0000014C);
                p.r[3] = p.r[4].wrapping_add(0x000006DC);
                p.r[17] = p.r[4].wrapping_add(0x000005A4);
                p.pc = 0x800DE524;
                return;
            }
            0x800DE514 => {
                p.cycles += 4;
                p.r[16] = p.r[4].wrapping_add(0x0000006C);
                p.r[6] = p.r[4].wrapping_add(0x000004FC);
                p.r[3] = p.r[4].wrapping_add(0x0000071C);
                p.r[17] = p.r[4].wrapping_add(0x000005E4);
                p.pc = 0x800DE524;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800de524(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DE524 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DE5DC } else { 0x800DE534 };
            }
            0x800DE534 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[5] & 0xFF;
                p.pc = if b_taken { 0x800DE55C } else { 0x800DE544 };
            }
            0x800DE544 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DE5DC } else { 0x800DE54C };
            }
            0x800DE54C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000001C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DE5DC } else { 0x800DE55C };
            }
            0x800DE55C => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[3].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000C8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DE578 } else { 0x800DE574 };
            }
            0x800DE574 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800DE578;
            }
            0x800DE578 => {
                p.cycles += 6;
                p.r[4] = p.r[3] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0x000000E4);
                p.pc = if b_taken { 0x800DE5E0 } else { 0x800DE590 };
            }
            0x800DE590 => {
                p.cycles += 4;
                p.r[5] = 0u32 | 0x555;
                p.r[6] = 0u32 | 0x555;
                p.r[31] = 0x800DE5A0;
                p.r[7] = 0u32 | 0x555;
                p.pc = 0x8010BDE8;
                return;
            }
            0x800DE5A0 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800DE5AC;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011244C;
                return;
            }
            0x800DE5AC => {
                p.cycles += 5;
                p.r[4] = p.r[17].wrapping_add(0x0000012C);
                p.r[5] = 0u32 | 0x555;
                p.r[6] = 0u32 | 0x555;
                p.r[31] = 0x800DE5C0;
                p.r[7] = 0u32 | 0x555;
                p.pc = 0x8010BDE8;
                return;
            }
            0x800DE5C0 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800DE5CC;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011244C;
                return;
            }
            0x800DE5CC => {
                p.cycles += 4;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[16].wrapping_add(0x00000018), p.r[2] as u8);
                p.pc = 0x800DE5E0;
            }
            0x800DE5DC => {
                p.cycles += 1;
                p.w8(p.r[16].wrapping_add(0x00000018), 0u32 as u8);
                p.pc = 0x800DE5E0;
            }
            0x800DE5E0 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800DE5F8 => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000001F0));
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[3] as i32) <= 0;
                p.r[19] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = if b_taken { 0x800DE638 } else { 0x800DE628 };
            }
            0x800DE628 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000BB)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x8;
                p.pc = if b_taken { 0x800DE648 } else { 0x800DE638 };
            }
            0x800DE638 => {
                p.cycles += 2;
                p.r[31] = 0x800DE640;
                p.r[4] = p.r[17].wrapping_add(0x000000D0);
                p.pc = 0x800EC938;
                return;
            }
            0x800DE640 => {
                p.cycles += 2;
                p.pc = 0x800DEC18;
                return;
            }
            0x800DE648 => {
                p.cycles += 3;
                p.r[16] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x800DE654;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x800DE654 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x9;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.w8(p.r[17].wrapping_add(0x000000D4), p.r[2] as u8);
                p.r[31] = 0x800DE668;
                p.pc = 0x80150CFC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800de668(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DE668 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x31;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.w8(p.r[17].wrapping_add(0x000000D5), p.r[2] as u8);
                p.r[31] = 0x800DE67C;
                p.pc = 0x80150CFC;
                return;
            }
            0x800DE67C => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x39;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.w8(p.r[17].wrapping_add(0x000000D7), p.r[2] as u8);
                p.r[31] = 0x800DE690;
                p.pc = 0x80150CFC;
                return;
            }
            0x800DE690 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x3A;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.w8(p.r[17].wrapping_add(0x000000D9), p.r[2] as u8);
                p.r[31] = 0x800DE6A4;
                p.pc = 0x80150CFC;
                return;
            }
            0x800DE6A4 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x3B;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.w8(p.r[17].wrapping_add(0x000000DA), p.r[2] as u8);
                p.r[31] = 0x800DE6B8;
                p.pc = 0x80150CFC;
                return;
            }
            0x800DE6B8 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x3C;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.w8(p.r[17].wrapping_add(0x000000DB), p.r[2] as u8);
                p.r[31] = 0x800DE6CC;
                p.pc = 0x80150CFC;
                return;
            }
            0x800DE6CC => {
                p.cycles += 6;
                p.w8(p.r[17].wrapping_add(0x000000E6), p.r[2] as u8);
                p.w8(p.r[17].wrapping_add(0x000000D8), 0u32 as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000D7)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800DE6FC } else { 0x800DE6E4 };
            }
            0x800DE6E4 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x9;
                p.r[31] = 0x800DE6F0;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x800DE6F0 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800DE6FC;
            }
            0x800DE6FC => {
                p.cycles += 5;
                p.w8(p.r[17].wrapping_add(0x000000D7), p.r[3] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000D9)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800DE728 } else { 0x800DE710 };
            }
            0x800DE710 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x9;
                p.r[31] = 0x800DE71C;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x800DE71C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800DE728;
            }
            0x800DE728 => {
                p.cycles += 5;
                p.w8(p.r[17].wrapping_add(0x000000D9), p.r[3] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000DA)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800DE754 } else { 0x800DE73C };
            }
            0x800DE73C => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x9;
                p.r[31] = 0x800DE748;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x800DE748 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800DE754;
            }
            0x800DE754 => {
                p.cycles += 5;
                p.w8(p.r[17].wrapping_add(0x000000DA), p.r[3] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000DB)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800DE780 } else { 0x800DE768 };
            }
            0x800DE768 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x9;
                p.r[31] = 0x800DE774;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x800DE774 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800DE780;
            }
            0x800DE780 => {
                p.cycles += 5;
                p.w8(p.r[17].wrapping_add(0x000000DB), p.r[3] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000E6)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800DE7AC } else { 0x800DE794 };
                if b_taken { return; }
            }
            0x800DE794 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x9;
                p.r[31] = 0x800DE7A0;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x800DE7A0 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800DE7AC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800de7ac(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DE7AC => {
                p.cycles += 5;
                p.w8(p.r[17].wrapping_add(0x000000E6), p.r[3] as u8);
                p.r[18] = 0u32.wrapping_add(0u32);
                p.r[4] = 0u32 | 0x1D;
                p.r[31] = 0x800DE7C0;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x800DE7C0 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x18;
                p.pc = if b_taken { 0x800DE7F0 } else { 0x800DE7CC };
            }
            0x800DE7CC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000A9)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x800DE7F4 } else { 0x800DE7DC };
            }
            0x800DE7DC => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000B9)) as u32;
                                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[18] = p.r[2].wrapping_add(0u32);
                p.r[4] = 0u32 | 0x18;
                p.pc = 0x800DE7F0;
            }
            0x800DE7F0 => {
                p.cycles += 1;
                p.r[16] = p.r[19].wrapping_add(0u32);
                p.pc = 0x800DE7F4;
            }
            0x800DE7F4 => {
                p.cycles += 4;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.w8(p.r[17].wrapping_add(0x000000D3), p.r[18] as u8);
                p.r[31] = 0x800DE804;
                p.pc = 0x80150CFC;
                return;
            }
            0x800DE804 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x1B;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.w8(p.r[17].wrapping_add(0x000000E1), p.r[2] as u8);
                p.r[31] = 0x800DE818;
                p.pc = 0x80150CFC;
                return;
            }
            0x800DE818 => {
                p.cycles += 5;
                p.w8(p.r[17].wrapping_add(0x000000DE), p.r[2] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000DE)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800DE84C } else { 0x800DE82C };
            }
            0x800DE82C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000D4)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DE84C } else { 0x800DE83C };
            }
            0x800DE83C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000D5)) as u32;
                                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800DE84C;
            }
            0x800DE84C => {
                p.cycles += 5;
                p.w8(p.r[17].wrapping_add(0x000000DE), p.r[3] as u8);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[4] = 0u32 | 0x19;
                p.r[31] = 0x800DE860;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x800DE860 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DE8B0 } else { 0x800DE86C };
            }
            0x800DE86C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000E1)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DE88C } else { 0x800DE87C };
            }
            0x800DE87C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000DE)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DE8B0 } else { 0x800DE88C };
            }
            0x800DE88C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000DE)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DE8B4 } else { 0x800DE89C };
            }
            0x800DE89C => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000006E6)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800DE8B4 } else { 0x800DE8B0 };
            }
            0x800DE8B0 => {
                p.cycles += 1;
                p.r[16] = 0u32 | 0x1;
                p.pc = 0x800DE8B4;
            }
            0x800DE8B4 => {
                p.cycles += 5;
                p.w8(p.r[17].wrapping_add(0x000000E3), p.r[16] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000E1)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800DE8F0 } else { 0x800DE8C8 };
                if b_taken { return; }
            }
            0x800DE8C8 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x1A;
                p.r[31] = 0x800DE8D4;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x800DE8D4 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DE8F0 } else { 0x800DE8E0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800de8e0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DE8E0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000DE)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DE8F4 } else { 0x800DE8F0 };
            }
            0x800DE8F0 => {
                p.cycles += 1;
                p.r[16] = 0u32 | 0x1;
                p.pc = 0x800DE8F4;
            }
            0x800DE8F4 => {
                p.cycles += 5;
                p.w8(p.r[17].wrapping_add(0x000000E4), p.r[16] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000E4)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800DE928 } else { 0x800DE908 };
            }
            0x800DE908 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000D4)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DE928 } else { 0x800DE918 };
            }
            0x800DE918 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000D5)) as u32;
                                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800DE928;
            }
            0x800DE928 => {
                p.cycles += 5;
                p.w8(p.r[17].wrapping_add(0x000000E4), p.r[3] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000E4)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800DE97C } else { 0x800DE93C };
            }
            0x800DE93C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000A9)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x16;
                p.pc = if b_taken { 0x800DE980 } else { 0x800DE94C };
            }
            0x800DE94C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000AE)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x800DE984 } else { 0x800DE95C };
            }
            0x800DE95C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000A8)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800DE988 } else { 0x800DE96C };
            }
            0x800DE96C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000B9)) as u32;
                                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800DE97C;
            }
            0x800DE97C => {
                p.cycles += 1;
                p.r[4] = 0u32 | 0x16;
                p.pc = 0x800DE980;
            }
            0x800DE980 => {
                p.cycles += 1;
                p.r[16] = p.r[19].wrapping_add(0u32);
                p.pc = 0x800DE984;
            }
            0x800DE984 => {
                p.cycles += 1;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800DE988;
            }
            0x800DE988 => {
                p.cycles += 3;
                p.w8(p.r[17].wrapping_add(0x000000E2), p.r[3] as u8);
                p.r[31] = 0x800DE994;
                p.pc = 0x80150CFC;
                return;
            }
            0x800DE994 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x17;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.w8(p.r[17].wrapping_add(0x000000E0), p.r[2] as u8);
                p.r[31] = 0x800DE9A8;
                p.pc = 0x80150CFC;
                return;
            }
            0x800DE9A8 => {
                p.cycles += 8;
                p.w8(p.r[17].wrapping_add(0x000000DF), p.r[2] as u8);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000006E6)) as u32;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000200));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DE9CC } else { 0x800DE9C8 };
            }
            0x800DE9C8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800DE9CC;
            }
            0x800DE9CC => {
                p.cycles += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800DE9E8 } else { 0x800DE9D8 };
            }
            0x800DE9D8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000E3)) as u32;
                                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800DE9E8;
            }
            0x800DE9E8 => {
                p.cycles += 5;
                p.w8(p.r[17].wrapping_add(0x000000D6), p.r[4] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000D6)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800DEA28 } else { 0x800DE9FC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800de9fc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DE9FC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000E0)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DEA1C } else { 0x800DEA0C };
            }
            0x800DEA0C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000DF)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x1C;
                p.pc = if b_taken { 0x800DEA2C } else { 0x800DEA1C };
            }
            0x800DEA1C => {
                p.cycles += 3;
                p.w8(p.r[17].wrapping_add(0x000000E3), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x000000E1), 0u32 as u8);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = 0x800DEA28;
            }
            0x800DEA28 => {
                p.cycles += 1;
                p.r[4] = 0u32 | 0x1C;
                p.pc = 0x800DEA2C;
            }
            0x800DEA2C => {
                p.cycles += 3;
                p.r[18] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x800DEA38;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x800DEA38 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DEA54 } else { 0x800DEA44 };
            }
            0x800DEA44 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000E0)) as u32;
                                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800DEA54;
            }
            0x800DEA54 => {
                p.cycles += 5;
                p.w8(p.r[17].wrapping_add(0x000000D0), p.r[16] as u8);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[4] = 0u32 | 0x1C;
                p.r[31] = 0x800DEA68;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x800DEA68 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DEA84 } else { 0x800DEA74 };
            }
            0x800DEA74 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000DF)) as u32;
                                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800DEA84;
            }
            0x800DEA84 => {
                p.cycles += 5;
                p.w8(p.r[17].wrapping_add(0x000000D1), p.r[16] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000D0)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800DEAA8 } else { 0x800DEA98 };
            }
            0x800DEA98 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000D1)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DEAAC } else { 0x800DEAA8 };
            }
            0x800DEAA8 => {
                p.cycles += 1;
                p.r[3] = 0u32 | 0x1;
                p.pc = 0x800DEAAC;
            }
            0x800DEAAC => {
                p.cycles += 5;
                p.w8(p.r[17].wrapping_add(0x000000D2), p.r[3] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000E0)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800DEAD0 } else { 0x800DEAC0 };
            }
            0x800DEAC0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000DF)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DEAD4 } else { 0x800DEAD0 };
            }
            0x800DEAD0 => {
                p.cycles += 1;
                p.r[3] = 0u32 | 0x1;
                p.pc = 0x800DEAD4;
            }
            0x800DEAD4 => {
                p.cycles += 5;
                p.w8(p.r[17].wrapping_add(0x000000A2), p.r[3] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000B5)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x21;
                p.pc = if b_taken { 0x800DEBB0 } else { 0x800DEAE8 };
                if b_taken { return; }
            }
            0x800DEAE8 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000023E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 181 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800DEBA8 } else { 0x800DEB04 };
                if b_taken { return; }
            }
            0x800DEB04 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000023E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 31 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DEB48 } else { 0x800DEB20 };
                if b_taken { return; }
            }
            0x800DEB20 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000A2)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800DEBA8 } else { 0x800DEB30 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800deb30(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DEB30 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000E2)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800DEBA8 } else { 0x800DEB40 };
            }
            0x800DEB40 => {
                p.cycles += 2;
                p.pc = 0x800DEB98;
            }
            0x800DEB48 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000023E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DEB7C } else { 0x800DEB64 };
            }
            0x800DEB64 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000E2)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800DEBA8 } else { 0x800DEB74 };
            }
            0x800DEB74 => {
                p.cycles += 2;
                p.pc = 0x800DEB98;
            }
            0x800DEB7C => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000023E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x21;
                p.pc = if b_taken { 0x800DEBB0 } else { 0x800DEB98 };
            }
            0x800DEB98 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000B8)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800DEBAC } else { 0x800DEBA8 };
            }
            0x800DEBA8 => {
                p.cycles += 1;
                p.w8(p.r[17].wrapping_add(0x000000B5), p.r[2] as u8);
                p.pc = 0x800DEBAC;
            }
            0x800DEBAC => {
                p.cycles += 1;
                p.r[4] = 0u32 | 0x21;
                p.pc = 0x800DEBB0;
            }
            0x800DEBB0 => {
                p.cycles += 3;
                p.r[16] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x800DEBBC;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x800DEBBC => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x20;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.w8(p.r[17].wrapping_add(0x000000E7), p.r[2] as u8);
                p.r[31] = 0x800DEBD0;
                p.pc = 0x80150CFC;
                return;
            }
            0x800DEBD0 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x1F;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.w8(p.r[17].wrapping_add(0x000000E8), p.r[2] as u8);
                p.r[31] = 0x800DEBE4;
                p.pc = 0x80150CFC;
                return;
            }
            0x800DEBE4 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x1E;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.w8(p.r[17].wrapping_add(0x000000EA), p.r[2] as u8);
                p.r[31] = 0x800DEBF8;
                p.pc = 0x80150CFC;
                return;
            }
            0x800DEBF8 => {
                p.cycles += 4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.w8(p.r[17].wrapping_add(0x000000EB), p.r[2] as u8);
                p.r[31] = 0x800DEC08;
                p.pc = 0x800DECA8;
                return;
            }
            0x800DEC08 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x1F;
                p.r[31] = 0x800DEC14;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x800DEC14 => {
                p.cycles += 1;
                p.w8(p.r[17].wrapping_add(0x000000EE), p.r[2] as u8);
                p.pc = 0x800DEC18;
            }
            0x800DEC18 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000D3)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DEC60 } else { 0x800DEC28 };
                if b_taken { return; }
            }
            0x800DEC28 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000007FA)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800DEC60 } else { 0x800DEC3C };
                if b_taken { return; }
            }
            0x800DEC3C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000B8)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800DEC88 } else { 0x800DEC4C };
                if b_taken { return; }
            }
            0x800DEC4C => {
                p.cycles += 5;
                p.w8(p.r[17].wrapping_add(0x000000B8), p.r[2] as u8);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000090));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x800DEC80;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dec60(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DEC60 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000B8)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DEC88 } else { 0x800DEC70 };
            }
            0x800DEC70 => {
                p.cycles += 4;
                p.w8(p.r[17].wrapping_add(0x000000B8), 0u32 as u8);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000090));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x800DEC80;
            }
            0x800DEC80 => {
                p.cycles += 2;
                p.r[31] = 0x800DEC88;
                p.r[4] = p.r[4].wrapping_add(0x00000006);
                p.pc = 0x80124384;
                return;
            }
            0x800DEC88 => {
                p.cycles += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800DECA8 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x000000F0)) as u32;
                p.r[18] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r[2] << 16;
                let b_taken = p.r[3] == 0u32;
                p.r[19] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = if b_taken { 0x800DEE44 } else { 0x800DECDC };
            }
            0x800DECDC => {
                p.cycles += 8;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000F1)) as u32;
                p.r[4] = 0u32 | 0x1A;
                p.r[17] = p.r[19].wrapping_add(0u32);
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.w8(p.r[16].wrapping_add(0x000000F0), 0u32 as u8);
                p.r[2] = p.r[2] << 24;
                p.r[31] = 0x800DECFC;
                p.r[18] = ((p.r[2] as i32) >> 24) as u32;
                p.pc = 0x80150CFC;
                return;
            }
            0x800DECFC => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32 | 0x7;
                p.pc = if b_taken { 0x800DED3C } else { 0x800DED08 };
            }
            0x800DED08 => {
                p.cycles += 13;
                p.r[3] = p.r[3].wrapping_sub(p.r[18]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x000000F4));
                p.r[3] = p.r[3] << 2;
                p.r[2] = 0u32 | 0x1;
                p.r[2] = p.r[2] << (p.r[3] & 31);
                p.r[4] = p.r[4] | p.r[2];
                p.w32(p.r[16].wrapping_add(0x000000F4), p.r[4]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000F1)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w8(p.r[16].wrapping_add(0x000000F1), p.r[2] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000F1)) as u32;
                p.w8(p.r[16].wrapping_add(0x000000F2), 0u32 as u8);
                p.pc = 0x800DED3C;
            }
            0x800DED3C => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x1B;
                p.r[31] = 0x800DED48;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x800DED48 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32 | 0x7;
                p.pc = if b_taken { 0x800DED88 } else { 0x800DED54 };
            }
            0x800DED54 => {
                p.cycles += 13;
                p.r[3] = p.r[3].wrapping_sub(p.r[18]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x000000F4));
                p.r[3] = p.r[3] << 2;
                p.r[2] = 0u32 | 0x2;
                p.r[2] = p.r[2] << (p.r[3] & 31);
                p.r[4] = p.r[4] | p.r[2];
                p.w32(p.r[16].wrapping_add(0x000000F4), p.r[4]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000F1)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w8(p.r[16].wrapping_add(0x000000F1), p.r[2] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000F1)) as u32;
                p.w8(p.r[16].wrapping_add(0x000000F2), 0u32 as u8);
                p.pc = 0x800DED88;
            }
            0x800DED88 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x17;
                p.r[31] = 0x800DED94;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x800DED94 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32 | 0x7;
                p.pc = if b_taken { 0x800DEDD4 } else { 0x800DEDA0 };
            }
            0x800DEDA0 => {
                p.cycles += 13;
                p.r[3] = p.r[3].wrapping_sub(p.r[18]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x000000F4));
                p.r[3] = p.r[3] << 2;
                p.r[2] = 0u32 | 0x3;
                p.r[2] = p.r[2] << (p.r[3] & 31);
                p.r[4] = p.r[4] | p.r[2];
                p.w32(p.r[16].wrapping_add(0x000000F4), p.r[4]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000F1)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w8(p.r[16].wrapping_add(0x000000F1), p.r[2] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000F1)) as u32;
                p.w8(p.r[16].wrapping_add(0x000000F2), 0u32 as u8);
                p.pc = 0x800DEDD4;
            }
            0x800DEDD4 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x16;
                p.r[31] = 0x800DEDE0;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x800DEDE0 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32 | 0x7;
                p.pc = if b_taken { 0x800DEE20 } else { 0x800DEDEC };
            }
            0x800DEDEC => {
                p.cycles += 13;
                p.r[3] = p.r[3].wrapping_sub(p.r[18]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x000000F4));
                p.r[3] = p.r[3] << 2;
                p.r[2] = 0u32 | 0x4;
                p.r[2] = p.r[2] << (p.r[3] & 31);
                p.r[4] = p.r[4] | p.r[2];
                p.w32(p.r[16].wrapping_add(0x000000F4), p.r[4]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000F1)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w8(p.r[16].wrapping_add(0x000000F1), p.r[2] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000F1)) as u32;
                p.w8(p.r[16].wrapping_add(0x000000F2), 0u32 as u8);
                p.pc = 0x800DEE20;
            }
            0x800DEE20 => {
                p.cycles += 7;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000F1)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[18] as i32) < 3 { 1 } else { 0 };
                p.pc = if b_taken { 0x800DEE48 } else { 0x800DEE3C };
                if b_taken { return; }
            }
            0x800DEE3C => {
                p.cycles += 2;
                p.w8(p.r[16].wrapping_add(0x000000F1), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x000000F2), 0u32 as u8);
                p.pc = 0x800DEE44;
            }
            0x800DEE44 => {
                p.cycles += 1;
                p.r[2] = if (p.r[18] as i32) < 3 { 1 } else { 0 };
                p.pc = 0x800DEE48;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dee48(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DEE48 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x1A;
                p.pc = if b_taken { 0x800DF330 } else { 0x800DEE50 };
                if b_taken { return; }
            }
            0x800DEE50 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000F4));
                p.r[2] = 0x21430000;
                p.r[2] = p.r[2] | 0x1122;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x800DEFDC } else { 0x800DEE64 };
                if b_taken { return; }
            }
            0x800DEE64 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x42310000;
                p.pc = if b_taken { 0x800DEEBC } else { 0x800DEE6C };
            }
            0x800DEE6C => {
                p.cycles += 3;
                p.r[2] = 0x12110000;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x800DEFA8 } else { 0x800DEE78 };
                if b_taken { return; }
            }
            0x800DEE78 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x12230000;
                p.pc = if b_taken { 0x800DEE9C } else { 0x800DEE80 };
            }
            0x800DEE80 => {
                p.cycles += 3;
                p.r[2] = 0x11300000;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x11400000;
                p.pc = if b_taken { 0x800DEF10 } else { 0x800DEE8C };
                if b_taken { return; }
            }
            0x800DEE8C => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32 | 0x67;
                p.pc = if b_taken { 0x800DEFC0 } else { 0x800DEE94 };
                if b_taken { return; }
            }
            0x800DEE94 => {
                p.cycles += 2;
                p.r[17] = p.r[19].wrapping_add(0u32);
                p.pc = 0x800DF334;
                return;
            }
            0x800DEE9C => {
                p.cycles += 3;
                p.r[2] = p.r[2] | 0x3344;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x12340000;
                p.pc = if b_taken { 0x800DEF30 } else { 0x800DEEA8 };
                if b_taken { return; }
            }
            0x800DEEA8 => {
                p.cycles += 3;
                p.r[2] = p.r[2] | 0x4321;
                let b_taken = p.r[3] == p.r[2];
                p.r[4] = 0u32 | 0x21;
                p.pc = if b_taken { 0x800DF0D0 } else { 0x800DEEB4 };
                if b_taken { return; }
            }
            0x800DEEB4 => {
                p.cycles += 2;
                p.r[4] = 0u32 | 0x1A;
                p.pc = 0x800DF330;
                return;
            }
            0x800DEEBC => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x800DEF18 } else { 0x800DEEC4 };
                if b_taken { return; }
            }
            0x800DEEC4 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x43100000;
                p.pc = if b_taken { 0x800DEEE8 } else { 0x800DEECC };
            }
            0x800DEECC => {
                p.cycles += 3;
                p.r[2] = 0x34100000;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x34200000;
                p.pc = if b_taken { 0x800DEF00 } else { 0x800DEED8 };
            }
            0x800DEED8 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800DEF20 } else { 0x800DEEE0 };
                if b_taken { return; }
            }
            0x800DEEE0 => {
                p.cycles += 2;
                p.r[4] = 0u32 | 0x1A;
                p.pc = 0x800DF330;
                return;
            }
            0x800DEEE8 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x43200000;
                p.pc = if b_taken { 0x800DEF08 } else { 0x800DEEF0 };
                if b_taken { return; }
            }
            0x800DEEF0 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32 | 0x65;
                p.pc = if b_taken { 0x800DEFC0 } else { 0x800DEEF8 };
                if b_taken { return; }
            }
            0x800DEEF8 => {
                p.cycles += 2;
                p.r[4] = 0u32 | 0x1A;
                p.pc = 0x800DF330;
                return;
            }
            0x800DEF00 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x64;
                p.pc = 0x800DEFC0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

