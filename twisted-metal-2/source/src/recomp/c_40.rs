// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8011CFF0 {
        if v_pc < 0x8011C6B4 {
            if v_pc >= 0x8011C008 && v_pc <= 0x8011C158 { f_8011c008(p); return; }
            if v_pc >= 0x8011C16C && v_pc <= 0x8011C31C { f_8011c16c(p); return; }
            if v_pc >= 0x8011C334 && v_pc <= 0x8011C578 { f_8011c334(p); return; }
            if v_pc >= 0x8011C580 && v_pc <= 0x8011C698 { f_8011c580(p); return; }
        } else {
            if v_pc >= 0x8011C6B4 && v_pc <= 0x8011C80C { f_8011c6b4(p); return; }
            if v_pc >= 0x8011C81C && v_pc <= 0x8011C95C { f_8011c81c(p); return; }
            if v_pc >= 0x8011C964 && v_pc <= 0x8011CBE4 { f_8011c964(p); return; }
            if v_pc >= 0x8011CC18 && v_pc <= 0x8011CDA0 { f_8011cc18(p); return; }
            if v_pc >= 0x8011CDA4 && v_pc <= 0x8011CFD0 { f_8011cda4(p); return; }
        }
    } else {
        if v_pc < 0x8011D9A8 {
            if v_pc >= 0x8011CFF0 && v_pc <= 0x8011D1C0 { f_8011cff0(p); return; }
            if v_pc >= 0x8011D1CC && v_pc <= 0x8011D36C { f_8011d1cc(p); return; }
            if v_pc >= 0x8011D378 && v_pc <= 0x8011D5E4 { f_8011d378(p); return; }
            if v_pc >= 0x8011D5F4 && v_pc <= 0x8011D878 { f_8011d5f4(p); return; }
            if v_pc >= 0x8011D880 && v_pc <= 0x8011D9A0 { f_8011d880(p); return; }
        } else {
            if v_pc >= 0x8011D9A8 && v_pc <= 0x8011DBB0 { f_8011d9a8(p); return; }
            if v_pc >= 0x8011DBE0 && v_pc <= 0x8011DD0C { f_8011dbe0(p); return; }
            if v_pc >= 0x8011DD14 && v_pc <= 0x8011DE54 { f_8011dd14(p); return; }
            if v_pc >= 0x8011DE5C && v_pc <= 0x8011DF2C { f_8011de5c(p); return; }
            if v_pc >= 0x8011DF34 && v_pc <= 0x8011DFF8 { f_8011df34(p); return; }
        }
    }
    p.on_uncompiled();
}

