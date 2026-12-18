// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8013CF7C {
        if v_pc >= 0x8013C028 && v_pc <= 0x8013C2C8 { f_8013c028(p); return; }
        if v_pc >= 0x8013C2E0 && v_pc <= 0x8013C4A4 { f_8013c2e0(p); return; }
        if v_pc >= 0x8013C4B4 && v_pc <= 0x8013C6E8 { f_8013c4b4(p); return; }
        if v_pc >= 0x8013C6FC && v_pc <= 0x8013C960 { f_8013c6fc(p); return; }
        if v_pc >= 0x8013C968 && v_pc <= 0x8013CAA0 { f_8013c968(p); return; }
        if v_pc >= 0x8013CAA4 && v_pc <= 0x8013CD70 { f_8013caa4(p); return; }
        if v_pc >= 0x8013CD78 && v_pc <= 0x8013CF64 { f_8013cd78(p); return; }
    } else {
        if v_pc >= 0x8013CF7C && v_pc <= 0x8013D0D4 { f_8013cf7c(p); return; }
        if v_pc >= 0x8013D0E4 && v_pc <= 0x8013D284 { f_8013d0e4(p); return; }
        if v_pc >= 0x8013D298 && v_pc <= 0x8013D4E4 { f_8013d298(p); return; }
        if v_pc >= 0x8013D4F4 && v_pc <= 0x8013D6DC { f_8013d4f4(p); return; }
        if v_pc >= 0x8013D6F4 && v_pc <= 0x8013D918 { f_8013d6f4(p); return; }
        if v_pc >= 0x8013D928 && v_pc <= 0x8013DB10 { f_8013d928(p); return; }
        if v_pc >= 0x8013DB38 && v_pc <= 0x8013DDDC { f_8013db38(p); return; }
        if v_pc >= 0x8013DDF4 && v_pc <= 0x8013DFE8 { f_8013ddf4(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_8013c028(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013C028 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[3] = 0x80170000;
                p.r[3] = 0x80176E78;
                p.r[2] = 0x00000009;
                p.r[4] = 0xFFFFFFFF;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DAE7, 0u32);
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DAE6, 0u32);
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DAEB, 0u32);
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DAEA, 0u32);
                cur_pc = 0x8013C060;
            }
            0x8013C060 => {
                cyc += 4;
                p.w32(p.r[3], 0u32);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[4];
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8013C060 } else { 0x8013C070 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013C070 => {
                cyc += 2;
                p.r[31] = 0x8013C078;
                p.cycles = cyc; p.pc = 0x801452F0; return;
            }
            0x8013C078 => {
                cyc += 4;
                p.r[5] = 0x80140000;
                p.r[5] = 0x8013CD30;
                p.r[31] = 0x8013C088;
                p.r[4] = 0x00000002;
                p.cycles = cyc; p.pc = 0x80145320; return;
            }
            0x8013C088 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013C098 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D06EC;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[31] = 0x8013C0B4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x8013CF7C; return;
            }
            0x8013C0B4 => {
                cyc += 6;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D06F8;
                p.r[5] = 0x80170000;
                p.r[5] = 0x80176EA8;
                p.r[31] = 0x8013C0CC;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x8013C0CC => {
                cyc += 16;
                p.r[3] = 0x80170000;
                p.r[3] = 0x80176E78;
                p.r[2] = 0x00000009;
                p.r[4] = 0xFFFFFFFF;
                p.r[1] = 0x80170000;
                p.w8_ram(0x5DAEE, 8, 0u32 as u8);
                p.r[1] = 0x80170000;
                p.w8_ram(0x5DAEE, 0, 0u32 as u8);
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DAE7, 0u32);
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DAE6, 0u32);
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DAEB, 0u32);
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DAEA, 0u32);
                cur_pc = 0x8013C10C;
            }
            0x8013C10C => {
                cyc += 4;
                p.w32(p.r[3], 0u32);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[4];
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8013C10C } else { 0x8013C11C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013C11C => {
                cyc += 2;
                p.r[31] = 0x8013C124;
                p.cycles = cyc; p.pc = 0x801452F0; return;
            }
            0x8013C124 => {
                cyc += 4;
                p.r[5] = 0x80140000;
                p.r[5] = 0x8013CD30;
                p.r[31] = 0x8013C134;
                p.r[4] = 0x00000002;
                p.cycles = cyc; p.pc = 0x80145320; return;
            }
            0x8013C134 => {
                cyc += 12;
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DB97];
                p.r[2] = 0x00000001;
                p.w8(p.r[3], p.r[2] as u8);
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DB9A];
                                p.r[2] = p.r8(p.r[2]) as u32;
                                p.r[2] = p.r[2] & 0x7;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000001;
                cur_pc = if b_taken { 0x8013C1B8 } else { 0x8013C164 };
            }
            0x8013C164 => {
                cyc += 1;
                p.r[3] = 0x00000007;
                cur_pc = 0x8013C168;
            }
            0x8013C168 => {
                cyc += 20;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DB97];
                                p.w8(p.r[2], p.r[4] as u8);
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DB9A];
                                p.w8(p.r[2], p.r[3] as u8);
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DB99];
                                p.w8(p.r[2], p.r[3] as u8);
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DB9A];
                                p.r[2] = p.r8(p.r[2]) as u32;
                                p.r[2] = p.r[2] & 0x7;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8013C168 } else { 0x8013C1B8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013C1B8 => {
                cyc += 28;
                p.r[4] = 0x00000001;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[1] = 0x80170000;
                p.w8_ram(0x5DB9D, 16, 0u32 as u8);
                p.r[3] = 0x80170000;
                p.r[3] = (p.ram[0x5DB9D] >> 16) & 0xFF;
                p.r[2] = 0x80170000;
                p.r[2] = 0x80176E75;
                p.r[1] = 0x80170000;
                p.w8_ram(0x5DAEE, 0, 0u32 as u8);
                p.w8_ram(0x5DB9D, 8, p.r[3] as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DB97];
                p.r[2] = 0x00000002;
                p.r[1] = 0x80170000;
                p.w8_ram(0x5DB9D, 0, p.r[2] as u8);
                p.w8(p.r[3], 0u32 as u8);
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DB9A];
                p.r[7] = 0x00000000;
                p.w8(p.r[2], 0u32 as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DB9B];
                p.r[2] = 0x00001325;
                p.w32(p.r[3], p.r[2]);
                p.r[31] = 0x8013C228;
                p.cycles = cyc; p.pc = 0x8013B84C; return;
            }
            0x8013C228 => {
                cyc += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAEA];
                                p.r[2] = p.r[2] & 0x10;
                let b_taken = p.r[2] == 0u32;
                p.r[16] = 0x00000000;
                cur_pc = if b_taken { 0x8013C254 } else { 0x8013C240 };
            }
            0x8013C240 => {
                cyc += 5;
                p.r[4] = 0x00000001;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[31] = 0x8013C254;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013B84C; return;
            }
            0x8013C254 => {
                cyc += 8;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DBA8];
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DAEC];
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x0000000A;
                if b_taken { p.cycles = cyc; p.pc = 0x8013C344; return; }
                cur_pc = 0x8013C274;
            }
            0x8013C274 => {
                cyc += 9;
                p.r[17] = 0x80170000;
                p.r[17] = p.ram[0x5DAE6];
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAEA];
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DAE6, 0u32);
                p.r[2] = p.r[2] & 0x10;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000016;
                if b_taken { p.cycles = cyc; p.pc = 0x8013C2E4; return; }
                cur_pc = 0x8013C298;
            }
            0x8013C298 => {
                cyc += 1;
                p.r[2] = p.r[16] & 0xFF;
                cur_pc = 0x8013C29C;
            }
            0x8013C29C => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8013C2B4 } else { 0x8013C2A4 };
            }
            0x8013C2A4 => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0698;
                p.r[31] = 0x8013C2B4;
                p.cycles = cyc; p.pc = 0x8013CF7C; return;
            }
            0x8013C2B4 => {
                cyc += 5;
                p.r[4] = 0x00000001;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[31] = 0x8013C2C8;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013B84C; return;
            }
            0x8013C2C8 => {
                cyc += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAEA];
                                p.r[2] = p.r[2] & 0x10;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[16] & 0xFF;
                if !b_taken { p.cycles = cyc; p.pc = 0x8013C2E0; return; }
                cur_pc = 0x8013C29C;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013c2e0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013C2E0 => {
                cyc += 1;
                p.r[4] = 0x00000016;
                cur_pc = 0x8013C2E4;
            }
            0x8013C2E4 => {
                cyc += 5;
                p.r[5] = 0x80170000;
                p.r[5] = 0x80176EA4;
                p.r[6] = 0x00000000;
                p.r[31] = 0x8013C2F8;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013B84C; return;
            }
            0x8013C2F8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000001;
                cur_pc = if b_taken { 0x8013C328 } else { 0x8013C300 };
            }
            0x8013C300 => {
                cyc += 4;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[31] = 0x8013C310;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013B84C; return;
            }
            0x8013C310 => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D06A8;
                p.r[31] = 0x8013C320;
                p.cycles = cyc; p.pc = 0x8013CF7C; return;
            }
            0x8013C320 => {
                cyc += 2;
                p.r[4] = 0x00000016;
                cur_pc = 0x8013C2E4;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013C328 => {
                cyc += 7;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAEC];
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DAE6, p.r[17]);
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DBA8, p.r[2]);
                p.r[4] = 0x0000000A;
                cur_pc = 0x8013C344;
            }
            0x8013C344 => {
                cyc += 4;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[31] = 0x8013C354;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013B84C; return;
            }
            0x8013C354 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x8013C390 } else { 0x8013C35C };
            }
            0x8013C35C => {
                cyc += 5;
                p.r[4] = 0x0000000C;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[31] = 0x8013C370;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013B84C; return;
            }
            0x8013C370 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x8013C390 } else { 0x8013C378 };
            }
            0x8013C378 => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[31] = 0x8013C384;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013B2F8; return;
            }
            0x8013C384 => {
                cyc += 3;
                p.r[2] = p.r[2] ^ 0x2;
                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8013C390;
            }
            0x8013C390 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013C3A8 => {
                cyc += 19;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.r[4] = 0x80170000;
                p.r[4] = 0x80176E78;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[3] = p.ram[0x5DB9E];
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DAE7, 0u32);
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DAE6, 0u32);
                p.r[2] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w32_ram(0x5DB9E, p.r[2]);
                let b_taken = (p.r[3] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x8013C6E8; return; }
                cur_pc = 0x8013C3F4;
            }
            0x8013C3F4 => {
                cyc += 4;
                p.r[21] = p.r[4];
                p.r[20] = 0x00000001;
                p.r[19] = 0x00000007;
                p.r[18] = p.r[21].wrapping_add(0x00000010);
                cur_pc = 0x8013C404;
            }
            0x8013C404 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[21]);
                                p.r[2] = if (p.r[2] as i32) < 7 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8013C578; return; }
                cur_pc = 0x8013C418;
            }
            0x8013C418 => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0704;
                p.r[31] = 0x8013C428;
                p.r[16] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013CF7C; return;
            }
            0x8013C428 => {
                cyc += 11;
                p.r[6] = 0x80170000;
                p.r[6] = p.ram[0x5DAED] & 0xFF;
                p.r[5] = p.r32(p.r[21]);
                p.r[7] = 0x80170000;
                p.r[7] = (p.ram[0x5DAED] >> 8) & 0xFF;
                p.r[2] = 0x80170000;
                p.r[2] = (p.ram[0x5DAED] >> 16) & 0xFF;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0714;
                p.r[31] = 0x8013C454;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x8013C454 => {
                cyc += 8;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DBA8];
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DAEC];
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000009;
                if b_taken { p.cycles = cyc; p.pc = 0x8013C544; return; }
                cur_pc = 0x8013C474;
            }
            0x8013C474 => {
                cyc += 9;
                p.r[17] = 0x80170000;
                p.r[17] = p.ram[0x5DAE6];
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAEA];
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DAE6, 0u32);
                p.r[2] = p.r[2] & 0x10;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000016;
                if b_taken { p.cycles = cyc; p.pc = 0x8013C4E4; return; }
                cur_pc = 0x8013C498;
            }
            0x8013C498 => {
                cyc += 1;
                p.r[2] = p.r[16] & 0xFF;
                cur_pc = 0x8013C49C;
            }
            0x8013C49C => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                if b_taken { p.cycles = cyc; p.pc = 0x8013C4B4; return; }
                cur_pc = 0x8013C4A4;
            }
            0x8013C4A4 => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0698;
                p.r[31] = 0x8013C4B4;
                p.cycles = cyc; p.pc = 0x8013CF7C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013c4b4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013C4B4 => {
                cyc += 5;
                p.r[4] = 0x00000001;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[31] = 0x8013C4C8;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013B84C; return;
            }
            0x8013C4C8 => {
                cyc += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAEA];
                                p.r[2] = p.r[2] & 0x10;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[16] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8013C49C; return; }
                cur_pc = 0x8013C4E0;
            }
            0x8013C4E0 => {
                cyc += 1;
                p.r[4] = 0x00000016;
                cur_pc = 0x8013C4E4;
            }
            0x8013C4E4 => {
                cyc += 5;
                p.r[5] = 0x80170000;
                p.r[5] = 0x80176EA4;
                p.r[6] = 0x00000000;
                p.r[31] = 0x8013C4F8;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013B84C; return;
            }
            0x8013C4F8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000001;
                cur_pc = if b_taken { 0x8013C528 } else { 0x8013C500 };
            }
            0x8013C500 => {
                cyc += 4;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[31] = 0x8013C510;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013B84C; return;
            }
            0x8013C510 => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D06A8;
                p.r[31] = 0x8013C520;
                p.cycles = cyc; p.pc = 0x8013CF7C; return;
            }
            0x8013C520 => {
                cyc += 2;
                p.r[4] = 0x00000016;
                cur_pc = 0x8013C4E4;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013C528 => {
                cyc += 7;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAEC];
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DAE6, p.r[17]);
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DBA8, p.r[2]);
                p.r[4] = 0x00000009;
                cur_pc = 0x8013C544;
            }
            0x8013C544 => {
                cyc += 4;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[31] = 0x8013C554;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013B84C; return;
            }
            0x8013C554 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x00000002;
                cur_pc = if b_taken { 0x8013C6C8 } else { 0x8013C55C };
            }
            0x8013C55C => {
                cyc += 5;
                p.r[5] = 0x80170000;
                p.r[5] = 0x80176BB4;
                p.r[6] = 0x00000000;
                p.r[31] = 0x8013C570;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013B84C; return;
            }
            0x8013C570 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8013C6C8 } else { 0x8013C578 };
            }
            0x8013C578 => {
                cyc += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DB97];
                                p.w8(p.r[2], p.r[20] as u8);
                cur_pc = 0x8013C5C0;
            }
            0x8013C590 => {
                cyc += 12;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DB97];
                                p.w8(p.r[2], p.r[20] as u8);
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DB9A];
                                p.w8(p.r[2], p.r[19] as u8);
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DB99];
                                p.w8(p.r[2], p.r[19] as u8);
                cur_pc = 0x8013C5C0;
            }
            0x8013C5C0 => {
                cyc += 8;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DB9A];
                                p.r[2] = p.r8(p.r[2]) as u32;
                                p.r[2] = p.r[2] & 0x7;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8013C590 } else { 0x8013C5E0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013C5E0 => {
                cyc += 30;
                p.r[1] = 0x80170000;
                p.w8_ram(0x5DB9D, 16, 0u32 as u8);
                p.r[3] = 0x80170000;
                p.r[3] = (p.ram[0x5DB9D] >> 16) & 0xFF;
                p.r[2] = 0x80170000;
                p.r[2] = 0x80176E75;
                p.r[1] = 0x80170000;
                p.w8_ram(0x5DAEE, 0, 0u32 as u8);
                p.w8_ram(0x5DB9D, 8, p.r[3] as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DB97];
                p.r[2] = 0x00000002;
                p.r[1] = 0x80170000;
                p.w8_ram(0x5DB9D, 0, p.r[2] as u8);
                p.w8(p.r[3], 0u32 as u8);
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DB9A];
                                p.w8(p.r[2], 0u32 as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DB9B];
                p.r[2] = 0x00001325;
                p.w32(p.r[3], p.r[2]);
                p.r[2] = p.r32(p.r[18]);
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DAEE] & 0xFF;
                p.w8(p.r[29].wrapping_add(0x00000018), p.r[2] as u8);
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == p.r[3];
                p.r[4] = 0x0000000E;
                cur_pc = if b_taken { 0x8013C670 } else { 0x8013C658 };
            }
            0x8013C658 => {
                cyc += 4;
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[6] = 0x00000000;
                p.r[31] = 0x8013C668;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013B84C; return;
            }
            0x8013C668 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8013C6C8 } else { 0x8013C670 };
            }
            0x8013C670 => {
                cyc += 12;
                p.r[4] = 0x00000006;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[3] = p.r32(p.r[18].wrapping_add(0xFFFFFFF8));
                p.r[2] = 0x80140000;
                p.r[2] = 0x8013CE10;
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DAE7, p.r[2]);
                p.w32(p.r[18].wrapping_add(0xFFFFFFFC), p.r[3]);
                p.r[31] = 0x8013C6A0;
                p.cycles = cyc; p.pc = 0x8013B84C; return;
            }
            0x8013C6A0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[18].wrapping_add(0xFFFFFFF4));
                p.r[4] = 0xFFFFFFFF;
                p.w32(p.r[18].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = 0x8013C6B4;
                p.cycles = cyc; p.pc = 0x8014510C; return;
            }
            0x8013C6B4 => {
                cyc += 5;
                p.r[2] = p.r[2].wrapping_add(0x000001E0);
                p.w32(p.r[18].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.cycles = cyc; p.pc = 0x8013C6FC; return;
            }
            0x8013C6C8 => {
                cyc += 8;
                p.r[4] = 0x80170000;
                p.r[4] = 0x80176E78;
                p.r[3] = p.ram[0x5DB9E];
                                p.r[2] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w32_ram(0x5DB9E, p.r[2]);
                let b_taken = (p.r[3] as i32) > 0;
                if b_taken { p.cycles = cyc; p.pc = 0x8013C404; return; }
                cur_pc = 0x8013C6E8;
            }
            0x8013C6E8 => {
                cyc += 5;
                p.r[2] = 0x80170000;
                p.r[2] = 0x80176E90;
                p.r[3] = 0xFFFFFFFF;
                p.w32_ram(0x5DBA4, p.r[3]);
                p.r[2] = p.ram[0x5DBA4];
                p.cycles = cyc; p.pc = 0x8013C6FC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013c6fc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013C6FC => {
                cyc += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013C724 => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x80170000;
                p.r[2] = 0x80176E88;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32_ram(0x5DBA2, p.r[6]);
                p.r[2] = p.ram[0x5DBA2];
                                p.r[3] = p.r[2] & 0x30;
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x00000020;
                cur_pc = if b_taken { 0x8013C75C } else { 0x8013C74C };
            }
            0x8013C74C => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x00000249;
                cur_pc = if b_taken { 0x8013C770 } else { 0x8013C754 };
            }
            0x8013C754 => {
                cyc += 2;
                p.r[2] = 0x00000246;
                cur_pc = 0x8013C780;
            }
            0x8013C75C => {
                cyc += 5;
                p.r[2] = 0x00000200;
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DBA3, p.r[2]);
                cur_pc = 0x8013C78C;
            }
            0x8013C770 => {
                cyc += 4;
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DBA3, p.r[2]);
                cur_pc = 0x8013C78C;
            }
            0x8013C780 => {
                cyc += 3;
                p.r[3] = 0x80170000;
                p.r[3] = 0x80176E8C;
                p.w32_ram(0x5DBA3, p.r[2]);
                cur_pc = 0x8013C78C;
            }
            0x8013C78C => {
                cyc += 21;
                p.r[2] = 0x80170000;
                p.r[2] = 0x80176E80;
                p.w32_ram(0x5DBA0, p.r[4]);
                p.r[4] = 0x80170000;
                p.r[4] = p.ram[0x5DAE6];
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DB9F, p.r[5]);
                p.r[5] = 0x80170000;
                p.r[5] = p.ram[0x5DAE7];
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DAEA];
                p.r[2] = 0x00000008;
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DB9E, p.r[2]);
                p.r[3] = p.r[3] & 0xE0;
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DBA6, p.r[4]);
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DBA7, p.r[5]);
                let b_taken = p.r[3] == 0u32;
                p.r[4] = 0x00000009;
                cur_pc = if b_taken { 0x8013C7F0 } else { 0x8013C7E0 };
            }
            0x8013C7E0 => {
                cyc += 4;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[31] = 0x8013C7F0;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013B84C; return;
            }
            0x8013C7F0 => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[31] = 0x8013C7FC;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013B2F8; return;
            }
            0x8013C7FC => {
                cyc += 2;
                p.r[31] = 0x8013C804;
                p.cycles = cyc; p.pc = 0x8013C3A8; return;
            }
            0x8013C804 => {
                cyc += 6;
                p.r[2] = if (p.r[2] as i32) < 1 { 1 } else { 0 };
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013C81C => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[22]);
                p.r[22] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[23]);
                p.r[23] = p.r[5];
                p.r[4] = 0xFFFFFFFF;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[31] = 0x8013C854;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.cycles = cyc; p.pc = 0x8014510C; return;
            }
            0x8013C854 => {
                cyc += 16;
                p.r[20] = 0x80170000;
                p.r[20] = 0x80176C3C;
                p.r[19] = 0x80170000;
                p.r[19] = 0x80176E74;
                p.r[21] = 0x80176E75;
                p.r[18] = 0x80170000;
                p.r[18] = 0x80176E94;
                p.r[2] = p.r[2].wrapping_add(0x000001E0);
                p.r[1] = 0x80190000;
                p.w32_ram(0x64540, p.r[2]);
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800D0730;
                p.r[1] = 0x80190000;
                p.w32_ram(0x64541, 0u32);
                p.r[1] = 0x80190000;
                p.w32_ram(0x64542, p.r[2]);
                cur_pc = 0x8013C894;
            }
            0x8013C894 => {
                cyc += 2;
                p.r[31] = 0x8013C89C;
                p.r[4] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x8014510C; return;
            }
            0x8013C89C => {
                cyc += 6;
                p.r[3] = 0x80190000;
                p.r[3] = p.ram[0x64540];
                                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x8013C8DC } else { 0x8013C8B4 };
            }
            0x8013C8B4 => {
                cyc += 10;
                p.r[3] = 0x80190000;
                p.r[3] = p.ram[0x64541];
                                p.r[2] = p.r[3].wrapping_add(0x00000001);
                p.r[1] = 0x80190000;
                p.w32_ram(0x64541, p.r[2]);
                p.r[2] = 0x001E0000;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8013C954 } else { 0x8013C8DC };
            }
            0x8013C8DC => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D05DC;
                p.r[31] = 0x8013C8EC;
                p.cycles = cyc; p.pc = 0x8013CF7C; return;
            }
            0x8013C8EC => {
                cyc += 22;
                p.r[4] = p.r8(p.r[19]) as u32;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000001)) as u32;
                p.r[5] = 0x80190000;
                p.r[5] = p.ram[0x64542];
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[20]);
                p.r[4] = p.r[4] << 2;
                p.r[3] = p.r32(p.r[2]);
                p.r[2] = 0x80170000;
                p.r[2] = (p.ram[0x5DAEE] >> 8) & 0xFF;
                p.r[4] = p.r[4].wrapping_add(p.r[20]);
                p.r[2] = p.r[2] << 2;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.r[1] = 0x80170000;
                p.r[1] = 0x80176BBC;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[6] = p.r32(p.r[1]);
                p.r[7] = p.r32(p.r[4]);
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D05EC;
                p.r[31] = 0x8013C944;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x8013C944 => {
                cyc += 2;
                p.r[31] = 0x8013C94C;
                p.cycles = cyc; p.pc = 0x8013BE4C; return;
            }
            0x8013C94C => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x8013C958;
            }
            0x8013C954 => {
                cyc += 1;
                p.r[2] = 0x00000000;
                cur_pc = 0x8013C958;
            }
            0x8013C958 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8013CAA4; return; }
                cur_pc = 0x8013C960;
            }
            0x8013C960 => {
                cyc += 2;
                p.r[31] = 0x8013C968;
                p.cycles = cyc; p.pc = 0x80145444; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013c968(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013C968 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[23];
                cur_pc = if b_taken { 0x8013CA1C } else { 0x8013C970 };
            }
            0x8013C970 => {
                cyc += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DB97];
                                p.r[2] = p.r8(p.r[2]) as u32;
                                p.r[17] = p.r[2] & 0x3;
                cur_pc = 0x8013C988;
            }
            0x8013C988 => {
                cyc += 2;
                p.r[31] = 0x8013C990;
                p.cycles = cyc; p.pc = 0x8013ADB4; return;
            }
            0x8013C990 => {
                cyc += 3;
                p.r[16] = p.r[2];
                let b_taken = p.r[16] == 0u32;
                p.r[2] = p.r[16] & 0x4;
                cur_pc = if b_taken { 0x8013CA08 } else { 0x8013C99C };
            }
            0x8013C99C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16] & 0x2;
                cur_pc = if b_taken { 0x8013C9D0 } else { 0x8013C9A4 };
            }
            0x8013C9A4 => {
                cyc += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAE7];
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8013C9CC } else { 0x8013C9B8 };
            }
            0x8013C9B8 => {
                cyc += 5;
                p.r[4] = p.r8(p.r[21]) as u32;
                p.r[5] = 0x80190000;
                p.r[5] = 0x801914F0;
                let j_tgt = p.r[2];
                p.r[31] = 0x8013C9CC;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013C9CC => {
                cyc += 1;
                p.r[2] = p.r[16] & 0x2;
                cur_pc = 0x8013C9D0;
            }
            0x8013C9D0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8013C988 } else { 0x8013C9D8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013C9D8 => {
                cyc += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAE6];
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8013C988 } else { 0x8013C9EC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013C9EC => {
                cyc += 5;
                p.r[4] = p.r8(p.r[19]) as u32;
                p.r[5] = 0x80190000;
                p.r[5] = 0x801914E8;
                let j_tgt = p.r[2];
                p.r[31] = 0x8013CA00;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013CA00 => {
                cyc += 2;
                cur_pc = 0x8013C988;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013CA08 => {
                cyc += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DB97];
                                p.w8(p.r[2], p.r[17] as u8);
                p.r[4] = p.r[23];
                cur_pc = 0x8013CA1C;
            }
            0x8013CA1C => {
                cyc += 4;
                p.r[5] = 0x80190000;
                p.r[5] = 0x801914F0;
                let b_taken = p.r[4] == 0u32;
                p.r[3] = 0x00000007;
                cur_pc = if b_taken { 0x8013CA48 } else { 0x8013CA2C };
            }
            0x8013CA2C => {
                cyc += 1;
                p.r[6] = 0xFFFFFFFF;
                cur_pc = 0x8013CA30;
            }
            0x8013CA30 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[5]) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[4], p.r[2] as u8);
                let b_taken = p.r[3] != p.r[6];
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8013CA30 } else { 0x8013CA48 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013CA48 => {
                cyc += 2;
                p.r[31] = 0x8013CA50;
                p.r[4] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x8014510C; return;
            }
            0x8013CA50 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[18]);
                                p.r[3] = p.r[3].wrapping_add(0x0000003C);
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x8013CA70 } else { 0x8013CA68 };
            }
            0x8013CA68 => {
                cyc += 2;
                p.r[31] = 0x8013CA70;
                p.cycles = cyc; p.pc = 0x8013C3A8; return;
            }
            0x8013CA70 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0xFFFFFFFC));
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8013CA88 } else { 0x8013CA80 };
            }
            0x8013CA80 => {
                cyc += 2;
                p.r[31] = 0x8013CA88;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013CAD4; return;
            }
            0x8013CA88 => {
                cyc += 2;
                let b_taken = p.r[22] != 0u32;
                cur_pc = if b_taken { 0x8013CAA0 } else { 0x8013CA90 };
            }
            0x8013CA90 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0xFFFFFFFC));
                                let b_taken = (p.r[2] as i32) > 0;
                if b_taken { p.cycles = cyc; p.pc = 0x8013C894; return; }
                cur_pc = 0x8013CAA0;
            }
            0x8013CAA0 => {
                cyc += 1;
                p.r[2] = p.r32(p.r[18].wrapping_add(0xFFFFFFFC));
                p.cycles = cyc; p.pc = 0x8013CAA4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013caa4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013CAA4 => {
                cyc += 12;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013CAD4 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = p.r[4];
                p.r[4] = 0xFFFFFFFF;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[31] = 0x8013CAF8;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.cycles = cyc; p.pc = 0x8014510C; return;
            }
            0x8013CAF8 => {
                cyc += 15;
                p.r[19] = 0x80170000;
                p.r[19] = 0x80176BBC;
                p.r[17] = 0x80170000;
                p.r[17] = 0x80176E74;
                p.r[16] = 0x80170000;
                p.r[16] = 0x80176C3C;
                p.r[2] = p.r[2].wrapping_add(0x000001E0);
                p.r[1] = 0x80190000;
                p.w32_ram(0x64540, p.r[2]);
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800D0738;
                p.r[1] = 0x80190000;
                p.w32_ram(0x64541, 0u32);
                p.r[1] = 0x80190000;
                p.w32_ram(0x64542, p.r[2]);
                cur_pc = 0x8013CB34;
            }
            0x8013CB34 => {
                cyc += 2;
                p.r[31] = 0x8013CB3C;
                p.r[4] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x8014510C; return;
            }
            0x8013CB3C => {
                cyc += 6;
                p.r[3] = 0x80190000;
                p.r[3] = p.ram[0x64540];
                                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x8013CB7C } else { 0x8013CB54 };
            }
            0x8013CB54 => {
                cyc += 10;
                p.r[3] = 0x80190000;
                p.r[3] = p.ram[0x64541];
                                p.r[2] = p.r[3].wrapping_add(0x00000001);
                p.r[1] = 0x80190000;
                p.w32_ram(0x64541, p.r[2]);
                p.r[2] = 0x001E0000;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8013CBEC } else { 0x8013CB7C };
            }
            0x8013CB7C => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D05DC;
                p.r[31] = 0x8013CB8C;
                p.cycles = cyc; p.pc = 0x8013CF7C; return;
            }
            0x8013CB8C => {
                cyc += 20;
                p.r[4] = p.r8(p.r[17]) as u32;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                p.r[5] = 0x80190000;
                p.r[5] = p.ram[0x64542];
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[4] = p.r[4] << 2;
                p.r[3] = p.r32(p.r[2]);
                p.r[2] = 0x80170000;
                p.r[2] = (p.ram[0x5DAEE] >> 8) & 0xFF;
                p.r[4] = p.r[4].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.r[6] = p.r32(p.r[2]);
                p.r[7] = p.r32(p.r[4]);
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D05EC;
                p.r[31] = 0x8013CBDC;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x8013CBDC => {
                cyc += 2;
                p.r[31] = 0x8013CBE4;
                p.cycles = cyc; p.pc = 0x8013BE4C; return;
            }
            0x8013CBE4 => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x8013CBF0;
            }
            0x8013CBEC => {
                cyc += 1;
                p.r[2] = 0x00000000;
                cur_pc = 0x8013CBF0;
            }
            0x8013CBF0 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x8013CC20 } else { 0x8013CBF8 };
            }
            0x8013CBF8 => {
                cyc += 8;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DBB4];
                                p.r[2] = p.r32(p.r[2]);
                p.r[3] = 0x01000000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x8013CC20 } else { 0x8013CC18 };
            }
            0x8013CC18 => {
                cyc += 2;
                let b_taken = p.r[18] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8013CB34 } else { 0x8013CC20 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013CC20 => {
                cyc += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013CC40 => {
                cyc += 44;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DB97];
                p.r[6] = 0x00020000;
                p.w8(p.r[2], 0u32 as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DB9A];
                p.r[2] = 0x00000080;
                p.w8(p.r[3], p.r[2] as u8);
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DBB0];
                p.r[6] = 0x00020943;
                p.w32(p.r[2], p.r[6]);
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DB9B];
                p.r[2] = 0x00001323;
                p.w32(p.r[3], p.r[2]);
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DBB1];
                                p.r[2] = p.r32(p.r[3]);
                                p.r[2] = p.r[2] | 0x8000;
                p.w32(p.r[3], p.r[2]);
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DBB2];
                                p.w32(p.r[2], p.r[4]);
                p.r[2] = 0x00010000;
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DBB3];
                p.r[5] = p.r[5] | p.r[2];
                p.w32(p.r[3], p.r[5]);
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DBB4];
                p.r[2] = 0x11000000;
                p.w32(p.r[3], p.r[2]);
                p.r[4] = 0x80170000;
                p.r[4] = p.ram[0x5DBB4];
                                p.r[2] = p.r32(p.r[4]);
                p.r[3] = 0x01000000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[4];
                cur_pc = if b_taken { 0x8013CD08 } else { 0x8013CCF0 };
            }
            0x8013CCF0 => {
                cyc += 1;
                p.r[4] = 0x01000000;
                cur_pc = 0x8013CCF4;
            }
            0x8013CCF4 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[3]);
                                p.r[2] = p.r[2] & p.r[4];
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8013CCF4 } else { 0x8013CD08 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013CD08 => {
                cyc += 6;
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DB9B];
                p.r[2] = 0x00001325;
                p.w32(p.r[3], p.r[2]);
                let j_tgt = p.r[31];
                p.r[2] = 0x00000000;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013CD20 => {
                cyc += 4;
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DB90, p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013CD30 => {
                cyc += 11;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DB97];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[2] = p.r8(p.r[2]) as u32;
                p.r[18] = 0x80170000;
                p.r[18] = 0x80176E75;
                p.r[17] = p.r[2] & 0x3;
                cur_pc = 0x8013CD5C;
            }
            0x8013CD5C => {
                cyc += 2;
                p.r[31] = 0x8013CD64;
                p.cycles = cyc; p.pc = 0x8013ADB4; return;
            }
            0x8013CD64 => {
                cyc += 3;
                p.r[16] = p.r[2];
                let b_taken = p.r[16] == 0u32;
                p.r[2] = p.r[16] & 0x4;
                if b_taken { p.cycles = cyc; p.pc = 0x8013CDE4; return; }
                cur_pc = 0x8013CD70;
            }
            0x8013CD70 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16] & 0x2;
                p.cycles = cyc; p.pc = if b_taken { 0x8013CDA4 } else { 0x8013CD78 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013cd78(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013CD78 => {
                cyc += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAE7];
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8013CDA0 } else { 0x8013CD8C };
            }
            0x8013CD8C => {
                cyc += 5;
                p.r[4] = p.r8(p.r[18]) as u32;
                p.r[5] = 0x80190000;
                p.r[5] = 0x801914F0;
                let j_tgt = p.r[2];
                p.r[31] = 0x8013CDA0;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013CDA0 => {
                cyc += 1;
                p.r[2] = p.r[16] & 0x2;
                cur_pc = 0x8013CDA4;
            }
            0x8013CDA4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8013CD5C; return; }
                cur_pc = 0x8013CDAC;
            }
            0x8013CDAC => {
                cyc += 5;
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DAE6];
                                let b_taken = p.r[3] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8013CD5C; return; }
                cur_pc = 0x8013CDC0;
            }
            0x8013CDC0 => {
                cyc += 7;
                p.r[2] = 0x80170000;
                p.r[2] = 0x80176E74;
                p.r[4] = p.ram[0x5DB9D] & 0xFF;
                p.r[5] = 0x80190000;
                p.r[5] = 0x801914E8;
                let j_tgt = p.r[3];
                p.r[31] = 0x8013CDDC;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013CDDC => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8013CD5C; return;
            }
            0x8013CDE4 => {
                cyc += 11;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DB97];
                                p.w8(p.r[2], p.r[17] as u8);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013CE10 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5];
                p.r[2] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                let b_taken = p.r[4] != p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                cur_pc = if b_taken { 0x8013CE98 } else { 0x8013CE2C };
            }
            0x8013CE2C => {
                cyc += 6;
                p.r[16] = 0x80170000;
                p.r[16] = 0x80176E90;
                p.r[2] = p.ram[0x5DBA4];
                                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x8013CEA8 } else { 0x8013CE44 };
            }
            0x8013CE44 => {
                cyc += 6;
                p.r[4] = 0x80170000;
                p.r[4] = p.ram[0x5DBA1];
                p.r[5] = 0x80170000;
                p.r[5] = p.ram[0x5DBA3];
                p.r[31] = 0x8013CE5C;
                p.cycles = cyc; p.pc = 0x8013CC40; return;
            }
            0x8013CE5C => {
                cyc += 15;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DBA3];
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DBA1];
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DBA1, p.r[2]);
                p.r[2] = p.r32(p.r[16]);
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[16], p.r[2]);
                p.r[2] = p.r32(p.r[16]);
                cur_pc = 0x8013CEA8;
            }
            0x8013CE98 => {
                cyc += 4;
                p.r[3] = 0x80170000;
                p.r[3] = 0x80176E90;
                p.r[2] = 0xFFFFFFFF;
                p.w32_ram(0x5DBA4, p.r[2]);
                cur_pc = 0x8013CEA8;
            }
            0x8013CEA8 => {
                cyc += 2;
                p.r[31] = 0x8013CEB0;
                p.r[4] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x8014510C; return;
            }
            0x8013CEB0 => {
                cyc += 8;
                p.r[3] = 0x80170000;
                p.r[3] = 0x80176E94;
                p.w32_ram(0x5DBA5, p.r[2]);
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DBA4];
                                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8013CEEC } else { 0x8013CED0 };
            }
            0x8013CED0 => {
                cyc += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DB9E];
                                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x8013CEEC } else { 0x8013CEE4 };
            }
            0x8013CEE4 => {
                cyc += 2;
                p.r[31] = 0x8013CEEC;
                p.cycles = cyc; p.pc = 0x8013C3A8; return;
            }
            0x8013CEEC => {
                cyc += 6;
                p.r[16] = 0x80170000;
                p.r[16] = 0x80176E90;
                p.r[2] = p.ram[0x5DBA4];
                                let b_taken = (p.r[2] as i32) > 0;
                p.r[4] = 0x00000009;
                cur_pc = if b_taken { 0x8013CF64 } else { 0x8013CF04 };
            }
            0x8013CF04 => {
                cyc += 12;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DBA6];
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DBA7];
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DAE6, p.r[2]);
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DAE7, p.r[3]);
                p.r[31] = 0x8013CF34;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013B84C; return;
            }
            0x8013CF34 => {
                cyc += 5;
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DAE8];
                                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x8013CF64 } else { 0x8013CF48 };
            }
            0x8013CF48 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16]);
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x00000005;
                cur_pc = if b_taken { 0x8013CF5C } else { 0x8013CF58 };
            }
            0x8013CF58 => {
                cyc += 1;
                p.r[4] = 0x00000002;
                cur_pc = 0x8013CF5C;
            }
            0x8013CF5C => {
                cyc += 2;
                let j_tgt = p.r[3];
                p.r[31] = 0x8013CF64;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013CF64 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013cf7c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013CF7C => {
                cyc += 3;
                p.r[10] = 0x000000B0;
                let j_tgt = p.r[10];
                p.r[9] = 0x0000003F;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013CF8C => {
                cyc += 15;
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DBB6];
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAEC];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[21]);
                p.r[21] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[19]);
                p.r[19] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[17]);
                let b_taken = p.r[3] == p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[16]);
                cur_pc = if b_taken { 0x8013CFEC } else { 0x8013CFC8 };
            }
            0x8013CFC8 => {
                cyc += 2;
                p.r[31] = 0x8013CFD0;
                p.cycles = cyc; p.pc = 0x8013D298; return;
            }
            0x8013CFD0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8013D24C; return; }
                cur_pc = 0x8013CFD8;
            }
            0x8013CFD8 => {
                cyc += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAEC];
                                p.r[1] = 0x80170000;
                p.w32_ram(0x5DBB6, p.r[2]);
                cur_pc = 0x8013CFEC;
            }
            0x8013CFEC => {
                cyc += 4;
                p.r[3] = p.r8(p.r[19]) as u32;
                p.r[2] = 0x0000005C;
                let b_taken = p.r[3] == p.r[2];
                p.r[4] = 0x00000001;
                cur_pc = if b_taken { 0x8013D00C } else { 0x8013CFFC };
            }
            0x8013CFFC => {
                cyc += 2;
                p.r[2] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013D24C; return;
            }
            0x8013D004 => {
                cyc += 2;
                p.w8(p.r[29].wrapping_add(0x00000010), 0u32 as u8);
                cur_pc = 0x8013D09C;
            }
            0x8013D00C => {
                cyc += 4;
                p.w8(p.r[29].wrapping_add(0x00000010), 0u32 as u8);
                p.r[16] = p.r[19];
                p.r[18] = 0x00000000;
                p.r[20] = 0x0000005C;
                cur_pc = 0x8013D01C;
            }
            0x8013D01C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16]) as u32;
                                let b_taken = p.r[2] == p.r[20];
                p.r[17] = p.r[29].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x8013D060 } else { 0x8013D02C };
            }
            0x8013D02C => {
                cyc += 2;
                p.r[3] = 0x0000005C;
                p.r[2] = p.r8(p.r[16]) as u32;
                cur_pc = 0x8013D034;
            }
            0x8013D034 => {
                cyc += 3;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[18] as i32) < 8 { 1 } else { 0 };
                cur_pc = if b_taken { 0x8013D0A0 } else { 0x8013D040 };
            }
            0x8013D040 => {
                cyc += 7;
                p.r[2] = p.r8(p.r[16]) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.w8(p.r[17], p.r[2] as u8);
                p.r[2] = p.r8(p.r[16]) as u32;
                                let b_taken = p.r[2] != p.r[3];
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8013D034 } else { 0x8013D05C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013D05C => {
                cyc += 1;
                p.r[2] = p.r8(p.r[16]) as u32;
                cur_pc = 0x8013D060;
            }
            0x8013D060 => {
                cyc += 3;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[18] as i32) < 8 { 1 } else { 0 };
                cur_pc = if b_taken { 0x8013D0A0 } else { 0x8013D06C };
            }
            0x8013D06C => {
                cyc += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.w8(p.r[17], 0u32 as u8);
                p.r[31] = 0x8013D07C;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x8013D58C; return;
            }
            0x8013D07C => {
                cyc += 4;
                p.r[4] = p.r[2];
                p.r[2] = 0xFFFFFFFF;
                let b_taken = p.r[4] == p.r[2];
                cur_pc = if b_taken { 0x8013D004 } else { 0x8013D08C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013D08C => {
                cyc += 4;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8013D01C } else { 0x8013D09C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013D09C => {
                cyc += 1;
                p.r[2] = if (p.r[18] as i32) < 8 { 1 } else { 0 };
                cur_pc = 0x8013D0A0;
            }
            0x8013D0A0 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8013D0D4 } else { 0x8013D0A8 };
            }
            0x8013D0A8 => {
                cyc += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAE9];
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[5] = p.r[19];
                if b_taken { p.cycles = cyc; p.pc = 0x8013D248; return; }
                cur_pc = 0x8013D0BC;
            }
            0x8013D0BC => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0744;
                p.r[31] = 0x8013D0CC;
                p.r[6] = p.r[18];
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x8013D0CC => {
                cyc += 2;
                p.r[2] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013D24C; return;
            }
            0x8013D0D4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x8013D108 } else { 0x8013D0E4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013d0e4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013D0E4 => {
                cyc += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAE9];
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[5] = p.r[19];
                cur_pc = if b_taken { 0x8013D248 } else { 0x8013D0F8 };
            }
            0x8013D0F8 => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0760;
                cur_pc = 0x8013D240;
            }
            0x8013D108 => {
                cyc += 2;
                p.r[31] = 0x8013D110;
                p.w8(p.r[17], 0u32 as u8);
                p.cycles = cyc; p.pc = 0x8013D638; return;
            }
            0x8013D110 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8013D144 } else { 0x8013D118 };
            }
            0x8013D118 => {
                cyc += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAE9];
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x8013D24C } else { 0x8013D12C };
            }
            0x8013D12C => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0778;
                p.r[31] = 0x8013D13C;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x8013D13C => {
                cyc += 2;
                p.r[2] = 0x00000000;
                cur_pc = 0x8013D24C;
            }
            0x8013D144 => {
                cyc += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAE9];
                                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = 0x00000000;
                cur_pc = if b_taken { 0x8013D16C } else { 0x8013D15C };
            }
            0x8013D15C => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0794;
                p.r[31] = 0x8013D16C;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x8013D16C => {
                cyc += 5;
                p.r[2] = 0x80190000;
                p.r[2] = 0x80191514;
                p.r[16] = 0x8019150C;
                p.r[19] = 0x80191514;
                p.r[17] = 0x00000000;
                cur_pc = 0x8013D180;
            }
            0x8013D180 => {
                cyc += 7;
                p.r[1] = 0x80190000;
                p.r[1] = 0x80191514;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r8(p.r[1]) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[19];
                cur_pc = if b_taken { 0x8013D224 } else { 0x8013D19C };
            }
            0x8013D19C => {
                cyc += 2;
                p.r[31] = 0x8013D1A4;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x8013D274; return;
            }
            0x8013D1A4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8013D20C } else { 0x8013D1AC };
            }
            0x8013D1AC => {
                cyc += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAE9];
                                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8013D1D4 } else { 0x8013D1C4 };
            }
            0x8013D1C4 => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D07B4;
                p.r[31] = 0x8013D1D4;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x8013D1D4 => {
                cyc += 14;
                p.r[2] = p.r32(p.r[16]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.w32(p.r[21], p.r[2]);
                p.w32(p.r[21].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[21].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[21].wrapping_add(0x0000000C), p.r[5]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.w32(p.r[21].wrapping_add(0x00000010), p.r[2]);
                p.w32(p.r[21].wrapping_add(0x00000014), p.r[3]);
                p.r[2] = p.r[16];
                cur_pc = 0x8013D24C;
            }
            0x8013D20C => {
                cyc += 6;
                p.r[16] = p.r[16].wrapping_add(0x00000018);
                p.r[19] = p.r[19].wrapping_add(0x00000018);
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < 64 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000018);
                cur_pc = if b_taken { 0x8013D180 } else { 0x8013D224 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013D224 => {
                cyc += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAE9];
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x8013D248 } else { 0x8013D238 };
            }
            0x8013D238 => {
                cyc += 2;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D07C0;
                cur_pc = 0x8013D240;
            }
            0x8013D240 => {
                cyc += 2;
                p.r[31] = 0x8013D248;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x8013D248 => {
                cyc += 1;
                p.r[2] = 0x00000000;
                cur_pc = 0x8013D24C;
            }
            0x8013D24C => {
                cyc += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[29] = p.r[29].wrapping_add(0x00000050);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013D274 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8013D284;
                p.r[6] = 0x0000000C;
                p.cycles = cyc; p.pc = 0x8013D9A4; return;
            }
            0x8013D284 => {
                cyc += 5;
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013d298(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013D298 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.r[4] = 0x00000001;
                p.r[5] = 0x00000010;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = 0x80190000;
                p.r[16] = 0x8019310C;
                p.r[6] = 0x8019310C;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[31] = 0x8013D2D0;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.cycles = cyc; p.pc = 0x8013D8F4; return;
            }
            0x8013D2D0 => {
                cyc += 4;
                p.r[17] = p.r[2];
                p.r[2] = 0x00000001;
                let b_taken = p.r[17] == p.r[2];
                p.r[4] = p.r[16].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8013D30C } else { 0x8013D2E0 };
            }
            0x8013D2E0 => {
                cyc += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAE9];
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8013D564; return; }
                cur_pc = 0x8013D2F4;
            }
            0x8013D2F4 => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D07D0;
                p.r[31] = 0x8013D304;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x8013D304 => {
                cyc += 2;
                p.r[2] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013D564; return;
            }
            0x8013D30C => {
                cyc += 4;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800D07FC;
                p.r[31] = 0x8013D31C;
                p.r[6] = 0x00000005;
                p.cycles = cyc; p.pc = 0x8013D9A4; return;
            }
            0x8013D31C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8013D350 } else { 0x8013D324 };
            }
            0x8013D324 => {
                cyc += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAE9];
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8013D564; return; }
                cur_pc = 0x8013D338;
            }
            0x8013D338 => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0804;
                p.r[31] = 0x8013D348;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x8013D348 => {
                cyc += 2;
                p.r[2] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013D564; return;
            }
            0x8013D350 => {
                cyc += 11;
                p.r[5] = 0x80190000;
                p.r[5] = 0x80193198;
                p.r[2] = p.op_lwl(0x8019319B, p.r[2]);
                p.r[2] = p.op_lwr(0x80193198, p.r[2]);
                                p.op_swl(p.r[29].wrapping_add(0x0000001B), p.r[2]);
                p.op_swr(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[4] = 0x00000001;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[31] = 0x8013D37C;
                p.r[6] = p.r[16];
                p.cycles = cyc; p.pc = 0x8013D8F4; return;
            }
            0x8013D37C => {
                cyc += 2;
                let b_taken = p.r[2] == p.r[17];
                cur_pc = if b_taken { 0x8013D3B4 } else { 0x8013D384 };
            }
            0x8013D384 => {
                cyc += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAE9];
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8013D564; return; }
                cur_pc = 0x8013D398;
            }
            0x8013D398 => {
                cyc += 5;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0834;
                p.r[31] = 0x8013D3AC;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x8013D3AC => {
                cyc += 2;
                p.r[2] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013D564; return;
            }
            0x8013D3B4 => {
                cyc += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAE9];
                                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[16];
                cur_pc = if b_taken { 0x8013D3DC } else { 0x8013D3CC };
            }
            0x8013D3CC => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0858;
                p.r[31] = 0x8013D3DC;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x8013D3DC => {
                cyc += 3;
                p.r[2] = 0x00000001;
                let b_taken = p.r[2] == 0u32;
                p.r[7] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8013D508; return; }
                cur_pc = 0x8013D3E8;
            }
            0x8013D3E8 => {
                cyc += 3;
                p.r[20] = 0x80190000;
                p.r[20] = 0x80191B14;
                p.r[21] = 0x80191B18;
                cur_pc = 0x8013D3F4;
            }
            0x8013D3F4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17]) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[7] << 1;
                if b_taken { p.cycles = cyc; p.pc = 0x8013D508; return; }
                cur_pc = 0x8013D404;
            }
            0x8013D404 => {
                cyc += 25;
                p.r[2] = p.r[2].wrapping_add(p.r[7]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[7]);
                p.r[16] = p.r[2] << 2;
                p.r[2] = p.r[16].wrapping_add(p.r[20]);
                p.r[3] = p.op_lwl(p.r[17].wrapping_add(0x00000005), p.r[3]);
                p.r[3] = p.op_lwr(p.r[17].wrapping_add(0x00000002), p.r[3]);
                                p.op_swl(p.r[2].wrapping_add(0x00000003), p.r[3]);
                p.op_swr(p.r[2], p.r[3]);
                p.r[18] = p.r[16].wrapping_add(p.r[21]);
                p.r[4] = p.r[18];
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000006)) as u32;
                p.r[19] = p.r[7].wrapping_add(0x00000001);
                p.r[1] = 0x80190000;
                p.r[1] = 0x80191B0C;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1], p.r[19]);
                p.r[1] = 0x80190000;
                p.r[1] = 0x80191B10;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1], p.r[2]);
                p.r[6] = p.r8(p.r[17]) as u32;
                p.r[31] = 0x8013D468;
                p.r[5] = p.r[17].wrapping_add(0x00000008);
                p.cycles = cyc; p.pc = 0x8013D960; return;
            }
            0x8013D468 => {
                cyc += 15;
                p.r[2] = p.r8(p.r[17]) as u32;
                                p.r[2] = p.r[18].wrapping_add(p.r[2]);
                p.w8(p.r[2], 0u32 as u8);
                p.r[3] = p.r8(p.r[17]) as u32;
                                p.r[2] = p.r[3] & 0x1;
                p.r[2] = p.r[2].wrapping_add(0x00000008);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAE9];
                                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(p.r[3]);
                cur_pc = if b_taken { 0x8013D4E4 } else { 0x8013D4A4 };
            }
            0x8013D4A4 => {
                cyc += 16;
                p.r[1] = 0x80190000;
                p.r[1] = 0x80191B14;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[5] = p.r32(p.r[1]);
                p.r[1] = 0x80190000;
                p.r[1] = 0x80191B0C;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[6] = p.r32(p.r[1]);
                p.r[1] = 0x80190000;
                p.r[1] = 0x80191B10;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[7] = p.r32(p.r[1]);
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0878;
                p.r[31] = 0x8013D4E4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[18]);
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x8013D4E4 => {
                cyc += 4;
                p.r[7] = p.r[19];
                p.r[2] = if (p.r[7] as i32) < 128 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x8013D534 } else { 0x8013D4F4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013d4f4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013D4F4 => {
                cyc += 5;
                p.r[2] = 0x80190000;
                p.r[2] = 0x8019390C;
                p.r[2] = if p.r[17] < p.r[2] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8013D3F4; return; }
                cur_pc = 0x8013D508;
            }
            0x8013D508 => {
                cyc += 3;
                p.r[2] = if (p.r[7] as i32) < 128 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[7] << 1;
                cur_pc = if b_taken { 0x8013D534 } else { 0x8013D514 };
            }
            0x8013D514 => {
                cyc += 8;
                p.r[2] = p.r[2].wrapping_add(p.r[7]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[7]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80190000;
                p.r[1] = 0x80191B10;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1], 0u32);
                cur_pc = 0x8013D534;
            }
            0x8013D534 => {
                cyc += 7;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAE9];
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DBB5, 0u32);
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8013D564 } else { 0x8013D550 };
            }
            0x8013D550 => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D088C;
                p.r[31] = 0x8013D560;
                p.r[5] = p.r[7];
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x8013D560 => {
                cyc += 1;
                p.r[2] = 0x00000001;
                cur_pc = 0x8013D564;
            }
            0x8013D564 => {
                cyc += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013D58C => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = 0x80190000;
                p.r[18] = 0x80191B18;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                cur_pc = 0x8013D5C0;
            }
            0x8013D5C0 => {
                cyc += 7;
                p.r[1] = 0x80190000;
                p.r[1] = 0x80191B10;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r32(p.r[1]);
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8013D610 } else { 0x8013D5DC };
            }
            0x8013D5DC => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[19];
                p.r[4] = p.r[20];
                cur_pc = if b_taken { 0x8013D5FC } else { 0x8013D5E4 };
            }
            0x8013D5E4 => {
                cyc += 2;
                p.r[31] = 0x8013D5EC;
                p.r[5] = p.r[18];
                p.cycles = cyc; p.pc = 0x8013D994; return;
            }
            0x8013D5EC => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[18] = p.r[18].wrapping_add(0x0000002C);
                cur_pc = if b_taken { 0x8013D600 } else { 0x8013D5F4 };
            }
            0x8013D5F4 => {
                cyc += 2;
                p.r[2] = p.r[16].wrapping_add(0x00000001);
                cur_pc = 0x8013D614;
            }
            0x8013D5FC => {
                cyc += 1;
                p.r[18] = p.r[18].wrapping_add(0x0000002C);
                cur_pc = 0x8013D600;
            }
            0x8013D600 => {
                cyc += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < 128 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x0000002C);
                cur_pc = if b_taken { 0x8013D5C0 } else { 0x8013D610 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013D610 => {
                cyc += 1;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x8013D614;
            }
            0x8013D614 => {
                cyc += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013D638 => {
                cyc += 13;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DBB5];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[22]);
                p.r[22] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                let b_taken = p.r[22] == p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                if b_taken { p.cycles = cyc; p.pc = 0x8013D8C4; return; }
                cur_pc = 0x8013D66C;
            }
            0x8013D66C => {
                cyc += 14;
                p.r[4] = 0x00000001;
                p.r[2] = p.r[22] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[22]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[22]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80190000;
                p.r[1] = 0x80191AE8;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[5] = p.r32(p.r[1]);
                p.r[16] = 0x80190000;
                p.r[16] = 0x8019310C;
                p.r[31] = 0x8013D6A4;
                p.r[6] = 0x8019310C;
                p.cycles = cyc; p.pc = 0x8013D8F4; return;
            }
            0x8013D6A4 => {
                cyc += 3;
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x8013D6DC } else { 0x8013D6B0 };
            }
            0x8013D6B0 => {
                cyc += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAE9];
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = 0xFFFFFFFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8013D8C8; return; }
                cur_pc = 0x8013D6C4;
            }
            0x8013D6C4 => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D08B0;
                p.r[31] = 0x8013D6D4;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x8013D6D4 => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x8013D8C8; return;
            }
            0x8013D6DC => {
                cyc += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAE9];
                                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = 0x00000000;
                p.cycles = cyc; p.pc = if b_taken { 0x8013D704 } else { 0x8013D6F4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013d6f4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013D6F4 => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D08D0;
                p.r[31] = 0x8013D704;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x8013D704 => {
                cyc += 3;
                p.r[2] = 0x00000001;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8013D870 } else { 0x8013D710 };
            }
            0x8013D710 => {
                cyc += 5;
                p.r[21] = 0x80190000;
                p.r[21] = 0x8019150C;
                p.r[19] = 0x80191514;
                p.r[17] = 0x00000000;
                p.r[20] = 0x8019150C;
                cur_pc = 0x8013D724;
            }
            0x8013D724 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16]) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8013D870 } else { 0x8013D734 };
            }
            0x8013D734 => {
                cyc += 8;
                p.r[2] = p.op_lwl(p.r[16].wrapping_add(0x00000005), p.r[2]);
                p.r[2] = p.op_lwr(p.r[16].wrapping_add(0x00000002), p.r[2]);
                                p.op_swl(p.r[29].wrapping_add(0x0000001B), p.r[2]);
                p.op_swr(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[31] = 0x8013D754;
                p.r[5] = p.r[20];
                p.cycles = cyc; p.pc = 0x8013AC30; return;
            }
            0x8013D754 => {
                cyc += 9;
                p.r[2] = p.r[21].wrapping_add(0x00000004);
                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.r[3] = p.op_lwl(p.r[16].wrapping_add(0x0000000D), p.r[3]);
                p.r[3] = p.op_lwr(p.r[16].wrapping_add(0x0000000A), p.r[3]);
                                p.op_swl(p.r[2].wrapping_add(0x00000003), p.r[3]);
                p.op_swr(p.r[2], p.r[3]);
                let b_taken = p.r[18] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8013D788 } else { 0x8013D778 };
            }
            0x8013D778 => {
                cyc += 2;
                let b_taken = p.r[18] == p.r[2];
                p.r[4] = p.r[19];
                cur_pc = if b_taken { 0x8013D798 } else { 0x8013D780 };
            }
            0x8013D780 => {
                cyc += 2;
                cur_pc = 0x8013D7B8;
            }
            0x8013D788 => {
                cyc += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = p.ram[0x3423B] & 0xFFFF;
                p.w16(p.r[21].wrapping_add(0x00000008), p.r[2] as u16);
                cur_pc = 0x8013D7D4;
            }
            0x8013D798 => {
                cyc += 8;
                p.r[2] = 0x800D0000;
                p.r[2] = (p.ram[0x3423C] as i16 as i32) as u32;
                p.r[3] = 0x800D0000;
                p.r[3] = ((p.ram[0x3423C] >> 16) as i8 as i32) as u32;
                p.w16(p.r[21].wrapping_add(0x00000020), p.r[2] as u16);
                p.w8(p.r[21].wrapping_add(0x00000022), p.r[3] as u8);
                cur_pc = 0x8013D7D4;
            }
            0x8013D7B8 => {
                cyc += 3;
                p.r[6] = p.r8(p.r[16].wrapping_add(0x00000020)) as u32;
                p.r[31] = 0x8013D7C4;
                p.r[5] = p.r[16].wrapping_add(0x00000021);
                p.cycles = cyc; p.pc = 0x8013D960; return;
            }
            0x8013D7C4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000020)) as u32;
                                p.r[2] = p.r[19].wrapping_add(p.r[2]);
                p.w8(p.r[2], 0u32 as u8);
                cur_pc = 0x8013D7D4;
            }
            0x8013D7D4 => {
                cyc += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAE9];
                                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[20] = p.r[20].wrapping_add(0x00000018);
                cur_pc = if b_taken { 0x8013D840 } else { 0x8013D7EC };
            }
            0x8013D7EC => {
                cyc += 21;
                p.r[1] = 0x80190000;
                p.r[1] = 0x8019150C;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[5] = p.r8(p.r[1]) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = 0x8019150D;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[6] = p.r8(p.r[1]) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = 0x8019150E;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[7] = p.r8(p.r[1]) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = 0x80191510;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r32(p.r[1]);
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D08F4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[19]);
                p.r[31] = 0x8013D840;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x8013D840 => {
                cyc += 7;
                p.r[19] = p.r[19].wrapping_add(0x00000018);
                p.r[2] = p.r8(p.r[16]) as u32;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = if (p.r[18] as i32) < 64 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000018);
                cur_pc = if b_taken { 0x8013D870 } else { 0x8013D85C };
            }
            0x8013D85C => {
                cyc += 5;
                p.r[2] = 0x80190000;
                p.r[2] = 0x8019390C;
                p.r[2] = if p.r[16] < p.r[2] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8013D724 } else { 0x8013D870 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013D870 => {
                cyc += 5;
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DBB5, p.r[22]);
                p.r[2] = if (p.r[18] as i32) < 64 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[18] << 1;
                cur_pc = if b_taken { 0x8013D89C } else { 0x8013D884 };
            }
            0x8013D884 => {
                cyc += 6;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x80190000;
                p.r[1] = 0x80191514;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1], 0u32 as u8);
                cur_pc = 0x8013D89C;
            }
            0x8013D89C => {
                cyc += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAE9];
                                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8013D8C8 } else { 0x8013D8B4 };
            }
            0x8013D8B4 => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0910;
                p.r[31] = 0x8013D8C4;
                p.r[5] = p.r[18];
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x8013D8C4 => {
                cyc += 1;
                p.r[2] = 0x00000001;
                cur_pc = 0x8013D8C8;
            }
            0x8013D8C8 => {
                cyc += 11;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013D8F4 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[4];
                p.r[4] = p.r[5];
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x8013D918;
                p.r[16] = p.r[6];
                p.cycles = cyc; p.pc = 0x8013AC30; return;
            }
            0x8013D918 => {
                cyc += 4;
                p.r[4] = 0x00000002;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8013D928;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013A72C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013d928(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013D928 => {
                cyc += 4;
                p.r[4] = p.r[17];
                p.r[5] = p.r[16];
                p.r[31] = 0x8013D938;
                p.r[6] = 0x00000080;
                p.cycles = cyc; p.pc = 0x8013ABB0; return;
            }
            0x8013D938 => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[31] = 0x8013D944;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013AB90; return;
            }
            0x8013D944 => {
                cyc += 7;
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013D960 => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                let b_taken = p.r[6] == 0u32;
                p.r[3] = p.r[6].wrapping_add(0xFFFFFFFF);
                cur_pc = if b_taken { 0x8013D988 } else { 0x8013D96C };
            }
            0x8013D96C => {
                cyc += 1;
                p.r[6] = 0xFFFFFFFF;
                cur_pc = 0x8013D970;
            }
            0x8013D970 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[5]) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[4], p.r[2] as u8);
                let b_taken = p.r[3] != p.r[6];
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8013D970 } else { 0x8013D988 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013D988 => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013D994 => {
                cyc += 3;
                p.r[10] = 0x000000A0;
                let j_tgt = p.r[10];
                p.r[9] = 0x00000017;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013D9A4 => {
                cyc += 3;
                p.r[10] = 0x000000A0;
                let j_tgt = p.r[10];
                p.r[9] = 0x00000018;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013D9B4 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4];
                p.r[4] = 0x0000000E;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[31] = 0x8013D9D8;
                p.w8(p.r[29].wrapping_add(0x00000010), p.r[16] as u8);
                p.cycles = cyc; p.pc = 0x8013A72C; return;
            }
            0x8013D9D8 => {
                cyc += 3;
                p.r[2] = p.r[16] & 0x100;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16] & 0x20;
                cur_pc = if b_taken { 0x8013DA24 } else { 0x8013D9E4 };
            }
            0x8013D9E4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8013D9FC } else { 0x8013D9EC };
            }
            0x8013D9EC => {
                cyc += 4;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6AC18, 0u32);
                cur_pc = 0x8013DA04;
            }
            0x8013D9FC => {
                cyc += 2;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6AC18, p.r[2]);
                cur_pc = 0x8013DA04;
            }
            0x8013DA04 => {
                cyc += 4;
                p.r[4] = 0x80140000;
                p.r[4] = 0x8013DAA8;
                p.r[31] = 0x8013DA14;
                p.cycles = cyc; p.pc = 0x8013AB4C; return;
            }
            0x8013DA14 => {
                cyc += 4;
                p.r[4] = 0x80140000;
                p.r[4] = 0x8013DD78;
                p.r[31] = 0x8013DA24;
                p.cycles = cyc; p.pc = 0x8013A6FC; return;
            }
            0x8013DA24 => {
                cyc += 4;
                p.r[4] = 0x0000001B;
                p.r[5] = 0x00000000;
                p.r[31] = 0x8013DA34;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013A72C; return;
            }
            0x8013DA34 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013DA48 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[5] = 0x80200000;
                p.r[5] = p.ram[0x7EB4D];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[1] = 0x80200000;
                p.w32_ram(0x7E2AD, 0u32);
                p.r[1] = 0x80200000;
                p.w32_ram(0x7E2AB, 0u32);
                p.r[1] = 0x80200000;
                p.w32_ram(0x7E2AA, 0u32);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CB43, 0u32);
                p.r[31] = 0x8013DA80;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013DC54; return;
            }
            0x8013DA80 => {
                cyc += 10;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6AE22, 0u32);
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6AC16, 0, 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.w32_ram(0x696C1, 0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013DAA8 => {
                cyc += 18;
                p.r[2] = 0x80200000;
                p.r[2] = p.ram[0x7E2AB];
                p.r[3] = 0x80200000;
                p.r[3] = p.ram[0x7EB19];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r[2] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = 0x00000002;
                p.w16(p.r[2], p.r[3] as u16);
                p.r[2] = 0x80200000;
                p.r[2] = p.ram[0x7E2AA];
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6AE10];
                p.r[1] = 0x80200000;
                p.w32_ram(0x7E2AB, p.r[2]);
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x8013DAF8 } else { 0x8013DAF0 };
            }
            0x8013DAF0 => {
                cyc += 2;
                let j_tgt = p.r[3];
                p.r[31] = 0x8013DAF8;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013DAF8 => {
                cyc += 6;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CB43, 0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013DB10 => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[7];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[31] = 0x8013DB38;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8013DD58; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013db38(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013DB38 => {
                cyc += 24;
                p.r[16] = p.r[16] & 0x1;
                p.r[1] = 0x80200000;
                p.w32_ram(0x7EB15, 0u32);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6AE10, p.r[17]);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6AC17, p.r[16]);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CAC9, 0u32);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6AE4D, 0u32);
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6AC16, 0, 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.w32_ram(0x696C1, 0u32);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6AE11, p.r[18]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013DB98 => {
                cyc += 23;
                p.r[5] = 0x82080000;
                p.r[5] = 0x82082083;
                p.r[2] = 0x80200000;
                p.r[2] = p.ram[0x7EB4D];
                p.r[6] = 0x80200000;
                p.r[6] = p.ram[0x7EB19];
                p.r[2] = p.r[2] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[3] = ((p.r[4] as i32) >> 2) as u32;
                p.op_mult(p.r[3], p.r[5]);
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[2] = p.hi;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 8) as u32;
                p.r[5] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[5] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[4] = 0x00000004;
                p.r[3] = (p.r16(p.r[2]) as i16 as i32) as u32;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000006)) as u32;
                let b_taken = p.r[3] == p.r[4];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                cur_pc = if b_taken { 0x8013DBFC } else { 0x8013DBF4 };
            }
            0x8013DBF4 => {
                cyc += 2;
                p.r[2] = 0x00000001;
                cur_pc = 0x8013DC48;
            }
            0x8013DBFC => {
                cyc += 4;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[4] = 0x00000000;
                cur_pc = if b_taken { 0x8013DC38 } else { 0x8013DC0C };
            }
            0x8013DC0C => {
                cyc += 2;
                p.r[6] = p.r[2];
                p.r[2] = p.r[4].wrapping_add(p.r[5]);
                cur_pc = 0x8013DC14;
            }
            0x8013DC14 => {
                cyc += 9;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[3] = 0x80200000;
                p.r[3] = p.ram[0x7EB19];
                p.r[2] = p.r[2] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[2], 0u32 as u16);
                p.r[2] = if (p.r[4] as i32) < (p.r[6] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[4].wrapping_add(p.r[5]);
                cur_pc = if b_taken { 0x8013DC14 } else { 0x8013DC38 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013DC38 => {
                cyc += 4;
                p.r[2] = p.r[4].wrapping_add(p.r[5]);
                p.r[1] = 0x80200000;
                p.w32_ram(0x7E2AD, p.r[2]);
                p.r[2] = 0x00000000;
                cur_pc = 0x8013DC48;
            }
            0x8013DC48 => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013DC54 => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                let b_taken = p.r[5] == 0u32;
                p.r[6] = 0x00000000;
                cur_pc = if b_taken { 0x8013DC88 } else { 0x8013DC60 };
            }
            0x8013DC60 => {
                cyc += 10;
                p.r[2] = p.r[6].wrapping_add(p.r[4]);
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[3] = 0x80200000;
                p.r[3] = p.ram[0x7EB19];
                p.r[2] = p.r[2] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2], 0u32);
                p.r[2] = if p.r[6] < p.r[5] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8013DC60 } else { 0x8013DC88 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013DC88 => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013DC94 => {
                cyc += 12;
                p.r[7] = p.r[4];
                p.r[2] = 0x80200000;
                p.r[2] = p.ram[0x7E2AD];
                p.r[3] = 0x80200000;
                p.r[3] = p.ram[0x7EB19];
                p.r[2] = p.r[2] << 5;
                p.r[6] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r16(p.r[6]) as u32;
                p.r[3] = 0x00000001;
                p.r[2] = p.r[2] & 0xFFFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[8] = p.r[5];
                cur_pc = if b_taken { 0x8013DCF8 } else { 0x8013DCC4 };
            }
            0x8013DCC4 => {
                cyc += 6;
                p.r[2] = 0x80200000;
                p.r[2] = p.ram[0x7EB16];
                p.r[1] = 0x80200000;
                p.w32_ram(0x7E2AD, 0u32);
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8013DCE0 } else { 0x8013DCDC };
            }
            0x8013DCDC => {
                cyc += 1;
                p.w16(p.r[6], 0u32 as u16);
                cur_pc = 0x8013DCE0;
            }
            0x8013DCE0 => {
                cyc += 6;
                p.r[2] = 0x80200000;
                p.r[2] = p.ram[0x7E2AD];
                p.r[3] = 0x80200000;
                p.r[3] = p.ram[0x7EB19];
                p.r[2] = p.r[2] << 5;
                p.r[6] = p.r[2].wrapping_add(p.r[3]);
                cur_pc = 0x8013DCF8;
            }
            0x8013DCF8 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[6]) as u32;
                p.r[3] = 0x00000002;
                p.r[2] = p.r[2] & 0xFFFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8013DD50 } else { 0x8013DD0C };
            }
            0x8013DD0C => {
                cyc += 17;
                p.r[2] = 0x00000004;
                p.w16(p.r[6], p.r[2] as u16);
                p.r[2] = 0x00000000;
                p.r[4] = 0x80200000;
                p.r[4] = p.ram[0x7EB4D];
                p.r[3] = 0x80200000;
                p.r[3] = p.ram[0x7EB19];
                p.r[5] = 0x80200000;
                p.r[5] = p.ram[0x7E2AD];
                p.r[4] = p.r[4] << 5;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[3] = p.r[5] << 6;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                p.r[3] = p.r[3] << 5;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[7], p.r[4]);
                p.w32(p.r[8], p.r[6]);
                cur_pc = 0x8013DD50;
            }
            0x8013DD50 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013DD58 => {
                cyc += 8;
                p.r[1] = 0x80200000;
                p.w32_ram(0x7EB17, p.r[4]);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6AE4E, p.r[5]);
                p.r[1] = 0x80200000;
                p.w32_ram(0x7EB16, p.r[6]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013DD78 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CB43];
                p.r[4] = 0x00000001;
                let b_taken = p.r[2] == p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                if b_taken { p.cycles = cyc; p.pc = 0x8013E6E0; return; }
                cur_pc = 0x8013DD90;
            }
            0x8013DD90 => {
                cyc += 5;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6AC17];
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8013DE04; return; }
                cur_pc = 0x8013DDA4;
            }
            0x8013DDA4 => {
                cyc += 8;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DBDB];
                                p.r[2] = p.r32(p.r[2]);
                p.r[3] = 0x01000000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8013DE04; return; }
                cur_pc = 0x8013DDC4;
            }
            0x8013DDC4 => {
                cyc += 6;
                p.r[2] = 0x80200000;
                p.r[2] = p.ram[0x7EB15];
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6AE22, p.r[4]);
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8013DDF4; return; }
                cur_pc = 0x8013DDDC;
            }
            0x8013DDDC => {
                cyc += 6;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CB72];
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CB72, p.r[2]);
                p.cycles = cyc; p.pc = 0x8013DDF4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013ddf4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013DDF4 => {
                cyc += 4;
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DBE5, p.r[4]);
                p.cycles = cyc; p.pc = 0x8013E6E0; return;
            }
            0x8013DE04 => {
                cyc += 2;
                p.r[31] = 0x8013DE0C;
                p.r[5] = p.r[29].wrapping_add(0x00000030);
                p.cycles = cyc; p.pc = 0x8013A6C4; return;
            }
            0x8013DE0C => {
                cyc += 3;
                p.r[3] = 0x00000005;
                let b_taken = p.r[2] == p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x8013E6E0; return; }
                cur_pc = 0x8013DE18;
            }
            0x8013DE18 => {
                cyc += 9;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000030)) as u32;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000031)) as u32;
                p.w16(p.r[29].wrapping_add(0x00000022), p.r[2] as u16);
                p.w16(p.r[29].wrapping_add(0x00000024), p.r[3] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000022)) as u32;
                                p.r[2] = p.r[2] & 0x4;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000003;
                cur_pc = if b_taken { 0x8013DE4C } else { 0x8013DE3C };
            }
            0x8013DE3C => {
                cyc += 4;
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DBE5, p.r[2]);
                p.cycles = cyc; p.pc = 0x8013E6E0; return;
            }
            0x8013DE4C => {
                cyc += 12;
                p.r[2] = 0x80200000;
                p.r[2] = p.ram[0x7E2AA];
                p.r[3] = 0x80200000;
                p.r[3] = p.ram[0x7EB19];
                p.r[2] = p.r[2] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[1] = 0x80190000;
                p.w32_ram(0x64E43, p.r[2]);
                p.r[2] = p.r16(p.r[2]) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8013DEBC } else { 0x8013DE7C };
            }
            0x8013DE7C => {
                cyc += 5;
                p.r[2] = 0x80200000;
                p.r[2] = p.ram[0x7EB15];
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000004;
                cur_pc = if b_taken { 0x8013DEAC } else { 0x8013DE90 };
            }
            0x8013DE90 => {
                cyc += 7;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CB72];
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CB72, p.r[2]);
                p.r[2] = 0x00000004;
                cur_pc = 0x8013DEAC;
            }
            0x8013DEAC => {
                cyc += 4;
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DBE5, p.r[2]);
                p.cycles = cyc; p.pc = 0x8013E6E0; return;
            }
            0x8013DEBC => {
                cyc += 29;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DBD3];
                                p.w8(p.r[2], 0u32 as u8);
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DBD6];
                                p.w8(p.r[2], 0u32 as u8);
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DBD3];
                p.r[4] = 0x00020000;
                p.w8(p.r[2], 0u32 as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DBD6];
                p.r[2] = 0x00000080;
                p.w8(p.r[3], p.r[2] as u8);
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DBD7];
                p.r[4] = 0x00020943;
                p.w32(p.r[2], p.r[4]);
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DBD8];
                p.r[2] = 0x00001323;
                p.w32(p.r[3], p.r[2]);
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6AC18];
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8013DF84 } else { 0x8013DF30 };
            }
            0x8013DF30 => {
                cyc += 2;
                p.r[3] = p.r[29].wrapping_add(0x00000028);
                p.r[4] = p.r[29].wrapping_add(0x0000002C);
                cur_pc = 0x8013DF38;
            }
            0x8013DF38 => {
                cyc += 10;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DBD5];
                                p.r[2] = p.r8(p.r[2]) as u32;
                                p.w8(p.r[3], p.r[2] as u8);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if p.r[3] < p.r[4] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8013DF38 } else { 0x8013DF60 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013DF60 => {
                cyc += 3;
                p.r[3] = 0x00000000;
                p.r[4] = 0x80170000;
                p.r[4] = p.ram[0x5DBD5];
                cur_pc = 0x8013DF6C;
            }
            0x8013DF6C => {
                cyc += 6;
                                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if p.r[3] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8013DF6C } else { 0x8013DF84 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013DF84 => {
                cyc += 5;
                p.r[2] = 0x80200000;
                p.r[2] = p.ram[0x7EB15];
                                let b_taken = p.r[2] == 0u32;
                p.r[8] = 0x11000000;
                cur_pc = if b_taken { 0x8013DFC4 } else { 0x8013DF98 };
            }
            0x8013DF98 => {
                cyc += 9;
                p.r[6] = 0x00000008;
                p.r[7] = 0x00000000;
                p.r[5] = 0x801B0000;
                p.r[5] = p.ram[0x6CB72];
                p.r[4] = 0x80190000;
                p.r[4] = p.ram[0x64E43];
                p.r[5] = p.r[5] << 11;
                p.r[31] = 0x8013DFBC;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.cycles = cyc; p.pc = 0x8013E6F0; return;
            }
            0x8013DFBC => {
                cyc += 2;
                cur_pc = 0x8013DFE8;
            }
            0x8013DFC4 => {
                cyc += 9;
                p.r[4] = 0x00000003;
                p.r[6] = 0x00000000;
                p.r[5] = 0x80190000;
                p.r[5] = p.ram[0x64E43];
                p.r[7] = 0x00000008;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.r[31] = 0x8013DFE8;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.cycles = cyc; p.pc = 0x8013E724; return;
            }
            0x8013DFE8 => {
                cyc += 8;
                p.r[4] = 0x80170000;
                p.r[4] = p.ram[0x5DBDF];
                                p.r[2] = p.r32(p.r[4]);
                p.r[3] = 0x01000000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[4];
                p.cycles = cyc; p.pc = if b_taken { 0x8013E020 } else { 0x8013E008 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

