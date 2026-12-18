// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80158F54 {
        if v_pc >= 0x801580B4 && v_pc <= 0x8015830C { f_801580b4(p); return; }
        if v_pc >= 0x80158310 && v_pc <= 0x80158570 { f_80158310(p); return; }
        if v_pc >= 0x80158578 && v_pc <= 0x80158804 { f_80158578(p); return; }
        if v_pc >= 0x80158808 && v_pc <= 0x80158964 { f_80158808(p); return; }
        if v_pc >= 0x80158970 && v_pc <= 0x80158BC8 { f_80158970(p); return; }
        if v_pc >= 0x80158C6C && v_pc <= 0x80158F00 { f_80158c6c(p); return; }
    } else {
        if v_pc >= 0x80158F54 && v_pc <= 0x80159158 { f_80158f54(p); return; }
        if v_pc >= 0x80159170 && v_pc <= 0x80159408 { f_80159170(p); return; }
        if v_pc >= 0x80159424 && v_pc <= 0x801596E4 { f_80159424(p); return; }
        if v_pc >= 0x801596EC && v_pc <= 0x80159938 { f_801596ec(p); return; }
        if v_pc >= 0x8015993C && v_pc <= 0x80159B0C { f_8015993c(p); return; }
        if v_pc >= 0x80159B68 && v_pc <= 0x80159DD8 { f_80159b68(p); return; }
        if v_pc >= 0x80159E1C && v_pc <= 0x80159FEC { f_80159e1c(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_801580b4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801580B4 => {
                cyc += 30;
                p.w8(p.r[16].wrapping_add(0x0000002B), 0u32 as u8);
                p.w32(p.r[16].wrapping_add(0x00000080), 0u32);
                p.w8(p.r[16].wrapping_add(0x00000027), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000013), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000014), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000029), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000015), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000016), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x0000002A), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000012), 0u32 as u8);
                p.w16(p.r[16].wrapping_add(0x00000048), 0u32 as u16);
                p.w8(p.r[16].wrapping_add(0x00000027), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000028), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000010), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000011), 0u32 as u8);
                p.r[8] = 0x00000000;
                p.r[11] = 0x00000040;
                p.r[10] = 0x0000007F;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000007C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000084));
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000072)) as u32;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[9] = p.r[16];
                p.r[7] = p.r[16];
                p.w32(p.r[16].wrapping_add(0x00000088), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x0000008C), p.r[3]);
                p.w16(p.r[16].wrapping_add(0x00000070), p.r[4] as u16);
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[5]);
                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[6]);
                cur_pc = 0x8015812C;
            }
            0x8015812C => {
                cyc += 8;
                p.w8(p.r[7].wrapping_add(0x0000002C), p.r[8] as u8);
                p.w8(p.r[7].wrapping_add(0x00000017), p.r[11] as u8);
                p.w16(p.r[9].wrapping_add(0x0000004E), p.r[10] as u16);
                p.r[9] = p.r[9].wrapping_add(0x00000002);
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[2] = if (p.r[8] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = p.r[7].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8015812C } else { 0x8015814C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015814C => {
                cyc += 7;
                p.r[2] = 0x0000007F;
                p.w16(p.r[16].wrapping_add(0x00000078), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x0000007A), p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80158168 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[31] = 0x80158180;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80157FF8; return;
            }
            0x80158180 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80158190 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x801581AC;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80157FF8; return;
            }
            0x801581AC => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801581BC => {
                cyc += 22;
                p.r[6] = p.r[5] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.r[2] = p.r[6] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[4] << 16;
                p.r[3] = ((p.r[3] as i32) >> 14) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.r[1] = 0x80200000;
                p.r[1] = 0x801FA3C4;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[1]);
                p.r[2] = p.r[2] << 2;
                p.r[6] = p.r[4];
                p.r[7] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000A0));
                p.r[8] = (p.r16(p.r[7].wrapping_add(0x00000044)) as i16 as i32) as u32;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[8] as i32) <= 0;
                p.w32(p.r[7].wrapping_add(0x000000A0), p.r[2]);
                cur_pc = if b_taken { 0x80158260 } else { 0x80158214 };
            }
            0x80158214 => {
                cyc += 3;
                p.op_divu(p.r[2], p.r[8]);
                let b_taken = p.r[8] != 0u32;
                cur_pc = if b_taken { 0x80158224 } else { 0x80158220 };
            }
            0x80158220 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80158220); return;
            }
            0x80158224 => {
                cyc += 4;
                p.r[2] = p.hi;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8015839C; return; }
                cur_pc = 0x80158234;
            }
            0x80158234 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[7].wrapping_add(0x0000008C));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x000000A4));
                                p.r[2] = if p.r[4] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3].wrapping_add(0xFFFFFFFF);
                cur_pc = if b_taken { 0x80158258 } else { 0x8015824C };
            }
            0x8015824C => {
                cyc += 3;
                p.r[2] = if p.r[3] < p.r[4] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x801582A8 } else { 0x80158258 };
            }
            0x80158258 => {
                cyc += 2;
                p.w32(p.r[7].wrapping_add(0x0000008C), p.r[2]);
                cur_pc = 0x801582A8;
            }
            0x80158260 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[7].wrapping_add(0x0000008C));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x000000A4));
                                p.r[2] = if p.r[4] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[8].wrapping_add(p.r[3]);
                cur_pc = if b_taken { 0x80158284 } else { 0x80158278 };
            }
            0x80158278 => {
                cyc += 3;
                p.w32(p.r[7].wrapping_add(0x0000008C), p.r[2]);
                p.r[2] = if p.r[2] < p.r[4] { 1 } else { 0 };
                cur_pc = 0x8015829C;
            }
            0x80158284 => {
                cyc += 3;
                p.r[2] = if p.r[3] < p.r[4] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3].wrapping_sub(p.r[8]);
                cur_pc = if b_taken { 0x801582A8 } else { 0x80158290 };
            }
            0x80158290 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[7].wrapping_add(0x000000A4));
                p.w32(p.r[7].wrapping_add(0x0000008C), p.r[2]);
                p.r[2] = if p.r[4] < p.r[2] { 1 } else { 0 };
                cur_pc = 0x8015829C;
            }
            0x8015829C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801582A8 } else { 0x801582A4 };
            }
            0x801582A4 => {
                cyc += 1;
                p.w32(p.r[7].wrapping_add(0x0000008C), p.r[4]);
                cur_pc = 0x801582A8;
            }
            0x801582A8 => {
                cyc += 18;
                p.r[3] = (p.r16(p.r[7].wrapping_add(0x0000004A)) as i16 as i32) as u32;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x0000008C));
                                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = 0x80200000;
                p.r[2] = p.ram[0x7E2A8];
                                p.r[3] = p.r[2] << 4;
                p.r[4] = p.lo;
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[2] = p.r[4] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 1;
                p.op_divu(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x801582F4 } else { 0x801582F0 };
            }
            0x801582F0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801582F0); return;
            }
            0x801582F4 => {
                cyc += 6;
                p.r[2] = p.lo;
                                p.w16(p.r[7].wrapping_add(0x00000070), p.r[2] as u16);
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x80158310; return; }
                cur_pc = 0x8015830C;
            }
            0x8015830C => {
                cyc += 1;
                p.w16(p.r[7].wrapping_add(0x00000070), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x80158310; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80158310(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80158310 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000A0));
                                let b_taken = p.r[2] == 0u32;
                p.r[6] = p.r[6] << 16;
                cur_pc = if b_taken { 0x80158334 } else { 0x80158320 };
            }
            0x80158320 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[7].wrapping_add(0x0000008C));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000A4));
                                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x8015839C } else { 0x80158334 };
            }
            0x80158334 => {
                cyc += 26;
                p.r[3] = p.r[5] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[4] = 0x80200000;
                p.r[4] = 0x801FA3C4;
                p.r[6] = ((p.r[6] as i32) >> 14) as u32;
                p.r[6] = p.r[6].wrapping_add(p.r[4]);
                p.r[5] = p.r32(p.r[6]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[5] = p.r[2].wrapping_add(p.r[5]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000090));
                p.r[4] = 0xFFFFFFBF;
                p.r[3] = p.r[3] & p.r[4];
                p.w32(p.r[5].wrapping_add(0x00000090), p.r[3]);
                p.r[3] = p.r32(p.r[6]);
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000090));
                p.r[4] = 0xFFFFFF7F;
                p.r[3] = p.r[3] & p.r[4];
                p.w32(p.r[2].wrapping_add(0x00000090), p.r[3]);
                cur_pc = 0x8015839C;
            }
            0x8015839C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801583A4 => {
                cyc += 5;
                p.r[2] = 0x00000001;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6AE4F, 0, p.r[2] as u16);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801583B8 => {
                cyc += 4;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6AE4F, 0, 0u32 as u16);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801583C8 => {
                cyc += 4;
                p.r[3] = p.r[4] & 0xFF;
                p.r[2] = if p.r[3] < 0x00000019 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801583E0 } else { 0x801583D8 };
            }
            0x801583D8 => {
                cyc += 2;
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x801583E8 } else { 0x801583E0 };
            }
            0x801583E0 => {
                cyc += 2;
                p.r[2] = 0x000000FF;
                cur_pc = 0x801583F8;
            }
            0x801583E8 => {
                cyc += 4;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB44, 0, p.r[4] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CB44] & 0xFF;
                cur_pc = 0x801583F8;
            }
            0x801583F8 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80158400 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = 0x00000063;
                p.r[11] = 0x0000FFFF;
                p.r[10] = 0x00000000;
                p.r[8] = 0x00000000;
                p.r[12] = 0x801B0000;
                p.r[12] = (p.ram[0x6CB57] >> 24) & 0xFF;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CB44] & 0xFF;
                p.r[9] = 0x00000063;
                let b_taken = p.r[2] == 0u32;
                p.r[7] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x80158594; return; }
                cur_pc = 0x80158438;
            }
            0x80158438 => {
                cyc += 1;
                p.r[2] = p.r[7] & 0xFF;
                cur_pc = 0x8015843C;
            }
            0x8015843C => {
                cyc += 12;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53B3;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r8(p.r[1]) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[7] & 0xFF;
                cur_pc = if b_taken { 0x80158490 } else { 0x8015846C };
            }
            0x8015846C => {
                cyc += 7;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A539E;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r16(p.r[1]) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[7] & 0xFF;
                cur_pc = if b_taken { 0x80158490 } else { 0x80158488 };
            }
            0x80158488 => {
                cyc += 2;
                p.r[16] = p.r[7];
                p.cycles = cyc; p.pc = 0x80158594; return;
            }
            0x80158490 => {
                cyc += 13;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53B0;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[6] = (p.r16(p.r[1]) as i16 as i32) as u32;
                p.r[4] = p.r[12] & 0xFFFF;
                p.r[2] = if (p.r[6] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[6];
                cur_pc = if b_taken { 0x801584F4 } else { 0x801584C4 };
            }
            0x801584C4 => {
                cyc += 12;
                p.r[12] = p.r[5];
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A539E;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[11] = p.r16(p.r[1]) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A539A;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[8] = p.r16(p.r[1]) as u32;
                p.r[9] = p.r[7];
                p.r[10] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80158578; return;
            }
            0x801584F4 => {
                cyc += 2;
                let b_taken = p.r[6] != p.r[4];
                p.r[4] = p.r[11] & 0xFFFF;
                if b_taken { p.cycles = cyc; p.pc = 0x80158578; return; }
                cur_pc = 0x801584FC;
            }
            0x801584FC => {
                cyc += 8;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A539E;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[5] = p.r16(p.r[1]) as u32;
                                p.r[2] = if p.r[5] < p.r[4] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[10] = p.r[10].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x80158544 } else { 0x8015851C };
            }
            0x8015851C => {
                cyc += 10;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A539E;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[11] = p.r16(p.r[1]) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A539A;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[8] = p.r16(p.r[1]) as u32;
                p.r[9] = p.r[7];
                p.cycles = cyc; p.pc = 0x80158578; return;
            }
            0x80158544 => {
                cyc += 2;
                let b_taken = p.r[5] != p.r[4];
                if b_taken { p.cycles = cyc; p.pc = 0x80158578; return; }
                cur_pc = 0x8015854C;
            }
            0x8015854C => {
                cyc += 9;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A539A;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = (p.r16(p.r[1]) as i16 as i32) as u32;
                                p.r[3] = p.r[2];
                p.r[2] = if (p.r[8] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80158578; return; }
                cur_pc = 0x80158570;
            }
            0x80158570 => {
                cyc += 2;
                p.r[8] = p.r[3];
                p.r[9] = p.r[7];
                p.cycles = cyc; p.pc = 0x80158578; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80158578(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80158578 => {
                cyc += 7;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6CB44] & 0xFF;
                p.r[7] = p.r[7].wrapping_add(0x00000001);
                p.r[2] = p.r[7] & 0xFF;
                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[7] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8015843C; return; }
                cur_pc = 0x80158594;
            }
            0x80158594 => {
                cyc += 4;
                p.r[3] = p.r[16] & 0xFF;
                p.r[2] = 0x00000063;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = p.r[10] & 0xFF;
                cur_pc = if b_taken { 0x801585B4 } else { 0x801585A4 };
            }
            0x801585A4 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[9];
                cur_pc = if b_taken { 0x801585B4 } else { 0x801585AC };
            }
            0x801585AC => {
                cyc += 2;
                p.r[16] = 0x801B0000;
                p.r[16] = p.ram[0x6CB44] & 0xFF;
                cur_pc = 0x801585B4;
            }
            0x801585B4 => {
                cyc += 6;
                p.r[4] = 0x801B0000;
                p.r[4] = p.ram[0x6CB44] & 0xFF;
                p.r[2] = p.r[16] & 0xFF;
                p.r[2] = if p.r[2] < p.r[4] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80158690 } else { 0x801585CC };
            }
            0x801585CC => {
                cyc += 2;
                let b_taken = p.r[4] == 0u32;
                p.r[7] = 0x00000000;
                cur_pc = if b_taken { 0x80158624 } else { 0x801585D4 };
            }
            0x801585D4 => {
                cyc += 3;
                p.r[5] = 0x801A0000;
                p.r[5] = 0x801A5398;
                p.r[3] = p.r[7] & 0xFF;
                cur_pc = 0x801585E0;
            }
            0x801585E0 => {
                cyc += 17;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A539A;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r16(p.r[1]) as u32;
                p.r[7] = p.r[7].wrapping_add(0x00000001);
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.w16(p.r[2].wrapping_add(0x00000002), p.r[3] as u16);
                p.r[2] = p.r[7] & 0xFF;
                p.r[2] = if p.r[2] < p.r[4] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[7] & 0xFF;
                cur_pc = if b_taken { 0x801585E0 } else { 0x80158624 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80158624 => {
                cyc += 23;
                p.r[3] = p.r[16] & 0xFF;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A539A;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], 0u32 as u16);
                p.r[3] = 0x801B0000;
                p.r[3] = (p.ram[0x6CB57] >> 24) & 0xFF;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53B3;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = p.r8(p.r[1]) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53B0;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[3] as u16);
                p.r[2] = 0x00000002;
                let b_taken = p.r[4] != p.r[2];
                p.r[2] = p.r[16] & 0xFF;
                cur_pc = if b_taken { 0x80158694 } else { 0x80158680 };
            }
            0x80158680 => {
                cyc += 4;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00FF0000;
                p.r[31] = 0x80158690;
                p.r[5] = 0x00FFFFFF;
                p.cycles = cyc; p.pc = 0x8015D518; return;
            }
            0x80158690 => {
                cyc += 1;
                p.r[2] = p.r[16] & 0xFF;
                cur_pc = 0x80158694;
            }
            0x80158694 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801586A4 => {
                cyc += 15;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CAC4];
                                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000018)) as u32;
                p.r[4] = 0x801B0000;
                p.r[4] = p.ram[0x6CB55] & 0xFF;
                p.r[2] = p.r[3] << 14;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[4], p.r[2]);
                p.r[2] = p.lo;
                                p.r[3] = 0x00003F01;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x801586E4 } else { 0x801586E0 };
            }
            0x801586E0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801586E0); return;
            }
            0x801586E4 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x801586FC } else { 0x801586F0 };
            }
            0x801586F0 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x801586FC } else { 0x801586F8 };
            }
            0x801586F8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801586F8); return;
            }
            0x801586FC => {
                cyc += 17;
                p.r[7] = p.lo;
                p.r[2] = 0x801B0000;
                p.r[2] = (p.ram[0x6CB56] >> 16) & 0xFF;
                                p.op_mult(p.r[7], p.r[2]);
                p.r[2] = 0x801B0000;
                p.r[2] = (p.ram[0x6CB57] >> 8) & 0xFF;
                p.r[4] = p.lo;
                                                p.op_mult(p.r[4], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_divu(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x80158744 } else { 0x80158740 };
            }
            0x80158740 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80158740); return;
            }
            0x80158744 => {
                cyc += 28;
                p.r[6] = p.lo;
                p.r[4] = 0x801B0000;
                p.r[4] = p.ram[0x6CB59] >> 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF0);
                p.r[8] = p.r[5];
                p.r[5] = p.r[4] << 16;
                p.r[4] = p.r[4] & 0xFF;
                p.r[2] = 0x801B0000;
                p.r[2] = ((p.ram[0x6CB5A] >> 16) as i16 as i32) as u32;
                p.r[4] = p.r[4] << 2;
                p.r[3] = p.r[5] >> 24;
                p.r[9] = p.r[2] << 3;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[1] = 0x80200000;
                p.r[1] = 0x801FA3C4;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r32(p.r[1]);
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 2;
                p.r[4] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = 0x00000021;
                let b_taken = p.r[5] == p.r[2];
                p.r[7] = p.r[6];
                if b_taken { p.cycles = cyc; p.pc = 0x8015880C; return; }
                cur_pc = 0x801587B4;
            }
            0x801587B4 => {
                cyc += 9;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000074)) as u32;
                                p.op_mult(p.r[6], p.r[2]);
                p.r[2] = p.lo;
                                p.r[3] = 0x0000007F;
                p.op_divu(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x801587DC } else { 0x801587D8 };
            }
            0x801587D8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801587D8); return;
            }
            0x801587DC => {
                cyc += 10;
                p.r[7] = p.lo;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000076)) as u32;
                                p.op_mult(p.r[6], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_divu(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80158808; return; }
                cur_pc = 0x80158804;
            }
            0x80158804 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80158804); return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80158808(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80158808 => {
                cyc += 1;
                p.r[6] = p.lo;
                cur_pc = 0x8015880C;
            }
            0x8015880C => {
                cyc += 6;
                p.r[3] = 0x801B0000;
                p.r[3] = (p.ram[0x6CB57] >> 16) & 0xFF;
                                p.r[2] = if p.r[3] < 0x00000040 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.op_mult(p.r[6], p.r[3]);
                cur_pc = if b_taken { 0x8015884C } else { 0x80158824 };
            }
            0x80158824 => {
                cyc += 6;
                p.r[2] = p.lo;
                                p.r[3] = 0x0000003F;
                p.op_divu(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x80158840 } else { 0x8015883C };
            }
            0x8015883C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8015883C); return;
            }
            0x80158840 => {
                cyc += 3;
                p.r[6] = p.lo;
                p.r[5] = p.r[7];
                cur_pc = 0x80158878;
            }
            0x8015884C => {
                cyc += 9;
                p.r[2] = 0x0000007F;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[7], p.r[2]);
                p.r[3] = p.lo;
                                p.r[2] = 0x0000003F;
                p.op_divu(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80158874 } else { 0x80158870 };
            }
            0x80158870 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80158870); return;
            }
            0x80158874 => {
                cyc += 1;
                p.r[5] = p.lo;
                cur_pc = 0x80158878;
            }
            0x80158878 => {
                cyc += 6;
                p.r[3] = 0x801B0000;
                p.r[3] = (p.ram[0x6CB56] >> 24) & 0xFF;
                                p.r[2] = if p.r[3] < 0x00000040 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.op_mult(p.r[6], p.r[3]);
                cur_pc = if b_taken { 0x801588B8 } else { 0x80158890 };
            }
            0x80158890 => {
                cyc += 6;
                p.r[2] = p.lo;
                                p.r[3] = 0x0000003F;
                p.op_divu(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x801588AC } else { 0x801588A8 };
            }
            0x801588A8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801588A8); return;
            }
            0x801588AC => {
                cyc += 3;
                p.r[6] = p.lo;
                cur_pc = 0x801588E4;
            }
            0x801588B8 => {
                cyc += 9;
                p.r[2] = 0x0000007F;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[5], p.r[2]);
                p.r[3] = p.lo;
                                p.r[2] = 0x0000003F;
                p.op_divu(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801588E0 } else { 0x801588DC };
            }
            0x801588DC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801588DC); return;
            }
            0x801588E0 => {
                cyc += 1;
                p.r[5] = p.lo;
                cur_pc = 0x801588E4;
            }
            0x801588E4 => {
                cyc += 6;
                p.r[3] = 0x801B0000;
                p.r[3] = (p.ram[0x6CB55] >> 8) & 0xFF;
                                p.r[2] = if p.r[3] < 0x00000040 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.op_mult(p.r[6], p.r[3]);
                cur_pc = if b_taken { 0x80158924 } else { 0x801588FC };
            }
            0x801588FC => {
                cyc += 6;
                p.r[2] = p.lo;
                                p.r[3] = 0x0000003F;
                p.op_divu(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x80158918 } else { 0x80158914 };
            }
            0x80158914 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80158914); return;
            }
            0x80158918 => {
                cyc += 3;
                p.r[6] = p.lo;
                cur_pc = 0x80158950;
            }
            0x80158924 => {
                cyc += 9;
                p.r[2] = 0x0000007F;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[5], p.r[2]);
                p.r[3] = p.lo;
                                p.r[2] = 0x0000003F;
                p.op_divu(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8015894C } else { 0x80158948 };
            }
            0x80158948 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80158948); return;
            }
            0x8015894C => {
                cyc += 1;
                p.r[5] = p.lo;
                cur_pc = 0x80158950;
            }
            0x80158950 => {
                cyc += 5;
                p.r[3] = 0x801B0000;
                p.r[3] = (p.ram[0x6AE4F] as i16 as i32) as u32;
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] != p.r[2];
                p.op_mult(p.r[5], p.r[5]);
                if b_taken { p.cycles = cyc; p.pc = 0x80158980; return; }
                cur_pc = 0x80158964;
            }
            0x80158964 => {
                cyc += 3;
                p.r[2] = if p.r[5] < p.r[6] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x80158978 } else { 0x80158970 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80158970(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80158970 => {
                cyc += 2;
                p.r[5] = p.r[6];
                cur_pc = 0x8015897C;
            }
            0x80158978 => {
                cyc += 1;
                p.r[6] = p.r[5];
                cur_pc = 0x8015897C;
            }
            0x8015897C => {
                cyc += 1;
                p.op_mult(p.r[5], p.r[5]);
                cur_pc = 0x80158980;
            }
            0x80158980 => {
                cyc += 6;
                p.r[2] = p.lo;
                                p.r[3] = 0x00003FFF;
                p.op_divu(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x8015899C } else { 0x80158998 };
            }
            0x80158998 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80158998); return;
            }
            0x8015899C => {
                cyc += 8;
                p.r[5] = p.lo;
                p.op_mult(p.r[6], p.r[6]);
                p.r[2] = p.lo;
                                                p.op_divu(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x801589C0 } else { 0x801589BC };
            }
            0x801589BC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801589BC); return;
            }
            0x801589C0 => {
                cyc += 48;
                p.r[6] = p.lo;
                p.r[4] = 0x801A0000;
                p.r[4] = 0x801A5204;
                p.r[3] = p.r[9] & 0xFFFF;
                p.r[3] = p.r[3] << 1;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5204;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1], p.r[8] as u16);
                p.r[2] = 0x801A5200;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[4] = 0x801A5202;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[4] = 0x801B0000;
                p.r[4] = 0x801B2D6A;
                p.w16(p.r[2], p.r[5] as u16);
                p.w16(p.r[3], p.r[6] as u16);
                p.r[3] = ((p.ram[0x6CB5A] >> 16) as i16 as i32) as u32;
                                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5380;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r8(p.r[1]) as u32;
                                p.r[2] = p.r[2] | 0x7;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5380;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1], p.r[2] as u8);
                p.r[3] = ((p.ram[0x6CB5A] >> 16) as i16 as i32) as u32;
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A539C;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[8] as u16);
                p.r[3] = ((p.ram[0x6CB5A] >> 16) as i16 as i32) as u32;
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x00000001;
                cur_pc = 0x80158A80;
            }
            0x80158A80 => {
                cyc += 9;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53B3;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1], p.r[3] as u8);
                p.r[3] = (p.r16(p.r[4]) as i16 as i32) as u32;
                                p.r[2] = if (p.r[3] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x80158AB0 } else { 0x80158AA4 };
            }
            0x80158AA4 => {
                cyc += 3;
                p.r[7] = p.r[2] << (p.r[3] & 31);
                p.r[6] = 0x00000000;
                cur_pc = 0x80158ABC;
            }
            0x80158AB0 => {
                cyc += 3;
                p.r[7] = 0x00000000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFF0);
                p.r[6] = p.r[2] << (p.r[3] & 31);
                cur_pc = 0x80158ABC;
            }
            0x80158ABC => {
                cyc += 6;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CB59] & 0xFF;
                                p.r[2] = p.r[2] & 0x4;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = !p.r[7];
                cur_pc = if b_taken { 0x80158B04 } else { 0x80158AD4 };
            }
            0x80158AD4 => {
                cyc += 12;
                p.r[2] = 0x801A0000;
                p.r[2] = p.ram[0x696BD] & 0xFFFF;
                p.r[3] = 0x801A0000;
                p.r[3] = p.ram[0x696BF] & 0xFFFF;
                p.r[2] = p.r[7] | p.r[2];
                p.r[1] = 0x801A0000;
                p.w16_ram(0x696BD, 0, p.r[2] as u16);
                p.r[3] = p.r[6] | p.r[3];
                p.r[1] = 0x801A0000;
                p.w16_ram(0x696BF, 0, p.r[3] as u16);
                cur_pc = 0x80158B30;
            }
            0x80158B04 => {
                cyc += 11;
                p.r[2] = 0x801A0000;
                p.r[2] = p.ram[0x696BD] & 0xFFFF;
                p.r[4] = 0x801A0000;
                p.r[4] = p.ram[0x696BF] & 0xFFFF;
                p.r[2] = p.r[2] & p.r[3];
                p.r[1] = 0x801A0000;
                p.w16_ram(0x696BD, 0, p.r[2] as u16);
                p.r[2] = !p.r[6];
                p.r[4] = p.r[4] & p.r[2];
                p.r[1] = 0x801A0000;
                p.w16_ram(0x696BF, 0, p.r[4] as u16);
                cur_pc = 0x80158B30;
            }
            0x80158B30 => {
                cyc += 24;
                p.r[3] = 0x801A0000;
                p.r[3] = p.ram[0x696B9] & 0xFFFF;
                p.r[5] = 0x801A0000;
                p.r[5] = p.ram[0x696BB] & 0xFFFF;
                p.r[2] = 0x80200000;
                p.r[2] = p.ram[0x7EB4E] & 0xFFFF;
                p.r[4] = 0x80200000;
                p.r[4] = p.ram[0x7EB50] & 0xFFFF;
                p.r[3] = p.r[7] | p.r[3];
                p.r[1] = 0x801A0000;
                p.w16_ram(0x696B9, 0, p.r[3] as u16);
                p.r[5] = p.r[6] | p.r[5];
                p.r[1] = 0x801A0000;
                p.w16_ram(0x696BB, 0, p.r[5] as u16);
                p.r[3] = !p.r[3];
                p.r[2] = p.r[2] & p.r[3];
                p.r[1] = 0x80200000;
                p.w16_ram(0x7EB4E, 0, p.r[2] as u16);
                p.r[5] = !p.r[5];
                p.r[4] = p.r[4] & p.r[5];
                p.r[1] = 0x80200000;
                p.w16_ram(0x7EB50, 0, p.r[4] as u16);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80158B90 => {
                cyc += 7;
                p.r[4] = 0x801B0000;
                p.r[4] = p.ram[0x6CB5A] >> 16;
                                p.r[3] = p.r[4] & 0xFFFF;
                p.r[2] = if p.r[3] < 0x00000010 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x80158BB8 } else { 0x80158BAC };
            }
            0x80158BAC => {
                cyc += 3;
                p.r[7] = p.r[2] << (p.r[3] & 31);
                p.r[6] = 0x00000000;
                cur_pc = 0x80158BC8;
            }
            0x80158BB8 => {
                cyc += 4;
                p.r[7] = 0x00000000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFF0);
                p.r[6] = p.r[2] << (p.r[3] & 31);
                p.r[3] = p.r[4] & 0xFFFF;
                cur_pc = 0x80158BC8;
            }
            0x80158BC8 => {
                cyc += 41;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53B3;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1], 0u32 as u8);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A539C;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5398;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], 0u32 as u16);
                p.r[4] = 0x80200000;
                p.r[4] = p.ram[0x7EB4E] & 0xFFFF;
                p.r[5] = 0x80200000;
                p.r[5] = p.ram[0x7EB50] & 0xFFFF;
                p.r[2] = 0x801A0000;
                p.r[2] = p.ram[0x696B9] & 0xFFFF;
                p.r[3] = 0x801A0000;
                p.r[3] = p.ram[0x696BB] & 0xFFFF;
                p.r[4] = p.r[7] | p.r[4];
                p.r[1] = 0x80200000;
                p.w16_ram(0x7EB4E, 0, p.r[4] as u16);
                p.r[5] = p.r[6] | p.r[5];
                p.r[1] = 0x80200000;
                p.w16_ram(0x7EB50, 0, p.r[5] as u16);
                p.r[4] = !p.r[4];
                p.r[2] = p.r[2] & p.r[4];
                p.r[1] = 0x801A0000;
                p.w16_ram(0x696B9, 0, p.r[2] as u16);
                p.r[5] = !p.r[5];
                p.r[3] = p.r[3] & p.r[5];
                p.r[1] = 0x801A0000;
                p.w16_ram(0x696BB, 0, p.r[3] as u16);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80158c6c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80158C6C => {
                cyc += 7;
                p.r[9] = p.r[4];
                p.r[3] = 0x801B0000;
                p.r[3] = 0x801B2D50;
                p.r[2] = p.ram[0x6CB54] & 0xFF;
                p.r[7] = 0x00000000;
                let b_taken = p.r[2] == 0u32;
                p.r[6] = 0x00000000;
                cur_pc = if b_taken { 0x80158D14 } else { 0x80158C88 };
            }
            0x80158C88 => {
                cyc += 2;
                p.r[8] = p.r[3].wrapping_add(0x00000007);
                p.r[10] = p.r[3];
                cur_pc = 0x80158C90;
            }
            0x80158C90 => {
                cyc += 14;
                p.r[2] = p.r8(p.r[8]) as u32;
                p.r[3] = p.r[6] & 0xFF;
                p.r[4] = 0x801B0000;
                p.r[4] = p.ram[0x6CAC7];
                p.r[2] = p.r[2] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[4] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r8(p.r[8].wrapping_add(0xFFFFFFFB)) as u32;
                                p.r[2] = if p.r[3] < p.r[2] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80158CFC } else { 0x80158CC8 };
            }
            0x80158CC8 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000007)) as u32;
                                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[7] & 0xFF;
                cur_pc = if b_taken { 0x80158CFC } else { 0x80158CDC };
            }
            0x80158CDC => {
                cyc += 8;
                p.r[3] = p.r[7];
                p.r[7] = p.r[7].wrapping_add(0x00000001);
                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[4] = p.r8(p.r[4].wrapping_add(0x00000016)) as u32;
                p.r[3] = p.r[3] & 0xFF;
                p.r[3] = p.r[9].wrapping_add(p.r[3]);
                p.w8(p.r[2], p.r[4] as u8);
                p.w8(p.r[3], p.r[6] as u8);
                cur_pc = 0x80158CFC;
            }
            0x80158CFC => {
                cyc += 6;
                p.r[3] = p.r8(p.r[10]) as u32;
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[2] = p.r[6] & 0xFF;
                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80158C90 } else { 0x80158D14 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80158D14 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[7] & 0xFF;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80158D1C => {
                cyc += 30;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.r[8] = 0x00000000;
                p.r[6] = 0x801B0000;
                p.r[6] = 0x801B2D6C;
                p.r[10] = 0x801B2D6A;
                p.r[9] = 0x00000001;
                p.r[5] = 0x801B0000;
                p.r[5] = ((p.ram[0x6CB5A] >> 16) as i16 as i32) as u32;
                p.r[3] = 0x801B0000;
                p.r[3] = (p.ram[0x6CB55] >> 24) & 0xFF;
                p.r[4] = 0x801B0000;
                p.r[4] = p.ram[0x6CB57] & 0xFF;
                p.r[7] = 0x801A0000;
                p.r[7] = 0x801A5880;
                p.r[2] = p.r[5] << 3;
                p.w16_ram(0x6CB5B, 0, p.r[2] as u16);
                p.r[3] = p.r[3] << 4;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CB5B, 16, p.r[4] as u16);
                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x00007FFF;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A539E;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[3] as u16);
                cur_pc = 0x80158D94;
            }
            0x80158D94 => {
                cyc += 10;
                p.r[2] = (p.r16(p.r[10]) as i16 as i32) as u32;
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[3] = p.r32(p.r[7]);
                p.r[2] = p.r[9] << (p.r[2] & 31);
                p.r[2] = !p.r[2];
                p.r[2] = p.r[2] & p.r[3];
                p.w32(p.r[7], p.r[2]);
                p.r[2] = if (p.r[8] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = p.r[7].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80158D94 } else { 0x80158DBC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80158DBC => {
                cyc += 6;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6CB5A] & 0xFFFF;
                                p.r[2] = p.r[3] & 0x1;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = p.r[3] << 16;
                cur_pc = if b_taken { 0x80158E0C } else { 0x80158DD4 };
            }
            0x80158DD4 => {
                cyc += 14;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6C778];
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[2] = p.r[2] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = 0x801B0000;
                p.r[3] = (p.ram[0x6CB5B] as i16 as i32) as u32;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000000C)) as u32;
                p.r[3] = p.r[3] << 1;
                cur_pc = 0x80158E40;
            }
            0x80158E0C => {
                cyc += 13;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6C778];
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[2] = p.r[2] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = 0x801B0000;
                p.r[3] = (p.ram[0x6CB5B] as i16 as i32) as u32;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000000E)) as u32;
                p.r[3] = p.r[3] << 1;
                cur_pc = 0x80158E40;
            }
            0x80158E40 => {
                cyc += 48;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5206;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1], p.r[2] as u16);
                p.r[3] = 0x801B0000;
                p.r[3] = ((p.ram[0x6CB5A] >> 16) as i16 as i32) as u32;
                                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5380;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r8(p.r[1]) as u32;
                                p.r[2] = p.r[2] | 0x8;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5380;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1], p.r[2] as u8);
                p.r[5] = 0x801B0000;
                p.r[5] = 0x801B2D6C;
                p.r[2] = 0x801B0000;
                p.r[2] = (p.ram[0x6CB55] >> 24) & 0xFF;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6CB57] & 0xFF;
                p.r[4] = 0x801B0000;
                p.r[4] = p.ram[0x6CAC7];
                p.r[2] = p.r[2] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = (p.ram[0x6CB5B] as i16 as i32) as u32;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[3] = p.r[3] << 1;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5208;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1], p.r[2] as u16);
                p.r[2] = 0x801B0000;
                p.r[2] = (p.ram[0x6CB55] >> 24) & 0xFF;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6CB57] & 0xFF;
                p.r[2] = p.r[2] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = (p.ram[0x6CB5B] as i16 as i32) as u32;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000012)) as u32;
                p.r[4] = 0x801B0000;
                p.r[4] = p.ram[0x6AE33] & 0xFFFF;
                cur_pc = 0x80158F00;
            }
            0x80158F00 => {
                cyc += 21;
                p.r[3] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A520A;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1], p.r[2] as u16);
                p.r[3] = 0x801B0000;
                p.r[3] = ((p.ram[0x6CB5A] >> 16) as i16 as i32) as u32;
                                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5380;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r8(p.r[1]) as u32;
                                p.r[2] = p.r[2] | 0x30;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5380;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1], p.r[2] as u8);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80158f54(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80158F54 => {
                cyc += 30;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CB59] >> 16;
                p.r[8] = p.r[4];
                p.r[4] = p.r[2] >> 8;
                p.r[3] = p.r[4] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[2] = p.r[2] & 0xFF;
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80200000;
                p.r[1] = 0x801FA3C4;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1]);
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[4] = p.r16(p.r[3].wrapping_add(0x00000074)) as u32;
                p.r[5] = 0x801B0000;
                p.r[5] = (p.ram[0x6CB56] >> 16) & 0xFF;
                p.r[2] = p.r[4] << 7;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.op_mult(p.r[2], p.r[5]);
                p.r[4] = p.lo;
                                p.r[6] = 0x0000007F;
                p.op_divu(p.r[4], p.r[6]);
                let b_taken = p.r[6] != 0u32;
                cur_pc = if b_taken { 0x80158FD0 } else { 0x80158FCC };
            }
            0x80158FCC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80158FCC); return;
            }
            0x80158FD0 => {
                cyc += 12;
                p.r[4] = p.lo;
                p.r[3] = p.r16(p.r[3].wrapping_add(0x00000076)) as u32;
                                p.r[2] = p.r[3] << 7;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.op_mult(p.r[2], p.r[5]);
                p.r[3] = p.lo;
                                                p.op_divu(p.r[3], p.r[6]);
                let b_taken = p.r[6] != 0u32;
                cur_pc = if b_taken { 0x80159004 } else { 0x80159000 };
            }
            0x80159000 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80159000); return;
            }
            0x80159004 => {
                cyc += 11;
                p.r[3] = p.lo;
                p.r[5] = 0x801B0000;
                p.r[5] = (p.ram[0x6CB57] >> 8) & 0xFF;
                                p.op_mult(p.r[4], p.r[5]);
                p.r[2] = p.lo;
                                                p.op_divu(p.r[2], p.r[6]);
                let b_taken = p.r[6] != 0u32;
                cur_pc = if b_taken { 0x80159034 } else { 0x80159030 };
            }
            0x80159030 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80159030); return;
            }
            0x80159034 => {
                cyc += 8;
                p.r[7] = p.lo;
                p.op_mult(p.r[3], p.r[5]);
                p.r[2] = p.lo;
                                                p.op_divu(p.r[2], p.r[6]);
                let b_taken = p.r[6] != 0u32;
                cur_pc = if b_taken { 0x80159058 } else { 0x80159054 };
            }
            0x80159054 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80159054); return;
            }
            0x80159058 => {
                cyc += 9;
                p.r[5] = p.lo;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5FC13];
                p.r[3] = 0x801B0000;
                p.r[3] = (p.ram[0x6CB57] >> 16) & 0xFF;
                p.r[4] = p.r16(p.r[2].wrapping_add(0x000001AA)) as u32;
                p.r[2] = if p.r[3] < 0x00000040 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                cur_pc = if b_taken { 0x801590A8 } else { 0x8015907C };
            }
            0x8015907C => {
                cyc += 7;
                p.op_mult(p.r[5], p.r[3]);
                p.r[2] = p.lo;
                                p.r[3] = 0x0000003F;
                p.op_divu(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x8015909C } else { 0x80159098 };
            }
            0x80159098 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80159098); return;
            }
            0x8015909C => {
                cyc += 3;
                p.r[6] = p.lo;
                p.r[5] = p.r[7];
                cur_pc = 0x801590D4;
            }
            0x801590A8 => {
                cyc += 9;
                p.r[2] = p.r[6].wrapping_sub(p.r[3]);
                p.op_mult(p.r[7], p.r[2]);
                p.r[3] = p.lo;
                                p.r[6] = p.r[5];
                p.r[2] = 0x0000003F;
                p.op_divu(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801590D0 } else { 0x801590CC };
            }
            0x801590CC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801590CC); return;
            }
            0x801590D0 => {
                cyc += 1;
                p.r[5] = p.lo;
                cur_pc = 0x801590D4;
            }
            0x801590D4 => {
                cyc += 6;
                p.r[3] = 0x801B0000;
                p.r[3] = (p.ram[0x6CB56] >> 24) & 0xFF;
                                p.r[2] = if p.r[3] < 0x00000040 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.op_mult(p.r[6], p.r[3]);
                cur_pc = if b_taken { 0x80159114 } else { 0x801590EC };
            }
            0x801590EC => {
                cyc += 6;
                p.r[2] = p.lo;
                                p.r[3] = 0x0000003F;
                p.op_divu(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x80159108 } else { 0x80159104 };
            }
            0x80159104 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80159104); return;
            }
            0x80159108 => {
                cyc += 3;
                p.r[6] = p.lo;
                cur_pc = 0x80159140;
            }
            0x80159114 => {
                cyc += 9;
                p.r[2] = 0x0000007F;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[5], p.r[2]);
                p.r[3] = p.lo;
                                p.r[2] = 0x0000003F;
                p.op_divu(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8015913C } else { 0x80159138 };
            }
            0x80159138 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80159138); return;
            }
            0x8015913C => {
                cyc += 1;
                p.r[5] = p.lo;
                cur_pc = 0x80159140;
            }
            0x80159140 => {
                cyc += 6;
                p.r[3] = 0x801B0000;
                p.r[3] = (p.ram[0x6CB55] >> 8) & 0xFF;
                                p.r[2] = if p.r[3] < 0x00000040 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.op_mult(p.r[3], p.r[6]);
                if b_taken { p.cycles = cyc; p.pc = 0x80159180; return; }
                cur_pc = 0x80159158;
            }
            0x80159158 => {
                cyc += 6;
                p.r[2] = p.lo;
                                p.r[3] = 0x0000003F;
                p.op_divu(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x80159174 } else { 0x80159170 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80159170(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80159170 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80159170); return;
            }
            0x80159174 => {
                cyc += 3;
                p.r[6] = p.lo;
                cur_pc = 0x801591AC;
            }
            0x80159180 => {
                cyc += 9;
                p.r[2] = 0x0000007F;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[5], p.r[2]);
                p.r[3] = p.lo;
                                p.r[2] = 0x0000003F;
                p.op_divu(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801591A8 } else { 0x801591A4 };
            }
            0x801591A4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801591A4); return;
            }
            0x801591A8 => {
                cyc += 1;
                p.r[5] = p.lo;
                cur_pc = 0x801591AC;
            }
            0x801591AC => {
                cyc += 5;
                p.r[3] = 0x801B0000;
                p.r[3] = (p.ram[0x6AE4F] as i16 as i32) as u32;
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = if p.r[5] < p.r[6] { 1 } else { 0 };
                cur_pc = if b_taken { 0x801591D4 } else { 0x801591C0 };
            }
            0x801591C0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801591D0 } else { 0x801591C8 };
            }
            0x801591C8 => {
                cyc += 2;
                p.r[5] = p.r[6];
                cur_pc = 0x801591D4;
            }
            0x801591D0 => {
                cyc += 1;
                p.r[6] = p.r[5];
                cur_pc = 0x801591D4;
            }
            0x801591D4 => {
                cyc += 34;
                p.r[2] = 0x801B0000;
                p.r[2] = (p.ram[0x6CB54] >> 16) & 0xFF;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6CB58] & 0xFF;
                p.r[4] = p.r[4] & 0xC0FF;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] & 0x3F;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5FC13];
                p.r[2] = p.r[2] << 8;
                p.r[4] = p.r[4] | p.r[2];
                p.w16(p.r[3].wrapping_add(0x000001AA), p.r[4] as u16);
                p.r[4] = p.r[8] & 0xFF;
                p.r[3] = p.r[4] << 4;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5202;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1], p.r[6] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5380;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1]) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5200;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1], p.r[5] as u16);
                p.r[2] = p.r[2] | 0x3;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5380;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1], p.r[2] as u8);
                p.r[2] = if p.r[4] < 0x00000010 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x80159268 } else { 0x8015925C };
            }
            0x8015925C => {
                cyc += 3;
                p.r[7] = p.r[2] << (p.r[4] & 31);
                p.r[6] = 0x00000000;
                cur_pc = 0x80159274;
            }
            0x80159268 => {
                cyc += 3;
                p.r[7] = 0x00000000;
                p.r[3] = p.r[4].wrapping_add(0xFFFFFFF0);
                p.r[6] = p.r[2] << (p.r[3] & 31);
                cur_pc = 0x80159274;
            }
            0x80159274 => {
                cyc += 15;
                p.r[3] = p.r[8] & 0xFF;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = 0x801B0000;
                p.r[4] = p.ram[0x6CB44] & 0xFF;
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x0000000A;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A539C;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[3] as u16);
                let b_taken = p.r[4] == 0u32;
                p.r[5] = 0x00000000;
                cur_pc = if b_taken { 0x80159314 } else { 0x801592B0 };
            }
            0x801592B0 => {
                cyc += 1;
                p.r[3] = p.r[5] << 16;
                cur_pc = 0x801592B4;
            }
            0x801592B4 => {
                cyc += 24;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53B3;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = p.r8(p.r[1]) as u32;
                p.r[3] = p.r[5].wrapping_add(0x00000001);
                p.r[5] = p.r[3];
                p.r[4] = p.r[4] & 0x1;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53B3;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1], p.r[4] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CB44] & 0xFF;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.r[3] = p.r[5] << 16;
                cur_pc = if b_taken { 0x801592B4 } else { 0x80159314 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80159314 => {
                cyc += 38;
                p.r[3] = p.r[8] & 0xFF;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x00000002;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53B3;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1], p.r[3] as u8);
                p.r[2] = 0x801A0000;
                p.r[2] = p.ram[0x696B9] & 0xFFFF;
                p.r[4] = 0x801A0000;
                p.r[4] = p.ram[0x696BB] & 0xFFFF;
                p.r[3] = 0x80200000;
                p.r[3] = p.ram[0x7EB4E] & 0xFFFF;
                p.r[2] = p.r[7] | p.r[2];
                p.r[1] = 0x801A0000;
                p.w16_ram(0x696B9, 0, p.r[2] as u16);
                p.r[4] = p.r[6] | p.r[4];
                p.r[1] = 0x801A0000;
                p.w16_ram(0x696BB, 0, p.r[4] as u16);
                p.r[2] = !p.r[2];
                p.r[3] = p.r[3] & p.r[2];
                p.r[1] = 0x80200000;
                p.w16_ram(0x7EB4E, 0, p.r[3] as u16);
                p.r[2] = 0x80200000;
                p.r[2] = p.ram[0x7EB50] & 0xFFFF;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6CB59] & 0xFF;
                p.r[4] = !p.r[4];
                p.r[2] = p.r[2] & p.r[4];
                p.r[1] = 0x80200000;
                p.w16_ram(0x7EB50, 0, p.r[2] as u16);
                p.r[3] = p.r[3] & 0x4;
                let b_taken = p.r[3] == 0u32;
                p.r[3] = !p.r[7];
                cur_pc = if b_taken { 0x801593DC } else { 0x801593AC };
            }
            0x801593AC => {
                cyc += 12;
                p.r[2] = 0x801A0000;
                p.r[2] = p.ram[0x696BD] & 0xFFFF;
                p.r[3] = 0x801A0000;
                p.r[3] = p.ram[0x696BF] & 0xFFFF;
                p.r[2] = p.r[7] | p.r[2];
                p.r[1] = 0x801A0000;
                p.w16_ram(0x696BD, 0, p.r[2] as u16);
                p.r[3] = p.r[6] | p.r[3];
                p.r[1] = 0x801A0000;
                p.w16_ram(0x696BF, 0, p.r[3] as u16);
                cur_pc = 0x80159408;
            }
            0x801593DC => {
                cyc += 11;
                p.r[2] = 0x801A0000;
                p.r[2] = p.ram[0x696BD] & 0xFFFF;
                p.r[4] = 0x801A0000;
                p.r[4] = p.ram[0x696BF] & 0xFFFF;
                p.r[2] = p.r[2] & p.r[3];
                p.r[1] = 0x801A0000;
                p.w16_ram(0x696BD, 0, p.r[2] as u16);
                p.r[2] = !p.r[6];
                p.r[4] = p.r[4] & p.r[2];
                p.r[1] = 0x801A0000;
                p.w16_ram(0x696BF, 0, p.r[4] as u16);
                cur_pc = 0x80159408;
            }
            0x80159408 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5FC13];
                                p.w16(p.r[2].wrapping_add(0x00000194), p.r[7] as u16);
                p.w16(p.r[2].wrapping_add(0x00000196), p.r[6] as u16);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80159424(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80159424 => {
                cyc += 23;
                p.r[7] = p.r[4];
                p.r[4] = p.r[7] & 0xFF;
                p.r[2] = p.r[4] << 4;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5202;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[6] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5380;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r8(p.r[1]) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5200;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[5] as u16);
                p.r[2] = if p.r[4] < 0x00000010 { 1 } else { 0 };
                p.r[3] = p.r[3] | 0x3;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5380;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1], p.r[3] as u8);
                let b_taken = p.r[2] == 0u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                cur_pc = if b_taken { 0x80159490 } else { 0x80159480 };
            }
            0x80159480 => {
                cyc += 4;
                p.r[2] = 0x00000001;
                p.r[8] = p.r[2] << (p.r[4] & 31);
                p.r[6] = 0x00000000;
                cur_pc = 0x801594A0;
            }
            0x80159490 => {
                cyc += 4;
                p.r[8] = 0x00000000;
                p.r[3] = p.r[4].wrapping_add(0xFFFFFFF0);
                p.r[2] = 0x00000001;
                p.r[6] = p.r[2] << (p.r[3] & 31);
                cur_pc = 0x801594A0;
            }
            0x801594A0 => {
                cyc += 15;
                p.r[3] = p.r[7] & 0xFF;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = 0x801B0000;
                p.r[4] = p.ram[0x6CB44] & 0xFF;
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x0000000A;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A539C;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[3] as u16);
                let b_taken = p.r[4] == 0u32;
                p.r[5] = 0x00000000;
                cur_pc = if b_taken { 0x80159538 } else { 0x801594DC };
            }
            0x801594DC => {
                cyc += 1;
                p.r[3] = p.r[5] & 0xFFFF;
                cur_pc = 0x801594E0;
            }
            0x801594E0 => {
                cyc += 22;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53B3;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r8(p.r[1]) as u32;
                                p.r[3] = p.r[3] & 0x1;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53B3;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1], p.r[3] as u8);
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6CB44] & 0xFF;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = p.r[5] & 0xFFFF;
                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[5] & 0xFFFF;
                cur_pc = if b_taken { 0x801594E0 } else { 0x80159538 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80159538 => {
                cyc += 43;
                p.r[3] = p.r[7] & 0xFF;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x00000002;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53B3;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1], p.r[3] as u8);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A539A;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], 0u32 as u16);
                p.r[3] = 0x801A0000;
                p.r[3] = p.ram[0x696B9] & 0xFFFF;
                p.r[4] = 0x801A0000;
                p.r[4] = p.ram[0x696BB] & 0xFFFF;
                p.r[5] = 0x80200000;
                p.r[5] = p.ram[0x7EB4E] & 0xFFFF;
                p.r[2] = 0x80200000;
                p.r[2] = p.ram[0x7EB50] & 0xFFFF;
                p.r[3] = p.r[8] | p.r[3];
                p.r[1] = 0x801A0000;
                p.w16_ram(0x696B9, 0, p.r[3] as u16);
                p.r[4] = p.r[6] | p.r[4];
                p.r[1] = 0x801A0000;
                p.w16_ram(0x696BB, 0, p.r[4] as u16);
                p.r[3] = !p.r[3];
                p.r[5] = p.r[5] & p.r[3];
                p.r[1] = 0x80200000;
                p.w16_ram(0x7EB4E, 0, p.r[5] as u16);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5FC13];
                p.r[4] = !p.r[4];
                p.r[2] = p.r[2] & p.r[4];
                p.r[1] = 0x80200000;
                p.w16_ram(0x7EB50, 0, p.r[2] as u16);
                p.w16(p.r[3].wrapping_add(0x00000194), p.r[8] as u16);
                p.w16(p.r[3].wrapping_add(0x00000196), p.r[6] as u16);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801595E4 => {
                cyc += 19;
                p.r[4] = p.r[4] & 0xFF;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53B3;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1], 0u32 as u8);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5FC13];
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A539C;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], 0u32 as u16);
                p.w16(p.r[3].wrapping_add(0x00000194), 0u32 as u16);
                let j_tgt = p.r[31];
                p.w16(p.r[3].wrapping_add(0x00000196), 0u32 as u16);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80159630 => {
                cyc += 9;
                p.r[2] = 0x801B0000;
                p.r[2] = (p.ram[0x6CB54] >> 16) & 0xFF;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6CB58] & 0xFF;
                p.r[4] = 0x801B0000;
                p.r[4] = (p.ram[0x6CB58] >> 8) & 0xFF;
                p.r[2] = p.r[2].wrapping_add(0x0000003C);
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[3] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = if b_taken { 0x80159658 } else { 0x80159654 };
            }
            0x80159654 => {
                cyc += 1;
                p.r[4] = p.r[4].wrapping_add(0x00000007);
                cur_pc = 0x80159658;
            }
            0x80159658 => {
                cyc += 4;
                p.r[2] = 0x0000000C;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8015966C } else { 0x80159668 };
            }
            0x80159668 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80159668); return;
            }
            0x8015966C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x80159684 } else { 0x80159678 };
            }
            0x80159678 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x80159684 } else { 0x80159680 };
            }
            0x80159680 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80159680); return;
            }
            0x80159684 => {
                cyc += 6;
                p.r[6] = p.lo;
                p.r[5] = p.hi;
                p.r[3] = p.r[4] >> 3;
                p.r[2] = if p.r[3] < 0x00000010 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[5] << 4;
                cur_pc = if b_taken { 0x801596A0 } else { 0x8015969C };
            }
            0x8015969C => {
                cyc += 1;
                p.r[3] = 0x0000000F;
                cur_pc = 0x801596A0;
            }
            0x801596A0 => {
                cyc += 10;
                p.r[3] = p.r[3] & 0xFFFF;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.r[1] = 0x80180000;
                p.r[1] = 0x8017F050;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r16(p.r[1]) as u32;
                p.r[2] = p.r[6].wrapping_add(0xFFFFFFFB);
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x801596D0 } else { 0x801596C8 };
            }
            0x801596C8 => {
                cyc += 2;
                p.r[3] = p.r[3] << (p.r[2] & 31);
                cur_pc = 0x801596E4;
            }
            0x801596D0 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x801596E4 } else { 0x801596D8 };
            }
            0x801596D8 => {
                cyc += 3;
                p.r[3] = p.r[3] & 0xFFFF;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> (p.r[2] & 31)) as u32;
                cur_pc = 0x801596E4;
            }
            0x801596E4 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[3] & 0xFFFF;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801596ec(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801596EC => {
                cyc += 16;
                p.r[7] = p.r[4];
                p.r[3] = 0x801B0000;
                p.r[3] = (p.ram[0x6CB55] >> 24) & 0xFF;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CB57] & 0xFF;
                p.r[4] = 0x801B0000;
                p.r[4] = p.ram[0x6CAC7];
                p.r[3] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[3] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000005)) as u32;
                p.r[5] = p.r[5] & 0xFFFF;
                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[6] = 0x00000000;
                cur_pc = if b_taken { 0x80159730 } else { 0x8015972C };
            }
            0x8015972C => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000007);
                cur_pc = 0x80159730;
            }
            0x80159730 => {
                cyc += 4;
                p.r[5] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[5] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[5];
                cur_pc = if b_taken { 0x80159748 } else { 0x80159740 };
            }
            0x80159740 => {
                cyc += 2;
                p.r[6] = 0x00000001;
                p.r[4] = p.r[5].wrapping_add(0xFFFFFFF0);
                cur_pc = 0x80159748;
            }
            0x80159748 => {
                cyc += 10;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00000004)) as u32;
                p.r[2] = p.r[7].wrapping_add(0x0000003C);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[6].wrapping_add(p.r[2]);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = 0x0000000C;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x80159774 } else { 0x80159770 };
            }
            0x80159770 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80159770); return;
            }
            0x80159774 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x8015978C } else { 0x80159780 };
            }
            0x80159780 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x8015978C } else { 0x80159788 };
            }
            0x80159788 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80159788); return;
            }
            0x8015978C => {
                cyc += 16;
                p.r[2] = p.lo;
                p.r[3] = p.hi;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFB);
                p.r[1] = 0x80180000;
                p.r[1] = 0x8017F050;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[3] = p.r16(p.r[1]) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x801597D4 } else { 0x801597CC };
            }
            0x801597CC => {
                cyc += 2;
                p.r[3] = p.r[3] << (p.r[2] & 31);
                cur_pc = 0x801597E8;
            }
            0x801597D4 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x801597E8 } else { 0x801597DC };
            }
            0x801597DC => {
                cyc += 3;
                p.r[3] = p.r[3] & 0xFFFF;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> (p.r[2] & 31)) as u32;
                cur_pc = 0x801597E8;
            }
            0x801597E8 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[3] & 0xFFFF;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801597F0 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.r[3] = p.r[16] & 0xFF;
                p.r[2] = if p.r[3] < 0x00000018 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[17] = p.r[3] << 3;
                if b_taken { p.cycles = cyc; p.pc = 0x801599CC; return; }
                cur_pc = 0x80159814;
            }
            0x80159814 => {
                cyc += 30;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[6] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53A8;
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.r[2] = p.r8(p.r[1]) as u32;
                p.r[3] = 0x801B0000;
                p.r[3] = 0x801B2D57;
                p.w8_ram(0x6CB55, 24, p.r[2] as u8);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53AC;
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.r[2] = p.r8(p.r[1]) as u32;
                                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB57, 0, p.r[2] as u8);
                p.r[3] = (p.ram[0x6CB55] >> 24) & 0xFF;
                p.r[2] = p.r[16] & 0xFF;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CB5A, 16, p.r[2] as u16);
                p.r[2] = p.r[5] << 16;
                p.r[4] = 0x801B0000;
                p.r[4] = p.ram[0x6CB57] & 0xFF;
                p.r[5] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 4;
                let b_taken = (p.r[5] as i32) < 0;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                cur_pc = if b_taken { 0x80159904 } else { 0x8015988C };
            }
            0x8015988C => {
                cyc += 13;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6CAC7];
                p.r[2] = p.r[4] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x0000000D)) as u32;
                                p.op_mult(p.r[5], p.r[2]);
                p.r[3] = p.lo;
                                p.r[2] = 0x0000007F;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801598C4 } else { 0x801598C0 };
            }
            0x801598C0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801598C0); return;
            }
            0x801598C4 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x801598DC } else { 0x801598D0 };
            }
            0x801598D0 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x801598DC } else { 0x801598D8 };
            }
            0x801598D8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801598D8); return;
            }
            0x801598DC => {
                cyc += 10;
                p.r[3] = p.lo;
                p.r[4] = p.hi;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53A4;
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.r[2] = p.r16(p.r[1]) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r[4];
                p.cycles = cyc; p.pc = 0x80159978; return;
            }
            0x80159904 => {
                cyc += 13;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6CAC7];
                p.r[2] = p.r[4] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x0000000C)) as u32;
                                p.op_mult(p.r[5], p.r[2]);
                p.r[3] = p.lo;
                                p.r[2] = 0x0000007F;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8015993C; return; }
                cur_pc = 0x80159938;
            }
            0x80159938 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80159938); return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015993c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015993C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x80159954 } else { 0x80159948 };
            }
            0x80159948 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x80159954 } else { 0x80159950 };
            }
            0x80159950 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80159950); return;
            }
            0x80159954 => {
                cyc += 9;
                p.r[3] = p.lo;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53A4;
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.r[2] = p.r16(p.r[1]) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[3] = p.r[3].wrapping_add(0x0000007F);
                cur_pc = 0x80159978;
            }
            0x80159978 => {
                cyc += 5;
                p.r[4] = p.r[2] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[3] << 16;
                p.r[31] = 0x8015998C;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x801596EC; return;
            }
            0x8015998C => {
                cyc += 16;
                p.r[3] = p.r[17] << 1;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5204;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1], p.r[2] as u16);
                p.r[3] = p.r[16] & 0xFF;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5380;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r8(p.r[1]) as u32;
                                p.r[2] = p.r[2] | 0x4;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5380;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1], p.r[2] as u8);
                cur_pc = 0x801599CC;
            }
            0x801599CC => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801599E0 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801599E8 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801599F0 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801599F8 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80159A00 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80159A14;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x801599E8; return;
            }
            0x80159A14 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80159A24 => {
                cyc += 9;
                p.r[11] = p.r[4];
                p.r[8] = p.r[5];
                p.r[9] = p.r[6];
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[6] = p.r[6] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                let b_taken = p.r[5] == p.r[6];
                p.r[10] = p.r[7];
                if b_taken { p.cycles = cyc; p.pc = 0x80159BEC; return; }
                cur_pc = 0x80159A48;
            }
            0x80159A48 => {
                cyc += 25;
                p.r[3] = p.r[4] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x00000001;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53B4;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[3] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53BC;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[8] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53BE;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[9] as u16);
                p.r[2] = p.r[7] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[5].wrapping_sub(p.r[6]);
                let b_taken = (p.r[2] as i32) < 0;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                cur_pc = if b_taken { 0x80159ABC } else { 0x80159AAC };
            }
            0x80159AAC => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[10] << 16;
                cur_pc = if b_taken { 0x80159ACC } else { 0x80159AB4 };
            }
            0x80159AB4 => {
                cyc += 2;
                p.r[4] = p.r[8] << 16;
                p.cycles = cyc; p.pc = 0x80159B6C; return;
            }
            0x80159ABC => {
                cyc += 4;
                p.r[2] = p.r[6].wrapping_sub(p.r[5]);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[10] << 16;
                if b_taken { p.cycles = cyc; p.pc = 0x80159B68; return; }
                cur_pc = 0x80159ACC;
            }
            0x80159ACC => {
                cyc += 9;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[3] = p.r[8] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[9] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.op_div(p.r[4], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x80159AF4 } else { 0x80159AF0 };
            }
            0x80159AF0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80159AF0); return;
            }
            0x80159AF4 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x80159B0C } else { 0x80159B00 };
            }
            0x80159B00 => {
                cyc += 2;
                let b_taken = p.r[4] != p.r[1];
                cur_pc = if b_taken { 0x80159B0C } else { 0x80159B08 };
            }
            0x80159B08 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80159B08); return;
            }
            0x80159B0C => {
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
                p.r[1] = 0x801A53B6;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[3] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53B8;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[4] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53BA;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[4] as u16);
                p.cycles = cyc; p.pc = 0x80159BEC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80159b68(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80159B68 => {
                cyc += 1;
                p.r[4] = p.r[8] << 16;
                cur_pc = 0x80159B6C;
            }
            0x80159B6C => {
                cyc += 9;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[9] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r[10] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[4], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80159B94 } else { 0x80159B90 };
            }
            0x80159B90 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80159B90); return;
            }
            0x80159B94 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x80159BAC } else { 0x80159BA0 };
            }
            0x80159BA0 => {
                cyc += 2;
                let b_taken = p.r[4] != p.r[1];
                cur_pc = if b_taken { 0x80159BAC } else { 0x80159BA8 };
            }
            0x80159BA8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80159BA8); return;
            }
            0x80159BAC => {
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
                p.r[1] = 0x801A53B8;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53B6;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[4] as u16);
                cur_pc = 0x80159BEC;
            }
            0x80159BEC => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80159BF4 => {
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
                p.r[1] = 0x801A53B8;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = (p.r16(p.r[1]) as i16 as i32) as u32;
                p.r[8] = p.r[3] << 3;
                let b_taken = p.r[2] == 0u32;
                p.r[7] = p.r[4];
                cur_pc = if b_taken { 0x80159C88 } else { 0x80159C30 };
            }
            0x80159C30 => {
                cyc += 13;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53BA;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = p.r16(p.r[1]) as u32;
                                p.r[3] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53BA;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w16(p.r[1], p.r[3] as u16);
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                if b_taken { p.cycles = cyc; p.pc = 0x80159FC0; return; }
                cur_pc = 0x80159C64;
            }
            0x80159C64 => {
                cyc += 9;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53B8;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = p.r16(p.r[1]) as u32;
                                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53BA;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w16(p.r[1], p.r[2] as u16);
                cur_pc = 0x80159C88;
            }
            0x80159C88 => {
                cyc += 19;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53BC;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[3] = p.r16(p.r[1]) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53B6;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = p.r16(p.r[1]) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53B6;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[4] = (p.r16(p.r[1]) as i16 as i32) as u32;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53BC;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w16(p.r[1], p.r[2] as u16);
                let b_taken = (p.r[4] as i32) <= 0;
                cur_pc = if b_taken { 0x80159D00 } else { 0x80159CD4 };
            }
            0x80159CD4 => {
                cyc += 9;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53BE;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[3] = (p.r16(p.r[1]) as i16 as i32) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[3];
                cur_pc = if b_taken { 0x80159D50 } else { 0x80159CF8 };
            }
            0x80159CF8 => {
                cyc += 2;
                cur_pc = 0x80159D30;
            }
            0x80159D00 => {
                cyc += 2;
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[3] = p.r[7] << 16;
                cur_pc = if b_taken { 0x80159D54 } else { 0x80159D08 };
            }
            0x80159D08 => {
                cyc += 10;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53BE;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[3] = (p.r16(p.r[1]) as i16 as i32) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[3];
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.r[3] = p.r[7] << 16;
                cur_pc = if b_taken { 0x80159D54 } else { 0x80159D30 };
            }
            0x80159D30 => {
                cyc += 8;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53BC;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w16(p.r[1], p.r[4] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53B4;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w16(p.r[1], 0u32 as u16);
                cur_pc = 0x80159D50;
            }
            0x80159D50 => {
                cyc += 1;
                p.r[3] = p.r[7] << 16;
                cur_pc = 0x80159D54;
            }
            0x80159D54 => {
                cyc += 26;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53BC;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r16(p.r[1]) as u32;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CAC4];
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB55, 0, p.r[3] as u8);
                p.r[4] = p.r8(p.r[2].wrapping_add(0x00000018)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[4] << 14;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                p.r[4] = 0x00003F01;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x80159DC0 } else { 0x80159DBC };
            }
            0x80159DBC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80159DBC); return;
            }
            0x80159DC0 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x80159DD8 } else { 0x80159DCC };
            }
            0x80159DCC => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x80159DD8 } else { 0x80159DD4 };
            }
            0x80159DD4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80159DD4); return;
            }
            0x80159DD8 => {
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
                p.cycles = cyc; p.pc = if b_taken { 0x80159E20 } else { 0x80159E1C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80159e1c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80159E1C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80159E1C); return;
            }
            0x80159E20 => {
                cyc += 7;
                p.r[3] = p.lo;
                p.r[4] = 0x801B0000;
                p.r[4] = (p.ram[0x6CB57] >> 16) & 0xFF;
                                p.r[2] = if p.r[4] < 0x00000040 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.op_mult(p.r[3], p.r[4]);
                cur_pc = if b_taken { 0x80159E50 } else { 0x80159E3C };
            }
            0x80159E3C => {
                cyc += 5;
                p.r[2] = p.lo;
                                p.r[5] = p.r[3];
                p.r[6] = p.r[2] >> 6;
                cur_pc = 0x80159E6C;
            }
            0x80159E50 => {
                cyc += 7;
                p.r[2] = 0x0000007F;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                p.r[6] = p.r[3];
                p.r[5] = p.r[2] >> 6;
                cur_pc = 0x80159E6C;
            }
            0x80159E6C => {
                cyc += 6;
                p.r[4] = 0x801B0000;
                p.r[4] = (p.ram[0x6CB56] >> 24) & 0xFF;
                                p.r[2] = if p.r[4] < 0x00000040 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[6] & 0xFFFF;
                cur_pc = if b_taken { 0x80159EA8 } else { 0x80159E84 };
            }
            0x80159E84 => {
                cyc += 6;
                p.op_mult(p.r[2], p.r[4]);
                p.r[2] = p.lo;
                                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[6] = p.r[2] >> 6;
                cur_pc = if b_taken { 0x80159ED4 } else { 0x80159E9C };
            }
            0x80159E9C => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_add(0x0000003F);
                p.r[6] = p.r[2] >> 6;
                cur_pc = 0x80159ED4;
            }
            0x80159EA8 => {
                cyc += 9;
                p.r[3] = p.r[5] & 0xFFFF;
                p.r[2] = 0x0000007F;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[5] = p.r[2] >> 6;
                cur_pc = if b_taken { 0x80159ED4 } else { 0x80159ECC };
            }
            0x80159ECC => {
                cyc += 2;
                p.r[2] = p.r[2].wrapping_add(0x0000003F);
                p.r[5] = p.r[2] >> 6;
                cur_pc = 0x80159ED4;
            }
            0x80159ED4 => {
                cyc += 6;
                p.r[4] = 0x801B0000;
                p.r[4] = (p.ram[0x6CB55] >> 8) & 0xFF;
                                p.r[2] = if p.r[4] < 0x00000040 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[6] & 0xFFFF;
                cur_pc = if b_taken { 0x80159F10 } else { 0x80159EEC };
            }
            0x80159EEC => {
                cyc += 6;
                p.op_mult(p.r[2], p.r[4]);
                p.r[2] = p.lo;
                                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[6] = p.r[2] >> 6;
                cur_pc = if b_taken { 0x80159F3C } else { 0x80159F04 };
            }
            0x80159F04 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_add(0x0000003F);
                p.r[6] = p.r[2] >> 6;
                cur_pc = 0x80159F3C;
            }
            0x80159F10 => {
                cyc += 9;
                p.r[3] = p.r[5] & 0xFFFF;
                p.r[2] = 0x0000007F;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[5] = p.r[2] >> 6;
                cur_pc = if b_taken { 0x80159F3C } else { 0x80159F34 };
            }
            0x80159F34 => {
                cyc += 2;
                p.r[2] = p.r[2].wrapping_add(0x0000003F);
                p.r[5] = p.r[2] >> 6;
                cur_pc = 0x80159F3C;
            }
            0x80159F3C => {
                cyc += 5;
                p.r[3] = 0x801B0000;
                p.r[3] = (p.ram[0x6AE4F] as i16 as i32) as u32;
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] != p.r[2];
                p.r[4] = p.r[8] << 16;
                cur_pc = if b_taken { 0x80159F70 } else { 0x80159F50 };
            }
            0x80159F50 => {
                cyc += 5;
                p.r[3] = p.r[6] & 0xFFFF;
                p.r[2] = p.r[5] & 0xFFFF;
                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80159F6C } else { 0x80159F64 };
            }
            0x80159F64 => {
                cyc += 2;
                p.r[5] = p.r[6];
                cur_pc = 0x80159F70;
            }
            0x80159F6C => {
                cyc += 1;
                p.r[6] = p.r[5];
                cur_pc = 0x80159F70;
            }
            0x80159F70 => {
                cyc += 20;
                p.r[4] = ((p.r[4] as i32) >> 15) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A5202;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w16(p.r[1], p.r[6] as u16);
                p.r[3] = p.r[7] << 16;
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
                cur_pc = 0x80159FC0;
            }
            0x80159FC0 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80159FC8 => {
                cyc += 9;
                p.r[11] = p.r[4];
                p.r[8] = p.r[5];
                p.r[9] = p.r[6];
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[6] = p.r[6] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                let b_taken = p.r[5] == p.r[6];
                p.r[10] = p.r[7];
                if b_taken { p.cycles = cyc; p.pc = 0x8015A190; return; }
                cur_pc = 0x80159FEC;
            }
            0x80159FEC => {
                cyc += 25;
                p.r[3] = p.r[4] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x00000001;
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53C0;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[3] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53C8;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[8] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = 0x801A53CA;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1], p.r[9] as u16);
                p.r[2] = p.r[7] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[5].wrapping_sub(p.r[6]);
                let b_taken = (p.r[2] as i32) < 0;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                p.cycles = cyc; p.pc = if b_taken { 0x8015A060 } else { 0x8015A050 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