pub fn f_8011c008(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011C008 => {
                cyc += 3;
                p.r[4] = 0x00000019;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                cur_pc = 0x8011C014;
            }
            0x8011C014 => {
                cyc += 1;
                p.r[7] = 0x0000002F;
                cur_pc = 0x8011C018;
            }
            0x8011C018 => {
                cyc += 2;
                p.r[31] = 0x8011C020;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x8011C020 => {
                cyc += 3;
                p.r[4] = 0x00000009;
                p.r[31] = 0x8011C02C;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3304; return;
            }
            0x8011C02C => {
                cyc += 3;
                p.r[2] = 0x000000A0;
                let b_taken = p.r[19] != p.r[2];
                cur_pc = if b_taken { 0x8011C040 } else { 0x8011C038 };
            }
            0x8011C038 => {
                cyc += 2;
                p.r[31] = 0x8011C040;
                p.r[4] = 0x00000035;
                p.cycles = cyc; p.pc = 0x800D3464; return;
            }
            0x8011C040 => {
                cyc += 2;
                p.r[31] = 0x8011C048;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x8011C048 => {
                cyc += 3;
                p.r[3] = 0x00000006;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x8011C0B0 } else { 0x8011C054 };
            }
            0x8011C054 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[21] << 2;
                cur_pc = if b_taken { 0x8011C0B0 } else { 0x8011C068 };
            }
            0x8011C068 => {
                cyc += 6;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80187AD4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[3]);
                p.r[31] = 0x8011C080;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80149604; return;
            }
            0x8011C080 => {
                cyc += 3;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.r[31] = 0x8011C08C;
                p.r[5] = 0x000007D0;
                p.cycles = cyc; p.pc = 0x80119174; return;
            }
            0x8011C08C => {
                cyc += 3;
                p.r[2] = p.r[23] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000022;
                cur_pc = if b_taken { 0x8011C0F0 } else { 0x8011C098 };
            }
            0x8011C098 => {
                cyc += 4;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[31] = 0x8011C0A8;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x8011C0A8 => {
                cyc += 2;
                cur_pc = 0x8011C0F0;
            }
            0x8011C0B0 => {
                cyc += 2;
                p.r[31] = 0x8011C0B8;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x8011C0B8 => {
                cyc += 3;
                p.r[3] = 0x00000008;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x8011C0FC } else { 0x8011C0C4 };
            }
            0x8011C0C4 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                                p.r[2] = if (p.r[2] as i32) < -40 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[21] << 2;
                cur_pc = if b_taken { 0x8011C0FC } else { 0x8011C0D8 };
            }
            0x8011C0D8 => {
                cyc += 6;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80187AD4;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[2]);
                p.r[31] = 0x8011C0F0;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80149604; return;
            }
            0x8011C0F0 => {
                cyc += 3;
                p.w16(p.r[20].wrapping_add(0x00000026), 0u32 as u16);
                p.cycles = cyc; p.pc = 0x8011C1AC; return;
            }
            0x8011C0FC => {
                cyc += 11;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000020));
                                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[5] = 0x00000000;
                p.r[31] = 0x8011C128;
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.cycles = cyc; p.pc = 0x8011216C; return;
            }
            0x8011C128 => {
                cyc += 5;
                p.r[4] = p.r[17];
                p.r[5] = p.r[23] & 0xFF;
                p.r[6] = 0x00000004;
                p.r[31] = 0x8011C13C;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800E5FFC; return;
            }
            0x8011C13C => {
                cyc += 4;
                p.r[16] = p.r[18].wrapping_add(0x00000020);
                p.r[4] = p.r[16];
                p.r[31] = 0x8011C14C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801116E0; return;
            }
            0x8011C14C => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x8011C158;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011160C; return;
            }
            0x8011C158 => {
                cyc += 5;
                p.r[2] = 0x00000001;
                p.w8(p.r[22].wrapping_add(0x00000013), p.r[2] as u8);
                p.r[2] = 0x000000F0;
                let b_taken = p.r[19] != p.r[2];
                p.r[2] = 0x00000078;
                p.cycles = cyc; p.pc = if b_taken { 0x8011C1A8 } else { 0x8011C16C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011c16c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011C16C => {
                cyc += 13;
                p.r[2] = 0x00000168;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80187AD4;
                p.w16(p.r[20].wrapping_add(0x00000026), p.r[2] as u16);
                p.r[2] = p.r[21] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000118));
                p.r[5] = 0x0000000F;
                p.r[6] = 0x00000000;
                p.r[31] = 0x8011C1A0;
                p.r[7] = 0x00000002;
                p.cycles = cyc; p.pc = 0x800E5628; return;
            }
            0x8011C1A0 => {
                cyc += 2;
                cur_pc = 0x8011C1AC;
            }
            0x8011C1A8 => {
                cyc += 1;
                p.w16(p.r[20].wrapping_add(0x00000026), p.r[2] as u16);
                cur_pc = 0x8011C1AC;
            }
            0x8011C1AC => {
                cyc += 2;
                let b_taken = p.r[30] == 0u32;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x8011C1D8 } else { 0x8011C1B4 };
            }
            0x8011C1B4 => {
                cyc += 4;
                p.w32(p.r[30].wrapping_add(0x00000008), 0u32);
                p.r[2] = p.r[23] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8011C1D0 } else { 0x8011C1C4 };
            }
            0x8011C1C4 => {
                cyc += 3;
                p.w32(p.r[17].wrapping_add(0x000000CC), 0u32);
                p.r[4] = p.r[17];
                cur_pc = 0x8011C1D8;
            }
            0x8011C1D0 => {
                cyc += 2;
                p.w32(p.r[17].wrapping_add(0x00000098), 0u32);
                p.r[4] = p.r[17];
                cur_pc = 0x8011C1D8;
            }
            0x8011C1D8 => {
                cyc += 12;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000002;
                p.r[7] = 0x00000000;
                p.r[2] = 0x00000001;
                p.w8(p.r[22].wrapping_add(0x00000010), p.r[2] as u8);
                p.w8(p.r[22].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = 0x0000021C;
                p.w16(p.r[20].wrapping_add(0x0000001A), p.r[2] as u16);
                p.r[2] = p.r[23] & 0xFF;
                p.w8(p.r[20].wrapping_add(0x00000002), 0u32 as u8);
                p.r[31] = 0x8011C208;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x800E4D8C; return;
            }
            0x8011C208 => {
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
            0x8011C23C => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000064C));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011C248 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.w32(p.r[28].wrapping_add(0x0000064C), 0u32);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x8011C2A4 } else { 0x8011C264 };
            }
            0x8011C264 => {
                cyc += 2;
                p.r[5] = p.r[2];
                p.r[4] = 0x00000000;
                cur_pc = 0x8011C26C;
            }
            0x8011C26C => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF90FC));
                                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x8011C294 } else { 0x8011C284 };
            }
            0x8011C284 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000064C));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x0000064C), p.r[2]);
                cur_pc = 0x8011C294;
            }
            0x8011C294 => {
                cyc += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000854);
                cur_pc = if b_taken { 0x8011C26C } else { 0x8011C2A4 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8011C2A4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000064C));
                                let b_taken = (p.r[2] as i32) > 0;
                if b_taken { p.cycles = cyc; p.pc = 0x8011C3D8; return; }
                cur_pc = 0x8011C2B4;
            }
            0x8011C2B4 => {
                cyc += 2;
                p.r[31] = 0x8011C2BC;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x8011C2BC => {
                cyc += 3;
                p.r[3] = 0x00000008;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0x000000F0;
                if b_taken { p.cycles = cyc; p.pc = 0x8011C3D8; return; }
                cur_pc = 0x8011C2C8;
            }
            0x8011C2C8 => {
                cyc += 6;
                p.r[16] = 0x80190000;
                p.r[16] = 0x80188B8C;
                p.r[3] = p.ram[0x622E3];
                                let b_taken = p.r[3] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x8011C3D8; return; }
                cur_pc = 0x8011C2E0;
            }
            0x8011C2E0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000658));
                                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x8011C3D8; return; }
                cur_pc = 0x8011C2F0;
            }
            0x8011C2F0 => {
                cyc += 5;
                p.r[2] = 0x80190000;
                p.r[2] = ((p.ram[0x6241F] >> 16) as i16 as i32) as u32;
                p.w32(p.r[28].wrapping_add(0x0000064C), p.r[3]);
                let b_taken = (p.r[2] as i32) > 0;
                p.r[2] = if (p.r[2] as i32) < 121 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x8011C3C0; return; }
                cur_pc = 0x8011C304;
            }
            0x8011C304 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000658), p.r[3]);
                p.r[31] = 0x8011C310;
                p.r[4] = p.r[16].wrapping_add(0x000004CC);
                p.cycles = cyc; p.pc = 0x800FF5BC; return;
            }
            0x8011C310 => {
                cyc += 3;
                p.r[4] = p.r[16].wrapping_add(0xFFFFFFD0);
                p.r[31] = 0x8011C31C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800FDFC4; return;
            }
            0x8011C31C => {
                cyc += 6;
                p.r[4] = 0x00000003;
                p.r[1] = 0x80190000;
                p.w8_ram(0x622F2, 0, 0u32 as u8);
                p.w32(p.r[28].wrapping_add(0x000005C0), 0u32);
                p.r[31] = 0x8011C334;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800D181C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011c334(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011C334 => {
                cyc += 6;
                p.r[2] = 0x80190000;
                p.r[2] = p.ram[0x624A7];
                                p.r[2] = if (p.r[2] as i32) < -13680 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFCE00;
                cur_pc = if b_taken { 0x8011C35C } else { 0x8011C34C };
            }
            0x8011C34C => {
                cyc += 4;
                p.r[1] = 0x80190000;
                p.w32_ram(0x624A7, p.r[2]);
                p.r[2] = 0x000001E0;
                p.w32(p.r[16].wrapping_add(0x00000714), p.r[2]);
                cur_pc = 0x8011C35C;
            }
            0x8011C35C => {
                cyc += 6;
                p.r[3] = 0x80190000;
                p.r[3] = p.ram[0x624A6];
                                p.r[2] = if (p.r[3] as i32) < 9601 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[3] as i32) < -7200 { 1 } else { 0 };
                cur_pc = if b_taken { 0x8011C37C } else { 0x8011C374 };
            }
            0x8011C374 => {
                cyc += 2;
                p.r[2] = 0x00002580;
                cur_pc = 0x8011C384;
            }
            0x8011C37C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFDA80;
                cur_pc = if b_taken { 0x8011C398 } else { 0x8011C384 };
            }
            0x8011C384 => {
                cyc += 5;
                p.r[1] = 0x80190000;
                p.w32_ram(0x624A6, p.r[2]);
                p.r[2] = 0x000001E0;
                p.w32(p.r[16].wrapping_add(0x00000714), p.r[2]);
                cur_pc = 0x8011C3D8;
            }
            0x8011C398 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < -4800 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFED40;
                cur_pc = if b_taken { 0x8011C3D8 } else { 0x8011C3A4 };
            }
            0x8011C3A4 => {
                cyc += 7;
                p.r[1] = 0x80190000;
                p.w32_ram(0x624A6, p.r[2]);
                p.r[2] = 0x000001E0;
                p.r[1] = 0x80190000;
                p.w32_ram(0x624A8, p.r[2]);
                cur_pc = 0x8011C3D8;
            }
            0x8011C3C0 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0xFFFFFFD0);
                cur_pc = if b_taken { 0x8011C3D8 } else { 0x8011C3C8 };
            }
            0x8011C3C8 => {
                cyc += 4;
                p.r[5] = 0x00000000;
                p.r[6] = 0x0000000C;
                p.r[31] = 0x8011C3D8;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800E5FFC; return;
            }
            0x8011C3D8 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011C3EC => {
                cyc += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000658)) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011C3F8 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011C400 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x8011C420;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800DE5F8; return;
            }
            0x8011C420 => {
                cyc += 2;
                p.r[31] = 0x8011C428;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8011C530; return;
            }
            0x8011C428 => {
                cyc += 2;
                p.r[31] = 0x8011C430;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800DC88C; return;
            }
            0x8011C430 => {
                cyc += 22;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000708));
                                p.w16(p.r[17].wrapping_add(0x000000A0), p.r[2] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000070C));
                                p.w16(p.r[17].wrapping_add(0x000000A2), p.r[2] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000710));
                                p.w16(p.r[17].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000006FC));
                                p.w32(p.r[17].wrapping_add(0x000000A8), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000700));
                                p.w32(p.r[17].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000704));
                p.r[4] = p.r[17].wrapping_add(0x00000080);
                p.r[5] = p.r[16].wrapping_add(0x0000074C);
                p.r[6] = 0x00000008;
                p.w32(p.r[17].wrapping_add(0x000000B0), p.r[2]);
                p.r[31] = 0x8011C488;
                p.cycles = cyc; p.pc = 0x8015465C; return;
            }
            0x8011C488 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011C4A0 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x8011C4C0;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800E7EDC; return;
            }
            0x8011C4C0 => {
                cyc += 22;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000748));
                                p.w16(p.r[17].wrapping_add(0x000000A0), p.r[2] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000074C));
                                p.w16(p.r[17].wrapping_add(0x000000A2), p.r[2] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000750));
                                p.w16(p.r[17].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000073C));
                                p.w32(p.r[17].wrapping_add(0x000000A8), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000740));
                                p.w32(p.r[17].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000744));
                p.r[4] = p.r[17].wrapping_add(0x00000080);
                p.r[5] = p.r[16].wrapping_add(0x0000078C);
                p.r[6] = 0x00000008;
                p.w32(p.r[17].wrapping_add(0x000000B0), p.r[2]);
                p.r[31] = 0x8011C518;
                p.cycles = cyc; p.pc = 0x8015465C; return;
            }
            0x8011C518 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011C530 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[2] = p.r16(p.r[16]) as u32;
                p.r[18] = p.r32(p.r[16].wrapping_add(0x0000010C));
                p.r[3] = p.r8(p.r[16].wrapping_add(0x000000A7)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != 0u32;
                p.r[19] = p.r[18];
                if b_taken { p.cycles = cyc; p.pc = 0x8011C8C4; return; }
                cur_pc = 0x8011C568;
            }
            0x8011C568 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000009C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8011C8C4; return; }
                cur_pc = 0x8011C578;
            }
            0x8011C578 => {
                cyc += 2;
                p.r[31] = 0x8011C580;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011c580(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011C580 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8011C6E4; return; }
                cur_pc = 0x8011C588;
            }
            0x8011C588 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000D7)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[17] << 2;
                cur_pc = if b_taken { 0x8011C648 } else { 0x8011C598 };
            }
            0x8011C598 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180B9C;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[3]);
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8011C8C4; return; }
                cur_pc = 0x8011C5B4;
            }
            0x8011C5B4 => {
                cyc += 3;
                p.w32(p.r[3], 0u32);
                p.r[31] = 0x8011C5C0;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x8011C5C0 => {
                cyc += 3;
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x8011C600 } else { 0x8011C5CC };
            }
            0x8011C5CC => {
                cyc += 2;
                p.r[31] = 0x8011C5D4;
                p.r[4] = 0x00000002;
                p.cycles = cyc; p.pc = 0x800D1C24; return;
            }
            0x8011C5D4 => {
                cyc += 2;
                p.r[31] = 0x8011C5DC;
                p.cycles = cyc; p.pc = 0x800D19E0; return;
            }
            0x8011C5DC => {
                cyc += 4;
                p.r[4] = p.r[2];
                p.r[5] = 0x00000002;
                p.r[31] = 0x8011C5EC;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80119CA0; return;
            }
            0x8011C5EC => {
                cyc += 2;
                p.r[31] = 0x8011C5F4;
                p.cycles = cyc; p.pc = 0x800D1B74; return;
            }
            0x8011C5F4 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[5] = 0x00000003;
                cur_pc = 0x8011C630;
            }
            0x8011C600 => {
                cyc += 2;
                p.r[31] = 0x8011C608;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800D1C24; return;
            }
            0x8011C608 => {
                cyc += 2;
                p.r[31] = 0x8011C610;
                p.cycles = cyc; p.pc = 0x800D19E0; return;
            }
            0x8011C610 => {
                cyc += 4;
                p.r[4] = p.r[2];
                p.r[5] = 0x00000005;
                p.r[31] = 0x8011C620;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80119CA0; return;
            }
            0x8011C620 => {
                cyc += 2;
                p.r[31] = 0x8011C628;
                p.cycles = cyc; p.pc = 0x800D1B74; return;
            }
            0x8011C628 => {
                cyc += 2;
                p.r[4] = p.r[2];
                p.r[5] = 0x00000006;
                cur_pc = 0x8011C630;
            }
            0x8011C630 => {
                cyc += 2;
                p.r[31] = 0x8011C638;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80119CA0; return;
            }
            0x8011C638 => {
                cyc += 2;
                p.r[31] = 0x8011C640;
                p.cycles = cyc; p.pc = 0x800FB0B0; return;
            }
            0x8011C640 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8011C8C4; return;
            }
            0x8011C648 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000DA)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[17] << 2;
                cur_pc = if b_taken { 0x8011C688 } else { 0x8011C658 };
            }
            0x8011C658 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180B9C;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[3]);
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8011C8C4; return; }
                cur_pc = 0x8011C674;
            }
            0x8011C674 => {
                cyc += 3;
                p.w32(p.r[3], 0u32);
                p.r[31] = 0x8011C680;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800FCFA4; return;
            }
            0x8011C680 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8011C8C4; return;
            }
            0x8011C688 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000DB)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[17] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x8011C6C8; return; }
                cur_pc = 0x8011C698;
            }
            0x8011C698 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180B9C;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[3]);
                                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x8011C8C4 } else { 0x8011C6B4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011c6b4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011C6B4 => {
                cyc += 3;
                p.w32(p.r[3], 0u32);
                p.r[31] = 0x8011C6C0;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800FCFE4; return;
            }
            0x8011C6C0 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8011C8C4; return;
            }
            0x8011C6C8 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180B9C;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = 0x00000001;
                p.w32(p.r[3], p.r[2]);
                p.cycles = cyc; p.pc = 0x8011C8C4; return;
            }
            0x8011C6E4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000D7)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[17] << 2;
                cur_pc = if b_taken { 0x8011C754 } else { 0x8011C6F4 };
            }
            0x8011C6F4 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180B9C;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[3]);
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8011C860; return; }
                cur_pc = 0x8011C710;
            }
            0x8011C710 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x000005E0)) as u32;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.w32(p.r[3], 0u32);
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if p.r[18] < 0x00000005 { 1 } else { 0 };
                cur_pc = if b_taken { 0x8011C734 } else { 0x8011C724 };
            }
            0x8011C724 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x8011C744 } else { 0x8011C72C };
            }
            0x8011C72C => {
                cyc += 2;
                p.r[18] = 0x00000002;
                cur_pc = 0x8011C744;
            }
            0x8011C734 => {
                cyc += 3;
                p.r[2] = if p.r[18] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x8011C744 } else { 0x8011C740 };
            }
            0x8011C740 => {
                cyc += 1;
                p.r[18] = 0x00000007;
                cur_pc = 0x8011C744;
            }
            0x8011C744 => {
                cyc += 2;
                p.r[31] = 0x8011C74C;
                p.r[5] = p.r[18];
                p.cycles = cyc; p.pc = 0x800E7380; return;
            }
            0x8011C74C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8011C860; return;
            }
            0x8011C754 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000DA)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[17] << 2;
                cur_pc = if b_taken { 0x8011C794 } else { 0x8011C764 };
            }
            0x8011C764 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180B9C;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[3]);
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8011C860; return; }
                cur_pc = 0x8011C780;
            }
            0x8011C780 => {
                cyc += 3;
                p.w32(p.r[3], 0u32);
                p.r[31] = 0x8011C78C;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800FCFA4; return;
            }
            0x8011C78C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8011C860; return;
            }
            0x8011C794 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000DB)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[17] << 2;
                cur_pc = if b_taken { 0x8011C7D4 } else { 0x8011C7A4 };
            }
            0x8011C7A4 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180B9C;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[3]);
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8011C860; return; }
                cur_pc = 0x8011C7C0;
            }
            0x8011C7C0 => {
                cyc += 3;
                p.w32(p.r[3], 0u32);
                p.r[31] = 0x8011C7CC;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800FCFE4; return;
            }
            0x8011C7CC => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8011C860; return;
            }
            0x8011C7D4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000E6)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[17] << 2;
                cur_pc = if b_taken { 0x8011C80C } else { 0x8011C7E4 };
            }
            0x8011C7E4 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180B9C;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[3]);
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8011C860; return; }
                cur_pc = 0x8011C800;
            }
            0x8011C800 => {
                cyc += 3;
                p.w32(p.r[3], 0u32);
                p.cycles = cyc; p.pc = 0x8011C860; return;
            }
            0x8011C80C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000D9)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[17] << 2;
                p.cycles = cyc; p.pc = if b_taken { 0x8011C84C } else { 0x8011C81C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011c81c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011C81C => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180B9C;
                p.r[16] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[16]);
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8011C860 } else { 0x8011C838 };
            }
            0x8011C838 => {
                cyc += 2;
                p.r[31] = 0x8011C840;
                p.cycles = cyc; p.pc = 0x800D1BB8; return;
            }
            0x8011C840 => {
                cyc += 3;
                p.w32(p.r[16], 0u32);
                cur_pc = 0x8011C860;
            }
            0x8011C84C => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180B9C;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = 0x00000001;
                p.w32(p.r[3], p.r[2]);
                cur_pc = 0x8011C860;
            }
            0x8011C860 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x000005E0)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x00000001;
                cur_pc = if b_taken { 0x8011C890 } else { 0x8011C870 };
            }
            0x8011C870 => {
                cyc += 2;
                p.r[31] = 0x8011C878;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x8014A6A8; return;
            }
            0x8011C878 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8011C8C4 } else { 0x8011C884 };
            }
            0x8011C884 => {
                cyc += 3;
                p.w8(p.r[28].wrapping_add(0x000005E0), p.r[2] as u8);
                cur_pc = 0x8011C8C4;
            }
            0x8011C890 => {
                cyc += 2;
                let b_taken = p.r[18] == p.r[19];
                p.r[2] = 0x00000004;
                cur_pc = if b_taken { 0x8011C8C4 } else { 0x8011C898 };
            }
            0x8011C898 => {
                cyc += 2;
                let b_taken = p.r[18] != p.r[2];
                p.r[4] = 0x00000001;
                cur_pc = if b_taken { 0x8011C8BC } else { 0x8011C8A0 };
            }
            0x8011C8A0 => {
                cyc += 2;
                p.r[31] = 0x8011C8A8;
                p.cycles = cyc; p.pc = 0x800D1C00; return;
            }
            0x8011C8A8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000000;
                cur_pc = if b_taken { 0x8011C8BC } else { 0x8011C8B0 };
            }
            0x8011C8B0 => {
                cyc += 2;
                p.r[31] = 0x8011C8B8;
                p.cycles = cyc; p.pc = 0x800D1BB8; return;
            }
            0x8011C8B8 => {
                cyc += 1;
                p.r[4] = 0x00000000;
                cur_pc = 0x8011C8BC;
            }
            0x8011C8BC => {
                cyc += 2;
                p.r[31] = 0x8011C8C4;
                p.cycles = cyc; p.pc = 0x800D1B94; return;
            }
            0x8011C8C4 => {
                cyc += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011C8E4 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.r[10] = p.r[4];
                p.r[12] = p.r[5];
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000640));
                p.r[9] = 0x00007FFF;
                p.r[6] = 0x00000000;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[8] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8011C97C; return; }
                cur_pc = 0x8011C904;
            }
            0x8011C904 => {
                cyc += 2;
                p.r[11] = p.r[2];
                p.r[7] = 0x00000000;
                cur_pc = 0x8011C90C;
            }
            0x8011C90C => {
                cyc += 11;
                p.r[3] = p.r32(p.r[10]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[7]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFF820C));
                p.r[2] = p.r32(p.r[10].wrapping_add(0x00000004));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[7]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0xFFFF8210));
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8011C93C } else { 0x8011C938 };
            }
            0x8011C938 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8011C93C;
            }
            0x8011C93C => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8011C94C } else { 0x8011C948 };
            }
            0x8011C948 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8011C94C;
            }
            0x8011C94C => {
                cyc += 4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = if (p.r[3] as i32) < (p.r[9] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8011C96C; return; }
                cur_pc = 0x8011C95C;
            }
            0x8011C95C => {
                cyc += 2;
                let b_taken = p.r[6] == p.r[12];
                p.cycles = cyc; p.pc = if b_taken { 0x8011C96C } else { 0x8011C964 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011c964(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011C964 => {
                cyc += 2;
                p.r[8] = p.r[6];
                p.r[9] = p.r[3];
                cur_pc = 0x8011C96C;
            }
            0x8011C96C => {
                cyc += 4;
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[2] = if (p.r[6] as i32) < (p.r[11] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = p.r[7].wrapping_add(0x00000814);
                if b_taken { p.cycles = cyc; p.pc = 0x8011C90C; return; }
                cur_pc = 0x8011C97C;
            }
            0x8011C97C => {
                cyc += 4;
                p.r[2] = p.r[8];
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011C98C => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.r[10] = p.r[4];
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[9] = 0x00007FFF;
                p.r[7] = 0x00000000;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[8] = 0x00000000;
                cur_pc = if b_taken { 0x8011CA30 } else { 0x8011C9A8 };
            }
            0x8011C9A8 => {
                cyc += 2;
                p.r[11] = p.r[2];
                p.r[6] = 0x00000000;
                cur_pc = 0x8011C9B0;
            }
            0x8011C9B0 => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF90FC));
                                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x8011CA20 } else { 0x8011C9C8 };
            }
            0x8011C9C8 => {
                cyc += 11;
                p.r[3] = p.r32(p.r[10]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFF9298));
                p.r[2] = p.r32(p.r[10].wrapping_add(0x00000004));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0xFFFF929C));
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8011C9F8 } else { 0x8011C9F4 };
            }
            0x8011C9F4 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8011C9F8;
            }
            0x8011C9F8 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8011CA08 } else { 0x8011CA04 };
            }
            0x8011CA04 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8011CA08;
            }
            0x8011CA08 => {
                cyc += 4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = if (p.r[3] as i32) < (p.r[9] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8011CA20 } else { 0x8011CA18 };
            }
            0x8011CA18 => {
                cyc += 2;
                p.r[8] = p.r[7];
                p.r[9] = p.r[3];
                cur_pc = 0x8011CA20;
            }
            0x8011CA20 => {
                cyc += 4;
                p.r[7] = p.r[7].wrapping_add(0x00000001);
                p.r[2] = if (p.r[7] as i32) < (p.r[11] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[6].wrapping_add(0x00000854);
                cur_pc = if b_taken { 0x8011C9B0 } else { 0x8011CA30 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8011CA30 => {
                cyc += 4;
                p.r[2] = p.r[8];
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011CA40 => {
                cyc += 22;
                p.r[2] = p.r[4] << 7;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF820C));
                                p.w32(p.r[5], p.r[3]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF8210));
                                p.w32(p.r[5].wrapping_add(0x00000004), p.r[3]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF8214));
                                p.w32(p.r[5].wrapping_add(0x00000008), p.r[2]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011CA98 => {
                cyc += 24;
                p.r[2] = p.r[4] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF9298));
                                p.w32(p.r[5], p.r[3]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF929C));
                                p.w32(p.r[5].wrapping_add(0x00000004), p.r[3]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF92A0));
                                p.w32(p.r[5].wrapping_add(0x00000008), p.r[2]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011CAF8 => {
                cyc += 22;
                p.r[2] = p.r[4] << 7;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF8218));
                                p.w16(p.r[5], p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF821C));
                                p.w16(p.r[5].wrapping_add(0x00000002), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF8220));
                                p.w16(p.r[5].wrapping_add(0x00000004), p.r[2] as u16);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011CB50 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180FEC;
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4]);
                p.r[2] = p.r32(p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011CB70 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[4] << 2;
                cur_pc = if b_taken { 0x8011CB94 } else { 0x8011CB84 };
            }
            0x8011CB84 => {
                cyc += 4;
                p.r[2] = 0x80190000;
                p.r[2] = 0x80188B38;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[3]);
                cur_pc = 0x8011CB94;
            }
            0x8011CB94 => {
                cyc += 7;
                p.r[3] = 0x80190000;
                p.r[3] = 0x80188B38;
                p.r[2] = p.r[4] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[2]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011CBB0 => {
                cyc += 8;
                p.r[4] = p.r[4] << 16;
                p.r[2] = 0x80180000;
                p.r[2] = 0x8018100C;
                p.r[4] = ((p.r[4] as i32) >> 14) as u32;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[4], 0u32);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011CBD0 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x8011CBE4;
                p.r[16] = p.r[4];
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x8011CBE4 => {
                cyc += 13;
                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.r[3] = p.r[16] << 7;
                p.r[3] = p.r[3].wrapping_add(p.r[16]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[16]);
                p.r[3] = p.r[3] << 2;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0xFFFF81F6)) as i16 as i32) as u32;
                                let b_taken = (p.r[3] as i32) >= 0;
                p.r[4] = p.r[2];
                p.cycles = cyc; p.pc = if b_taken { 0x8011CC1C } else { 0x8011CC18 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011cc18(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011CC18 => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x0000001F);
                cur_pc = 0x8011CC1C;
            }
            0x8011CC1C => {
                cyc += 15;
                p.r[2] = ((p.r[3] as i32) >> 5) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[4] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8011CC5C } else { 0x8011CC58 };
            }
            0x8011CC58 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8011CC58); return;
            }
            0x8011CC5C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x8011CC74 } else { 0x8011CC68 };
            }
            0x8011CC68 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x8011CC74 } else { 0x8011CC70 };
            }
            0x8011CC70 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8011CC70); return;
            }
            0x8011CC74 => {
                cyc += 10;
                p.r[5] = p.lo;
                p.r[3] = 0x80180000;
                p.r[3] = 0x8018100C;
                p.r[2] = p.r[16] << 2;
                p.r[16] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[16]);
                                p.r[3] = p.r[5].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8011CCA0 } else { 0x8011CC9C };
            }
            0x8011CC9C => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8011CCA0;
            }
            0x8011CCA0 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[3] as i32) < 11 { 1 } else { 0 };
                cur_pc = if b_taken { 0x8011CCB8 } else { 0x8011CCAC };
            }
            0x8011CCAC => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16]);
                p.r[6] = 0x00000046;
                cur_pc = 0x8011CCE8;
            }
            0x8011CCB8 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[3] as i32) < 6 { 1 } else { 0 };
                cur_pc = if b_taken { 0x8011CCCC } else { 0x8011CCC0 };
            }
            0x8011CCC0 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16]);
                p.r[6] = 0x00000050;
                cur_pc = 0x8011CCE8;
            }
            0x8011CCCC => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8011CCE0 } else { 0x8011CCD4 };
            }
            0x8011CCD4 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16]);
                p.r[6] = 0x0000005A;
                cur_pc = 0x8011CCE8;
            }
            0x8011CCE0 => {
                cyc += 2;
                p.r[4] = p.r32(p.r[16]);
                p.r[6] = 0x0000005F;
                cur_pc = 0x8011CCE8;
            }
            0x8011CCE8 => {
                cyc += 2;
                p.r[31] = 0x8011CCF0;
                p.cycles = cyc; p.pc = 0x80156C70; return;
            }
            0x8011CCF0 => {
                cyc += 6;
                p.w32(p.r[16], p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011CD08 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = p.r[4] << 7;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[2] << 2;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00007C1C));
                p.r[2] = 0x00000007;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x8011CD80 } else { 0x8011CD40 };
            }
            0x8011CD40 => {
                cyc += 2;
                p.r[31] = 0x8011CD48;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x8011CD48 => {
                cyc += 14;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000005D8));
                                p.r[3] = p.r[4] << 5;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0xFFFF9282)) as i16 as i32) as u32;
                cur_pc = 0x8011CD94;
            }
            0x8011CD80 => {
                cyc += 2;
                p.r[31] = 0x8011CD88;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x8011CD88 => {
                cyc += 3;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0xFFFF81F6)) as i16 as i32) as u32;
                cur_pc = 0x8011CD94;
            }
            0x8011CD94 => {
                cyc += 3;
                                let b_taken = (p.r[3] as i32) >= 0;
                p.r[4] = p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x8011CDA4; return; }
                cur_pc = 0x8011CDA0;
            }
            0x8011CDA0 => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x0000001F);
                p.cycles = cyc; p.pc = 0x8011CDA4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011cda4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011CDA4 => {
                cyc += 15;
                p.r[2] = ((p.r[3] as i32) >> 5) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[4] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8011CDE4 } else { 0x8011CDE0 };
            }
            0x8011CDE0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8011CDE0); return;
            }
            0x8011CDE4 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x8011CDFC } else { 0x8011CDF0 };
            }
            0x8011CDF0 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x8011CDFC } else { 0x8011CDF8 };
            }
            0x8011CDF8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8011CDF8); return;
            }
            0x8011CDFC => {
                cyc += 6;
                p.r[2] = p.lo;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011CE14 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x8011CE28;
                p.r[16] = p.r[4];
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x8011CE28 => {
                cyc += 13;
                p.r[3] = p.r[16] << 5;
                p.r[3] = p.r[3].wrapping_add(p.r[16]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[16]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[16]);
                p.r[3] = p.r[3] << 2;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0xFFFF9282)) as i16 as i32) as u32;
                                let b_taken = (p.r[3] as i32) >= 0;
                p.r[4] = p.r[2];
                cur_pc = if b_taken { 0x8011CE60 } else { 0x8011CE5C };
            }
            0x8011CE5C => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x0000001F);
                cur_pc = 0x8011CE60;
            }
            0x8011CE60 => {
                cyc += 15;
                p.r[2] = ((p.r[3] as i32) >> 5) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[4] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8011CEA0 } else { 0x8011CE9C };
            }
            0x8011CE9C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8011CE9C); return;
            }
            0x8011CEA0 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x8011CEB8 } else { 0x8011CEAC };
            }
            0x8011CEAC => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x8011CEB8 } else { 0x8011CEB4 };
            }
            0x8011CEB4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8011CEB4); return;
            }
            0x8011CEB8 => {
                cyc += 6;
                p.r[2] = p.lo;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011CED0 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000614));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011CEDC => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000640));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011CEE8 => {
                cyc += 9;
                p.r[2] = p.r[4] << 7;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80187B10;
                let j_tgt = p.r[31];
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011CF0C => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[6] = p.r[4];
                p.r[3] = 0x80180000;
                p.r[3] = 0x801879FC;
                p.r[2] = p.r[6] << 2;
                p.r[4] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[3] = p.r32(p.r[4]);
                p.r[2] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x8011CF90 } else { 0x8011CF38 };
            }
            0x8011CF38 => {
                cyc += 14;
                p.r[2] = 0x00000001;
                p.w8(p.r[5], p.r[2] as u8);
                p.r[4] = p.r[6] << 5;
                p.r[4] = p.r[4].wrapping_add(p.r[6]);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[6]);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[6]);
                p.r[4] = p.r[4] << 2;
                p.r[2] = 0x80190000;
                p.r[2] = 0x80189298;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[31] = 0x8011CF70;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x8011C8E4; return;
            }
            0x8011CF70 => {
                cyc += 8;
                p.r[3] = p.r[2] << 7;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80187B10;
                p.r[3] = p.r[3] << 2;
                cur_pc = 0x8011CFC0;
            }
            0x8011CF90 => {
                cyc += 12;
                p.w8(p.r[5], 0u32 as u8);
                p.r[2] = p.r32(p.r[4]);
                                p.r[3] = p.r[2] << 5;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[2] = 0x80190000;
                p.r[2] = 0x80188B5C;
                cur_pc = 0x8011CFC0;
            }
            0x8011CFC0 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011CFD0 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80187A5C;
                p.r[3] = p.r[4] << 2;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[6] = p.r32(p.r[2]);
                                let b_taken = (p.r[6] as i32) < 0;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = if b_taken { 0x8011D074 } else { 0x8011CFF0 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011cff0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011CFF0 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80187A20;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[3]);
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[6] << 7;
                cur_pc = if b_taken { 0x8011D038 } else { 0x8011D00C };
            }
            0x8011D00C => {
                cyc += 11;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80187B10;
                p.r[7] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = 0x00000001;
                p.w8(p.r[5], p.r[2] as u8);
                cur_pc = 0x8011D074;
            }
            0x8011D038 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[3]);
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x8011D074 } else { 0x8011D048 };
            }
            0x8011D048 => {
                cyc += 11;
                p.r[2] = p.r[6] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x80190000;
                p.r[3] = 0x80188B5C;
                p.r[7] = p.r[2].wrapping_add(p.r[3]);
                p.w8(p.r[5], 0u32 as u8);
                cur_pc = 0x8011D074;
            }
            0x8011D074 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[7];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011D07C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000640));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x8011D0CC } else { 0x8011D08C };
            }
            0x8011D08C => {
                cyc += 4;
                p.r[7] = p.r[2];
                p.r[6] = 0x80180000;
                p.r[6] = 0x80187B10;
                p.r[5] = 0x00000000;
                cur_pc = 0x8011D09C;
            }
            0x8011D09C => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00007B12)) as i16 as i32) as u32;
                                let b_taken = p.r[2] != p.r[4];
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8011D0BC } else { 0x8011D0B4 };
            }
            0x8011D0B4 => {
                cyc += 2;
                p.r[2] = p.r[6];
                cur_pc = 0x8011D0D4;
            }
            0x8011D0BC => {
                cyc += 4;
                p.r[6] = p.r[6].wrapping_add(0x00000814);
                p.r[2] = if (p.r[3] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x00000814);
                cur_pc = if b_taken { 0x8011D09C } else { 0x8011D0CC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8011D0CC => {
                cyc += 2;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80187B10;
                cur_pc = 0x8011D0D4;
            }
            0x8011D0D4 => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011D0E0 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011D0EC => {
                cyc += 3;
                p.r[2] = if p.r[4] < 0x00000009 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8011D0FC } else { 0x8011D0F8 };
            }
            0x8011D0F8 => {
                cyc += 1;
                p.r[4] = 0x00000000;
                cur_pc = 0x8011D0FC;
            }
            0x8011D0FC => {
                cyc += 11;
                p.r[2] = p.r[4] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x80190000;
                p.r[3] = 0x80188B5C;
                let j_tgt = p.r[31];
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011D128 => {
                cyc += 13;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005D8));
                                p.r[2] = p.r[3] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x80190000;
                p.r[3] = 0x80188B5C;
                let j_tgt = p.r[31];
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011D15C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000614));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[5] = 0x00000000;
                cur_pc = if b_taken { 0x8011D1AC } else { 0x8011D16C };
            }
            0x8011D16C => {
                cyc += 5;
                p.r[7] = p.r[2];
                p.r[6] = 0x80180000;
                p.r[6] = 0x80187AD4;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80187A98;
                cur_pc = 0x8011D180;
            }
            0x8011D180 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[3]);
                                let b_taken = p.r[2] != p.r[4];
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8011D19C } else { 0x8011D190 };
            }
            0x8011D190 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[6]);
                cur_pc = 0x8011D1C0;
            }
            0x8011D19C => {
                cyc += 4;
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                p.r[2] = if (p.r[5] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8011D180 } else { 0x8011D1AC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8011D1AC => {
                cyc += 5;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80187AD4;
                p.r[2] = p.r[5] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[2]);
                cur_pc = 0x8011D1C0;
            }
            0x8011D1C0 => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011d1cc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011D1CC => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000614));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.r[8] = 0x00000000;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[9] = 0x00000000;
                cur_pc = if b_taken { 0x8011D270 } else { 0x8011D1E0 };
            }
            0x8011D1E0 => {
                cyc += 7;
                p.r[11] = 0x00000001;
                p.r[7] = 0x80180000;
                p.r[7] = 0x80187A5C;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80187A20;
                p.r[10] = 0x80180000;
                p.r[10] = 0x80187AD4;
                cur_pc = 0x8011D1FC;
            }
            0x8011D1FC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[10]);
                                let b_taken = p.r[2] != p.r[4];
                cur_pc = if b_taken { 0x8011D248 } else { 0x8011D20C };
            }
            0x8011D20C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[3]);
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8011D228 } else { 0x8011D21C };
            }
            0x8011D21C => {
                cyc += 3;
                p.w8(p.r[5], p.r[11] as u8);
                cur_pc = 0x8011D23C;
            }
            0x8011D228 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[3]);
                                let b_taken = p.r[2] != p.r[11];
                cur_pc = if b_taken { 0x8011D248 } else { 0x8011D238 };
            }
            0x8011D238 => {
                cyc += 1;
                p.w8(p.r[5], 0u32 as u8);
                cur_pc = 0x8011D23C;
            }
            0x8011D23C => {
                cyc += 3;
                p.r[2] = p.r32(p.r[7]);
                p.r[8] = 0x00000001;
                p.w32(p.r[6], p.r[2]);
                cur_pc = 0x8011D248;
            }
            0x8011D248 => {
                cyc += 7;
                p.r[7] = p.r[7].wrapping_add(0x00000004);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000614));
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.r[9] = p.r[9].wrapping_add(0x00000001);
                p.r[2] = if (p.r[9] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[10] = p.r[10].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8011D270 } else { 0x8011D264 };
            }
            0x8011D264 => {
                cyc += 3;
                p.r[2] = p.r[8] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8011D1FC } else { 0x8011D270 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8011D270 => {
                cyc += 4;
                p.r[2] = p.r[8];
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011D280 => {
                cyc += 5;
                p.r[5] = p.r[5] & 0xFF;
                p.r[3] = 0x80190000;
                p.r[3] = 0x8018D650;
                let b_taken = p.r[5] == 0u32;
                p.r[2] = p.r[4] << 2;
                cur_pc = if b_taken { 0x8011D29C } else { 0x8011D294 };
            }
            0x8011D294 => {
                cyc += 2;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80180FF4;
                cur_pc = 0x8011D29C;
            }
            0x8011D29C => {
                cyc += 11;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = 0x80187AD4;
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[2]);
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000118));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011D2C8 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000614));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.r[7] = 0x00000000;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[8] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8011D378; return; }
                cur_pc = 0x8011D2DC;
            }
            0x8011D2DC => {
                cyc += 7;
                p.r[11] = 0x00000001;
                p.r[10] = 0x80180000;
                p.r[10] = 0x80187A5C;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80187A20;
                p.r[9] = 0x80180000;
                p.r[9] = 0x80187AD4;
                cur_pc = 0x8011D2F8;
            }
            0x8011D2F8 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[9]);
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000118));
                                let b_taken = p.r[2] != p.r[4];
                cur_pc = if b_taken { 0x8011D350 } else { 0x8011D310 };
            }
            0x8011D310 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[3]);
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8011D32C } else { 0x8011D320 };
            }
            0x8011D320 => {
                cyc += 3;
                p.w8(p.r[5], p.r[11] as u8);
                p.r[7] = 0x00000001;
                cur_pc = 0x8011D344;
            }
            0x8011D32C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[3]);
                                let b_taken = p.r[2] != p.r[11];
                cur_pc = if b_taken { 0x8011D344 } else { 0x8011D33C };
            }
            0x8011D33C => {
                cyc += 2;
                p.w8(p.r[5], 0u32 as u8);
                p.r[7] = 0x00000001;
                cur_pc = 0x8011D344;
            }
            0x8011D344 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[10]);
                                p.w32(p.r[6], p.r[2]);
                cur_pc = 0x8011D350;
            }
            0x8011D350 => {
                cyc += 7;
                p.r[10] = p.r[10].wrapping_add(0x00000004);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000614));
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[2] = if (p.r[8] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[9] = p.r[9].wrapping_add(0x00000004);
                if b_taken { p.cycles = cyc; p.pc = 0x8011D378; return; }
                cur_pc = 0x8011D36C;
            }
            0x8011D36C => {
                cyc += 3;
                p.r[2] = p.r[7] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                if !b_taken { p.cycles = cyc; p.pc = 0x8011D378; return; }
                cur_pc = 0x8011D2F8;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011d378(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011D378 => {
                cyc += 4;
                p.r[2] = p.r[7];
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011D388 => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[7] = p.r[5];
                p.r[2] = 0x80180000;
                p.r[2] = 0x80181024;
                p.r[4] = p.r[4] << 2;
                p.r[5] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r32(p.r[5]);
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8011D428 } else { 0x8011D3B4 };
            }
            0x8011D3B4 => {
                cyc += 29;
                p.r[3] = p.r32(p.r[5]);
                p.r[2] = p.r32(p.r[7]);
                                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[2]);
                p.r[3] = p.r32(p.r[5]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000004));
                                p.w32(p.r[3].wrapping_add(0x000000AC), p.r[2]);
                p.r[3] = p.r32(p.r[5]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000008));
                                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[3] = p.r32(p.r[5]);
                p.r[2] = p.r16(p.r[6]) as u32;
                                p.w16(p.r[3].wrapping_add(0x000000A0), p.r[2] as u16);
                p.r[3] = p.r32(p.r[5]);
                p.r[2] = p.r16(p.r[6].wrapping_add(0x00000002)) as u32;
                                p.w16(p.r[3].wrapping_add(0x000000A2), p.r[2] as u16);
                p.r[3] = p.r32(p.r[5]);
                p.r[2] = p.r16(p.r[6].wrapping_add(0x00000004)) as u32;
                                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[4] = p.r32(p.r[5]);
                p.r[5] = p.r32(p.r[5]);
                p.r[4] = p.r[4].wrapping_add(0x000000A0);
                p.r[31] = 0x8011D428;
                p.r[5] = p.r[5].wrapping_add(0x00000080);
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x8011D428 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011D438 => {
                cyc += 41;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80181024;
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r32(p.r[4]);
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.w32(p.r[5], p.r[2]);
                p.r[2] = p.r32(p.r[4]);
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                                p.w32(p.r[5].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[4]);
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000B0));
                                p.w32(p.r[5].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[4]);
                                p.r[2] = p.r16(p.r[2].wrapping_add(0x000000A0)) as u32;
                                p.w16(p.r[6], p.r[2] as u16);
                p.r[2] = p.r32(p.r[4]);
                                p.r[2] = p.r16(p.r[2].wrapping_add(0x000000A2)) as u32;
                                p.w16(p.r[6].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4]);
                                p.r[2] = p.r16(p.r[2].wrapping_add(0x000000A4)) as u32;
                                p.w16(p.r[6].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4]);
                p.r[5] = p.r32(p.r[4]);
                p.r[4] = p.r[2].wrapping_add(0x000000A0);
                p.r[31] = 0x8011D4DC;
                p.r[5] = p.r[5].wrapping_add(0x00000080);
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x8011D4DC => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011D4EC => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80181024;
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011D508 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x0000065C)) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011D514 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x000005C8)) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011D520 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011D528 => {
                cyc += 8;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005E4));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                let b_taken = p.r[3] == p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                cur_pc = if b_taken { 0x8011D578 } else { 0x8011D548 };
            }
            0x8011D548 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8011D564 } else { 0x8011D554 };
            }
            0x8011D554 => {
                cyc += 2;
                let b_taken = p.r[3] == 0u32;
                p.r[18] = 0x0000004B;
                cur_pc = if b_taken { 0x8011D57C } else { 0x8011D55C };
            }
            0x8011D55C => {
                cyc += 2;
                p.r[18] = 0x00000078;
                cur_pc = 0x8011D57C;
            }
            0x8011D564 => {
                cyc += 3;
                p.r[2] = 0x00000002;
                let b_taken = p.r[3] == p.r[2];
                p.r[18] = 0x0000008C;
                cur_pc = if b_taken { 0x8011D57C } else { 0x8011D570 };
            }
            0x8011D570 => {
                cyc += 2;
                p.r[18] = 0x00000078;
                cur_pc = 0x8011D57C;
            }
            0x8011D578 => {
                cyc += 1;
                p.r[18] = 0x00000078;
                cur_pc = 0x8011D57C;
            }
            0x8011D57C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[16] = 0x00000000;
                cur_pc = if b_taken { 0x8011D5B4 } else { 0x8011D58C };
            }
            0x8011D58C => {
                cyc += 2;
                p.r[17] = 0x80190000;
                p.r[17] = 0x80189058;
                cur_pc = 0x8011D594;
            }
            0x8011D594 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x8011D5A0;
                p.r[5] = p.r[18];
                p.cycles = cyc; p.pc = 0x800FFECC; return;
            }
            0x8011D5A0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000854);
                cur_pc = if b_taken { 0x8011D594 } else { 0x8011D5B4 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8011D5B4 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011D5D0 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x000005E4), p.r[4]);
                p.r[31] = 0x8011D5E4;
                p.cycles = cyc; p.pc = 0x8011D528; return;
            }
            0x8011D5E4 => {
                cyc += 4;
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

pub fn f_8011d5f4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011D5F4 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005E4));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011D600 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5] << 16;
                p.r[17] = ((p.r[17] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x8011D624;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x8011D624 => {
                cyc += 9;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80180FFC;
                p.r[17] = p.r[17] << 2;
                p.r[17] = p.r[17].wrapping_add(p.r[3]);
                p.r[4] = p.r[2];
                p.r[5] = p.r[16];
                p.w32(p.r[17], p.r[16]);
                p.r[31] = 0x8011D648;
                p.cycles = cyc; p.pc = 0x8011D6A4; return;
            }
            0x8011D648 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011D660 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x8011D67C;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x8011D67C => {
                cyc += 10;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180FFC;
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[16]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011D6A4 => {
                cyc += 5;
                p.r[6] = 0x0000000C;
                p.w8(p.r[4].wrapping_add(0x00000109), p.r[6] as u8);
                p.r[2] = 0x00000001;
                let b_taken = p.r[5] == p.r[2];
                p.r[3] = 0x00000001;
                cur_pc = if b_taken { 0x8011D73C } else { 0x8011D6B8 };
            }
            0x8011D6B8 => {
                cyc += 3;
                p.r[2] = if (p.r[5] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8011D6D4 } else { 0x8011D6C4 };
            }
            0x8011D6C4 => {
                cyc += 2;
                let b_taken = p.r[5] == 0u32;
                cur_pc = if b_taken { 0x8011D6F4 } else { 0x8011D6CC };
            }
            0x8011D6CC => {
                cyc += 2;
                p.r[2] = 0x00000005;
                cur_pc = 0x8011D740;
            }
            0x8011D6D4 => {
                cyc += 3;
                p.r[2] = 0x00000002;
                let b_taken = p.r[5] == p.r[2];
                p.r[3] = 0x00000002;
                cur_pc = if b_taken { 0x8011D7B0 } else { 0x8011D6E0 };
            }
            0x8011D6E0 => {
                cyc += 3;
                p.r[2] = 0x00000003;
                let b_taken = p.r[5] == p.r[2];
                p.r[3] = 0x00000001;
                cur_pc = if b_taken { 0x8011D7F4 } else { 0x8011D6EC };
            }
            0x8011D6EC => {
                cyc += 2;
                cur_pc = 0x8011D73C;
            }
            0x8011D6F4 => {
                cyc += 18;
                p.r[2] = 0x00000005;
                p.w8(p.r[4].wrapping_add(0x000000E5), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x000000F8), p.r[2] as u8);
                p.r[2] = 0x00000006;
                p.w8(p.r[4].wrapping_add(0x000000FA), p.r[2] as u8);
                p.r[2] = 0x00000008;
                p.w8(p.r[4].wrapping_add(0x000000FC), p.r[2] as u8);
                p.r[2] = 0x00000007;
                p.w8(p.r[4].wrapping_add(0x000000FB), p.r[2] as u8);
                p.r[2] = 0x00000002;
                p.w8(p.r[4].wrapping_add(0x00000107), p.r[2] as u8);
                p.r[2] = 0x00000001;
                p.w8(p.r[4].wrapping_add(0x00000108), p.r[2] as u8);
                p.r[2] = 0x00000004;
                p.w8(p.r[4].wrapping_add(0x000000FD), p.r[6] as u8);
                p.w8(p.r[4].wrapping_add(0x000000F9), p.r[2] as u8);
                p.r[2] = 0x0000000A;
                cur_pc = 0x8011D844;
            }
            0x8011D73C => {
                cyc += 1;
                p.r[2] = 0x00000005;
                cur_pc = 0x8011D740;
            }
            0x8011D740 => {
                cyc += 28;
                p.w8(p.r[4].wrapping_add(0x000000E5), p.r[3] as u8);
                p.w8(p.r[4].wrapping_add(0x000000F8), p.r[2] as u8);
                p.r[2] = 0x00000006;
                p.w8(p.r[4].wrapping_add(0x000000FA), p.r[2] as u8);
                p.r[2] = 0x00000008;
                p.w8(p.r[4].wrapping_add(0x000000FC), p.r[2] as u8);
                p.r[2] = 0x00000007;
                p.w8(p.r[4].wrapping_add(0x000000FB), p.r[2] as u8);
                p.r[2] = 0x00000002;
                p.w8(p.r[4].wrapping_add(0x00000107), p.r[2] as u8);
                p.r[2] = 0x0000000D;
                p.w8(p.r[4].wrapping_add(0x00000108), p.r[3] as u8);
                p.w8(p.r[4].wrapping_add(0x000000FD), p.r[2] as u8);
                p.r[2] = 0x0000000B;
                p.w8(p.r[4].wrapping_add(0x000000FE), p.r[2] as u8);
                p.r[2] = 0x0000000E;
                p.w8(p.r[4].wrapping_add(0x000000F9), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x000000FF), p.r[2] as u8);
                p.r[2] = 0x00000009;
                p.w8(p.r[4].wrapping_add(0x00000102), p.r[2] as u8);
                p.r[2] = 0x00000003;
                p.w8(p.r[4].wrapping_add(0x00000103), p.r[2] as u8);
                p.r[2] = 0x00000004;
                p.w8(p.r[4].wrapping_add(0x00000104), p.r[2] as u8);
                p.r[2] = 0x0000000A;
                p.w8(p.r[4].wrapping_add(0x00000105), p.r[2] as u8);
                p.r[2] = 0x0000000C;
                cur_pc = 0x8011D844;
            }
            0x8011D7B0 => {
                cyc += 17;
                p.r[2] = 0x00000005;
                p.w8(p.r[4].wrapping_add(0x000000E5), p.r[3] as u8);
                p.w8(p.r[4].wrapping_add(0x000000F8), p.r[2] as u8);
                p.r[2] = 0x00000006;
                p.w8(p.r[4].wrapping_add(0x000000FA), p.r[2] as u8);
                p.r[2] = 0x00000008;
                p.w8(p.r[4].wrapping_add(0x000000FC), p.r[2] as u8);
                p.r[2] = 0x00000007;
                p.w8(p.r[4].wrapping_add(0x000000FB), p.r[2] as u8);
                p.r[2] = 0x00000001;
                p.w8(p.r[4].wrapping_add(0x00000107), p.r[3] as u8);
                p.w8(p.r[4].wrapping_add(0x00000108), p.r[2] as u8);
                p.r[2] = 0x00000004;
                p.w8(p.r[4].wrapping_add(0x000000FD), p.r[6] as u8);
                p.w8(p.r[4].wrapping_add(0x000000F9), p.r[2] as u8);
                p.r[2] = 0x0000000A;
                cur_pc = 0x8011D844;
            }
            0x8011D7F4 => {
                cyc += 20;
                p.r[2] = 0x00000003;
                p.w8(p.r[4].wrapping_add(0x000000E5), p.r[2] as u8);
                p.r[2] = 0x00000005;
                p.w8(p.r[4].wrapping_add(0x000000F8), p.r[2] as u8);
                p.r[2] = 0x00000006;
                p.w8(p.r[4].wrapping_add(0x000000FA), p.r[2] as u8);
                p.r[2] = 0x00000008;
                p.w8(p.r[4].wrapping_add(0x000000FC), p.r[2] as u8);
                p.r[2] = 0x00000007;
                p.w8(p.r[4].wrapping_add(0x000000FB), p.r[2] as u8);
                p.r[2] = 0x00000002;
                p.w8(p.r[4].wrapping_add(0x00000107), p.r[2] as u8);
                p.r[2] = 0x00000001;
                p.w8(p.r[4].wrapping_add(0x00000108), p.r[2] as u8);
                p.r[2] = 0x0000000A;
                p.w8(p.r[4].wrapping_add(0x000000FD), p.r[2] as u8);
                p.r[2] = 0x00000009;
                p.w8(p.r[4].wrapping_add(0x000000F9), p.r[2] as u8);
                p.r[2] = 0x00000004;
                p.w8(p.r[4].wrapping_add(0x000000FF), 0u32 as u8);
                cur_pc = 0x8011D844;
            }
            0x8011D844 => {
                cyc += 4;
                p.w8(p.r[4].wrapping_add(0x00000100), p.r[2] as u8);
                p.w8(p.r[4].wrapping_add(0x00000101), p.r[2] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011D854 => {
                cyc += 3;
                p.r[2] = 0x00000070;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = if (p.r[4] as i32) < 113 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x8011D8B0; return; }
                cur_pc = 0x8011D860;
            }
            0x8011D860 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8011D880; return; }
                cur_pc = 0x8011D868;
            }
            0x8011D868 => {
                cyc += 2;
                let b_taken = p.r[4] == 0u32;
                p.r[2] = 0x00000030;
                if b_taken { p.cycles = cyc; p.pc = 0x8011D8B0; return; }
                cur_pc = 0x8011D870;
            }
            0x8011D870 => {
                cyc += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x8011D8B4; return; }
                cur_pc = 0x8011D878;
            }
            0x8011D878 => {
                cyc += 2;
                p.r[2] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011D8B4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011d880(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011D880 => {
                cyc += 3;
                p.r[2] = 0x000000B0;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = if (p.r[4] as i32) < 177 { 1 } else { 0 };
                cur_pc = if b_taken { 0x8011D8B0 } else { 0x8011D88C };
            }
            0x8011D88C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000A0;
                cur_pc = if b_taken { 0x8011D8A4 } else { 0x8011D894 };
            }
            0x8011D894 => {
                cyc += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8011D8B4 } else { 0x8011D89C };
            }
            0x8011D89C => {
                cyc += 2;
                p.r[2] = 0x00000000;
                cur_pc = 0x8011D8B4;
            }
            0x8011D8A4 => {
                cyc += 3;
                p.r[2] = 0x000000C0;
                let b_taken = p.r[4] != p.r[2];
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x8011D8B4 } else { 0x8011D8B0 };
            }
            0x8011D8B0 => {
                cyc += 1;
                p.r[2] = 0x00000001;
                cur_pc = 0x8011D8B4;
            }
            0x8011D8B4 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011D8BC => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180FF4;
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011D8D8 => {
                cyc += 7;
                p.r[2] = 0x80190000;
                p.r[2] = 0x8018D650;
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011D8F4 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000614));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.r[6] = 0xFFFFFFFF;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x8011D93C } else { 0x8011D908 };
            }
            0x8011D908 => {
                cyc += 3;
                p.r[7] = p.r[2];
                p.r[5] = 0x80180000;
                p.r[5] = 0x80187A98;
                cur_pc = 0x8011D914;
            }
            0x8011D914 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[5]);
                                let b_taken = p.r[2] != p.r[4];
                cur_pc = if b_taken { 0x8011D92C } else { 0x8011D924 };
            }
            0x8011D924 => {
                cyc += 2;
                p.r[6] = p.r[3];
                cur_pc = 0x8011D93C;
            }
            0x8011D92C => {
                cyc += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8011D914 } else { 0x8011D93C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8011D93C => {
                cyc += 4;
                p.r[2] = p.r[6];
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011D94C => {
                cyc += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005E4));
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 2 { 1 } else { 0 };
                cur_pc = if b_taken { 0x8011D978 } else { 0x8011D95C };
            }
            0x8011D95C => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000004B;
                cur_pc = if b_taken { 0x8011D984 } else { 0x8011D964 };
            }
            0x8011D964 => {
                cyc += 3;
                p.r[2] = 0x00000002;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x0000004B;
                cur_pc = if b_taken { 0x8011D980 } else { 0x8011D970 };
            }
            0x8011D970 => {
                cyc += 2;
                cur_pc = 0x8011D984;
            }
            0x8011D978 => {
                cyc += 2;
                p.r[2] = 0x00000078;
                cur_pc = 0x8011D984;
            }
            0x8011D980 => {
                cyc += 1;
                p.r[2] = 0x0000008C;
                cur_pc = 0x8011D984;
            }
            0x8011D984 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011D98C => {
                cyc += 5;
                p.r[5] = p.r[5] & 0xFF;
                p.r[3] = 0x80190000;
                p.r[3] = 0x80188B38;
                let b_taken = p.r[5] == 0u32;
                p.r[2] = p.r[4] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x8011D9A8; return; }
                cur_pc = 0x8011D9A0;
            }
            0x8011D9A0 => {
                cyc += 2;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80180FEC;
                p.cycles = cyc; p.pc = 0x8011D9A8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011d9a8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011D9A8 => {
                cyc += 5;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[6] = p.r32(p.r[2]);
                                let b_taken = p.r[6] == 0u32;
                cur_pc = if b_taken { 0x8011DA14 } else { 0x8011D9BC };
            }
            0x8011D9BC => {
                cyc += 7;
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000011C));
                                p.r[2] = p.r8(p.r[5]) as u32;
                p.r[3] = 0x00000001;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x8011DA14 } else { 0x8011D9D8 };
            }
            0x8011D9D8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000014)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 7;
                cur_pc = if b_taken { 0x8011DA14 } else { 0x8011D9E8 };
            }
            0x8011D9E8 => {
                cyc += 11;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = p.r8(p.r[5].wrapping_add(0x00000014)) as u32;
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00007C6E), p.r[3] as u16);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x0000011C));
                                p.w8(p.r[2].wrapping_add(0x00000014), 0u32 as u8);
                cur_pc = 0x8011DA14;
            }
            0x8011DA14 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011DA1C => {
                cyc += 3;
                p.r[5] = p.r[5] & 0xFF;
                let b_taken = p.r[5] == 0u32;
                p.r[2] = p.r[4] << 2;
                cur_pc = if b_taken { 0x8011DA60 } else { 0x8011DA28 };
            }
            0x8011DA28 => {
                cyc += 14;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80180FEC;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[2]);
                p.r[2] = p.r[4] << 7;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = (p.r16(p.r[1].wrapping_add(0x00007C6E)) as i16 as i32) as u32;
                cur_pc = 0x8011DA98;
            }
            0x8011DA60 => {
                cyc += 14;
                p.r[3] = 0x80190000;
                p.r[3] = 0x80188B38;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[2]);
                p.r[2] = p.r[4] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = (p.r16(p.r[1].wrapping_add(0xFFFF906A)) as i16 as i32) as u32;
                cur_pc = 0x8011DA98;
            }
            0x8011DA98 => {
                cyc += 3;
                                let b_taken = p.r[4] == 0u32;
                cur_pc = if b_taken { 0x8011DACC } else { 0x8011DAA4 };
            }
            0x8011DAA4 => {
                cyc += 2;
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x8011DACC } else { 0x8011DAAC };
            }
            0x8011DAAC => {
                cyc += 7;
                p.r[5] = p.r32(p.r[3].wrapping_add(0x0000011C));
                                p.r[2] = p.r8(p.r[5]) as u32;
                p.r[3] = 0x00000001;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x8011DACC } else { 0x8011DAC8 };
            }
            0x8011DAC8 => {
                cyc += 1;
                p.w8(p.r[5].wrapping_add(0x00000014), p.r[4] as u8);
                cur_pc = 0x8011DACC;
            }
            0x8011DACC => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011DAD4 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005D4));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011DAE0 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005D8));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011DAEC => {
                cyc += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x000005D0)) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011DAF8 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x00000001;
                p.r[4] = 0x80180000;
                p.r[4] = 0x80187B10;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x000005D0), p.r[2]);
                p.r[31] = 0x8011DB18;
                p.r[5] = 0x00000007;
                p.cycles = cyc; p.pc = 0x800E7380; return;
            }
            0x8011DB18 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005D8));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x000005D8), p.r[2]);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8011DB38 } else { 0x8011DB34 };
            }
            0x8011DB34 => {
                cyc += 1;
                p.w32(p.r[28].wrapping_add(0x000005D8), 0u32);
                cur_pc = 0x8011DB38;
            }
            0x8011DB38 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011DB48 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[4] = 0x80180000;
                p.r[4] = 0x80187B10;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x000005D0), 0u32);
                p.r[31] = 0x8011DB64;
                p.r[5] = 0x00000002;
                p.cycles = cyc; p.pc = 0x800E7380; return;
            }
            0x8011DB64 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011DB74 => {
                cyc += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFA8);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[16]);
                p.r[16] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[30]);
                p.r[30] = p.r[6];
                p.r[2] = p.r[30] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[18]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[17]);
                if b_taken { p.cycles = cyc; p.pc = 0x8011DBE0; return; }
                cur_pc = 0x8011DBB0;
            }
            0x8011DBB0 => {
                cyc += 12;
                p.r[17] = p.r32(p.r[16].wrapping_add(0x00000090));
                p.r[8] = p.r32(p.r[16].wrapping_add(0x0000008C));
                p.r[18] = p.r[16].wrapping_add(0x0000009C);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[8]);
                p.r[2] = p.r16(p.r[16]) as u32;
                p.r[22] = p.r[16].wrapping_add(0x000006DC);
                p.r[23] = p.r[16].wrapping_add(0x000000D0);
                p.r[8] = p.r[16].wrapping_add(0x0000014C);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[8]);
                p.r[8] = p.r[16].wrapping_add(0x00000234);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[8]);
                p.cycles = cyc; p.pc = 0x8011DC08; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011dbe0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011DBE0 => {
                cyc += 10;
                p.r[18] = p.r[16].wrapping_add(0x0000006C);
                p.r[8] = p.r[16].wrapping_add(0x000004FC);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[8]);
                p.r[17] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[22] = p.r[16].wrapping_add(0x0000071C);
                p.r[8] = p.r[16].wrapping_add(0x000000D8);
                p.r[23] = p.r[16].wrapping_add(0x00000044);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000028), 0u32);
                cur_pc = 0x8011DC08;
            }
            0x8011DC08 => {
                cyc += 3;
                p.r[2] = p.r[2] << 16;
                p.r[31] = 0x8011DC14;
                p.r[19] = ((p.r[2] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x8011DC14 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[22].wrapping_add(0x00000020);
                cur_pc = if b_taken { 0x8011DC2C } else { 0x8011DC1C };
            }
            0x8011DC1C => {
                cyc += 2;
                p.r[31] = 0x8011DC24;
                p.r[4] = p.r[22].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x8011DC24 => {
                cyc += 2;
                cur_pc = 0x8011DC34;
            }
            0x8011DC2C => {
                cyc += 2;
                p.r[31] = 0x8011DC34;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x8011DC34 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005F0));
                p.r[2] = 0x00000004;
                let b_taken = p.r[3] != p.r[2];
                p.r[21] = 0x00000000;
                cur_pc = if b_taken { 0x8011DC4C } else { 0x8011DC44 };
            }
            0x8011DC44 => {
                cyc += 2;
                p.r[20] = 0x00000000;
                cur_pc = 0x8011DC60;
            }
            0x8011DC4C => {
                cyc += 2;
                p.r[31] = 0x8011DC54;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x8011DC54 => {
                cyc += 2;
                p.r[31] = 0x8011DC5C;
                p.r[21] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x8011DC5C => {
                cyc += 1;
                p.r[20] = p.r[2];
                cur_pc = 0x8011DC60;
            }
            0x8011DC60 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8011DCB0 } else { 0x8011DC70 };
            }
            0x8011DC70 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000022)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8011DCB0 } else { 0x8011DC80 };
            }
            0x8011DC80 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000021)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8011DCB0 } else { 0x8011DC90 };
            }
            0x8011DC90 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x00000001;
                cur_pc = if b_taken { 0x8011DCB0 } else { 0x8011DCA0 };
            }
            0x8011DCA0 => {
                cyc += 4;
                p.r[5] = p.r[21];
                p.r[6] = p.r[20];
                p.r[31] = 0x8011DCB0;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x8011DCB0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000013)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000007;
                cur_pc = if b_taken { 0x8011DCD4 } else { 0x8011DCC0 };
            }
            0x8011DCC0 => {
                cyc += 4;
                p.r[5] = p.r[21];
                p.r[6] = p.r[20];
                p.r[31] = 0x8011DCD0;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x8011DCD0 => {
                cyc += 1;
                p.w8(p.r[18].wrapping_add(0x00000013), 0u32 as u8);
                cur_pc = 0x8011DCD4;
            }
            0x8011DCD4 => {
                cyc += 3;
                p.r[2] = p.r[30] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8011DDB8; return; }
                cur_pc = 0x8011DCE0;
            }
            0x8011DCE0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000000E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000015;
                cur_pc = if b_taken { 0x8011DD0C } else { 0x8011DCF0 };
            }
            0x8011DCF0 => {
                cyc += 5;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[19]);
                p.r[5] = p.r[21];
                p.r[6] = p.r[20];
                p.r[31] = 0x8011DD04;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3398; return;
            }
            0x8011DD04 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8011DD14; return;
            }
            0x8011DD0C => {
                cyc += 2;
                p.r[31] = 0x8011DD14;
                p.r[5] = p.r[19];
                p.cycles = cyc; p.pc = 0x800D3490; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011dd14(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011DD14 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000001A)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8011DD34 } else { 0x8011DD24 };
            }
            0x8011DD24 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000022)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8011DD6C } else { 0x8011DD34 };
            }
            0x8011DD34 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000000E)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x00000020;
                cur_pc = if b_taken { 0x8011DD6C } else { 0x8011DD44 };
            }
            0x8011DD44 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[16]) as u32;
                p.r[5] = p.r[21];
                p.r[6] = p.r[20];
                p.r[7] = 0x00000063;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[31] = 0x8011DD64;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x800D3244; return;
            }
            0x8011DD64 => {
                cyc += 2;
                cur_pc = 0x8011DDB8;
            }
            0x8011DD6C => {
                cyc += 2;
                let b_taken = p.r[19] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8011DD94 } else { 0x8011DD74 };
            }
            0x8011DD74 => {
                cyc += 2;
                p.r[31] = 0x8011DD7C;
                p.cycles = cyc; p.pc = 0x800D386C; return;
            }
            0x8011DD7C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000020;
                cur_pc = if b_taken { 0x8011DD90 } else { 0x8011DD88 };
            }
            0x8011DD88 => {
                cyc += 2;
                p.r[31] = 0x8011DD90;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800D328C; return;
            }
            0x8011DD90 => {
                cyc += 1;
                p.r[2] = 0x00000001;
                cur_pc = 0x8011DD94;
            }
            0x8011DD94 => {
                cyc += 2;
                let b_taken = p.r[19] != p.r[2];
                cur_pc = if b_taken { 0x8011DDB8 } else { 0x8011DD9C };
            }
            0x8011DD9C => {
                cyc += 2;
                p.r[31] = 0x8011DDA4;
                p.cycles = cyc; p.pc = 0x800D3878; return;
            }
            0x8011DDA4 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000020;
                cur_pc = if b_taken { 0x8011DDB8 } else { 0x8011DDB0 };
            }
            0x8011DDB0 => {
                cyc += 2;
                p.r[31] = 0x8011DDB8;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800D328C; return;
            }
            0x8011DDB8 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[22].wrapping_add(0x0000000A)) as u32;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8011DDD4 } else { 0x8011DDD0 };
            }
            0x8011DDD0 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8011DDD4;
            }
            0x8011DDD4 => {
                cyc += 9;
                p.r[4] = p.r[2] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[8].wrapping_add(0x000000B8));
                p.r[4] = p.r[4] << 3;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] << 2;
                p.op_div(p.r[4], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x8011DDFC } else { 0x8011DDF8 };
            }
            0x8011DDF8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8011DDF8); return;
            }
            0x8011DDFC => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x8011DE14 } else { 0x8011DE08 };
            }
            0x8011DE08 => {
                cyc += 2;
                let b_taken = p.r[4] != p.r[1];
                cur_pc = if b_taken { 0x8011DE14 } else { 0x8011DE10 };
            }
            0x8011DE10 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8011DE10); return;
            }
            0x8011DE14 => {
                cyc += 12;
                p.r[4] = p.lo;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[6] = p.r16(p.r[22].wrapping_add(0x0000000A)) as u32;
                p.r[7] = p.r8(p.r[23].wrapping_add(0x0000000D)) as u32;
                p.r[2] = p.r8(p.r[23].wrapping_add(0x0000000E)) as u32;
                p.r[16] = 0xFFFFFFFF;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r8(p.r[23].wrapping_add(0x00000012)) as u32;
                p.r[6] = p.r[6] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.r[31] = 0x8011DE44;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.cycles = cyc; p.pc = 0x800D31A4; return;
            }
            0x8011DE44 => {
                cyc += 4;
                p.r[7] = p.r[2];
                p.r[2] = 0x00000070;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = if (p.r[17] as i32) < 113 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x8011DF78; return; }
                cur_pc = 0x8011DE54;
            }
            0x8011DE54 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000030;
                p.cycles = cyc; p.pc = if b_taken { 0x8011DEC8 } else { 0x8011DE5C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011de5c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011DE5C => {
                cyc += 2;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = if (p.r[17] as i32) < 49 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x8011DF58; return; }
                cur_pc = 0x8011DE64;
            }
            0x8011DE64 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000010;
                cur_pc = if b_taken { 0x8011DE90 } else { 0x8011DE6C };
            }
            0x8011DE6C => {
                cyc += 2;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = if (p.r[17] as i32) < 17 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x8011DF48; return; }
                cur_pc = 0x8011DE74;
            }
            0x8011DE74 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0xFFFFFFFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8011DFB8; return; }
                cur_pc = 0x8011DE7C;
            }
            0x8011DE7C => {
                cyc += 3;
                p.r[2] = 0x00000020;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = 0xFFFFFFFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8011DF50; return; }
                cur_pc = 0x8011DE88;
            }
            0x8011DE88 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8011DFB8; return;
            }
            0x8011DE90 => {
                cyc += 3;
                p.r[2] = 0x00000050;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = if (p.r[17] as i32) < 81 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x8011DF68; return; }
                cur_pc = 0x8011DE9C;
            }
            0x8011DE9C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000040;
                cur_pc = if b_taken { 0x8011DEB4 } else { 0x8011DEA4 };
            }
            0x8011DEA4 => {
                cyc += 2;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = 0xFFFFFFFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8011DF60; return; }
                cur_pc = 0x8011DEAC;
            }
            0x8011DEAC => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8011DFB8; return;
            }
            0x8011DEB4 => {
                cyc += 3;
                p.r[2] = 0x00000060;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = 0xFFFFFFFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8011DF70; return; }
                cur_pc = 0x8011DEC0;
            }
            0x8011DEC0 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8011DFB8; return;
            }
            0x8011DEC8 => {
                cyc += 3;
                p.r[2] = 0x000000B0;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = if (p.r[17] as i32) < 177 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x8011DF98; return; }
                cur_pc = 0x8011DED4;
            }
            0x8011DED4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000090;
                cur_pc = if b_taken { 0x8011DF10 } else { 0x8011DEDC };
            }
            0x8011DEDC => {
                cyc += 2;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = if (p.r[17] as i32) < 145 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x8011DF88; return; }
                cur_pc = 0x8011DEE4;
            }
            0x8011DEE4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000080;
                cur_pc = if b_taken { 0x8011DEFC } else { 0x8011DEEC };
            }
            0x8011DEEC => {
                cyc += 2;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = 0xFFFFFFFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8011DF80; return; }
                cur_pc = 0x8011DEF4;
            }
            0x8011DEF4 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8011DFB8; return;
            }
            0x8011DEFC => {
                cyc += 3;
                p.r[2] = 0x000000A0;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = 0xFFFFFFFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8011DF90; return; }
                cur_pc = 0x8011DF08;
            }
            0x8011DF08 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8011DFB8; return;
            }
            0x8011DF10 => {
                cyc += 3;
                p.r[2] = 0x000000D0;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = if (p.r[17] as i32) < 209 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x8011DFA8; return; }
                cur_pc = 0x8011DF1C;
            }
            0x8011DF1C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000C0;
                if b_taken { p.cycles = cyc; p.pc = 0x8011DF34; return; }
                cur_pc = 0x8011DF24;
            }
            0x8011DF24 => {
                cyc += 2;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = 0xFFFFFFFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8011DFA0; return; }
                cur_pc = 0x8011DF2C;
            }
            0x8011DF2C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8011DFB8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011df34(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011DF34 => {
                cyc += 3;
                p.r[2] = 0x000000E0;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x8011DFB0 } else { 0x8011DF40 };
            }
            0x8011DF40 => {
                cyc += 2;
                cur_pc = 0x8011DFB8;
            }
            0x8011DF48 => {
                cyc += 2;
                p.r[16] = 0x0000003C;
                cur_pc = 0x8011DFB4;
            }
            0x8011DF50 => {
                cyc += 2;
                p.r[16] = 0x00000024;
                cur_pc = 0x8011DFB4;
            }
            0x8011DF58 => {
                cyc += 2;
                p.r[16] = 0x00000026;
                cur_pc = 0x8011DFB4;
            }
            0x8011DF60 => {
                cyc += 2;
                p.r[16] = 0x00000028;
                cur_pc = 0x8011DFB4;
            }
            0x8011DF68 => {
                cyc += 2;
                p.r[16] = 0x0000002A;
                cur_pc = 0x8011DFB4;
            }
            0x8011DF70 => {
                cyc += 2;
                p.r[16] = 0x0000002C;
                cur_pc = 0x8011DFB4;
            }
            0x8011DF78 => {
                cyc += 2;
                p.r[16] = 0x0000002E;
                cur_pc = 0x8011DFB4;
            }
            0x8011DF80 => {
                cyc += 2;
                p.r[16] = 0x00000030;
                cur_pc = 0x8011DFB4;
            }
            0x8011DF88 => {
                cyc += 2;
                p.r[16] = 0x00000032;
                cur_pc = 0x8011DFB4;
            }
            0x8011DF90 => {
                cyc += 2;
                p.r[16] = 0x00000034;
                cur_pc = 0x8011DFB4;
            }
            0x8011DF98 => {
                cyc += 2;
                p.r[16] = 0x00000036;
                cur_pc = 0x8011DFB4;
            }
            0x8011DFA0 => {
                cyc += 2;
                p.r[16] = 0x00000038;
                cur_pc = 0x8011DFB4;
            }
            0x8011DFA8 => {
                cyc += 2;
                p.r[16] = 0x0000003A;
                cur_pc = 0x8011DFB4;
            }
            0x8011DFB0 => {
                cyc += 1;
                p.r[16] = 0x00000041;
                cur_pc = 0x8011DFB4;
            }
            0x8011DFB4 => {
                cyc += 1;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x8011DFB8;
            }
            0x8011DFB8 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x8011E000; return; }
                cur_pc = 0x8011DFC0;
            }
            0x8011DFC0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18]) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x8011DFE4 } else { 0x8011DFD0 };
            }
            0x8011DFD0 => {
                cyc += 3;
                p.r[5] = p.r[21];
                p.r[31] = 0x8011DFDC;
                p.r[6] = p.r[20];
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x8011DFDC => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8011E000; return;
            }
            0x8011DFE4 => {
                cyc += 2;
                p.r[31] = 0x8011DFEC;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800D3638; return;
            }
            0x8011DFEC => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8011E000; return; }
                cur_pc = 0x8011DFF8;
            }
            0x8011DFF8 => {
                cyc += 2;
                p.r[31] = 0x8011E000;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800D3464; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

