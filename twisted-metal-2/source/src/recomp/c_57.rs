// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8013F068 {
        if v_pc >= 0x8013E008 && v_pc <= 0x8013E26C { f_8013e008(p); return; }
        if v_pc >= 0x8013E274 && v_pc <= 0x8013E520 { f_8013e274(p); return; }
        if v_pc >= 0x8013E53C && v_pc <= 0x8013E7BC { f_8013e53c(p); return; }
        if v_pc >= 0x8013E7D4 && v_pc <= 0x8013EA00 { f_8013e7d4(p); return; }
        if v_pc >= 0x8013EAC0 && v_pc <= 0x8013ECF8 { f_8013eac0(p); return; }
        if v_pc >= 0x8013EDB8 && v_pc <= 0x8013EFA8 { f_8013edb8(p); return; }
    } else {
        if v_pc >= 0x8013F068 && v_pc <= 0x8013F358 { f_8013f068(p); return; }
        if v_pc >= 0x8013F360 && v_pc <= 0x8013F640 { f_8013f360(p); return; }
        if v_pc >= 0x8013F65C && v_pc <= 0x8013F8F0 { f_8013f65c(p); return; }
        if v_pc >= 0x8013F8FC && v_pc <= 0x8013FBC4 { f_8013f8fc(p); return; }
        if v_pc >= 0x8013FBD4 && v_pc <= 0x8013FDC0 { f_8013fbd4(p); return; }
        if v_pc >= 0x8013FDE8 && v_pc <= 0x8013FFEC { f_8013fde8(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_8013e008(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013E008 => {
                cyc += 1;
                p.r[4] = 0x01000000;
                cur_pc = 0x8013E00C;
            }
            0x8013E00C => {
                cyc += 5;
                p.r[2] = p.r32(p.r[3]);
                                p.r[2] = p.r[2] & p.r[4];
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8013E00C } else { 0x8013E020 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013E020 => {
                cyc += 21;
                p.r[2] = 0x80190000;
                p.r[2] = p.ram[0x64E43];
                p.r[3] = 0x00020000;
                p.r[4] = p.op_lwl(p.r[29].wrapping_add(0x0000002B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[29].wrapping_add(0x00000028), p.r[4]);
                                p.op_swl(p.r[2].wrapping_add(0x0000001F), p.r[4]);
                p.op_swr(p.r[2].wrapping_add(0x0000001C), p.r[4]);
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DBD7];
                p.r[3] = 0x00020843;
                p.w32(p.r[2], p.r[3]);
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DBD8];
                p.r[2] = 0x00001325;
                p.w32(p.r[3], p.r[2]);
                p.r[3] = 0x80200000;
                p.r[3] = p.ram[0x7EB17];
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x8013E0E4 } else { 0x8013E074 };
            }
            0x8013E074 => {
                cyc += 5;
                p.r[4] = 0x801B0000;
                p.r[4] = p.ram[0x6AE4E];
                                let b_taken = p.r[4] == 0u32;
                cur_pc = if b_taken { 0x8013E0E4 } else { 0x8013E088 };
            }
            0x8013E088 => {
                cyc += 7;
                p.r[3] = 0x80190000;
                p.r[3] = p.ram[0x64E43];
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000008)) as u32;
                                let b_taken = p.r[4] == p.r[2];
                cur_pc = if b_taken { 0x8013E0DC } else { 0x8013E0A4 };
            }
            0x8013E0A4 => {
                cyc += 6;
                p.w16(p.r[3], 0u32 as u16);
                p.r[2] = 0x80200000;
                p.r[2] = p.ram[0x7EB15];
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8013E6E0; return; }
                cur_pc = 0x8013E0BC;
            }
            0x8013E0BC => {
                cyc += 8;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CB72];
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CB72, p.r[2]);
                p.cycles = cyc; p.pc = 0x8013E6E0; return;
            }
            0x8013E0DC => {
                cyc += 2;
                p.r[1] = 0x80200000;
                p.w32_ram(0x7EB17, 0u32);
                cur_pc = 0x8013E0E4;
            }
            0x8013E0E4 => {
                cyc += 8;
                p.r[4] = 0x80190000;
                p.r[4] = p.ram[0x64E43];
                                p.r[2] = p.r16(p.r[4]) as u32;
                p.r[3] = 0x00000160;
                p.r[2] = p.r[2] & 0xFFFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x8013E120 } else { 0x8013E104 };
            }
            0x8013E104 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6CAC9];
                p.r[2] = p.r[2] >> 10;
                p.r[2] = p.r[2] & 0x1F;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x8013E168 } else { 0x8013E120 };
            }
            0x8013E120 => {
                cyc += 5;
                p.r[2] = 0x80200000;
                p.r[2] = p.ram[0x7EB15];
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8013E144 } else { 0x8013E134 };
            }
            0x8013E134 => {
                cyc += 4;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CB72, 0u32);
                cur_pc = 0x8013E148;
            }
            0x8013E144 => {
                cyc += 1;
                p.r[2] = p.r16(p.r[4]) as u32;
                cur_pc = 0x8013E148;
            }
            0x8013E148 => {
                cyc += 8;
                p.r[3] = 0x80190000;
                p.r[3] = p.ram[0x64E43];
                p.r[2] = 0x00000005;
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DBE5, p.r[2]);
                p.w16(p.r[3], 0u32 as u16);
                p.cycles = cyc; p.pc = 0x8013E6E0; return;
            }
            0x8013E168 => {
                cyc += 6;
                p.r[3] = 0x801B0000;
                p.r[3] = (p.ram[0x6AC16] as i16 as i32) as u32;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x8013E1A4 } else { 0x8013E180 };
            }
            0x8013E180 => {
                cyc += 5;
                p.r[3] = 0x801A0000;
                p.r[3] = p.ram[0x696C1];
                                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x8013E228 } else { 0x8013E194 };
            }
            0x8013E194 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000008)) as u32;
                                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x8013E228 } else { 0x8013E1A4 };
            }
            0x8013E1A4 => {
                cyc += 10;
                p.r[4] = 0x80200000;
                p.r[4] = p.ram[0x7E2AB];
                p.r[5] = 0x80200000;
                p.r[5] = p.ram[0x7E2AA];
                p.r[1] = 0x801A0000;
                p.w32_ram(0x696C1, 0u32);
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6AC16, 0, 0u32 as u16);
                p.r[31] = 0x8013E1CC;
                p.r[5] = p.r[5].wrapping_sub(p.r[4]);
                p.cycles = cyc; p.pc = 0x8013DC54; return;
            }
            0x8013E1CC => {
                cyc += 12;
                p.r[2] = 0x80200000;
                p.r[2] = p.ram[0x7E2AB];
                p.r[3] = 0x80190000;
                p.r[3] = p.ram[0x64E43];
                p.r[1] = 0x80200000;
                p.w32_ram(0x7E2AA, p.r[2]);
                p.w16(p.r[3], 0u32 as u16);
                p.r[2] = 0x80200000;
                p.r[2] = p.ram[0x7EB15];
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000006;
                cur_pc = if b_taken { 0x8013E218 } else { 0x8013E1FC };
            }
            0x8013E1FC => {
                cyc += 7;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CB72];
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CB72, p.r[2]);
                p.r[2] = 0x00000006;
                cur_pc = 0x8013E218;
            }
            0x8013E218 => {
                cyc += 4;
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DBE5, p.r[2]);
                p.cycles = cyc; p.pc = 0x8013E6E0; return;
            }
            0x8013E228 => {
                cyc += 7;
                p.r[3] = 0x80190000;
                p.r[3] = p.ram[0x64E43];
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000004)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000000A;
                if b_taken { p.cycles = cyc; p.pc = 0x8013E490; return; }
                cur_pc = 0x8013E244;
            }
            0x8013E244 => {
                cyc += 10;
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000008)) as u32;
                p.r[3] = 0x80200000;
                p.r[3] = p.ram[0x7EB16];
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6AC16, 0, 0u32 as u16);
                p.r[2] = p.r[2] & 0xFFFF;
                p.r[1] = 0x801A0000;
                p.w32_ram(0x696C1, p.r[2]);
                let b_taken = p.r[3] == 0u32;
                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x8013E31C; return; }
                cur_pc = 0x8013E26C;
            }
            0x8013E26C => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x8013E31C } else { 0x8013E274 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013e274(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013E274 => {
                cyc += 10;
                p.r[4] = 0x80200000;
                p.r[4] = p.ram[0x7E2AB];
                p.r[5] = 0x80200000;
                p.r[5] = p.ram[0x7E2AA];
                p.r[1] = 0x801A0000;
                p.w32_ram(0x696C1, 0u32);
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6AC16, 0, 0u32 as u16);
                p.r[31] = 0x8013E29C;
                p.r[5] = p.r[5].wrapping_sub(p.r[4]);
                p.cycles = cyc; p.pc = 0x8013DC54; return;
            }
            0x8013E29C => {
                cyc += 14;
                p.r[2] = 0x80200000;
                p.r[2] = p.ram[0x7E2AB];
                p.r[3] = 0x80190000;
                p.r[3] = p.ram[0x64E43];
                p.r[1] = 0x80200000;
                p.w32_ram(0x7E2AA, p.r[2]);
                p.w16(p.r[3], 0u32 as u16);
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6AE11];
                p.r[2] = 0x00000001;
                p.r[1] = 0x80200000;
                p.w32_ram(0x7EB17, p.r[2]);
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x8013E2DC } else { 0x8013E2D4 };
            }
            0x8013E2D4 => {
                cyc += 2;
                let j_tgt = p.r[3];
                p.r[31] = 0x8013E2DC;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013E2DC => {
                cyc += 5;
                p.r[2] = 0x80200000;
                p.r[2] = p.ram[0x7EB15];
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000007;
                cur_pc = if b_taken { 0x8013E30C } else { 0x8013E2F0 };
            }
            0x8013E2F0 => {
                cyc += 7;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CB72];
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CB72, p.r[2]);
                p.r[2] = 0x00000007;
                cur_pc = 0x8013E30C;
            }
            0x8013E30C => {
                cyc += 4;
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DBE5, p.r[2]);
                p.cycles = cyc; p.pc = 0x8013E6E0; return;
            }
            0x8013E31C => {
                cyc += 12;
                p.r[2] = 0x80200000;
                p.r[2] = p.ram[0x7EB4D];
                p.r[3] = 0x80200000;
                p.r[3] = p.ram[0x7E2AA];
                p.r[4] = 0x80190000;
                p.r[4] = p.ram[0x64E43];
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[3] = p.r16(p.r[4].wrapping_add(0x00000006)) as u32;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8013E478 } else { 0x8013E34C };
            }
            0x8013E34C => {
                cyc += 5;
                p.r[2] = 0x80200000;
                p.r[2] = p.ram[0x7EB16];
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8013E3C8 } else { 0x8013E360 };
            }
            0x8013E360 => {
                cyc += 8;
                p.w16(p.r[4], p.r[2] as u16);
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6AE11];
                p.r[2] = 0x00000001;
                p.r[1] = 0x80200000;
                p.w32_ram(0x7EB17, p.r[2]);
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x8013E388 } else { 0x8013E380 };
            }
            0x8013E380 => {
                cyc += 2;
                let j_tgt = p.r[3];
                p.r[31] = 0x8013E388;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013E388 => {
                cyc += 5;
                p.r[2] = 0x80200000;
                p.r[2] = p.ram[0x7EB15];
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000008;
                cur_pc = if b_taken { 0x8013E3B8 } else { 0x8013E39C };
            }
            0x8013E39C => {
                cyc += 7;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CB72];
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CB72, p.r[2]);
                p.r[2] = 0x00000008;
                cur_pc = 0x8013E3B8;
            }
            0x8013E3B8 => {
                cyc += 4;
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DBE5, p.r[2]);
                p.cycles = cyc; p.pc = 0x8013E6E0; return;
            }
            0x8013E3C8 => {
                cyc += 7;
                p.r[2] = 0x80200000;
                p.r[2] = p.ram[0x7EB19];
                                p.r[2] = (p.r16(p.r[2]) as i16 as i32) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8013E428 } else { 0x8013E3E4 };
            }
            0x8013E3E4 => {
                cyc += 6;
                p.w16(p.r[4], 0u32 as u16);
                p.r[2] = 0x80200000;
                p.r[2] = p.ram[0x7EB15];
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000009;
                cur_pc = if b_taken { 0x8013E418 } else { 0x8013E3FC };
            }
            0x8013E3FC => {
                cyc += 7;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CB72];
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CB72, p.r[2]);
                p.r[2] = 0x00000009;
                cur_pc = 0x8013E418;
            }
            0x8013E418 => {
                cyc += 4;
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DBE5, p.r[2]);
                p.cycles = cyc; p.pc = 0x8013E6E0; return;
            }
            0x8013E428 => {
                cyc += 8;
                p.w16(p.r[4], p.r[2] as u16);
                p.r[5] = 0x80200000;
                p.r[5] = p.ram[0x7EB19];
                p.r[4] = 0x80190000;
                p.r[4] = p.ram[0x64E43];
                p.r[3] = 0x00000000;
                p.r[1] = 0x80200000;
                p.w32_ram(0x7E2AA, 0u32);
                cur_pc = 0x8013E448;
            }
            0x8013E448 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[4]);
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.w32(p.r[5], p.r[2]);
                p.r[2] = if p.r[3] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8013E448 } else { 0x8013E464 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013E464 => {
                cyc += 5;
                p.r[2] = 0x80200000;
                p.r[2] = p.ram[0x7EB19];
                                p.r[1] = 0x80190000;
                p.w32_ram(0x64E43, p.r[2]);
                cur_pc = 0x8013E478;
            }
            0x8013E478 => {
                cyc += 6;
                p.r[2] = 0x80200000;
                p.r[2] = p.ram[0x7E2AA];
                                p.r[1] = 0x80200000;
                p.w32_ram(0x7E2AB, p.r[2]);
                p.r[2] = 0x0000000A;
                cur_pc = 0x8013E490;
            }
            0x8013E490 => {
                cyc += 25;
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DBE5, p.r[2]);
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6AC16] & 0xFFFF;
                p.r[3] = 0x80200000;
                p.r[3] = p.ram[0x7EB4D];
                p.r[4] = 0x80200000;
                p.r[4] = p.ram[0x7E2AA];
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6AC16, 0, p.r[2] as u16);
                p.r[2] = 0x80200000;
                p.r[2] = p.ram[0x7EB19];
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[4] << 6;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 5;
                p.r[4] = 0x801B0000;
                p.r[4] = p.ram[0x6AC17];
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[1] = 0x80200000;
                p.w32_ram(0x7EB18, p.r[3]);
                let b_taken = p.r[4] == 0u32;
                p.r[8] = 0x11000000;
                cur_pc = if b_taken { 0x8013E520 } else { 0x8013E4F4 };
            }
            0x8013E4F4 => {
                cyc += 11;
                p.r[3] = 0x00020000;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DBD7];
                p.r[3] = 0x00020943;
                p.w32(p.r[2], p.r[3]);
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DBD8];
                p.r[2] = 0x00001323;
                p.w32(p.r[3], p.r[2]);
                p.cycles = cyc; p.pc = 0x8013E53C; return;
            }
            0x8013E520 => {
                cyc += 7;
                p.r[3] = 0x21020000;
                p.r[3] = 0x21020843;
                p.r[8] = 0x11400000;
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DBD7];
                p.r[8] = 0x11400100;
                p.w32(p.r[2], p.r[3]);
                p.cycles = cyc; p.pc = 0x8013E53C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013e53c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013E53C => {
                cyc += 8;
                p.r[2] = 0x80190000;
                p.r[2] = p.ram[0x64E43];
                                p.r[3] = p.r16(p.r[2].wrapping_add(0x00000006)) as u32;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000004)) as u32;
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[2];
                p.r[3] = 0x00000001;
                cur_pc = if b_taken { 0x8013E604 } else { 0x8013E55C };
            }
            0x8013E55C => {
                cyc += 6;
                p.r[2] = 0x80200000;
                p.r[2] = p.ram[0x7EB15];
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CB43, p.r[3]);
                let b_taken = p.r[2] == 0u32;
                p.r[6] = 0x000001F8;
                cur_pc = if b_taken { 0x8013E5B8 } else { 0x8013E574 };
            }
            0x8013E574 => {
                cyc += 9;
                p.r[7] = 0x00000001;
                p.r[5] = 0x801B0000;
                p.r[5] = p.ram[0x6CB72];
                p.r[4] = 0x80200000;
                p.r[4] = p.ram[0x7EB18];
                p.r[5] = p.r[5] << 11;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[31] = 0x8013E598;
                p.r[5] = p.r[5].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x8013E6F0; return;
            }
            0x8013E598 => {
                cyc += 8;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CB72];
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CB72, p.r[2]);
                cur_pc = 0x8013E5DC;
            }
            0x8013E5B8 => {
                cyc += 9;
                p.r[4] = 0x00000003;
                p.r[6] = 0x00000000;
                p.r[5] = 0x80200000;
                p.r[5] = p.ram[0x7EB18];
                p.r[7] = 0x000001F8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.r[31] = 0x8013E5DC;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.cycles = cyc; p.pc = 0x8013E724; return;
            }
            0x8013E5DC => {
                cyc += 10;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6AE4D];
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6AC16, 0, 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.w32_ram(0x696C1, 0u32);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CAC9, p.r[2]);
                cur_pc = 0x8013E680;
            }
            0x8013E604 => {
                cyc += 5;
                p.r[2] = 0x80200000;
                p.r[2] = p.ram[0x7EB15];
                                let b_taken = p.r[2] == 0u32;
                p.r[6] = 0x000001F8;
                cur_pc = if b_taken { 0x8013E65C } else { 0x8013E618 };
            }
            0x8013E618 => {
                cyc += 9;
                p.r[7] = 0x00000000;
                p.r[5] = 0x801B0000;
                p.r[5] = p.ram[0x6CB72];
                p.r[4] = 0x80200000;
                p.r[4] = p.ram[0x7EB18];
                p.r[5] = p.r[5] << 11;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[31] = 0x8013E63C;
                p.r[5] = p.r[5].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x8013E6F0; return;
            }
            0x8013E63C => {
                cyc += 8;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CB72];
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CB72, p.r[2]);
                cur_pc = 0x8013E680;
            }
            0x8013E65C => {
                cyc += 9;
                p.r[4] = 0x00000003;
                p.r[6] = 0x00000000;
                p.r[5] = 0x80200000;
                p.r[5] = p.ram[0x7EB18];
                p.r[7] = 0x000001F8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.r[31] = 0x8013E680;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.cycles = cyc; p.pc = 0x8013E724; return;
            }
            0x8013E680 => {
                cyc += 17;
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DBD8];
                p.r[2] = 0x00001325;
                p.w32(p.r[3], p.r[2]);
                p.r[3] = 0x80190000;
                p.r[3] = p.ram[0x64E43];
                p.r[2] = 0x00000003;
                p.w16(p.r[3], p.r[2] as u16);
                p.r[2] = 0x80200000;
                p.r[2] = p.ram[0x7E2AA];
                p.r[3] = 0x80200000;
                p.r[3] = p.ram[0x7EB15];
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x80200000;
                p.w32_ram(0x7E2AA, p.r[2]);
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x8013E6E0 } else { 0x8013E6C4 };
            }
            0x8013E6C4 => {
                cyc += 5;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CB43];
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8013E6E0 } else { 0x8013E6D8 };
            }
            0x8013E6D8 => {
                cyc += 2;
                p.r[31] = 0x8013E6E0;
                p.cycles = cyc; p.pc = 0x8013DAA8; return;
            }
            0x8013E6E0 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013E6F0 => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                let b_taken = p.r[6] == 0u32;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x8013E718 } else { 0x8013E6FC };
            }
            0x8013E6FC => {
                cyc += 7;
                p.r[2] = p.r32(p.r[5]);
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.w32(p.r[4], p.r[2]);
                p.r[2] = if p.r[3] < p.r[6] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8013E6FC } else { 0x8013E718 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013E718 => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013E724 => {
                cyc += 23;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.r[19] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.r[20] = p.r[7];
                p.r[4] = 0x00000000;
                p.r[5] = p.r[16] << 4;
                p.r[2] = 0x01000000;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[1] = 0x1F800000;
                p.r[1] = p.r[5].wrapping_add(p.r[1]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00001088));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[17] = p.r8(p.r[29].wrapping_add(0x0000004C)) as u32;
                p.r[3] = p.r[3] & p.r[2];
                let b_taken = p.r[3] == 0u32;
                p.r[2] = p.r[17] & 0xFF;
                cur_pc = if b_taken { 0x8013E7B0 } else { 0x8013E780 };
            }
            0x8013E780 => {
                cyc += 2;
                p.r[6] = 0x00010000;
                p.r[3] = 0x01000000;
                cur_pc = 0x8013E788;
            }
            0x8013E788 => {
                cyc += 2;
                let b_taken = p.r[4] == p.r[6];
                if b_taken { p.cycles = cyc; p.pc = 0x8013E7D4; return; }
                cur_pc = 0x8013E790;
            }
            0x8013E790 => {
                cyc += 7;
                p.r[1] = 0x1F800000;
                p.r[1] = p.r[5].wrapping_add(p.r[1]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001088));
                                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8013E788 } else { 0x8013E7AC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013E7AC => {
                cyc += 1;
                p.r[2] = p.r[17] & 0xFF;
                cur_pc = 0x8013E7B0;
            }
            0x8013E7B0 => {
                cyc += 3;
                p.r[5] = 0x00000001;
                let b_taken = p.r[2] != p.r[5];
                p.r[2] = p.r[5] << (p.r[16] & 31);
                if b_taken { p.cycles = cyc; p.pc = 0x8013E7F8; return; }
                cur_pc = 0x8013E7BC;
            }
            0x8013E7BC => {
                cyc += 6;
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DBDA];
                                p.r[4] = p.r8(p.r[3].wrapping_add(0x00000002)) as u32;
                p.r[4] = p.r[4] | p.r[2];
                p.cycles = cyc; p.pc = 0x8013E810; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013e7d4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013E7D4 => {
                cyc += 7;
                p.r[1] = 0x1F800000;
                p.r[1] = p.r[5].wrapping_add(p.r[1]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00001088));
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0930;
                p.r[31] = 0x8013E7F0;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x8013E7F0 => {
                cyc += 2;
                p.r[2] = p.r[17] & 0xFF;
                p.cycles = cyc; p.pc = 0x8013E7B0; return;
            }
            0x8013E7F8 => {
                cyc += 6;
                p.r[3] = 0x80170000;
                p.r[3] = p.ram[0x5DBDA];
                                p.r[4] = p.r8(p.r[3].wrapping_add(0x00000002)) as u32;
                p.r[2] = !p.r[2];
                p.r[4] = p.r[4] & p.r[2];
                cur_pc = 0x8013E810;
            }
            0x8013E810 => {
                cyc += 40;
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[4] as u8);
                p.r[2] = 0x80170000;
                p.r[2] = p.ram[0x5DBDA];
                                p.r[2] = p.r32(p.r[2]);
                                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[6] = p.r[16] << 2;
                p.r[6] = p.r[6].wrapping_add(0x00000003);
                p.r[2] = 0x00000001;
                p.r[2] = p.r[2] << (p.r[6] & 31);
                p.r[5] = 0x1F800000;
                p.r[5] = 0x1F801080;
                p.r[4] = 0x80170000;
                p.r[4] = p.ram[0x5DBD9];
                p.r[3] = p.r[16] << 4;
                p.r[6] = p.r32(p.r[4]);
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[6] = p.r[6] | p.r[2];
                p.w32(p.r[4], p.r[6]);
                p.w32(p.r[3], p.r[18]);
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.r[2] = p.r[19] << 16;
                p.r[2] = p.r[2] | p.r[20];
                p.w32(p.r[3], p.r[2]);
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.w32(p.r[3], p.r[21]);
                p.r[2] = p.r32(p.r[3]);
                                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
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
            0x8013E8B0 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[4]);
                                p.w32(p.r[5], p.r[2]);
                p.r[2] = p.r[2] >> 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8013E954 } else { 0x8013E8CC };
            }
            0x8013E8CC => {
                cyc += 34;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.r[2] = p.r32(p.r[4]);
                                p.r[2] = p.r[2] >> 2;
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.r[3] = p.r16(p.r[4]) as u32;
                                p.w16(p.r[5].wrapping_add(0x00000010), p.r[3] as u16);
                p.r[3] = p.r16(p.r[4].wrapping_add(0x00000002)) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.w16(p.r[5].wrapping_add(0x00000012), p.r[3] as u16);
                p.r[3] = p.r16(p.r[4]) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000004);
                p.w16(p.r[5].wrapping_add(0x00000014), p.r[3] as u16);
                p.r[3] = p.r16(p.r[4].wrapping_add(0x00000002)) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.w32(p.r[5].wrapping_add(0x00000018), p.r[4]);
                p.w16(p.r[5].wrapping_add(0x00000016), p.r[3] as u16);
                p.r[3] = p.r16(p.r[2]) as u32;
                                p.w16(p.r[5].wrapping_add(0x00000004), p.r[3] as u16);
                p.r[3] = p.r16(p.r[2].wrapping_add(0x00000002)) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000004);
                p.w16(p.r[5].wrapping_add(0x00000006), p.r[3] as u16);
                p.r[3] = p.r16(p.r[2]) as u32;
                                p.w16(p.r[5].wrapping_add(0x00000008), p.r[3] as u16);
                p.r[3] = p.r16(p.r[2].wrapping_add(0x00000002)) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000004);
                p.w32(p.r[5].wrapping_add(0x0000000C), p.r[2]);
                p.w16(p.r[5].wrapping_add(0x0000000A), p.r[3] as u16);
                cur_pc = 0x8013E98C;
            }
            0x8013E954 => {
                cyc += 14;
                p.r[4] = p.r[4].wrapping_add(0x00000008);
                p.r[2] = p.r16(p.r[4]) as u32;
                                p.w16(p.r[5].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000002)) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.w16(p.r[5].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4]) as u32;
                                p.w16(p.r[5].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000002)) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.w32(p.r[5].wrapping_add(0x0000000C), p.r[4]);
                p.w16(p.r[5].wrapping_add(0x0000000A), p.r[2] as u16);
                cur_pc = 0x8013E98C;
            }
            0x8013E98C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013E994 => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[4] = (p.r16(p.r[16]) as i16 as i32) as u32;
                p.r[31] = 0x8013E9C4;
                p.r[21] = p.r[5];
                p.cycles = cyc; p.pc = 0x8013F33C; return;
            }
            0x8013E9C4 => {
                cyc += 3;
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[31] = 0x8013E9D0;
                p.r[20] = p.r[2];
                p.cycles = cyc; p.pc = 0x8013F33C; return;
            }
            0x8013E9D0 => {
                cyc += 3;
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[31] = 0x8013E9DC;
                p.r[19] = p.r[2];
                p.cycles = cyc; p.pc = 0x8013F33C; return;
            }
            0x8013E9DC => {
                cyc += 3;
                p.r[4] = (p.r16(p.r[16]) as i16 as i32) as u32;
                p.r[31] = 0x8013E9E8;
                p.r[17] = p.r[2];
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x8013E9E8 => {
                cyc += 3;
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[31] = 0x8013E9F4;
                p.r[18] = p.r[2];
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x8013E9F4 => {
                cyc += 3;
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[31] = 0x8013EA00;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x8013EA00 => {
                cyc += 48;
                p.op_mult(p.r[19], p.r[17]);
                p.r[13] = p.lo;
                p.op_mult(p.r[18], p.r[16]);
                p.r[4] = p.lo;
                p.r[4] = ((p.r[4] as i32) >> 12) as u32;
                p.op_mult(p.r[4], p.r[17]);
                p.r[7] = p.lo;
                p.op_mult(p.r[2], p.r[20]);
                p.r[11] = p.lo;
                p.op_mult(p.r[16], p.r[20]);
                p.r[3] = p.lo;
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.op_mult(p.r[3], p.r[17]);
                p.r[5] = p.lo;
                p.op_mult(p.r[18], p.r[2]);
                p.r[8] = p.lo;
                p.op_mult(p.r[2], p.r[19]);
                p.r[12] = p.lo;
                p.op_mult(p.r[4], p.r[2]);
                p.r[4] = p.lo;
                p.op_mult(p.r[20], p.r[17]);
                p.r[9] = p.lo;
                p.op_mult(p.r[3], p.r[2]);
                p.r[6] = p.lo;
                p.op_mult(p.r[18], p.r[17]);
                p.r[10] = p.lo;
                p.r[13] = ((p.r[13] as i32) >> 12) as u32;
                p.op_mult(p.r[18], p.r[19]);
                p.r[7] = ((p.r[7] as i32) >> 12) as u32;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                p.r[11] = ((p.r[11] as i32) >> 12) as u32;
                p.r[7] = p.r[7].wrapping_sub(p.r[11]);
                p.r[5] = ((p.r[5] as i32) >> 12) as u32;
                p.r[8] = ((p.r[8] as i32) >> 12) as u32;
                p.r[5] = p.r[5].wrapping_add(p.r[8]);
                p.r[12] = ((p.r[12] as i32) >> 12) as u32;
                p.r[4] = ((p.r[4] as i32) >> 12) as u32;
                p.r[2] = p.r[21];
                p.r[9] = ((p.r[9] as i32) >> 12) as u32;
                p.r[3] = p.lo;
                p.r[4] = p.r[4].wrapping_add(p.r[9]);
                p.w16(p.r[2].wrapping_add(0x0000000C), p.r[16] as u16);
                p.op_mult(p.r[20], p.r[19]);
                p.w16(p.r[2], p.r[13] as u16);
                p.w16(p.r[2].wrapping_add(0x00000002), p.r[7] as u16);
                p.w16(p.r[2].wrapping_add(0x00000004), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x00000006), p.r[12] as u16);
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[4] as u16);
                p.cycles = cyc; p.pc = 0x8013EAC0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013eac0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013EAC0 => {
                cyc += 19;
                p.r[6] = ((p.r[6] as i32) >> 12) as u32;
                p.r[10] = ((p.r[10] as i32) >> 12) as u32;
                p.r[6] = p.r[6].wrapping_sub(p.r[10]);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[6] as u16);
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.w16(p.r[2].wrapping_add(0x0000000E), p.r[3] as u16);
                p.r[3] = p.lo;
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.w16(p.r[2].wrapping_add(0x00000010), p.r[3] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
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
            0x8013EB0C => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[4] = (p.r16(p.r[16]) as i16 as i32) as u32;
                p.r[31] = 0x8013EB3C;
                p.r[21] = p.r[5];
                p.cycles = cyc; p.pc = 0x8013F33C; return;
            }
            0x8013EB3C => {
                cyc += 3;
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[31] = 0x8013EB48;
                p.r[19] = p.r[2];
                p.cycles = cyc; p.pc = 0x8013F33C; return;
            }
            0x8013EB48 => {
                cyc += 3;
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[31] = 0x8013EB54;
                p.r[20] = p.r[2];
                p.cycles = cyc; p.pc = 0x8013F33C; return;
            }
            0x8013EB54 => {
                cyc += 3;
                p.r[4] = (p.r16(p.r[16]) as i16 as i32) as u32;
                p.r[31] = 0x8013EB60;
                p.r[18] = p.r[2];
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x8013EB60 => {
                cyc += 3;
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[31] = 0x8013EB6C;
                p.r[17] = p.r[2];
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x8013EB6C => {
                cyc += 3;
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[31] = 0x8013EB78;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x8013EB78 => {
                cyc += 48;
                p.op_mult(p.r[18], p.r[20]);
                p.r[12] = p.lo;
                p.op_mult(p.r[2], p.r[19]);
                p.r[8] = p.lo;
                p.r[6] = 0u32.wrapping_sub(p.r[16]);
                p.op_mult(p.r[18], p.r[6]);
                p.r[3] = p.lo;
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.op_mult(p.r[3], p.r[17]);
                p.r[9] = p.lo;
                p.op_mult(p.r[2], p.r[17]);
                p.r[4] = p.lo;
                p.op_mult(p.r[3], p.r[19]);
                p.r[3] = p.lo;
                p.op_mult(p.r[2], p.r[20]);
                p.r[5] = p.lo;
                p.op_mult(p.r[18], p.r[19]);
                p.r[7] = p.lo;
                p.op_mult(p.r[2], p.r[6]);
                p.r[2] = p.lo;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.op_mult(p.r[2], p.r[17]);
                p.r[10] = p.lo;
                p.op_mult(p.r[18], p.r[17]);
                p.r[6] = p.lo;
                p.op_mult(p.r[2], p.r[19]);
                p.r[11] = p.lo;
                p.r[12] = ((p.r[12] as i32) >> 12) as u32;
                p.r[8] = ((p.r[8] as i32) >> 12) as u32;
                p.op_mult(p.r[20], p.r[17]);
                p.r[9] = ((p.r[9] as i32) >> 12) as u32;
                p.r[8] = p.r[8].wrapping_sub(p.r[9]);
                p.r[4] = ((p.r[4] as i32) >> 12) as u32;
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[5] = 0u32.wrapping_sub(p.r[5]);
                p.r[5] = ((p.r[5] as i32) >> 12) as u32;
                p.r[7] = ((p.r[7] as i32) >> 12) as u32;
                p.r[10] = ((p.r[10] as i32) >> 12) as u32;
                p.r[7] = p.r[7].wrapping_add(p.r[10]);
                p.r[2] = p.r[21];
                p.r[3] = p.lo;
                p.r[6] = ((p.r[6] as i32) >> 12) as u32;
                p.w16(p.r[2].wrapping_add(0x00000004), p.r[16] as u16);
                p.op_mult(p.r[20], p.r[19]);
                p.w16(p.r[2], p.r[12] as u16);
                p.w16(p.r[2].wrapping_add(0x00000006), p.r[8] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000C), p.r[4] as u16);
                cur_pc = 0x8013EC38;
            }
            0x8013EC38 => {
                cyc += 21;
                p.w16(p.r[2].wrapping_add(0x00000002), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[7] as u16);
                p.r[11] = ((p.r[11] as i32) >> 12) as u32;
                p.r[6] = p.r[6].wrapping_sub(p.r[11]);
                p.w16(p.r[2].wrapping_add(0x0000000E), p.r[6] as u16);
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[3] as u16);
                p.r[3] = p.lo;
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.w16(p.r[2].wrapping_add(0x00000010), p.r[3] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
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
            0x8013EC8C => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[4] = (p.r16(p.r[16]) as i16 as i32) as u32;
                p.r[31] = 0x8013ECBC;
                p.r[21] = p.r[5];
                p.cycles = cyc; p.pc = 0x8013F33C; return;
            }
            0x8013ECBC => {
                cyc += 3;
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[31] = 0x8013ECC8;
                p.r[20] = p.r[2];
                p.cycles = cyc; p.pc = 0x8013F33C; return;
            }
            0x8013ECC8 => {
                cyc += 3;
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[31] = 0x8013ECD4;
                p.r[19] = p.r[2];
                p.cycles = cyc; p.pc = 0x8013F33C; return;
            }
            0x8013ECD4 => {
                cyc += 3;
                p.r[4] = (p.r16(p.r[16]) as i16 as i32) as u32;
                p.r[31] = 0x8013ECE0;
                p.r[17] = p.r[2];
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x8013ECE0 => {
                cyc += 3;
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[31] = 0x8013ECEC;
                p.r[18] = p.r[2];
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x8013ECEC => {
                cyc += 3;
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[31] = 0x8013ECF8;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x8013ECF8 => {
                cyc += 48;
                p.op_mult(p.r[19], p.r[17]);
                p.r[7] = p.lo;
                p.op_mult(p.r[16], p.r[18]);
                p.r[4] = p.lo;
                p.r[4] = ((p.r[4] as i32) >> 12) as u32;
                p.op_mult(p.r[4], p.r[2]);
                p.r[9] = p.lo;
                p.op_mult(p.r[2], p.r[20]);
                p.r[11] = p.lo;
                p.op_mult(p.r[16], p.r[17]);
                p.r[13] = p.lo;
                p.op_mult(p.r[19], p.r[18]);
                p.r[3] = p.lo;
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[5] = p.lo;
                p.op_mult(p.r[19], p.r[2]);
                p.r[12] = p.lo;
                p.op_mult(p.r[4], p.r[17]);
                p.r[4] = p.lo;
                p.op_mult(p.r[17], p.r[20]);
                p.r[10] = p.lo;
                p.op_mult(p.r[16], p.r[2]);
                p.r[6] = p.lo;
                p.op_mult(p.r[3], p.r[17]);
                p.r[8] = p.lo;
                p.r[7] = ((p.r[7] as i32) >> 12) as u32;
                p.op_mult(p.r[16], p.r[20]);
                p.r[9] = ((p.r[9] as i32) >> 12) as u32;
                p.r[7] = p.r[7].wrapping_add(p.r[9]);
                p.r[11] = ((p.r[11] as i32) >> 12) as u32;
                p.r[18] = 0u32.wrapping_sub(p.r[18]);
                p.r[13] = ((p.r[13] as i32) >> 12) as u32;
                p.r[5] = ((p.r[5] as i32) >> 12) as u32;
                p.r[5] = p.r[5].wrapping_sub(p.r[13]);
                p.r[12] = ((p.r[12] as i32) >> 12) as u32;
                p.r[4] = ((p.r[4] as i32) >> 12) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[12]);
                p.r[2] = p.r[21];
                p.r[3] = p.lo;
                p.r[10] = ((p.r[10] as i32) >> 12) as u32;
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[18] as u16);
                p.op_mult(p.r[19], p.r[20]);
                p.w16(p.r[2], p.r[7] as u16);
                p.w16(p.r[2].wrapping_add(0x00000006), p.r[11] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000C), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x00000002), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[10] as u16);
                p.cycles = cyc; p.pc = 0x8013EDB8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013edb8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013EDB8 => {
                cyc += 19;
                p.r[6] = ((p.r[6] as i32) >> 12) as u32;
                p.r[8] = ((p.r[8] as i32) >> 12) as u32;
                p.r[6] = p.r[6].wrapping_add(p.r[8]);
                p.w16(p.r[2].wrapping_add(0x0000000E), p.r[6] as u16);
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.w16(p.r[2].wrapping_add(0x00000004), p.r[3] as u16);
                p.r[3] = p.lo;
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.w16(p.r[2].wrapping_add(0x00000010), p.r[3] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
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
            0x8013EE04 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[17] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.r[16] = p.r[4] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.r[31] = 0x8013EE28;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8013F33C; return;
            }
            0x8013EE28 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x8013EE34;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x8013EE34 => {
                cyc += 48;
                p.r[3] = (p.r16(p.r[17].wrapping_add(0x00000006)) as i16 as i32) as u32;
                                p.op_mult(p.r[16], p.r[3]);
                p.r[4] = p.lo;
                p.r[3] = (p.r16(p.r[17].wrapping_add(0x0000000C)) as i16 as i32) as u32;
                                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = p.lo;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[4] = ((p.r[4] as i32) >> 12) as u32;
                p.w16(p.r[29].wrapping_add(0x00000016), p.r[4] as u16);
                p.r[3] = (p.r16(p.r[17].wrapping_add(0x00000008)) as i16 as i32) as u32;
                                p.op_mult(p.r[16], p.r[3]);
                p.r[3] = p.lo;
                p.r[4] = (p.r16(p.r[17].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                                p.op_mult(p.r[2], p.r[4]);
                p.r[4] = p.lo;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.w16(p.r[29].wrapping_add(0x00000018), p.r[3] as u16);
                p.r[3] = (p.r16(p.r[17].wrapping_add(0x0000000A)) as i16 as i32) as u32;
                                p.op_mult(p.r[16], p.r[3]);
                p.r[3] = p.lo;
                p.r[4] = (p.r16(p.r[17].wrapping_add(0x00000010)) as i16 as i32) as u32;
                                p.op_mult(p.r[2], p.r[4]);
                p.r[4] = p.lo;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.w16(p.r[29].wrapping_add(0x0000001A), p.r[3] as u16);
                p.r[3] = (p.r16(p.r[17].wrapping_add(0x00000006)) as i16 as i32) as u32;
                                p.op_mult(p.r[2], p.r[3]);
                p.r[5] = p.lo;
                p.r[3] = (p.r16(p.r[17].wrapping_add(0x0000000C)) as i16 as i32) as u32;
                                p.op_mult(p.r[16], p.r[3]);
                p.r[7] = p.lo;
                p.r[3] = (p.r16(p.r[17].wrapping_add(0x00000008)) as i16 as i32) as u32;
                                p.op_mult(p.r[2], p.r[3]);
                p.r[4] = p.lo;
                p.r[3] = (p.r16(p.r[17].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                                p.op_mult(p.r[16], p.r[3]);
                cur_pc = 0x8013EEF4;
            }
            0x8013EEF4 => {
                cyc += 33;
                p.r[6] = p.lo;
                p.r[3] = (p.r16(p.r[17].wrapping_add(0x0000000A)) as i16 as i32) as u32;
                                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = p.lo;
                p.r[2] = (p.r16(p.r[17].wrapping_add(0x00000010)) as i16 as i32) as u32;
                                p.op_mult(p.r[16], p.r[2]);
                p.r[5] = p.r[5].wrapping_add(p.r[7]);
                p.r[5] = ((p.r[5] as i32) >> 12) as u32;
                p.w16(p.r[17].wrapping_add(0x0000000C), p.r[5] as u16);
                p.r[4] = p.r[4].wrapping_add(p.r[6]);
                p.r[4] = ((p.r[4] as i32) >> 12) as u32;
                p.w16(p.r[17].wrapping_add(0x0000000E), p.r[4] as u16);
                p.r[2] = p.lo;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.w16(p.r[17].wrapping_add(0x00000010), p.r[3] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000016)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000018)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[3] = p.r16(p.r[29].wrapping_add(0x0000001A)) as u32;
                p.r[2] = p.r[17];
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[3] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013EF78 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[17] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.r[16] = p.r[4] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.r[31] = 0x8013EF9C;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8013F33C; return;
            }
            0x8013EF9C => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x8013EFA8;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x8013EFA8 => {
                cyc += 48;
                p.r[3] = (p.r16(p.r[17]) as i16 as i32) as u32;
                                p.op_mult(p.r[16], p.r[3]);
                p.r[4] = p.lo;
                p.r[3] = (p.r16(p.r[17].wrapping_add(0x0000000C)) as i16 as i32) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = p.lo;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[4] = ((p.r[4] as i32) >> 12) as u32;
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[4] as u16);
                p.r[3] = (p.r16(p.r[17].wrapping_add(0x00000002)) as i16 as i32) as u32;
                                p.op_mult(p.r[16], p.r[3]);
                p.r[3] = p.lo;
                p.r[4] = (p.r16(p.r[17].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                                p.op_mult(p.r[2], p.r[4]);
                p.r[4] = p.lo;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.w16(p.r[29].wrapping_add(0x00000012), p.r[3] as u16);
                p.r[3] = (p.r16(p.r[17].wrapping_add(0x00000004)) as i16 as i32) as u32;
                                p.op_mult(p.r[16], p.r[3]);
                p.r[3] = p.lo;
                p.r[4] = (p.r16(p.r[17].wrapping_add(0x00000010)) as i16 as i32) as u32;
                                p.op_mult(p.r[2], p.r[4]);
                p.r[4] = p.lo;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[3] as u16);
                p.r[3] = (p.r16(p.r[17]) as i16 as i32) as u32;
                                p.op_mult(p.r[2], p.r[3]);
                p.r[5] = p.lo;
                p.r[3] = (p.r16(p.r[17].wrapping_add(0x0000000C)) as i16 as i32) as u32;
                                p.op_mult(p.r[16], p.r[3]);
                p.r[7] = p.lo;
                p.r[3] = (p.r16(p.r[17].wrapping_add(0x00000002)) as i16 as i32) as u32;
                                p.op_mult(p.r[2], p.r[3]);
                p.r[4] = p.lo;
                p.r[3] = (p.r16(p.r[17].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                                p.op_mult(p.r[16], p.r[3]);
                p.cycles = cyc; p.pc = 0x8013F068; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013f068(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013F068 => {
                cyc += 33;
                p.r[6] = p.lo;
                p.r[3] = (p.r16(p.r[17].wrapping_add(0x00000004)) as i16 as i32) as u32;
                                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = p.lo;
                p.r[2] = (p.r16(p.r[17].wrapping_add(0x00000010)) as i16 as i32) as u32;
                                p.op_mult(p.r[16], p.r[2]);
                p.r[5] = p.r[5].wrapping_add(p.r[7]);
                p.r[5] = ((p.r[5] as i32) >> 12) as u32;
                p.w16(p.r[17].wrapping_add(0x0000000C), p.r[5] as u16);
                p.r[4] = p.r[4].wrapping_add(p.r[6]);
                p.r[4] = ((p.r[4] as i32) >> 12) as u32;
                p.w16(p.r[17].wrapping_add(0x0000000E), p.r[4] as u16);
                p.r[2] = p.lo;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.w16(p.r[17].wrapping_add(0x00000010), p.r[3] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000010)) as u32;
                                p.w16(p.r[17], p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000012)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[3] = p.r16(p.r[29].wrapping_add(0x00000014)) as u32;
                p.r[2] = p.r[17];
                p.w16(p.r[2].wrapping_add(0x00000004), p.r[3] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013F0EC => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[17] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.r[16] = p.r[4] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.r[31] = 0x8013F110;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8013F33C; return;
            }
            0x8013F110 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x8013F11C;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x8013F11C => {
                cyc += 48;
                p.r[3] = (p.r16(p.r[17]) as i16 as i32) as u32;
                                p.op_mult(p.r[16], p.r[3]);
                p.r[4] = p.lo;
                p.r[3] = (p.r16(p.r[17].wrapping_add(0x00000006)) as i16 as i32) as u32;
                                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = p.lo;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[4] = ((p.r[4] as i32) >> 12) as u32;
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[4] as u16);
                p.r[3] = (p.r16(p.r[17].wrapping_add(0x00000002)) as i16 as i32) as u32;
                                p.op_mult(p.r[16], p.r[3]);
                p.r[3] = p.lo;
                p.r[4] = (p.r16(p.r[17].wrapping_add(0x00000008)) as i16 as i32) as u32;
                                p.op_mult(p.r[2], p.r[4]);
                p.r[4] = p.lo;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.w16(p.r[29].wrapping_add(0x00000012), p.r[3] as u16);
                p.r[3] = (p.r16(p.r[17].wrapping_add(0x00000004)) as i16 as i32) as u32;
                                p.op_mult(p.r[16], p.r[3]);
                p.r[3] = p.lo;
                p.r[4] = (p.r16(p.r[17].wrapping_add(0x0000000A)) as i16 as i32) as u32;
                                p.op_mult(p.r[2], p.r[4]);
                p.r[4] = p.lo;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[3] as u16);
                p.r[3] = (p.r16(p.r[17]) as i16 as i32) as u32;
                                p.op_mult(p.r[2], p.r[3]);
                p.r[5] = p.lo;
                p.r[3] = (p.r16(p.r[17].wrapping_add(0x00000006)) as i16 as i32) as u32;
                                p.op_mult(p.r[16], p.r[3]);
                p.r[7] = p.lo;
                p.r[3] = (p.r16(p.r[17].wrapping_add(0x00000002)) as i16 as i32) as u32;
                                p.op_mult(p.r[2], p.r[3]);
                p.r[4] = p.lo;
                p.r[3] = (p.r16(p.r[17].wrapping_add(0x00000008)) as i16 as i32) as u32;
                                p.op_mult(p.r[16], p.r[3]);
                cur_pc = 0x8013F1DC;
            }
            0x8013F1DC => {
                cyc += 33;
                p.r[6] = p.lo;
                p.r[3] = (p.r16(p.r[17].wrapping_add(0x00000004)) as i16 as i32) as u32;
                                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = p.lo;
                p.r[2] = (p.r16(p.r[17].wrapping_add(0x0000000A)) as i16 as i32) as u32;
                                p.op_mult(p.r[16], p.r[2]);
                p.r[5] = p.r[5].wrapping_add(p.r[7]);
                p.r[5] = ((p.r[5] as i32) >> 12) as u32;
                p.w16(p.r[17].wrapping_add(0x00000006), p.r[5] as u16);
                p.r[4] = p.r[4].wrapping_add(p.r[6]);
                p.r[4] = ((p.r[4] as i32) >> 12) as u32;
                p.w16(p.r[17].wrapping_add(0x00000008), p.r[4] as u16);
                p.r[2] = p.lo;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[3] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000010)) as u32;
                                p.w16(p.r[17], p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000012)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[3] = p.r16(p.r[29].wrapping_add(0x00000014)) as u32;
                p.r[2] = p.r[17];
                p.w16(p.r[2].wrapping_add(0x00000004), p.r[3] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013F260 => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                let b_taken = (p.r[4] as i32) < 0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                cur_pc = if b_taken { 0x8013F27C } else { 0x8013F26C };
            }
            0x8013F26C => {
                cyc += 2;
                p.r[31] = 0x8013F274;
                p.r[4] = p.r[4] & 0xFFF;
                p.cycles = cyc; p.pc = 0x8013F29C; return;
            }
            0x8013F274 => {
                cyc += 2;
                cur_pc = 0x8013F28C;
            }
            0x8013F27C => {
                cyc += 3;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.r[31] = 0x8013F288;
                p.r[4] = p.r[4] & 0xFFF;
                p.cycles = cyc; p.pc = 0x8013F29C; return;
            }
            0x8013F288 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8013F28C;
            }
            0x8013F28C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013F29C => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < 2049 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[4] as i32) < 1025 { 1 } else { 0 };
                cur_pc = if b_taken { 0x8013F2EC } else { 0x8013F2A8 };
            }
            0x8013F2A8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 1;
                cur_pc = if b_taken { 0x8013F2C8 } else { 0x8013F2B0 };
            }
            0x8013F2B0 => {
                cyc += 6;
                p.r[1] = 0x80170000;
                p.r[1] = 0x80176F9C;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r16(p.r[1]) as i16 as i32) as u32;
                cur_pc = 0x8013F334;
            }
            0x8013F2C8 => {
                cyc += 9;
                p.r[2] = 0x00000800;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 1;
                p.r[1] = 0x80170000;
                p.r[1] = 0x80176F9C;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r16(p.r[1]) as i16 as i32) as u32;
                cur_pc = 0x8013F334;
            }
            0x8013F2EC => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < 3073 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[4] << 1;
                cur_pc = if b_taken { 0x8013F31C } else { 0x8013F2F8 };
            }
            0x8013F2F8 => {
                cyc += 9;
                p.r[2] = 0x00001000;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 1;
                p.r[1] = 0x80170000;
                p.r[1] = 0x80176F9C;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r16(p.r[1]) as i16 as i32) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8013F334;
            }
            0x8013F31C => {
                cyc += 6;
                p.r[1] = 0x80170000;
                p.r[1] = 0x80175F9C;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r16(p.r[1]) as i16 as i32) as u32;
                                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8013F334;
            }
            0x8013F334 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013F33C => {
                cyc += 2;
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x8013F348 } else { 0x8013F344 };
            }
            0x8013F344 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x8013F348;
            }
            0x8013F348 => {
                cyc += 4;
                p.r[4] = p.r[4] & 0xFFF;
                p.r[2] = if (p.r[4] as i32) < 2049 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[4] as i32) < 1025 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x8013F39C; return; }
                cur_pc = 0x8013F358;
            }
            0x8013F358 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000400;
                p.cycles = cyc; p.pc = if b_taken { 0x8013F380 } else { 0x8013F360 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013f360(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013F360 => {
                cyc += 8;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 1;
                p.r[1] = 0x80170000;
                p.r[1] = 0x80176F9C;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r16(p.r[1]) as i16 as i32) as u32;
                cur_pc = 0x8013F3E4;
            }
            0x8013F380 => {
                cyc += 7;
                p.r[2] = p.r[4] << 1;
                p.r[1] = 0x80170000;
                p.r[1] = 0x8017679C;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r16(p.r[1]) as i16 as i32) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8013F3E4;
            }
            0x8013F39C => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < 3073 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000C00;
                cur_pc = if b_taken { 0x8013F3C4 } else { 0x8013F3A8 };
            }
            0x8013F3A8 => {
                cyc += 7;
                p.r[2] = p.r[4] << 1;
                p.r[1] = 0x80170000;
                p.r[1] = 0x8017579C;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r16(p.r[1]) as i16 as i32) as u32;
                cur_pc = 0x8013F3E4;
            }
            0x8013F3C4 => {
                cyc += 8;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 1;
                p.r[1] = 0x80170000;
                p.r[1] = 0x80176F9C;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r16(p.r[1]) as i16 as i32) as u32;
                                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8013F3E4;
            }
            0x8013F3E4 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013F3EC => {
                cyc += 48;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF28);
                p.w32(p.r[29].wrapping_add(0x000000D4), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x000000D0), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x000000CC), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x000000C8), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x000000C4), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x000000C0), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x000000BC), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x000000B8), p.r[16]);
                p.r[6] = p.r16(p.r[4]) as u32;
                                p.r[6] = p.r[6].wrapping_add(0xFFFFF000);
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[6] as u16);
                p.r[10] = p.r16(p.r[4].wrapping_add(0x00000002)) as u32;
                                p.w16(p.r[29].wrapping_add(0x00000012), p.r[10] as u16);
                p.r[8] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                                p.w16(p.r[29].wrapping_add(0x00000014), p.r[8] as u16);
                p.r[9] = p.r16(p.r[4].wrapping_add(0x00000006)) as u32;
                p.r[22] = p.r[5];
                p.w16(p.r[29].wrapping_add(0x00000016), p.r[9] as u16);
                p.r[5] = p.r16(p.r[4].wrapping_add(0x00000008)) as u32;
                                p.r[5] = p.r[5].wrapping_add(0xFFFFF000);
                p.w16(p.r[29].wrapping_add(0x00000018), p.r[5] as u16);
                p.r[7] = p.r16(p.r[4].wrapping_add(0x0000000A)) as u32;
                                p.w16(p.r[29].wrapping_add(0x0000001A), p.r[7] as u16);
                p.r[3] = p.r16(p.r[4].wrapping_add(0x0000000C)) as u32;
                                p.w16(p.r[29].wrapping_add(0x0000001C), p.r[3] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000000E)) as u32;
                p.r[5] = p.r[5] << 16;
                p.w16(p.r[29].wrapping_add(0x0000001E), p.r[2] as u16);
                p.r[15] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[15] = p.r[15].wrapping_add(0xFFFFF000);
                p.r[4] = p.r[15] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.op_mult(p.r[5], p.r[4]);
                p.r[7] = p.r[7] << 16;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.r[16] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[7], p.r[2]);
                p.r[21] = p.lo;
                cur_pc = 0x8013F4AC;
            }
            0x8013F4AC => {
                cyc += 57;
                p.r[9] = p.r[9] << 16;
                p.r[9] = ((p.r[9] as i32) >> 16) as u32;
                p.op_mult(p.r[9], p.r[4]);
                p.r[8] = p.r[8] << 16;
                p.r[8] = ((p.r[8] as i32) >> 16) as u32;
                p.r[14] = p.lo;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[8], p.r[3]);
                p.r[18] = p.lo;
                p.op_mult(p.r[9], p.r[2]);
                p.r[13] = p.lo;
                p.op_mult(p.r[5], p.r[3]);
                p.r[20] = p.lo;
                p.r[10] = p.r[10] << 16;
                p.r[10] = ((p.r[10] as i32) >> 16) as u32;
                p.op_mult(p.r[10], p.r[4]);
                p.r[11] = p.lo;
                p.op_mult(p.r[8], p.r[2]);
                p.r[19] = p.lo;
                p.r[6] = p.r[6] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.op_mult(p.r[6], p.r[4]);
                p.r[4] = p.lo;
                p.op_mult(p.r[6], p.r[2]);
                p.r[12] = p.lo;
                p.op_mult(p.r[10], p.r[3]);
                p.r[17] = p.lo;
                p.op_mult(p.r[6], p.r[7]);
                p.r[2] = p.lo;
                p.op_mult(p.r[8], p.r[9]);
                p.r[7] = p.lo;
                p.op_mult(p.r[6], p.r[5]);
                p.r[24] = p.r[29].wrapping_add(0x00000010);
                p.w16(p.r[29].wrapping_add(0x00000020), p.r[15] as u16);
                p.r[16] = p.r[16].wrapping_sub(p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[16]);
                p.r[14] = p.r[14].wrapping_sub(p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[14]);
                p.r[3] = p.lo;
                p.r[13] = p.r[13].wrapping_sub(p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[13]);
                p.op_mult(p.r[10], p.r[9]);
                p.r[11] = p.r[11].wrapping_sub(p.r[19]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[11]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[11]);
                p.r[4] = p.r[4].wrapping_sub(p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[4]);
                p.r[12] = p.r[12].wrapping_sub(p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[12]);
                p.r[8] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[2] = p.r[2].wrapping_sub(p.r[7]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[2]);
                p.r[2] = p.lo;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[3]);
                cur_pc = 0x8013F590;
            }
            0x8013F590 => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[5] = p.r[6];
                p.r[2] = p.r[5];
                cur_pc = 0x8013F59C;
            }
            0x8013F59C => {
                cyc += 6;
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[2].wrapping_add(p.r[24]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000020));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8013F5BC } else { 0x8013F5B4 };
            }
            0x8013F5B4 => {
                cyc += 2;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w32(p.r[3].wrapping_add(0x00000020), p.r[2]);
                cur_pc = 0x8013F5BC;
            }
            0x8013F5BC => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[5].wrapping_add(p.r[4]);
                cur_pc = if b_taken { 0x8013F59C } else { 0x8013F5C8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013F5C8 => {
                cyc += 4;
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[2] = if (p.r[8] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[6].wrapping_add(0x00000003);
                cur_pc = if b_taken { 0x8013F590 } else { 0x8013F5D8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013F5D8 => {
                cyc += 5;
                p.r[9] = 0x00000000;
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[8] = 0x00000000;
                p.r[10] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = 0x00000000;
                cur_pc = 0x8013F5EC;
            }
            0x8013F5EC => {
                cyc += 2;
                p.r[4] = 0x00000000;
                p.r[5] = p.r[6];
                cur_pc = 0x8013F5F4;
            }
            0x8013F5F4 => {
                cyc += 7;
                p.r[2] = p.r[5] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[10]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000020));
                                p.r[2] = if (p.r[7] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8013F618 } else { 0x8013F610 };
            }
            0x8013F610 => {
                cyc += 2;
                p.r[9] = p.r[5];
                p.r[7] = p.r[3];
                cur_pc = 0x8013F618;
            }
            0x8013F618 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8013F5F4 } else { 0x8013F624 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013F624 => {
                cyc += 4;
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[2] = if (p.r[8] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[6].wrapping_add(0x00000003);
                cur_pc = if b_taken { 0x8013F5EC } else { 0x8013F634 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013F634 => {
                cyc += 3;
                p.r[2] = if p.r[9] < 0x00000009 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[9] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x8013F6C0; return; }
                cur_pc = 0x8013F640;
            }
            0x8013F640 => {
                cyc += 7;
                p.r[1] = 0x800D0000;
                p.r[1] = 0x800D0948;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1]);
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013f65c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013F65C => {
                cyc += 8;
                p.r[2] = (p.r16(p.r[29].wrapping_add(0x00000010)) as i16 as i32) as u32;
                p.r[3] = (p.r16(p.r[29].wrapping_add(0x00000012)) as i16 as i32) as u32;
                p.r[4] = (p.r16(p.r[29].wrapping_add(0x00000014)) as i16 as i32) as u32;
                p.r[5] = (p.r16(p.r[29].wrapping_add(0x00000016)) as i16 as i32) as u32;
                p.r[6] = (p.r16(p.r[29].wrapping_add(0x00000018)) as i16 as i32) as u32;
                p.r[7] = (p.r16(p.r[29].wrapping_add(0x0000001A)) as i16 as i32) as u32;
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[2]);
                cur_pc = 0x8013F6AC;
            }
            0x8013F67C => {
                cyc += 5;
                p.r[2] = (p.r16(p.r[29].wrapping_add(0x00000010)) as i16 as i32) as u32;
                p.r[3] = (p.r16(p.r[29].wrapping_add(0x00000012)) as i16 as i32) as u32;
                p.r[4] = (p.r16(p.r[29].wrapping_add(0x00000014)) as i16 as i32) as u32;
                cur_pc = 0x8013F69C;
            }
            0x8013F690 => {
                cyc += 3;
                p.r[2] = (p.r16(p.r[29].wrapping_add(0x00000016)) as i16 as i32) as u32;
                p.r[3] = (p.r16(p.r[29].wrapping_add(0x00000018)) as i16 as i32) as u32;
                p.r[4] = (p.r16(p.r[29].wrapping_add(0x0000001A)) as i16 as i32) as u32;
                cur_pc = 0x8013F69C;
            }
            0x8013F69C => {
                cyc += 4;
                p.r[5] = (p.r16(p.r[29].wrapping_add(0x0000001C)) as i16 as i32) as u32;
                p.r[6] = (p.r16(p.r[29].wrapping_add(0x0000001E)) as i16 as i32) as u32;
                p.r[7] = (p.r16(p.r[29].wrapping_add(0x00000020)) as i16 as i32) as u32;
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[2]);
                cur_pc = 0x8013F6AC;
            }
            0x8013F6AC => {
                cyc += 5;
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[5]);
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[6]);
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[7]);
                cur_pc = 0x8013F6C0;
            }
            0x8013F6C0 => {
                cyc += 6;
                p.r[17] = p.r[29].wrapping_add(0x00000058);
                p.r[4] = p.r[17];
                p.r[5] = p.r[29].wrapping_add(0x00000068);
                p.r[16] = p.r[29].wrapping_add(0x00000078);
                p.r[31] = 0x8013F6D8;
                p.r[6] = p.r[16];
                p.cycles = cyc; p.pc = 0x801408B8; return;
            }
            0x8013F6D8 => {
                cyc += 4;
                p.r[4] = p.r[16];
                p.r[18] = p.r[29].wrapping_add(0x00000088);
                p.r[31] = 0x8013F6E8;
                p.r[5] = p.r[18];
                p.cycles = cyc; p.pc = 0x8013FE04; return;
            }
            0x8013F6E8 => {
                cyc += 10;
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000088)) as u32;
                p.r[4] = p.r[17];
                p.w16(p.r[22], p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x0000008C)) as u32;
                p.r[17] = p.r[29].wrapping_add(0x000000A8);
                p.w16(p.r[22].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000090)) as u32;
                p.r[5] = p.r[17];
                p.r[31] = 0x8013F710;
                p.w16(p.r[22].wrapping_add(0x0000000C), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x8013FE04; return;
            }
            0x8013F710 => {
                cyc += 10;
                p.r[2] = p.r16(p.r[29].wrapping_add(0x000000A8)) as u32;
                p.r[4] = p.r[18];
                p.w16(p.r[22].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x000000AC)) as u32;
                p.r[5] = p.r[17];
                p.w16(p.r[22].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x000000B0)) as u32;
                p.r[6] = p.r[16];
                p.r[31] = 0x8013F738;
                p.w16(p.r[22].wrapping_add(0x0000000E), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x801408B8; return;
            }
            0x8013F738 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x8013F744;
                p.r[5] = p.r[29].wrapping_add(0x00000098);
                p.cycles = cyc; p.pc = 0x8013FE04; return;
            }
            0x8013F744 => {
                cyc += 20;
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000098)) as u32;
                                p.w16(p.r[22].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x0000009C)) as u32;
                                p.w16(p.r[22].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x000000A0)) as u32;
                                p.w16(p.r[22].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x000000D4));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x000000D0));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x000000CC));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x000000C8));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x000000C4));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x000000C0));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x000000BC));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x000000B8));
                p.r[29] = p.r[29].wrapping_add(0x000000D8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013F794 => {
                cyc += 30;
                p.r[2] = (p.r16(p.r[4]) as i16 as i32) as u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = p.r[2].wrapping_add(0xFFFFF000);
                p.w32(p.r[29], p.r[2]);
                p.r[2] = (p.r16(p.r[4].wrapping_add(0x00000002)) as i16 as i32) as u32;
                                p.w32(p.r[29].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = (p.r16(p.r[4].wrapping_add(0x00000004)) as i16 as i32) as u32;
                                p.w32(p.r[29].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = (p.r16(p.r[4].wrapping_add(0x00000006)) as i16 as i32) as u32;
                                p.w32(p.r[29].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = (p.r16(p.r[4].wrapping_add(0x00000008)) as i16 as i32) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFF000);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = (p.r16(p.r[4].wrapping_add(0x0000000A)) as i16 as i32) as u32;
                                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = (p.r16(p.r[4].wrapping_add(0x0000000C)) as i16 as i32) as u32;
                p.r[5] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = (p.r16(p.r[4].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                p.r[7] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = (p.r16(p.r[4].wrapping_add(0x00000010)) as i16 as i32) as u32;
                p.r[6] = p.r[29];
                p.r[2] = p.r[2].wrapping_add(0xFFFFF000);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                cur_pc = 0x8013F80C;
            }
            0x8013F80C => {
                cyc += 2;
                p.r[4] = 0x00000000;
                p.r[3] = p.r[6];
                cur_pc = 0x8013F814;
            }
            0x8013F814 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[3]);
                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8013F830 } else { 0x8013F824 };
            }
            0x8013F824 => {
                cyc += 3;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w32(p.r[3], p.r[2]);
                p.r[2] = p.r32(p.r[3]);
                cur_pc = 0x8013F830;
            }
            0x8013F830 => {
                cyc += 5;
                                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[2] = if (p.r[4] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8013F814 } else { 0x8013F844 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013F844 => {
                cyc += 4;
                p.r[7] = p.r[7].wrapping_add(0x00000001);
                p.r[2] = if (p.r[7] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[6].wrapping_add(0x0000000C);
                cur_pc = if b_taken { 0x8013F80C } else { 0x8013F854 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8013F854 => {
                cyc += 4;
                p.r[2] = if (p.r[5] as i32) < 20 { 1 } else { 0 };
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013F864 => {
                cyc += 25;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.r[3] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                p.r[2] = (p.r16(p.r[3]) as i16 as i32) as u32;
                p.r[16] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = (p.r16(p.r[3].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = (p.r16(p.r[3].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[18] = p.r[29].wrapping_add(0x00000020);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = (p.r16(p.r[3].wrapping_add(0x00000006)) as i16 as i32) as u32;
                p.r[5] = p.r[18];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = (p.r16(p.r[3].wrapping_add(0x00000008)) as i16 as i32) as u32;
                p.r[17] = p.r[29].wrapping_add(0x00000030);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.r[2] = (p.r16(p.r[3].wrapping_add(0x0000000A)) as i16 as i32) as u32;
                p.r[6] = p.r[17];
                p.r[31] = 0x8013F8C8;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.cycles = cyc; p.pc = 0x801408B8; return;
            }
            0x8013F8C8 => {
                cyc += 4;
                p.r[4] = p.r[18];
                p.r[5] = p.r[17];
                p.r[31] = 0x8013F8D8;
                p.r[6] = p.r[29].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x801408B8; return;
            }
            0x8013F8D8 => {
                cyc += 3;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8013F8E4;
                p.r[5] = p.r[4];
                p.cycles = cyc; p.pc = 0x8013FE04; return;
            }
            0x8013F8E4 => {
                cyc += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x8013F8F0;
                p.r[5] = p.r[4];
                p.cycles = cyc; p.pc = 0x8013FE04; return;
            }
            0x8013F8F0 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x8013F8FC;
                p.r[5] = p.r[4];
                p.cycles = cyc; p.pc = 0x8013FE04; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013f8fc(p: &mut Psx) {
    match p.pc {
            0x8013F8FC => {
                p.cycles += 34;
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000010)) as u32;
                                p.w16(p.r[16], p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000014)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000018)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000020)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000024)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000028)) as u32;
                                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000030)) as u32;
                                p.w16(p.r[16].wrapping_add(0x0000000C), p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000034)) as u32;
                                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000038)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[29] = p.r[29].wrapping_add(0x00000050);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x8013F984 => {
                p.cycles += 25;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.r[3] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                p.r[2] = (p.r16(p.r[3].wrapping_add(0x00000006)) as i16 as i32) as u32;
                p.r[16] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = (p.r16(p.r[3].wrapping_add(0x00000008)) as i16 as i32) as u32;
                p.r[18] = p.r[29].wrapping_add(0x00000020);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.r[2] = (p.r16(p.r[3].wrapping_add(0x0000000A)) as i16 as i32) as u32;
                p.r[4] = p.r[18];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = (p.r16(p.r[3].wrapping_add(0x0000000C)) as i16 as i32) as u32;
                p.r[17] = p.r[29].wrapping_add(0x00000030);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = (p.r16(p.r[3].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                p.r[5] = p.r[17];
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[2]);
                p.r[2] = (p.r16(p.r[3].wrapping_add(0x00000010)) as i16 as i32) as u32;
                p.r[6] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8013F9E8;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.pc = 0x801408B8; return;
            }
            0x8013F9E8 => {
                p.cycles += 4;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[5] = p.r[18];
                p.r[31] = 0x8013F9F8;
                p.r[6] = p.r[17];
                p.pc = 0x801408B8; return;
            }
            0x8013F9F8 => {
                p.cycles += 3;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8013FA04;
                p.r[5] = p.r[4];
                p.pc = 0x8013FE04; return;
            }
            0x8013FA04 => {
                p.cycles += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x8013FA10;
                p.r[5] = p.r[4];
                p.pc = 0x8013FE04; return;
            }
            0x8013FA10 => {
                p.cycles += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x8013FA1C;
                p.r[5] = p.r[4];
                p.pc = 0x8013FE04; return;
            }
            0x8013FA1C => {
                p.cycles += 34;
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000010)) as u32;
                                p.w16(p.r[16], p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000014)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000018)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000020)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000024)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000028)) as u32;
                                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000030)) as u32;
                                p.w16(p.r[16].wrapping_add(0x0000000C), p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000034)) as u32;
                                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000038)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[29] = p.r[29].wrapping_add(0x00000050);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x8013FAA4 => {
                p.cycles += 25;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.r[3] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                p.r[2] = (p.r16(p.r[3].wrapping_add(0x0000000C)) as i16 as i32) as u32;
                p.r[17] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = (p.r16(p.r[3].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                p.r[18] = p.r[29].wrapping_add(0x00000030);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[2]);
                p.r[2] = (p.r16(p.r[3].wrapping_add(0x00000010)) as i16 as i32) as u32;
                p.r[4] = p.r[18];
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.r[2] = (p.r16(p.r[3]) as i16 as i32) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = (p.r16(p.r[3].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[16] = p.r[29].wrapping_add(0x00000020);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = (p.r16(p.r[3].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[6] = p.r[16];
                p.r[31] = 0x8013FB08;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x801408B8; return;
            }
            0x8013FB08 => {
                p.cycles += 4;
                p.r[4] = p.r[16];
                p.r[5] = p.r[18];
                p.r[31] = 0x8013FB18;
                p.r[6] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x801408B8; return;
            }
            0x8013FB18 => {
                p.cycles += 3;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8013FB24;
                p.r[5] = p.r[4];
                p.pc = 0x8013FE04; return;
            }
            0x8013FB24 => {
                p.cycles += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x8013FB30;
                p.r[5] = p.r[4];
                p.pc = 0x8013FE04; return;
            }
            0x8013FB30 => {
                p.cycles += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x8013FB3C;
                p.r[5] = p.r[4];
                p.pc = 0x8013FE04; return;
            }
            0x8013FB3C => {
                p.cycles += 34;
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000010)) as u32;
                                p.w16(p.r[17], p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000014)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000018)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000020)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000024)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000028)) as u32;
                                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000030)) as u32;
                                p.w16(p.r[17].wrapping_add(0x0000000C), p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000034)) as u32;
                                p.w16(p.r[17].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000038)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[29] = p.r[29].wrapping_add(0x00000050);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x8013FBC4 => {
                p.cycles += 4;
                p.r[1] = 0x80170000;
                p.w32_ram(0x5DDE8, p.r[31]);
                p.r[31] = 0x8013FBD4;
                p.pc = 0x80140F8C; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_8013fbd4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013FBD4 => {
                cyc += 28;
                p.r[31] = 0x80170000;
                p.r[31] = p.ram[0x5DDE8];
                                p.r[2] = p.cop0_read(12);
                p.r[3] = 0x40000000;
                p.r[2] = p.r[2] | p.r[3];
                p.cop0_write(12, p.r[2]);
                                p.r[8] = 0x00000155;
                p.gte.write_ctrl(29, p.r[8]);
                                p.r[8] = 0x00000100;
                p.gte.write_ctrl(30, p.r[8]);
                                p.r[8] = 0x000003E8;
                p.gte.write_ctrl(26, p.r[8]);
                                p.r[8] = 0xFFFFEF9E;
                p.gte.write_ctrl(27, p.r[8]);
                                p.r[8] = 0x01400000;
                p.gte.write_ctrl(28, p.r[8]);
                                p.gte.write_ctrl(24, 0u32);
                p.gte.write_ctrl(25, 0u32);
                                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013FC44 => {
                cyc += 7;
                p.gte.write_data(30, p.r[4]);
                                                p.r[2] = p.gte.read_data(31);
                p.r[1] = 0x00000020;
                let b_taken = p.r[2] == p.r[1];
                cur_pc = if b_taken { 0x8013FCC0 } else { 0x8013FC60 };
            }
            0x8013FC60 => {
                cyc += 9;
                p.r[8] = p.r[2] & 0x1;
                p.r[10] = 0xFFFFFFFE;
                p.r[10] = p.r[2] & p.r[10];
                p.r[9] = 0x0000001F;
                p.r[9] = p.r[9].wrapping_sub(p.r[10]);
                p.r[9] = ((p.r[9] as i32) >> 1) as u32;
                p.r[11] = p.r[10].wrapping_add(0xFFFFFFE8);
                let b_taken = (p.r[11] as i32) < 0;
                cur_pc = if b_taken { 0x8013FC8C } else { 0x8013FC84 };
            }
            0x8013FC84 => {
                cyc += 3;
                p.r[12] = p.r[4] << (p.r[11] & 31);
                let b_taken = 0u32 == 0u32;
                p.r[11] = 0x00000018;
                cur_pc = if b_taken { 0x8013FC98 } else { 0x8013FC90 };
            }
            0x8013FC8C => {
                cyc += 1;
                p.r[11] = 0x00000018;
                cur_pc = 0x8013FC90;
            }
            0x8013FC90 => {
                cyc += 2;
                p.r[11] = p.r[11].wrapping_sub(p.r[10]);
                p.r[12] = ((p.r[4] as i32) >> (p.r[11] & 31)) as u32;
                cur_pc = 0x8013FC98;
            }
            0x8013FC98 => {
                cyc += 10;
                p.r[12] = p.r[12].wrapping_add(0xFFFFFFC0);
                p.r[12] = p.r[12] << 1;
                p.r[13] = 0x80170000;
                p.r[13] = p.r[13].wrapping_add(p.r[12]);
                p.r[13] = (p.r16(p.r[13].wrapping_add(0x000077B0)) as i16 as i32) as u32;
                                p.r[13] = p.r[13] << (p.r[9] & 31);
                p.r[2] = p.r[13] >> 12;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013FCC0 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[2] = 0x00000000;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013FCC8 => {
                cyc += 7;
                p.gte.write_data(30, p.r[4]);
                                                p.r[2] = p.gte.read_data(31);
                p.r[1] = 0x00000020;
                let b_taken = p.r[2] == p.r[1];
                cur_pc = if b_taken { 0x8013FD54 } else { 0x8013FCE4 };
            }
            0x8013FCE4 => {
                cyc += 9;
                p.r[8] = p.r[2] & 0x1;
                p.r[10] = 0xFFFFFFFE;
                p.r[10] = p.r[2] & p.r[10];
                p.r[9] = 0x00000013;
                p.r[9] = p.r[9].wrapping_sub(p.r[10]);
                p.r[9] = ((p.r[9] as i32) >> 1) as u32;
                p.r[11] = p.r[10].wrapping_add(0xFFFFFFE8);
                let b_taken = (p.r[11] as i32) < 0;
                cur_pc = if b_taken { 0x8013FD10 } else { 0x8013FD08 };
            }
            0x8013FD08 => {
                cyc += 3;
                p.r[12] = p.r[4] << (p.r[11] & 31);
                let b_taken = 0u32 == 0u32;
                p.r[11] = 0x00000018;
                cur_pc = if b_taken { 0x8013FD1C } else { 0x8013FD14 };
            }
            0x8013FD10 => {
                cyc += 1;
                p.r[11] = 0x00000018;
                cur_pc = 0x8013FD14;
            }
            0x8013FD14 => {
                cyc += 2;
                p.r[11] = p.r[11].wrapping_sub(p.r[10]);
                p.r[12] = ((p.r[4] as i32) >> (p.r[11] & 31)) as u32;
                cur_pc = 0x8013FD1C;
            }
            0x8013FD1C => {
                cyc += 8;
                p.r[12] = p.r[12].wrapping_add(0xFFFFFFC0);
                p.r[12] = p.r[12] << 1;
                p.r[13] = 0x80170000;
                p.r[13] = p.r[13].wrapping_add(p.r[12]);
                p.r[13] = (p.r16(p.r[13].wrapping_add(0x000077B0)) as i16 as i32) as u32;
                                let b_taken = (p.r[9] as i32) < 0;
                cur_pc = if b_taken { 0x8013FD48 } else { 0x8013FD3C };
            }
            0x8013FD3C => {
                cyc += 3;
                p.r[2] = p.r[13] << (p.r[9] & 31);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013FD48 => {
                cyc += 3;
                p.r[9] = 0u32.wrapping_sub(p.r[9]);
                let j_tgt = p.r[31];
                p.r[2] = p.r[13] >> (p.r[9] & 31);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013FD54 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[2] = 0x00000000;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013FD64 => {
                cyc += 7;
                p.gte.write_data(30, p.r[4]);
                                                p.r[2] = p.gte.read_data(31);
                p.r[1] = 0x00000020;
                let b_taken = p.r[2] == p.r[1];
                if b_taken { p.cycles = cyc; p.pc = 0x8013FDE8; return; }
                cur_pc = 0x8013FD80;
            }
            0x8013FD80 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8013FDE8; return; }
                cur_pc = 0x8013FD88;
            }
            0x8013FD88 => {
                cyc += 9;
                p.r[8] = p.r[2] & 0x1;
                p.r[10] = 0xFFFFFFFE;
                p.r[10] = p.r[2] & p.r[10];
                p.r[9] = 0x0000001F;
                p.r[9] = p.r[9].wrapping_sub(p.r[10]);
                p.r[9] = ((p.r[9] as i32) >> 1) as u32;
                p.r[11] = p.r[10].wrapping_add(0xFFFFFFE8);
                let b_taken = (p.r[11] as i32) < 0;
                cur_pc = if b_taken { 0x8013FDB4 } else { 0x8013FDAC };
            }
            0x8013FDAC => {
                cyc += 3;
                p.r[12] = p.r[4] << (p.r[11] & 31);
                let b_taken = 0u32 == 0u32;
                p.r[11] = 0x00000018;
                cur_pc = if b_taken { 0x8013FDC0 } else { 0x8013FDB8 };
            }
            0x8013FDB4 => {
                cyc += 1;
                p.r[11] = 0x00000018;
                cur_pc = 0x8013FDB8;
            }
            0x8013FDB8 => {
                cyc += 2;
                p.r[11] = p.r[11].wrapping_sub(p.r[10]);
                p.r[12] = ((p.r[4] as i32) >> (p.r[11] & 31)) as u32;
                cur_pc = 0x8013FDC0;
            }
            0x8013FDC0 => {
                cyc += 10;
                p.r[12] = p.r[12].wrapping_add(0xFFFFFFC0);
                p.r[12] = p.r[12] << 1;
                p.r[13] = 0x80170000;
                p.r[13] = p.r[13].wrapping_add(p.r[12]);
                p.r[13] = (p.r16(p.r[13].wrapping_add(0x00007944)) as i16 as i32) as u32;
                p.w32(p.r[6], p.r[9]);
                p.w32(p.r[5], p.r[13]);
                p.r[2] = 0x00000001;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013fde8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013FDE8 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[2] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013FDF0 => {
                cyc += 5;
                p.r[8] = p.r32(p.r[4]);
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x00000008));
                let b_taken = 0u32 == 0u32;
                p.r[7] = p.r[31];
                cur_pc = if b_taken { 0x8013FE44 } else { 0x8013FE04 };
            }
            0x8013FE04 => {
                cyc += 6;
                p.r[8] = p.r32(p.r[4]);
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[7] = p.r[31];
                p.r[31] = 0x8013FE1C;
                p.cycles = cyc; p.pc = 0x8013FE60; return;
            }
            0x8013FE1C => {
                cyc += 5;
                p.r[31] = p.r[7];
                p.w32(p.r[5], p.r[8]);
                p.w32(p.r[5].wrapping_add(0x00000004), p.r[9]);
                let j_tgt = p.r[31];
                p.w32(p.r[5].wrapping_add(0x00000008), p.r[10]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013FE30 => {
                cyc += 5;
                p.r[8] = (p.r16(p.r[4]) as i16 as i32) as u32;
                p.r[9] = (p.r16(p.r[4].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[10] = (p.r16(p.r[4].wrapping_add(0x00000004)) as i16 as i32) as u32;
                                p.r[7] = p.r[31];
                cur_pc = 0x8013FE44;
            }
            0x8013FE44 => {
                cyc += 2;
                p.r[31] = 0x8013FE4C;
                p.cycles = cyc; p.pc = 0x8013FE60; return;
            }
            0x8013FE4C => {
                cyc += 5;
                p.r[31] = p.r[7];
                p.w16(p.r[5], p.r[8] as u16);
                p.w16(p.r[5].wrapping_add(0x00000002), p.r[9] as u16);
                let j_tgt = p.r[31];
                p.w16(p.r[5].wrapping_add(0x00000004), p.r[10] as u16);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013FE60 => {
                cyc += 21;
                p.gte.write_data(9, p.r[8]);
                p.gte.write_data(10, p.r[9]);
                p.gte.write_data(11, p.r[10]);
                                p.gte.execute(0x4AA00428);
                p.r[11] = p.gte.read_data(25);
                p.r[12] = p.gte.read_data(26);
                p.r[13] = p.gte.read_data(27);
                p.r[11] = p.r[11].wrapping_add(p.r[12]);
                p.r[2] = p.r[11].wrapping_add(p.r[13]);
                p.gte.write_data(30, p.r[2]);
                                                p.r[3] = p.gte.read_data(31);
                p.r[1] = 0xFFFFFFFE;
                p.r[3] = p.r[3] & p.r[1];
                p.r[14] = 0x0000001F;
                p.r[14] = p.r[14].wrapping_sub(p.r[3]);
                p.r[11] = p.r[3].wrapping_add(0xFFFFFFE8);
                let b_taken = (p.r[11] as i32) < 0;
                p.r[14] = ((p.r[14] as i32) >> 1) as u32;
                cur_pc = if b_taken { 0x8013FEBC } else { 0x8013FEB4 };
            }
            0x8013FEB4 => {
                cyc += 2;
                let b_taken = 0u32 == 0u32;
                p.r[12] = p.r[2] << (p.r[11] & 31);
                cur_pc = if b_taken { 0x8013FEC8 } else { 0x8013FEBC };
            }
            0x8013FEBC => {
                cyc += 3;
                p.r[11] = 0x00000018;
                p.r[11] = p.r[11].wrapping_sub(p.r[3]);
                p.r[12] = ((p.r[2] as i32) >> (p.r[11] & 31)) as u32;
                cur_pc = 0x8013FEC8;
            }
            0x8013FEC8 => {
                cyc += 21;
                p.r[12] = p.r[12].wrapping_add(0xFFFFFFC0);
                p.r[12] = p.r[12] << 1;
                p.r[13] = 0x80170000;
                p.r[13] = p.r[13].wrapping_add(p.r[12]);
                p.r[13] = (p.r16(p.r[13].wrapping_add(0x00007944)) as i16 as i32) as u32;
                                p.gte.write_data(8, p.r[13]);
                p.gte.write_data(9, p.r[8]);
                p.gte.write_data(10, p.r[9]);
                p.gte.write_data(11, p.r[10]);
                                                p.gte.execute(0x4B90003D);
                p.r[8] = p.gte.read_data(25);
                p.r[9] = p.gte.read_data(26);
                p.r[10] = p.gte.read_data(27);
                p.r[8] = ((p.r[8] as i32) >> (p.r[14] & 31)) as u32;
                p.r[9] = ((p.r[9] as i32) >> (p.r[14] & 31)) as u32;
                p.r[10] = ((p.r[10] as i32) >> (p.r[14] & 31)) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013FF1C => {
                cyc += 37;
                p.r[8] = (p.r16(p.r[4]) as i16 as i32) as u32;
                p.r[9] = (p.r16(p.r[4].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[10] = (p.r16(p.r[4].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[11] = (p.r16(p.r[4].wrapping_add(0x00000006)) as i16 as i32) as u32;
                p.r[12] = (p.r16(p.r[4].wrapping_add(0x00000008)) as i16 as i32) as u32;
                p.r[13] = (p.r16(p.r[4].wrapping_add(0x0000000A)) as i16 as i32) as u32;
                p.r[2] = p.gte.read_ctrl(0);
                p.r[3] = p.gte.read_ctrl(2);
                p.r[6] = p.gte.read_ctrl(4);
                p.gte.write_ctrl(0, p.r[8]);
                p.gte.write_ctrl(2, p.r[9]);
                p.gte.write_ctrl(4, p.r[10]);
                p.gte.write_data(11, p.r[13]);
                p.gte.write_data(9, p.r[11]);
                p.gte.write_data(10, p.r[12]);
                                p.gte.execute(0x4B78000C);
                p.r[15] = p.gte.read_data(25);
                p.r[24] = p.gte.read_data(26);
                p.r[25] = p.gte.read_data(27);
                p.gte.write_ctrl(0, p.r[11]);
                p.gte.write_ctrl(2, p.r[12]);
                p.gte.write_ctrl(4, p.r[13]);
                                p.gte.execute(0x4B78000C);
                p.gte.write_data(0, p.r[11]);
                p.gte.write_data(1, p.r[12]);
                p.gte.write_data(2, p.r[13]);
                p.r[8] = p.gte.read_data(25);
                p.r[9] = p.gte.read_data(26);
                p.r[10] = p.gte.read_data(27);
                p.gte.write_ctrl(0, p.r[2]);
                p.gte.write_ctrl(2, p.r[3]);
                p.gte.write_ctrl(4, p.r[6]);
                p.r[7] = p.r[31];
                p.r[31] = 0x8013FFB0;
                p.cycles = cyc; p.pc = 0x8013FE60; return;
            }
            0x8013FFB0 => {
                cyc += 8;
                p.w16(p.r[5], p.r[8] as u16);
                p.w16(p.r[5].wrapping_add(0x00000002), p.r[9] as u16);
                p.w16(p.r[5].wrapping_add(0x00000004), p.r[10] as u16);
                p.r[8] = p.gte.read_data(0);
                p.r[9] = p.gte.read_data(1);
                p.r[10] = p.gte.read_data(2);
                p.r[31] = 0x8013FFD0;
                p.cycles = cyc; p.pc = 0x8013FE60; return;
            }
            0x8013FFD0 => {
                cyc += 7;
                p.w16(p.r[5].wrapping_add(0x00000006), p.r[8] as u16);
                p.w16(p.r[5].wrapping_add(0x00000008), p.r[9] as u16);
                p.w16(p.r[5].wrapping_add(0x0000000A), p.r[10] as u16);
                p.r[8] = p.r[15];
                p.r[9] = p.r[24];
                p.r[31] = 0x8013FFEC;
                p.r[10] = p.r[25];
                p.cycles = cyc; p.pc = 0x8013FE60; return;
            }
            0x8013FFEC => {
                cyc += 5;
                p.r[31] = p.r[7];
                p.w16(p.r[5].wrapping_add(0x0000000C), p.r[8] as u16);
                p.w16(p.r[5].wrapping_add(0x0000000E), p.r[9] as u16);
                let j_tgt = p.r[31];
                p.w16(p.r[5].wrapping_add(0x00000010), p.r[10] as u16);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

