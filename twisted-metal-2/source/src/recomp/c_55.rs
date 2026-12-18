// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8013B054 {
        if v_pc >= 0x8013A008 && v_pc <= 0x8013A244 { f_8013a008(p); return; }
        if v_pc >= 0x8013A250 && v_pc <= 0x8013A4A8 { f_8013a250(p); return; }
        if v_pc >= 0x8013A4B0 && v_pc <= 0x8013A634 { f_8013a4b0(p); return; }
        if v_pc >= 0x8013A644 && v_pc <= 0x8013A7E8 { f_8013a644(p); return; }
        if v_pc >= 0x8013A7F8 && v_pc <= 0x8013A96C { f_8013a7f8(p); return; }
        if v_pc >= 0x8013A974 && v_pc <= 0x8013AAD8 { f_8013a974(p); return; }
        if v_pc >= 0x8013AB04 && v_pc <= 0x8013AE04 { f_8013ab04(p); return; }
        if v_pc >= 0x8013AE14 && v_pc <= 0x8013B03C { f_8013ae14(p); return; }
    } else {
        if v_pc >= 0x8013B054 && v_pc <= 0x8013B1E0 { f_8013b054(p); return; }
        if v_pc >= 0x8013B1E4 && v_pc <= 0x8013B414 { f_8013b1e4(p); return; }
        if v_pc >= 0x8013B41C && v_pc <= 0x8013B548 { f_8013b41c(p); return; }
        if v_pc >= 0x8013B550 && v_pc <= 0x8013B748 { f_8013b550(p); return; }
        if v_pc >= 0x8013B75C && v_pc <= 0x8013B93C { f_8013b75c(p); return; }
        if v_pc >= 0x8013B940 && v_pc <= 0x8013BB64 { f_8013b940(p); return; }
        if v_pc >= 0x8013BB70 && v_pc <= 0x8013BD98 { f_8013bb70(p); return; }
        if v_pc >= 0x8013BDA8 && v_pc <= 0x8013BF74 { f_8013bda8(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_8013a008(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013A008 => {
                cyc += 5;
                p.r[3] = p.r[2];
                p.r[5] = p.r[16];
                p.r[16] = p.r[16].wrapping_add(0x00000002);
                let b_taken = (p.r[3] as i32) < 0;
                p.r[4] = p.r[17] << 10;
                cur_pc = if b_taken { 0x8013A024 } else { 0x8013A01C };
            }
            0x8013A01C => {
                cyc += 2;
                p.r[2] = p.r[4] | p.r[3];
                cur_pc = 0x8013A02C;
            }
            0x8013A024 => {
                cyc += 1;
                p.r[2] = p.r[3].wrapping_add(0x00000400);
                cur_pc = 0x8013A028;
            }
            0x8013A028 => {
                cyc += 1;
                p.r[2] = p.r[4] | p.r[2];
                cur_pc = 0x8013A02C;
            }
            0x8013A02C => {
                cyc += 1;
                p.w16(p.r[5], p.r[2] as u16);
                cur_pc = 0x8013A030;
            }
            0x8013A030 => {
                cyc += 11;
                p.r[5] = 0x801B0000;
                p.r[5] = p.ram[0x6CAC6];
                p.r[3] = 0x80160000;
                p.r[3] = 0x80165B08;
                p.r[2] = p.r[5] >> 19;
                p.r[2] = p.r[2] << 3;
                p.r[6] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r16(p.r[6].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] >> 15;
                cur_pc = if b_taken { 0x8013A0C4 } else { 0x8013A05C };
            }
            0x8013A05C => {
                cyc += 13;
                p.r[2] = p.r16(p.r[6]) as u32;
                p.r[4] = p.r16(p.r[6]) as u32;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6CB46];
                p.r[5] = p.r[5] << (p.r[2] & 31);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[2] = p.r[4] & 0x10;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CAC6, p.r[5]);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CB46, p.r[4]);
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8013A1AC } else { 0x8013A090 };
            }
            0x8013A090 => {
                cyc += 13;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6AE03];
                                p.r[2] = p.r[3].wrapping_add(0x00000002);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6AE03, p.r[2]);
                p.r[2] = p.r16(p.r[3]) as u32;
                p.r[3] = p.r[4] & 0xF;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CB46, p.r[3]);
                p.r[2] = p.r[2] << (p.r[3] & 31);
                p.r[2] = p.r[2] | p.r[5];
                cur_pc = 0x8013A1A4;
            }
            0x8013A0C4 => {
                cyc += 15;
                p.r[2] = p.r[2] << 3;
                p.r[3] = 0x80170000;
                p.r[3] = 0x80175B08;
                p.r[6] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CB46];
                p.r[5] = p.r[5] << 8;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CAC6, p.r[5]);
                p.r[4] = p.r[2].wrapping_add(0x00000008);
                p.r[2] = p.r[4] & 0x10;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CB46, p.r[4]);
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8013A138 } else { 0x8013A100 };
            }
            0x8013A100 => {
                cyc += 14;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6AE03];
                                p.r[2] = p.r[3].wrapping_add(0x00000002);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6AE03, p.r[2]);
                p.r[2] = p.r16(p.r[3]) as u32;
                p.r[3] = p.r[4] & 0xF;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CB46, p.r[3]);
                p.r[2] = p.r[2] << (p.r[3] & 31);
                p.r[2] = p.r[2] | p.r[5];
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CAC6, p.r[2]);
                cur_pc = 0x8013A138;
            }
            0x8013A138 => {
                cyc += 15;
                p.r[4] = p.r16(p.r[6]) as u32;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CAC6];
                p.r[5] = p.r16(p.r[6]) as u32;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6CB46];
                p.r[4] = p.r[2] << (p.r[4] & 31);
                p.r[5] = p.r[5].wrapping_add(p.r[3]);
                p.r[2] = p.r[5] & 0x10;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CAC6, p.r[4]);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CB46, p.r[5]);
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8013A1AC } else { 0x8013A174 };
            }
            0x8013A174 => {
                cyc += 12;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6AE03];
                                p.r[2] = p.r[3].wrapping_add(0x00000002);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6AE03, p.r[2]);
                p.r[2] = p.r16(p.r[3]) as u32;
                p.r[3] = p.r[5] & 0xF;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CB46, p.r[3]);
                p.r[2] = p.r[2] << (p.r[3] & 31);
                p.r[2] = p.r[2] | p.r[4];
                cur_pc = 0x8013A1A4;
            }
            0x8013A1A4 => {
                cyc += 2;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CAC6, p.r[2]);
                cur_pc = 0x8013A1AC;
            }
            0x8013A1AC => {
                cyc += 7;
                p.r[2] = p.r16(p.r[6].wrapping_add(0x00000002)) as u32;
                                p.r[3] = p.r[2] & 0xFFFF;
                p.w16(p.r[16], p.r[2] as u16);
                p.r[2] = 0x00007C1F;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x0000FE00;
                if b_taken { p.cycles = cyc; p.pc = 0x8013A298; return; }
                cur_pc = 0x8013A1C8;
            }
            0x8013A1C8 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x8013A210 } else { 0x8013A1D0 };
            }
            0x8013A1D0 => {
                cyc += 7;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CAC6];
                                p.r[3] = p.r[2] >> 22;
                p.r[2] = 0x000003FF;
                let b_taken = p.r[3] == p.r[2];
                p.r[16] = p.r[16].wrapping_add(0x00000002);
                if b_taken { p.cycles = cyc; p.pc = 0x8013A2F8; return; }
                cur_pc = 0x8013A1EC;
            }
            0x8013A1EC => {
                cyc += 2;
                p.r[31] = 0x8013A1F4;
                p.cycles = cyc; p.pc = 0x8013A32C; return;
            }
            0x8013A1F4 => {
                cyc += 5;
                p.r[3] = p.r[2];
                p.r[5] = p.r[16];
                p.r[16] = p.r[16].wrapping_add(0x00000002);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[4] = p.r[17] << 10;
                cur_pc = if b_taken { 0x8013A01C } else { 0x8013A208 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013A208 => {
                cyc += 2;
                p.r[2] = p.r[3].wrapping_add(0x00000400);
                cur_pc = 0x8013A028;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013A210 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[6].wrapping_add(0x00000004)) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000002);
                p.r[3] = p.r[2] & 0xFFFF;
                p.w16(p.r[16], p.r[2] as u16);
                p.r[2] = 0x00007C1F;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 31776 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x8013A298; return; }
                cur_pc = 0x8013A22C;
            }
            0x8013A22C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8013A244 } else { 0x8013A234 };
            }
            0x8013A234 => {
                cyc += 2;
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x8013A030 } else { 0x8013A23C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013A23C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8013A250; return;
            }
            0x8013A244 => {
                cyc += 3;
                p.r[2] = 0x0000FE00;
                let b_taken = p.r[3] == p.r[2];
                if !b_taken { p.cycles = cyc; p.pc = 0x8013A250; return; }
                cur_pc = 0x8013A1D0;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013a250(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013A250 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[6].wrapping_add(0x00000006)) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000002);
                p.r[3] = p.r[2] & 0xFFFF;
                p.w16(p.r[16], p.r[2] as u16);
                p.r[2] = 0x00007C1F;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 31776 { 1 } else { 0 };
                cur_pc = if b_taken { 0x8013A298 } else { 0x8013A26C };
            }
            0x8013A26C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8013A284 } else { 0x8013A274 };
            }
            0x8013A274 => {
                cyc += 2;
                let b_taken = p.r[3] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8013A030; return; }
                cur_pc = 0x8013A27C;
            }
            0x8013A27C => {
                cyc += 2;
                p.r[16] = p.r[16].wrapping_add(0x00000002);
                p.cycles = cyc; p.pc = 0x8013A030; return;
            }
            0x8013A284 => {
                cyc += 3;
                p.r[2] = 0x0000FE00;
                let b_taken = p.r[3] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x8013A1D0; return; }
                cur_pc = 0x8013A290;
            }
            0x8013A290 => {
                cyc += 2;
                p.r[16] = p.r[16].wrapping_add(0x00000002);
                p.cycles = cyc; p.pc = 0x8013A030; return;
            }
            0x8013A298 => {
                cyc += 24;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CAC6] >> 16;
                                p.w16(p.r[16], p.r[2] as u16);
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6CAC6];
                p.r[4] = 0x801B0000;
                p.r[4] = p.ram[0x6AE03];
                p.r[3] = p.r[3] << 16;
                p.r[2] = p.r[4].wrapping_add(0x00000002);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CAC6, p.r[3]);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6AE03, p.r[2]);
                p.r[2] = p.r16(p.r[4]) as u32;
                p.r[4] = 0x801B0000;
                p.r[4] = p.ram[0x6CB46];
                                p.r[2] = p.r[2] << (p.r[4] & 31);
                p.r[2] = p.r[2] | p.r[3];
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CAC6, p.r[2]);
                p.r[16] = p.r[16].wrapping_add(0x00000002);
                p.cycles = cyc; p.pc = 0x8013A030; return;
            }
            0x8013A2F8 => {
                cyc += 2;
                p.r[2] = 0x0000FE00;
                p.r[3] = 0x0000003F;
                cur_pc = 0x8013A300;
            }
            0x8013A300 => {
                cyc += 4;
                p.w16(p.r[16], p.r[2] as u16);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[16] = p.r[16].wrapping_add(0x00000002);
                cur_pc = if b_taken { 0x8013A300 } else { 0x8013A310 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013A310 => {
                cyc += 1;
                p.r[2] = 0x00000000;
                cur_pc = 0x8013A314;
            }
            0x8013A314 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013A32C => {
                cyc += 6;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6C72F];
                                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[6] = 0x00000000;
                cur_pc = if b_taken { 0x8013A35C } else { 0x8013A344 };
            }
            0x8013A344 => {
                cyc += 6;
                p.r[2] = 0x801B0000;
                p.r[2] = (p.ram[0x6CAC6] >> 24) & 0xFF;
                p.r[3] = 0x80160000;
                p.r[3] = 0x80165308;
                p.r[2] = p.r[2] << 3;
                cur_pc = 0x8013A370;
            }
            0x8013A35C => {
                cyc += 5;
                p.r[2] = 0x801B0000;
                p.r[2] = (p.ram[0x6CAC6] >> 24) & 0xFF;
                p.r[3] = 0x80160000;
                p.r[3] = 0x80164B08;
                p.r[2] = p.r[2] << 3;
                cur_pc = 0x8013A370;
            }
            0x8013A370 => {
                cyc += 16;
                p.r[7] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r16(p.r[7]) as u32;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CAC6];
                p.r[5] = p.r16(p.r[7]) as u32;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6CB46];
                p.r[4] = p.r[2] << (p.r[4] & 31);
                p.r[5] = p.r[5].wrapping_add(p.r[3]);
                p.r[2] = p.r[5] & 0x10;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CAC6, p.r[4]);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CB46, p.r[5]);
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8013A3E8 } else { 0x8013A3B0 };
            }
            0x8013A3B0 => {
                cyc += 14;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6AE03];
                                p.r[2] = p.r[3].wrapping_add(0x00000002);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6AE03, p.r[2]);
                p.r[2] = p.r16(p.r[3]) as u32;
                p.r[3] = p.r[5] & 0xF;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CB46, p.r[3]);
                p.r[2] = p.r[2] << (p.r[3] & 31);
                p.r[2] = p.r[2] | p.r[4];
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CAC6, p.r[2]);
                cur_pc = 0x8013A3E8;
            }
            0x8013A3E8 => {
                cyc += 4;
                p.r[4] = p.r16(p.r[7].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[4] == 0u32;
                p.r[2] = 0x00000020;
                cur_pc = if b_taken { 0x8013A48C } else { 0x8013A3F8 };
            }
            0x8013A3F8 => {
                cyc += 10;
                p.r[7] = 0x801B0000;
                p.r[7] = p.ram[0x6CAC6];
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[3] = p.r[4].wrapping_add(0xFFFFFFFF);
                p.r[6] = p.r[7] >> (p.r[2] & 31);
                p.r[2] = 0x00000001;
                p.r[5] = p.r[2] << (p.r[3] & 31);
                p.r[2] = if (p.r[6] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[6].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8013A428 } else { 0x8013A420 };
            }
            0x8013A420 => {
                cyc += 2;
                p.r[2] = p.r[5] << 1;
                p.r[6] = p.r[3].wrapping_sub(p.r[2]);
                cur_pc = 0x8013A428;
            }
            0x8013A428 => {
                cyc += 11;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CB46];
                p.r[5] = p.r[7] << (p.r[4] & 31);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CAC6, p.r[5]);
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r[4] & 0x10;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CB46, p.r[4]);
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8013A48C } else { 0x8013A454 };
            }
            0x8013A454 => {
                cyc += 14;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6AE03];
                                p.r[2] = p.r[3].wrapping_add(0x00000002);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6AE03, p.r[2]);
                p.r[2] = p.r16(p.r[3]) as u32;
                p.r[3] = p.r[4] & 0xF;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CB46, p.r[3]);
                p.r[2] = p.r[2] << (p.r[3] & 31);
                p.r[2] = p.r[2] | p.r[5];
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CAC6, p.r[2]);
                cur_pc = 0x8013A48C;
            }
            0x8013A48C => {
                cyc += 5;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6C72F];
                                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x8013A4B0; return; }
                cur_pc = 0x8013A4A0;
            }
            0x8013A4A0 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x8013A4D4; return; }
                cur_pc = 0x8013A4A8;
            }
            0x8013A4A8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8013A4F4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013a4b0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013A4B0 => {
                cyc += 9;
                p.r[2] = 0x801A0000;
                p.r[2] = p.ram[0x696B8];
                                p.r[2] = p.r[6].wrapping_add(p.r[2]);
                p.r[6] = p.r[2];
                p.r[1] = 0x801A0000;
                p.w32_ram(0x696B8, p.r[6]);
                cur_pc = 0x8013A510;
            }
            0x8013A4D4 => {
                cyc += 8;
                p.r[2] = 0x80200000;
                p.r[2] = p.ram[0x7EB3C];
                                p.r[2] = p.r[6].wrapping_add(p.r[2]);
                p.r[1] = 0x80200000;
                p.w32_ram(0x7EB3C, p.r[2]);
                p.r[6] = p.r[2];
                cur_pc = 0x8013A510;
            }
            0x8013A4F4 => {
                cyc += 7;
                p.r[2] = 0x801F0000;
                p.r[2] = p.ram[0x7D6A3];
                                p.r[2] = p.r[6].wrapping_add(p.r[2]);
                p.r[6] = p.r[2];
                p.r[1] = 0x801F0000;
                p.w32_ram(0x7D6A3, p.r[2]);
                cur_pc = 0x8013A510;
            }
            0x8013A510 => {
                cyc += 8;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6C72F];
                p.r[3] = 0x00000006;
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6C72F, p.r[2]);
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x8013A538 } else { 0x8013A530 };
            }
            0x8013A530 => {
                cyc += 2;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6C72F, 0u32);
                cur_pc = 0x8013A538;
            }
            0x8013A538 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[6] << 2;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013A540 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[1] = 0x80200000;
                p.w32_ram(0x7EB19, p.r[4]);
                p.r[1] = 0x80200000;
                p.w32_ram(0x7EB4D, p.r[5]);
                p.r[31] = 0x8013A560;
                p.cycles = cyc; p.pc = 0x8013DA48; return;
            }
            0x8013A560 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013A570 => {
                cyc += 4;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAEA] & 0xFF;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013A580 => {
                cyc += 4;
                p.r[2] = 0x80170000;
                p.r[2] = (p.ram[0x5DAEE] >> 8) & 0xFF;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013A590 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.r[2] = 0x00000002;
                let b_taken = p.r[16] != p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                cur_pc = if b_taken { 0x8013A5B8 } else { 0x8013A5A8 };
            }
            0x8013A5A8 => {
                cyc += 2;
                p.r[31] = 0x8013A5B0;
                p.cycles = cyc; p.pc = 0x8013C028; return;
            }
            0x8013A5B0 => {
                cyc += 2;
                p.r[2] = 0x00000001;
                cur_pc = 0x8013A5E8;
            }
            0x8013A5B8 => {
                cyc += 2;
                p.r[31] = 0x8013A5C0;
                p.cycles = cyc; p.pc = 0x8013C098; return;
            }
            0x8013A5C0 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x8013A5E8 } else { 0x8013A5C8 };
            }
            0x8013A5C8 => {
                cyc += 3;
                p.r[2] = 0x00000001;
                let b_taken = p.r[16] != p.r[2];
                cur_pc = if b_taken { 0x8013A5E8 } else { 0x8013A5D4 };
            }
            0x8013A5D4 => {
                cyc += 2;
                p.r[31] = 0x8013A5DC;
                p.cycles = cyc; p.pc = 0x8013BF34; return;
            }
            0x8013A5DC => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x8013A5E8 } else { 0x8013A5E4 };
            }
            0x8013A5E4 => {
                cyc += 1;
                p.r[2] = 0x00000001;
                cur_pc = 0x8013A5E8;
            }
            0x8013A5E8 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013A5FC => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8013A60C;
                p.cycles = cyc; p.pc = 0x8013BE4C; return;
            }
            0x8013A60C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013A61C => {
                cyc += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAE9];
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DAE9, p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013A634 => {
                cyc += 4;
                p.r[4] = p.r[4] & 0xFF;
                p.r[2] = if p.r[4] < 0x0000001C { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 2;
                p.cycles = cyc; p.pc = if b_taken { 0x8013A65C } else { 0x8013A644 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013a644(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013A644 => {
                cyc += 6;
                p.r[1] = 0x80170000;
                p.r[1] = 0x80176BBC;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1]);
                cur_pc = 0x8013A664;
            }
            0x8013A65C => {
                cyc += 2;
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800D0498;
                cur_pc = 0x8013A664;
            }
            0x8013A664 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013A66C => {
                cyc += 4;
                p.r[4] = p.r[4] & 0xFF;
                p.r[2] = if p.r[4] < 0x00000007 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 2;
                cur_pc = if b_taken { 0x8013A694 } else { 0x8013A67C };
            }
            0x8013A67C => {
                cyc += 6;
                p.r[1] = 0x80170000;
                p.r[1] = 0x80176C3C;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1]);
                cur_pc = 0x8013A69C;
            }
            0x8013A694 => {
                cyc += 2;
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800D0498;
                cur_pc = 0x8013A69C;
            }
            0x8013A69C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013A6A4 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8013A6B4;
                p.cycles = cyc; p.pc = 0x8013B2F8; return;
            }
            0x8013A6B4 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013A6C4 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8013A6D4;
                p.cycles = cyc; p.pc = 0x8013B57C; return;
            }
            0x8013A6D4 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013A6E4 => {
                cyc += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAE6];
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DAE6, p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013A6FC => {
                cyc += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAE7];
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DAE7, p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013A714 => {
                cyc += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAE8];
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DAE8, p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013A72C => {
                cyc += 23;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x00000003;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[20] & 0xFF;
                p.r[3] = 0x80170000;
                p.r[3] = 0x80176B18;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = 0x80170000;
                p.r[21] = p.ram[0x5DAE6];
                p.r[2] = p.r[18] << 2;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.r[22] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[23]);
                p.r[23] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.r[2] = 0x00000010;
                cur_pc = 0x8013A788;
            }
            0x8013A788 => {
                cyc += 2;
                let b_taken = p.r[18] != p.r[2];
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8013A7B8 } else { 0x8013A790 };
            }
            0x8013A790 => {
                cyc += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAEA] & 0xFF;
                                p.r[2] = p.r[2] & 0x20;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8013A7B8 } else { 0x8013A7A8 };
            }
            0x8013A7A8 => {
                cyc += 2;
                p.r[31] = 0x8013A7B0;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.cycles = cyc; p.pc = 0x8013BD3C; return;
            }
            0x8013A7B0 => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x8013A82C; return;
            }
            0x8013A7B8 => {
                cyc += 2;
                let b_taken = p.r[18] == p.r[2];
                p.r[4] = p.r[20] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8013A80C; return; }
                cur_pc = 0x8013A7C0;
            }
            0x8013A7C0 => {
                cyc += 4;
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DAE6, 0u32);
                p.r[31] = 0x8013A7D0;
                p.cycles = cyc; p.pc = 0x8013BD3C; return;
            }
            0x8013A7D0 => {
                cyc += 2;
                let b_taken = p.r[17] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8013A800; return; }
                cur_pc = 0x8013A7D8;
            }
            0x8013A7D8 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[22]);
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000002;
                if b_taken { p.cycles = cyc; p.pc = 0x8013A800; return; }
                cur_pc = 0x8013A7E8;
            }
            0x8013A7E8 => {
                cyc += 4;
                p.r[5] = p.r[17];
                p.r[6] = p.r[19];
                p.r[31] = 0x8013A7F8;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013B84C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013a7f8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013A7F8 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8013A824 } else { 0x8013A800 };
            }
            0x8013A800 => {
                cyc += 3;
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DAE6, p.r[21]);
                p.r[4] = p.r[20] & 0xFF;
                cur_pc = 0x8013A80C;
            }
            0x8013A80C => {
                cyc += 4;
                p.r[5] = p.r[17];
                p.r[6] = p.r[19];
                p.r[31] = 0x8013A81C;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013B84C; return;
            }
            0x8013A81C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[23].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8013A844 } else { 0x8013A824 };
            }
            0x8013A824 => {
                cyc += 2;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x8013A82C;
            }
            0x8013A82C => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0x00000010;
                if b_taken { p.cycles = cyc; p.pc = 0x8013A788; return; }
                cur_pc = 0x8013A834;
            }
            0x8013A834 => {
                cyc += 4;
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DAE6, p.r[21]);
                p.r[23] = 0xFFFFFFFF;
                p.r[2] = 0x00000000;
                cur_pc = 0x8013A844;
            }
            0x8013A844 => {
                cyc += 12;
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013A874 => {
                cyc += 21;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x00000003;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[19] & 0xFF;
                p.r[3] = 0x80170000;
                p.r[3] = 0x80176B18;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = 0x80170000;
                p.r[20] = p.ram[0x5DAE6];
                p.r[2] = p.r[18] << 2;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.r[22] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.r[2] = 0x00000010;
                cur_pc = 0x8013A8C8;
            }
            0x8013A8C8 => {
                cyc += 2;
                let b_taken = p.r[18] != p.r[2];
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8013A8F8 } else { 0x8013A8D0 };
            }
            0x8013A8D0 => {
                cyc += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAEA] & 0xFF;
                                p.r[2] = p.r[2] & 0x20;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8013A8F8 } else { 0x8013A8E8 };
            }
            0x8013A8E8 => {
                cyc += 2;
                p.r[31] = 0x8013A8F0;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.cycles = cyc; p.pc = 0x8013BD3C; return;
            }
            0x8013A8F0 => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x8013A96C;
            }
            0x8013A8F8 => {
                cyc += 2;
                let b_taken = p.r[18] == p.r[2];
                p.r[4] = p.r[19] & 0xFF;
                cur_pc = if b_taken { 0x8013A94C } else { 0x8013A900 };
            }
            0x8013A900 => {
                cyc += 4;
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DAE6, 0u32);
                p.r[31] = 0x8013A910;
                p.cycles = cyc; p.pc = 0x8013BD3C; return;
            }
            0x8013A910 => {
                cyc += 2;
                let b_taken = p.r[17] == 0u32;
                cur_pc = if b_taken { 0x8013A940 } else { 0x8013A918 };
            }
            0x8013A918 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[21]);
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000002;
                cur_pc = if b_taken { 0x8013A940 } else { 0x8013A928 };
            }
            0x8013A928 => {
                cyc += 4;
                p.r[5] = p.r[17];
                p.r[6] = 0x00000000;
                p.r[31] = 0x8013A938;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013B84C; return;
            }
            0x8013A938 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8013A964 } else { 0x8013A940 };
            }
            0x8013A940 => {
                cyc += 3;
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DAE6, p.r[20]);
                p.r[4] = p.r[19] & 0xFF;
                cur_pc = 0x8013A94C;
            }
            0x8013A94C => {
                cyc += 4;
                p.r[5] = p.r[17];
                p.r[6] = 0x00000000;
                p.r[31] = 0x8013A95C;
                p.r[7] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8013B84C; return;
            }
            0x8013A95C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[22].wrapping_add(0x00000001);
                if b_taken { p.cycles = cyc; p.pc = 0x8013A984; return; }
                cur_pc = 0x8013A964;
            }
            0x8013A964 => {
                cyc += 2;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x8013A96C;
            }
            0x8013A96C => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0x00000010;
                if !b_taken { p.cycles = cyc; p.pc = 0x8013A974; return; }
                cur_pc = 0x8013A8C8;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013a974(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013A974 => {
                cyc += 4;
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DAE6, p.r[20]);
                p.r[22] = 0xFFFFFFFF;
                p.r[2] = 0x00000000;
                cur_pc = 0x8013A984;
            }
            0x8013A984 => {
                cyc += 11;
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013A9B0 => {
                cyc += 20;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x00000003;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[20] & 0xFF;
                p.r[3] = 0x80170000;
                p.r[3] = 0x80176B18;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = 0x80170000;
                p.r[21] = p.ram[0x5DAE6];
                p.r[2] = p.r[18] << 2;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.r[22] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                cur_pc = 0x8013AA00;
            }
            0x8013AA00 => {
                cyc += 3;
                p.r[2] = 0x00000010;
                let b_taken = p.r[18] != p.r[2];
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8013AA34 } else { 0x8013AA0C };
            }
            0x8013AA0C => {
                cyc += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAEA] & 0xFF;
                                p.r[2] = p.r[2] & 0x20;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8013AA34 } else { 0x8013AA24 };
            }
            0x8013AA24 => {
                cyc += 2;
                p.r[31] = 0x8013AA2C;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.cycles = cyc; p.pc = 0x8013BD3C; return;
            }
            0x8013AA2C => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x8013AAA8;
            }
            0x8013AA34 => {
                cyc += 2;
                let b_taken = p.r[18] == p.r[2];
                p.r[4] = p.r[20] & 0xFF;
                cur_pc = if b_taken { 0x8013AA88 } else { 0x8013AA3C };
            }
            0x8013AA3C => {
                cyc += 4;
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DAE6, 0u32);
                p.r[31] = 0x8013AA4C;
                p.cycles = cyc; p.pc = 0x8013BD3C; return;
            }
            0x8013AA4C => {
                cyc += 2;
                let b_taken = p.r[17] == 0u32;
                cur_pc = if b_taken { 0x8013AA7C } else { 0x8013AA54 };
            }
            0x8013AA54 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[22]);
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000002;
                cur_pc = if b_taken { 0x8013AA7C } else { 0x8013AA64 };
            }
            0x8013AA64 => {
                cyc += 4;
                p.r[5] = p.r[17];
                p.r[6] = p.r[19];
                p.r[31] = 0x8013AA74;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013B84C; return;
            }
            0x8013AA74 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8013AAA0 } else { 0x8013AA7C };
            }
            0x8013AA7C => {
                cyc += 3;
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DAE6, p.r[21]);
                p.r[4] = p.r[20] & 0xFF;
                cur_pc = 0x8013AA88;
            }
            0x8013AA88 => {
                cyc += 4;
                p.r[5] = p.r[17];
                p.r[6] = p.r[19];
                p.r[31] = 0x8013AA98;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013B84C; return;
            }
            0x8013AA98 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x8013AAB8 } else { 0x8013AAA0 };
            }
            0x8013AAA0 => {
                cyc += 2;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x8013AAA8;
            }
            0x8013AAA8 => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[2];
                cur_pc = if b_taken { 0x8013AA00 } else { 0x8013AAB0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013AAB0 => {
                cyc += 2;
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DAE6, p.r[21]);
                cur_pc = 0x8013AAB8;
            }
            0x8013AAB8 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x00000000;
                cur_pc = if b_taken { 0x8013AAD4 } else { 0x8013AAC0 };
            }
            0x8013AAC0 => {
                cyc += 2;
                p.r[31] = 0x8013AAC8;
                p.r[5] = p.r[19];
                p.cycles = cyc; p.pc = 0x8013B2F8; return;
            }
            0x8013AAC8 => {
                cyc += 3;
                p.r[2] = p.r[2] ^ 0x2;
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                cur_pc = 0x8013AAD8;
            }
            0x8013AAD4 => {
                cyc += 1;
                p.r[2] = 0x00000000;
                cur_pc = 0x8013AAD8;
            }
            0x8013AAD8 => {
                cyc += 11;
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013ab04(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013AB04 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8013AB14;
                p.cycles = cyc; p.pc = 0x8013BCB4; return;
            }
            0x8013AB14 => {
                cyc += 5;
                p.r[2] = 0x00000001;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013AB28 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8013AB38;
                p.cycles = cyc; p.pc = 0x8013CC40; return;
            }
            0x8013AB38 => {
                cyc += 5;
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013AB4C => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = p.r[4];
                p.r[31] = 0x8013AB60;
                p.r[4] = 0x00000003;
                p.cycles = cyc; p.pc = 0x80145350; return;
            }
            0x8013AB60 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013AB70 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8013AB80;
                p.cycles = cyc; p.pc = 0x8013CAD4; return;
            }
            0x8013AB80 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013AB90 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8013ABA0;
                p.cycles = cyc; p.pc = 0x8013C81C; return;
            }
            0x8013ABA0 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013ABB0 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x00000003;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = 0xFFFFFFFF;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.r[4] = p.r[18];
                cur_pc = 0x8013ABE4;
            }
            0x8013ABE4 => {
                cyc += 3;
                p.r[5] = p.r[17];
                p.r[31] = 0x8013ABF0;
                p.r[6] = p.r[19];
                p.cycles = cyc; p.pc = 0x8013C724; return;
            }
            0x8013ABF0 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                cur_pc = if b_taken { 0x8013AC00 } else { 0x8013ABF8 };
            }
            0x8013ABF8 => {
                cyc += 2;
                p.r[2] = 0x00000001;
                cur_pc = 0x8013AC0C;
            }
            0x8013AC00 => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[20];
                p.r[4] = p.r[18];
                cur_pc = if b_taken { 0x8013ABE4 } else { 0x8013AC08 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013AC08 => {
                cyc += 1;
                p.r[2] = 0x00000000;
                cur_pc = 0x8013AC0C;
            }
            0x8013AC0C => {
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
            0x8013AC30 => {
                cyc += 48;
                p.r[3] = 0x1B4E0000;
                p.r[3] = 0x1B4E81B5;
                p.r[4] = p.r[4].wrapping_add(0x00000096);
                p.op_mult(p.r[4], p.r[3]);
                p.r[2] = p.r[5];
                p.r[7] = 0x66660000;
                p.r[7] = 0x66666667;
                p.r[3] = ((p.r[4] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[6] = ((p.r[6] as i32) >> 3) as u32;
                p.r[6] = p.r[6].wrapping_sub(p.r[3]);
                p.r[5] = p.r[6] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[6]);
                p.r[3] = p.r[5] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.op_mult(p.r[4], p.r[7]);
                p.r[8] = p.hi;
                p.r[3] = 0x88880000;
                p.r[3] = 0x88888889;
                p.op_mult(p.r[6], p.r[3]);
                p.r[3] = ((p.r[6] as i32) >> 31) as u32;
                p.r[9] = p.hi;
                p.r[9] = p.r[9].wrapping_add(p.r[6]);
                p.r[9] = ((p.r[9] as i32) >> 5) as u32;
                p.r[9] = p.r[9].wrapping_sub(p.r[3]);
                p.r[3] = p.r[9] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[9]);
                p.r[3] = p.r[3] << 2;
                p.r[6] = p.r[6].wrapping_sub(p.r[3]);
                p.op_mult(p.r[6], p.r[7]);
                p.r[8] = ((p.r[8] as i32) >> 2) as u32;
                p.r[3] = ((p.r[4] as i32) >> 31) as u32;
                p.r[8] = p.r[8].wrapping_sub(p.r[3]);
                p.r[3] = p.r[8] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[8]);
                p.r[3] = p.r[3] << 1;
                p.r[5] = p.hi;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = ((p.r[6] as i32) >> 31) as u32;
                p.op_mult(p.r[9], p.r[7]);
                p.r[7] = p.r[8] << 4;
                p.r[7] = p.r[7].wrapping_add(p.r[4]);
                p.r[5] = ((p.r[5] as i32) >> 2) as u32;
                p.r[5] = p.r[5].wrapping_sub(p.r[3]);
                p.r[4] = p.r[5] << 4;
                p.r[3] = p.r[5] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                cur_pc = 0x8013ACF0;
            }
            0x8013ACF0 => {
                cyc += 17;
                p.r[3] = p.r[3] << 1;
                p.r[6] = p.r[6].wrapping_sub(p.r[3]);
                p.r[4] = p.r[4].wrapping_add(p.r[6]);
                p.w8(p.r[2].wrapping_add(0x00000001), p.r[4] as u8);
                p.r[4] = ((p.r[9] as i32) >> 31) as u32;
                p.w8(p.r[2].wrapping_add(0x00000002), p.r[7] as u8);
                p.r[3] = p.hi;
                p.r[3] = ((p.r[3] as i32) >> 2) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[5] = p.r[3] << 4;
                p.r[4] = p.r[3] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[4] = p.r[4] << 1;
                p.r[9] = p.r[9].wrapping_sub(p.r[4]);
                p.r[5] = p.r[5].wrapping_add(p.r[9]);
                let j_tgt = p.r[31];
                p.w8(p.r[2], p.r[5] as u8);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013AD34 => {
                cyc += 32;
                p.r[3] = p.r8(p.r[4]) as u32;
                p.r[6] = p.r8(p.r[4].wrapping_add(0x00000001)) as u32;
                p.r[5] = p.r[3] >> 4;
                p.r[2] = p.r[5] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 1;
                p.r[3] = p.r[3] & 0xF;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[5] = p.r[2] << 4;
                p.r[5] = p.r[5].wrapping_sub(p.r[2]);
                p.r[5] = p.r[5] << 2;
                p.r[3] = p.r[6] >> 4;
                p.r[2] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.r[6] = p.r[6] & 0xF;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[3] = p.r[5] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[2] = p.r[3] << 4;
                p.r[5] = p.r8(p.r[4].wrapping_add(0x00000002)) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[4] = p.r[5] >> 4;
                p.r[3] = p.r[4] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 1;
                p.r[5] = p.r[5] & 0xF;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let j_tgt = p.r[31];
                p.r[2] = p.r[2].wrapping_add(0xFFFFFF6A);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013ADB4 => {
                cyc += 18;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DB97];
                p.r[2] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.w8(p.r[3], p.r[2] as u8);
                p.r[4] = 0x80170000;
                p.r[4] = p.ram[0x5DB9A];
                                p.r[2] = p.r8(p.r[4]) as u32;
                                p.r[2] = p.r[2] & 0x7;
                p.w8(p.r[29].wrapping_add(0x00000010), p.r[2] as u8);
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[16] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8013AE14; return; }
                cur_pc = 0x8013ADFC;
            }
            0x8013ADFC => {
                cyc += 2;
                p.r[2] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013B2E4; return;
            }
            0x8013AE04 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[4]) as u32;
                                p.r[2] = p.r[2] & 0x7;
                p.w8(p.r[29].wrapping_add(0x00000010), p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x8013AE14; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013ae14(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013AE14 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r[2] & 0x7;
                let b_taken = p.r[3] != p.r[2];
                p.r[3] = p.r[29].wrapping_add(0x00000018);
                if b_taken { p.cycles = cyc; p.pc = 0x8013AE04; return; }
                cur_pc = 0x8013AE28;
            }
            0x8013AE28 => {
                cyc += 1;
                p.r[4] = 0x00000000;
                cur_pc = 0x8013AE2C;
            }
            0x8013AE2C => {
                cyc += 8;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DB97];
                                p.r[2] = p.r8(p.r[2]) as u32;
                                p.r[2] = p.r[2] & 0x20;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[4] as i32) < 8 { 1 } else { 0 };
                cur_pc = if b_taken { 0x8013AE74 } else { 0x8013AE4C };
            }
            0x8013AE4C => {
                cyc += 9;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DB98];
                                p.r[2] = p.r8(p.r[2]) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.w8(p.r[3], p.r[2] as u8);
                p.r[2] = if (p.r[4] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8013AE2C } else { 0x8013AE70 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013AE70 => {
                cyc += 1;
                p.r[2] = if (p.r[4] as i32) < 8 { 1 } else { 0 };
                cur_pc = 0x8013AE74;
            }
            0x8013AE74 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[29].wrapping_add(0x00000018);
                cur_pc = if b_taken { 0x8013AE94 } else { 0x8013AE7C };
            }
            0x8013AE7C => {
                cyc += 1;
                p.r[3] = p.r[4].wrapping_add(p.r[2]);
                cur_pc = 0x8013AE80;
            }
            0x8013AE80 => {
                cyc += 5;
                p.w8(p.r[3], 0u32 as u8);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8013AE80 } else { 0x8013AE94 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013AE94 => {
                cyc += 17;
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DB97];
                p.r[2] = 0x00000001;
                p.w8(p.r[3], p.r[2] as u8);
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DB9A];
                p.r[3] = 0x00000007;
                p.w8(p.r[2], p.r[3] as u8);
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DB99];
                                p.w8(p.r[2], p.r[3] as u8);
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                p.r[3] = 0x00000003;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x8013AF04 } else { 0x8013AED8 };
            }
            0x8013AED8 => {
                cyc += 11;
                p.r[2] = 0x80170000;
                p.r[2] = (p.ram[0x5DAEE] >> 8) & 0xFF;
                                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80170000;
                p.r[1] = 0x80176D5C;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1]);
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8013AF68 } else { 0x8013AF04 };
            }
            0x8013AF04 => {
                cyc += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAEA];
                                p.r[2] = p.r[2] & 0x10;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8013AF48 } else { 0x8013AF1C };
            }
            0x8013AF1C => {
                cyc += 5;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                                p.r[2] = p.r[2] & 0x10;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8013AF48 } else { 0x8013AF30 };
            }
            0x8013AF30 => {
                cyc += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAEC];
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DAEC, p.r[2]);
                cur_pc = 0x8013AF48;
            }
            0x8013AF48 => {
                cyc += 8;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000019)) as u32;
                p.r[2] = p.r[2] & 0xFF;
                p.r[16] = p.r[2] & 0x1D;
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DAEA, p.r[2]);
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DAEB, p.r[3]);
                cur_pc = 0x8013AF68;
            }
            0x8013AF68 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                p.r[3] = 0x00000005;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x8013AFDC } else { 0x8013AF7C };
            }
            0x8013AF7C => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0608;
                p.r[31] = 0x8013AF8C;
                p.cycles = cyc; p.pc = 0x8013CF7C; return;
            }
            0x8013AF8C => {
                cyc += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAE9];
                                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x8013AFDC } else { 0x8013AFA0 };
            }
            0x8013AFA0 => {
                cyc += 15;
                p.r[2] = 0x80170000;
                p.r[2] = (p.ram[0x5DAEE] >> 8) & 0xFF;
                p.r[6] = 0x80170000;
                p.r[6] = p.ram[0x5DAEA];
                p.r[7] = 0x80170000;
                p.r[7] = p.ram[0x5DAEB];
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80170000;
                p.r[1] = 0x80176BBC;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[5] = p.r32(p.r[1]);
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0614;
                p.r[31] = 0x8013AFDC;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x8013AFDC => {
                cyc += 6;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                p.r[3] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[3] < 0x00000005 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x8013B2BC; return; }
                cur_pc = 0x8013AFF4;
            }
            0x8013AFF4 => {
                cyc += 7;
                p.r[1] = 0x800D0000;
                p.r[1] = 0x800D0650;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1]);
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013B010 => {
                cyc += 2;
                let b_taken = p.r[16] == 0u32;
                p.r[2] = 0x00000005;
                if b_taken { p.cycles = cyc; p.pc = 0x8013B05C; return; }
                cur_pc = 0x8013B018;
            }
            0x8013B018 => {
                cyc += 7;
                p.r[3] = 0x80170000;
                p.r[3] = 0x80176E74;
                p.w8_ram(0x5DB9D, 0, p.r[2] as u8);
                p.r[3] = 0x80190000;
                p.r[3] = 0x801914E8;
                let b_taken = p.r[3] == 0u32;
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                if b_taken { p.cycles = cyc; p.pc = 0x8013B158; return; }
                cur_pc = 0x8013B034;
            }
            0x8013B034 => {
                cyc += 2;
                p.r[4] = 0x00000007;
                p.r[6] = 0xFFFFFFFF;
                cur_pc = 0x8013B03C;
            }
            0x8013B03C => {
                cyc += 6;
                p.r[2] = p.r8(p.r[5]) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[4] = p.r[4].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[3], p.r[2] as u8);
                let b_taken = p.r[4] != p.r[6];
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                if !b_taken { p.cycles = cyc; p.pc = 0x8013B054; return; }
                cur_pc = 0x8013B03C;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013b054(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013B054 => {
                cyc += 2;
                p.r[2] = 0x00000002;
                p.cycles = cyc; p.pc = 0x8013B2E4; return;
            }
            0x8013B05C => {
                cyc += 11;
                p.r[2] = 0x80170000;
                p.r[2] = (p.ram[0x5DAEE] >> 8) & 0xFF;
                                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80170000;
                p.r[1] = 0x80176C5C;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1]);
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000003;
                cur_pc = if b_taken { 0x8013B0CC } else { 0x8013B088 };
            }
            0x8013B088 => {
                cyc += 7;
                p.r[3] = 0x80170000;
                p.r[3] = 0x80176E74;
                p.w8_ram(0x5DB9D, 0, p.r[2] as u8);
                p.r[3] = 0x80190000;
                p.r[3] = 0x801914E8;
                let b_taken = p.r[3] == 0u32;
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                cur_pc = if b_taken { 0x8013B0C4 } else { 0x8013B0A4 };
            }
            0x8013B0A4 => {
                cyc += 2;
                p.r[4] = 0x00000007;
                p.r[6] = 0xFFFFFFFF;
                cur_pc = 0x8013B0AC;
            }
            0x8013B0AC => {
                cyc += 6;
                p.r[2] = p.r8(p.r[5]) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[4] = p.r[4].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[3], p.r[2] as u8);
                let b_taken = p.r[4] != p.r[6];
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8013B0AC } else { 0x8013B0C4 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013B0C4 => {
                cyc += 2;
                p.r[2] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8013B2E4; return;
            }
            0x8013B0CC => {
                cyc += 8;
                p.r[3] = 0x80170000;
                p.r[3] = 0x80176E74;
                p.r[2] = 0x00000002;
                p.w8_ram(0x5DB9D, 0, p.r[2] as u8);
                p.r[3] = 0x80190000;
                p.r[3] = 0x801914E8;
                let b_taken = p.r[3] == 0u32;
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                cur_pc = if b_taken { 0x8013B158 } else { 0x8013B0EC };
            }
            0x8013B0EC => {
                cyc += 2;
                p.r[4] = 0x00000007;
                p.r[6] = 0xFFFFFFFF;
                cur_pc = 0x8013B0F4;
            }
            0x8013B0F4 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[5]) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[4] = p.r[4].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[3], p.r[2] as u8);
                let b_taken = p.r[4] != p.r[6];
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8013B0F4 } else { 0x8013B10C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013B10C => {
                cyc += 2;
                p.r[2] = 0x00000002;
                p.cycles = cyc; p.pc = 0x8013B2E4; return;
            }
            0x8013B114 => {
                cyc += 2;
                let b_taken = p.r[16] == 0u32;
                p.r[2] = 0x00000002;
                cur_pc = if b_taken { 0x8013B120 } else { 0x8013B11C };
            }
            0x8013B11C => {
                cyc += 1;
                p.r[2] = 0x00000005;
                cur_pc = 0x8013B120;
            }
            0x8013B120 => {
                cyc += 6;
                p.r[1] = 0x80170000;
                p.w8_ram(0x5DB9D, 0, p.r[2] as u8);
                p.r[3] = 0x80190000;
                p.r[3] = 0x801914E8;
                let b_taken = p.r[3] == 0u32;
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                cur_pc = if b_taken { 0x8013B158 } else { 0x8013B138 };
            }
            0x8013B138 => {
                cyc += 2;
                p.r[4] = 0x00000007;
                p.r[6] = 0xFFFFFFFF;
                cur_pc = 0x8013B140;
            }
            0x8013B140 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[5]) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[4] = p.r[4].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[3], p.r[2] as u8);
                let b_taken = p.r[4] != p.r[6];
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8013B140 } else { 0x8013B158 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013B158 => {
                cyc += 2;
                p.r[2] = 0x00000002;
                p.cycles = cyc; p.pc = 0x8013B2E4; return;
            }
            0x8013B160 => {
                cyc += 2;
                let b_taken = p.r[16] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8013B16C } else { 0x8013B168 };
            }
            0x8013B168 => {
                cyc += 1;
                p.r[2] = 0x00000005;
                cur_pc = 0x8013B16C;
            }
            0x8013B16C => {
                cyc += 6;
                p.r[1] = 0x80170000;
                p.w8_ram(0x5DB9D, 8, p.r[2] as u8);
                p.r[3] = 0x80190000;
                p.r[3] = 0x801914F0;
                let b_taken = p.r[3] == 0u32;
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                if b_taken { p.cycles = cyc; p.pc = 0x8013B22C; return; }
                cur_pc = 0x8013B184;
            }
            0x8013B184 => {
                cyc += 2;
                p.r[4] = 0x00000007;
                p.r[6] = 0xFFFFFFFF;
                cur_pc = 0x8013B18C;
            }
            0x8013B18C => {
                cyc += 6;
                p.r[2] = p.r8(p.r[5]) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[4] = p.r[4].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[3], p.r[2] as u8);
                let b_taken = p.r[4] != p.r[6];
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8013B18C } else { 0x8013B1A4 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013B1A4 => {
                cyc += 2;
                p.r[2] = 0x00000004;
                p.cycles = cyc; p.pc = 0x8013B2E4; return;
            }
            0x8013B1AC => {
                cyc += 13;
                p.r[4] = 0x80190000;
                p.r[4] = 0x801914F8;
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = 0x00000004;
                p.r[1] = 0x80170000;
                p.w8_ram(0x5DB9D, 16, p.r[2] as u8);
                p.r[3] = 0x80170000;
                p.r[3] = (p.ram[0x5DB9D] >> 16) & 0xFF;
                p.r[2] = 0x80170000;
                p.r[2] = 0x80176E75;
                p.w8_ram(0x5DB9D, 8, p.r[3] as u8);
                let b_taken = p.r[4] == 0u32;
                p.r[3] = 0x00000007;
                if b_taken { p.cycles = cyc; p.pc = 0x8013B1FC; return; }
                cur_pc = 0x8013B1E0;
            }
            0x8013B1E0 => {
                cyc += 1;
                p.r[6] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x8013B1E4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013b1e4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013B1E4 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[5]) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[4], p.r[2] as u8);
                let b_taken = p.r[3] != p.r[6];
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8013B1E4 } else { 0x8013B1FC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013B1FC => {
                cyc += 4;
                p.r[3] = 0x80190000;
                p.r[3] = 0x801914F0;
                let b_taken = p.r[3] == 0u32;
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                cur_pc = if b_taken { 0x8013B22C } else { 0x8013B20C };
            }
            0x8013B20C => {
                cyc += 2;
                p.r[4] = 0x00000007;
                p.r[6] = 0xFFFFFFFF;
                cur_pc = 0x8013B214;
            }
            0x8013B214 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[5]) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[4] = p.r[4].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[3], p.r[2] as u8);
                let b_taken = p.r[4] != p.r[6];
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8013B214 } else { 0x8013B22C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013B22C => {
                cyc += 2;
                p.r[2] = 0x00000004;
                cur_pc = 0x8013B2E4;
            }
            0x8013B234 => {
                cyc += 13;
                p.r[4] = 0x80190000;
                p.r[4] = 0x801914E8;
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = 0x00000005;
                p.r[1] = 0x80170000;
                p.w8_ram(0x5DB9D, 8, p.r[2] as u8);
                p.r[3] = 0x80170000;
                p.r[3] = (p.ram[0x5DB9D] >> 8) & 0xFF;
                p.r[2] = 0x80170000;
                p.r[2] = 0x80176E74;
                p.w8_ram(0x5DB9D, 0, p.r[3] as u8);
                let b_taken = p.r[4] == 0u32;
                p.r[3] = 0x00000007;
                cur_pc = if b_taken { 0x8013B284 } else { 0x8013B268 };
            }
            0x8013B268 => {
                cyc += 1;
                p.r[6] = 0xFFFFFFFF;
                cur_pc = 0x8013B26C;
            }
            0x8013B26C => {
                cyc += 6;
                p.r[2] = p.r8(p.r[5]) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[4], p.r[2] as u8);
                let b_taken = p.r[3] != p.r[6];
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8013B26C } else { 0x8013B284 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013B284 => {
                cyc += 4;
                p.r[3] = 0x80190000;
                p.r[3] = 0x801914F0;
                let b_taken = p.r[3] == 0u32;
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                cur_pc = if b_taken { 0x8013B2B4 } else { 0x8013B294 };
            }
            0x8013B294 => {
                cyc += 2;
                p.r[4] = 0x00000007;
                p.r[6] = 0xFFFFFFFF;
                cur_pc = 0x8013B29C;
            }
            0x8013B29C => {
                cyc += 6;
                p.r[2] = p.r8(p.r[5]) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[4] = p.r[4].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[3], p.r[2] as u8);
                let b_taken = p.r[4] != p.r[6];
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8013B29C } else { 0x8013B2B4 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013B2B4 => {
                cyc += 2;
                p.r[2] = 0x00000006;
                cur_pc = 0x8013B2E4;
            }
            0x8013B2BC => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0630;
                p.r[31] = 0x8013B2CC;
                p.cycles = cyc; p.pc = 0x8013CF7C; return;
            }
            0x8013B2CC => {
                cyc += 5;
                p.r[5] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0644;
                p.r[31] = 0x8013B2E0;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x8013B2E0 => {
                cyc += 1;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x8013B2E4;
            }
            0x8013B2E4 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013B2F8 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.r[21] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[22]);
                p.r[22] = p.r[5];
                p.r[4] = 0xFFFFFFFF;
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[31] = 0x8013B32C;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.cycles = cyc; p.pc = 0x8014510C; return;
            }
            0x8013B32C => {
                cyc += 14;
                p.r[19] = 0x80170000;
                p.r[19] = 0x80176C3C;
                p.r[18] = 0x80170000;
                p.r[18] = 0x80176E74;
                p.r[20] = 0x80176E75;
                p.r[2] = p.r[2].wrapping_add(0x000001E0);
                p.r[1] = 0x80190000;
                p.w32_ram(0x64540, p.r[2]);
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800D0664;
                p.r[1] = 0x80190000;
                p.w32_ram(0x64541, 0u32);
                p.r[1] = 0x80190000;
                p.w32_ram(0x64542, p.r[2]);
                cur_pc = 0x8013B364;
            }
            0x8013B364 => {
                cyc += 2;
                p.r[31] = 0x8013B36C;
                p.r[4] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x8014510C; return;
            }
            0x8013B36C => {
                cyc += 6;
                p.r[3] = 0x80190000;
                p.r[3] = p.ram[0x64540];
                                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x8013B3AC } else { 0x8013B384 };
            }
            0x8013B384 => {
                cyc += 10;
                p.r[3] = 0x80190000;
                p.r[3] = p.ram[0x64541];
                                p.r[2] = p.r[3].wrapping_add(0x00000001);
                p.r[1] = 0x80190000;
                p.w32_ram(0x64541, p.r[2]);
                p.r[2] = 0x001E0000;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8013B424; return; }
                cur_pc = 0x8013B3AC;
            }
            0x8013B3AC => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D05DC;
                p.r[31] = 0x8013B3BC;
                p.cycles = cyc; p.pc = 0x8013CF7C; return;
            }
            0x8013B3BC => {
                cyc += 22;
                p.r[4] = p.r8(p.r[18]) as u32;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000001)) as u32;
                p.r[5] = 0x80190000;
                p.r[5] = p.ram[0x64542];
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.r[4] = p.r[4] << 2;
                p.r[3] = p.r32(p.r[2]);
                p.r[2] = 0x80170000;
                p.r[2] = (p.ram[0x5DAEE] >> 8) & 0xFF;
                p.r[4] = p.r[4].wrapping_add(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.r[1] = 0x80170000;
                p.r[1] = 0x80176BBC;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[6] = p.r32(p.r[1]);
                p.r[7] = p.r32(p.r[4]);
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D05EC;
                p.r[31] = 0x8013B414;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x8013B414 => {
                cyc += 2;
                p.r[31] = 0x8013B41C;
                p.cycles = cyc; p.pc = 0x8013BE4C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013b41c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013B41C => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x8013B428;
            }
            0x8013B424 => {
                cyc += 1;
                p.r[2] = 0x00000000;
                cur_pc = 0x8013B428;
            }
            0x8013B428 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0xFFFFFFFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8013B550; return; }
                cur_pc = 0x8013B430;
            }
            0x8013B430 => {
                cyc += 2;
                p.r[31] = 0x8013B438;
                p.cycles = cyc; p.pc = 0x80145444; return;
            }
            0x8013B438 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8013B4E8 } else { 0x8013B440 };
            }
            0x8013B440 => {
                cyc += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DB97];
                                p.r[2] = p.r8(p.r[2]) as u32;
                                p.r[17] = p.r[2] & 0x3;
                cur_pc = 0x8013B458;
            }
            0x8013B458 => {
                cyc += 2;
                p.r[31] = 0x8013B460;
                p.cycles = cyc; p.pc = 0x8013ADB4; return;
            }
            0x8013B460 => {
                cyc += 3;
                p.r[16] = p.r[2];
                let b_taken = p.r[16] == 0u32;
                p.r[2] = p.r[16] & 0x4;
                cur_pc = if b_taken { 0x8013B4D8 } else { 0x8013B46C };
            }
            0x8013B46C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16] & 0x2;
                cur_pc = if b_taken { 0x8013B4A0 } else { 0x8013B474 };
            }
            0x8013B474 => {
                cyc += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAE7];
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8013B49C } else { 0x8013B488 };
            }
            0x8013B488 => {
                cyc += 5;
                p.r[4] = p.r8(p.r[20]) as u32;
                p.r[5] = 0x80190000;
                p.r[5] = 0x801914F0;
                let j_tgt = p.r[2];
                p.r[31] = 0x8013B49C;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013B49C => {
                cyc += 1;
                p.r[2] = p.r[16] & 0x2;
                cur_pc = 0x8013B4A0;
            }
            0x8013B4A0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8013B458 } else { 0x8013B4A8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013B4A8 => {
                cyc += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAE6];
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8013B458 } else { 0x8013B4BC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013B4BC => {
                cyc += 5;
                p.r[4] = p.r8(p.r[18]) as u32;
                p.r[5] = 0x80190000;
                p.r[5] = 0x801914E8;
                let j_tgt = p.r[2];
                p.r[31] = 0x8013B4D0;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013B4D0 => {
                cyc += 2;
                cur_pc = 0x8013B458;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013B4D8 => {
                cyc += 4;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DB97];
                                p.w8(p.r[2], p.r[17] as u8);
                cur_pc = 0x8013B4E8;
            }
            0x8013B4E8 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[18]) as u32;
                                p.r[6] = p.r[2] & 0xFF;
                p.r[2] = 0x00000002;
                let b_taken = p.r[6] == p.r[2];
                p.r[2] = 0x00000005;
                cur_pc = if b_taken { 0x8013B508 } else { 0x8013B500 };
            }
            0x8013B500 => {
                cyc += 2;
                let b_taken = p.r[6] != p.r[2];
                cur_pc = if b_taken { 0x8013B548 } else { 0x8013B508 };
            }
            0x8013B508 => {
                cyc += 7;
                p.r[2] = 0x00000002;
                p.w8(p.r[18], p.r[2] as u8);
                p.r[5] = p.r[22];
                p.r[4] = 0x80190000;
                p.r[4] = 0x801914E8;
                let b_taken = p.r[5] == 0u32;
                p.r[3] = 0x00000007;
                cur_pc = if b_taken { 0x8013B540 } else { 0x8013B524 };
            }
            0x8013B524 => {
                cyc += 1;
                p.r[7] = 0xFFFFFFFF;
                cur_pc = 0x8013B528;
            }
            0x8013B528 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[5], p.r[2] as u8);
                let b_taken = p.r[3] != p.r[7];
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8013B528 } else { 0x8013B540 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013B540 => {
                cyc += 2;
                p.r[2] = p.r[6];
                p.cycles = cyc; p.pc = 0x8013B550; return;
            }
            0x8013B548 => {
                cyc += 2;
                let b_taken = p.r[21] == 0u32;
                p.r[2] = 0x00000000;
                p.cycles = cyc; p.pc = if b_taken { 0x8013B364 } else { 0x8013B550 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013b550(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013B550 => {
                cyc += 11;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013B57C => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[23]);
                p.r[23] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.r[20] = p.r[5];
                p.r[4] = 0xFFFFFFFF;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[31] = 0x8013B5B4;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.cycles = cyc; p.pc = 0x8014510C; return;
            }
            0x8013B5B4 => {
                cyc += 15;
                p.r[21] = 0x80170000;
                p.r[21] = 0x80176C3C;
                p.r[18] = 0x80170000;
                p.r[18] = 0x80176E74;
                p.r[22] = 0x80176E75;
                p.r[19] = 0x80176E76;
                p.r[2] = p.r[2].wrapping_add(0x000001E0);
                p.r[1] = 0x80190000;
                p.w32_ram(0x64540, p.r[2]);
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800D066C;
                p.r[1] = 0x80190000;
                p.w32_ram(0x64541, 0u32);
                p.r[1] = 0x80190000;
                p.w32_ram(0x64542, p.r[2]);
                cur_pc = 0x8013B5F0;
            }
            0x8013B5F0 => {
                cyc += 2;
                p.r[31] = 0x8013B5F8;
                p.r[4] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x8014510C; return;
            }
            0x8013B5F8 => {
                cyc += 6;
                p.r[3] = 0x80190000;
                p.r[3] = p.ram[0x64540];
                                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x8013B638 } else { 0x8013B610 };
            }
            0x8013B610 => {
                cyc += 10;
                p.r[3] = 0x80190000;
                p.r[3] = p.ram[0x64541];
                                p.r[2] = p.r[3].wrapping_add(0x00000001);
                p.r[1] = 0x80190000;
                p.w32_ram(0x64541, p.r[2]);
                p.r[2] = 0x001E0000;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8013B6B0 } else { 0x8013B638 };
            }
            0x8013B638 => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D05DC;
                p.r[31] = 0x8013B648;
                p.cycles = cyc; p.pc = 0x8013CF7C; return;
            }
            0x8013B648 => {
                cyc += 22;
                p.r[4] = p.r8(p.r[18]) as u32;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000001)) as u32;
                p.r[5] = 0x80190000;
                p.r[5] = p.ram[0x64542];
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[21]);
                p.r[4] = p.r[4] << 2;
                p.r[3] = p.r32(p.r[2]);
                p.r[2] = 0x80170000;
                p.r[2] = (p.ram[0x5DAEE] >> 8) & 0xFF;
                p.r[4] = p.r[4].wrapping_add(p.r[21]);
                p.r[2] = p.r[2] << 2;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.r[1] = 0x80170000;
                p.r[1] = 0x80176BBC;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[6] = p.r32(p.r[1]);
                p.r[7] = p.r32(p.r[4]);
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D05EC;
                p.r[31] = 0x8013B6A0;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x8013B6A0 => {
                cyc += 2;
                p.r[31] = 0x8013B6A8;
                p.cycles = cyc; p.pc = 0x8013BE4C; return;
            }
            0x8013B6A8 => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x8013B6B4;
            }
            0x8013B6B0 => {
                cyc += 1;
                p.r[2] = 0x00000000;
                cur_pc = 0x8013B6B4;
            }
            0x8013B6B4 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0xFFFFFFFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8013B81C; return; }
                cur_pc = 0x8013B6BC;
            }
            0x8013B6BC => {
                cyc += 2;
                p.r[31] = 0x8013B6C4;
                p.cycles = cyc; p.pc = 0x80145444; return;
            }
            0x8013B6C4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8013B774; return; }
                cur_pc = 0x8013B6CC;
            }
            0x8013B6CC => {
                cyc += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DB97];
                                p.r[2] = p.r8(p.r[2]) as u32;
                                p.r[17] = p.r[2] & 0x3;
                cur_pc = 0x8013B6E4;
            }
            0x8013B6E4 => {
                cyc += 2;
                p.r[31] = 0x8013B6EC;
                p.cycles = cyc; p.pc = 0x8013ADB4; return;
            }
            0x8013B6EC => {
                cyc += 3;
                p.r[16] = p.r[2];
                let b_taken = p.r[16] == 0u32;
                p.r[2] = p.r[16] & 0x4;
                if b_taken { p.cycles = cyc; p.pc = 0x8013B764; return; }
                cur_pc = 0x8013B6F8;
            }
            0x8013B6F8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16] & 0x2;
                cur_pc = if b_taken { 0x8013B72C } else { 0x8013B700 };
            }
            0x8013B700 => {
                cyc += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAE7];
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8013B728 } else { 0x8013B714 };
            }
            0x8013B714 => {
                cyc += 5;
                p.r[4] = p.r8(p.r[22]) as u32;
                p.r[5] = 0x80190000;
                p.r[5] = 0x801914F0;
                let j_tgt = p.r[2];
                p.r[31] = 0x8013B728;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013B728 => {
                cyc += 1;
                p.r[2] = p.r[16] & 0x2;
                cur_pc = 0x8013B72C;
            }
            0x8013B72C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8013B6E4 } else { 0x8013B734 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013B734 => {
                cyc += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAE6];
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8013B6E4 } else { 0x8013B748 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013B748 => {
                cyc += 5;
                p.r[4] = p.r8(p.r[18]) as u32;
                p.r[5] = 0x80190000;
                p.r[5] = 0x801914E8;
                let j_tgt = p.r[2];
                p.r[31] = 0x8013B75C;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013b75c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013B75C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8013B6E4; return;
            }
            0x8013B764 => {
                cyc += 4;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DB97];
                                p.w8(p.r[2], p.r[17] as u8);
                cur_pc = 0x8013B774;
            }
            0x8013B774 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[19]) as u32;
                                p.r[6] = p.r[2] & 0xFF;
                let b_taken = p.r[6] == 0u32;
                cur_pc = if b_taken { 0x8013B7C4 } else { 0x8013B788 };
            }
            0x8013B788 => {
                cyc += 5;
                p.w8(p.r[19], 0u32 as u8);
                p.r[4] = 0x80190000;
                p.r[4] = 0x801914F8;
                let b_taken = p.r[20] == 0u32;
                p.r[5] = p.r[20];
                cur_pc = if b_taken { 0x8013B80C } else { 0x8013B79C };
            }
            0x8013B79C => {
                cyc += 2;
                p.r[3] = 0x00000007;
                p.r[7] = 0xFFFFFFFF;
                cur_pc = 0x8013B7A4;
            }
            0x8013B7A4 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[5], p.r[2] as u8);
                let b_taken = p.r[3] != p.r[7];
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8013B7A4 } else { 0x8013B7BC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013B7BC => {
                cyc += 2;
                p.r[2] = p.r[6];
                cur_pc = 0x8013B81C;
            }
            0x8013B7C4 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[19].wrapping_add(0xFFFFFFFF)) as u32;
                                p.r[6] = p.r[2] & 0xFF;
                let b_taken = p.r[6] == 0u32;
                cur_pc = if b_taken { 0x8013B814 } else { 0x8013B7D8 };
            }
            0x8013B7D8 => {
                cyc += 6;
                p.w8(p.r[19].wrapping_add(0xFFFFFFFF), 0u32 as u8);
                p.r[5] = p.r[20];
                p.r[4] = 0x80190000;
                p.r[4] = 0x801914F0;
                let b_taken = p.r[5] == 0u32;
                p.r[3] = 0x00000007;
                cur_pc = if b_taken { 0x8013B80C } else { 0x8013B7F0 };
            }
            0x8013B7F0 => {
                cyc += 1;
                p.r[7] = 0xFFFFFFFF;
                cur_pc = 0x8013B7F4;
            }
            0x8013B7F4 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[5], p.r[2] as u8);
                let b_taken = p.r[3] != p.r[7];
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8013B7F4 } else { 0x8013B80C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013B80C => {
                cyc += 2;
                p.r[2] = p.r[6];
                cur_pc = 0x8013B81C;
            }
            0x8013B814 => {
                cyc += 2;
                let b_taken = p.r[23] == 0u32;
                p.r[2] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8013B5F0; return; }
                cur_pc = 0x8013B81C;
            }
            0x8013B81C => {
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
            0x8013B84C => {
                cyc += 18;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAE9];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[21]);
                p.r[21] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[23]);
                p.r[23] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.r[16] = p.r[7];
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.r[19] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                cur_pc = if b_taken { 0x8013B8BC } else { 0x8013B894 };
            }
            0x8013B894 => {
                cyc += 10;
                p.r[2] = p.r[19] & 0xFF;
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80170000;
                p.r[1] = 0x80176BBC;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[5] = p.r32(p.r[1]);
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0678;
                p.r[31] = 0x8013B8BC;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x8013B8BC => {
                cyc += 9;
                p.r[2] = p.r[19] & 0xFF;
                p.r[3] = p.r[2] << 2;
                p.r[1] = 0x80170000;
                p.r[1] = 0x80176DDC;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1]);
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000000;
                cur_pc = if b_taken { 0x8013B924 } else { 0x8013B8E0 };
            }
            0x8013B8E0 => {
                cyc += 2;
                let b_taken = p.r[21] != 0u32;
                cur_pc = if b_taken { 0x8013B924 } else { 0x8013B8E8 };
            }
            0x8013B8E8 => {
                cyc += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAE9];
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = 0xFFFFFFFE;
                if b_taken { p.cycles = cyc; p.pc = 0x8013BC84; return; }
                cur_pc = 0x8013B8FC;
            }
            0x8013B8FC => {
                cyc += 8;
                p.r[1] = 0x80170000;
                p.r[1] = 0x80176BBC;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[5] = p.r32(p.r[1]);
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0680;
                p.r[31] = 0x8013B91C;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x8013B91C => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFE;
                p.cycles = cyc; p.pc = 0x8013BC84; return;
            }
            0x8013B924 => {
                cyc += 2;
                p.r[31] = 0x8013B92C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013B2F8; return;
            }
            0x8013B92C => {
                cyc += 4;
                p.r[3] = p.r[19] & 0xFF;
                p.r[2] = 0x00000002;
                let b_taken = p.r[3] != p.r[2];
                p.r[4] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8013B968; return; }
                cur_pc = 0x8013B93C;
            }
            0x8013B93C => {
                cyc += 1;
                p.r[3] = p.r[21];
                p.cycles = cyc; p.pc = 0x8013B940; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013b940(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013B940 => {
                cyc += 10;
                p.r[2] = p.r8(p.r[3]) as u32;
                                p.r[1] = 0x80170000;
                p.r[1] = 0x80176BB4;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1], p.r[2] as u8);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8013B940 } else { 0x8013B968 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013B968 => {
                cyc += 13;
                p.r[2] = 0x80170000;
                p.r[2] = 0x80176E74;
                p.w8_ram(0x5DB9D, 0, 0u32 as u8);
                p.r[2] = p.r[19] & 0xFF;
                p.r[4] = p.r[2] << 2;
                p.r[1] = 0x80170000;
                p.r[1] = 0x80176CDC;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r32(p.r[1]);
                p.r[3] = 0x80170000;
                p.r[3] = 0x80176CDC;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8013B9A4 } else { 0x8013B99C };
            }
            0x8013B99C => {
                cyc += 2;
                p.r[1] = 0x80170000;
                p.w8_ram(0x5DB9D, 8, 0u32 as u8);
                cur_pc = 0x8013B9A4;
            }
            0x8013B9A4 => {
                cyc += 10;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DB97];
                                p.w8(p.r[2], 0u32 as u8);
                p.r[2] = p.r[3].wrapping_add(0x00000100);
                p.r[3] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[3]);
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[4] = 0x00000000;
                cur_pc = if b_taken { 0x8013B9FC } else { 0x8013B9CC };
            }
            0x8013B9CC => {
                cyc += 2;
                p.r[6] = p.r[3];
                p.r[5] = p.r[21];
                cur_pc = 0x8013B9D4;
            }
            0x8013B9D4 => {
                cyc += 10;
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DB99];
                p.r[2] = p.r8(p.r[5]) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.w8(p.r[3], p.r[2] as u8);
                p.r[2] = p.r32(p.r[6]);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8013B9D4 } else { 0x8013B9FC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013B9FC => {
                cyc += 7;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DB98];
                p.r[1] = 0x80170000;
                p.w8_ram(0x5DAEE, 8, p.r[19] as u8);
                p.w8(p.r[2], p.r[19] as u8);
                let b_taken = p.r[16] != 0u32;
                p.r[2] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8013BC84; return; }
                cur_pc = 0x8013BA18;
            }
            0x8013BA18 => {
                cyc += 2;
                p.r[31] = 0x8013BA20;
                p.r[4] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x8014510C; return;
            }
            0x8013BA20 => {
                cyc += 14;
                p.r[2] = p.r[2].wrapping_add(0x000001E0);
                p.r[4] = 0x80170000;
                p.r[4] = 0x80176E74;
                p.r[1] = 0x80190000;
                p.w32_ram(0x64540, p.r[2]);
                p.r[1] = 0x80190000;
                p.w32_ram(0x64541, 0u32);
                p.r[3] = p.ram[0x5DB9D] & 0xFF;
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800D0690;
                p.r[1] = 0x80190000;
                p.w32_ram(0x64542, p.r[2]);
                let b_taken = p.r[3] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8013BBFC; return; }
                cur_pc = 0x8013BA58;
            }
            0x8013BA58 => {
                cyc += 4;
                p.r[20] = 0x80170000;
                p.r[20] = 0x80176C3C;
                p.r[18] = p.r[4];
                p.r[22] = p.r[4].wrapping_add(0x00000001);
                cur_pc = 0x8013BA68;
            }
            0x8013BA68 => {
                cyc += 2;
                p.r[31] = 0x8013BA70;
                p.r[4] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x8014510C; return;
            }
            0x8013BA70 => {
                cyc += 6;
                p.r[3] = 0x80190000;
                p.r[3] = p.ram[0x64540];
                                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x8013BAB0 } else { 0x8013BA88 };
            }
            0x8013BA88 => {
                cyc += 10;
                p.r[3] = 0x80190000;
                p.r[3] = p.ram[0x64541];
                                p.r[2] = p.r[3].wrapping_add(0x00000001);
                p.r[1] = 0x80190000;
                p.w32_ram(0x64541, p.r[2]);
                p.r[2] = 0x001E0000;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8013BB28 } else { 0x8013BAB0 };
            }
            0x8013BAB0 => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D05DC;
                p.r[31] = 0x8013BAC0;
                p.cycles = cyc; p.pc = 0x8013CF7C; return;
            }
            0x8013BAC0 => {
                cyc += 22;
                p.r[4] = p.r8(p.r[18]) as u32;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000001)) as u32;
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
                p.r[31] = 0x8013BB18;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x8013BB18 => {
                cyc += 2;
                p.r[31] = 0x8013BB20;
                p.cycles = cyc; p.pc = 0x8013BE4C; return;
            }
            0x8013BB20 => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x8013BB2C;
            }
            0x8013BB28 => {
                cyc += 1;
                p.r[2] = 0x00000000;
                cur_pc = 0x8013BB2C;
            }
            0x8013BB2C => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0xFFFFFFFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8013BC84; return; }
                cur_pc = 0x8013BB34;
            }
            0x8013BB34 => {
                cyc += 2;
                p.r[31] = 0x8013BB3C;
                p.cycles = cyc; p.pc = 0x80145444; return;
            }
            0x8013BB3C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8013BBEC; return; }
                cur_pc = 0x8013BB44;
            }
            0x8013BB44 => {
                cyc += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DB97];
                                p.r[2] = p.r8(p.r[2]) as u32;
                                p.r[17] = p.r[2] & 0x3;
                cur_pc = 0x8013BB5C;
            }
            0x8013BB5C => {
                cyc += 2;
                p.r[31] = 0x8013BB64;
                p.cycles = cyc; p.pc = 0x8013ADB4; return;
            }
            0x8013BB64 => {
                cyc += 3;
                p.r[16] = p.r[2];
                let b_taken = p.r[16] == 0u32;
                p.r[2] = p.r[16] & 0x4;
                p.cycles = cyc; p.pc = if b_taken { 0x8013BBDC } else { 0x8013BB70 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013bb70(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013BB70 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16] & 0x2;
                cur_pc = if b_taken { 0x8013BBA4 } else { 0x8013BB78 };
            }
            0x8013BB78 => {
                cyc += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAE7];
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8013BBA0 } else { 0x8013BB8C };
            }
            0x8013BB8C => {
                cyc += 5;
                p.r[4] = p.r8(p.r[22]) as u32;
                p.r[5] = 0x80190000;
                p.r[5] = 0x801914F0;
                let j_tgt = p.r[2];
                p.r[31] = 0x8013BBA0;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013BBA0 => {
                cyc += 1;
                p.r[2] = p.r[16] & 0x2;
                cur_pc = 0x8013BBA4;
            }
            0x8013BBA4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8013BB5C; return; }
                cur_pc = 0x8013BBAC;
            }
            0x8013BBAC => {
                cyc += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAE6];
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8013BB5C; return; }
                cur_pc = 0x8013BBC0;
            }
            0x8013BBC0 => {
                cyc += 5;
                p.r[4] = p.r8(p.r[18]) as u32;
                p.r[5] = 0x80190000;
                p.r[5] = 0x801914E8;
                let j_tgt = p.r[2];
                p.r[31] = 0x8013BBD4;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013BBD4 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8013BB5C; return;
            }
            0x8013BBDC => {
                cyc += 4;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DB97];
                                p.w8(p.r[2], p.r[17] as u8);
                cur_pc = 0x8013BBEC;
            }
            0x8013BBEC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18]) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8013BA68; return; }
                cur_pc = 0x8013BBFC;
            }
            0x8013BBFC => {
                cyc += 7;
                p.r[2] = 0x80170000;
                p.r[2] = 0x80176E74;
                p.r[2] = p.ram[0x5DB9D] & 0xFF;
                p.r[3] = 0x00000002;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[6] = p.r[23];
                cur_pc = if b_taken { 0x8013BC38 } else { 0x8013BC18 };
            }
            0x8013BC18 => {
                cyc += 4;
                p.r[3] = p.r[19] & 0xFF;
                p.r[2] = 0x0000000E;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x8013BC38 } else { 0x8013BC28 };
            }
            0x8013BC28 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[21]) as u32;
                                p.r[1] = 0x80170000;
                p.w8_ram(0x5DAEE, 0, p.r[2] as u8);
                cur_pc = 0x8013BC38;
            }
            0x8013BC38 => {
                cyc += 4;
                p.r[4] = 0x80190000;
                p.r[4] = 0x801914E8;
                let b_taken = p.r[6] == 0u32;
                cur_pc = if b_taken { 0x8013BC68 } else { 0x8013BC48 };
            }
            0x8013BC48 => {
                cyc += 2;
                p.r[3] = 0x00000007;
                p.r[5] = 0xFFFFFFFF;
                cur_pc = 0x8013BC50;
            }
            0x8013BC50 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[6], p.r[2] as u8);
                let b_taken = p.r[3] != p.r[5];
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8013BC50 } else { 0x8013BC68 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013BC68 => {
                cyc += 7;
                p.r[2] = 0x80170000;
                p.r[2] = 0x80176E74;
                p.r[2] = p.ram[0x5DB9D] & 0xFF;
                                p.r[2] = p.r[2] ^ 0x5;
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8013BC84;
            }
            0x8013BC84 => {
                cyc += 12;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000048));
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
            0x8013BCB4 => {
                cyc += 34;
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DB97];
                p.r[2] = 0x00000002;
                p.w8(p.r[3], p.r[2] as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DB99];
                p.r[2] = p.r8(p.r[4]) as u32;
                                p.w8(p.r[3], p.r[2] as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DB9A];
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[3], p.r[2] as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DB97];
                p.r[2] = 0x00000003;
                p.w8(p.r[3], p.r[2] as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DB98];
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000002)) as u32;
                                p.w8(p.r[3], p.r[2] as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DB99];
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000003)) as u32;
                                p.w8(p.r[3], p.r[2] as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DB9A];
                p.r[2] = 0x00000020;
                p.w8(p.r[3], p.r[2] as u8);
                let j_tgt = p.r[31];
                p.r[2] = 0x00000000;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013BD3C => {
                cyc += 11;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DBA8];
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DAEC];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                if b_taken { p.cycles = cyc; p.pc = 0x8013BE34; return; }
                cur_pc = 0x8013BD68;
            }
            0x8013BD68 => {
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
                if b_taken { p.cycles = cyc; p.pc = 0x8013BDD8; return; }
                cur_pc = 0x8013BD8C;
            }
            0x8013BD8C => {
                cyc += 1;
                p.r[2] = p.r[16] & 0xFF;
                cur_pc = 0x8013BD90;
            }
            0x8013BD90 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                if b_taken { p.cycles = cyc; p.pc = 0x8013BDA8; return; }
                cur_pc = 0x8013BD98;
            }
            0x8013BD98 => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0698;
                p.r[31] = 0x8013BDA8;
                p.cycles = cyc; p.pc = 0x8013CF7C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013bda8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013BDA8 => {
                cyc += 5;
                p.r[4] = 0x00000001;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[31] = 0x8013BDBC;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013B84C; return;
            }
            0x8013BDBC => {
                cyc += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAEA];
                                p.r[2] = p.r[2] & 0x10;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[16] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8013BD90; return; }
                cur_pc = 0x8013BDD4;
            }
            0x8013BDD4 => {
                cyc += 1;
                p.r[4] = 0x00000016;
                cur_pc = 0x8013BDD8;
            }
            0x8013BDD8 => {
                cyc += 5;
                p.r[5] = 0x80170000;
                p.r[5] = 0x80176EA4;
                p.r[6] = 0x00000000;
                p.r[31] = 0x8013BDEC;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013B84C; return;
            }
            0x8013BDEC => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000001;
                cur_pc = if b_taken { 0x8013BE1C } else { 0x8013BDF4 };
            }
            0x8013BDF4 => {
                cyc += 4;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[31] = 0x8013BE04;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8013B84C; return;
            }
            0x8013BE04 => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D06A8;
                p.r[31] = 0x8013BE14;
                p.cycles = cyc; p.pc = 0x8013CF7C; return;
            }
            0x8013BE14 => {
                cyc += 2;
                p.r[4] = 0x00000016;
                cur_pc = 0x8013BDD8;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013BE1C => {
                cyc += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DAEC];
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DAE6, p.r[17]);
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DBA8, p.r[2]);
                cur_pc = 0x8013BE34;
            }
            0x8013BE34 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013BE4C => {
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
                p.r[3] = 0x00000007;
                cur_pc = if b_taken { 0x8013BED0 } else { 0x8013BE7C };
            }
            0x8013BE7C => {
                cyc += 1;
                p.r[4] = 0x00000001;
                cur_pc = 0x8013BE80;
            }
            0x8013BE80 => {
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
                cur_pc = if b_taken { 0x8013BE80 } else { 0x8013BED0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013BED0 => {
                cyc += 25;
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
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013BF34 => {
                cyc += 7;
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DB9C];
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x000001B8)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                cur_pc = if b_taken { 0x8013BF70 } else { 0x8013BF50 };
            }
            0x8013BF50 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[3].wrapping_add(0x000001BA)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00003FFF;
                cur_pc = if b_taken { 0x8013BF74 } else { 0x8013BF60 };
            }
            0x8013BF60 => {
                cyc += 4;
                p.w16(p.r[3].wrapping_add(0x00000180), p.r[2] as u16);
                p.w16(p.r[3].wrapping_add(0x00000182), p.r[2] as u16);
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DB9C];
                cur_pc = 0x8013BF70;
            }
            0x8013BF70 => {
                cyc += 1;
                p.r[2] = 0x00003FFF;
                cur_pc = 0x8013BF74;
            }
            0x8013BF74 => {
                cyc += 45;
                p.w16(p.r[3].wrapping_add(0x000001B0), p.r[2] as u16);
                p.w16(p.r[3].wrapping_add(0x000001B2), p.r[2] as u16);
                p.r[2] = 0x0000C001;
                p.w16(p.r[3].wrapping_add(0x000001AA), p.r[2] as u16);
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DB97];
                p.r[2] = 0x00000080;
                p.w8(p.r[29].wrapping_add(0x00000002), p.r[2] as u8);
                p.w8(p.r[29], p.r[2] as u8);
                p.r[2] = 0x00000002;
                p.w8(p.r[29].wrapping_add(0x00000003), 0u32 as u8);
                p.w8(p.r[29].wrapping_add(0x00000001), 0u32 as u8);
                p.w8(p.r[3], p.r[2] as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DB99];
                p.r[2] = p.r8(p.r[29]) as u32;
                                p.w8(p.r[3], p.r[2] as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DB9A];
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[3], p.r[2] as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DB97];
                p.r[2] = 0x00000003;
                p.w8(p.r[3], p.r[2] as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DB98];
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000002)) as u32;
                                p.w8(p.r[3], p.r[2] as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DB99];
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000003)) as u32;
                                p.w8(p.r[3], p.r[2] as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DB9A];
                p.r[2] = 0x00000020;
                p.w8(p.r[3], p.r[2] as u8);
                p.r[2] = 0x00000000;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

