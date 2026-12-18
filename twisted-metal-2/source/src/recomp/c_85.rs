// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8015A364 {
        if v_pc >= 0x80159274 && v_pc <= 0x801594DC { f_80159274(p); return; }
        if v_pc >= 0x801594E0 && v_pc <= 0x80159730 { f_801594e0(p); return; }
        if v_pc >= 0x80159740 && v_pc <= 0x80159904 { f_80159740(p); return; }
        if v_pc >= 0x80159938 && v_pc <= 0x80159ACC { f_80159938(p); return; }
        if v_pc >= 0x80159AF0 && v_pc <= 0x80159D00 { f_80159af0(p); return; }
        if v_pc >= 0x80159D08 && v_pc <= 0x80159EEC { f_80159d08(p); return; }
        if v_pc >= 0x80159F04 && v_pc <= 0x8015A0B0 { f_80159f04(p); return; }
        if v_pc >= 0x8015A10C && v_pc <= 0x8015A360 { f_8015a10c(p); return; }
    } else {
        if v_pc >= 0x8015A364 && v_pc <= 0x8015A4CC { f_8015a364(p); return; }
        if v_pc >= 0x8015A4D4 && v_pc <= 0x8015A670 { f_8015a4d4(p); return; }
        if v_pc >= 0x8015A730 && v_pc <= 0x8015A9C8 { f_8015a730(p); return; }
        if v_pc >= 0x8015A9E8 && v_pc <= 0x8015ABD4 { f_8015a9e8(p); return; }
        if v_pc >= 0x8015ABD8 && v_pc <= 0x8015AE70 { f_8015abd8(p); return; }
        if v_pc >= 0x8015AE80 && v_pc <= 0x8015B040 { f_8015ae80(p); return; }
        if v_pc >= 0x8015B060 && v_pc <= 0x8015B300 { f_8015b060(p); return; }
        if v_pc >= 0x8015B31C && v_pc <= 0x8015B5B0 { f_8015b31c(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_80159274(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80159274 => {
                p.cycles += 15;
                p.r[3] = p.r[8] & 0xFF;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = 0x801B0000;
                p.r[4] = p.r8(p.r[4].wrapping_add(0x00002D10)) as u32;
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0u32 | 0xA;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x0000539C);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[3] as u16);
                let b_taken = p.r[4] == 0u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80159314 } else { 0x801592B0 };
            }
            0x801592B0 => {
                p.cycles += 1;
                p.r[3] = p.r[5] << 16;
                p.pc = 0x801592B4;
            }
            0x801592B4 => {
                p.cycles += 24;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053B3);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = p.r8(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[3] = p.r[5].wrapping_add(0x00000001);
                p.r[5] = p.r[3].wrapping_add(0u32);
                p.r[4] = p.r[4] & 0x1;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053B3);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1].wrapping_add(0x00000000), p.r[4] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002D10)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.r[3] = p.r[5] << 16;
                p.pc = if b_taken { 0x801592B4 } else { 0x80159314 };
                if p.cycles >= p.next_event { return; }
            }
            0x80159314 => {
                p.cycles += 38;
                p.r[3] = p.r[8] & 0xFF;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0u32 | 0x2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053B3);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1].wrapping_add(0x00000000), p.r[3] as u8);
                p.r[2] = 0x801A0000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00005AE4)) as u32;
                p.r[4] = 0x801A0000;
                p.r[4] = p.r16(p.r[4].wrapping_add(0x00005AEC)) as u32;
                p.r[3] = 0x80200000;
                p.r[3] = p.r16(p.r[3].wrapping_add(0xFFFFAD38)) as u32;
                p.r[2] = p.r[7] | p.r[2];
                p.r[1] = 0x801A0000;
                p.w16(p.r[1].wrapping_add(0x00005AE4), p.r[2] as u16);
                p.r[4] = p.r[6] | p.r[4];
                p.r[1] = 0x801A0000;
                p.w16(p.r[1].wrapping_add(0x00005AEC), p.r[4] as u16);
                p.r[2] = !(0u32 | p.r[2]);
                p.r[3] = p.r[3] & p.r[2];
                p.r[1] = 0x80200000;
                p.w16(p.r[1].wrapping_add(0xFFFFAD38), p.r[3] as u16);
                p.r[2] = 0x80200000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0xFFFFAD40)) as u32;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00002D64)) as u32;
                p.r[4] = !(0u32 | p.r[4]);
                p.r[2] = p.r[2] & p.r[4];
                p.r[1] = 0x80200000;
                p.w16(p.r[1].wrapping_add(0xFFFFAD40), p.r[2] as u16);
                p.r[3] = p.r[3] & 0x4;
                let b_taken = p.r[3] == 0u32;
                p.r[3] = !(0u32 | p.r[7]);
                p.pc = if b_taken { 0x801593DC } else { 0x801593AC };
            }
            0x801593AC => {
                p.cycles += 12;
                p.r[2] = 0x801A0000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00005AF4)) as u32;
                p.r[3] = 0x801A0000;
                p.r[3] = p.r16(p.r[3].wrapping_add(0x00005AFC)) as u32;
                p.r[2] = p.r[7] | p.r[2];
                p.r[1] = 0x801A0000;
                p.w16(p.r[1].wrapping_add(0x00005AF4), p.r[2] as u16);
                p.r[3] = p.r[6] | p.r[3];
                p.r[1] = 0x801A0000;
                p.w16(p.r[1].wrapping_add(0x00005AFC), p.r[3] as u16);
                p.pc = 0x80159408;
            }
            0x801593DC => {
                p.cycles += 11;
                p.r[2] = 0x801A0000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00005AF4)) as u32;
                p.r[4] = 0x801A0000;
                p.r[4] = p.r16(p.r[4].wrapping_add(0x00005AFC)) as u32;
                p.r[2] = p.r[2] & p.r[3];
                p.r[1] = 0x801A0000;
                p.w16(p.r[1].wrapping_add(0x00005AF4), p.r[2] as u16);
                p.r[2] = !(0u32 | p.r[6]);
                p.r[4] = p.r[4] & p.r[2];
                p.r[1] = 0x801A0000;
                p.w16(p.r[1].wrapping_add(0x00005AFC), p.r[4] as u16);
                p.pc = 0x80159408;
            }
            0x80159408 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFF04C));
                                p.w16(p.r[2].wrapping_add(0x00000194), p.r[7] as u16);
                p.w16(p.r[2].wrapping_add(0x00000196), p.r[6] as u16);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                p.pc = j_tgt;
                return;
            }
            0x80159424 => {
                p.cycles += 23;
                p.r[7] = p.r[4].wrapping_add(0u32);
                p.r[4] = p.r[7] & 0xFF;
                p.r[2] = p.r[4] << 4;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005202);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[6] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005380);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r8(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005200);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[5] as u16);
                p.r[2] = if p.r[4] < 0x00000010 { 1 } else { 0 };
                p.r[3] = p.r[3] | 0x3;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005380);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0x00000000), p.r[3] as u8);
                let b_taken = p.r[2] == 0u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.pc = if b_taken { 0x80159490 } else { 0x80159480 };
            }
            0x80159480 => {
                p.cycles += 4;
                p.r[2] = 0u32 | 0x1;
                p.r[8] = p.r[2] << (p.r[4] & 31);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x801594A0;
            }
            0x80159490 => {
                p.cycles += 4;
                p.r[8] = 0u32.wrapping_add(0u32);
                p.r[3] = p.r[4].wrapping_add(0xFFFFFFF0);
                p.r[2] = 0u32 | 0x1;
                p.r[6] = p.r[2] << (p.r[3] & 31);
                p.pc = 0x801594A0;
            }
            0x801594A0 => {
                p.cycles += 15;
                p.r[3] = p.r[7] & 0xFF;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = 0x801B0000;
                p.r[4] = p.r8(p.r[4].wrapping_add(0x00002D10)) as u32;
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0u32 | 0xA;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x0000539C);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[3] as u16);
                let b_taken = p.r[4] == 0u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80159538 } else { 0x801594DC };
                if b_taken { return; }
            }
            0x801594DC => {
                p.cycles += 1;
                p.r[3] = p.r[5] & 0xFFFF;
                p.pc = 0x801594E0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801594e0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801594E0 => {
                p.cycles += 22;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053B3);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r8(p.r[1].wrapping_add(0x00000000)) as u32;
                                p.r[3] = p.r[3] & 0x1;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053B3);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1].wrapping_add(0x00000000), p.r[3] as u8);
                p.r[3] = 0x801B0000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00002D10)) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = p.r[5] & 0xFFFF;
                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[5] & 0xFFFF;
                p.pc = if b_taken { 0x801594E0 } else { 0x80159538 };
                if p.cycles >= p.next_event { return; }
            }
            0x80159538 => {
                p.cycles += 43;
                p.r[3] = p.r[7] & 0xFF;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0u32 | 0x2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053B3);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1].wrapping_add(0x00000000), p.r[3] as u8);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x0000539A);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), 0u32 as u16);
                p.r[3] = 0x801A0000;
                p.r[3] = p.r16(p.r[3].wrapping_add(0x00005AE4)) as u32;
                p.r[4] = 0x801A0000;
                p.r[4] = p.r16(p.r[4].wrapping_add(0x00005AEC)) as u32;
                p.r[5] = 0x80200000;
                p.r[5] = p.r16(p.r[5].wrapping_add(0xFFFFAD38)) as u32;
                p.r[2] = 0x80200000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0xFFFFAD40)) as u32;
                p.r[3] = p.r[8] | p.r[3];
                p.r[1] = 0x801A0000;
                p.w16(p.r[1].wrapping_add(0x00005AE4), p.r[3] as u16);
                p.r[4] = p.r[6] | p.r[4];
                p.r[1] = 0x801A0000;
                p.w16(p.r[1].wrapping_add(0x00005AEC), p.r[4] as u16);
                p.r[3] = !(0u32 | p.r[3]);
                p.r[5] = p.r[5] & p.r[3];
                p.r[1] = 0x80200000;
                p.w16(p.r[1].wrapping_add(0xFFFFAD38), p.r[5] as u16);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFF04C));
                p.r[4] = !(0u32 | p.r[4]);
                p.r[2] = p.r[2] & p.r[4];
                p.r[1] = 0x80200000;
                p.w16(p.r[1].wrapping_add(0xFFFFAD40), p.r[2] as u16);
                p.w16(p.r[3].wrapping_add(0x00000194), p.r[8] as u16);
                p.w16(p.r[3].wrapping_add(0x00000196), p.r[6] as u16);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                p.pc = j_tgt;
                return;
            }
            0x801595E4 => {
                p.cycles += 19;
                p.r[4] = p.r[4] & 0xFF;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053B3);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1].wrapping_add(0x00000000), 0u32 as u8);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFF04C));
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x0000539C);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), 0u32 as u16);
                p.w16(p.r[3].wrapping_add(0x00000194), 0u32 as u16);
                let j_tgt = p.r[31];
                p.w16(p.r[3].wrapping_add(0x00000196), 0u32 as u16);
                p.pc = j_tgt;
                return;
            }
            0x80159630 => {
                p.cycles += 9;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002D52)) as u32;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00002D60)) as u32;
                p.r[4] = 0x801B0000;
                p.r[4] = p.r8(p.r[4].wrapping_add(0x00002D61)) as u32;
                p.r[2] = p.r[2].wrapping_add(0x0000003C);
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[3] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = if b_taken { 0x80159658 } else { 0x80159654 };
            }
            0x80159654 => {
                p.cycles += 1;
                p.r[4] = p.r[4].wrapping_add(0x00000007);
                p.pc = 0x80159658;
            }
            0x80159658 => {
                p.cycles += 4;
                p.r[2] = 0u32 | 0xC;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8015966C } else { 0x80159668 };
            }
            0x80159668 => {
                p.cycles += 1;
                p.on_break(0x80159668);
                return;
            }
            0x8015966C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80159684 } else { 0x80159678 };
            }
            0x80159678 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x80159684 } else { 0x80159680 };
            }
            0x80159680 => {
                p.cycles += 1;
                p.on_break(0x80159680);
                return;
            }
            0x80159684 => {
                p.cycles += 6;
                p.r[6] = p.lo;
                p.r[5] = p.hi;
                p.r[3] = p.r[4] >> 3;
                p.r[2] = if p.r[3] < 0x00000010 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[5] << 4;
                p.pc = if b_taken { 0x801596A0 } else { 0x8015969C };
            }
            0x8015969C => {
                p.cycles += 1;
                p.r[3] = 0u32 | 0xF;
                p.pc = 0x801596A0;
            }
            0x801596A0 => {
                p.cycles += 10;
                p.r[3] = p.r[3] & 0xFFFF;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFF050);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[6].wrapping_add(0xFFFFFFFB);
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x801596D0 } else { 0x801596C8 };
            }
            0x801596C8 => {
                p.cycles += 2;
                p.r[3] = p.r[3] << (p.r[2] & 31);
                p.pc = 0x801596E4;
            }
            0x801596D0 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x801596E4 } else { 0x801596D8 };
            }
            0x801596D8 => {
                p.cycles += 3;
                p.r[3] = p.r[3] & 0xFFFF;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> (p.r[2] & 31)) as u32;
                p.pc = 0x801596E4;
            }
            0x801596E4 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[3] & 0xFFFF;
                p.pc = j_tgt;
                return;
            }
            0x801596EC => {
                p.cycles += 16;
                p.r[7] = p.r[4].wrapping_add(0u32);
                p.r[3] = 0x801B0000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00002D57)) as u32;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002D5C)) as u32;
                p.r[4] = 0x801B0000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00002B1C));
                p.r[3] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[3] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000005)) as u32;
                p.r[5] = p.r[5] & 0xFFFF;
                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80159730 } else { 0x8015972C };
            }
            0x8015972C => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000007);
                p.pc = 0x80159730;
            }
            0x80159730 => {
                p.cycles += 4;
                p.r[5] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[5] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[5].wrapping_add(0u32);
                p.pc = if b_taken { 0x80159748 } else { 0x80159740 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80159740(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80159740 => {
                p.cycles += 2;
                p.r[6] = 0u32 | 0x1;
                p.r[4] = p.r[5].wrapping_add(0xFFFFFFF0);
                p.pc = 0x80159748;
            }
            0x80159748 => {
                p.cycles += 10;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00000004)) as u32;
                p.r[2] = p.r[7].wrapping_add(0x0000003C);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[6].wrapping_add(p.r[2]);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = 0u32 | 0xC;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x80159774 } else { 0x80159770 };
            }
            0x80159770 => {
                p.cycles += 1;
                p.on_break(0x80159770);
                return;
            }
            0x80159774 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8015978C } else { 0x80159780 };
            }
            0x80159780 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x8015978C } else { 0x80159788 };
            }
            0x80159788 => {
                p.cycles += 1;
                p.on_break(0x80159788);
                return;
            }
            0x8015978C => {
                p.cycles += 16;
                p.r[2] = p.lo;
                p.r[3] = p.hi;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFB);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFF050);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x801597D4 } else { 0x801597CC };
            }
            0x801597CC => {
                p.cycles += 2;
                p.r[3] = p.r[3] << (p.r[2] & 31);
                p.pc = 0x801597E8;
            }
            0x801597D4 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x801597E8 } else { 0x801597DC };
            }
            0x801597DC => {
                p.cycles += 3;
                p.r[3] = p.r[3] & 0xFFFF;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> (p.r[2] & 31)) as u32;
                p.pc = 0x801597E8;
            }
            0x801597E8 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[3] & 0xFFFF;
                p.pc = j_tgt;
                return;
            }
            0x801597F0 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[3] = p.r[16] & 0xFF;
                p.r[2] = if p.r[3] < 0x00000018 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[17] = p.r[3] << 3;
                p.pc = if b_taken { 0x801599CC } else { 0x80159814 };
                if b_taken { return; }
            }
            0x80159814 => {
                p.cycles += 30;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[6] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053A8);
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r[3].wrapping_add(0x00002D57);
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053AC);
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000000)) as u32;
                                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D5C), p.r[2] as u8);
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[16] & 0xFF;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002D6A), p.r[2] as u16);
                p.r[2] = p.r[5] << 16;
                p.r[4] = 0x801B0000;
                p.r[4] = p.r8(p.r[4].wrapping_add(0x00002D5C)) as u32;
                p.r[5] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 4;
                let b_taken = (p.r[5] as i32) < 0;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.pc = if b_taken { 0x80159904 } else { 0x8015988C };
            }
            0x8015988C => {
                p.cycles += 13;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00002B1C));
                p.r[2] = p.r[4] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x0000000D)) as u32;
                                p.op_mult(p.r[5], p.r[2]);
                p.r[3] = p.lo;
                                p.r[2] = 0u32 | 0x7F;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801598C4 } else { 0x801598C0 };
            }
            0x801598C0 => {
                p.cycles += 1;
                p.on_break(0x801598C0);
                return;
            }
            0x801598C4 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x801598DC } else { 0x801598D0 };
            }
            0x801598D0 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x801598DC } else { 0x801598D8 };
            }
            0x801598D8 => {
                p.cycles += 1;
                p.on_break(0x801598D8);
                return;
            }
            0x801598DC => {
                p.cycles += 10;
                p.r[3] = p.lo;
                p.r[4] = p.hi;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053A4);
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.pc = 0x80159978;
                return;
            }
            0x80159904 => {
                p.cycles += 13;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00002B1C));
                p.r[2] = p.r[4] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x0000000C)) as u32;
                                p.op_mult(p.r[5], p.r[2]);
                p.r[3] = p.lo;
                                p.r[2] = 0u32 | 0x7F;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8015993C } else { 0x80159938 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80159938(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80159938 => {
                p.cycles += 1;
                p.on_break(0x80159938);
                return;
            }
            0x8015993C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80159954 } else { 0x80159948 };
            }
            0x80159948 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x80159954 } else { 0x80159950 };
            }
            0x80159950 => {
                p.cycles += 1;
                p.on_break(0x80159950);
                return;
            }
            0x80159954 => {
                p.cycles += 9;
                p.r[3] = p.lo;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053A4);
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[3] = p.r[3].wrapping_add(0x0000007F);
                p.pc = 0x80159978;
            }
            0x80159978 => {
                p.cycles += 5;
                p.r[4] = p.r[2] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[3] << 16;
                p.r[31] = 0x8015998C;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x801596EC;
                return;
            }
            0x8015998C => {
                p.cycles += 16;
                p.r[3] = p.r[17] << 1;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005204);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[3] = p.r[16] & 0xFF;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005380);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] | 0x4;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005380);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00000000), p.r[2] as u8);
                p.pc = 0x801599CC;
            }
            0x801599CC => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                p.pc = j_tgt;
                return;
            }
            0x801599E0 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801599E8 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801599F0 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801599F8 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80159A00 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80159A14;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x801599E8;
                return;
            }
            0x80159A14 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x80159A24 => {
                p.cycles += 9;
                p.r[11] = p.r[4].wrapping_add(0u32);
                p.r[8] = p.r[5].wrapping_add(0u32);
                p.r[9] = p.r[6].wrapping_add(0u32);
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[6] = p.r[6] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                let b_taken = p.r[5] == p.r[6];
                p.r[10] = p.r[7].wrapping_add(0u32);
                p.pc = if b_taken { 0x80159BEC } else { 0x80159A48 };
                if b_taken { return; }
            }
            0x80159A48 => {
                p.cycles += 25;
                p.r[3] = p.r[4] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0u32 | 0x1;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053B4);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[3] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053BC);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[8] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053BE);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[9] as u16);
                p.r[2] = p.r[7] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[5].wrapping_sub(p.r[6]);
                let b_taken = (p.r[2] as i32) < 0;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x80159ABC } else { 0x80159AAC };
            }
            0x80159AAC => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[10] << 16;
                p.pc = if b_taken { 0x80159ACC } else { 0x80159AB4 };
            }
            0x80159AB4 => {
                p.cycles += 2;
                p.r[4] = p.r[8] << 16;
                p.pc = 0x80159B6C;
                return;
            }
            0x80159ABC => {
                p.cycles += 4;
                p.r[2] = p.r[6].wrapping_sub(p.r[5]);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[10] << 16;
                p.pc = if b_taken { 0x80159B68 } else { 0x80159ACC };
                if b_taken { return; }
            }
            0x80159ACC => {
                p.cycles += 9;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[3] = p.r[8] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[9] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.op_div(p.r[4], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x80159AF4 } else { 0x80159AF0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80159af0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80159AF0 => {
                p.cycles += 1;
                p.on_break(0x80159AF0);
                return;
            }
            0x80159AF4 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80159B0C } else { 0x80159B00 };
            }
            0x80159B00 => {
                p.cycles += 2;
                let b_taken = p.r[4] != p.r[1];
                p.pc = if b_taken { 0x80159B0C } else { 0x80159B08 };
            }
            0x80159B08 => {
                p.cycles += 1;
                p.on_break(0x80159B08);
                return;
            }
            0x80159B0C => {
                p.cycles += 23;
                p.r[4] = p.lo;
                p.r[3] = p.r[11] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0u32 | 0x1;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053B6);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[3] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053B8);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[4] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053BA);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[4] as u16);
                p.pc = 0x80159BEC;
            }
            0x80159B68 => {
                p.cycles += 1;
                p.r[4] = p.r[8] << 16;
                p.pc = 0x80159B6C;
            }
            0x80159B6C => {
                p.cycles += 9;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[9] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r[10] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[4], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80159B94 } else { 0x80159B90 };
            }
            0x80159B90 => {
                p.cycles += 1;
                p.on_break(0x80159B90);
                return;
            }
            0x80159B94 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80159BAC } else { 0x80159BA0 };
            }
            0x80159BA0 => {
                p.cycles += 2;
                let b_taken = p.r[4] != p.r[1];
                p.pc = if b_taken { 0x80159BAC } else { 0x80159BA8 };
            }
            0x80159BA8 => {
                p.cycles += 1;
                p.on_break(0x80159BA8);
                return;
            }
            0x80159BAC => {
                p.cycles += 16;
                p.r[4] = p.lo;
                p.r[3] = p.r[11] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053B8);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053B6);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[4] as u16);
                p.pc = 0x80159BEC;
            }
            0x80159BEC => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80159BF4 => {
                p.cycles += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[3] = p.r[4] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[5] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053B8);
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[8] = p.r[3] << 3;
                let b_taken = p.r[2] == 0u32;
                p.r[7] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x80159C88 } else { 0x80159C30 };
            }
            0x80159C30 => {
                p.cycles += 13;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053BA);
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00000000)) as u32;
                                p.r[3] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053BA);
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[3] as u16);
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                p.pc = if b_taken { 0x80159FC0 } else { 0x80159C64 };
                if b_taken { return; }
            }
            0x80159C64 => {
                p.cycles += 9;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053B8);
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00000000)) as u32;
                                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053BA);
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[2] as u16);
                p.pc = 0x80159C88;
            }
            0x80159C88 => {
                p.cycles += 19;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053BC);
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053B6);
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053B6);
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[4] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053BC);
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[2] as u16);
                let b_taken = (p.r[4] as i32) <= 0;
                p.pc = if b_taken { 0x80159D00 } else { 0x80159CD4 };
            }
            0x80159CD4 => {
                p.cycles += 9;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053BE);
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x80159D50 } else { 0x80159CF8 };
                if b_taken { return; }
            }
            0x80159CF8 => {
                p.cycles += 2;
                p.pc = 0x80159D30;
                return;
            }
            0x80159D00 => {
                p.cycles += 2;
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[3] = p.r[7] << 16;
                p.pc = if b_taken { 0x80159D54 } else { 0x80159D08 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80159d08(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80159D08 => {
                p.cycles += 10;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053BE);
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[3].wrapping_add(0u32);
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.r[3] = p.r[7] << 16;
                p.pc = if b_taken { 0x80159D54 } else { 0x80159D30 };
            }
            0x80159D30 => {
                p.cycles += 8;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053BC);
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[4] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053B4);
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w16(p.r[1].wrapping_add(0x00000000), 0u32 as u16);
                p.pc = 0x80159D50;
            }
            0x80159D50 => {
                p.cycles += 1;
                p.r[3] = p.r[7] << 16;
                p.pc = 0x80159D54;
            }
            0x80159D54 => {
                p.cycles += 26;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053BC);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002B10));
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D54), p.r[3] as u8);
                p.r[4] = p.r8(p.r[2].wrapping_add(0x00000018)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[4] << 14;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                p.r[4] = 0u32 | 0x3F01;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x80159DC0 } else { 0x80159DBC };
            }
            0x80159DBC => {
                p.cycles += 1;
                p.on_break(0x80159DBC);
                return;
            }
            0x80159DC0 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80159DD8 } else { 0x80159DCC };
            }
            0x80159DCC => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x80159DD8 } else { 0x80159DD4 };
            }
            0x80159DD4 => {
                p.cycles += 1;
                p.on_break(0x80159DD4);
                return;
            }
            0x80159DD8 => {
                p.cycles += 17;
                p.r[2] = p.lo;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00002D5A)) as u32;
                                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002D5D)) as u32;
                p.r[3] = p.lo;
                                                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_divu(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x80159E20 } else { 0x80159E1C };
            }
            0x80159E1C => {
                p.cycles += 1;
                p.on_break(0x80159E1C);
                return;
            }
            0x80159E20 => {
                p.cycles += 7;
                p.r[3] = p.lo;
                p.r[4] = 0x801B0000;
                p.r[4] = p.r8(p.r[4].wrapping_add(0x00002D5E)) as u32;
                                p.r[2] = if p.r[4] < 0x00000040 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.op_mult(p.r[3], p.r[4]);
                p.pc = if b_taken { 0x80159E50 } else { 0x80159E3C };
            }
            0x80159E3C => {
                p.cycles += 5;
                p.r[2] = p.lo;
                                p.r[5] = p.r[3].wrapping_add(0u32);
                p.r[6] = p.r[2] >> 6;
                p.pc = 0x80159E6C;
            }
            0x80159E50 => {
                p.cycles += 7;
                p.r[2] = 0u32 | 0x7F;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                p.r[6] = p.r[3].wrapping_add(0u32);
                p.r[5] = p.r[2] >> 6;
                p.pc = 0x80159E6C;
            }
            0x80159E6C => {
                p.cycles += 6;
                p.r[4] = 0x801B0000;
                p.r[4] = p.r8(p.r[4].wrapping_add(0x00002D5B)) as u32;
                                p.r[2] = if p.r[4] < 0x00000040 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[6] & 0xFFFF;
                p.pc = if b_taken { 0x80159EA8 } else { 0x80159E84 };
            }
            0x80159E84 => {
                p.cycles += 6;
                p.op_mult(p.r[2], p.r[4]);
                p.r[2] = p.lo;
                                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[6] = p.r[2] >> 6;
                p.pc = if b_taken { 0x80159ED4 } else { 0x80159E9C };
            }
            0x80159E9C => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_add(0x0000003F);
                p.r[6] = p.r[2] >> 6;
                p.pc = 0x80159ED4;
            }
            0x80159EA8 => {
                p.cycles += 9;
                p.r[3] = p.r[5] & 0xFFFF;
                p.r[2] = 0u32 | 0x7F;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[5] = p.r[2] >> 6;
                p.pc = if b_taken { 0x80159ED4 } else { 0x80159ECC };
            }
            0x80159ECC => {
                p.cycles += 2;
                p.r[2] = p.r[2].wrapping_add(0x0000003F);
                p.r[5] = p.r[2] >> 6;
                p.pc = 0x80159ED4;
            }
            0x80159ED4 => {
                p.cycles += 6;
                p.r[4] = 0x801B0000;
                p.r[4] = p.r8(p.r[4].wrapping_add(0x00002D55)) as u32;
                                p.r[2] = if p.r[4] < 0x00000040 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[6] & 0xFFFF;
                p.pc = if b_taken { 0x80159F10 } else { 0x80159EEC };
                if b_taken { return; }
            }
            0x80159EEC => {
                p.cycles += 6;
                p.op_mult(p.r[2], p.r[4]);
                p.r[2] = p.lo;
                                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[6] = p.r[2] >> 6;
                p.pc = if b_taken { 0x80159F3C } else { 0x80159F04 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80159f04(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80159F04 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_add(0x0000003F);
                p.r[6] = p.r[2] >> 6;
                p.pc = 0x80159F3C;
            }
            0x80159F10 => {
                p.cycles += 9;
                p.r[3] = p.r[5] & 0xFFFF;
                p.r[2] = 0u32 | 0x7F;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[5] = p.r[2] >> 6;
                p.pc = if b_taken { 0x80159F3C } else { 0x80159F34 };
            }
            0x80159F34 => {
                p.cycles += 2;
                p.r[2] = p.r[2].wrapping_add(0x0000003F);
                p.r[5] = p.r[2] >> 6;
                p.pc = 0x80159F3C;
            }
            0x80159F3C => {
                p.cycles += 5;
                p.r[3] = 0x801B0000;
                p.r[3] = (p.r16(p.r[3].wrapping_add(0xFFFFB93C)) as i16 as i32) as u32;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] != p.r[2];
                p.r[4] = p.r[8] << 16;
                p.pc = if b_taken { 0x80159F70 } else { 0x80159F50 };
            }
            0x80159F50 => {
                p.cycles += 5;
                p.r[3] = p.r[6] & 0xFFFF;
                p.r[2] = p.r[5] & 0xFFFF;
                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80159F6C } else { 0x80159F64 };
            }
            0x80159F64 => {
                p.cycles += 2;
                p.r[5] = p.r[6].wrapping_add(0u32);
                p.pc = 0x80159F70;
            }
            0x80159F6C => {
                p.cycles += 1;
                p.r[6] = p.r[5].wrapping_add(0u32);
                p.pc = 0x80159F70;
            }
            0x80159F70 => {
                p.cycles += 20;
                p.r[4] = ((p.r[4] as i32) >> 15) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005202);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[6] as u16);
                p.r[3] = p.r[7] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005380);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005200);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[5] as u16);
                p.r[2] = p.r[2] | 0x3;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005380);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00000000), p.r[2] as u8);
                p.pc = 0x80159FC0;
            }
            0x80159FC0 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x80159FC8 => {
                p.cycles += 9;
                p.r[11] = p.r[4].wrapping_add(0u32);
                p.r[8] = p.r[5].wrapping_add(0u32);
                p.r[9] = p.r[6].wrapping_add(0u32);
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[6] = p.r[6] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                let b_taken = p.r[5] == p.r[6];
                p.r[10] = p.r[7].wrapping_add(0u32);
                p.pc = if b_taken { 0x8015A190 } else { 0x80159FEC };
                if b_taken { return; }
            }
            0x80159FEC => {
                p.cycles += 25;
                p.r[3] = p.r[4] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0u32 | 0x1;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053C0);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[3] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053C8);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[8] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053CA);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[9] as u16);
                p.r[2] = p.r[7] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[5].wrapping_sub(p.r[6]);
                let b_taken = (p.r[2] as i32) < 0;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x8015A060 } else { 0x8015A050 };
            }
            0x8015A050 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[10] << 16;
                p.pc = if b_taken { 0x8015A070 } else { 0x8015A058 };
            }
            0x8015A058 => {
                p.cycles += 2;
                p.r[4] = p.r[8] << 16;
                p.pc = 0x8015A110;
                return;
            }
            0x8015A060 => {
                p.cycles += 4;
                p.r[2] = p.r[6].wrapping_sub(p.r[5]);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[10] << 16;
                p.pc = if b_taken { 0x8015A10C } else { 0x8015A070 };
                if b_taken { return; }
            }
            0x8015A070 => {
                p.cycles += 9;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[3] = p.r[8] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[9] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.op_div(p.r[4], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x8015A098 } else { 0x8015A094 };
            }
            0x8015A094 => {
                p.cycles += 1;
                p.on_break(0x8015A094);
                return;
            }
            0x8015A098 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8015A0B0 } else { 0x8015A0A4 };
            }
            0x8015A0A4 => {
                p.cycles += 2;
                let b_taken = p.r[4] != p.r[1];
                p.pc = if b_taken { 0x8015A0B0 } else { 0x8015A0AC };
            }
            0x8015A0AC => {
                p.cycles += 1;
                p.on_break(0x8015A0AC);
                return;
            }
            0x8015A0B0 => {
                p.cycles += 23;
                p.r[4] = p.lo;
                p.r[3] = p.r[11] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0u32 | 0x1;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053C2);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[3] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053C4);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[4] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053C6);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[4] as u16);
                p.pc = 0x8015A190;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015a10c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015A10C => {
                p.cycles += 1;
                p.r[4] = p.r[8] << 16;
                p.pc = 0x8015A110;
            }
            0x8015A110 => {
                p.cycles += 9;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[9] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r[10] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[4], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8015A138 } else { 0x8015A134 };
            }
            0x8015A134 => {
                p.cycles += 1;
                p.on_break(0x8015A134);
                return;
            }
            0x8015A138 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8015A150 } else { 0x8015A144 };
            }
            0x8015A144 => {
                p.cycles += 2;
                let b_taken = p.r[4] != p.r[1];
                p.pc = if b_taken { 0x8015A150 } else { 0x8015A14C };
            }
            0x8015A14C => {
                p.cycles += 1;
                p.on_break(0x8015A14C);
                return;
            }
            0x8015A150 => {
                p.cycles += 16;
                p.r[4] = p.lo;
                p.r[3] = p.r[11] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053C4);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053C2);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[4] as u16);
                p.pc = 0x8015A190;
            }
            0x8015A190 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015A198 => {
                p.cycles += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[3] = p.r[4] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[5] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053C4);
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[9] = p.r[3] << 3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x8015A22C } else { 0x8015A1D4 };
            }
            0x8015A1D4 => {
                p.cycles += 13;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053C6);
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00000000)) as u32;
                                p.r[3] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053C6);
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[3] as u16);
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                p.pc = if b_taken { 0x8015A558 } else { 0x8015A208 };
                if b_taken { return; }
            }
            0x8015A208 => {
                p.cycles += 9;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053C4);
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00000000)) as u32;
                                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053C6);
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[2] as u16);
                p.pc = 0x8015A22C;
            }
            0x8015A22C => {
                p.cycles += 19;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053C8);
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053C2);
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053C2);
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[4] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053C8);
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[2] as u16);
                let b_taken = (p.r[4] as i32) <= 0;
                p.pc = if b_taken { 0x8015A2A4 } else { 0x8015A278 };
            }
            0x8015A278 => {
                p.cycles += 9;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053CA);
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x8015A2F4 } else { 0x8015A29C };
            }
            0x8015A29C => {
                p.cycles += 2;
                p.pc = 0x8015A2D4;
            }
            0x8015A2A4 => {
                p.cycles += 2;
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[3] = p.r[8] << 16;
                p.pc = if b_taken { 0x8015A2F8 } else { 0x8015A2AC };
            }
            0x8015A2AC => {
                p.cycles += 10;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053CA);
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[3].wrapping_add(0u32);
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.r[3] = p.r[8] << 16;
                p.pc = if b_taken { 0x8015A2F8 } else { 0x8015A2D4 };
            }
            0x8015A2D4 => {
                p.cycles += 8;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053C8);
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[4] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053C0);
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w16(p.r[1].wrapping_add(0x00000000), 0u32 as u16);
                p.pc = 0x8015A2F4;
            }
            0x8015A2F4 => {
                p.cycles += 1;
                p.r[3] = p.r[8] << 16;
                p.pc = 0x8015A2F8;
            }
            0x8015A2F8 => {
                p.cycles += 26;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053C8);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[7] = p.r8(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002B10));
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D55), p.r[7] as u8);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000018)) as u32;
                p.r[4] = 0x801B0000;
                p.r[4] = p.r8(p.r[4].wrapping_add(0x00002D54)) as u32;
                p.r[2] = p.r[3] << 14;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[4], p.r[2]);
                p.r[2] = p.lo;
                                p.r[4] = 0u32 | 0x3F01;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x8015A364 } else { 0x8015A360 };
                if b_taken { return; }
            }
            0x8015A360 => {
                p.cycles += 1;
                p.on_break(0x8015A360);
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015a364(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015A364 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8015A37C } else { 0x8015A370 };
            }
            0x8015A370 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x8015A37C } else { 0x8015A378 };
            }
            0x8015A378 => {
                p.cycles += 1;
                p.on_break(0x8015A378);
                return;
            }
            0x8015A37C => {
                p.cycles += 17;
                p.r[2] = p.lo;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00002D5A)) as u32;
                                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002D5D)) as u32;
                p.r[3] = p.lo;
                                                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_divu(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x8015A3C4 } else { 0x8015A3C0 };
            }
            0x8015A3C0 => {
                p.cycles += 1;
                p.on_break(0x8015A3C0);
                return;
            }
            0x8015A3C4 => {
                p.cycles += 7;
                p.r[3] = p.lo;
                p.r[4] = 0x801B0000;
                p.r[4] = p.r8(p.r[4].wrapping_add(0x00002D5E)) as u32;
                                p.r[2] = if p.r[4] < 0x00000040 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.op_mult(p.r[3], p.r[4]);
                p.pc = if b_taken { 0x8015A3F4 } else { 0x8015A3E0 };
            }
            0x8015A3E0 => {
                p.cycles += 5;
                p.r[2] = p.lo;
                                p.r[5] = p.r[3].wrapping_add(0u32);
                p.r[6] = p.r[2] >> 6;
                p.pc = 0x8015A410;
            }
            0x8015A3F4 => {
                p.cycles += 7;
                p.r[2] = 0u32 | 0x7F;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                p.r[6] = p.r[3].wrapping_add(0u32);
                p.r[5] = p.r[2] >> 6;
                p.pc = 0x8015A410;
            }
            0x8015A410 => {
                p.cycles += 6;
                p.r[4] = 0x801B0000;
                p.r[4] = p.r8(p.r[4].wrapping_add(0x00002D5B)) as u32;
                                p.r[2] = if p.r[4] < 0x00000040 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[6] & 0xFFFF;
                p.pc = if b_taken { 0x8015A44C } else { 0x8015A428 };
            }
            0x8015A428 => {
                p.cycles += 6;
                p.op_mult(p.r[2], p.r[4]);
                p.r[2] = p.lo;
                                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = p.r[7].wrapping_add(0u32);
                p.pc = if b_taken { 0x8015A444 } else { 0x8015A440 };
            }
            0x8015A440 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x0000003F);
                p.pc = 0x8015A444;
            }
            0x8015A444 => {
                p.cycles += 2;
                p.r[6] = p.r[2] >> 6;
                p.pc = 0x8015A478;
            }
            0x8015A44C => {
                p.cycles += 9;
                p.r[3] = p.r[5] & 0xFFFF;
                p.r[2] = 0u32 | 0x7F;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = p.r[7].wrapping_add(0u32);
                p.pc = if b_taken { 0x8015A474 } else { 0x8015A470 };
            }
            0x8015A470 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x0000003F);
                p.pc = 0x8015A474;
            }
            0x8015A474 => {
                p.cycles += 1;
                p.r[5] = p.r[2] >> 6;
                p.pc = 0x8015A478;
            }
            0x8015A478 => {
                p.cycles += 3;
                p.r[2] = if p.r[4] < 0x00000040 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[6] & 0xFFFF;
                p.pc = if b_taken { 0x8015A4A8 } else { 0x8015A484 };
            }
            0x8015A484 => {
                p.cycles += 6;
                p.op_mult(p.r[2], p.r[4]);
                p.r[2] = p.lo;
                                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[6] = p.r[2] >> 6;
                p.pc = if b_taken { 0x8015A4D4 } else { 0x8015A49C };
                if b_taken { return; }
            }
            0x8015A49C => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_add(0x0000003F);
                p.r[6] = p.r[2] >> 6;
                p.pc = 0x8015A4D4;
                return;
            }
            0x8015A4A8 => {
                p.cycles += 9;
                p.r[3] = p.r[5] & 0xFFFF;
                p.r[2] = 0u32 | 0x7F;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[5] = p.r[2] >> 6;
                p.pc = if b_taken { 0x8015A4D4 } else { 0x8015A4CC };
                if b_taken { return; }
            }
            0x8015A4CC => {
                p.cycles += 2;
                p.r[2] = p.r[2].wrapping_add(0x0000003F);
                p.r[5] = p.r[2] >> 6;
                p.pc = 0x8015A4D4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015a4d4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015A4D4 => {
                p.cycles += 5;
                p.r[3] = 0x801B0000;
                p.r[3] = (p.r16(p.r[3].wrapping_add(0xFFFFB93C)) as i16 as i32) as u32;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] != p.r[2];
                p.r[4] = p.r[9] << 16;
                p.pc = if b_taken { 0x8015A508 } else { 0x8015A4E8 };
            }
            0x8015A4E8 => {
                p.cycles += 5;
                p.r[3] = p.r[6] & 0xFFFF;
                p.r[2] = p.r[5] & 0xFFFF;
                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015A504 } else { 0x8015A4FC };
            }
            0x8015A4FC => {
                p.cycles += 2;
                p.r[5] = p.r[6].wrapping_add(0u32);
                p.pc = 0x8015A508;
            }
            0x8015A504 => {
                p.cycles += 1;
                p.r[6] = p.r[5].wrapping_add(0u32);
                p.pc = 0x8015A508;
            }
            0x8015A508 => {
                p.cycles += 20;
                p.r[4] = ((p.r[4] as i32) >> 15) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005202);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[6] as u16);
                p.r[3] = p.r[8] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005380);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005200);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[5] as u16);
                p.r[2] = p.r[2] | 0x3;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005380);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00000000), p.r[2] as u8);
                p.pc = 0x8015A558;
            }
            0x8015A558 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x8015A560 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.r[31] = 0x8015A57C;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80148290;
                return;
            }
            0x8015A57C => {
                p.cycles += 8;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002D40), 0u32 as u16);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0xFFFFB8CC), 0u32 as u16);
                p.r[5] = 0x801A0000;
                p.r[5] = p.r[5].wrapping_add(0x000058C8);
                p.r[31] = 0x8015A59C;
                p.r[4] = 0u32 | 0x20;
                p.pc = 0x8015D4C4;
                return;
            }
            0x8015A59C => {
                p.cycles += 4;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[3] = 0x801A0000;
                p.r[3] = p.r[3].wrapping_add(0x00005200);
                p.r[2] = p.r[16] & 0xFFFF;
                p.pc = 0x8015A5AC;
            }
            0x8015A5AC => {
                p.cycles += 8;
                p.r[2] = p.r[2] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[2].wrapping_add(0x00000000), 0u32 as u16);
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = p.r[16] & 0xFFFF;
                p.r[2] = if p.r[2] < 0x000000C0 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[16] & 0xFFFF;
                p.pc = if b_taken { 0x8015A5AC } else { 0x8015A5CC };
                if p.cycles >= p.next_event { return; }
            }
            0x8015A5CC => {
                p.cycles += 2;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r[16] & 0xFFFF;
                p.pc = 0x8015A5D4;
            }
            0x8015A5D4 => {
                p.cycles += 9;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005380);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1].wrapping_add(0x00000000), 0u32 as u8);
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = p.r[16] & 0xFFFF;
                p.r[2] = if p.r[2] < 0x00000018 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[16] & 0xFFFF;
                p.pc = if b_taken { 0x8015A5D4 } else { 0x8015A5F8 };
                if p.cycles >= p.next_event { return; }
            }
            0x8015A5F8 => {
                p.cycles += 4;
                p.r[1] = 0x80200000;
                p.w16(p.r[1].wrapping_add(0xFFFFACA8), 0u32 as u16);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r[16] & 0xFFFF;
                p.pc = 0x8015A608;
            }
            0x8015A608 => {
                p.cycles += 9;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(0x00002D70);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1].wrapping_add(0x00000000), 0u32 as u8);
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = p.r[16] & 0xFFFF;
                p.r[2] = if p.r[2] < 0x00000010 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[16] & 0xFFFF;
                p.pc = if b_taken { 0x8015A608 } else { 0x8015A62C };
                if p.cycles >= p.next_event { return; }
            }
            0x8015A62C => {
                p.cycles += 4;
                p.r[4] = p.r[17] & 0xFF;
                p.r[2] = if p.r[4] < 0x00000018 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x18;
                p.pc = if b_taken { 0x8015A64C } else { 0x8015A63C };
            }
            0x8015A63C => {
                p.cycles += 4;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D10), p.r[2] as u8);
                p.pc = 0x8015A654;
            }
            0x8015A64C => {
                p.cycles += 2;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D10), p.r[4] as u8);
                p.pc = 0x8015A654;
            }
            0x8015A654 => {
                p.cycles += 5;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002D10)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8015A84C } else { 0x8015A668 };
                if b_taken { return; }
            }
            0x8015A668 => {
                p.cycles += 2;
                p.r[17] = 0u32 | 0xFF;
                p.r[3] = p.r[16] & 0xFFFF;
                p.pc = 0x8015A670;
            }
            0x8015A670 => {
                p.cycles += 48;
                p.r[5] = p.r[3] << 3;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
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
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053A6);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[3] as u16);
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
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053A0);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), 0u32 as u16);
                p.pc = 0x8015A730;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015a730(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015A730 => {
                p.cycles += 64;
                p.r[3] = 0u32 | 0x40;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053A2);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1].wrapping_add(0x00000000), p.r[3] as u8);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053B4);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053B6);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053B8);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053BA);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053C0);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053C2);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053C4);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053C6);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053C8);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053BC);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), 0u32 as u16);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFF04C));
                p.r[5] = p.r[5] & 0xFFFF;
                p.r[5] = p.r[5] << 1;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.w16(p.r[5].wrapping_add(0x00000000), 0u32 as u16);
                p.w16(p.r[5].wrapping_add(0x00000002), 0u32 as u16);
                p.r[2] = 0u32 | 0x200;
                p.w16(p.r[5].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1000;
                p.w16(p.r[5].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = 0u32 | 0x80FF;
                p.w16(p.r[5].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0u32 | 0x4000;
                p.w16(p.r[5].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002D6A), p.r[16] as u16);
                p.r[31] = 0x8015A830;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x80158B90;
                return;
            }
            0x8015A830 => {
                p.cycles += 7;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00002D10)) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = p.r[16] & 0xFFFF;
                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[16] & 0xFFFF;
                p.pc = if b_taken { 0x8015A670 } else { 0x8015A84C };
                if b_taken { return; }
            }
            0x8015A84C => {
                p.cycles += 28;
                p.r[1] = 0x801A0000;
                p.w16(p.r[1].wrapping_add(0x00005AE4), 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.w16(p.r[1].wrapping_add(0x00005AEC), 0u32 as u16);
                p.r[1] = 0x80200000;
                p.w16(p.r[1].wrapping_add(0xFFFFAD38), 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.w16(p.r[1].wrapping_add(0x00005AF4), 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.w16(p.r[1].wrapping_add(0x00005AFC), 0u32 as u16);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFB040), 0u32);
                p.r[2] = 0u32 | 0x3FFF;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0xFFFFB048), p.r[2] as u16);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0xFFFFB04A), p.r[2] as u16);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFB044), 0u32);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002E04), 0u32 as u8);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0xFFFFB93C), 0u32 as u16);
                p.r[2] = 0u32 | 0x80;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00001CB4), p.r[2] as u16);
                p.r[31] = 0x8015A8BC;
                p.pc = 0x8015AD64;
                return;
            }
            0x8015A8BC => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                p.pc = j_tgt;
                return;
            }
            0x8015A8D0 => {
                p.cycles += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.r[19] = p.r[6].wrapping_add(0u32);
                p.r[16] = p.r[7].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x7F;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D5F), p.r[2] as u8);
                p.r[31] = 0x8015A90C;
                p.r[4] = 0u32 | 0xFF;
                p.pc = 0x80158400;
                return;
            }
            0x8015A90C => {
                p.cycles += 9;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00002D10)) as u32;
                p.r[2] = p.r[2] & 0xFF;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002D6A), p.r[2] as u16);
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[3] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[2] = p.r[16] & 0xFFFF;
                p.pc = if b_taken { 0x8015A944 } else { 0x8015A930 };
            }
            0x8015A930 => {
                p.cycles += 5;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[5] = p.r[17] & 0xFFFF;
                p.r[6] = p.r[18] & 0xFFFF;
                p.r[31] = 0x8015A944;
                p.r[7] = p.r[19] & 0xFFFF;
                p.pc = 0x80159424;
                return;
            }
            0x8015A944 => {
                p.cycles += 7;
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
            0x8015A960 => {
                p.cycles += 8;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002D10)) as u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                let b_taken = p.r[2] == 0u32;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8015A9E8 } else { 0x8015A980 };
                if b_taken { return; }
            }
            0x8015A980 => {
                p.cycles += 2;
                p.r[17] = 0u32 | 0x2;
                p.r[2] = p.r[16] << 16;
                p.pc = 0x8015A988;
            }
            0x8015A988 => {
                p.cycles += 13;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053B3);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != p.r[17];
                p.r[2] = p.r[16].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8015A9C8 } else { 0x8015A9BC };
            }
            0x8015A9BC => {
                p.cycles += 2;
                p.r[31] = 0x8015A9C4;
                p.pc = 0x801595E4;
                return;
            }
            0x8015A9C4 => {
                p.cycles += 1;
                p.r[2] = p.r[16].wrapping_add(0x00000001);
                p.pc = 0x8015A9C8;
            }
            0x8015A9C8 => {
                p.cycles += 8;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[3] = 0x801B0000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00002D10)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[16] << 16;
                p.pc = if b_taken { 0x8015A988 } else { 0x8015A9E8 };
                if !b_taken { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015a9e8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015A9E8 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                p.pc = j_tgt;
                return;
            }
            0x8015A9FC => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r[4] & 0xFFFF;
                p.r[5] = p.r[5] & 0xFFFF;
                p.r[6] = 0u32 | 0x80FF;
                p.r[31] = 0x8015AA18;
                p.r[7] = 0u32 | 0x5FC8;
                p.pc = 0x8015A8D0;
                return;
            }
            0x8015AA18 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x8015AA28 => {
                p.cycles += 23;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[2] = p.r[4] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[8] = p.r[6].wrapping_add(0u32);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[2] = 0u32 | 0xFFC0;
                p.r[4] = p.r[3] << 2;
                p.r[6] = p.r[6].wrapping_add(p.r[2]);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053A6);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[5];
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8015AC68 } else { 0x8015AA84 };
                if b_taken { return; }
            }
            0x8015AA84 => {
                p.cycles += 8;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053AE);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[2] = p.r[8] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8015AC68 } else { 0x8015AAA4 };
                if b_taken { return; }
            }
            0x8015AAA4 => {
                p.cycles += 8;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053AA);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[2] = p.r[7] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8015AC68 } else { 0x8015AAC4 };
                if b_taken { return; }
            }
            0x8015AAC4 => {
                p.cycles += 16;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053AC);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002D57)) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053A4);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[4] = p.r16(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[2] << 4;
                p.r[7] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[6] << 16;
                p.r[5] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[5] as i32) <= 0;
                p.r[2] = p.r[7] & 0xFFFF;
                p.pc = if b_taken { 0x8015AB68 } else { 0x8015AB04 };
            }
            0x8015AB04 => {
                p.cycles += 13;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00002B1C));
                p.r[2] = p.r[2] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x0000000D)) as u32;
                                p.op_mult(p.r[5], p.r[2]);
                p.r[2] = p.lo;
                                p.r[3] = 0u32 | 0x3F;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x8015AB3C } else { 0x8015AB38 };
            }
            0x8015AB38 => {
                p.cycles += 1;
                p.on_break(0x8015AB38);
                return;
            }
            0x8015AB3C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8015AB54 } else { 0x8015AB48 };
            }
            0x8015AB48 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x8015AB54 } else { 0x8015AB50 };
            }
            0x8015AB50 => {
                p.cycles += 1;
                p.on_break(0x8015AB50);
                return;
            }
            0x8015AB54 => {
                p.cycles += 5;
                p.r[2] = p.lo;
                p.r[3] = p.hi;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[5] = p.r[3] << 1;
                p.pc = 0x8015ABD8;
                return;
            }
            0x8015AB68 => {
                p.cycles += 2;
                let b_taken = (p.r[5] as i32) >= 0;
                p.r[3] = p.r[7] & 0xFFFF;
                p.pc = if b_taken { 0x8015ABD4 } else { 0x8015AB70 };
            }
            0x8015AB70 => {
                p.cycles += 12;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002B1C));
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x0000000C)) as u32;
                                p.op_mult(p.r[5], p.r[2]);
                p.r[3] = p.lo;
                                                let b_taken = (p.r[3] as i32) >= 0;
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x8015ABA4 } else { 0x8015ABA0 };
            }
            0x8015ABA0 => {
                p.cycles += 1;
                p.r[2] = p.r[3].wrapping_add(0x0000003F);
                p.pc = 0x8015ABA4;
            }
            0x8015ABA4 => {
                p.cycles += 5;
                p.r[2] = ((p.r[2] as i32) >> 6) as u32;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[2].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x8015ABBC } else { 0x8015ABB8 };
            }
            0x8015ABB8 => {
                p.cycles += 1;
                p.r[2] = p.r[3].wrapping_add(0x0000003F);
                p.pc = 0x8015ABBC;
            }
            0x8015ABBC => {
                p.cycles += 6;
                p.r[2] = ((p.r[2] as i32) >> 6) as u32;
                p.r[2] = p.r[2] << 6;
                p.r[2] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = p.r[2] << 1;
                p.r[5] = p.r[2].wrapping_add(0x0000007F);
                p.pc = 0x8015ABD8;
                return;
            }
            0x8015ABD4 => {
                p.cycles += 1;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015ABD8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015abd8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015ABD8 => {
                p.cycles += 18;
                p.r[3] = p.r[16] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053AC);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002D6A), p.r[16] as u16);
                p.r[4] = p.r[4] & 0xFFFF;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D5C), p.r[2] as u8);
                p.r[31] = 0x8015AC20;
                p.r[5] = p.r[5] & 0xFFFF;
                p.pc = 0x801596EC;
                return;
            }
            0x8015AC20 => {
                p.cycles += 18;
                p.r[4] = p.r[16] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[3] = p.r[4] << 4;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005204);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005380);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r8(p.r[1].wrapping_add(0x00000000)) as u32;
                                p.r[3] = p.r[3] | 0x4;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005380);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0x00000000), p.r[3] as u8);
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x8015AC68;
            }
            0x8015AC68 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x8015AC78 => {
                p.cycles += 18;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[2] = p.r[5].wrapping_add(0u32);
                p.r[18] = p.r[4].wrapping_add(0u32);
                p.r[4] = p.r[2] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[6] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[21] = p.r[2].wrapping_add(0u32);
                p.r[20] = p.r[6].wrapping_add(0u32);
                p.r[31] = 0x8015ACC0;
                p.r[19] = p.r[7].wrapping_add(0u32);
                p.pc = 0x8015D334;
                return;
            }
            0x8015ACC0 => {
                p.cycles += 8;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002D10)) as u32;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002D66), p.r[18] as u16);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8015AD3C } else { 0x8015ACE0 };
            }
            0x8015ACE0 => {
                p.cycles += 1;
                p.r[2] = p.r[19] & 0xFFFF;
                p.pc = 0x8015ACE4;
            }
            0x8015ACE4 => {
                p.cycles += 10;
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
                p.pc = 0x8015AA28;
                return;
            }
            0x8015AD0C => {
                p.cycles += 12;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[17] = p.r[17].wrapping_add(p.r[2]);
                p.r[2] = p.r[16].wrapping_add(0x00000001);
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[3] = 0x801B0000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00002D10)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[19] & 0xFFFF;
                p.pc = if b_taken { 0x8015ACE4 } else { 0x8015AD3C };
                if p.cycles >= p.next_event { return; }
            }
            0x8015AD3C => {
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
            0x8015AD64 => {
                p.cycles += 22;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[2] = 0x801A0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00005878));
                p.r[3] = 0x801A0000;
                p.r[3] = p.r[3].wrapping_add(0x00005880);
                p.r[4] = 0x801B0000;
                p.r[4] = p.r8(p.r[4].wrapping_add(0x00002D10)) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = p.r[2] & 0xF;
                p.r[1] = 0x801A0000;
                p.w32(p.r[1].wrapping_add(0x00005878), p.r[2]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[4] as i32) <= 0;
                p.w32(p.r[2].wrapping_add(0x00000000), 0u32);
                p.pc = if b_taken { 0x8015AE18 } else { 0x8015ADBC };
            }
            0x8015ADBC => {
                p.cycles += 7;
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[8] = 0u32 | 0x1;
                p.r[7] = p.r[4].wrapping_add(0u32);
                p.r[4] = 0x801A0000;
                p.r[4] = p.r[4].wrapping_add(0x0000539E);
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFFF04C));
                p.pc = 0x8015ADD8;
            }
            0x8015ADD8 => {
                p.cycles += 8;
                                p.r[2] = p.r16(p.r[5].wrapping_add(0x0000000C)) as u32;
                                p.w16(p.r[4].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000034);
                p.pc = if b_taken { 0x8015AE08 } else { 0x8015ADF8 };
            }
            0x8015ADF8 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[2] = p.r[8] << (p.r[16] & 31);
                p.r[2] = p.r[2] | p.r[3];
                p.w32(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x8015AE08;
            }
            0x8015AE08 => {
                p.cycles += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x8015ADD8 } else { 0x8015AE18 };
                if p.cycles >= p.next_event { return; }
            }
            0x8015AE18 => {
                p.cycles += 5;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002E04)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8015AED4 } else { 0x8015AE2C };
                if b_taken { return; }
            }
            0x8015AE2C => {
                p.cycles += 3;
                p.r[18] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[3] = 0x801A0000;
                p.r[3] = p.r[3].wrapping_add(0x00005880);
                p.pc = 0x8015AE38;
            }
            0x8015AE38 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[18] = p.r[18] & p.r[2];
                p.r[2] = if (p.r[16] as i32) < 15 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8015AE38 } else { 0x8015AE50 };
                if p.cycles >= p.next_event { return; }
            }
            0x8015AE50 => {
                p.cycles += 5;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002D10)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8015AED0 } else { 0x8015AE64 };
                if b_taken { return; }
            }
            0x8015AE64 => {
                p.cycles += 3;
                p.r[20] = 0u32 | 0x1;
                p.r[19] = 0u32 | 0x2;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015AE70;
            }
            0x8015AE70 => {
                p.cycles += 4;
                p.r[2] = p.r[20] << (p.r[16] & 31);
                p.r[2] = p.r[18] & p.r[2];
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015AEB8 } else { 0x8015AE80 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015ae80(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015AE80 => {
                p.cycles += 7;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053B3);
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != p.r[19];
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8015AEA8 } else { 0x8015AE9C };
            }
            0x8015AE9C => {
                p.cycles += 3;
                p.r[5] = 0x00FF0000;
                p.r[31] = 0x8015AEA8;
                p.r[5] = p.r[5] | 0xFFFF;
                p.pc = 0x8015D518;
                return;
            }
            0x8015AEA8 => {
                p.cycles += 4;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053B3);
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w8(p.r[1].wrapping_add(0x00000000), 0u32 as u8);
                p.pc = 0x8015AEB8;
            }
            0x8015AEB8 => {
                p.cycles += 6;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002D10)) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000034);
                p.pc = if b_taken { 0x8015AE70 } else { 0x8015AED0 };
                if b_taken { return; }
            }
            0x8015AED0 => {
                p.cycles += 1;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015AED4;
            }
            0x8015AED4 => {
                p.cycles += 17;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.r[2] = 0x80200000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0xFFFFAD38)) as u32;
                p.r[3] = 0x801A0000;
                p.r[3] = p.r16(p.r[3].wrapping_add(0x00005AE4)) as u32;
                p.r[4] = 0x80200000;
                p.r[4] = p.r16(p.r[4].wrapping_add(0xFFFFAD40)) as u32;
                p.r[5] = 0x801A0000;
                p.r[5] = p.r16(p.r[5].wrapping_add(0x00005AEC)) as u32;
                p.r[2] = !(0u32 | p.r[2]);
                p.r[3] = p.r[3] & p.r[2];
                p.r[1] = 0x801A0000;
                p.w16(p.r[1].wrapping_add(0x00005AE4), p.r[3] as u16);
                p.r[4] = !(0u32 | p.r[4]);
                p.r[5] = p.r[5] & p.r[4];
                p.r[1] = 0x801A0000;
                p.w16(p.r[1].wrapping_add(0x00005AEC), p.r[5] as u16);
                p.pc = 0x8015AF18;
            }
            0x8015AF18 => {
                p.cycles += 7;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053B4);
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015AF3C } else { 0x8015AF34 };
            }
            0x8015AF34 => {
                p.cycles += 2;
                p.r[31] = 0x8015AF3C;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80159BF4;
                return;
            }
            0x8015AF3C => {
                p.cycles += 7;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053C0);
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000034);
                p.pc = if b_taken { 0x8015AF60 } else { 0x8015AF58 };
            }
            0x8015AF58 => {
                p.cycles += 2;
                p.r[31] = 0x8015AF60;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8015A198;
                return;
            }
            0x8015AF60 => {
                p.cycles += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < 24 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8015AF18 } else { 0x8015AF70 };
                if p.cycles >= p.next_event { return; }
            }
            0x8015AF70 => {
                p.cycles += 8;
                p.r[5] = 0x801A0000;
                p.r[5] = p.r[5].wrapping_add(0x00005380);
                p.r[2] = 0x801A0000;
                p.r[2] = p.r[2].wrapping_add(0x00005200);
                p.r[9] = p.r[2].wrapping_add(0x0000000A);
                p.r[8] = p.r[2].wrapping_add(0x00000008);
                p.r[7] = p.r[2].wrapping_add(0x00000002);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8015AF90;
            }
            0x8015AF90 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015AFC4 } else { 0x8015AFA4 };
            }
            0x8015AFA4 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFF04C));
                p.r[3] = p.r16(p.r[6].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.w16(p.r[2].wrapping_add(0x00000000), p.r[3] as u16);
                p.r[3] = p.r16(p.r[7].wrapping_add(0x00000000)) as u32;
                                p.w16(p.r[2].wrapping_add(0x00000002), p.r[3] as u16);
                p.pc = 0x8015AFC4;
            }
            0x8015AFC4 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] & 0x4;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015AFF8 } else { 0x8015AFD8 };
            }
            0x8015AFD8 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFF04C));
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005204);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.w16(p.r[2].wrapping_add(0x00000004), p.r[3] as u16);
                p.pc = 0x8015AFF8;
            }
            0x8015AFF8 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] & 0x8;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015B02C } else { 0x8015B00C };
            }
            0x8015B00C => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFF04C));
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005206);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.w16(p.r[2].wrapping_add(0x00000006), p.r[3] as u16);
                p.pc = 0x8015B02C;
            }
            0x8015B02C => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] & 0x10;
                let b_taken = p.r[2] == 0u32;
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x8015B060 } else { 0x8015B040 };
                if b_taken { return; }
            }
            0x8015B040 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFF04C));
                p.r[3] = p.r16(p.r[8].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[3] as u16);
                p.r[3] = p.r16(p.r[9].wrapping_add(0x00000000)) as u32;
                                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[3] as u16);
                p.pc = 0x8015B060;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015b060(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015B060 => {
                p.cycles += 10;
                p.w8(p.r[5].wrapping_add(0x00000000), 0u32 as u8);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[9] = p.r[9].wrapping_add(0x00000010);
                p.r[8] = p.r[8].wrapping_add(0x00000010);
                p.r[4] = p.r[4].wrapping_add(0x00000010);
                p.r[2] = 0x801A0000;
                p.r[2] = p.r[2].wrapping_add(0x00005398);
                p.r[2] = if (p.r[5] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x8015AF90 } else { 0x8015B088 };
                if b_taken { return; }
            }
            0x8015B088 => {
                p.cycles += 36;
                p.r[8] = 0x80200000;
                p.r[8] = p.r16(p.r[8].wrapping_add(0xFFFFAD38)) as u32;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFF04C));
                p.r[3] = 0x80200000;
                p.r[3] = p.r16(p.r[3].wrapping_add(0xFFFFAD40)) as u32;
                p.r[4] = 0x801A0000;
                p.r[4] = p.r16(p.r[4].wrapping_add(0x00005AE4)) as u32;
                p.r[5] = 0x801A0000;
                p.r[5] = p.r16(p.r[5].wrapping_add(0x00005AEC)) as u32;
                p.r[6] = 0x801A0000;
                p.r[6] = p.r16(p.r[6].wrapping_add(0x00005AF4)) as u32;
                p.r[7] = 0x801A0000;
                p.r[7] = p.r16(p.r[7].wrapping_add(0x00005AFC)) as u32;
                p.r[1] = 0x80200000;
                p.w16(p.r[1].wrapping_add(0xFFFFAD38), 0u32 as u16);
                p.r[1] = 0x80200000;
                p.w16(p.r[1].wrapping_add(0xFFFFAD40), 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.w16(p.r[1].wrapping_add(0x00005AE4), 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.w16(p.r[1].wrapping_add(0x00005AEC), 0u32 as u16);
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
                p.pc = j_tgt;
                return;
            }
            0x8015B118 => {
                p.cycles += 27;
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
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.r[18] = 0u32.wrapping_add(0u32);
                p.r[5] = p.r[5] << 16;
                p.r[17] = ((p.r[5] as i32) >> 16) as u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[2] = p.r[6] << 16;
                p.r[16] = ((p.r[2] as i32) >> 16) as u32;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[20] = p.r[3].wrapping_add(0u32);
                p.w16(p.r[29].wrapping_add(0x00000110), p.r[6] as u16);
                p.r[22] = p.r[7].wrapping_add(0u32);
                p.r[21] = p.r16(p.r[29].wrapping_add(0x00000150)) as u32;
                p.r[30] = p.r16(p.r[29].wrapping_add(0x00000154)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[31] = 0x8015B184;
                p.r[19] = ((p.r[3] as i32) >> 16) as u32;
                p.pc = 0x8015D334;
                return;
            }
            0x8015B184 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8015B5B4 } else { 0x8015B18C };
                if b_taken { return; }
            }
            0x8015B18C => {
                p.cycles += 35;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00001DE0));
                p.r[23] = 0x801B0000;
                p.r[23] = p.r[23].wrapping_add(0x00002D66);
                p.w16(p.r[23].wrapping_add(0x00000000), p.r[20] as u16);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D52), p.r[22] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D53), 0u32 as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D54), p.r[21] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D55), p.r[30] as u8);
                p.r[2] = p.r[16] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D5A), p.r[3] as u8);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000004)) as u32;
                                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D5B), p.r[3] as u8);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00002B10));
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D50), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002D57)) as u32;
                p.r[3] = p.r16(p.r[3].wrapping_add(0x00000012)) as u32;
                                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8015B5B4 } else { 0x8015B218 };
                if b_taken { return; }
            }
            0x8015B218 => {
                p.cycles += 2;
                let b_taken = p.r[21] != 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000090);
                p.pc = if b_taken { 0x8015B23C } else { 0x8015B220 };
            }
            0x8015B220 => {
                p.cycles += 5;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8015B234;
                p.r[7] = p.r[22] & 0xFFFF;
                p.pc = 0x8015B5E4;
                return;
            }
            0x8015B234 => {
                p.cycles += 2;
                p.r[18] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8015B5B0;
                return;
            }
            0x8015B23C => {
                p.cycles += 2;
                p.r[31] = 0x8015B244;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x80158C6C;
                return;
            }
            0x8015B244 => {
                p.cycles += 5;
                p.r[19] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r[19] & 0xFF;
                p.r[2] = if p.r[18] < p.r[2] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8015B5B0 } else { 0x8015B258 };
                if b_taken { return; }
            }
            0x8015B258 => {
                p.cycles += 2;
                p.r[16] = p.r[23].wrapping_add(0x00000002);
                p.r[3] = p.r[17] & 0xFF;
                p.pc = 0x8015B260;
            }
            0x8015B260 => {
                p.cycles += 40;
                p.r[2] = p.r[29].wrapping_add(p.r[3]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000010)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = p.r[29].wrapping_add(p.r[3]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000090)) as u32;
                p.r[2] = p.r8(p.r[16].wrapping_add(0xFFFFFFEF)) as u32;
                p.w8(p.r[16].wrapping_add(0xFFFFFFF4), p.r[3] as u8);
                p.r[3] = p.r8(p.r[16].wrapping_add(0xFFFFFFF4)) as u32;
                p.r[2] = p.r[2] << 4;
                p.r[4] = 0x801B0000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00002B1C));
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000000)) as u32;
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
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8015B300;
                p.w8(p.r[16].wrapping_add(0xFFFFFFFB), p.r[2] as u8);
                p.pc = 0x80158400;
                return;
            }
            0x8015B300 => {
                p.cycles += 7;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00002D10)) as u32;
                p.r[2] = p.r[2] & 0xFF;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[3] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.w16(p.r[16].wrapping_add(0x00000002), p.r[2] as u16);
                p.pc = if b_taken { 0x8015B594 } else { 0x8015B31C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015b31c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015B31C => {
                p.cycles += 48;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0u32 | 0x1;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053B3);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1].wrapping_add(0x00000000), p.r[3] as u8);
                p.r[3] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x0000539A);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), 0u32 as u16);
                p.r[3] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053A6);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[20] as u16);
                p.r[3] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[4] = p.r8(p.r[16].wrapping_add(0xFFFFFFE9)) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053AE);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[4] as u16);
                p.r[3] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[4] = p.r8(p.r[16].wrapping_add(0xFFFFFFEF)) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.pc = 0x8015B3DC;
            }
            0x8015B3DC => {
                p.cycles += 22;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053A8);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[4] as u16);
                p.r[3] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000110)) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053AA);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[8] as u16);
                p.r[2] = p.r[20] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = 0u32 | 0x21;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x8015B460 } else { 0x8015B434 };
            }
            0x8015B434 => {
                p.cycles += 11;
                p.r[3] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053A0);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[21] as u16);
                p.pc = 0x8015B460;
            }
            0x8015B460 => {
                p.cycles += 48;
                p.r[3] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053A2);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1].wrapping_add(0x00000000), p.r[30] as u8);
                p.r[3] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[4] = p.r8(p.r[16].wrapping_add(0xFFFFFFF4)) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053AC);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[4] as u16);
                p.r[3] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053A4);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[22] as u16);
                p.r[3] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[4] = p.r8(p.r[16].wrapping_add(0xFFFFFFF7)) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053B0);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[4] as u16);
                p.r[3] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.pc = 0x8015B520;
            }
            0x8015B520 => {
                p.cycles += 9;
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005398);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[4] as u16);
                p.r[31] = 0x8015B544;
                p.pc = 0x80158D1C;
                return;
            }
            0x8015B544 => {
                p.cycles += 4;
                p.r[3] = (p.r16(p.r[16].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[2] = 0u32 | 0xFF;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x8015B568 } else { 0x8015B554 };
            }
            0x8015B554 => {
                p.cycles += 3;
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[31] = 0x8015B560;
                p.pc = 0x80158F54;
                return;
            }
            0x8015B560 => {
                p.cycles += 2;
                p.pc = 0x8015B57C;
            }
            0x8015B568 => {
                p.cycles += 2;
                p.r[31] = 0x8015B570;
                p.pc = 0x80159630;
                return;
            }
            0x8015B570 => {
                p.cycles += 3;
                p.r[4] = p.r[19] & 0xFF;
                p.r[31] = 0x8015B57C;
                p.r[5] = p.r[2] & 0xFFFF;
                p.pc = 0x801586A4;
                return;
            }
            0x8015B57C => {
                p.cycles += 6;
                p.r[3] = 0x801B0000;
                p.r[3] = (p.r16(p.r[3].wrapping_add(0x00002D6A)) as i16 as i32) as u32;
                p.r[2] = 0u32 | 0x1;
                p.r[2] = p.r[2] << (p.r[3] & 31);
                p.r[18] = p.r[18] | p.r[2];
                p.pc = 0x8015B598;
            }
            0x8015B594 => {
                p.cycles += 1;
                p.r[18] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8015B598;
            }
            0x8015B598 => {
                p.cycles += 6;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = p.r[17] & 0xFF;
                p.r[3] = p.r[19] & 0xFF;
                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[17] & 0xFF;
                p.pc = if b_taken { 0x8015B260 } else { 0x8015B5B0 };
                if b_taken { return; }
            }
            0x8015B5B0 => {
                p.cycles += 1;
                p.r[2] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8015B5B4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

