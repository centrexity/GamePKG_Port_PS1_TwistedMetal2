// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x801482AC {
        if v_pc >= 0x8014760C && v_pc <= 0x8014780C { f_8014760c(p); return; }
        if v_pc >= 0x8014781C && v_pc <= 0x80147A1C { f_8014781c(p); return; }
        if v_pc >= 0x80147A38 && v_pc <= 0x80147B84 { f_80147a38(p); return; }
        if v_pc >= 0x80147BA0 && v_pc <= 0x80147D1C { f_80147ba0(p); return; }
        if v_pc >= 0x80147D30 && v_pc <= 0x80147E78 { f_80147d30(p); return; }
        if v_pc >= 0x80147E8C && v_pc <= 0x80147FFC { f_80147e8c(p); return; }
        if v_pc >= 0x80148014 && v_pc <= 0x80148184 { f_80148014(p); return; }
        if v_pc >= 0x801481A4 && v_pc <= 0x8014829C { f_801481a4(p); return; }
    } else {
        if v_pc >= 0x801482AC && v_pc <= 0x80148388 { f_801482ac(p); return; }
        if v_pc >= 0x80148390 && v_pc <= 0x80148454 { f_80148390(p); return; }
        if v_pc >= 0x8014845C && v_pc <= 0x80148548 { f_8014845c(p); return; }
        if v_pc >= 0x80148560 && v_pc <= 0x80148654 { f_80148560(p); return; }
        if v_pc >= 0x80148660 && v_pc <= 0x801487D4 { f_80148660(p); return; }
        if v_pc >= 0x801487D8 && v_pc <= 0x801488D8 { f_801487d8(p); return; }
        if v_pc >= 0x80148908 && v_pc <= 0x80148A90 { f_80148908(p); return; }
        if v_pc >= 0x80148ABC && v_pc <= 0x80148BD4 { f_80148abc(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_8014760c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014760C => {
                p.cycles += 6;
                                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000000));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801475E4 } else { 0x80147624 };
                if b_taken { return; }
            }
            0x80147624 => {
                p.cycles += 12;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE0DC));
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x000001AA)) as u32;
                                p.r[2] = p.r[2] | 0x30;
                p.w16(p.r[3].wrapping_add(0x000001AA), p.r[2] as u16);
                p.r[2] = 0u32 | 0xD;
                p.w32(p.r[29].wrapping_add(0x00000004), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000000), 0u32);
                p.pc = 0x8014767C;
            }
            0x80147654 => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000004));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000000));
                p.pc = 0x8014767C;
            }
            0x8014767C => {
                p.cycles += 6;
                                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000000));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0xD;
                p.pc = if b_taken { 0x80147654 } else { 0x80147694 };
                if p.cycles >= p.next_event { return; }
            }
            0x80147694 => {
                p.cycles += 4;
                p.w32(p.r[29].wrapping_add(0x00000004), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000000), 0u32);
                p.pc = 0x801476CC;
            }
            0x801476A4 => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000004));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000000));
                p.pc = 0x801476CC;
            }
            0x801476CC => {
                p.cycles += 6;
                                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000000));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0xF0FF0000;
                p.pc = if b_taken { 0x801476A4 } else { 0x801476E4 };
                if p.cycles >= p.next_event { return; }
            }
            0x801476E4 => {
                p.cycles += 27;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFE0F0));
                p.r[3] = p.r[3] | 0xFFFF;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[5] = 0x01000000;
                p.r[2] = p.r[2] & p.r[3];
                p.r[3] = 0x22000000;
                p.r[2] = p.r[2] | p.r[3];
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0E0));
                p.r[5] = p.r[5] | 0x200;
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[7]);
                p.r[2] = p.r[6] << 16;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE0E4));
                p.r[2] = p.r[2] | 0x10;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE0E8));
                p.r[2] = 0u32 | 0x1;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE128), p.r[2]);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[5]);
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80147750 => {
                p.cycles += 8;
                p.w32(p.r[29].wrapping_add(0x00000008), p.r[6]);
                p.r[6] = p.r[29].wrapping_add(0x00000004);
                p.w32(p.r[29].wrapping_add(0x0000000C), p.r[7]);
                p.r[7] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000000), p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000004), p.r[5]);
                let b_taken = p.r[4] == p.r[7];
                p.w32(p.r[29].wrapping_add(0x00000000), p.r[4]);
                p.pc = if b_taken { 0x801477D4 } else { 0x80147770 };
            }
            0x80147770 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8014778C } else { 0x8014777C };
            }
            0x8014777C => {
                p.cycles += 2;
                let b_taken = p.r[4] == 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80147844 } else { 0x80147784 };
                if b_taken { return; }
            }
            0x80147784 => {
                p.cycles += 2;
                p.pc = 0x801479F0;
                return;
            }
            0x8014778C => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x801477A8 } else { 0x80147798 };
            }
            0x80147798 => {
                p.cycles += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x801478B0 } else { 0x801477A0 };
                if b_taken { return; }
            }
            0x801477A0 => {
                p.cycles += 2;
                p.pc = 0x801479F0;
                return;
            }
            0x801477A8 => {
                p.cycles += 11;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000004));
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE100));
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE0DC));
                p.r[2] = p.r[4] >> (p.r[2] & 31);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0xFFFFE0D8), p.r[2] as u16);
                p.w16(p.r[3].wrapping_add(0x000001A6), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x801479F0;
                return;
            }
            0x801477D4 => {
                p.cycles += 10;
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFFE0DC));
                p.r[4] = 0x80180000;
                p.r[4] = p.r16(p.r[4].wrapping_add(0xFFFFE0D8)) as u32;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x000001A6)) as u32;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE128), 0u32);
                p.r[2] = p.r[2] & 0xFFFF;
                let b_taken = p.r[2] == p.r[4];
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8014781C } else { 0x801477FC };
                if b_taken { return; }
            }
            0x801477FC => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.pc = 0x80147800;
            }
            0x80147800 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 3841 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFE);
                p.pc = if b_taken { 0x801479F0 } else { 0x8014780C };
                if b_taken { return; }
            }
            0x8014780C => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x000001A6)) as u32;
                                let b_taken = p.r[2] != p.r[4];
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x80147800 } else { 0x8014781C };
                if !b_taken { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014781c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014781C => {
                p.cycles += 10;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE0DC));
                                p.r[4] = p.r16(p.r[3].wrapping_add(0x000001AA)) as u32;
                                p.r[2] = p.r[4] & 0xFFCF;
                p.r[4] = p.r[2] | 0x20;
                p.w16(p.r[3].wrapping_add(0x000001AA), p.r[4] as u16);
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x801479F0;
            }
            0x80147844 => {
                p.cycles += 10;
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFFE0DC));
                p.r[4] = 0x80180000;
                p.r[4] = p.r16(p.r[4].wrapping_add(0xFFFFE0D8)) as u32;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x000001A6)) as u32;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE128), p.r[7]);
                p.r[2] = p.r[2] & 0xFFFF;
                let b_taken = p.r[2] == p.r[4];
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8014788C } else { 0x8014786C };
            }
            0x8014786C => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.pc = 0x80147870;
            }
            0x80147870 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 3841 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFE);
                p.pc = if b_taken { 0x801479F0 } else { 0x8014787C };
            }
            0x8014787C => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x000001A6)) as u32;
                                let b_taken = p.r[2] != p.r[4];
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x80147870 } else { 0x8014788C };
                if p.cycles >= p.next_event { return; }
            }
            0x8014788C => {
                p.cycles += 9;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0DC));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x000001AA)) as u32;
                                p.r[4] = p.r[4] | 0x30;
                p.w16(p.r[2].wrapping_add(0x000001AA), p.r[4] as u16);
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x801479F0;
            }
            0x801478B0 => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE128));
                                let b_taken = p.r[2] != p.r[7];
                p.r[4] = 0u32 | 0x20;
                p.pc = if b_taken { 0x801478C8 } else { 0x801478C4 };
            }
            0x801478C4 => {
                p.cycles += 1;
                p.r[4] = 0u32 | 0x30;
                p.pc = 0x801478C8;
            }
            0x801478C8 => {
                p.cycles += 8;
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFFE0DC));
                p.r[3] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r16(p.r[5].wrapping_add(0x000001AA)) as u32;
                p.r[4] = p.r[4] & 0xFFFF;
                p.r[2] = p.r[2] & 0x30;
                let b_taken = p.r[2] == p.r[4];
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x80147908 } else { 0x801478E8 };
            }
            0x801478E8 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 3841 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFE);
                p.pc = if b_taken { 0x801479F0 } else { 0x801478F4 };
            }
            0x801478F4 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x000001AA)) as u32;
                                p.r[2] = p.r[2] & 0x30;
                let b_taken = p.r[2] != p.r[4];
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x801478E8 } else { 0x80147908 };
                if p.cycles >= p.next_event { return; }
            }
            0x80147908 => {
                p.cycles += 5;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE128));
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] != p.r[2];
                p.r[3] = 0xF0FF0000;
                p.pc = if b_taken { 0x8014793C } else { 0x8014791C };
            }
            0x8014791C => {
                p.cycles += 8;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFE0F0));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[3] = p.r[3] | 0xFFFF;
                p.r[2] = p.r[2] & p.r[3];
                p.r[3] = 0x22000000;
                p.pc = 0x80147958;
            }
            0x8014793C => {
                p.cycles += 7;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFE0F0));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[3] = p.r[3] | 0xFFFF;
                p.r[2] = p.r[2] & p.r[3];
                p.r[3] = 0x20000000;
                p.pc = 0x80147958;
            }
            0x80147958 => {
                p.cycles += 31;
                p.r[2] = p.r[2] | p.r[3];
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[2]);
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                p.r[4] = p.r32(p.r[6].wrapping_add(0xFFFFFFFC));
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFFE0E0));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE12C), p.r[4]);
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[6] = 0x01000000;
                p.r[3] = p.r[4] >> 6;
                p.r[2] = p.r[4] & 0x3F;
                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFE12C));
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE130), p.r[3]);
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[4]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE130));
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE0E4));
                p.r[2] = p.r[2] << 16;
                p.r[2] = p.r[2] | 0x10;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE128));
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] != p.r[2];
                p.r[6] = p.r[6] | 0x201;
                p.pc = if b_taken { 0x801479DC } else { 0x801479D4 };
            }
            0x801479D4 => {
                p.cycles += 2;
                p.r[6] = 0x01000000;
                p.r[6] = p.r[6] | 0x200;
                p.pc = 0x801479DC;
            }
            0x801479DC => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0E8));
                                p.w32(p.r[2].wrapping_add(0x00000000), p.r[6]);
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x801479F0;
            }
            0x801479F0 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801479F8 => {
                p.cycles += 9;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0F4));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0u32);
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.pc = if b_taken { 0x80147A58 } else { 0x80147A1C };
                if b_taken { return; }
            }
            0x80147A1C => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0xFFFFE0D8)) as u32;
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFFE100));
                p.r[4] = 0u32 | 0x2;
                p.r[31] = 0x80147A38;
                p.r[5] = p.r[2] << (p.r[5] & 31);
                p.pc = 0x80147750;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80147a38(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80147A38 => {
                p.cycles += 2;
                p.r[31] = 0x80147A40;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x80147750;
                return;
            }
            0x80147A40 => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0x3;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x80147A50;
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80147750;
                return;
            }
            0x80147A50 => {
                p.cycles += 2;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80147A68;
            }
            0x80147A58 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x80147A64;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80147070;
                return;
            }
            0x80147A64 => {
                p.cycles += 1;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80147A68;
            }
            0x80147A68 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80147A80 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.r[2] = 0x80180000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0xFFFFE0D8)) as u32;
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFFE100));
                p.r[4] = 0u32 | 0x2;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x80147AB4;
                p.r[5] = p.r[2] << (p.r[5] & 31);
                p.pc = 0x80147750;
                return;
            }
            0x80147AB4 => {
                p.cycles += 2;
                p.r[31] = 0x80147ABC;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80147750;
                return;
            }
            0x80147ABC => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0x3;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x80147ACC;
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80147750;
                return;
            }
            0x80147ACC => {
                p.cycles += 7;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80147AE8 => {
                p.cycles += 2;
                let b_taken = p.r[6] != 0u32;
                p.r[2] = p.r[4] << 1;
                p.pc = if b_taken { 0x80147B0C } else { 0x80147AF0 };
            }
            0x80147AF0 => {
                p.cycles += 7;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE0DC));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[2].wrapping_add(0x00000000), p.r[5] as u16);
                p.pc = 0x80147B28;
            }
            0x80147B0C => {
                p.cycles += 7;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFE0DC));
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE100));
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = p.r[5] >> (p.r[3] & 31);
                p.w16(p.r[2].wrapping_add(0x00000000), p.r[3] as u16);
                p.pc = 0x80147B28;
            }
            0x80147B28 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80147B30 => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0FC));
                                let b_taken = p.r[2] == 0u32;
                p.r[6] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x80147B84 } else { 0x80147B44 };
            }
            0x80147B44 => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFE104));
                                p.op_divu(p.r[5], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x80147B60 } else { 0x80147B5C };
            }
            0x80147B5C => {
                p.cycles += 1;
                p.on_break(0x80147B5C);
                return;
            }
            0x80147B60 => {
                p.cycles += 4;
                p.r[2] = p.hi;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80147B84 } else { 0x80147B70 };
            }
            0x80147B70 => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE108));
                p.r[5] = p.r[5].wrapping_add(p.r[4]);
                p.r[2] = !(0u32 | p.r[2]);
                p.r[5] = p.r[5] & p.r[2];
                p.pc = 0x80147B84;
            }
            0x80147B84 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE100));
                                p.r[7] = p.r[5] >> (p.r[2] & 31);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFE);
                let b_taken = p.r[6] == p.r[2];
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x80147BB0 } else { 0x80147BA0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80147ba0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80147BA0 => {
                p.cycles += 2;
                let b_taken = p.r[6] != p.r[2];
                p.r[2] = p.r[5].wrapping_add(0u32);
                p.pc = if b_taken { 0x80147BB8 } else { 0x80147BA8 };
            }
            0x80147BA8 => {
                p.cycles += 2;
                p.r[2] = p.r[7] & 0xFFFF;
                p.pc = 0x80147BCC;
            }
            0x80147BB0 => {
                p.cycles += 2;
                p.r[2] = p.r[5].wrapping_add(0u32);
                p.pc = 0x80147BCC;
            }
            0x80147BB8 => {
                p.cycles += 5;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFE0DC));
                p.r[3] = p.r[6] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w16(p.r[3].wrapping_add(0x00000000), p.r[7] as u16);
                p.pc = 0x80147BCC;
            }
            0x80147BCC => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80147BD4 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0DC));
                p.r[4] = p.r[4] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[4] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                let b_taken = p.r[5] == p.r[2];
                p.pc = if b_taken { 0x80147C04 } else { 0x80147BF4 };
            }
            0x80147BF4 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE100));
                p.r[2] = p.r[4] << (p.r[2] & 31);
                p.pc = 0x80147C08;
            }
            0x80147C04 => {
                p.cycles += 1;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.pc = 0x80147C08;
            }
            0x80147C08 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80147C10 => {
                p.cycles += 3;
                p.r[10] = 0u32.wrapping_add(0x000000B0);
                let j_tgt = p.r[10];
                p.r[9] = 0u32.wrapping_add(0x00000007);
                p.pc = j_tgt;
                return;
            }
            0x80147C20 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80147C34;
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.pc = 0x801452F0;
                return;
            }
            0x80147C34 => {
                p.cycles += 2;
                p.r[31] = 0x80147C3C;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80146B28;
                return;
            }
            0x80147C3C => {
                p.cycles += 2;
                p.r[31] = 0x80147C44;
                p.pc = 0x80147CC4;
                return;
            }
            0x80147C44 => {
                p.cycles += 21;
                p.r[4] = 0u32 | 0xD1;
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFFE5A4));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE13C), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE140), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE148), 0u32);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0xFFFFE14C), 0u32 as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0xFFFFE14E), 0u32 as u16);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE150), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE154), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE158), p.r[5]);
                p.r[31] = 0x80147C98;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80147AE8;
                return;
            }
            0x80147C98 => {
                p.cycles += 11;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE138), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE0F4), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE18C), 0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80147CC4 => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE594));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.pc = if b_taken { 0x80147D38 } else { 0x80147CD8 };
                if b_taken { return; }
            }
            0x80147CD8 => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0x1;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE594), p.r[2]);
                p.r[31] = 0x80147CEC;
                p.pc = 0x80145E80;
                return;
            }
            0x80147CEC => {
                p.cycles += 6;
                p.r[4] = 0x80140000;
                p.r[4] = p.r[4].wrapping_add(0x000073B4);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE134), 0u32);
                p.r[31] = 0x80147D04;
                p.pc = 0x80147D68;
                return;
            }
            0x80147D04 => {
                p.cycles += 6;
                p.r[4] = 0xF0000000;
                p.r[4] = p.r[4] | 0x9;
                p.r[5] = 0u32 | 0x20;
                p.r[6] = 0u32 | 0x2000;
                p.r[31] = 0x80147D1C;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x80147D48;
                return;
            }
            0x80147D1C => {
                p.cycles += 5;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE190), p.r[4]);
                p.r[31] = 0x80147D30;
                p.pc = 0x80147D58;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80147d30(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80147D30 => {
                p.cycles += 2;
                p.r[31] = 0x80147D38;
                p.pc = 0x80145E90;
                return;
            }
            0x80147D38 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80147D48 => {
                p.cycles += 3;
                p.r[10] = 0u32.wrapping_add(0x000000B0);
                let j_tgt = p.r[10];
                p.r[9] = 0u32.wrapping_add(0x00000008);
                p.pc = j_tgt;
                return;
            }
            0x80147D58 => {
                p.cycles += 3;
                p.r[10] = 0u32.wrapping_add(0x000000B0);
                let j_tgt = p.r[10];
                p.r[9] = 0u32.wrapping_add(0x0000000C);
                p.pc = j_tgt;
                return;
            }
            0x80147D68 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = p.r[4].wrapping_add(0u32);
                p.r[31] = 0x80147D7C;
                p.r[4] = 0u32 | 0x4;
                p.pc = 0x80145350;
                return;
            }
            0x80147D7C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80147D8C => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE59C));
                                let b_taken = (p.r[2] as i32) < 0;
                p.r[9] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80147E6C } else { 0x80147DA0 };
            }
            0x80147DA0 => {
                p.cycles += 8;
                p.r[12] = 0x80000000;
                p.r[10] = 0x2FFF0000;
                p.r[10] = p.r[10] | 0xFFFF;
                p.r[11] = 0x0FFF0000;
                p.r[8] = 0x80180000;
                p.r[8] = p.r32(p.r[8].wrapping_add(0xFFFFE5A0));
                p.r[11] = p.r[11] | 0xFFFF;
                p.r[7] = p.r[8].wrapping_add(0u32);
                p.pc = 0x80147DC0;
            }
            0x80147DC0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000000));
                                p.r[2] = p.r[2] & p.r[12];
                let b_taken = p.r[2] == 0u32;
                p.r[6] = p.r[9].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x80147E44 } else { 0x80147DD4 };
            }
            0x80147DD4 => {
                p.cycles += 2;
                p.r[2] = p.r[6] << 3;
                p.r[3] = p.r[2].wrapping_add(p.r[8]);
                p.pc = 0x80147DDC;
            }
            0x80147DDC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                let b_taken = p.r[2] != p.r[10];
                p.r[3] = p.r[3].wrapping_add(0x00000008);
                p.pc = if b_taken { 0x80147DF4 } else { 0x80147DEC };
            }
            0x80147DEC => {
                p.cycles += 2;
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.pc = 0x80147DDC;
                if p.cycles >= p.next_event { return; }
            }
            0x80147DF4 => {
                p.cycles += 7;
                p.r[2] = p.r[6] << 3;
                p.r[5] = p.r[2].wrapping_add(p.r[8]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000000));
                                p.r[2] = p.r[3] & p.r[12];
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] & p.r[11];
                p.pc = if b_taken { 0x80147E44 } else { 0x80147E10 };
            }
            0x80147E10 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000000));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x00000004));
                p.r[3] = p.r[3] & p.r[11];
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80147E44 } else { 0x80147E28 };
            }
            0x80147E28 => {
                p.cycles += 7;
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[10]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[2]);
                p.pc = 0x80147E4C;
            }
            0x80147E44 => {
                p.cycles += 2;
                p.r[7] = p.r[7].wrapping_add(0x00000008);
                p.r[9] = p.r[9].wrapping_add(0x00000001);
                p.pc = 0x80147E4C;
            }
            0x80147E4C => {
                p.cycles += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE59C));
                                p.r[2] = if (p.r[2] as i32) < (p.r[9] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80147DC0 } else { 0x80147E64 };
                if p.cycles >= p.next_event { return; }
            }
            0x80147E64 => {
                p.cycles += 2;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE59C));
                p.pc = 0x80147E6C;
            }
            0x80147E6C => {
                p.cycles += 3;
                                let b_taken = (p.r[2] as i32) < 0;
                p.r[9] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80147EB0 } else { 0x80147E78 };
                if b_taken { return; }
            }
            0x80147E78 => {
                p.cycles += 5;
                p.r[5] = 0x2FFF0000;
                p.r[5] = p.r[5] | 0xFFFF;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE5A0));
                p.pc = 0x80147E8C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80147e8c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80147E8C => {
                p.cycles += 5;
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000004));
                                let b_taken = p.r[2] != 0u32;
                p.r[9] = p.r[9].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x80147EA4 } else { 0x80147EA0 };
            }
            0x80147EA0 => {
                p.cycles += 1;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[5]);
                p.pc = 0x80147EA4;
            }
            0x80147EA4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[9] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000008);
                p.pc = if b_taken { 0x80147E8C } else { 0x80147EB0 };
                if p.cycles >= p.next_event { return; }
            }
            0x80147EB0 => {
                p.cycles += 5;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE59C));
                                let b_taken = (p.r[3] as i32) < 0;
                p.r[9] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80147F78 } else { 0x80147EC4 };
            }
            0x80147EC4 => {
                p.cycles += 6;
                p.r[14] = 0x40000000;
                p.r[12] = 0x0FFF0000;
                p.r[13] = 0x80180000;
                p.r[13] = p.r32(p.r[13].wrapping_add(0xFFFFE5A0));
                p.r[12] = p.r[12] | 0xFFFF;
                p.r[10] = p.r[13].wrapping_add(0u32);
                p.pc = 0x80147EDC;
            }
            0x80147EDC => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[10].wrapping_add(0x00000000));
                                p.r[2] = p.r[2] & p.r[14];
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80147F78 } else { 0x80147EF0 };
            }
            0x80147EF0 => {
                p.cycles += 4;
                p.r[6] = p.r[9].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < (p.r[6] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[6] << 3;
                p.pc = if b_taken { 0x80147F60 } else { 0x80147F00 };
            }
            0x80147F00 => {
                p.cycles += 4;
                p.r[8] = p.r[10].wrapping_add(0u32);
                p.r[11] = 0x80180000;
                p.r[11] = p.r32(p.r[11].wrapping_add(0xFFFFE59C));
                p.r[4] = p.r[2].wrapping_add(p.r[13]);
                p.pc = 0x80147F10;
            }
            0x80147F10 => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r[5] & p.r[14];
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[5] & p.r[12];
                p.pc = if b_taken { 0x80147F60 } else { 0x80147F24 };
            }
            0x80147F24 => {
                p.cycles += 6;
                p.r[7] = p.r32(p.r[8].wrapping_add(0x00000000));
                                p.r[3] = p.r[7] & p.r[12];
                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x80147F54 } else { 0x80147F3C };
            }
            0x80147F3C => {
                p.cycles += 6;
                p.w32(p.r[8].wrapping_add(0x00000000), p.r[5]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x00000004));
                p.w32(p.r[8].wrapping_add(0x00000004), p.r[2]);
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[7]);
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[3]);
                p.pc = 0x80147F54;
            }
            0x80147F54 => {
                p.cycles += 3;
                p.r[2] = if (p.r[11] as i32) < (p.r[6] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000008);
                p.pc = if b_taken { 0x80147F10 } else { 0x80147F60 };
                if p.cycles >= p.next_event { return; }
            }
            0x80147F60 => {
                p.cycles += 6;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE59C));
                p.r[9] = p.r[9].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < (p.r[9] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[10] = p.r[10].wrapping_add(0x00000008);
                p.pc = if b_taken { 0x80147EDC } else { 0x80147F78 };
                if p.cycles >= p.next_event { return; }
            }
            0x80147F78 => {
                p.cycles += 5;
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFFE59C));
                                let b_taken = (p.r[5] as i32) < 0;
                p.r[9] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80147FFC } else { 0x80147F8C };
            }
            0x80147F8C => {
                p.cycles += 6;
                p.r[8] = 0x40000000;
                p.r[7] = 0x2FFF0000;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0xFFFFE5A0));
                p.r[7] = p.r[7] | 0xFFFF;
                p.r[4] = p.r[6].wrapping_add(0u32);
                p.pc = 0x80147FA4;
            }
            0x80147FA4 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r[3] & p.r[8];
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80147FFC } else { 0x80147FB8 };
            }
            0x80147FB8 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[7];
                p.r[2] = p.r[5] << 3;
                p.pc = if b_taken { 0x80147FE4 } else { 0x80147FC0 };
            }
            0x80147FC0 => {
                p.cycles += 9;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000000));
                                p.w32(p.r[4].wrapping_add(0x00000000), p.r[3]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE59C), p.r[9]);
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[2]);
                p.pc = 0x80147FFC;
            }
            0x80147FE4 => {
                p.cycles += 6;
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFFE59C));
                p.r[9] = p.r[9].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < (p.r[9] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000008);
                p.pc = if b_taken { 0x80147FA4 } else { 0x80147FFC };
                if p.cycles >= p.next_event { return; }
            }
            0x80147FFC => {
                p.cycles += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE59C));
                                p.r[9] = p.r[2].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[9] as i32) < 0;
                p.r[2] = p.r[9] << 3;
                p.pc = if b_taken { 0x80148084 } else { 0x80148014 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80148014(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80148014 => {
                p.cycles += 8;
                p.r[8] = 0x80000000;
                p.r[6] = 0x0FFF0000;
                p.r[6] = p.r[6] | 0xFFFF;
                p.r[7] = 0x40000000;
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFFE5A0));
                                p.r[4] = p.r[2].wrapping_add(p.r[5]);
                p.pc = 0x80148034;
            }
            0x80148034 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r[3] & p.r[8];
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] & p.r[6];
                p.pc = if b_taken { 0x80148084 } else { 0x80148048 };
            }
            0x80148048 => {
                p.cycles += 15;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE59C));
                p.r[2] = p.r[2] | p.r[7];
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE59C), p.r[9]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000004));
                p.r[9] = p.r[9].wrapping_add(0xFFFFFFFF);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[2]);
                let b_taken = (p.r[9] as i32) >= 0;
                p.r[4] = p.r[4].wrapping_add(0xFFFFFFF8);
                p.pc = if b_taken { 0x80148034 } else { 0x80148084 };
                if p.cycles >= p.next_event { return; }
            }
            0x80148084 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014808C => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE598));
                p.r[6] = 0u32.wrapping_add(0u32);
                let b_taken = (p.r[3] as i32) <= 0;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.pc = if b_taken { 0x801480F0 } else { 0x801480A4 };
            }
            0x801480A4 => {
                p.cycles += 6;
                p.r[9] = 0x40000000;
                p.r[2] = 0x80000000;
                p.r[8] = p.r[4] | p.r[2];
                p.r[7] = p.r[3].wrapping_add(0u32);
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFFE5A0));
                p.pc = 0x801480BC;
            }
            0x801480BC => {
                p.cycles += 6;
                                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000000));
                                p.r[2] = p.r[3] & p.r[9];
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801480F0 } else { 0x801480D4 };
            }
            0x801480D4 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[4];
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x801480E4 } else { 0x801480DC };
            }
            0x801480DC => {
                p.cycles += 2;
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[8]);
                p.pc = 0x801480F0;
            }
            0x801480E4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[6] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x00000008);
                p.pc = if b_taken { 0x801480BC } else { 0x801480F0 };
                if p.cycles >= p.next_event { return; }
            }
            0x801480F0 => {
                p.cycles += 2;
                p.r[31] = 0x801480F8;
                p.pc = 0x80147D8C;
                return;
            }
            0x801480F8 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80148108 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.r[2] = 0x00070000;
                p.r[2] = p.r[2] | 0xF000;
                p.r[2] = if p.r[2] < p.r[16] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.pc = if b_taken { 0x80148130 } else { 0x80148128 };
            }
            0x80148128 => {
                p.cycles += 2;
                p.r[16] = 0x00070000;
                p.r[16] = p.r[16] | 0xF000;
                p.pc = 0x80148130;
            }
            0x80148130 => {
                p.cycles += 2;
                p.r[31] = 0x80148138;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801479F8;
                return;
            }
            0x80148138 => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE110));
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x80148154 } else { 0x8014814C };
            }
            0x8014814C => {
                p.cycles += 2;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE10C), 0u32);
                p.pc = 0x80148154;
            }
            0x80148154 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80148168 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[4] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80148184;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80147B30;
                return;
            }
            0x80148184 => {
                p.cycles += 8;
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0xFFFFE0D8), p.r[2] as u16);
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801481a4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801481A4 => {
                p.cycles += 2;
                let b_taken = p.r[4] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x801481BC } else { 0x801481AC };
            }
            0x801481AC => {
                p.cycles += 2;
                let b_taken = p.r[4] != p.r[2];
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x801481C0 } else { 0x801481B4 };
            }
            0x801481B4 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x801481C0;
            }
            0x801481BC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x801481C0;
            }
            0x801481C0 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE138), p.r[4]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE0F4), p.r[2]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801481D8 => {
                p.cycles += 9;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE138));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0u32 | 0x1;
                let b_taken = p.r[2] == p.r[16];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.pc = if b_taken { 0x80148210 } else { 0x801481FC };
            }
            0x801481FC => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE10C));
                                let b_taken = p.r[2] != p.r[16];
                p.pc = if b_taken { 0x80148218 } else { 0x80148210 };
            }
            0x80148210 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x80148268;
            }
            0x80148218 => {
                p.cycles += 4;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFE190));
                p.r[31] = 0x80148228;
                p.pc = 0x80148280;
                return;
            }
            0x80148228 => {
                p.cycles += 2;
                let b_taken = p.r[17] != p.r[16];
                p.pc = if b_taken { 0x80148258 } else { 0x80148230 };
            }
            0x80148230 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80148260 } else { 0x80148238 };
            }
            0x80148238 => {
                p.cycles += 4;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFE190));
                p.r[31] = 0x80148248;
                p.pc = 0x80148280;
                return;
            }
            0x80148248 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80148238 } else { 0x80148250 };
                if p.cycles >= p.next_event { return; }
            }
            0x80148250 => {
                p.cycles += 2;
                p.pc = 0x80148260;
            }
            0x80148258 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[16];
                p.pc = if b_taken { 0x80148268 } else { 0x80148260 };
            }
            0x80148260 => {
                p.cycles += 2;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE10C), p.r[2]);
                p.pc = 0x80148268;
            }
            0x80148268 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80148280 => {
                p.cycles += 3;
                p.r[10] = 0u32.wrapping_add(0x000000B0);
                let j_tgt = p.r[10];
                p.r[9] = 0u32.wrapping_add(0x0000000B);
                p.pc = j_tgt;
                return;
            }
            0x80148290 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[4] != p.r[2];
                p.pc = if b_taken { 0x801482AC } else { 0x8014829C };
                if b_taken { return; }
            }
            0x8014829C => {
                p.cycles += 4;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE10C), 0u32);
                p.pc = 0x801482B4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801482ac(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801482AC => {
                p.cycles += 2;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE10C), p.r[2]);
                p.pc = 0x801482B4;
            }
            0x801482B4 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801482BC => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE10C));
                let j_tgt = p.r[31];
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.pc = j_tgt;
                return;
            }
            0x801482CC => {
                p.cycles += 5;
                p.r[8] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[9] = if p.r[8] < 0x00000001 { 1 } else { 0 };
                let b_taken = p.r[9] != 0u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF0);
                p.pc = if b_taken { 0x801482F4 } else { 0x801482E0 };
            }
            0x801482E0 => {
                p.cycles += 3;
                p.r[2] = p.r[8] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[8] & 0x4;
                p.pc = if b_taken { 0x801483A8 } else { 0x801482EC };
                if b_taken { return; }
            }
            0x801482EC => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8014835C } else { 0x801482F4 };
            }
            0x801482F4 => {
                p.cycles += 5;
                p.r[3] = (p.r16(p.r[4].wrapping_add(0x00000008)) as i16 as i32) as u32;
                                p.r[2] = if p.r[3] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                p.pc = if b_taken { 0x8014835C } else { 0x80148308 };
            }
            0x80148308 => {
                p.cycles += 7;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(0x00000DE0);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00000000));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x80148324 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0x8000;
                p.pc = 0x80148364;
            }
            0x8014832C => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0x9000;
                p.pc = 0x80148364;
            }
            0x80148334 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0xA000;
                p.pc = 0x80148364;
            }
            0x8014833C => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0xB000;
                p.pc = 0x80148364;
            }
            0x80148344 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0xC000;
                p.pc = 0x80148364;
            }
            0x8014834C => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0xD000;
                p.pc = 0x80148364;
            }
            0x80148354 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0xE000;
                p.pc = 0x80148364;
            }
            0x8014835C => {
                p.cycles += 2;
                p.r[7] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80148364;
            }
            0x80148364 => {
                p.cycles += 2;
                let b_taken = p.r[5] == 0u32;
                p.r[2] = p.r[7] & 0x7FFF;
                p.pc = if b_taken { 0x80148398 } else { 0x8014836C };
                if b_taken { return; }
            }
            0x8014836C => {
                p.cycles += 5;
                p.r[6] = (p.r16(p.r[4].wrapping_add(0x00000004)) as i16 as i32) as u32;
                                p.r[2] = if (p.r[6] as i32) < 128 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[6].wrapping_add(0u32);
                p.pc = if b_taken { 0x80148388 } else { 0x80148380 };
            }
            0x80148380 => {
                p.cycles += 2;
                p.r[7] = 0u32 | 0x7F;
                p.pc = 0x80148394;
                return;
            }
            0x80148388 => {
                p.cycles += 2;
                let b_taken = (p.r[6] as i32) >= 0;
                p.r[7] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x80148394 } else { 0x80148390 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80148390(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80148390 => {
                p.cycles += 1;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x80148394;
            }
            0x80148394 => {
                p.cycles += 1;
                p.r[2] = p.r[7] & 0x7FFF;
                p.pc = 0x80148398;
            }
            0x80148398 => {
                p.cycles += 4;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE0DC));
                p.r[2] = p.r[2] | p.r[5];
                p.w16(p.r[3].wrapping_add(0x00000180), p.r[2] as u16);
                p.pc = 0x801483A8;
            }
            0x801483A8 => {
                p.cycles += 2;
                let b_taken = p.r[9] != 0u32;
                p.r[2] = p.r[8] & 0x2;
                p.pc = if b_taken { 0x801483C0 } else { 0x801483B0 };
            }
            0x801483B0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[8] & 0x8;
                p.pc = if b_taken { 0x80148474 } else { 0x801483B8 };
                if b_taken { return; }
            }
            0x801483B8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80148428 } else { 0x801483C0 };
            }
            0x801483C0 => {
                p.cycles += 5;
                p.r[3] = (p.r16(p.r[4].wrapping_add(0x0000000A)) as i16 as i32) as u32;
                                p.r[2] = if p.r[3] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                p.pc = if b_taken { 0x80148428 } else { 0x801483D4 };
            }
            0x801483D4 => {
                p.cycles += 7;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(0x00000E00);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00000000));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x801483F0 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0x8000;
                p.pc = 0x80148430;
            }
            0x801483F8 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0x9000;
                p.pc = 0x80148430;
            }
            0x80148400 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0xA000;
                p.pc = 0x80148430;
            }
            0x80148408 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0xB000;
                p.pc = 0x80148430;
            }
            0x80148410 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0xC000;
                p.pc = 0x80148430;
            }
            0x80148418 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0xD000;
                p.pc = 0x80148430;
            }
            0x80148420 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0xE000;
                p.pc = 0x80148430;
            }
            0x80148428 => {
                p.cycles += 2;
                p.r[10] = p.r16(p.r[4].wrapping_add(0x00000006)) as u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80148430;
            }
            0x80148430 => {
                p.cycles += 2;
                let b_taken = p.r[5] == 0u32;
                p.r[2] = p.r[10] & 0x7FFF;
                p.pc = if b_taken { 0x80148464 } else { 0x80148438 };
                if b_taken { return; }
            }
            0x80148438 => {
                p.cycles += 5;
                p.r[6] = (p.r16(p.r[4].wrapping_add(0x00000006)) as i16 as i32) as u32;
                                p.r[2] = if (p.r[6] as i32) < 128 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[6].wrapping_add(0u32);
                p.pc = if b_taken { 0x80148454 } else { 0x8014844C };
            }
            0x8014844C => {
                p.cycles += 2;
                p.r[10] = 0u32 | 0x7F;
                p.pc = 0x80148460;
                return;
            }
            0x80148454 => {
                p.cycles += 2;
                let b_taken = (p.r[6] as i32) >= 0;
                p.r[10] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x80148460 } else { 0x8014845C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014845c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014845C => {
                p.cycles += 1;
                p.r[10] = 0u32.wrapping_add(0u32);
                p.pc = 0x80148460;
            }
            0x80148460 => {
                p.cycles += 1;
                p.r[2] = p.r[10] & 0x7FFF;
                p.pc = 0x80148464;
            }
            0x80148464 => {
                p.cycles += 4;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE0DC));
                p.r[2] = p.r[2] | p.r[5];
                p.w16(p.r[3].wrapping_add(0x00000182), p.r[2] as u16);
                p.pc = 0x80148474;
            }
            0x80148474 => {
                p.cycles += 2;
                let b_taken = p.r[9] != 0u32;
                p.r[2] = p.r[8] & 0x40;
                p.pc = if b_taken { 0x80148484 } else { 0x8014847C };
            }
            0x8014847C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80148498 } else { 0x80148484 };
            }
            0x80148484 => {
                p.cycles += 5;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE0DC));
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                                p.w16(p.r[3].wrapping_add(0x000001B0), p.r[2] as u16);
                p.pc = 0x80148498;
            }
            0x80148498 => {
                p.cycles += 2;
                let b_taken = p.r[9] != 0u32;
                p.r[2] = p.r[8] & 0x80;
                p.pc = if b_taken { 0x801484A8 } else { 0x801484A0 };
            }
            0x801484A0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801484BC } else { 0x801484A8 };
            }
            0x801484A8 => {
                p.cycles += 5;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE0DC));
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000012)) as u32;
                                p.w16(p.r[3].wrapping_add(0x000001B2), p.r[2] as u16);
                p.pc = 0x801484BC;
            }
            0x801484BC => {
                p.cycles += 2;
                let b_taken = p.r[9] != 0u32;
                p.r[2] = p.r[8] & 0x100;
                p.pc = if b_taken { 0x801484CC } else { 0x801484C4 };
            }
            0x801484C4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80148510 } else { 0x801484CC };
            }
            0x801484CC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000014));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801484F4 } else { 0x801484DC };
            }
            0x801484DC => {
                p.cycles += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0DC));
                                p.r[3] = p.r16(p.r[2].wrapping_add(0x000001AA)) as u32;
                p.r[3] = p.r[3] & 0xFFFB;
                p.pc = 0x8014850C;
            }
            0x801484F4 => {
                p.cycles += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0DC));
                                p.r[3] = p.r16(p.r[2].wrapping_add(0x000001AA)) as u32;
                                p.r[3] = p.r[3] | 0x4;
                p.pc = 0x8014850C;
            }
            0x8014850C => {
                p.cycles += 1;
                p.w16(p.r[2].wrapping_add(0x000001AA), p.r[3] as u16);
                p.pc = 0x80148510;
            }
            0x80148510 => {
                p.cycles += 2;
                let b_taken = p.r[9] != 0u32;
                p.r[2] = p.r[8] & 0x200;
                p.pc = if b_taken { 0x80148520 } else { 0x80148518 };
            }
            0x80148518 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80148564 } else { 0x80148520 };
                if b_taken { return; }
            }
            0x80148520 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000018));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80148548 } else { 0x80148530 };
            }
            0x80148530 => {
                p.cycles += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0DC));
                                p.r[3] = p.r16(p.r[2].wrapping_add(0x000001AA)) as u32;
                p.r[3] = p.r[3] & 0xFFFE;
                p.pc = 0x80148560;
                return;
            }
            0x80148548 => {
                p.cycles += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0DC));
                                p.r[3] = p.r16(p.r[2].wrapping_add(0x000001AA)) as u32;
                                p.r[3] = p.r[3] | 0x1;
                p.pc = 0x80148560;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80148560(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80148560 => {
                p.cycles += 1;
                p.w16(p.r[2].wrapping_add(0x000001AA), p.r[3] as u16);
                p.pc = 0x80148564;
            }
            0x80148564 => {
                p.cycles += 2;
                let b_taken = p.r[9] != 0u32;
                p.r[2] = p.r[8] & 0x400;
                p.pc = if b_taken { 0x80148574 } else { 0x8014856C };
            }
            0x8014856C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80148588 } else { 0x80148574 };
            }
            0x80148574 => {
                p.cycles += 5;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE0DC));
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000001C)) as u32;
                                p.w16(p.r[3].wrapping_add(0x000001B4), p.r[2] as u16);
                p.pc = 0x80148588;
            }
            0x80148588 => {
                p.cycles += 2;
                let b_taken = p.r[9] != 0u32;
                p.r[2] = p.r[8] & 0x800;
                p.pc = if b_taken { 0x80148598 } else { 0x80148590 };
            }
            0x80148590 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801485AC } else { 0x80148598 };
            }
            0x80148598 => {
                p.cycles += 5;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE0DC));
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000001E)) as u32;
                                p.w16(p.r[3].wrapping_add(0x000001B6), p.r[2] as u16);
                p.pc = 0x801485AC;
            }
            0x801485AC => {
                p.cycles += 2;
                let b_taken = p.r[9] != 0u32;
                p.r[2] = p.r[8] & 0x1000;
                p.pc = if b_taken { 0x801485BC } else { 0x801485B4 };
            }
            0x801485B4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80148600 } else { 0x801485BC };
            }
            0x801485BC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000020));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801485E4 } else { 0x801485CC };
            }
            0x801485CC => {
                p.cycles += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0DC));
                                p.r[3] = p.r16(p.r[2].wrapping_add(0x000001AA)) as u32;
                p.r[3] = p.r[3] & 0xFFF7;
                p.pc = 0x801485FC;
            }
            0x801485E4 => {
                p.cycles += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0DC));
                                p.r[3] = p.r16(p.r[2].wrapping_add(0x000001AA)) as u32;
                                p.r[3] = p.r[3] | 0x8;
                p.pc = 0x801485FC;
            }
            0x801485FC => {
                p.cycles += 1;
                p.w16(p.r[2].wrapping_add(0x000001AA), p.r[3] as u16);
                p.pc = 0x80148600;
            }
            0x80148600 => {
                p.cycles += 2;
                let b_taken = p.r[9] != 0u32;
                p.r[2] = p.r[8] & 0x2000;
                p.pc = if b_taken { 0x80148610 } else { 0x80148608 };
            }
            0x80148608 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80148654 } else { 0x80148610 };
            }
            0x80148610 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000024));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80148638 } else { 0x80148620 };
            }
            0x80148620 => {
                p.cycles += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0DC));
                                p.r[3] = p.r16(p.r[2].wrapping_add(0x000001AA)) as u32;
                p.r[3] = p.r[3] & 0xFFFD;
                p.pc = 0x80148650;
            }
            0x80148638 => {
                p.cycles += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0DC));
                                p.r[3] = p.r16(p.r[2].wrapping_add(0x000001AA)) as u32;
                                p.r[3] = p.r[3] | 0x2;
                p.pc = 0x80148650;
            }
            0x80148650 => {
                p.cycles += 1;
                p.w16(p.r[2].wrapping_add(0x000001AA), p.r[3] as u16);
                p.pc = 0x80148654;
            }
            0x80148654 => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000010);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80148660(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80148660 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x2544;
                p.pc = 0x80148664;
            }
            0x80148664 => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x00007FE8), 0u32);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFBDC);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80148664 } else { 0x8014867C };
                if p.cycles >= p.next_event { return; }
            }
            0x8014867C => {
                p.cycles += 4;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[28].wrapping_add(0x00000358), p.r[2]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014868C => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[31] = 0x801486A8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x801490B0;
                return;
            }
            0x801486A8 => {
                p.cycles += 3;
                p.r[17] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[17] == 0u32;
                p.pc = if b_taken { 0x80148724 } else { 0x801486B4 };
            }
            0x801486B4 => {
                p.cycles += 2;
                p.r[31] = 0x801486BC;
                p.pc = 0x801491A0;
                return;
            }
            0x801486BC => {
                p.cycles += 3;
                p.r[16] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[16] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80148724 } else { 0x801486C8 };
            }
            0x801486C8 => {
                p.cycles += 11;
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[16].wrapping_add(0x0000000C), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000020), p.r[17]);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[18]);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[2] = 0u32 | 0x100;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0u32 | 0x8;
                p.pc = if b_taken { 0x801486F8 } else { 0x801486F4 };
            }
            0x801486F4 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x20;
                p.pc = 0x801486F8;
            }
            0x801486F8 => {
                p.cycles += 6;
                p.w32(p.r[16].wrapping_add(0x00000010), p.r[2]);
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[7] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[31] = 0x80148710;
                p.r[4] = p.r[16].wrapping_add(0x00000024);
                p.pc = 0x8014DD30;
                return;
            }
            0x80148710 => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[7] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[31] = 0x80148724;
                p.r[4] = p.r[16].wrapping_add(0x00000224);
                p.pc = 0x8014DD30;
                return;
            }
            0x80148724 => {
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
            0x80148740 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[31] = 0x8014875C;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = 0x801490B0;
                return;
            }
            0x8014875C => {
                p.cycles += 3;
                p.r[17] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[17] == 0u32;
                p.pc = if b_taken { 0x8014884C } else { 0x80148768 };
                if b_taken { return; }
            }
            0x80148768 => {
                p.cycles += 2;
                p.r[31] = 0x80148770;
                p.pc = 0x801491A0;
                return;
            }
            0x80148770 => {
                p.cycles += 3;
                p.r[16] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[16] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8014884C } else { 0x8014877C };
                if b_taken { return; }
            }
            0x8014877C => {
                p.cycles += 9;
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x0000000C), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000004), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000020), p.r[17]);
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[7] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[31] = 0x801487A0;
                p.r[4] = p.r[16].wrapping_add(0x00000024);
                p.pc = 0x8014DD30;
                return;
            }
            0x801487A0 => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[7] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[31] = 0x801487B4;
                p.r[4] = p.r[16].wrapping_add(0x00000224);
                p.pc = 0x8014DD30;
                return;
            }
            0x801487B4 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[3] = 0u32.wrapping_add(0u32);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8014880C } else { 0x801487D4 };
                if b_taken { return; }
            }
            0x801487D4 => {
                p.cycles += 1;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801487D8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801487d8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801487D8 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000024)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x801487F0 } else { 0x801487E8 };
            }
            0x801487E8 => {
                p.cycles += 2;
                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[2]);
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x801487F0;
            }
            0x801487F0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000002);
                p.pc = if b_taken { 0x8014880C } else { 0x80148804 };
            }
            0x80148804 => {
                p.cycles += 2;
                let b_taken = p.r[5] == 0u32;
                p.pc = if b_taken { 0x801487D8 } else { 0x8014880C };
                if p.cycles >= p.next_event { return; }
            }
            0x8014880C => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.op_div(p.r[2], p.r[18]);
                let b_taken = p.r[18] != 0u32;
                p.pc = if b_taken { 0x80148824 } else { 0x80148820 };
            }
            0x80148820 => {
                p.cycles += 1;
                p.on_break(0x80148820);
                return;
            }
            0x80148824 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[18] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8014883C } else { 0x80148830 };
            }
            0x80148830 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x8014883C } else { 0x80148838 };
            }
            0x80148838 => {
                p.cycles += 1;
                p.on_break(0x80148838);
                return;
            }
            0x8014883C => {
                p.cycles += 4;
                p.r[2] = p.lo;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x8014884C;
            }
            0x8014884C => {
                p.cycles += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80148868 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80148878;
                p.pc = 0x80149120;
                return;
            }
            0x80148878 => {
                p.cycles += 3;
                p.r[3] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x8014888C } else { 0x80148884 };
            }
            0x80148884 => {
                p.cycles += 2;
                p.w32(p.r[3].wrapping_add(0x0000000C), p.r[2]);
                p.w32(p.r[3].wrapping_add(0x00000004), 0u32);
                p.pc = 0x8014888C;
            }
            0x8014888C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014889C => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[31] = 0x801488B8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x801490B0;
                return;
            }
            0x801488B8 => {
                p.cycles += 3;
                p.r[17] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[17] == 0u32;
                p.pc = if b_taken { 0x80148998 } else { 0x801488C4 };
                if b_taken { return; }
            }
            0x801488C4 => {
                p.cycles += 2;
                p.r[31] = 0x801488CC;
                p.pc = 0x801491A0;
                return;
            }
            0x801488CC => {
                p.cycles += 3;
                p.r[16] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[16] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80148998 } else { 0x801488D8 };
                if b_taken { return; }
            }
            0x801488D8 => {
                p.cycles += 12;
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[16].wrapping_add(0x0000000C), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[18]);
                p.w32(p.r[16].wrapping_add(0x00000020), p.r[17]);
                p.w32(p.r[16].wrapping_add(0x00000018), 0u32);
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[7] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[31] = 0x80148908;
                p.r[4] = p.r[16].wrapping_add(0x00000024);
                p.pc = 0x8014DD30;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80148908(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80148908 => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[7] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[31] = 0x8014891C;
                p.r[4] = p.r[16].wrapping_add(0x00000224);
                p.pc = 0x8014DD30;
                return;
            }
            0x8014891C => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[2] = 0u32 | 0x3;
                let b_taken = p.r[3] != p.r[2];
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80148940 } else { 0x80148930 };
            }
            0x80148930 => {
                p.cycles += 4;
                p.r[2] = 0u32 | 0x7;
                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[2]);
                p.pc = 0x80148998;
            }
            0x80148940 => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[5] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x80148998 } else { 0x80148964 };
            }
            0x80148964 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000024)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[4].wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8014897C } else { 0x80148974 };
            }
            0x80148974 => {
                p.cycles += 2;
                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[2]);
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x8014897C;
            }
            0x8014897C => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000002);
                p.pc = if b_taken { 0x80148998 } else { 0x80148990 };
            }
            0x80148990 => {
                p.cycles += 2;
                let b_taken = p.r[5] == 0u32;
                p.pc = if b_taken { 0x80148964 } else { 0x80148998 };
                if p.cycles >= p.next_event { return; }
            }
            0x80148998 => {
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
            0x801489B4 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.pc = if b_taken { 0x801489E0 } else { 0x801489D8 };
            }
            0x801489D8 => {
                p.cycles += 2;
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.pc = 0x801489FC;
            }
            0x801489E0 => {
                p.cycles += 5;
                p.r[5] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000E20);
                p.r[31] = 0x801489F4;
                p.pc = 0x801388A8;
                return;
            }
            0x801489F4 => {
                p.cycles += 2;
                p.pc = 0x80148B00;
                return;
            }
            0x801489FC => {
                p.cycles += 4;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000014)) as u32;
                p.r[31] = 0x80148A0C;
                p.pc = 0x80149018;
                return;
            }
            0x80148A0C => {
                p.cycles += 3;
                p.r[16] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[16] == 0u32;
                p.pc = if b_taken { 0x80148B00 } else { 0x80148A18 };
                if b_taken { return; }
            }
            0x80148A18 => {
                p.cycles += 24;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000000C));
                                p.r[3] = p.r8(p.r[2].wrapping_add(0x0000000F)) as u32;
                                p.r[3] = p.r[3] >> 2;
                p.r[3] = p.r[3] & 0x1C;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(0x00000012);
                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000004);
                p.r[3] = p.r16(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[4] & 0x3F;
                p.r[2] = p.r[2] << 4;
                p.r[4] = p.r[4] >> 6;
                p.r[3] = p.r[3] >> 7;
                p.r[3] = p.r[3] & 0x3;
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[4]);
                p.w32(p.r[16].wrapping_add(0x00000010), p.r[3]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x10;
                p.pc = if b_taken { 0x80148A7C } else { 0x80148A78 };
            }
            0x80148A78 => {
                p.cycles += 1;
                p.w32(p.r[16].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x80148A7C;
            }
            0x80148A7C => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0u32 | 0x100;
                p.pc = if b_taken { 0x80148A90 } else { 0x80148A8C };
            }
            0x80148A8C => {
                p.cycles += 1;
                p.w32(p.r[16].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x80148A90;
            }
            0x80148A90 => {
                p.cycles += 11;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000014)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000002), p.r[2] as u16);
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[18]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80148ACC } else { 0x80148ABC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80148abc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80148ABC => {
                p.cycles += 4;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[31] = 0x80148ACC;
                p.r[6] = 0u32 | 0x4;
                p.pc = 0x8014889C;
                return;
            }
            0x80148ACC => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[2] = 0u32 | 0x3;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x80148AEC } else { 0x80148ADC };
            }
            0x80148ADC => {
                p.cycles += 4;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[31] = 0x80148AEC;
                p.r[6] = 0u32 | 0x2;
                p.pc = 0x8014889C;
                return;
            }
            0x80148AEC => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x80148B00 } else { 0x80148AFC };
            }
            0x80148AFC => {
                p.cycles += 1;
                p.w16(p.r[16].wrapping_add(0x00000002), 0u32 as u16);
                p.pc = 0x80148B00;
            }
            0x80148B00 => {
                p.cycles += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80148B1C => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.pc = 0x80148B34;
            }
            0x80148B34 => {
                p.cycles += 7;
                p.r[2] = 0x80190000;
                p.r[2] = p.r[2].wrapping_add(0x00007FE8);
                p.r[4] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80148BC0 } else { 0x80148B50 };
            }
            0x80148B50 => {
                p.cycles += 6;
                p.r[5] = p.r32(p.r[4].wrapping_add(0x00000020));
                                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000004));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80148B78 } else { 0x80148B68 };
            }
            0x80148B68 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[2] = 0u32 | 0x3;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x80148B88 } else { 0x80148B78 };
            }
            0x80148B78 => {
                p.cycles += 2;
                p.r[31] = 0x80148B80;
                p.r[16] = p.r[16].wrapping_add(0x00000424);
                p.pc = 0x80148ED8;
                return;
            }
            0x80148B80 => {
                p.cycles += 2;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = 0x80148BC8;
            }
            0x80148B88 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x80148BA8 } else { 0x80148B98 };
            }
            0x80148B98 => {
                p.cycles += 2;
                p.r[31] = 0x80148BA0;
                p.r[16] = p.r[16].wrapping_add(0x00000424);
                p.pc = 0x80148BEC;
                return;
            }
            0x80148BA0 => {
                p.cycles += 2;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = 0x80148BC8;
            }
            0x80148BA8 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x80148BC0 } else { 0x80148BB8 };
            }
            0x80148BB8 => {
                p.cycles += 2;
                p.r[31] = 0x80148BC0;
                p.pc = 0x80148D7C;
                return;
            }
            0x80148BC0 => {
                p.cycles += 2;
                p.r[16] = p.r[16].wrapping_add(0x00000424);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = 0x80148BC8;
            }
            0x80148BC8 => {
                p.cycles += 3;
                p.r[2] = if (p.r[17] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80148B34 } else { 0x80148BD4 };
                if p.cycles >= p.next_event { return; }
            }
            0x80148BD4 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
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

