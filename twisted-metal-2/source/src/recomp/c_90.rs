// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc >= 0x80162018 && v_pc <= 0x80162100 { f_80162018(p); return; }
    if v_pc >= 0x80162108 && v_pc <= 0x801621D4 { f_80162108(p); return; }
    if v_pc >= 0x801621DC && v_pc <= 0x80162318 { f_801621dc(p); return; }
    if v_pc >= 0x80162320 && v_pc <= 0x80162488 { f_80162320(p); return; }
    if v_pc >= 0x80162498 && v_pc <= 0x801625B0 { f_80162498(p); return; }
    p.on_uncompiled();
}

pub fn f_80162018(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80162018 => {
                p.cycles += 4;
                p.r[2] = 0x00020000;
                p.r[2] = p.r[17] & p.r[2];
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[19] << 1;
                p.pc = if b_taken { 0x8016203C } else { 0x80162028 };
            }
            0x80162028 => {
                p.cycles += 5;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE0DC));
                p.r[4] = p.r16(p.r[16].wrapping_add(0x0000003A)) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[4] as u16);
                p.pc = 0x8016203C;
            }
            0x8016203C => {
                p.cycles += 2;
                let b_taken = p.r[18] != 0u32;
                p.r[2] = p.r[19] << 1;
                p.pc = if b_taken { 0x80162054 } else { 0x80162044 };
            }
            0x80162044 => {
                p.cycles += 4;
                p.r[2] = 0x00040000;
                p.r[2] = p.r[17] & p.r[2];
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[19] << 1;
                p.pc = if b_taken { 0x80162068 } else { 0x80162054 };
            }
            0x80162054 => {
                p.cycles += 5;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE0DC));
                p.r[4] = p.r16(p.r[16].wrapping_add(0x0000003C)) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[4] as u16);
                p.pc = 0x80162068;
            }
            0x80162068 => {
                p.cycles += 2;
                let b_taken = p.r[18] != 0u32;
                p.r[2] = 0x00010000;
                p.pc = if b_taken { 0x8016207C } else { 0x80162070 };
            }
            0x80162070 => {
                p.cycles += 3;
                p.r[2] = p.r[17] & p.r[2];
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80162088 } else { 0x8016207C };
            }
            0x8016207C => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[31] = 0x80162088;
                p.r[4] = p.r[19] | 0x7;
                p.pc = 0x80147B30;
                return;
            }
            0x80162088 => {
                p.cycles += 2;
                let b_taken = p.r[18] != 0u32;
                p.r[2] = p.r[17] & 0x1;
                p.pc = if b_taken { 0x801620A0 } else { 0x80162090 };
            }
            0x80162090 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17] & 0x4;
                p.pc = if b_taken { 0x8016215C } else { 0x80162098 };
                if b_taken { return; }
            }
            0x80162098 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80162108 } else { 0x801620A0 };
                if b_taken { return; }
            }
            0x801620A0 => {
                p.cycles += 5;
                p.r[3] = (p.r16(p.r[16].wrapping_add(0x0000000C)) as i16 as i32) as u32;
                                p.r[2] = if p.r[3] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                p.pc = if b_taken { 0x80162108 } else { 0x801620B4 };
                if b_taken { return; }
            }
            0x801620B4 => {
                p.cycles += 7;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(0x000012D8);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00000000));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x801620D0 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0x8000;
                p.pc = 0x80162110;
                return;
            }
            0x801620D8 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0x9000;
                p.pc = 0x80162110;
                return;
            }
            0x801620E0 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0xA000;
                p.pc = 0x80162110;
                return;
            }
            0x801620E8 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0xB000;
                p.pc = 0x80162110;
                return;
            }
            0x801620F0 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0xC000;
                p.pc = 0x80162110;
                return;
            }
            0x801620F8 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0xD000;
                p.pc = 0x80162110;
                return;
            }
            0x80162100 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0xE000;
                p.pc = 0x80162110;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80162108(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80162108 => {
                p.cycles += 2;
                p.r[21] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80162110;
            }
            0x80162110 => {
                p.cycles += 2;
                let b_taken = p.r[5] == 0u32;
                p.r[2] = p.r[21] & 0x7FFF;
                p.pc = if b_taken { 0x80162144 } else { 0x80162118 };
            }
            0x80162118 => {
                p.cycles += 5;
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x00000008)) as i16 as i32) as u32;
                                p.r[2] = if (p.r[4] as i32) < 128 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x80162134 } else { 0x8016212C };
            }
            0x8016212C => {
                p.cycles += 2;
                p.r[21] = 0u32 | 0x7F;
                p.pc = 0x80162140;
            }
            0x80162134 => {
                p.cycles += 2;
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[21] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x80162140 } else { 0x8016213C };
            }
            0x8016213C => {
                p.cycles += 1;
                p.r[21] = 0u32.wrapping_add(0u32);
                p.pc = 0x80162140;
            }
            0x80162140 => {
                p.cycles += 1;
                p.r[2] = p.r[21] & 0x7FFF;
                p.pc = 0x80162144;
            }
            0x80162144 => {
                p.cycles += 6;
                p.r[3] = p.r[19] << 1;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFE0DC));
                p.r[2] = p.r[2] | p.r[5];
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w16(p.r[3].wrapping_add(0x00000000), p.r[2] as u16);
                p.pc = 0x8016215C;
            }
            0x8016215C => {
                p.cycles += 2;
                let b_taken = p.r[18] != 0u32;
                p.r[2] = p.r[17] & 0x2;
                p.pc = if b_taken { 0x80162174 } else { 0x80162164 };
            }
            0x80162164 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17] & 0x8;
                p.pc = if b_taken { 0x80162230 } else { 0x8016216C };
                if b_taken { return; }
            }
            0x8016216C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801621DC } else { 0x80162174 };
                if b_taken { return; }
            }
            0x80162174 => {
                p.cycles += 5;
                p.r[3] = (p.r16(p.r[16].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                                p.r[2] = if p.r[3] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                p.pc = if b_taken { 0x801621DC } else { 0x80162188 };
                if b_taken { return; }
            }
            0x80162188 => {
                p.cycles += 7;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(0x000012F8);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00000000));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x801621A4 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0x8000;
                p.pc = 0x801621E4;
                return;
            }
            0x801621AC => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0x9000;
                p.pc = 0x801621E4;
                return;
            }
            0x801621B4 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0xA000;
                p.pc = 0x801621E4;
                return;
            }
            0x801621BC => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0xB000;
                p.pc = 0x801621E4;
                return;
            }
            0x801621C4 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0xC000;
                p.pc = 0x801621E4;
                return;
            }
            0x801621CC => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0xD000;
                p.pc = 0x801621E4;
                return;
            }
            0x801621D4 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0xE000;
                p.pc = 0x801621E4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801621dc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801621DC => {
                p.cycles += 2;
                p.r[22] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801621E4;
            }
            0x801621E4 => {
                p.cycles += 2;
                let b_taken = p.r[5] == 0u32;
                p.r[2] = p.r[22] & 0x7FFF;
                p.pc = if b_taken { 0x80162218 } else { 0x801621EC };
            }
            0x801621EC => {
                p.cycles += 5;
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x0000000A)) as i16 as i32) as u32;
                                p.r[2] = if (p.r[4] as i32) < 128 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x80162208 } else { 0x80162200 };
            }
            0x80162200 => {
                p.cycles += 2;
                p.r[22] = 0u32 | 0x7F;
                p.pc = 0x80162214;
            }
            0x80162208 => {
                p.cycles += 2;
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[22] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x80162214 } else { 0x80162210 };
            }
            0x80162210 => {
                p.cycles += 1;
                p.r[22] = 0u32.wrapping_add(0u32);
                p.pc = 0x80162214;
            }
            0x80162214 => {
                p.cycles += 1;
                p.r[2] = p.r[22] & 0x7FFF;
                p.pc = 0x80162218;
            }
            0x80162218 => {
                p.cycles += 6;
                p.r[3] = p.r[19] << 1;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFE0DC));
                p.r[2] = p.r[2] | p.r[5];
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w16(p.r[3].wrapping_add(0x00000002), p.r[2] as u16);
                p.pc = 0x80162230;
            }
            0x80162230 => {
                p.cycles += 4;
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.r[2] = if (p.r[20] as i32) < (p.r[23] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80161CF8 } else { 0x80162240 };
                if b_taken { return; }
            }
            0x80162240 => {
                p.cycles += 2;
                let b_taken = p.r[30] != 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x801622A4 } else { 0x80162248 };
            }
            0x80162248 => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x8016228C;
            }
            0x8016225C => {
                p.cycles += 12;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.pc = 0x8016228C;
            }
            0x8016228C => {
                p.cycles += 6;
                                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8016225C } else { 0x801622A4 };
                if p.cycles >= p.next_event { return; }
            }
            0x801622A4 => {
                p.cycles += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[29] = p.r[29].wrapping_add(0x00000050);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801622D8 => {
                p.cycles += 4;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[3] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1;
                p.r[2] = p.r[6] << (p.r[3] & 31);
                p.pc = 0x801622E8;
            }
            0x801622E8 => {
                p.cycles += 3;
                p.r[2] = p.r[4] & p.r[2];
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80162318 } else { 0x801622F4 };
            }
            0x801622F4 => {
                p.cycles += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 24 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[6] << (p.r[3] & 31);
                p.pc = if b_taken { 0x801622E8 } else { 0x80162304 };
                if p.cycles >= p.next_event { return; }
            }
            0x80162304 => {
                p.cycles += 3;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[5] != p.r[2];
                p.r[3] = p.r[5] << 4;
                p.pc = if b_taken { 0x80162320 } else { 0x80162310 };
                if b_taken { return; }
            }
            0x80162310 => {
                p.cycles += 2;
                p.pc = 0x80162364;
                return;
            }
            0x80162318 => {
                p.cycles += 2;
                p.r[5] = p.r[3].wrapping_add(0u32);
                p.pc = 0x80162304;
                if p.cycles >= p.next_event { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80162320(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80162320 => {
                p.cycles += 11;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0DC));
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFE18C));
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.r[2] = p.r[2] << (p.r[5] & 31);
                p.r[2] = p.r[2] & p.r[4];
                p.r[3] = p.r16(p.r[3].wrapping_add(0x0000000C)) as u32;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8016235C } else { 0x8016234C };
            }
            0x8016234C => {
                p.cycles += 2;
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x80162364 } else { 0x80162354 };
            }
            0x80162354 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x80162364;
            }
            0x8016235C => {
                p.cycles += 2;
                p.r[2] = if 0u32 < p.r[3] { 1 } else { 0 };
                p.r[2] = p.r[2] << 1;
                p.pc = 0x80162364;
            }
            0x80162364 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8016236C => {
                p.cycles += 5;
                p.r[7] = p.r[7] & 0xFFFF;
                p.r[5] = p.r[5] & 0xFFFF;
                p.r[2] = p.r[7].wrapping_add(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[8] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x80162384 } else { 0x80162380 };
            }
            0x80162380 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000007);
                p.pc = 0x80162384;
            }
            0x80162384 => {
                p.cycles += 5;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[2] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x801623B4 } else { 0x80162398 };
            }
            0x80162398 => {
                p.cycles += 7;
                p.r[2] = p.r[5].wrapping_add(0xFFFFFFF0);
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x80162398 } else { 0x801623B4 };
                if p.cycles >= p.next_event { return; }
            }
            0x801623B4 => {
                p.cycles += 3;
                p.r[2] = p.r[5] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = 0x2AAA0000;
                p.pc = if b_taken { 0x801623C4 } else { 0x801623C0 };
            }
            0x801623C0 => {
                p.cycles += 1;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801623C4;
            }
            0x801623C4 => {
                p.cycles += 30;
                p.r[4] = p.r[4] | 0xAAAB;
                p.r[2] = p.r[6].wrapping_add(0x0000003C);
                p.r[2] = p.r[2].wrapping_sub(p.r[8]);
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[4] = p.hi;
                p.r[4] = ((p.r[4] as i32) >> 1) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.r[2] = p.r[5] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(0x00000850);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[4] = p.r[4].wrapping_add(0xFFFFFFFB);
                p.r[4] = p.r[4] << 16;
                p.r[2] = ((p.r[4] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x80162444 } else { 0x8016243C };
            }
            0x8016243C => {
                p.cycles += 2;
                p.r[3] = p.r[3] << (p.r[2] & 31);
                p.pc = 0x80162458;
            }
            0x80162444 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80162458 } else { 0x8016244C };
            }
            0x8016244C => {
                p.cycles += 3;
                p.r[3] = p.r[3] & 0xFFFF;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> (p.r[2] & 31)) as u32;
                p.pc = 0x80162458;
            }
            0x80162458 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[3] & 0xFFFF;
                p.pc = j_tgt;
                return;
            }
            0x80162460 => {
                p.cycles += 5;
                p.r[8] = p.r[4].wrapping_add(0u32);
                p.r[9] = p.r[5].wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[3] = 0u32.wrapping_add(0u32);
                p.r[5] = p.r[6] & 0xFFFF;
                p.pc = 0x80162474;
            }
            0x80162474 => {
                p.cycles += 4;
                p.r[2] = ((p.r[5] as i32) >> (p.r[3] & 31)) as u32;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80162488 } else { 0x80162484 };
            }
            0x80162484 => {
                p.cycles += 1;
                p.r[7] = p.r[3].wrapping_add(0u32);
                p.pc = 0x80162488;
            }
            0x80162488 => {
                p.cycles += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80162474 } else { 0x80162498 };
                if !b_taken { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80162498(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80162498 => {
                p.cycles += 12;
                p.r[5] = p.r[7].wrapping_add(0x00000001);
                p.r[5] = p.r[2] << (p.r[5] & 31);
                p.r[2] = p.r[2] << (p.r[7] & 31);
                p.r[5] = p.r[5].wrapping_sub(p.r[2]);
                p.r[4] = p.r[6] & 0xFFFF;
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[6] = p.r[4] << 1;
                p.r[6] = p.r[6].wrapping_add(p.r[4]);
                p.r[6] = p.r[6] << 2;
                p.op_div(p.r[6], p.r[5]);
                let b_taken = p.r[5] != 0u32;
                p.pc = if b_taken { 0x801624CC } else { 0x801624C8 };
            }
            0x801624C8 => {
                p.cycles += 1;
                p.on_break(0x801624C8);
                return;
            }
            0x801624CC => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[5] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x801624E4 } else { 0x801624D8 };
            }
            0x801624D8 => {
                p.cycles += 2;
                let b_taken = p.r[6] != p.r[1];
                p.pc = if b_taken { 0x801624E4 } else { 0x801624E0 };
            }
            0x801624E0 => {
                p.cycles += 1;
                p.on_break(0x801624E0);
                return;
            }
            0x801624E4 => {
                p.cycles += 18;
                p.r[6] = p.lo;
                                p.op_mult(p.r[5], p.r[6]);
                p.r[3] = p.lo;
                p.r[2] = 0x2AAA0000;
                p.r[2] = p.r[2] | 0xAAAB;
                p.op_mult(p.r[3], p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[2] = p.hi;
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[3] = p.r[4] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 9;
                p.op_div(p.r[3], p.r[5]);
                let b_taken = p.r[5] != 0u32;
                p.pc = if b_taken { 0x80162530 } else { 0x8016252C };
            }
            0x8016252C => {
                p.cycles += 1;
                p.on_break(0x8016252C);
                return;
            }
            0x80162530 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[5] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80162548 } else { 0x8016253C };
            }
            0x8016253C => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x80162548 } else { 0x80162544 };
            }
            0x80162544 => {
                p.cycles += 1;
                p.on_break(0x80162544);
                return;
            }
            0x80162548 => {
                p.cycles += 12;
                p.r[3] = p.lo;
                p.r[5] = p.r[8] & 0xFFFF;
                p.r[4] = p.r[7].wrapping_add(0xFFFFFFF4);
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[5] = p.r[5].wrapping_add(p.r[6]);
                p.r[2] = p.r[9] & 0xFFFF;
                p.r[3] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x8016257C } else { 0x80162578 };
            }
            0x80162578 => {
                p.cycles += 1;
                p.r[2] = p.r[3].wrapping_add(0x0000007F);
                p.pc = 0x8016257C;
            }
            0x8016257C => {
                p.cycles += 8;
                p.r[4] = ((p.r[2] as i32) >> 7) as u32;
                p.r[2] = p.r[4] << 7;
                p.r[4] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = if (p.r[3] as i32) < 128 { 1 } else { 0 };
                p.r[2] = p.r[2] ^ 0x1;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                let b_taken = (p.r[5] as i32) < 0;
                p.r[2] = if (p.r[5] as i32) < 128 { 1 } else { 0 };
                p.pc = if b_taken { 0x801625AC } else { 0x8016259C };
            }
            0x8016259C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] << 8;
                p.pc = if b_taken { 0x801625AC } else { 0x801625A4 };
            }
            0x801625A4 => {
                p.cycles += 2;
                p.r[2] = p.r[2] | p.r[4];
                p.pc = 0x801625B0;
            }
            0x801625AC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x801625B0;
            }
            0x801625B0 => {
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

