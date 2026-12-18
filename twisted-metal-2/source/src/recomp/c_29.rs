// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800FC084 {
        if v_pc >= 0x800FAD5C && v_pc <= 0x800FB014 { f_800fad5c(p); return; }
        if v_pc >= 0x800FB020 && v_pc <= 0x800FB27C { f_800fb020(p); return; }
        if v_pc >= 0x800FB2D4 && v_pc <= 0x800FB554 { f_800fb2d4(p); return; }
        if v_pc >= 0x800FB588 && v_pc <= 0x800FB818 { f_800fb588(p); return; }
        if v_pc >= 0x800FB82C && v_pc <= 0x800FBA64 { f_800fb82c(p); return; }
        if v_pc >= 0x800FBAE0 && v_pc <= 0x800FBCC8 { f_800fbae0(p); return; }
        if v_pc >= 0x800FBCD0 && v_pc <= 0x800FBDF4 { f_800fbcd0(p); return; }
        if v_pc >= 0x800FBDFC && v_pc <= 0x800FC03C { f_800fbdfc(p); return; }
    } else {
        if v_pc >= 0x800FC084 && v_pc <= 0x800FC314 { f_800fc084(p); return; }
        if v_pc >= 0x800FC32C && v_pc <= 0x800FC59C { f_800fc32c(p); return; }
        if v_pc >= 0x800FC5C4 && v_pc <= 0x800FC7D4 { f_800fc5c4(p); return; }
        if v_pc >= 0x800FC87C && v_pc <= 0x800FCA70 { f_800fc87c(p); return; }
        if v_pc >= 0x800FCA90 && v_pc <= 0x800FCB84 { f_800fca90(p); return; }
        if v_pc >= 0x800FCBAC && v_pc <= 0x800FCCDC { f_800fcbac(p); return; }
        if v_pc >= 0x800FCCE8 && v_pc <= 0x800FCE30 { f_800fcce8(p); return; }
        if v_pc >= 0x800FCE58 && v_pc <= 0x800FD044 { f_800fce58(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800fad5c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FAD5C => {
                p.cycles += 28;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.r[5] = 0u32 | 0x1;
                p.r[2] = 0u32 | 0x4;
                p.r[6] = p.r[19].wrapping_add(p.r[17]);
                p.r[3] = p.r[8].wrapping_add(p.r[17]);
                p.r[3] = p.r[18].wrapping_add(p.r[3]);
                p.r[8] = 0x80180000;
                p.r[8] = p.r[8].wrapping_add(0x00002C70);
                p.r[3] = p.r[3].wrapping_add(p.r[8]);
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x64;
                p.w8(p.r[3].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00002F16)) as u32;
                p.r[19] = p.r[19].wrapping_add(0x00000014);
                p.r[22] = p.r[22].wrapping_add(0x00000001);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.w16(p.r[1].wrapping_add(0x00002C7E), p.r[2] as u16);
                p.r[6] = 0u32 | 0x24;
                p.r[2] = 0u32 | 0x96;
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[6] as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000006), p.r[6] as u8);
                p.r[31] = 0x800FADCC;
                p.r[18] = p.r[18].wrapping_add(0x00000014);
                p.pc = 0x80144C54;
                return;
            }
            0x800FADCC => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800FADD8;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80144C7C;
                return;
            }
            0x800FADD8 => {
                p.cycles += 3;
                p.r[2] = if (p.r[22] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000014);
                p.pc = if b_taken { 0x800FAD5C } else { 0x800FADE4 };
                if p.cycles >= p.next_event { return; }
            }
            0x800FADE4 => {
                p.cycles += 18;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000080));
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0x00002E00);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[16] = p.r[8].wrapping_sub(p.r[20]);
                p.r[16] = p.r[16] << 3;
                p.r[16] = p.r[16].wrapping_sub(p.r[20]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_sub(p.r[20]);
                p.r[16] = p.r[16] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[7] = p.r16(p.r[1].wrapping_add(0x00002F14)) as u32;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r[16].wrapping_add(p.r[4]);
                p.r[4] = p.r[4].wrapping_add(p.r[30]);
                p.r[31] = 0x800FAE2C;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x8014215C;
                return;
            }
            0x800FAE2C => {
                p.cycles += 8;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x000029EC)) as i16 as i32) as u32;
                p.r[30] = p.r[30].wrapping_add(0x0000000C);
                p.r[21] = p.r[21].wrapping_add(0x00000001);
                p.r[2] = if (p.r[21] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[23] = p.r[23].wrapping_add(0x00000028);
                p.pc = if b_taken { 0x800FAD20 } else { 0x800FAE4C };
                if b_taken { return; }
            }
            0x800FAE4C => {
                p.cycles += 15;
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000070)) as u32;
                p.r[21] = 0u32.wrapping_add(0u32);
                p.r[19] = 0x80180000;
                p.r[19] = p.r[19].wrapping_add(0x00002FC8);
                p.r[3] = p.r[8] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[18] = p.r[2] << 2;
                p.r[17] = p.r[18].wrapping_add(p.r[19]);
                p.r[16] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800FAE88;
            }
            0x800FAE88 => {
                p.cycles += 20;
                p.r[6] = p.r[16].wrapping_add(p.r[19]);
                p.r[2] = 0u32 | 0x4;
                p.w8(p.r[6].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x64;
                p.w8(p.r[6].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00002F16)) as u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x1;
                p.r[3] = 0u32 | 0x24;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00002FD6), p.r[2] as u16);
                p.r[2] = 0u32 | 0x96;
                p.w8(p.r[6].wrapping_add(0x00000004), p.r[3] as u8);
                p.w8(p.r[6].wrapping_add(0x00000005), p.r[2] as u8);
                p.w8(p.r[6].wrapping_add(0x00000006), p.r[3] as u8);
                p.r[31] = 0x800FAED8;
                p.r[21] = p.r[21].wrapping_add(0x00000001);
                p.pc = 0x80144C54;
                return;
            }
            0x800FAED8 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800FAEE4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80144C7C;
                return;
            }
            0x800FAEE4 => {
                p.cycles += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000014);
                p.r[2] = if (p.r[21] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000014);
                p.pc = if b_taken { 0x800FAE88 } else { 0x800FAEF4 };
                if p.cycles >= p.next_event { return; }
            }
            0x800FAEF4 => {
                p.cycles += 21;
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000070)) as u32;
                                p.r[3] = p.r[8] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[16] = p.r[2] << 2;
                p.r[17] = 0x80180000;
                p.r[17] = p.r[17].wrapping_add(0x00002FF0);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[7] = p.r16(p.r[1].wrapping_add(0x00002F14)) as u32;
                p.r[4] = p.r[16].wrapping_add(p.r[17]);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x800FAF48;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x8014215C;
                return;
            }
            0x800FAF48 => {
                p.cycles += 7;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000068));
                                p.r[4] = p.r32(p.r[8].wrapping_add(0x00000028));
                p.r[21] = 0u32.wrapping_add(0u32);
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[31] = 0x800FAF64;
                p.r[6] = 0u32 | 0xA;
                p.pc = 0x8014E130;
                return;
            }
            0x800FAF64 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x000029EC), p.r[2] as u16);
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = p.r[17].wrapping_add(0xFFFFFC08);
                p.pc = if b_taken { 0x800FB054 } else { 0x800FAF7C };
                if b_taken { return; }
            }
            0x800FAF7C => {
                p.cycles += 4;
                p.r[23] = p.r[17].wrapping_add(0xFFFFFB40);
                p.r[22] = p.r[16].wrapping_add(p.r[2]);
                p.r[20] = p.r[16].wrapping_add(0u32);
                p.r[19] = 0u32.wrapping_add(0u32);
                p.pc = 0x800FAF8C;
            }
            0x800FAF8C => {
                p.cycles += 34;
                p.r[2] = p.r[16].wrapping_add(p.r[23]);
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
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[17].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000003)) as u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[3] = p.r[20].wrapping_add(p.r[23]);
                p.r[20] = p.r[20].wrapping_add(0x00000014);
                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[17].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = 0u32 | 0x80;
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000006), p.r[2] as u8);
                p.r[31] = 0x800FB014;
                p.r[19] = p.r[19].wrapping_add(0x00000014);
                p.pc = 0x80144C7C;
                return;
            }
            0x800FB014 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800FB020;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80144C54;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fb020(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FB020 => {
                p.cycles += 6;
                p.r[7] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x800FB038;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x8014215C;
                return;
            }
            0x800FB038 => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x000029EC)) as i16 as i32) as u32;
                p.r[21] = p.r[21].wrapping_add(0x00000001);
                p.r[2] = if (p.r[21] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[22] = p.r[22].wrapping_add(0x0000000C);
                p.pc = if b_taken { 0x800FAF8C } else { 0x800FB054 };
                if b_taken { return; }
            }
            0x800FB054 => {
                p.cycles += 8;
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000070)) as u32;
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[2] = p.r[8].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[29].wrapping_add(0x00000070), p.r[2] as u16);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800FAA88 } else { 0x800FB074 };
                if b_taken { return; }
            }
            0x800FB074 => {
                p.cycles += 2;
                p.r[31] = 0x800FB07C;
                p.pc = 0x800FB0B0;
                return;
            }
            0x800FB07C => {
                p.cycles += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x000000C4));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x000000C0));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x000000BC));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x000000B8));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x000000B4));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x000000B0));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x000000AC));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x000000A8));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x000000A4));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x000000A0));
                p.r[29] = p.r[29].wrapping_add(0x000000C8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FB0B0 => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[31] = 0x800FB0E0;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.pc = 0x800D1C18;
                return;
            }
            0x800FB0E0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[22] = 0u32 | 0x5;
                p.pc = if b_taken { 0x800FB12C } else { 0x800FB0E8 };
            }
            0x800FB0E8 => {
                p.cycles += 4;
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0x00003EE8);
                p.r[31] = 0x800FB0F8;
                p.pc = 0x80144CF4;
                return;
            }
            0x800FB0F8 => {
                p.cycles += 13;
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00003EEC), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00003EED), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00003EEE), 0u32 as u8);
                p.r[2] = 0x80180000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00003EEF)) as u32;
                                p.r[2] = p.r[2] & 0xFD;
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00003EEF), p.r[2] as u8);
                p.r[22] = 0u32 | 0x5;
                p.pc = 0x800FB12C;
            }
            0x800FB12C => {
                p.cycles += 10;
                p.r[20] = 0u32 | 0xA;
                p.r[30] = 0u32 | 0x10E;
                p.r[23] = 0u32 | 0x13E;
                p.r[19] = 0x80180000;
                p.r[19] = p.r[19].wrapping_add(0x00002914);
                p.r[8] = p.r[19].wrapping_add(0x00000594);
                p.r[21] = p.r[19].wrapping_add(0u32);
                p.r[18] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[8]);
                p.pc = 0x800FB154;
            }
            0x800FB154 => {
                p.cycles += 8;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x1;
                p.r[8] = 0u32 | 0x8;
                p.w8(p.r[21].wrapping_add(0x00000003), p.r[8] as u8);
                p.r[8] = 0u32 | 0x38;
                p.w8(p.r[21].wrapping_add(0x00000007), p.r[8] as u8);
                p.r[31] = 0x800FB174;
                p.r[16] = p.r[19].wrapping_add(0x00000024);
                p.pc = 0x80144C54;
                return;
            }
            0x800FB174 => {
                p.cycles += 8;
                p.r[16] = p.r[18].wrapping_add(p.r[16]);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x1;
                p.w8(p.r[16].wrapping_add(0x00000003), p.r[22] as u8);
                p.r[8] = 0u32 | 0x28;
                p.w8(p.r[16].wrapping_add(0x00000007), p.r[8] as u8);
                p.r[31] = 0x800FB194;
                p.pc = 0x80144C54;
                return;
            }
            0x800FB194 => {
                p.cycles += 22;
                p.r[4] = p.r[19].wrapping_add(0x0000003C);
                p.r[4] = p.r[18].wrapping_add(p.r[4]);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[3] = 0u32 | 0x9;
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[3] as u16);
                p.r[8] = 0u32 | 0xD6;
                p.r[2] = 0u32 | 0x51;
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[8] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000C), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[8] as u16);
                p.w16(p.r[16].wrapping_add(0x00000010), p.r[3] as u16);
                p.r[8] = 0u32 | 0xE2;
                p.w16(p.r[16].wrapping_add(0x00000012), p.r[8] as u16);
                p.w16(p.r[16].wrapping_add(0x00000014), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x00000016), p.r[8] as u16);
                p.w8(p.r[16].wrapping_add(0x00000004), p.r[20] as u8);
                p.w8(p.r[16].wrapping_add(0x00000005), p.r[20] as u8);
                p.w8(p.r[16].wrapping_add(0x00000006), p.r[20] as u8);
                p.r[31] = 0x800FB1EC;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x8014215C;
                return;
            }
            0x800FB1EC => {
                p.cycles += 9;
                p.r[4] = p.r[19].wrapping_add(0x00000048);
                p.r[4] = p.r[18].wrapping_add(p.r[4]);
                p.r[5] = 0u32 | 0x1;
                p.r[8] = 0u32 | 0x8;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[8] as u8);
                p.r[8] = 0u32 | 0x38;
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[8] as u8);
                p.r[31] = 0x800FB210;
                p.r[16] = p.r[19].wrapping_add(0x0000006C);
                p.pc = 0x80144C54;
                return;
            }
            0x800FB210 => {
                p.cycles += 8;
                p.r[16] = p.r[18].wrapping_add(p.r[16]);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x1;
                p.w8(p.r[16].wrapping_add(0x00000003), p.r[22] as u8);
                p.r[8] = 0u32 | 0x28;
                p.w8(p.r[16].wrapping_add(0x00000007), p.r[8] as u8);
                p.r[31] = 0x800FB230;
                p.pc = 0x80144C54;
                return;
            }
            0x800FB230 => {
                p.cycles += 10;
                p.r[4] = p.r[19].wrapping_add(0x00000084);
                p.r[4] = p.r[18].wrapping_add(p.r[4]);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w8(p.r[16].wrapping_add(0x00000004), p.r[20] as u8);
                p.w8(p.r[16].wrapping_add(0x00000005), p.r[20] as u8);
                p.w8(p.r[16].wrapping_add(0x00000006), p.r[20] as u8);
                p.r[31] = 0x800FB258;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x8014215C;
                return;
            }
            0x800FB258 => {
                p.cycles += 9;
                p.r[16] = p.r[19].wrapping_add(0xFFFFFFDC);
                p.r[16] = p.r[18].wrapping_add(p.r[16]);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x1;
                p.w8(p.r[16].wrapping_add(0x00000003), p.r[22] as u8);
                p.r[8] = 0u32 | 0x28;
                p.w8(p.r[16].wrapping_add(0x00000007), p.r[8] as u8);
                p.r[31] = 0x800FB27C;
                p.pc = 0x80144C54;
                return;
            }
            0x800FB27C => {
                p.cycles += 22;
                p.r[4] = p.r[19].wrapping_add(0xFFFFFFF4);
                p.r[4] = p.r[18].wrapping_add(p.r[4]);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[3] = 0u32 | 0x54;
                p.r[2] = 0u32 | 0x13;
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[3] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[8] = 0u32 | 0xD6;
                p.w16(p.r[16].wrapping_add(0x0000000C), p.r[8] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x22;
                p.w16(p.r[16].wrapping_add(0x00000010), p.r[3] as u16);
                p.w16(p.r[16].wrapping_add(0x00000012), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x00000014), p.r[8] as u16);
                p.w16(p.r[16].wrapping_add(0x00000016), p.r[2] as u16);
                p.w8(p.r[16].wrapping_add(0x00000004), p.r[20] as u8);
                p.w8(p.r[16].wrapping_add(0x00000005), p.r[20] as u8);
                p.w8(p.r[16].wrapping_add(0x00000006), p.r[20] as u8);
                p.r[31] = 0x800FB2D4;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x8014215C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fb2d4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FB2D4 => {
                p.cycles += 9;
                p.r[4] = p.r[19].wrapping_add(0x00000090);
                p.r[4] = p.r[18].wrapping_add(p.r[4]);
                p.r[5] = 0u32 | 0x1;
                p.r[8] = 0u32 | 0x8;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[8] as u8);
                p.r[8] = 0u32 | 0x38;
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[8] as u8);
                p.r[31] = 0x800FB2F8;
                p.r[16] = p.r[19].wrapping_add(0x000000B4);
                p.pc = 0x80144C54;
                return;
            }
            0x800FB2F8 => {
                p.cycles += 8;
                p.r[16] = p.r[18].wrapping_add(p.r[16]);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x1;
                p.w8(p.r[16].wrapping_add(0x00000003), p.r[22] as u8);
                p.r[8] = 0u32 | 0x28;
                p.w8(p.r[16].wrapping_add(0x00000007), p.r[8] as u8);
                p.r[31] = 0x800FB318;
                p.pc = 0x80144C54;
                return;
            }
            0x800FB318 => {
                p.cycles += 20;
                p.r[4] = p.r[19].wrapping_add(0x000000CC);
                p.r[4] = p.r[18].wrapping_add(p.r[4]);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[2] = 0u32 | 0x95;
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[30] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000C), p.r[23] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x9C;
                p.w16(p.r[16].wrapping_add(0x00000010), p.r[30] as u16);
                p.w16(p.r[16].wrapping_add(0x00000012), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x00000014), p.r[23] as u16);
                p.w16(p.r[16].wrapping_add(0x00000016), p.r[2] as u16);
                p.w8(p.r[16].wrapping_add(0x00000004), p.r[20] as u8);
                p.w8(p.r[16].wrapping_add(0x00000005), p.r[20] as u8);
                p.w8(p.r[16].wrapping_add(0x00000006), p.r[20] as u8);
                p.r[31] = 0x800FB368;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x8014215C;
                return;
            }
            0x800FB368 => {
                p.cycles += 13;
                p.r[2] = p.r[19].wrapping_add(0x00000564);
                p.r[16] = p.r[18].wrapping_add(p.r[2]);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x1;
                p.w8(p.r[16].wrapping_add(0x00000003), p.r[22] as u8);
                p.r[8] = 0u32 | 0x28;
                p.r[2] = p.r[19].wrapping_add(0x0000057C);
                p.r[17] = p.r[18].wrapping_add(p.r[2]);
                p.w8(p.r[16].wrapping_add(0x00000007), p.r[8] as u8);
                p.w8(p.r[17].wrapping_add(0x00000003), p.r[22] as u8);
                p.w8(p.r[17].wrapping_add(0x00000007), p.r[8] as u8);
                p.r[31] = 0x800FB39C;
                p.pc = 0x80144C54;
                return;
            }
            0x800FB39C => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0x00000018);
                p.r[31] = 0x800FB3A8;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80144C54;
                return;
            }
            0x800FB3A8 => {
                p.cycles += 16;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[2] = 0u32 | 0x64;
                p.w8(p.r[16].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000005), p.r[2] as u8);
                p.r[2] = 0u32 | 0x15;
                p.w8(p.r[16].wrapping_add(0x00000006), p.r[2] as u8);
                p.r[2] = 0u32 | 0x11;
                p.w8(p.r[17].wrapping_add(0x00000004), p.r[2] as u8);
                p.r[2] = 0u32 | 0x26;
                p.w8(p.r[17].wrapping_add(0x00000005), p.r[2] as u8);
                p.w8(p.r[17].wrapping_add(0x00000006), p.r[22] as u8);
                p.r[31] = 0x800FB3E8;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x8014215C;
                return;
            }
            0x800FB3E8 => {
                p.cycles += 2;
                p.r[31] = 0x800FB3F0;
                p.pc = 0x800D1C18;
                return;
            }
            0x800FB3F0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x111;
                p.pc = if b_taken { 0x800FB45C } else { 0x800FB3F8 };
            }
            0x800FB3F8 => {
                p.cycles += 23;
                p.r[2] = 0u32 | 0xA0;
                p.r[3] = 0u32 | 0x13B;
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[4] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000C), p.r[3] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x00000010), p.r[4] as u16);
                p.r[8] = 0u32 | 0xE2;
                p.w16(p.r[16].wrapping_add(0x00000012), p.r[8] as u16);
                p.w16(p.r[16].wrapping_add(0x00000014), p.r[3] as u16);
                p.r[2] = 0u32 | 0x9D;
                p.w16(p.r[16].wrapping_add(0x00000016), p.r[8] as u16);
                p.w16(p.r[17].wrapping_add(0x00000008), p.r[30] as u16);
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[2] as u16);
                p.w16(p.r[17].wrapping_add(0x0000000C), p.r[23] as u16);
                p.w16(p.r[17].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = 0u32 | 0xE5;
                p.w16(p.r[17].wrapping_add(0x00000010), p.r[30] as u16);
                p.w16(p.r[17].wrapping_add(0x00000012), p.r[2] as u16);
                p.w16(p.r[17].wrapping_add(0x00000014), p.r[23] as u16);
                p.w16(p.r[17].wrapping_add(0x00000016), p.r[2] as u16);
                p.r[31] = 0x800FB454;
                p.pc = 0x800FB8AC;
                return;
            }
            0x800FB454 => {
                p.cycles += 2;
                p.pc = 0x800FB528;
            }
            0x800FB45C => {
                p.cycles += 2;
                p.r[31] = 0x800FB464;
                p.pc = 0x800D1C18;
                return;
            }
            0x800FB464 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = 0u32 | 0x111;
                p.pc = if b_taken { 0x800FB4D4 } else { 0x800FB470 };
            }
            0x800FB470 => {
                p.cycles += 25;
                p.r[4] = 0u32 | 0x71;
                p.r[2] = 0u32 | 0xA0;
                p.r[3] = 0u32 | 0x9B;
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[4] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000C), p.r[3] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x00000010), p.r[4] as u16);
                p.r[8] = 0u32 | 0xE2;
                p.w16(p.r[16].wrapping_add(0x00000012), p.r[8] as u16);
                p.w16(p.r[16].wrapping_add(0x00000014), p.r[3] as u16);
                p.r[4] = 0u32 | 0x6E;
                p.r[2] = 0u32 | 0x9D;
                p.r[3] = 0u32 | 0x9E;
                p.w16(p.r[16].wrapping_add(0x00000016), p.r[8] as u16);
                p.w16(p.r[17].wrapping_add(0x00000008), p.r[4] as u16);
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[2] as u16);
                p.w16(p.r[17].wrapping_add(0x0000000C), p.r[3] as u16);
                p.w16(p.r[17].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = 0u32 | 0xE5;
                p.w16(p.r[17].wrapping_add(0x00000010), p.r[4] as u16);
                p.w16(p.r[17].wrapping_add(0x00000012), p.r[2] as u16);
                p.w16(p.r[17].wrapping_add(0x00000014), p.r[3] as u16);
                p.pc = 0x800FB524;
            }
            0x800FB4D4 => {
                p.cycles += 20;
                p.r[2] = 0u32 | 0x2D;
                p.r[3] = 0u32 | 0x13B;
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[4] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000C), p.r[3] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x6F;
                p.w16(p.r[16].wrapping_add(0x00000010), p.r[4] as u16);
                p.w16(p.r[16].wrapping_add(0x00000012), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x00000014), p.r[3] as u16);
                p.w16(p.r[16].wrapping_add(0x00000016), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2A;
                p.w16(p.r[17].wrapping_add(0x00000008), p.r[30] as u16);
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[2] as u16);
                p.w16(p.r[17].wrapping_add(0x0000000C), p.r[23] as u16);
                p.w16(p.r[17].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x72;
                p.w16(p.r[17].wrapping_add(0x00000010), p.r[30] as u16);
                p.w16(p.r[17].wrapping_add(0x00000012), p.r[2] as u16);
                p.w16(p.r[17].wrapping_add(0x00000014), p.r[23] as u16);
                p.pc = 0x800FB524;
            }
            0x800FB524 => {
                p.cycles += 1;
                p.w16(p.r[17].wrapping_add(0x00000016), p.r[2] as u16);
                p.pc = 0x800FB528;
            }
            0x800FB528 => {
                p.cycles += 11;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[8] = p.r[8].wrapping_add(0x0000076C);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[8]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[21] = p.r[21].wrapping_add(0x0000076C);
                p.r[18] = p.r[18].wrapping_add(0x0000076C);
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[2] = if (p.r[8] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[8]);
                p.pc = if b_taken { 0x800FB154 } else { 0x800FB554 };
                if b_taken { return; }
            }
            0x800FB554 => {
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
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fb588(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FB588 => {
                p.cycles += 12;
                p.r[6] = p.r[4].wrapping_add(0u32);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000A74);
                p.r[7] = p.r[6] << 2;
                p.r[4] = p.r[7].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = if (p.r[2] as i32) < 4 { 1 } else { 0 };
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[3]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800FB5D8 } else { 0x800FB5B8 };
            }
            0x800FB5B8 => {
                p.cycles += 8;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00000A7C);
                p.r[3] = p.r[7].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                p.r[2] = p.r[2] ^ 0x1;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[4].wrapping_add(0x00000000), 0u32);
                p.pc = 0x800FB5D8;
            }
            0x800FB5D8 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000A7C);
                p.r[2] = p.r[7].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[5] << 2;
                p.pc = if b_taken { 0x800FB640 } else { 0x800FB5F4 };
            }
            0x800FB5F4 => {
                p.cycles += 19;
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0x000029F0);
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[2] = p.r[6] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = 0u32 | 0x8C;
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000005), p.r[3] as u8);
                p.r[3] = 0u32 | 0xA;
                p.w8(p.r[2].wrapping_add(0x00000006), p.r[3] as u8);
                p.pc = 0x800FB67C;
            }
            0x800FB640 => {
                p.cycles += 15;
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0x000029F0);
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[2] = p.r[6] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000005), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000006), 0u32 as u8);
                p.pc = 0x800FB67C;
            }
            0x800FB67C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FB684 => {
                p.cycles += 9;
                p.r[6] = p.r[4].wrapping_add(0u32);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000A7C);
                p.r[3] = p.r[6] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[5] << 2;
                p.pc = if b_taken { 0x800FB70C } else { 0x800FB6A8 };
            }
            0x800FB6A8 => {
                p.cycles += 25;
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0x00002C70);
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[3] = p.r[3] << 3;
                p.r[2] = p.r[6] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[3].wrapping_add(p.r[4]);
                p.r[6] = 0u32 | 0x8C;
                p.r[5] = 0u32 | 0xA;
                p.r[4] = p.r[4].wrapping_add(0x00000014);
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000005), p.r[6] as u8);
                p.w8(p.r[2].wrapping_add(0x00000006), p.r[5] as u8);
                p.w8(p.r[3].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[6] as u8);
                p.w8(p.r[3].wrapping_add(0x00000006), p.r[5] as u8);
                p.pc = 0x800FB760;
            }
            0x800FB70C => {
                p.cycles += 21;
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0x00002C70);
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[3] = p.r[3] << 3;
                p.r[2] = p.r[6] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[3].wrapping_add(p.r[4]);
                p.r[4] = p.r[4].wrapping_add(0x00000014);
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000005), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000006), 0u32 as u8);
                p.w8(p.r[3].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), 0u32 as u8);
                p.w8(p.r[3].wrapping_add(0x00000006), 0u32 as u8);
                p.pc = 0x800FB760;
            }
            0x800FB760 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FB768 => {
                p.cycles += 24;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[8] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[17] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.r[18] = p.r[7].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0x00000AC8);
                p.r[2] = p.op_lwl(p.r[5].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[5].wrapping_add(0x00000000), p.r[2]);
                                p.op_swl(p.r[29].wrapping_add(0x00000023), p.r[2]);
                p.op_swr(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[7] = 0x66660000;
                p.r[7] = p.r[7] | 0x6667;
                p.r[4] = p.r[29].wrapping_add(0x00000022);
                p.r[6] = p.r[29].wrapping_add(0x00000022);
                p.r[5] = p.r[29].wrapping_add(0x0000001F);
                p.op_mult(p.r[8], p.r[7]);
                p.pc = 0x800FB7C8;
            }
            0x800FB7C8 => {
                p.cycles += 11;
                p.r[2] = ((p.r[8] as i32) >> 31) as u32;
                p.r[9] = p.hi;
                p.r[3] = ((p.r[9] as i32) >> 2) as u32;
                p.r[2] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.r[2] = p.r[8].wrapping_sub(p.r[2]);
                let b_taken = p.r[4] == p.r[6];
                p.r[8] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x800FB804 } else { 0x800FB7F4 };
            }
            0x800FB7F4 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800FB804 } else { 0x800FB7FC };
            }
            0x800FB7FC => {
                p.cycles += 2;
                let b_taken = p.r[8] == 0u32;
                p.pc = if b_taken { 0x800FB80C } else { 0x800FB804 };
            }
            0x800FB804 => {
                p.cycles += 2;
                p.r[2] = p.r[2].wrapping_add(0x00000030);
                p.w8(p.r[4].wrapping_add(0x00000000), p.r[2] as u8);
                p.pc = 0x800FB80C;
            }
            0x800FB80C => {
                p.cycles += 3;
                p.r[4] = p.r[4].wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[5];
                p.op_mult(p.r[8], p.r[7]);
                p.pc = if b_taken { 0x800FB7C8 } else { 0x800FB818 };
                if p.cycles >= p.next_event { return; }
            }
            0x800FB818 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x4;
                p.r[5] = 0u32 | 0x24;
                p.r[6] = 0u32 | 0x96;
                p.r[31] = 0x800FB82C;
                p.r[7] = 0u32 | 0x24;
                p.pc = 0x80114284;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fb82c(p: &mut Psx) {
    match p.pc {
            0x800FB82C => {
                p.cycles += 9;
                p.r[4] = 0u32 | 0x4;
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[2] = p.r[29].wrapping_add(0x00000020);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[31] = 0x800FB850;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[19]);
                p.pc = 0x801139D8;
                return;
            }
            0x800FB850 => {
                p.cycles += 2;
                p.r[31] = 0x800FB858;
                p.r[4] = 0u32 | 0x4;
                p.pc = 0x801142B0;
                return;
            }
            0x800FB858 => {
                p.cycles += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FB878 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x800FB888;
                p.pc = 0x8011E1C4;
                return;
            }
            0x800FB888 => {
                p.cycles += 9;
                p.r[3] = 0x80160000;
                p.r[3] = p.r[3].wrapping_add(0x00002830);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FB8AC => {
                p.cycles += 46;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x00002FFC);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.r[22] = 0u32 | 0x5;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = 0u32 | 0x28;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = 0u32 | 0xD1;
                p.r[2] = 0u32 | 0x12;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = 0u32 | 0x13A;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = 0u32 | 0x14;
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00002FFF), p.r[22] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00003003), p.r[21] as u8);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00003004), p.r[18] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00003006), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00003008), p.r[20] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x0000300A), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x0000300C), p.r[18] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x0000300E), p.r[19] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00003010), p.r[20] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00003012), p.r[19] as u16);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00003000), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00003001), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00003002), 0u32 as u8);
                p.r[31] = 0x800FB964;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80144C54;
                return;
            }
            0x800FB964 => {
                p.cycles += 33;
                p.r[16] = p.r[16].wrapping_add(0x00000018);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[17] = 0u32 | 0x32;
                p.r[2] = 0u32 | 0x34;
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00003017), p.r[22] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x0000301B), p.r[21] as u8);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x0000301C), p.r[18] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x0000301E), p.r[17] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00003020), p.r[20] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00003022), p.r[17] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00003024), p.r[18] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00003026), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00003028), p.r[20] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x0000302A), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00003018), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00003019), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x0000301A), 0u32 as u8);
                p.r[31] = 0x800FB9E8;
                p.r[16] = p.r[16].wrapping_add(0x00000018);
                p.pc = 0x80144C54;
                return;
            }
            0x800FB9E8 => {
                p.cycles += 31;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[2] = 0u32 | 0xD3;
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x0000302F), p.r[22] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00003033), p.r[21] as u8);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00003034), p.r[18] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00003036), p.r[19] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00003038), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x0000303A), p.r[19] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x0000303C), p.r[18] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x0000303E), p.r[17] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00003040), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00003042), p.r[17] as u16);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00003030), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00003031), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00003032), 0u32 as u8);
                p.r[31] = 0x800FBA64;
                p.pc = 0x80144C54;
                return;
            }
            0x800FBA64 => {
                p.cycles += 31;
                p.r[4] = p.r[16].wrapping_add(0x00000018);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[2] = 0u32 | 0x138;
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00003047), p.r[22] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x0000304B), p.r[21] as u8);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x0000304C), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x0000304E), p.r[19] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00003050), p.r[20] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00003052), p.r[19] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00003054), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00003056), p.r[17] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00003058), p.r[20] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x0000305A), p.r[17] as u16);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00003048), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00003049), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x0000304A), 0u32 as u8);
                p.r[31] = 0x800FBAE0;
                p.pc = 0x80144C54;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_800fbae0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FBAE0 => {
                p.cycles += 11;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FBB0C => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x00002FFC);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x800FBB30;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80144BA0;
                return;
            }
            0x800FBB30 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800FBB3C;
                p.r[5] = p.r[16].wrapping_add(0x00000018);
                p.pc = 0x80144BA0;
                return;
            }
            0x800FBB3C => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800FBB48;
                p.r[5] = p.r[16].wrapping_add(0x00000030);
                p.pc = 0x80144BA0;
                return;
            }
            0x800FBB48 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800FBB54;
                p.r[5] = p.r[16].wrapping_add(0x00000048);
                p.pc = 0x80144BA0;
                return;
            }
            0x800FBB54 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FBB6C => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x800FBB7C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x8011E16C;
                return;
            }
            0x800FBB7C => {
                p.cycles += 9;
                p.r[16] = 0u32 | 0x32;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00003F00), p.r[2]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00003F08), p.r[16]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00003F10), p.r[16]);
                p.r[31] = 0x800FBBA0;
                p.pc = 0x8011E16C;
                return;
            }
            0x800FBBA0 => {
                p.cycles += 9;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00003F04), p.r[2]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00003F0C), p.r[16]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FBBC4 => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00003F08);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                p.r[2] = if (p.r[5] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[16] = 0u32 | 0x32;
                p.pc = if b_taken { 0x800FBC20 } else { 0x800FBBEC };
            }
            0x800FBBEC => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00003F00), p.r[4]);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[5]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00003F10), p.r[16]);
                p.r[31] = 0x800FBC08;
                p.pc = 0x8011E16C;
                return;
            }
            0x800FBC08 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00003F04), p.r[2]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00003F0C), p.r[16]);
                p.pc = 0x800FBC30;
            }
            0x800FBC20 => {
                p.cycles += 4;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00003F04), p.r[4]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00003F0C), p.r[5]);
                p.pc = 0x800FBC30;
            }
            0x800FBC30 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FBC44 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x800FBC54;
                p.pc = 0x8011E16C;
                return;
            }
            0x800FBC54 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x64;
                p.pc = if b_taken { 0x800FBC7C } else { 0x800FBC5C };
            }
            0x800FBC5C => {
                p.cycles += 8;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00003F00), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00003F08), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00003F10), p.r[2]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00003F04), 0u32);
                p.pc = 0x800FBC7C;
            }
            0x800FBC7C => {
                p.cycles += 7;
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0x00003F10);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[2] as i32) > 0;
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[2]);
                p.pc = if b_taken { 0x800FBCF4 } else { 0x800FBC98 };
                if b_taken { return; }
            }
            0x800FBC98 => {
                p.cycles += 12;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00003F04));
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00003F0C));
                p.r[3] = 0u32 | 0x64;
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[3]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00003F00), p.r[2]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00003F08), p.r[4]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800FBCE4 } else { 0x800FBCC8 };
                if b_taken { return; }
            }
            0x800FBCC8 => {
                p.cycles += 2;
                p.r[31] = 0x800FBCD0;
                p.pc = 0x8011E16C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fbcd0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FBCD0 => {
                p.cycles += 5;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00003F00), p.r[2]);
                p.r[2] = 0u32 | 0x32;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00003F08), p.r[2]);
                p.pc = 0x800FBCE4;
            }
            0x800FBCE4 => {
                p.cycles += 2;
                p.r[31] = 0x800FBCEC;
                p.pc = 0x8011E16C;
                return;
            }
            0x800FBCEC => {
                p.cycles += 2;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00003F04), p.r[2]);
                p.pc = 0x800FBCF4;
            }
            0x800FBCF4 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FBD04 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = if (p.r[4] as i32) < 2 { 1 } else { 0 };
                p.pc = if b_taken { 0x800FBD54 } else { 0x800FBD10 };
            }
            0x800FBD10 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800FBD28 } else { 0x800FBD18 };
            }
            0x800FBD18 => {
                p.cycles += 2;
                let b_taken = p.r[4] == 0u32;
                p.r[8] = 0u32 | 0xFF;
                p.pc = if b_taken { 0x800FBD3C } else { 0x800FBD20 };
            }
            0x800FBD20 => {
                p.cycles += 2;
                p.r[8] = 0u32.wrapping_add(0u32);
                p.pc = 0x800FBD88;
            }
            0x800FBD28 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[4] == p.r[2];
                p.r[8] = 0u32 | 0xBA;
                p.pc = if b_taken { 0x800FBD70 } else { 0x800FBD34 };
            }
            0x800FBD34 => {
                p.cycles += 2;
                p.r[8] = 0u32.wrapping_add(0u32);
                p.pc = 0x800FBD88;
            }
            0x800FBD3C => {
                p.cycles += 6;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0xFF;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x800FBD9C;
            }
            0x800FBD54 => {
                p.cycles += 7;
                p.r[8] = 0u32 | 0xFF;
                p.r[7] = 0u32 | 0x2A;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0xFF;
                p.r[3] = 0u32 | 0x73;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x800FBD9C;
            }
            0x800FBD70 => {
                p.cycles += 6;
                p.r[7] = 0u32 | 0x9B;
                p.r[4] = 0u32 | 0x20;
                p.r[6] = 0u32 | 0xDD;
                p.r[3] = 0u32 | 0xE7;
                p.r[2] = 0u32 | 0x32;
                p.pc = 0x800FBD9C;
            }
            0x800FBD88 => {
                p.cycles += 5;
                p.r[7] = 0u32 | 0x70;
                p.r[4] = 0u32 | 0xA;
                p.r[6] = 0u32 | 0x31;
                p.r[3] = 0u32 | 0x94;
                p.r[2] = 0u32 | 0x29;
                p.pc = 0x800FBD9C;
            }
            0x800FBD9C => {
                p.cycles += 14;
                p.w8(p.r[5].wrapping_add(0x00000004), p.r[8] as u8);
                p.w8(p.r[5].wrapping_add(0x00000005), p.r[7] as u8);
                p.w8(p.r[5].wrapping_add(0x00000006), p.r[4] as u8);
                p.w8(p.r[5].wrapping_add(0x00000014), p.r[8] as u8);
                p.w8(p.r[5].wrapping_add(0x00000015), p.r[7] as u8);
                p.w8(p.r[5].wrapping_add(0x00000016), p.r[4] as u8);
                p.w8(p.r[5].wrapping_add(0x0000000C), p.r[6] as u8);
                p.w8(p.r[5].wrapping_add(0x0000000D), p.r[3] as u8);
                p.w8(p.r[5].wrapping_add(0x0000000E), p.r[2] as u8);
                p.w8(p.r[5].wrapping_add(0x0000001C), p.r[6] as u8);
                p.w8(p.r[5].wrapping_add(0x0000001D), p.r[3] as u8);
                p.w8(p.r[5].wrapping_add(0x0000001E), p.r[2] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FBDD4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < 41 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[4] as i32) < 13 { 1 } else { 0 };
                p.pc = if b_taken { 0x800FBDE8 } else { 0x800FBDE0 };
            }
            0x800FBDE0 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x3;
                p.pc = 0x800FBDF4;
            }
            0x800FBDE8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (0u32 as i32) < (p.r[4] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x800FBDF4 } else { 0x800FBDF0 };
            }
            0x800FBDF0 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x2;
                p.pc = 0x800FBDF4;
            }
            0x800FBDF4 => {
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

pub fn f_800fbdfc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FBDFC => {
                p.cycles += 27;
                p.r[3] = p.r[4] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 4;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00003B34));
                p.r[2] = 0u32 | 0x1;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00003B28), 0u32);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00003B34), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x000037C8);
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[2].wrapping_add(0x0000035E), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x0000035F), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x0000035D), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00003B24), 0u32 as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FBE68 => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.r[20] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[31] = 0x800FBE94;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.pc = 0x800D1A20;
                return;
            }
            0x800FBE94 => {
                p.cycles += 11;
                p.r[19] = p.r[20] << 3;
                p.r[2] = p.r[19].wrapping_sub(p.r[20]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[20]);
                p.r[21] = p.r[2] << 4;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[21]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003B24)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[16] = p.r[20] << 5;
                p.pc = if b_taken { 0x800FC024 } else { 0x800FBEC0 };
            }
            0x800FBEC0 => {
                p.cycles += 18;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00002308);
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[17] = p.r[16].wrapping_add(0x00000014);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[2] = 0u32 | 0x4;
                p.w8(p.r[16].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x64;
                p.w8(p.r[16].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = 0u32 | 0x80;
                p.w8(p.r[16].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000005), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000006), p.r[2] as u8);
                p.r[31] = 0x800FBF08;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x8014215C;
                return;
            }
            0x800FBF08 => {
                p.cycles += 21;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000007)) as u32;
                                p.r[2] = p.r[2] | 0x1;
                p.w8(p.r[16].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = 0u32 | 0x25;
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0u32 | 0xC;
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003EAA)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003EAB)) as u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x1;
                p.w16(p.r[16].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[31] = 0x800FBF5C;
                p.pc = 0x80144C54;
                return;
            }
            0x800FBF5C => {
                p.cycles += 19;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003EA8)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w8(p.r[16].wrapping_add(0x0000000C), p.r[2] as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003EA9)) as u32;
                                p.w8(p.r[16].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[7] = p.r16(p.r[1].wrapping_add(0x00003EAC)) as u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x800FBFA8;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x8014215C;
                return;
            }
            0x800FBFA8 => {
                p.cycles += 31;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00003EAE)) as u32;
                                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[4] = 0x00FF0000;
                p.r[4] = p.r[4] | 0xFFFF;
                p.r[5] = 0xFF000000;
                p.r[2] = p.r[2] & p.r[5];
                p.r[3] = p.r[3] & p.r[4];
                p.r[2] = p.r[2] | p.r[3];
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[3] = p.r[16] & p.r[4];
                p.r[2] = p.r[2] & p.r[5];
                p.r[2] = p.r[2] | p.r[3];
                p.w32(p.r[18].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.r[2] = p.r[2] & p.r[5];
                p.r[3] = p.r[3] & p.r[4];
                p.r[2] = p.r[2] | p.r[3];
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[17] = p.r[17] & p.r[4];
                p.r[2] = p.r[2] & p.r[5];
                p.r[2] = p.r[2] | p.r[17];
                p.w32(p.r[18].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x800FC024;
            }
            0x800FC024 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[21]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003B25)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[16] = p.r[20] << 5;
                p.pc = if b_taken { 0x800FC1A0 } else { 0x800FC03C };
                if b_taken { return; }
            }
            0x800FC03C => {
                p.cycles += 18;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00002348);
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[17] = p.r[16].wrapping_add(0x00000014);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[2] = 0u32 | 0x4;
                p.w8(p.r[16].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x64;
                p.w8(p.r[16].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = 0u32 | 0x80;
                p.w8(p.r[16].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000005), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000006), p.r[2] as u8);
                p.r[31] = 0x800FC084;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x8014215C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fc084(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FC084 => {
                p.cycles += 21;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000007)) as u32;
                                p.r[2] = p.r[2] | 0x1;
                p.w8(p.r[16].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = 0u32 | 0x25;
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3F;
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003EBA)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003EBB)) as u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x1;
                p.w16(p.r[16].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[31] = 0x800FC0D8;
                p.pc = 0x80144C54;
                return;
            }
            0x800FC0D8 => {
                p.cycles += 19;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003EB8)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w8(p.r[16].wrapping_add(0x0000000C), p.r[2] as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003EB9)) as u32;
                                p.w8(p.r[16].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[7] = p.r16(p.r[1].wrapping_add(0x00003EBC)) as u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x800FC124;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x8014215C;
                return;
            }
            0x800FC124 => {
                p.cycles += 31;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00003EBE)) as u32;
                                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[4] = 0x00FF0000;
                p.r[4] = p.r[4] | 0xFFFF;
                p.r[5] = 0xFF000000;
                p.r[2] = p.r[2] & p.r[5];
                p.r[3] = p.r[3] & p.r[4];
                p.r[2] = p.r[2] | p.r[3];
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[3] = p.r[16] & p.r[4];
                p.r[2] = p.r[2] & p.r[5];
                p.r[2] = p.r[2] | p.r[3];
                p.w32(p.r[18].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.r[2] = p.r[2] & p.r[5];
                p.r[3] = p.r[3] & p.r[4];
                p.r[2] = p.r[2] | p.r[3];
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[17] = p.r[17] & p.r[4];
                p.r[2] = p.r[2] & p.r[5];
                p.r[2] = p.r[2] | p.r[17];
                p.w32(p.r[18].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x800FC1A0;
            }
            0x800FC1A0 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[21]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003B27)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[16] = p.r[20] << 5;
                p.pc = if b_taken { 0x800FC314 } else { 0x800FC1B8 };
            }
            0x800FC1B8 => {
                p.cycles += 18;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00002388);
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[17] = p.r[16].wrapping_add(0x00000014);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[2] = 0u32 | 0x4;
                p.w8(p.r[16].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x64;
                p.w8(p.r[16].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = 0u32 | 0x80;
                p.w8(p.r[16].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000005), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000006), p.r[2] as u8);
                p.r[31] = 0x800FC200;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x8014215C;
                return;
            }
            0x800FC200 => {
                p.cycles += 20;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000007)) as u32;
                                p.r[2] = p.r[2] | 0x1;
                p.w8(p.r[16].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = 0u32 | 0x23;
                p.w16(p.r[16].wrapping_add(0x00000008), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003ECA)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003ECB)) as u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x1;
                p.w16(p.r[16].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[31] = 0x800FC250;
                p.pc = 0x80144C54;
                return;
            }
            0x800FC250 => {
                p.cycles += 18;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003EC8)) as u32;
                                p.w8(p.r[16].wrapping_add(0x0000000C), p.r[2] as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003EC9)) as u32;
                                p.w8(p.r[16].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[7] = p.r16(p.r[1].wrapping_add(0x00003ECC)) as u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x800FC298;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x8014215C;
                return;
            }
            0x800FC298 => {
                p.cycles += 31;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00003ECE)) as u32;
                                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[4] = 0x00FF0000;
                p.r[4] = p.r[4] | 0xFFFF;
                p.r[5] = 0xFF000000;
                p.r[2] = p.r[2] & p.r[5];
                p.r[3] = p.r[3] & p.r[4];
                p.r[2] = p.r[2] | p.r[3];
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[3] = p.r[16] & p.r[4];
                p.r[2] = p.r[2] & p.r[5];
                p.r[2] = p.r[2] | p.r[3];
                p.w32(p.r[18].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.r[2] = p.r[2] & p.r[5];
                p.r[3] = p.r[3] & p.r[4];
                p.r[2] = p.r[2] | p.r[3];
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[17] = p.r[17] & p.r[4];
                p.r[2] = p.r[2] & p.r[5];
                p.r[2] = p.r[2] | p.r[17];
                p.w32(p.r[18].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x800FC314;
            }
            0x800FC314 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[21]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003B26)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800FC490 } else { 0x800FC32C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fc32c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FC32C => {
                p.cycles += 18;
                p.r[16] = p.r[20] << 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x000023C8);
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[17] = p.r[16].wrapping_add(0x00000014);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[2] = 0u32 | 0x4;
                p.w8(p.r[16].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x64;
                p.w8(p.r[16].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = 0u32 | 0x80;
                p.w8(p.r[16].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000005), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000006), p.r[2] as u8);
                p.r[31] = 0x800FC374;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x8014215C;
                return;
            }
            0x800FC374 => {
                p.cycles += 21;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000007)) as u32;
                                p.r[2] = p.r[2] | 0x1;
                p.w8(p.r[16].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = 0u32 | 0x4F;
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0u32 | 0x23;
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003EDA)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003EDB)) as u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x1;
                p.w16(p.r[16].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[31] = 0x800FC3C8;
                p.pc = 0x80144C54;
                return;
            }
            0x800FC3C8 => {
                p.cycles += 19;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003ED8)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w8(p.r[16].wrapping_add(0x0000000C), p.r[2] as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00003ED9)) as u32;
                                p.w8(p.r[16].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[7] = p.r16(p.r[1].wrapping_add(0x00003EDC)) as u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x800FC414;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x8014215C;
                return;
            }
            0x800FC414 => {
                p.cycles += 31;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00003EDE)) as u32;
                                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[4] = 0x00FF0000;
                p.r[4] = p.r[4] | 0xFFFF;
                p.r[5] = 0xFF000000;
                p.r[2] = p.r[2] & p.r[5];
                p.r[3] = p.r[3] & p.r[4];
                p.r[2] = p.r[2] | p.r[3];
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[3] = p.r[16] & p.r[4];
                p.r[2] = p.r[2] & p.r[5];
                p.r[2] = p.r[2] | p.r[3];
                p.w32(p.r[18].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.r[2] = p.r[2] & p.r[5];
                p.r[3] = p.r[3] & p.r[4];
                p.r[2] = p.r[2] | p.r[3];
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[17] = p.r[17] & p.r[4];
                p.r[2] = p.r[2] & p.r[5];
                p.r[2] = p.r[2] | p.r[17];
                p.w32(p.r[18].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x800FC490;
            }
            0x800FC490 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[21]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003B28));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800FC4F8 } else { 0x800FC4A8 };
            }
            0x800FC4A8 => {
                p.cycles += 4;
                p.r[17] = p.r[21].wrapping_add(0u32);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x000037F8);
                p.r[19] = p.r[17].wrapping_add(p.r[2]);
                p.pc = 0x800FC4B8;
            }
            0x800FC4B8 => {
                p.cycles += 9;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00003B34));
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[2] = p.r[16] << 1;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[5] = p.r[5] << 4;
                p.r[31] = 0x800FC4DC;
                p.r[5] = p.r[19].wrapping_add(p.r[5]);
                p.pc = 0x80144BA0;
                return;
            }
            0x800FC4DC => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003B28));
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800FC4B8 } else { 0x800FC4F8 };
                if p.cycles >= p.next_event { return; }
            }
            0x800FC4F8 => {
                p.cycles += 11;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[2] = p.r[20] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[20]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[20]);
                p.r[17] = p.r[2] << 4;
                p.r[19] = 0x80180000;
                p.r[19] = p.r[19].wrapping_add(0x00003AF8);
                p.r[16] = p.r[17].wrapping_add(p.r[19]);
                p.r[31] = 0x800FC524;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80144BA0;
                return;
            }
            0x800FC524 => {
                p.cycles += 3;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x800FC530;
                p.r[5] = p.r[16].wrapping_add(0x00000010);
                p.pc = 0x80144BA0;
                return;
            }
            0x800FC530 => {
                p.cycles += 2;
                p.r[31] = 0x800FC538;
                p.pc = 0x800D1C18;
                return;
            }
            0x800FC538 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800FC55C } else { 0x800FC540 };
            }
            0x800FC540 => {
                p.cycles += 4;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[5] = p.r[19].wrapping_add(0xFFFFFCD0);
                p.r[31] = 0x800FC550;
                p.r[5] = p.r[17].wrapping_add(p.r[5]);
                p.pc = 0x80144BA0;
                return;
            }
            0x800FC550 => {
                p.cycles += 3;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[5] = p.r[19].wrapping_add(0xFFFFFCE8);
                p.pc = 0x800FC564;
            }
            0x800FC55C => {
                p.cycles += 2;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[5] = p.r[19].wrapping_add(0xFFFFFCD0);
                p.pc = 0x800FC564;
            }
            0x800FC564 => {
                p.cycles += 2;
                p.r[31] = 0x800FC56C;
                p.r[5] = p.r[17].wrapping_add(p.r[5]);
                p.pc = 0x80144BA0;
                return;
            }
            0x800FC56C => {
                p.cycles += 10;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[5] = p.r[20] << 3;
                p.r[5] = p.r[5].wrapping_sub(p.r[20]);
                p.r[5] = p.r[5] << 3;
                p.r[5] = p.r[5].wrapping_sub(p.r[20]);
                p.r[5] = p.r[5] << 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00003B18);
                p.r[31] = 0x800FC594;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.pc = 0x80144BA0;
                return;
            }
            0x800FC594 => {
                p.cycles += 2;
                p.r[31] = 0x800FC59C;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.pc = 0x800FBDFC;
                return;
            }
            0x800FC59C => {
                p.cycles += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fc5c4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FC5C4 => {
                p.cycles += 18;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.r[21] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.r[20] = 0x80180000;
                p.r[20] = p.r[20].wrapping_add(0x00003AF8);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[22]);
                p.r[22] = 0x80180000;
                p.r[22] = p.r[22].wrapping_add(0x000037C8);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[23]);
                p.r[23] = 0x80180000;
                p.r[23] = p.r[23].wrapping_add(0x000037E0);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = 0x800FC60C;
            }
            0x800FC60C => {
                p.cycles += 8;
                p.r[8] = 0u32 | 0x5;
                p.r[2] = 0u32 | 0x28;
                p.w8(p.r[22].wrapping_add(0x00000003), p.r[8] as u8);
                p.w8(p.r[22].wrapping_add(0x00000007), p.r[2] as u8);
                p.w8(p.r[23].wrapping_add(0x00000003), p.r[8] as u8);
                p.w8(p.r[23].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[31] = 0x800FC62C;
                p.pc = 0x800D1C18;
                return;
            }
            0x800FC62C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.pc = if b_taken { 0x800FC63C } else { 0x800FC634 };
            }
            0x800FC634 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x800FC640;
            }
            0x800FC63C => {
                p.cycles += 1;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800FC640;
            }
            0x800FC640 => {
                p.cycles += 2;
                p.r[31] = 0x800FC648;
                p.r[18] = 0u32.wrapping_add(0u32);
                p.pc = 0x80144C54;
                return;
            }
            0x800FC648 => {
                p.cycles += 3;
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.r[31] = 0x800FC654;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80144C54;
                return;
            }
            0x800FC654 => {
                p.cycles += 15;
                p.r[30] = 0x80180000;
                p.r[30] = p.r[30].wrapping_add(0x000037F8);
                p.r[17] = p.r[21].wrapping_add(p.r[30]);
                p.r[16] = p.r[21].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x11;
                p.w8(p.r[22].wrapping_add(0x00000004), p.r[2] as u8);
                p.r[2] = 0u32 | 0x26;
                p.w8(p.r[22].wrapping_add(0x00000005), p.r[2] as u8);
                p.r[8] = 0u32 | 0x5;
                p.w8(p.r[22].wrapping_add(0x00000006), p.r[8] as u8);
                p.r[8] = 0u32 | 0x24;
                p.r[2] = 0u32 | 0x96;
                p.w8(p.r[23].wrapping_add(0x00000004), p.r[8] as u8);
                p.w8(p.r[23].wrapping_add(0x00000005), p.r[2] as u8);
                p.w8(p.r[23].wrapping_add(0x00000006), p.r[8] as u8);
                p.pc = 0x800FC690;
            }
            0x800FC690 => {
                p.cycles += 9;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r[16].wrapping_add(p.r[30]);
                p.r[8] = 0u32 | 0x3;
                p.r[19] = 0u32 | 0x40;
                p.w8(p.r[2].wrapping_add(0x00000003), p.r[8] as u8);
                p.w8(p.r[2].wrapping_add(0x00000007), p.r[19] as u8);
                p.r[31] = 0x800FC6B4;
                p.r[17] = p.r[17].wrapping_add(0x00000010);
                p.pc = 0x80144C54;
                return;
            }
            0x800FC6B4 => {
                p.cycles += 4;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < 48 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x800FC690 } else { 0x800FC6C4 };
                if p.cycles >= p.next_event { return; }
            }
            0x800FC6C4 => {
                p.cycles += 19;
                p.r[2] = 0u32 | 0x3;
                p.r[8] = 0x80180000;
                p.r[8] = p.r[8].wrapping_add(0x00003AF8);
                p.r[3] = p.r[8].wrapping_add(0x00000010);
                p.r[16] = p.r[21].wrapping_add(p.r[3]);
                p.w8(p.r[20].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[20].wrapping_add(0x00000007), p.r[19] as u8);
                p.w8(p.r[16].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000007), p.r[19] as u8);
                p.r[8] = 0u32 | 0x24;
                p.r[2] = 0u32 | 0x96;
                p.w8(p.r[20].wrapping_add(0x00000004), p.r[8] as u8);
                p.w8(p.r[20].wrapping_add(0x00000005), p.r[2] as u8);
                p.w8(p.r[20].wrapping_add(0x00000006), p.r[8] as u8);
                p.w8(p.r[16].wrapping_add(0x00000004), p.r[8] as u8);
                p.w8(p.r[16].wrapping_add(0x00000005), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000006), p.r[8] as u8);
                p.r[31] = 0x800FC710;
                p.pc = 0x800D1C18;
                return;
            }
            0x800FC710 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800FC7D4 } else { 0x800FC718 };
            }
            0x800FC718 => {
                p.cycles += 2;
                p.r[31] = 0x800FC720;
                p.pc = 0x800D1C18;
                return;
            }
            0x800FC720 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] != p.r[3];
                p.r[5] = 0u32 | 0x7;
                p.pc = if b_taken { 0x800FC7D4 } else { 0x800FC72C };
            }
            0x800FC72C => {
                p.cycles += 42;
                p.r[8] = 0x80180000;
                p.r[8] = p.r[8].wrapping_add(0x000037C8);
                p.r[2] = p.r[21].wrapping_add(p.r[8]);
                p.r[3] = 0u32 | 0x14;
                p.r[4] = 0u32 | 0x50;
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000C), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000E), p.r[3] as u16);
                p.r[3] = 0u32 | 0x41;
                p.r[8] = 0x80180000;
                p.r[8] = p.r[8].wrapping_add(0x000037E0);
                p.w16(p.r[2].wrapping_add(0x00000010), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x00000012), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x00000014), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x00000016), p.r[3] as u16);
                p.r[2] = p.r[21].wrapping_add(p.r[8]);
                p.r[5] = 0u32 | 0x4;
                p.r[3] = 0u32 | 0x11;
                p.r[4] = 0u32 | 0x53;
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000C), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000E), p.r[3] as u16);
                p.r[3] = 0u32 | 0x44;
                p.w16(p.r[2].wrapping_add(0x00000010), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x00000012), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x00000014), p.r[4] as u16);
                p.r[4] = 0u32 | 0x2A;
                p.w16(p.r[2].wrapping_add(0x00000016), p.r[3] as u16);
                p.r[3] = 0u32 | 0x2B;
                p.r[2] = 0u32 | 0x2E;
                p.w16(p.r[20].wrapping_add(0x00000008), p.r[4] as u16);
                p.w16(p.r[20].wrapping_add(0x0000000A), p.r[3] as u16);
                p.w16(p.r[20].wrapping_add(0x0000000C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2C;
                p.w16(p.r[20].wrapping_add(0x0000000E), p.r[3] as u16);
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[4] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000C), p.r[2] as u16);
                p.pc = 0x800FC87C;
                return;
            }
            0x800FC7D4 => {
                p.cycles += 42;
                p.r[8] = 0x80180000;
                p.r[8] = p.r[8].wrapping_add(0x000037C8);
                p.r[2] = p.r[21].wrapping_add(p.r[8]);
                p.r[5] = 0u32 | 0x6;
                p.r[3] = 0u32 | 0x12;
                p.r[4] = 0u32 | 0x4F;
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000C), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000E), p.r[3] as u16);
                p.r[3] = 0u32 | 0x3F;
                p.r[8] = 0x80180000;
                p.r[8] = p.r[8].wrapping_add(0x000037E0);
                p.w16(p.r[2].wrapping_add(0x00000010), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x00000012), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x00000014), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x00000016), p.r[3] as u16);
                p.r[2] = p.r[21].wrapping_add(p.r[8]);
                p.r[8] = 0u32 | 0x3;
                p.r[3] = 0u32 | 0xF;
                p.r[4] = 0u32 | 0x52;
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[8] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000C), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000E), p.r[3] as u16);
                p.r[3] = 0u32 | 0x42;
                p.w16(p.r[2].wrapping_add(0x00000010), p.r[8] as u16);
                p.w16(p.r[2].wrapping_add(0x00000012), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x00000014), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x00000016), p.r[3] as u16);
                p.r[3] = 0u32 | 0x29;
                p.r[2] = 0u32 | 0x2D;
                p.w16(p.r[20].wrapping_add(0x00000008), p.r[3] as u16);
                p.w16(p.r[20].wrapping_add(0x0000000A), p.r[3] as u16);
                p.w16(p.r[20].wrapping_add(0x0000000C), p.r[2] as u16);
                p.w16(p.r[20].wrapping_add(0x0000000E), p.r[3] as u16);
                p.r[3] = 0u32 | 0x2B;
                p.r[2] = 0u32 | 0x28;
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[3] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2A;
                p.w16(p.r[16].wrapping_add(0x0000000C), p.r[3] as u16);
                p.pc = 0x800FC87C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fc87c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FC87C => {
                p.cycles += 9;
                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0x00003B18);
                p.r[4] = p.r[21].wrapping_add(p.r[4]);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1C;
                p.r[31] = 0x800FC8A0;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x8014215C;
                return;
            }
            0x800FC8A0 => {
                p.cycles += 21;
                p.r[3] = 0x00140000;
                p.r[3] = p.r[3] | 0xD555;
                p.r[2] = 0u32 | 0x1F40;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[21]);
                p.w32(p.r[1].wrapping_add(0x00003B2C), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[21]);
                p.w32(p.r[1].wrapping_add(0x00003B30), p.r[3]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[21]);
                p.w32(p.r[1].wrapping_add(0x00003B28), 0u32);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[21]);
                p.w32(p.r[1].wrapping_add(0x00003B34), 0u32);
                p.r[21] = p.r[21].wrapping_add(0x00000370);
                p.r[20] = p.r[20].wrapping_add(0x00000370);
                p.r[22] = p.r[22].wrapping_add(0x00000370);
                p.r[2] = if (p.r[21] as i32) < 1760 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[23] = p.r[23].wrapping_add(0x00000370);
                p.pc = if b_taken { 0x800FC60C } else { 0x800FC8F4 };
                if b_taken { return; }
            }
            0x800FC8F4 => {
                p.cycles += 13;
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
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FC928 => {
                p.cycles += 18;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[23]);
                p.r[23] = p.r[7].wrapping_add(0u32);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[18] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[19] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[31] = 0x800FC970;
                p.pc = 0x8013F33C;
                return;
            }
            0x800FC970 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800FC97C;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8013F260;
                return;
            }
            0x800FC97C => {
                p.cycles += 19;
                p.op_mult(p.r[18], p.r[16]);
                p.r[4] = p.lo;
                                                p.op_mult(p.r[19], p.r[2]);
                p.r[2] = p.r[23] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[23]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[23]);
                p.r[22] = p.r[2] << 4;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[22]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00003B30));
                p.r[9] = p.lo;
                p.r[2] = p.r[4].wrapping_sub(p.r[9]);
                                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800FC9CC } else { 0x800FC9C8 };
            }
            0x800FC9C8 => {
                p.cycles += 1;
                p.on_break(0x800FC9C8);
                return;
            }
            0x800FC9CC => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800FC9E4 } else { 0x800FC9D8 };
            }
            0x800FC9D8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800FC9E4 } else { 0x800FC9E0 };
            }
            0x800FC9E0 => {
                p.cycles += 1;
                p.on_break(0x800FC9E0);
                return;
            }
            0x800FC9E4 => {
                p.cycles += 3;
                p.r[21] = p.lo;
                p.r[31] = 0x800FC9F0;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8013F260;
                return;
            }
            0x800FC9F0 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800FC9FC;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8013F33C;
                return;
            }
            0x800FC9FC => {
                p.cycles += 14;
                p.op_mult(p.r[18], p.r[16]);
                p.r[4] = p.lo;
                                                p.op_mult(p.r[19], p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[22]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00003B30));
                p.r[9] = p.lo;
                p.r[2] = p.r[4].wrapping_add(p.r[9]);
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800FCA38 } else { 0x800FCA34 };
            }
            0x800FCA34 => {
                p.cycles += 1;
                p.on_break(0x800FCA34);
                return;
            }
            0x800FCA38 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800FCA50 } else { 0x800FCA44 };
            }
            0x800FCA44 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800FCA50 } else { 0x800FCA4C };
            }
            0x800FCA4C => {
                p.cycles += 1;
                p.on_break(0x800FCA4C);
                return;
            }
            0x800FCA50 => {
                p.cycles += 5;
                p.r[16] = p.lo;
                p.r[2] = p.r[21].wrapping_add(0x00000024);
                p.r[2] = if p.r[2] < 0x00000048 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16].wrapping_add(0x00000016);
                p.pc = if b_taken { 0x800FCAC0 } else { 0x800FCA64 };
                if b_taken { return; }
            }
            0x800FCA64 => {
                p.cycles += 3;
                p.r[2] = if p.r[2] < 0x0000002C { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800FCA90 } else { 0x800FCA70 };
                if b_taken { return; }
            }
            0x800FCA70 => {
                p.cycles += 8;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[22]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003B28));
                                p.r[2] = p.r[2].wrapping_add(0x00000002);
                p.r[2] = if (p.r[2] as i32) < 25 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800FCBAC } else { 0x800FCA90 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fca90(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FCA90 => {
                p.cycles += 2;
                let b_taken = (p.r[16] as i32) <= 0;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800FCAAC } else { 0x800FCA98 };
            }
            0x800FCA98 => {
                p.cycles += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[22]);
                p.w8(p.r[1].wrapping_add(0x00003B25), p.r[2] as u8);
                p.pc = 0x800FCF5C;
                return;
            }
            0x800FCAAC => {
                p.cycles += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[22]);
                p.w8(p.r[1].wrapping_add(0x00003B24), p.r[2] as u8);
                p.pc = 0x800FCF5C;
                return;
            }
            0x800FCAC0 => {
                p.cycles += 2;
                let b_taken = (p.r[21] as i32) >= 0;
                p.pc = if b_taken { 0x800FCB00 } else { 0x800FCAC8 };
            }
            0x800FCAC8 => {
                p.cycles += 2;
                let b_taken = (p.r[21] as i32) >= 0;
                p.r[3] = p.r[21].wrapping_add(0u32);
                p.pc = if b_taken { 0x800FCAD4 } else { 0x800FCAD0 };
            }
            0x800FCAD0 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800FCAD4;
            }
            0x800FCAD4 => {
                p.cycles += 2;
                let b_taken = (p.r[16] as i32) >= 0;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800FCAE0 } else { 0x800FCADC };
            }
            0x800FCADC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800FCAE0;
            }
            0x800FCAE0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800FCB00 } else { 0x800FCAEC };
            }
            0x800FCAEC => {
                p.cycles += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[22]);
                p.w8(p.r[1].wrapping_add(0x00003B27), p.r[2] as u8);
                p.pc = 0x800FCF5C;
                return;
            }
            0x800FCB00 => {
                p.cycles += 2;
                let b_taken = (p.r[21] as i32) <= 0;
                p.pc = if b_taken { 0x800FCB54 } else { 0x800FCB08 };
            }
            0x800FCB08 => {
                p.cycles += 2;
                let b_taken = (p.r[21] as i32) >= 0;
                p.r[3] = p.r[21].wrapping_add(0u32);
                p.pc = if b_taken { 0x800FCB14 } else { 0x800FCB10 };
            }
            0x800FCB10 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800FCB14;
            }
            0x800FCB14 => {
                p.cycles += 2;
                let b_taken = (p.r[16] as i32) >= 0;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800FCB20 } else { 0x800FCB1C };
            }
            0x800FCB1C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800FCB20;
            }
            0x800FCB20 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[23] << 3;
                p.pc = if b_taken { 0x800FCB54 } else { 0x800FCB2C };
            }
            0x800FCB2C => {
                p.cycles += 10;
                p.r[2] = p.r[2].wrapping_sub(p.r[23]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[23]);
                p.r[2] = p.r[2] << 4;
                p.r[3] = 0u32 | 0x1;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1].wrapping_add(0x00003B26), p.r[3] as u8);
                p.pc = 0x800FCF5C;
                return;
            }
            0x800FCB54 => {
                p.cycles += 2;
                let b_taken = (p.r[16] as i32) <= 0;
                p.r[2] = p.r[23] << 3;
                p.pc = if b_taken { 0x800FCB84 } else { 0x800FCB5C };
            }
            0x800FCB5C => {
                p.cycles += 10;
                p.r[2] = p.r[2].wrapping_sub(p.r[23]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[23]);
                p.r[2] = p.r[2] << 4;
                p.r[3] = 0u32 | 0x1;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1].wrapping_add(0x00003B25), p.r[3] as u8);
                p.pc = 0x800FCF5C;
                return;
            }
            0x800FCB84 => {
                p.cycles += 10;
                p.r[2] = p.r[2].wrapping_sub(p.r[23]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[23]);
                p.r[2] = p.r[2] << 4;
                p.r[3] = 0u32 | 0x1;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1].wrapping_add(0x00003B24), p.r[3] as u8);
                p.pc = 0x800FCF5C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fcbac(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FCBAC => {
                p.cycles += 2;
                p.r[31] = 0x800FCBB4;
                p.pc = 0x800D1C18;
                return;
            }
            0x800FCBB4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800FCBDC } else { 0x800FCBBC };
            }
            0x800FCBBC => {
                p.cycles += 2;
                p.r[31] = 0x800FCBC4;
                p.pc = 0x800D1C18;
                return;
            }
            0x800FCBC4 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800FCBDC } else { 0x800FCBD0 };
            }
            0x800FCBD0 => {
                p.cycles += 3;
                p.r[21] = p.r[21].wrapping_add(0x0000002C);
                p.r[16] = p.r[16].wrapping_add(0x0000002B);
                p.pc = 0x800FCBE4;
            }
            0x800FCBDC => {
                p.cycles += 2;
                p.r[21] = p.r[21].wrapping_add(0x0000002B);
                p.r[16] = p.r[16].wrapping_add(0x00000029);
                p.pc = 0x800FCBE4;
            }
            0x800FCBE4 => {
                p.cycles += 36;
                p.r[3] = p.r[23] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[23]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[23]);
                p.r[3] = p.r[3] << 4;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00003B28));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00003B34));
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x000037F8);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[6] = p.r[21].wrapping_add(0x00000001);
                p.r[4] = p.r[4] << 1;
                p.r[2] = p.r[5].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 4;
                p.r[7] = p.r[3].wrapping_add(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(0x00000002);
                p.r[5] = p.r[5].wrapping_add(p.r[4]);
                p.r[5] = p.r[5] << 4;
                p.r[5] = p.r[3].wrapping_add(p.r[5]);
                p.r[2] = p.r[21].wrapping_add(0u32);
                p.w16(p.r[7].wrapping_add(0x00000008), p.r[21] as u16);
                p.w16(p.r[7].wrapping_add(0x0000000A), p.r[16] as u16);
                p.w16(p.r[7].wrapping_add(0x0000000C), p.r[6] as u16);
                p.w16(p.r[7].wrapping_add(0x0000000E), p.r[16] as u16);
                p.w16(p.r[5].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = p.r[16].wrapping_add(0x00000001);
                p.w16(p.r[5].wrapping_add(0x0000000A), p.r[2] as u16);
                p.w16(p.r[5].wrapping_add(0x0000000C), p.r[6] as u16);
                p.w16(p.r[5].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x70;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = if (p.r[20] as i32) < 113 { 1 } else { 0 };
                p.pc = if b_taken { 0x800FCE30 } else { 0x800FCC74 };
                if b_taken { return; }
            }
            0x800FCC74 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x30;
                p.pc = if b_taken { 0x800FCCDC } else { 0x800FCC7C };
            }
            0x800FCC7C => {
                p.cycles += 2;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = if (p.r[20] as i32) < 49 { 1 } else { 0 };
                p.pc = if b_taken { 0x800FCDA0 } else { 0x800FCC84 };
                if b_taken { return; }
            }
            0x800FCC84 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x10;
                p.pc = if b_taken { 0x800FCCA4 } else { 0x800FCC8C };
            }
            0x800FCC8C => {
                p.cycles += 2;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = 0u32 | 0x20;
                p.pc = if b_taken { 0x800FCD5C } else { 0x800FCC94 };
                if b_taken { return; }
            }
            0x800FCC94 => {
                p.cycles += 2;
                let b_taken = p.r[20] == p.r[2];
                p.r[3] = 0u32 | 0xFF;
                p.pc = if b_taken { 0x800FCD84 } else { 0x800FCC9C };
                if b_taken { return; }
            }
            0x800FCC9C => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x50;
                p.pc = 0x800FCF10;
                return;
            }
            0x800FCCA4 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x50;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = if (p.r[20] as i32) < 81 { 1 } else { 0 };
                p.pc = if b_taken { 0x800FCDEC } else { 0x800FCCB0 };
                if b_taken { return; }
            }
            0x800FCCB0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x40;
                p.pc = if b_taken { 0x800FCCC8 } else { 0x800FCCB8 };
            }
            0x800FCCB8 => {
                p.cycles += 2;
                let b_taken = p.r[20] == p.r[2];
                p.r[4] = 0u32 | 0x97;
                p.pc = if b_taken { 0x800FCDC8 } else { 0x800FCCC0 };
                if b_taken { return; }
            }
            0x800FCCC0 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x50;
                p.pc = 0x800FCF10;
                return;
            }
            0x800FCCC8 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x60;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = 0u32 | 0x32;
                p.pc = if b_taken { 0x800FCE10 } else { 0x800FCCD4 };
                if b_taken { return; }
            }
            0x800FCCD4 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x50;
                p.pc = 0x800FCF10;
                return;
            }
            0x800FCCDC => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xB0;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = if (p.r[20] as i32) < 177 { 1 } else { 0 };
                p.pc = if b_taken { 0x800FCE9C } else { 0x800FCCE8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fcce8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FCCE8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x90;
                p.pc = if b_taken { 0x800FCD24 } else { 0x800FCCF0 };
            }
            0x800FCCF0 => {
                p.cycles += 2;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = if (p.r[20] as i32) < 145 { 1 } else { 0 };
                p.pc = if b_taken { 0x800FCE58 } else { 0x800FCCF8 };
                if b_taken { return; }
            }
            0x800FCCF8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x80;
                p.pc = if b_taken { 0x800FCD10 } else { 0x800FCD00 };
            }
            0x800FCD00 => {
                p.cycles += 2;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = 0u32 | 0xFF;
                p.pc = if b_taken { 0x800FCF10 } else { 0x800FCD08 };
                if b_taken { return; }
            }
            0x800FCD08 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x50;
                p.pc = 0x800FCF10;
                return;
            }
            0x800FCD10 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xA0;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = 0u32 | 0x4B;
                p.pc = if b_taken { 0x800FCE78 } else { 0x800FCD1C };
                if b_taken { return; }
            }
            0x800FCD1C => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x50;
                p.pc = 0x800FCF10;
                return;
            }
            0x800FCD24 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xD0;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = if (p.r[20] as i32) < 209 { 1 } else { 0 };
                p.pc = if b_taken { 0x800FCEC4 } else { 0x800FCD30 };
                if b_taken { return; }
            }
            0x800FCD30 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xC0;
                p.pc = if b_taken { 0x800FCD48 } else { 0x800FCD38 };
            }
            0x800FCD38 => {
                p.cycles += 2;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = 0u32 | 0xFF;
                p.pc = if b_taken { 0x800FCEA4 } else { 0x800FCD40 };
                if b_taken { return; }
            }
            0x800FCD40 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x50;
                p.pc = 0x800FCF10;
                return;
            }
            0x800FCD48 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xF0;
                let b_taken = p.r[20] == p.r[2];
                p.r[4] = 0u32 | 0x6B;
                p.pc = if b_taken { 0x800FCEEC } else { 0x800FCD54 };
                if b_taken { return; }
            }
            0x800FCD54 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x50;
                p.pc = 0x800FCF10;
                return;
            }
            0x800FCD5C => {
                p.cycles += 10;
                p.r[4] = 0u32 | 0xFF;
                p.r[3] = 0u32 | 0x7F;
                p.r[2] = 0u32 | 0x50;
                p.w8(p.r[7].wrapping_add(0x00000004), p.r[4] as u8);
                p.w8(p.r[7].wrapping_add(0x00000005), p.r[3] as u8);
                p.w8(p.r[7].wrapping_add(0x00000006), p.r[2] as u8);
                p.w8(p.r[5].wrapping_add(0x00000004), p.r[4] as u8);
                p.w8(p.r[5].wrapping_add(0x00000005), p.r[3] as u8);
                p.pc = 0x800FCF24;
                return;
            }
            0x800FCD84 => {
                p.cycles += 7;
                p.r[2] = 0u32 | 0x28;
                p.w8(p.r[7].wrapping_add(0x00000004), p.r[3] as u8);
                p.w8(p.r[7].wrapping_add(0x00000005), p.r[2] as u8);
                p.w8(p.r[7].wrapping_add(0x00000006), 0u32 as u8);
                p.w8(p.r[5].wrapping_add(0x00000004), p.r[3] as u8);
                p.pc = 0x800FCEB4;
                return;
            }
            0x800FCDA0 => {
                p.cycles += 10;
                p.r[4] = 0u32 | 0x33;
                p.r[3] = 0u32 | 0xA1;
                p.r[2] = 0u32 | 0xC9;
                p.w8(p.r[7].wrapping_add(0x00000004), p.r[4] as u8);
                p.w8(p.r[7].wrapping_add(0x00000005), p.r[3] as u8);
                p.w8(p.r[7].wrapping_add(0x00000006), p.r[2] as u8);
                p.w8(p.r[5].wrapping_add(0x00000004), p.r[4] as u8);
                p.w8(p.r[5].wrapping_add(0x00000005), p.r[3] as u8);
                p.pc = 0x800FCF24;
                return;
            }
            0x800FCDC8 => {
                p.cycles += 9;
                p.r[3] = 0u32 | 0x48;
                p.r[2] = 0u32 | 0x2D;
                p.w8(p.r[7].wrapping_add(0x00000004), p.r[4] as u8);
                p.w8(p.r[7].wrapping_add(0x00000005), p.r[3] as u8);
                p.w8(p.r[7].wrapping_add(0x00000006), p.r[2] as u8);
                p.w8(p.r[5].wrapping_add(0x00000004), p.r[4] as u8);
                p.w8(p.r[5].wrapping_add(0x00000005), p.r[3] as u8);
                p.pc = 0x800FCF24;
                return;
            }
            0x800FCDEC => {
                p.cycles += 9;
                p.r[2] = 0u32 | 0xC8;
                p.w8(p.r[7].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[7].wrapping_add(0x00000005), 0u32 as u8);
                p.w8(p.r[7].wrapping_add(0x00000006), 0u32 as u8);
                p.w8(p.r[5].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[5].wrapping_add(0x00000005), 0u32 as u8);
                p.w8(p.r[5].wrapping_add(0x00000006), 0u32 as u8);
                p.r[2] = p.r[23] << 3;
                p.pc = 0x800FCF2C;
                return;
            }
            0x800FCE10 => {
                p.cycles += 8;
                p.r[3] = 0u32 | 0xCD;
                p.w8(p.r[7].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[7].wrapping_add(0x00000005), p.r[3] as u8);
                p.w8(p.r[7].wrapping_add(0x00000006), p.r[2] as u8);
                p.w8(p.r[5].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[5].wrapping_add(0x00000005), p.r[3] as u8);
                p.pc = 0x800FCF24;
                return;
            }
            0x800FCE30 => {
                p.cycles += 10;
                p.r[4] = 0u32 | 0xFF;
                p.r[3] = 0u32 | 0x3F;
                p.r[2] = 0u32 | 0x9C;
                p.w8(p.r[7].wrapping_add(0x00000004), p.r[4] as u8);
                p.w8(p.r[7].wrapping_add(0x00000005), p.r[3] as u8);
                p.w8(p.r[7].wrapping_add(0x00000006), p.r[2] as u8);
                p.w8(p.r[5].wrapping_add(0x00000004), p.r[4] as u8);
                p.w8(p.r[5].wrapping_add(0x00000005), p.r[3] as u8);
                p.pc = 0x800FCF24;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fce58(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FCE58 => {
                p.cycles += 8;
                p.r[3] = 0u32 | 0xFF;
                p.r[2] = 0u32 | 0x55;
                p.w8(p.r[7].wrapping_add(0x00000004), p.r[3] as u8);
                p.w8(p.r[7].wrapping_add(0x00000005), p.r[2] as u8);
                p.w8(p.r[7].wrapping_add(0x00000006), 0u32 as u8);
                p.w8(p.r[5].wrapping_add(0x00000004), p.r[3] as u8);
                p.pc = 0x800FCEB4;
            }
            0x800FCE78 => {
                p.cycles += 9;
                p.r[3] = 0u32 | 0xFF;
                p.w8(p.r[7].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[7].wrapping_add(0x00000005), p.r[2] as u8);
                p.w8(p.r[7].wrapping_add(0x00000006), p.r[3] as u8);
                p.w8(p.r[5].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[5].wrapping_add(0x00000005), p.r[2] as u8);
                p.w8(p.r[5].wrapping_add(0x00000006), p.r[3] as u8);
                p.r[2] = p.r[23] << 3;
                p.pc = 0x800FCF2C;
            }
            0x800FCE9C => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x7D;
                p.pc = 0x800FCF10;
            }
            0x800FCEA4 => {
                p.cycles += 4;
                p.w8(p.r[7].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[7].wrapping_add(0x00000005), p.r[2] as u8);
                p.w8(p.r[7].wrapping_add(0x00000006), 0u32 as u8);
                p.w8(p.r[5].wrapping_add(0x00000004), p.r[2] as u8);
                p.pc = 0x800FCEB4;
            }
            0x800FCEB4 => {
                p.cycles += 4;
                p.w8(p.r[5].wrapping_add(0x00000005), p.r[2] as u8);
                p.w8(p.r[5].wrapping_add(0x00000006), 0u32 as u8);
                p.r[2] = p.r[23] << 3;
                p.pc = 0x800FCF2C;
            }
            0x800FCEC4 => {
                p.cycles += 10;
                p.r[4] = 0u32 | 0xA0;
                p.r[3] = 0u32 | 0x20;
                p.r[2] = 0u32 | 0xF0;
                p.w8(p.r[7].wrapping_add(0x00000004), p.r[4] as u8);
                p.w8(p.r[7].wrapping_add(0x00000005), p.r[3] as u8);
                p.w8(p.r[7].wrapping_add(0x00000006), p.r[2] as u8);
                p.w8(p.r[5].wrapping_add(0x00000004), p.r[4] as u8);
                p.w8(p.r[5].wrapping_add(0x00000005), p.r[3] as u8);
                p.pc = 0x800FCF24;
            }
            0x800FCEEC => {
                p.cycles += 9;
                p.r[3] = 0u32 | 0x8E;
                p.r[2] = 0u32 | 0x23;
                p.w8(p.r[7].wrapping_add(0x00000004), p.r[4] as u8);
                p.w8(p.r[7].wrapping_add(0x00000005), p.r[3] as u8);
                p.w8(p.r[7].wrapping_add(0x00000006), p.r[2] as u8);
                p.w8(p.r[5].wrapping_add(0x00000004), p.r[4] as u8);
                p.w8(p.r[5].wrapping_add(0x00000005), p.r[3] as u8);
                p.pc = 0x800FCF24;
            }
            0x800FCF10 => {
                p.cycles += 5;
                p.w8(p.r[7].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[7].wrapping_add(0x00000005), p.r[2] as u8);
                p.w8(p.r[7].wrapping_add(0x00000006), p.r[2] as u8);
                p.w8(p.r[5].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[5].wrapping_add(0x00000005), p.r[2] as u8);
                p.pc = 0x800FCF24;
            }
            0x800FCF24 => {
                p.cycles += 2;
                p.w8(p.r[5].wrapping_add(0x00000006), p.r[2] as u8);
                p.r[2] = p.r[23] << 3;
                p.pc = 0x800FCF2C;
            }
            0x800FCF2C => {
                p.cycles += 12;
                p.r[2] = p.r[2].wrapping_sub(p.r[23]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[23]);
                p.r[2] = p.r[2] << 4;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00003B28));
                                p.r[3] = p.r[3].wrapping_add(0x00000002);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x00003B28), p.r[3]);
                p.pc = 0x800FCF5C;
            }
            0x800FCF5C => {
                p.cycles += 12;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FCF8C => {
                p.cycles += 6;
                p.r[2] = 0u32 | 0x1;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0x00000A6C), p.r[2] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FCFA4 => {
                p.cycles += 10;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r8(p.r[1].wrapping_add(0x00000A6C)) as u32;
                p.r[2] = 0u32 | 0x1;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0x00000A6C), p.r[2] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FCFCC => {
                p.cycles += 6;
                p.r[2] = 0u32 | 0x1;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0x00000A70), p.r[2] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FCFE4 => {
                p.cycles += 10;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r8(p.r[1].wrapping_add(0x00000A70)) as u32;
                p.r[2] = 0u32 | 0x1;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0x00000A70), p.r[2] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FD00C => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x50B;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                let b_taken = p.r[4] == p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = if b_taken { 0x800FD090 } else { 0x800FD028 };
                if b_taken { return; }
            }
            0x800FD028 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < 1292 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x50A;
                p.pc = if b_taken { 0x800FD044 } else { 0x800FD034 };
            }
            0x800FD034 => {
                p.cycles += 2;
                let b_taken = p.r[4] == p.r[2];
                p.pc = if b_taken { 0x800FD060 } else { 0x800FD03C };
                if b_taken { return; }
            }
            0x800FD03C => {
                p.cycles += 2;
                p.pc = 0x800FD0B8;
                return;
            }
            0x800FD044 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x50C;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x50D;
                p.pc = if b_taken { 0x800FD070 } else { 0x800FD050 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

