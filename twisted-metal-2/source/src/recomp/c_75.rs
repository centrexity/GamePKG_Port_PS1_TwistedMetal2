// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc >= 0x80162010 && v_pc <= 0x80162118 { f_80162010(p); return; }
    if v_pc >= 0x8016212C && v_pc <= 0x80162214 { f_8016212c(p); return; }
    if v_pc >= 0x80162218 && v_pc <= 0x801623C0 { f_80162218(p); return; }
    if v_pc >= 0x801623C4 && v_pc <= 0x801625A4 { f_801623c4(p); return; }
    if v_pc >= 0x801625AC && v_pc <= 0x801625B0 { f_801625ac(p); return; }
    p.on_uncompiled();
}

pub fn f_80162010(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80162010 => {
                cyc += 2;
                let b_taken = p.r[18] != 0u32;
                p.r[2] = p.r[19] << 1;
                cur_pc = if b_taken { 0x80162028 } else { 0x80162018 };
            }
            0x80162018 => {
                cyc += 4;
                p.r[2] = 0x00020000;
                p.r[2] = p.r[17] & p.r[2];
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[19] << 1;
                cur_pc = if b_taken { 0x8016203C } else { 0x80162028 };
            }
            0x80162028 => {
                cyc += 5;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F837];
                p.r[4] = p.r16(p.r[16].wrapping_add(0x0000003A)) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[4] as u16);
                cur_pc = 0x8016203C;
            }
            0x8016203C => {
                cyc += 2;
                let b_taken = p.r[18] != 0u32;
                p.r[2] = p.r[19] << 1;
                cur_pc = if b_taken { 0x80162054 } else { 0x80162044 };
            }
            0x80162044 => {
                cyc += 4;
                p.r[2] = 0x00040000;
                p.r[2] = p.r[17] & p.r[2];
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[19] << 1;
                cur_pc = if b_taken { 0x80162068 } else { 0x80162054 };
            }
            0x80162054 => {
                cyc += 5;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F837];
                p.r[4] = p.r16(p.r[16].wrapping_add(0x0000003C)) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[4] as u16);
                cur_pc = 0x80162068;
            }
            0x80162068 => {
                cyc += 2;
                let b_taken = p.r[18] != 0u32;
                p.r[2] = 0x00010000;
                cur_pc = if b_taken { 0x8016207C } else { 0x80162070 };
            }
            0x80162070 => {
                cyc += 3;
                p.r[2] = p.r[17] & p.r[2];
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80162088 } else { 0x8016207C };
            }
            0x8016207C => {
                cyc += 3;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[31] = 0x80162088;
                p.r[4] = p.r[19] | 0x7;
                p.cycles = cyc; p.pc = 0x80147B30; return;
            }
            0x80162088 => {
                cyc += 2;
                let b_taken = p.r[18] != 0u32;
                p.r[2] = p.r[17] & 0x1;
                cur_pc = if b_taken { 0x801620A0 } else { 0x80162090 };
            }
            0x80162090 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17] & 0x4;
                if b_taken { p.cycles = cyc; p.pc = 0x8016215C; return; }
                cur_pc = 0x80162098;
            }
            0x80162098 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80162108 } else { 0x801620A0 };
            }
            0x801620A0 => {
                cyc += 5;
                p.r[3] = (p.r16(p.r[16].wrapping_add(0x0000000C)) as i16 as i32) as u32;
                                p.r[2] = if p.r[3] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                cur_pc = if b_taken { 0x80162108 } else { 0x801620B4 };
            }
            0x801620B4 => {
                cyc += 7;
                p.r[1] = 0x800D0000;
                p.r[1] = 0x800D12D8;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1]);
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801620D0 => {
                cyc += 2;
                p.r[5] = 0x00008000;
                cur_pc = 0x80162110;
            }
            0x801620D8 => {
                cyc += 2;
                p.r[5] = 0x00009000;
                cur_pc = 0x80162110;
            }
            0x801620E0 => {
                cyc += 2;
                p.r[5] = 0x0000A000;
                cur_pc = 0x80162110;
            }
            0x801620E8 => {
                cyc += 2;
                p.r[5] = 0x0000B000;
                cur_pc = 0x80162110;
            }
            0x801620F0 => {
                cyc += 2;
                p.r[5] = 0x0000C000;
                cur_pc = 0x80162110;
            }
            0x801620F8 => {
                cyc += 2;
                p.r[5] = 0x0000D000;
                cur_pc = 0x80162110;
            }
            0x80162100 => {
                cyc += 2;
                p.r[5] = 0x0000E000;
                cur_pc = 0x80162110;
            }
            0x80162108 => {
                cyc += 2;
                p.r[21] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                p.r[5] = 0x00000000;
                cur_pc = 0x80162110;
            }
            0x80162110 => {
                cyc += 2;
                let b_taken = p.r[5] == 0u32;
                p.r[2] = p.r[21] & 0x7FFF;
                if b_taken { p.cycles = cyc; p.pc = 0x80162144; return; }
                cur_pc = 0x80162118;
            }
            0x80162118 => {
                cyc += 5;
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x00000008)) as i16 as i32) as u32;
                                p.r[2] = if (p.r[4] as i32) < 128 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[4];
                p.cycles = cyc; p.pc = if b_taken { 0x80162134 } else { 0x8016212C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8016212c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8016212C => {
                cyc += 2;
                p.r[21] = 0x0000007F;
                cur_pc = 0x80162140;
            }
            0x80162134 => {
                cyc += 2;
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[21] = p.r[3];
                cur_pc = if b_taken { 0x80162140 } else { 0x8016213C };
            }
            0x8016213C => {
                cyc += 1;
                p.r[21] = 0x00000000;
                cur_pc = 0x80162140;
            }
            0x80162140 => {
                cyc += 1;
                p.r[2] = p.r[21] & 0x7FFF;
                cur_pc = 0x80162144;
            }
            0x80162144 => {
                cyc += 6;
                p.r[3] = p.r[19] << 1;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F837];
                p.r[2] = p.r[2] | p.r[5];
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w16(p.r[3], p.r[2] as u16);
                cur_pc = 0x8016215C;
            }
            0x8016215C => {
                cyc += 2;
                let b_taken = p.r[18] != 0u32;
                p.r[2] = p.r[17] & 0x2;
                cur_pc = if b_taken { 0x80162174 } else { 0x80162164 };
            }
            0x80162164 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17] & 0x8;
                if b_taken { p.cycles = cyc; p.pc = 0x80162230; return; }
                cur_pc = 0x8016216C;
            }
            0x8016216C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801621DC } else { 0x80162174 };
            }
            0x80162174 => {
                cyc += 5;
                p.r[3] = (p.r16(p.r[16].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                                p.r[2] = if p.r[3] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                cur_pc = if b_taken { 0x801621DC } else { 0x80162188 };
            }
            0x80162188 => {
                cyc += 7;
                p.r[1] = 0x800D0000;
                p.r[1] = 0x800D12F8;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1]);
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801621A4 => {
                cyc += 2;
                p.r[5] = 0x00008000;
                cur_pc = 0x801621E4;
            }
            0x801621AC => {
                cyc += 2;
                p.r[5] = 0x00009000;
                cur_pc = 0x801621E4;
            }
            0x801621B4 => {
                cyc += 2;
                p.r[5] = 0x0000A000;
                cur_pc = 0x801621E4;
            }
            0x801621BC => {
                cyc += 2;
                p.r[5] = 0x0000B000;
                cur_pc = 0x801621E4;
            }
            0x801621C4 => {
                cyc += 2;
                p.r[5] = 0x0000C000;
                cur_pc = 0x801621E4;
            }
            0x801621CC => {
                cyc += 2;
                p.r[5] = 0x0000D000;
                cur_pc = 0x801621E4;
            }
            0x801621D4 => {
                cyc += 2;
                p.r[5] = 0x0000E000;
                cur_pc = 0x801621E4;
            }
            0x801621DC => {
                cyc += 2;
                p.r[22] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                p.r[5] = 0x00000000;
                cur_pc = 0x801621E4;
            }
            0x801621E4 => {
                cyc += 2;
                let b_taken = p.r[5] == 0u32;
                p.r[2] = p.r[22] & 0x7FFF;
                if b_taken { p.cycles = cyc; p.pc = 0x80162218; return; }
                cur_pc = 0x801621EC;
            }
            0x801621EC => {
                cyc += 5;
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x0000000A)) as i16 as i32) as u32;
                                p.r[2] = if (p.r[4] as i32) < 128 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[4];
                cur_pc = if b_taken { 0x80162208 } else { 0x80162200 };
            }
            0x80162200 => {
                cyc += 2;
                p.r[22] = 0x0000007F;
                cur_pc = 0x80162214;
            }
            0x80162208 => {
                cyc += 2;
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[22] = p.r[3];
                cur_pc = if b_taken { 0x80162214 } else { 0x80162210 };
            }
            0x80162210 => {
                cyc += 1;
                p.r[22] = 0x00000000;
                cur_pc = 0x80162214;
            }
            0x80162214 => {
                cyc += 1;
                p.r[2] = p.r[22] & 0x7FFF;
                p.cycles = cyc; p.pc = 0x80162218; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80162218(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80162218 => {
                cyc += 6;
                p.r[3] = p.r[19] << 1;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F837];
                p.r[2] = p.r[2] | p.r[5];
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w16(p.r[3].wrapping_add(0x00000002), p.r[2] as u16);
                cur_pc = 0x80162230;
            }
            0x80162230 => {
                cyc += 4;
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.r[2] = if (p.r[20] as i32) < (p.r[23] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x80161CF8; return; }
                cur_pc = 0x80162240;
            }
            0x80162240 => {
                cyc += 2;
                let b_taken = p.r[30] != 0u32;
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x801622A4 } else { 0x80162248 };
            }
            0x80162248 => {
                cyc += 5;
                p.r[2] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                cur_pc = 0x8016228C;
            }
            0x8016225C => {
                cyc += 12;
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
                cur_pc = 0x8016228C;
            }
            0x8016228C => {
                cyc += 6;
                                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x8016225C } else { 0x801622A4 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801622A4 => {
                cyc += 13;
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801622D8 => {
                cyc += 4;
                p.r[5] = 0xFFFFFFFF;
                p.r[3] = 0x00000000;
                p.r[6] = 0x00000001;
                p.r[2] = p.r[6] << (p.r[3] & 31);
                cur_pc = 0x801622E8;
            }
            0x801622E8 => {
                cyc += 3;
                p.r[2] = p.r[4] & p.r[2];
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80162318 } else { 0x801622F4 };
            }
            0x801622F4 => {
                cyc += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 24 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[6] << (p.r[3] & 31);
                cur_pc = if b_taken { 0x801622E8 } else { 0x80162304 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80162304 => {
                cyc += 3;
                p.r[2] = 0xFFFFFFFF;
                let b_taken = p.r[5] != p.r[2];
                p.r[3] = p.r[5] << 4;
                cur_pc = if b_taken { 0x80162320 } else { 0x80162310 };
            }
            0x80162310 => {
                cyc += 2;
                cur_pc = 0x80162364;
            }
            0x80162318 => {
                cyc += 2;
                p.r[5] = p.r[3];
                cur_pc = 0x80162304;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80162320 => {
                cyc += 11;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F837];
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F863];
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = 0x00000001;
                p.r[2] = p.r[2] << (p.r[5] & 31);
                p.r[2] = p.r[2] & p.r[4];
                p.r[3] = p.r16(p.r[3].wrapping_add(0x0000000C)) as u32;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8016235C } else { 0x8016234C };
            }
            0x8016234C => {
                cyc += 2;
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x00000003;
                cur_pc = if b_taken { 0x80162364 } else { 0x80162354 };
            }
            0x80162354 => {
                cyc += 2;
                p.r[2] = 0x00000001;
                cur_pc = 0x80162364;
            }
            0x8016235C => {
                cyc += 2;
                p.r[2] = if 0u32 < p.r[3] { 1 } else { 0 };
                p.r[2] = p.r[2] << 1;
                cur_pc = 0x80162364;
            }
            0x80162364 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8016236C => {
                cyc += 5;
                p.r[7] = p.r[7] & 0xFFFF;
                p.r[5] = p.r[5] & 0xFFFF;
                p.r[2] = p.r[7].wrapping_add(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[8] = p.r[4];
                cur_pc = if b_taken { 0x80162384 } else { 0x80162380 };
            }
            0x80162380 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000007);
                cur_pc = 0x80162384;
            }
            0x80162384 => {
                cyc += 5;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[5] = p.r[2];
                p.r[2] = if (p.r[2] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x801623B4 } else { 0x80162398 };
            }
            0x80162398 => {
                cyc += 7;
                p.r[2] = p.r[5].wrapping_add(0xFFFFFFF0);
                p.r[5] = p.r[2];
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x80162398 } else { 0x801623B4 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801623B4 => {
                cyc += 3;
                p.r[2] = p.r[5] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = 0x2AAA0000;
                if b_taken { p.cycles = cyc; p.pc = 0x801623C4; return; }
                cur_pc = 0x801623C0;
            }
            0x801623C0 => {
                cyc += 1;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801623C4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801623c4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801623C4 => {
                cyc += 30;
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
                p.r[1] = 0x80180850;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[3] = p.r16(p.r[1]) as u32;
                p.r[4] = p.r[4].wrapping_add(0xFFFFFFFB);
                p.r[4] = p.r[4] << 16;
                p.r[2] = ((p.r[4] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x80162444 } else { 0x8016243C };
            }
            0x8016243C => {
                cyc += 2;
                p.r[3] = p.r[3] << (p.r[2] & 31);
                cur_pc = 0x80162458;
            }
            0x80162444 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80162458 } else { 0x8016244C };
            }
            0x8016244C => {
                cyc += 3;
                p.r[3] = p.r[3] & 0xFFFF;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> (p.r[2] & 31)) as u32;
                cur_pc = 0x80162458;
            }
            0x80162458 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[3] & 0xFFFF;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80162460 => {
                cyc += 5;
                p.r[8] = p.r[4];
                p.r[9] = p.r[5];
                p.r[7] = 0x00000000;
                p.r[3] = 0x00000000;
                p.r[5] = p.r[6] & 0xFFFF;
                cur_pc = 0x80162474;
            }
            0x80162474 => {
                cyc += 4;
                p.r[2] = ((p.r[5] as i32) >> (p.r[3] & 31)) as u32;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80162488 } else { 0x80162484 };
            }
            0x80162484 => {
                cyc += 1;
                p.r[7] = p.r[3];
                cur_pc = 0x80162488;
            }
            0x80162488 => {
                cyc += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x80162474 } else { 0x80162498 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80162498 => {
                cyc += 12;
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
                cur_pc = if b_taken { 0x801624CC } else { 0x801624C8 };
            }
            0x801624C8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801624C8); return;
            }
            0x801624CC => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[5] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x801624E4 } else { 0x801624D8 };
            }
            0x801624D8 => {
                cyc += 2;
                let b_taken = p.r[6] != p.r[1];
                cur_pc = if b_taken { 0x801624E4 } else { 0x801624E0 };
            }
            0x801624E0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801624E0); return;
            }
            0x801624E4 => {
                cyc += 18;
                p.r[6] = p.lo;
                                p.op_mult(p.r[5], p.r[6]);
                p.r[3] = p.lo;
                p.r[2] = 0x2AAA0000;
                p.r[2] = 0x2AAAAAAB;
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
                cur_pc = if b_taken { 0x80162530 } else { 0x8016252C };
            }
            0x8016252C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8016252C); return;
            }
            0x80162530 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[5] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x80162548 } else { 0x8016253C };
            }
            0x8016253C => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x80162548 } else { 0x80162544 };
            }
            0x80162544 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80162544); return;
            }
            0x80162548 => {
                cyc += 12;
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
                p.r[2] = p.r[3];
                cur_pc = if b_taken { 0x8016257C } else { 0x80162578 };
            }
            0x80162578 => {
                cyc += 1;
                p.r[2] = p.r[3].wrapping_add(0x0000007F);
                cur_pc = 0x8016257C;
            }
            0x8016257C => {
                cyc += 8;
                p.r[4] = ((p.r[2] as i32) >> 7) as u32;
                p.r[2] = p.r[4] << 7;
                p.r[4] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = if (p.r[3] as i32) < 128 { 1 } else { 0 };
                p.r[2] = p.r[2] ^ 0x1;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                let b_taken = (p.r[5] as i32) < 0;
                p.r[2] = if (p.r[5] as i32) < 128 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x801625AC; return; }
                cur_pc = 0x8016259C;
            }
            0x8016259C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] << 8;
                if b_taken { p.cycles = cyc; p.pc = 0x801625AC; return; }
                cur_pc = 0x801625A4;
            }
            0x801625A4 => {
                cyc += 2;
                p.r[2] = p.r[2] | p.r[4];
                p.cycles = cyc; p.pc = 0x801625B0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801625ac(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801625AC => {
                cyc += 1;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x801625B0;
            }
            0x801625B0 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

