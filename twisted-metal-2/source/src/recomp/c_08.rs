// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800DB9F4 {
        if v_pc >= 0x800DAD3C && v_pc <= 0x800DAE3C { f_800dad3c(p); return; }
        if v_pc >= 0x800DAE78 && v_pc <= 0x800DAF94 { f_800dae78(p); return; }
        if v_pc >= 0x800DAFA0 && v_pc <= 0x800DB0C0 { f_800dafa0(p); return; }
        if v_pc >= 0x800DB0CC && v_pc <= 0x800DB350 { f_800db0cc(p); return; }
        if v_pc >= 0x800DB35C && v_pc <= 0x800DB4C8 { f_800db35c(p); return; }
        if v_pc >= 0x800DB4CC && v_pc <= 0x800DB5AC { f_800db4cc(p); return; }
        if v_pc >= 0x800DB5BC && v_pc <= 0x800DB820 { f_800db5bc(p); return; }
        if v_pc >= 0x800DB828 && v_pc <= 0x800DB9DC { f_800db828(p); return; }
    } else {
        if v_pc >= 0x800DB9F4 && v_pc <= 0x800DBB70 { f_800db9f4(p); return; }
        if v_pc >= 0x800DBB8C && v_pc <= 0x800DBCA4 { f_800dbb8c(p); return; }
        if v_pc >= 0x800DBCAC && v_pc <= 0x800DBDEC { f_800dbcac(p); return; }
        if v_pc >= 0x800DBE04 && v_pc <= 0x800DBED4 { f_800dbe04(p); return; }
        if v_pc >= 0x800DBEDC && v_pc <= 0x800DC060 { f_800dbedc(p); return; }
        if v_pc >= 0x800DC078 && v_pc <= 0x800DC168 { f_800dc078(p); return; }
        if v_pc >= 0x800DC180 && v_pc <= 0x800DC308 { f_800dc180(p); return; }
        if v_pc >= 0x800DC314 && v_pc <= 0x800DC440 { f_800dc314(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800dad3c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DAD3C => {
                p.cycles += 2;
                p.pc = 0x800DAD6C;
            }
            0x800DAD44 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DAD60 } else { 0x800DAD5C };
            }
            0x800DAD5C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800DAD60;
            }
            0x800DAD60 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DADF0 } else { 0x800DAD6C };
            }
            0x800DAD6C => {
                p.cycles += 8;
                p.r[6] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DAD90 } else { 0x800DAD8C };
            }
            0x800DAD8C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800DAD90;
            }
            0x800DAD90 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800DADA0 } else { 0x800DAD9C };
            }
            0x800DAD9C => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800DADA0;
            }
            0x800DADA0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DADBC } else { 0x800DADAC };
            }
            0x800DADAC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800DADCC;
            }
            0x800DADBC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800DADCC;
            }
            0x800DADCC => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DADD8 } else { 0x800DADD4 };
            }
            0x800DADD4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800DADD8;
            }
            0x800DADD8 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 301 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DAE20 } else { 0x800DADE8 };
            }
            0x800DADE8 => {
                p.cycles += 2;
                p.pc = 0x800DAE88;
                return;
            }
            0x800DADF0 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800DAE10 } else { 0x800DAE0C };
            }
            0x800DAE0C => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800DAE10;
            }
            0x800DAE10 => {
                p.cycles += 4;
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[3] = if (p.r[3] as i32) < 301 { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800DAE88 } else { 0x800DAE20 };
                if b_taken { return; }
            }
            0x800DAE20 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000003C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[4] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                let b_taken = p.r[4] == p.r[2];
                p.pc = if b_taken { 0x800DAE78 } else { 0x800DAE3C };
                if b_taken { return; }
            }
            0x800DAE3C => {
                p.cycles += 15;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 2;
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1E;
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0u32 | 0x32;
                p.w16(p.r[16].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[4] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[5] = 0u32 | 0xFF;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r[4] << 24;
                p.r[31] = 0x800DAE78;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.pc = 0x800D8A7C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dae78(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DAE78 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000003C));
                                p.r[2] = p.r[2].wrapping_add(0x000000A8);
                p.w32(p.r[16].wrapping_add(0x00000038), p.r[2]);
                p.pc = 0x800DAE88;
            }
            0x800DAE88 => {
                p.cycles += 7;
                p.r[7] = p.r32(p.r[16].wrapping_add(0x0000003C));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                let b_taken = p.r[3] != p.r[2];
                p.r[2] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x800DB06C } else { 0x800DAEA4 };
                if b_taken { return; }
            }
            0x800DAEA4 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                let b_taken = p.r[3] != p.r[2];
                p.r[2] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x800DB06C } else { 0x800DAEB8 };
                if b_taken { return; }
            }
            0x800DAEB8 => {
                p.cycles += 11;
                p.r[8] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[8].wrapping_add(0x000000A8));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[5] = p.r32(p.r[8].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[6] = p.r32(p.r[8].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x800DAEE8 } else { 0x800DAEE4 };
            }
            0x800DAEE4 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x800DAEE8;
            }
            0x800DAEE8 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DAEF8 } else { 0x800DAEF4 };
            }
            0x800DAEF4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800DAEF8;
            }
            0x800DAEF8 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800DAF08 } else { 0x800DAF04 };
            }
            0x800DAF04 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800DAF08;
            }
            0x800DAF08 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DAF44 } else { 0x800DAF14 };
            }
            0x800DAF14 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DAF30 } else { 0x800DAF2C };
            }
            0x800DAF2C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800DAF30;
            }
            0x800DAF30 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DAFF4 } else { 0x800DAF3C };
                if b_taken { return; }
            }
            0x800DAF3C => {
                p.cycles += 2;
                p.pc = 0x800DAF6C;
            }
            0x800DAF44 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DAF60 } else { 0x800DAF5C };
            }
            0x800DAF5C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800DAF60;
            }
            0x800DAF60 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DAFF4 } else { 0x800DAF6C };
                if b_taken { return; }
            }
            0x800DAF6C => {
                p.cycles += 9;
                p.r[6] = p.r32(p.r[16].wrapping_add(0x0000003C));
                p.r[7] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DAF94 } else { 0x800DAF90 };
            }
            0x800DAF90 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800DAF94;
            }
            0x800DAF94 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800DAFA4 } else { 0x800DAFA0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dafa0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DAFA0 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800DAFA4;
            }
            0x800DAFA4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DAFC0 } else { 0x800DAFB0 };
            }
            0x800DAFB0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800DAFD0;
            }
            0x800DAFC0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800DAFD0;
            }
            0x800DAFD0 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DAFDC } else { 0x800DAFD8 };
            }
            0x800DAFD8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800DAFDC;
            }
            0x800DAFDC => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 20 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DB03C } else { 0x800DAFEC };
            }
            0x800DAFEC => {
                p.cycles += 2;
                p.pc = 0x800DB028;
            }
            0x800DAFF4 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000003C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[3].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DB018 } else { 0x800DB014 };
            }
            0x800DB014 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800DB018;
            }
            0x800DB018 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 20 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DB03C } else { 0x800DB028 };
            }
            0x800DB028 => {
                p.cycles += 5;
                p.r[4] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[5] = 0u32 | 0x1;
                p.r[4] = p.r[4] << 24;
                p.r[31] = 0x800DB03C;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.pc = 0x800D914C;
                return;
            }
            0x800DB03C => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x000000A4)) as u32;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x50;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800DB05C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x80156C70;
                return;
            }
            0x800DB05C => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[2] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800DB06C;
            }
            0x800DB06C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[20].wrapping_add(0u32);
                p.pc = if b_taken { 0x800DB08C } else { 0x800DB074 };
            }
            0x800DB074 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x000000A2)) as u32;
                p.r[5] = 0u32 | 0x400;
                p.r[6] = 0u32 | 0x46;
                p.pc = 0x800DB0C0;
            }
            0x800DB08C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DB0AC } else { 0x800DB094 };
            }
            0x800DB094 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x000000A2)) as u32;
                p.r[5] = 0u32.wrapping_add(0xFFFFFC00);
                p.r[6] = 0u32 | 0x46;
                p.pc = 0x800DB0C0;
            }
            0x800DB0AC => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x000000A2)) as u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x5A;
                p.pc = 0x800DB0C0;
            }
            0x800DB0C0 => {
                p.cycles += 3;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800DB0CC;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x80156C70;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800db0cc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DB0CC => {
                p.cycles += 3;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.w16(p.r[3].wrapping_add(0x000000A2), p.r[2] as u16);
                p.pc = 0x800DB0D8;
            }
            0x800DB0D8 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[4] = p.r[4].wrapping_add(0x000000A0);
                p.r[31] = 0x800DB0EC;
                p.r[5] = p.r[5].wrapping_add(0x00000080);
                p.pc = 0x801409D4;
                return;
            }
            0x800DB0EC => {
                p.cycles += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800DB110 => {
                p.cycles += 21;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF78);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000084), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000080), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000007C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000078), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000074), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[16]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[30] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = 0u32 | 0xF;
                let b_taken = p.r[3] != p.r[2];
                p.r[21] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800DB200 } else { 0x800DB164 };
            }
            0x800DB164 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000042)) as u32;
                p.r[3] = 0u32 | 0xDAF;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800DB190 } else { 0x800DB17C };
            }
            0x800DB17C => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x000000A0)) as u32;
                p.r[2] = p.r[2].wrapping_add(0x0000000C);
                p.pc = 0x800DB1A4;
            }
            0x800DB190 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x000000A0)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000020);
                p.pc = 0x800DB1A4;
            }
            0x800DB1A4 => {
                p.cycles += 4;
                p.w16(p.r[3].wrapping_add(0x000000A0), p.r[2] as u16);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[31] = 0x800DB1B4;
                p.r[4] = p.r[4].wrapping_add(0x000000A0);
                p.pc = 0x80156B1C;
                return;
            }
            0x800DB1B4 => {
                p.cycles += 9;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x000000A0)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 1025 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x400;
                p.pc = if b_taken { 0x800DB1DC } else { 0x800DB1D8 };
            }
            0x800DB1D8 => {
                p.cycles += 1;
                p.w16(p.r[3].wrapping_add(0x000000A0), p.r[2] as u16);
                p.pc = 0x800DB1DC;
            }
            0x800DB1DC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000038));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DB200 } else { 0x800DB1EC };
            }
            0x800DB1EC => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[4] = p.r[4].wrapping_add(0x000000A0);
                p.r[31] = 0x800DB200;
                p.r[5] = p.r[5].wrapping_add(0x00000080);
                p.pc = 0x801409D4;
                return;
            }
            0x800DB200 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0u32 | 0x3D;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800DB454 } else { 0x800DB218 };
                if b_taken { return; }
            }
            0x800DB218 => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.w16(p.r[2].wrapping_add(0x000000A2), 0u32 as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000008)) as u32;
                p.r[3] = 0u32 | 0x63;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800DB2E8 } else { 0x800DB23C };
            }
            0x800DB23C => {
                p.cycles += 11;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[16] = 0x80080000;
                p.r[16] = p.r[16] | 0x81;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r[2] << 4;
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[31] = 0x800DB268;
                p.r[4] = p.r[4] << 2;
                p.pc = 0x8013F260;
                return;
            }
            0x800DB268 => {
                p.cycles += 24;
                p.r[3] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.op_mult(p.r[3], p.r[16]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 11) as u32;
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[4].wrapping_add(0x000000A0), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[4] = p.r[3] << 4;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[31] = 0x800DB2C8;
                p.r[4] = p.r[4] << 2;
                p.pc = 0x8013F260;
                return;
            }
            0x800DB2C8 => {
                p.cycles += 8;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[3] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.op_mult(p.r[3], p.r[16]);
                p.pc = 0x800DB3D0;
                return;
            }
            0x800DB2E8 => {
                p.cycles += 11;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[18] = 0x80080000;
                p.r[18] = p.r[18] | 0x81;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r[2] << 4;
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[31] = 0x800DB314;
                p.r[4] = p.r[4] << 2;
                p.pc = 0x8013F260;
                return;
            }
            0x800DB314 => {
                p.cycles += 15;
                p.r[3] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.op_mult(p.r[3], p.r[18]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 11) as u32;
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[4].wrapping_add(0x000000A0), p.r[2] as u16);
                p.r[31] = 0x800DB350;
                p.pc = 0x80129AF8;
                return;
            }
            0x800DB350 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x8;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800DB3F8 } else { 0x800DB35C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800db35c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DB35C => {
                p.cycles += 2;
                p.r[31] = 0x800DB364;
                p.r[4] = 0u32 | 0xF0;
                p.pc = 0x8011D15C;
                return;
            }
            0x800DB364 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DB3F8 } else { 0x800DB36C };
            }
            0x800DB36C => {
                p.cycles += 5;
                p.r[16] = p.r16(p.r[17].wrapping_add(0x00000042)) as u32;
                p.r[4] = 0u32 | 0xF0;
                p.r[16] = p.r[16] << 16;
                p.r[31] = 0x800DB380;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.pc = 0x8011D15C;
                return;
            }
            0x800DB380 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000118));
                                let b_taken = p.r[16] != p.r[2];
                p.pc = if b_taken { 0x800DB3F8 } else { 0x800DB390 };
            }
            0x800DB390 => {
                p.cycles += 10;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[4] = p.r[3] << 4;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[31] = 0x800DB3B8;
                p.r[4] = p.r[4] << 2;
                p.pc = 0x8013F260;
                return;
            }
            0x800DB3B8 => {
                p.cycles += 6;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[3] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.op_mult(p.r[3], p.r[18]);
                p.pc = 0x800DB3D0;
            }
            0x800DB3D0 => {
                p.cycles += 10;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.r[4] = p.r16(p.r[5].wrapping_add(0x000000A4)) as u32;
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 11) as u32;
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w16(p.r[5].wrapping_add(0x000000A4), p.r[4] as u16);
                p.pc = 0x800DB3F8;
            }
            0x800DB3F8 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[4] = p.r[4].wrapping_add(0x000000A0);
                p.r[31] = 0x800DB40C;
                p.r[5] = p.r[5].wrapping_add(0x00000080);
                p.pc = 0x801409D4;
                return;
            }
            0x800DB40C => {
                p.cycles += 6;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[5] = 0u32 | 0x555;
                p.r[6] = 0u32 | 0x555;
                p.r[7] = 0u32 | 0x555;
                p.r[31] = 0x800DB424;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x8010BDE8;
                return;
            }
            0x800DB424 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800DB430;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801113F4;
                return;
            }
            0x800DB430 => {
                p.cycles += 6;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[5] = 0u32 | 0x555;
                p.r[6] = 0u32 | 0x555;
                p.r[7] = 0u32 | 0x555;
                p.r[31] = 0x800DB448;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x8010BDE8;
                return;
            }
            0x800DB448 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800DB454;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801113F4;
                return;
            }
            0x800DB454 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000038));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DB474 } else { 0x800DB464 };
            }
            0x800DB464 => {
                p.cycles += 2;
                p.r[31] = 0x800DB46C;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800DA5B4;
                return;
            }
            0x800DB46C => {
                p.cycles += 2;
                p.pc = 0x800DB640;
                return;
            }
            0x800DB474 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0u32 | 0x33;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800DB640 } else { 0x800DB48C };
                if b_taken { return; }
            }
            0x800DB48C => {
                p.cycles += 11;
                p.r[7] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000A8));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000002C));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x800DB4BC } else { 0x800DB4B8 };
            }
            0x800DB4B8 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x800DB4BC;
            }
            0x800DB4BC => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DB4CC } else { 0x800DB4C8 };
                if b_taken { return; }
            }
            0x800DB4C8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800DB4CC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800db4cc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DB4CC => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800DB4DC } else { 0x800DB4D8 };
            }
            0x800DB4D8 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800DB4DC;
            }
            0x800DB4DC => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DB518 } else { 0x800DB4E8 };
            }
            0x800DB4E8 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DB504 } else { 0x800DB500 };
            }
            0x800DB500 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800DB504;
            }
            0x800DB504 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DB5C4 } else { 0x800DB510 };
                if b_taken { return; }
            }
            0x800DB510 => {
                p.cycles += 2;
                p.pc = 0x800DB540;
            }
            0x800DB518 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DB534 } else { 0x800DB530 };
            }
            0x800DB530 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800DB534;
            }
            0x800DB534 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DB5C4 } else { 0x800DB540 };
                if b_taken { return; }
            }
            0x800DB540 => {
                p.cycles += 8;
                p.r[6] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000002C));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DB564 } else { 0x800DB560 };
            }
            0x800DB560 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800DB564;
            }
            0x800DB564 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800DB574 } else { 0x800DB570 };
            }
            0x800DB570 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800DB574;
            }
            0x800DB574 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DB590 } else { 0x800DB580 };
            }
            0x800DB580 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800DB5A0;
            }
            0x800DB590 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800DB5A0;
            }
            0x800DB5A0 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DB5AC } else { 0x800DB5A8 };
            }
            0x800DB5A8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800DB5AC;
            }
            0x800DB5AC => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 301 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DB5F4 } else { 0x800DB5BC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800db5bc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DB5BC => {
                p.cycles += 2;
                p.pc = 0x800DB640;
            }
            0x800DB5C4 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800DB5E4 } else { 0x800DB5E0 };
            }
            0x800DB5E0 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800DB5E4;
            }
            0x800DB5E4 => {
                p.cycles += 4;
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[3] = if (p.r[3] as i32) < 301 { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800DB640 } else { 0x800DB5F4 };
            }
            0x800DB5F4 => {
                p.cycles += 19;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000003C));
                                p.r[2] = p.r[2].wrapping_add(0x000000A8);
                p.w32(p.r[17].wrapping_add(0x00000038), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 2;
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1E;
                p.w16(p.r[17].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0u32 | 0x32;
                p.w16(p.r[17].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[4] = p.r8(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[5] = 0u32 | 0xFF;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r[4] << 24;
                p.r[31] = 0x800DB640;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.pc = 0x800D8A7C;
                return;
            }
            0x800DB640 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                p.pc = if b_taken { 0x800DB670 } else { 0x800DB654 };
            }
            0x800DB654 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[17].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800DC2CC;
                return;
            }
            0x800DB670 => {
                p.cycles += 14;
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 150 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DB6B4 } else { 0x800DB6A8 };
            }
            0x800DB6A8 => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000005);
                p.pc = 0x800DB6B8;
            }
            0x800DB6B4 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x96;
                p.pc = 0x800DB6B8;
            }
            0x800DB6B8 => {
                p.cycles += 6;
                p.w16(p.r[17].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[6] = p.r[29].wrapping_add(0x00000028);
                p.r[31] = 0x800DB6D0;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.pc = 0x80154118;
                return;
            }
            0x800DB6D0 => {
                p.cycles += 43;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000B0));
                                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000B0), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[17].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0u32 | 0x3D;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800DB79C } else { 0x800DB77C };
            }
            0x800DB77C => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 76 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x4B;
                p.pc = if b_taken { 0x800DB79C } else { 0x800DB798 };
            }
            0x800DB798 => {
                p.cycles += 1;
                p.w16(p.r[17].wrapping_add(0x00000006), p.r[2] as u16);
                p.pc = 0x800DB79C;
            }
            0x800DB79C => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000046)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DB7E8 } else { 0x800DB7B8 };
            }
            0x800DB7B8 => {
                p.cycles += 12;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.r[3] = p.r32(p.r[2].wrapping_add(0x000000B0));
                                p.r[3] = p.r[3].wrapping_add(0xFFFFFFF0);
                p.w32(p.r[2].wrapping_add(0x000000B0), p.r[3]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000046)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFF0);
                p.w16(p.r[17].wrapping_add(0x00000046), p.r[2] as u16);
                p.r[23] = 0u32.wrapping_add(0u32);
                p.pc = 0x800DB820;
            }
            0x800DB7E8 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000046)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[23] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800DB820 } else { 0x800DB7FC };
            }
            0x800DB7FC => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000046)) as u32;
                p.r[4] = p.r32(p.r[2].wrapping_add(0x000000B0));
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.w32(p.r[2].wrapping_add(0x000000B0), p.r[4]);
                p.w16(p.r[17].wrapping_add(0x00000046), 0u32 as u16);
                p.r[23] = 0u32.wrapping_add(0u32);
                p.pc = 0x800DB820;
            }
            0x800DB820 => {
                p.cycles += 2;
                p.r[20] = 0u32 | 0x1;
                p.r[22] = p.r[29].wrapping_add(0x00000048);
                p.pc = 0x800DB828;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800db828(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DB828 => {
                p.cycles += 41;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.op_mult(p.r[2], p.r[20]);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[9] = p.lo;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.op_mult(p.r[2], p.r[20]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000A8));
                p.r[3] = ((p.r[9] as i32) >> 1) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[5] = p.lo;
                p.r[3] = p.r32(p.r[2].wrapping_add(0x000000AC));
                                p.op_mult(p.r[4], p.r[20]);
                p.r[2] = ((p.r[5] as i32) >> 1) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[3]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000B0));
                p.r[9] = p.lo;
                p.r[3] = ((p.r[9] as i32) >> 1) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000042)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DB8E0 } else { 0x800DB8CC };
            }
            0x800DB8CC => {
                p.cycles += 5;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000042)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000048);
                p.r[7] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[6] = 0u32 | 0xF;
                p.pc = 0x800DB8F0;
            }
            0x800DB8E0 => {
                p.cycles += 4;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000042)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000048);
                p.r[7] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[6] = 0u32 | 0x8;
                p.pc = 0x800DB8F0;
            }
            0x800DB8F0 => {
                p.cycles += 5;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[7] = p.r[7] << 16;
                p.r[31] = 0x800DB904;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.pc = 0x800D6FD8;
                return;
            }
            0x800DB904 => {
                p.cycles += 7;
                p.w32(p.r[17].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000042)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x800DB9DC } else { 0x800DB920 };
            }
            0x800DB920 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0u32 | 0x33;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800DB9DC } else { 0x800DB938 };
            }
            0x800DB938 => {
                p.cycles += 7;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000003C));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x800DB9DC } else { 0x800DB954 };
            }
            0x800DB954 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000AC));
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000004));
                                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x800DB9DC } else { 0x800DB968 };
            }
            0x800DB968 => {
                p.cycles += 3;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x800DB974;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x800D914C;
                return;
            }
            0x800DB974 => {
                p.cycles += 2;
                p.r[31] = 0x800DB97C;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011CEDC;
                return;
            }
            0x800DB97C => {
                p.cycles += 3;
                p.r[18] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[18] as i32) <= 0;
                p.pc = if b_taken { 0x800DB9DC } else { 0x800DB988 };
            }
            0x800DB988 => {
                p.cycles += 1;
                p.r[19] = 0u32 | 0x90;
                p.pc = 0x800DB98C;
            }
            0x800DB98C => {
                p.cycles += 2;
                p.r[31] = 0x800DB994;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8011CB50;
                return;
            }
            0x800DB994 => {
                p.cycles += 2;
                p.r[31] = 0x800DB99C;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x800DB99C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000090));
                                let b_taken = p.r[2] != p.r[19];
                p.pc = if b_taken { 0x800DB9CC } else { 0x800DB9AC };
            }
            0x800DB9AC => {
                p.cycles += 2;
                let b_taken = p.r[23] != 0u32;
                p.pc = if b_taken { 0x800DB9CC } else { 0x800DB9B4 };
            }
            0x800DB9B4 => {
                p.cycles += 2;
                p.r[31] = 0x800DB9BC;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x800DB9BC => {
                p.cycles += 4;
                p.r[3] = p.r16(p.r[2].wrapping_add(0x000007D6)) as u32;
                p.r[23] = 0u32 | 0x1;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.w16(p.r[2].wrapping_add(0x000007D6), p.r[3] as u16);
                p.pc = 0x800DB9CC;
            }
            0x800DB9CC => {
                p.cycles += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DB98C } else { 0x800DB9DC };
                if p.cycles >= p.next_event { return; }
            }
            0x800DB9DC => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000042)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x800DB9F8 } else { 0x800DB9F4 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800db9f4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DB9F4 => {
                p.cycles += 1;
                p.w32(p.r[17].wrapping_add(0x0000000C), 0u32);
                p.pc = 0x800DB9F8;
            }
            0x800DB9F8 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000000C));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[2] = p.r[20] & 0x1;
                p.pc = if b_taken { 0x800DBA10 } else { 0x800DBA08 };
            }
            0x800DBA08 => {
                p.cycles += 2;
                p.w32(p.r[17].wrapping_add(0x0000000C), 0u32);
                p.r[2] = p.r[20] & 0x1;
                p.pc = 0x800DBA10;
            }
            0x800DBA10 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DBBF4 } else { 0x800DBA18 };
                if b_taken { return; }
            }
            0x800DBA18 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000000C));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DBBF4 } else { 0x800DBA28 };
                if b_taken { return; }
            }
            0x800DBA28 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000042)) as u32;
                p.r[6] = p.r[29].wrapping_add(0x00000048);
                p.r[5] = p.r32(p.r[2].wrapping_add(0x00000118));
                p.r[7] = p.r[17].wrapping_add(0x0000000C);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800DBA48;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x80150A74;
                return;
            }
            0x800DBA48 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[21] = p.r[2].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x8;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x800DBA84 } else { 0x800DBA5C };
            }
            0x800DBA5C => {
                p.cycles += 9;
                p.r[3] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000042)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x800DBA84 } else { 0x800DBA80 };
            }
            0x800DBA80 => {
                p.cycles += 1;
                p.w32(p.r[17].wrapping_add(0x0000000C), 0u32);
                p.pc = 0x800DBA84;
            }
            0x800DBA84 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                p.r[3] = 0u32 | 0xCE5;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x800DBB54 } else { 0x800DBA9C };
            }
            0x800DBA9C => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                p.r[3] = 0u32 | 0x2;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x800DBB54 } else { 0x800DBAB4 };
            }
            0x800DBAB4 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                p.r[3] = 0u32 | 0x29B;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x800DBB54 } else { 0x800DBACC };
            }
            0x800DBACC => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                p.r[3] = 0u32 | 0x29C;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x800DBB54 } else { 0x800DBAE4 };
            }
            0x800DBAE4 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 401 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DBB1C } else { 0x800DBB00 };
            }
            0x800DBB00 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 441 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DBB54 } else { 0x800DBB1C };
            }
            0x800DBB1C => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 3500 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DBB58 } else { 0x800DBB38 };
            }
            0x800DBB38 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 3510 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DBB58 } else { 0x800DBB54 };
            }
            0x800DBB54 => {
                p.cycles += 1;
                p.w32(p.r[17].wrapping_add(0x0000000C), 0u32);
                p.pc = 0x800DBB58;
            }
            0x800DBB58 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0u32 | 0x31;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800DBBAC } else { 0x800DBB70 };
                if b_taken { return; }
            }
            0x800DBB70 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 500 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DBBA8 } else { 0x800DBB8C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dbb8c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DBB8C => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 511 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DBBAC } else { 0x800DBBA8 };
            }
            0x800DBBA8 => {
                p.cycles += 1;
                p.w32(p.r[17].wrapping_add(0x0000000C), 0u32);
                p.pc = 0x800DBBAC;
            }
            0x800DBBAC => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[2] = 0u32 | 0x8;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x800DBBF4 } else { 0x800DBBBC };
            }
            0x800DBBBC => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0u32 | 0x33;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800DBBF4 } else { 0x800DBBD4 };
            }
            0x800DBBD4 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000003C));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[4] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                let b_taken = p.r[4] != p.r[2];
                p.pc = if b_taken { 0x800DBBF4 } else { 0x800DBBF0 };
            }
            0x800DBBF0 => {
                p.cycles += 1;
                p.w32(p.r[17].wrapping_add(0x0000000C), 0u32);
                p.pc = 0x800DBBF4;
            }
            0x800DBBF4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000000C));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800DC098 } else { 0x800DBC04 };
                if b_taken { return; }
            }
            0x800DBC04 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000050));
                                p.r[2] = p.r[2].wrapping_add(0x00000018);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[2] = 0u32 | 0x8;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x800DBDEC } else { 0x800DBC24 };
                if b_taken { return; }
            }
            0x800DBC24 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = if b_taken { 0x800DBF94 } else { 0x800DBC38 };
                if b_taken { return; }
            }
            0x800DBC38 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0u32 | 0xE;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800DBCCC } else { 0x800DBC50 };
                if b_taken { return; }
            }
            0x800DBC50 => {
                p.cycles += 2;
                p.r[31] = 0x800DBC58;
                p.pc = 0x800D1C18;
                return;
            }
            0x800DBC58 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000048);
                p.pc = if b_taken { 0x800DBC88 } else { 0x800DBC60 };
            }
            0x800DBC60 => {
                p.cycles += 2;
                p.r[31] = 0x800DBC68;
                p.r[4] = p.r[29].wrapping_add(0x00000048);
                p.pc = 0x800D3550;
                return;
            }
            0x800DBC68 => {
                p.cycles += 2;
                p.r[31] = 0x800DBC70;
                p.pc = 0x800D3590;
                return;
            }
            0x800DBC70 => {
                p.cycles += 2;
                p.r[31] = 0x800DBC78;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x800DBC78 => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0x8;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800DBCA4;
            }
            0x800DBC88 => {
                p.cycles += 2;
                p.r[31] = 0x800DBC90;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x800DBC90 => {
                p.cycles += 2;
                p.r[31] = 0x800DBC98;
                p.pc = 0x800D3590;
                return;
            }
            0x800DBC98 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x8;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x800DBCA4;
            }
            0x800DBCA4 => {
                p.cycles += 2;
                p.r[31] = 0x800DBCAC;
                p.r[7] = 0u32 | 0x4B;
                p.pc = 0x800D3334;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dbcac(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DBCAC => {
                p.cycles += 3;
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.r[31] = 0x800DBCB8;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111AB0;
                return;
            }
            0x800DBCB8 => {
                p.cycles += 3;
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.r[31] = 0x800DBCC4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80112594;
                return;
            }
            0x800DBCC4 => {
                p.cycles += 2;
                p.pc = 0x800DBD40;
            }
            0x800DBCCC => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0u32 | 0x3D;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.pc = if b_taken { 0x800DBD2C } else { 0x800DBCE4 };
            }
            0x800DBCE4 => {
                p.cycles += 3;
                p.r[4] = p.r[29].wrapping_add(0x00000048);
                p.r[31] = 0x800DBCF0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111B20;
                return;
            }
            0x800DBCF0 => {
                p.cycles += 2;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r[29].wrapping_add(0x00000048);
                p.pc = 0x800DBCF8;
            }
            0x800DBCF8 => {
                p.cycles += 4;
                p.r[5] = 0u32 | 0xA4;
                p.r[6] = 0u32 | 0xA4;
                p.r[31] = 0x800DBD08;
                p.r[7] = 0u32 | 0xA4;
                p.pc = 0x8010BDE8;
                return;
            }
            0x800DBD08 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800DBD14;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801113F4;
                return;
            }
            0x800DBD14 => {
                p.cycles += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000048);
                p.pc = if b_taken { 0x800DBCF8 } else { 0x800DBD24 };
                if p.cycles >= p.next_event { return; }
            }
            0x800DBD24 => {
                p.cycles += 2;
                p.pc = 0x800DBD40;
            }
            0x800DBD2C => {
                p.cycles += 2;
                p.r[31] = 0x800DBD34;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011160C;
                return;
            }
            0x800DBD34 => {
                p.cycles += 3;
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.r[31] = 0x800DBD40;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011216C;
                return;
            }
            0x800DBD40 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0u32 | 0xF;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800DBF90 } else { 0x800DBD58 };
                if b_taken { return; }
            }
            0x800DBD58 => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(0x00000078);
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x800DBD80;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x801117B4;
                return;
            }
            0x800DBD80 => {
                p.cycles += 3;
                p.r[4] = p.r[29].wrapping_add(0x00000048);
                p.r[31] = 0x800DBD8C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801121D4;
                return;
            }
            0x800DBD8C => {
                p.cycles += 11;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFF88);
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000000C));
                                p.r[2] = if (p.r[2] as i32) < 500 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DBF84 } else { 0x800DBDB8 };
                if b_taken { return; }
            }
            0x800DBDB8 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000000C));
                                p.r[2] = if (p.r[2] as i32) < 6000 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DBF84 } else { 0x800DBDCC };
                if b_taken { return; }
            }
            0x800DBDCC => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[31] = 0x800DBDD8;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x800EF340;
                return;
            }
            0x800DBDD8 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.pc = 0x800DBF84;
                return;
            }
            0x800DBDEC => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0u32 | 0xE;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800DBE80 } else { 0x800DBE04 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dbe04(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DBE04 => {
                p.cycles += 2;
                p.r[31] = 0x800DBE0C;
                p.pc = 0x800D1C18;
                return;
            }
            0x800DBE0C => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000048);
                p.pc = if b_taken { 0x800DBE3C } else { 0x800DBE14 };
            }
            0x800DBE14 => {
                p.cycles += 2;
                p.r[31] = 0x800DBE1C;
                p.r[4] = p.r[29].wrapping_add(0x00000048);
                p.pc = 0x800D3550;
                return;
            }
            0x800DBE1C => {
                p.cycles += 2;
                p.r[31] = 0x800DBE24;
                p.pc = 0x800D3590;
                return;
            }
            0x800DBE24 => {
                p.cycles += 2;
                p.r[31] = 0x800DBE2C;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x800DBE2C => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0x8;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800DBE58;
            }
            0x800DBE3C => {
                p.cycles += 2;
                p.r[31] = 0x800DBE44;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x800DBE44 => {
                p.cycles += 2;
                p.r[31] = 0x800DBE4C;
                p.pc = 0x800D3590;
                return;
            }
            0x800DBE4C => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x8;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x800DBE58;
            }
            0x800DBE58 => {
                p.cycles += 2;
                p.r[31] = 0x800DBE60;
                p.r[7] = 0u32 | 0x4B;
                p.pc = 0x800D3334;
                return;
            }
            0x800DBE60 => {
                p.cycles += 3;
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.r[31] = 0x800DBE6C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111AB0;
                return;
            }
            0x800DBE6C => {
                p.cycles += 3;
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.r[31] = 0x800DBE78;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80112594;
                return;
            }
            0x800DBE78 => {
                p.cycles += 2;
                p.pc = 0x800DBEE4;
                return;
            }
            0x800DBE80 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0u32 | 0x3D;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = p.r[29].wrapping_add(0x00000048);
                p.pc = if b_taken { 0x800DBEDC } else { 0x800DBE98 };
                if b_taken { return; }
            }
            0x800DBE98 => {
                p.cycles += 2;
                p.r[31] = 0x800DBEA0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111B20;
                return;
            }
            0x800DBEA0 => {
                p.cycles += 2;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r[29].wrapping_add(0x00000048);
                p.pc = 0x800DBEA8;
            }
            0x800DBEA8 => {
                p.cycles += 4;
                p.r[5] = 0u32 | 0xA4;
                p.r[6] = 0u32 | 0xA4;
                p.r[31] = 0x800DBEB8;
                p.r[7] = 0u32 | 0xA4;
                p.pc = 0x8010BDE8;
                return;
            }
            0x800DBEB8 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800DBEC4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801113F4;
                return;
            }
            0x800DBEC4 => {
                p.cycles += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000048);
                p.pc = if b_taken { 0x800DBEA8 } else { 0x800DBED4 };
                if p.cycles >= p.next_event { return; }
            }
            0x800DBED4 => {
                p.cycles += 2;
                p.pc = 0x800DBEE4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dbedc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DBEDC => {
                p.cycles += 2;
                p.r[31] = 0x800DBEE4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011160C;
                return;
            }
            0x800DBEE4 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0u32 | 0xF;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800DBF90 } else { 0x800DBEFC };
            }
            0x800DBEFC => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x800DBF0C;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x801117B4;
                return;
            }
            0x800DBF0C => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x800DBF1C;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x801121D4;
                return;
            }
            0x800DBF1C => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 500 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DBF6C } else { 0x800DBF38 };
            }
            0x800DBF38 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 521 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DBF6C } else { 0x800DBF54 };
            }
            0x800DBF54 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[31] = 0x800DBF60;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x800EF340;
                return;
            }
            0x800DBF60 => {
                p.cycles += 3;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.pc = 0x800DBF6C;
            }
            0x800DBF6C => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                p.r[3] = 0u32 | 0xBBD;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x800DBF90 } else { 0x800DBF84 };
            }
            0x800DBF84 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[31] = 0x800DBF90;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x8010C020;
                return;
            }
            0x800DBF90 => {
                p.cycles += 1;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = 0x800DBF94;
            }
            0x800DBF94 => {
                p.cycles += 2;
                p.r[31] = 0x800DBF9C;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x800D914C;
                return;
            }
            0x800DBF9C => {
                p.cycles += 2;
                let b_taken = p.r[21] != 0u32;
                p.r[20] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x800DBFD0 } else { 0x800DBFA4 };
            }
            0x800DBFA4 => {
                p.cycles += 11;
                p.r[7] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r[29].wrapping_add(0x00000028);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000042)) as u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x800DC00C;
            }
            0x800DBFD0 => {
                p.cycles += 15;
                p.r[5] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                p.r[6] = p.r16(p.r[21].wrapping_add(0x0000000C)) as u32;
                p.r[7] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r[29].wrapping_add(0x00000028);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000042)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[6] = p.r[6] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.pc = 0x800DC00C;
            }
            0x800DC00C => {
                p.cycles += 3;
                p.r[7] = p.r[7] << 16;
                p.r[31] = 0x800DC018;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.pc = 0x800DC65C;
                return;
            }
            0x800DC018 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0u32 | 0xC;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x800DC078 } else { 0x800DC030 };
                if b_taken { return; }
            }
            0x800DC030 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0u32 | 0xB;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x800DC078 } else { 0x800DC048 };
                if b_taken { return; }
            }
            0x800DC048 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0u32 | 0xF;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x800DC078 } else { 0x800DC060 };
                if b_taken { return; }
            }
            0x800DC060 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0u32 | 0xA;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800DC098 } else { 0x800DC078 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dc078(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DC078 => {
                p.cycles += 8;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[5] = p.r8(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 24;
                p.r[5] = ((p.r[5] as i32) >> 24) as u32;
                p.r[31] = 0x800DC098;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.pc = 0x800D3490;
                return;
            }
            0x800DC098 => {
                p.cycles += 3;
                p.r[20] = p.r[20].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[20] as i32) >= 0;
                p.pc = if b_taken { 0x800DB828 } else { 0x800DC0A4 };
                if b_taken { return; }
            }
            0x800DC0A4 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800DC2CC } else { 0x800DC0B4 };
                if b_taken { return; }
            }
            0x800DC0B4 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000B0));
                                let b_taken = (p.r[2] as i32) > 0;
                p.pc = if b_taken { 0x800DC0D0 } else { 0x800DC0CC };
            }
            0x800DC0CC => {
                p.cycles += 1;
                p.w32(p.r[3].wrapping_add(0x000000B0), 0u32);
                p.pc = 0x800DC0D0;
            }
            0x800DC0D0 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0u32 | 0xE;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800DC168 } else { 0x800DC0E8 };
            }
            0x800DC0E8 => {
                p.cycles += 2;
                p.r[31] = 0x800DC0F0;
                p.pc = 0x800D1C18;
                return;
            }
            0x800DC0F0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000048);
                p.pc = if b_taken { 0x800DC120 } else { 0x800DC0F8 };
            }
            0x800DC0F8 => {
                p.cycles += 2;
                p.r[31] = 0x800DC100;
                p.r[4] = p.r[29].wrapping_add(0x00000048);
                p.pc = 0x800D3550;
                return;
            }
            0x800DC100 => {
                p.cycles += 2;
                p.r[31] = 0x800DC108;
                p.pc = 0x800D3590;
                return;
            }
            0x800DC108 => {
                p.cycles += 2;
                p.r[31] = 0x800DC110;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x800DC110 => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0x8;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800DC13C;
            }
            0x800DC120 => {
                p.cycles += 2;
                p.r[31] = 0x800DC128;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x800DC128 => {
                p.cycles += 2;
                p.r[31] = 0x800DC130;
                p.pc = 0x800D3590;
                return;
            }
            0x800DC130 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x8;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x800DC13C;
            }
            0x800DC13C => {
                p.cycles += 2;
                p.r[31] = 0x800DC144;
                p.r[7] = 0u32 | 0x4B;
                p.pc = 0x800D3334;
                return;
            }
            0x800DC144 => {
                p.cycles += 4;
                p.r[16] = p.r[29].wrapping_add(0x00000048);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800DC154;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111AB0;
                return;
            }
            0x800DC154 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800DC160;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80112594;
                return;
            }
            0x800DC160 => {
                p.cycles += 2;
                p.pc = 0x800DC1D8;
                return;
            }
            0x800DC168 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0u32 | 0x3D;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800DC1C8 } else { 0x800DC180 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dc180(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DC180 => {
                p.cycles += 3;
                p.r[4] = p.r[29].wrapping_add(0x00000048);
                p.r[31] = 0x800DC18C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111B20;
                return;
            }
            0x800DC18C => {
                p.cycles += 2;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r[29].wrapping_add(0x00000048);
                p.pc = 0x800DC194;
            }
            0x800DC194 => {
                p.cycles += 4;
                p.r[5] = 0u32 | 0xA4;
                p.r[6] = 0u32 | 0xA4;
                p.r[31] = 0x800DC1A4;
                p.r[7] = 0u32 | 0xA4;
                p.pc = 0x8010BDE8;
                return;
            }
            0x800DC1A4 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800DC1B0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801113F4;
                return;
            }
            0x800DC1B0 => {
                p.cycles += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000048);
                p.pc = if b_taken { 0x800DC194 } else { 0x800DC1C0 };
                if p.cycles >= p.next_event { return; }
            }
            0x800DC1C0 => {
                p.cycles += 2;
                p.pc = 0x800DC1D8;
            }
            0x800DC1C8 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x800DC1D8;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x8011160C;
                return;
            }
            0x800DC1D8 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0u32 | 0xF;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800DC23C } else { 0x800DC1F0 };
            }
            0x800DC1F0 => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(0x00000078);
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x800DC218;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x801117B4;
                return;
            }
            0x800DC218 => {
                p.cycles += 9;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFF88);
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[31] = 0x800DC23C;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x8010C020;
                return;
            }
            0x800DC23C => {
                p.cycles += 3;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x800DC248;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800D914C;
                return;
            }
            0x800DC248 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0u32 | 0xC;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x800DC290 } else { 0x800DC260 };
            }
            0x800DC260 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0u32 | 0xB;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x800DC290 } else { 0x800DC278 };
            }
            0x800DC278 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0u32 | 0xA;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800DC2CC } else { 0x800DC290 };
            }
            0x800DC290 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0u32 | 0xF;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800DC2CC } else { 0x800DC2A8 };
            }
            0x800DC2A8 => {
                p.cycles += 8;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[5] = p.r8(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 24;
                p.r[5] = ((p.r[5] as i32) >> 24) as u32;
                p.r[31] = 0x800DC2C8;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.pc = 0x800D3490;
                return;
            }
            0x800DC2C8 => {
                p.cycles += 1;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800DC2CC;
            }
            0x800DC2CC => {
                p.cycles += 2;
                p.r[31] = 0x800DC2D4;
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.pc = 0x800D9238;
                return;
            }
            0x800DC2D4 => {
                p.cycles += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000084));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000080));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000007C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000074));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000070));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000006C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[29] = p.r[29].wrapping_add(0x00000088);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800DC308 => {
                p.cycles += 3;
                p.r[2] = if p.r[4] < 0x00000010 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 4;
                p.pc = if b_taken { 0x800DC33C } else { 0x800DC314 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dc314(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DC314 => {
                p.cycles += 10;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x801A0000;
                p.r[3] = p.r[3].wrapping_add(0x00005B08);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.pc = 0x800DC340;
            }
            0x800DC33C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x800DC340;
            }
            0x800DC340 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800DC348 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.pc = 0x800DC368;
            }
            0x800DC368 => {
                p.cycles += 6;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00005B0C)) as i16 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[2] as i32) < -11 { 1 } else { 0 };
                p.pc = if b_taken { 0x800DC3A4 } else { 0x800DC380 };
            }
            0x800DC380 => {
                p.cycles += 4;
                p.r[4] = p.r[17] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[31] = 0x800DC390;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800D914C;
                return;
            }
            0x800DC390 => {
                p.cycles += 5;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00005B0C)) as i16 as i32) as u32;
                                p.r[2] = if (p.r[2] as i32) < -11 { 1 } else { 0 };
                p.pc = 0x800DC3A4;
            }
            0x800DC3A4 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DC3C4 } else { 0x800DC3AC };
            }
            0x800DC3AC => {
                p.cycles += 4;
                p.r[4] = 0x801A0000;
                p.r[4] = p.r[4].wrapping_add(0x00005B08);
                p.r[31] = 0x800DC3BC;
                p.r[4] = p.r[16].wrapping_add(p.r[4]);
                p.pc = 0x800DB110;
                return;
            }
            0x800DC3BC => {
                p.cycles += 2;
                p.pc = 0x800DC3D8;
            }
            0x800DC3C4 => {
                p.cycles += 5;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00005BF8));
                                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.pc = 0x800DC3D8;
            }
            0x800DC3D8 => {
                p.cycles += 6;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x00005B0A)) as i16 as i32) as u32;
                p.r[2] = 0u32 | 0x33;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x800DC40C } else { 0x800DC3F0 };
            }
            0x800DC3F0 => {
                p.cycles += 6;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00005B0C)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800DC40C } else { 0x800DC408 };
            }
            0x800DC408 => {
                p.cycles += 1;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x800DC40C;
            }
            0x800DC40C => {
                p.cycles += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x000003D4);
                p.pc = if b_taken { 0x800DC368 } else { 0x800DC41C };
                if p.cycles >= p.next_event { return; }
            }
            0x800DC41C => {
                p.cycles += 2;
                let b_taken = p.r[18] != 0u32;
                p.pc = if b_taken { 0x800DC440 } else { 0x800DC424 };
            }
            0x800DC424 => {
                p.cycles += 2;
                p.r[31] = 0x800DC42C;
                p.r[4] = 0u32 | 0x33;
                p.pc = 0x800D3638;
                return;
            }
            0x800DC42C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DC440 } else { 0x800DC438 };
            }
            0x800DC438 => {
                p.cycles += 2;
                p.r[31] = 0x800DC440;
                p.r[4] = 0u32 | 0x33;
                p.pc = 0x800D3464;
                return;
            }
            0x800DC440 => {
                p.cycles += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

