// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8013EB78 {
        if v_pc >= 0x8013D988 && v_pc <= 0x8013DB98 { f_8013d988(p); return; }
        if v_pc >= 0x8013DBF4 && v_pc <= 0x8013DDA4 { f_8013dbf4(p); return; }
        if v_pc >= 0x8013DDC4 && v_pc <= 0x8013DFC4 { f_8013ddc4(p); return; }
        if v_pc >= 0x8013DFE8 && v_pc <= 0x8013E1CC { f_8013dfe8(p); return; }
        if v_pc >= 0x8013E1FC && v_pc <= 0x8013E3E4 { f_8013e1fc(p); return; }
        if v_pc >= 0x8013E3FC && v_pc <= 0x8013E65C { f_8013e3fc(p); return; }
        if v_pc >= 0x8013E680 && v_pc <= 0x8013E8B0 { f_8013e680(p); return; }
        if v_pc >= 0x8013E8CC && v_pc <= 0x8013EB6C { f_8013e8cc(p); return; }
    } else {
        if v_pc >= 0x8013EB78 && v_pc <= 0x8013EE28 { f_8013eb78(p); return; }
        if v_pc >= 0x8013EE34 && v_pc <= 0x8013F068 { f_8013ee34(p); return; }
        if v_pc >= 0x8013F0EC && v_pc <= 0x8013F344 { f_8013f0ec(p); return; }
        if v_pc >= 0x8013F348 && v_pc <= 0x8013F5EC { f_8013f348(p); return; }
        if v_pc >= 0x8013F5F4 && v_pc <= 0x8013F814 { f_8013f5f4(p); return; }
        if v_pc >= 0x8013F824 && v_pc <= 0x8013FA1C { f_8013f824(p); return; }
        if v_pc >= 0x8013FAA4 && v_pc <= 0x8013FD14 { f_8013faa4(p); return; }
        if v_pc >= 0x8013FD1C && v_pc <= 0x8013FEB4 { f_8013fd1c(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_8013d988(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013D988 => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013D994 => {
                p.cycles += 3;
                p.r[10] = 0u32.wrapping_add(0x000000A0);
                let j_tgt = p.r[10];
                p.r[9] = 0u32.wrapping_add(0x00000017);
                p.pc = j_tgt;
                return;
            }
            0x8013D9A4 => {
                p.cycles += 3;
                p.r[10] = 0u32.wrapping_add(0x000000A0);
                let j_tgt = p.r[10];
                p.r[9] = 0u32.wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x8013D9B4 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[4] = 0u32 | 0xE;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[31] = 0x8013D9D8;
                p.w8(p.r[29].wrapping_add(0x00000010), p.r[16] as u8);
                p.pc = 0x8013A72C;
                return;
            }
            0x8013D9D8 => {
                p.cycles += 3;
                p.r[2] = p.r[16] & 0x100;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16] & 0x20;
                p.pc = if b_taken { 0x8013DA24 } else { 0x8013D9E4 };
            }
            0x8013D9E4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8013D9FC } else { 0x8013D9EC };
            }
            0x8013D9EC => {
                p.cycles += 4;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFB060), 0u32);
                p.pc = 0x8013DA04;
            }
            0x8013D9FC => {
                p.cycles += 2;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFB060), p.r[2]);
                p.pc = 0x8013DA04;
            }
            0x8013DA04 => {
                p.cycles += 4;
                p.r[4] = 0x80140000;
                p.r[4] = p.r[4].wrapping_add(0xFFFFDAA8);
                p.r[31] = 0x8013DA14;
                p.pc = 0x8013AB4C;
                return;
            }
            0x8013DA14 => {
                p.cycles += 4;
                p.r[4] = 0x80140000;
                p.r[4] = p.r[4].wrapping_add(0xFFFFDD78);
                p.r[31] = 0x8013DA24;
                p.pc = 0x8013A6FC;
                return;
            }
            0x8013DA24 => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0x1B;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8013DA34;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013A72C;
                return;
            }
            0x8013DA34 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013DA48 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[5] = 0x80200000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFFAD34));
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[1] = 0x80200000;
                p.w32(p.r[1].wrapping_add(0xFFFF8AB4), 0u32);
                p.r[1] = 0x80200000;
                p.w32(p.r[1].wrapping_add(0xFFFF8AAC), 0u32);
                p.r[1] = 0x80200000;
                p.w32(p.r[1].wrapping_add(0xFFFF8AA8), 0u32);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002D0C), 0u32);
                p.r[31] = 0x8013DA80;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013DC54;
                return;
            }
            0x8013DA80 => {
                p.cycles += 10;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFB888), 0u32);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0xFFFFB058), 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.w32(p.r[1].wrapping_add(0x00005B04), 0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013DAA8 => {
                p.cycles += 18;
                p.r[2] = 0x80200000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFF8AAC));
                p.r[3] = 0x80200000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFAC64));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r[2] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = 0u32 | 0x2;
                p.w16(p.r[2].wrapping_add(0x00000000), p.r[3] as u16);
                p.r[2] = 0x80200000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFF8AA8));
                p.r[3] = 0x801B0000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFB840));
                p.r[1] = 0x80200000;
                p.w32(p.r[1].wrapping_add(0xFFFF8AAC), p.r[2]);
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x8013DAF8 } else { 0x8013DAF0 };
            }
            0x8013DAF0 => {
                p.cycles += 2;
                let j_tgt = p.r[3];
                p.r[31] = 0x8013DAF8;
                p.pc = j_tgt;
                return;
            }
            0x8013DAF8 => {
                p.cycles += 6;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002D0C), 0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013DB10 => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[7].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[31] = 0x8013DB38;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x8013DD58;
                return;
            }
            0x8013DB38 => {
                p.cycles += 24;
                p.r[16] = p.r[16] & 0x1;
                p.r[1] = 0x80200000;
                p.w32(p.r[1].wrapping_add(0xFFFFAC54), 0u32);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFB840), p.r[17]);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFB05C), p.r[16]);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002B24), 0u32);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFB934), 0u32);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0xFFFFB058), 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.w32(p.r[1].wrapping_add(0x00005B04), 0u32);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFB844), p.r[18]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013DB98 => {
                p.cycles += 23;
                p.r[5] = 0x82080000;
                p.r[5] = p.r[5] | 0x2083;
                p.r[2] = 0x80200000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFAD34));
                p.r[6] = 0x80200000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0xFFFFAC64));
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
                p.r[4] = 0u32 | 0x4;
                p.r[3] = (p.r16(p.r[2].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000006)) as u32;
                let b_taken = p.r[3] == p.r[4];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.pc = if b_taken { 0x8013DBFC } else { 0x8013DBF4 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013dbf4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013DBF4 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x8013DC48;
            }
            0x8013DBFC => {
                p.cycles += 4;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8013DC38 } else { 0x8013DC0C };
            }
            0x8013DC0C => {
                p.cycles += 2;
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r[4].wrapping_add(p.r[5]);
                p.pc = 0x8013DC14;
            }
            0x8013DC14 => {
                p.cycles += 9;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[3] = 0x80200000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFAC64));
                p.r[2] = p.r[2] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[2].wrapping_add(0x00000000), 0u32 as u16);
                p.r[2] = if (p.r[4] as i32) < (p.r[6] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[4].wrapping_add(p.r[5]);
                p.pc = if b_taken { 0x8013DC14 } else { 0x8013DC38 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013DC38 => {
                p.cycles += 4;
                p.r[2] = p.r[4].wrapping_add(p.r[5]);
                p.r[1] = 0x80200000;
                p.w32(p.r[1].wrapping_add(0xFFFF8AB4), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013DC48;
            }
            0x8013DC48 => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013DC54 => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                let b_taken = p.r[5] == 0u32;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8013DC88 } else { 0x8013DC60 };
            }
            0x8013DC60 => {
                p.cycles += 10;
                p.r[2] = p.r[6].wrapping_add(p.r[4]);
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[3] = 0x80200000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFAC64));
                p.r[2] = p.r[2] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000000), 0u32);
                p.r[2] = if p.r[6] < p.r[5] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8013DC60 } else { 0x8013DC88 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013DC88 => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013DC94 => {
                p.cycles += 12;
                p.r[7] = p.r[4].wrapping_add(0u32);
                p.r[2] = 0x80200000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFF8AB4));
                p.r[3] = 0x80200000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFAC64));
                p.r[2] = p.r[2] << 5;
                p.r[6] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r16(p.r[6].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x1;
                p.r[2] = p.r[2] & 0xFFFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[8] = p.r[5].wrapping_add(0u32);
                p.pc = if b_taken { 0x8013DCF8 } else { 0x8013DCC4 };
            }
            0x8013DCC4 => {
                p.cycles += 6;
                p.r[2] = 0x80200000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFAC58));
                p.r[1] = 0x80200000;
                p.w32(p.r[1].wrapping_add(0xFFFF8AB4), 0u32);
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013DCE0 } else { 0x8013DCDC };
            }
            0x8013DCDC => {
                p.cycles += 1;
                p.w16(p.r[6].wrapping_add(0x00000000), 0u32 as u16);
                p.pc = 0x8013DCE0;
            }
            0x8013DCE0 => {
                p.cycles += 6;
                p.r[2] = 0x80200000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFF8AB4));
                p.r[3] = 0x80200000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFAC64));
                p.r[2] = p.r[2] << 5;
                p.r[6] = p.r[2].wrapping_add(p.r[3]);
                p.pc = 0x8013DCF8;
            }
            0x8013DCF8 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[6].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x2;
                p.r[2] = p.r[2] & 0xFFFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8013DD50 } else { 0x8013DD0C };
            }
            0x8013DD0C => {
                p.cycles += 17;
                p.r[2] = 0u32 | 0x4;
                p.w16(p.r[6].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0u32);
                p.r[4] = 0x80200000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFAD34));
                p.r[3] = 0x80200000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFAC64));
                p.r[5] = 0x80200000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFF8AB4));
                p.r[4] = p.r[4] << 5;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[3] = p.r[5] << 6;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                p.r[3] = p.r[3] << 5;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[4]);
                p.w32(p.r[8].wrapping_add(0x00000000), p.r[6]);
                p.pc = 0x8013DD50;
            }
            0x8013DD50 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013DD58 => {
                p.cycles += 8;
                p.r[1] = 0x80200000;
                p.w32(p.r[1].wrapping_add(0xFFFFAC5C), p.r[4]);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFB938), p.r[5]);
                p.r[1] = 0x80200000;
                p.w32(p.r[1].wrapping_add(0xFFFFAC58), p.r[6]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013DD78 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002D0C));
                p.r[4] = 0u32 | 0x1;
                let b_taken = p.r[2] == p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.pc = if b_taken { 0x8013E6E0 } else { 0x8013DD90 };
                if b_taken { return; }
            }
            0x8013DD90 => {
                p.cycles += 5;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFB05C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013DE04 } else { 0x8013DDA4 };
                if b_taken { return; }
            }
            0x8013DDA4 => {
                p.cycles += 8;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006F6C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[3] = 0x01000000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013DE04 } else { 0x8013DDC4 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013ddc4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013DDC4 => {
                p.cycles += 6;
                p.r[2] = 0x80200000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFAC54));
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFB888), p.r[4]);
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013DDF4 } else { 0x8013DDDC };
            }
            0x8013DDDC => {
                p.cycles += 6;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002DC8));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002DC8), p.r[2]);
                p.pc = 0x8013DDF4;
            }
            0x8013DDF4 => {
                p.cycles += 4;
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006F94), p.r[4]);
                p.pc = 0x8013E6E0;
                return;
            }
            0x8013DE04 => {
                p.cycles += 2;
                p.r[31] = 0x8013DE0C;
                p.r[5] = p.r[29].wrapping_add(0x00000030);
                p.pc = 0x8013A6C4;
                return;
            }
            0x8013DE0C => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x5;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x8013E6E0 } else { 0x8013DE18 };
                if b_taken { return; }
            }
            0x8013DE18 => {
                p.cycles += 9;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000030)) as u32;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000031)) as u32;
                p.w16(p.r[29].wrapping_add(0x00000022), p.r[2] as u16);
                p.w16(p.r[29].wrapping_add(0x00000024), p.r[3] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000022)) as u32;
                                p.r[2] = p.r[2] & 0x4;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x8013DE4C } else { 0x8013DE3C };
            }
            0x8013DE3C => {
                p.cycles += 4;
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006F94), p.r[2]);
                p.pc = 0x8013E6E0;
                return;
            }
            0x8013DE4C => {
                p.cycles += 12;
                p.r[2] = 0x80200000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFF8AA8));
                p.r[3] = 0x80200000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFAC64));
                p.r[2] = p.r[2] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x0000390C), p.r[2]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013DEBC } else { 0x8013DE7C };
            }
            0x8013DE7C => {
                p.cycles += 5;
                p.r[2] = 0x80200000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFAC54));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x4;
                p.pc = if b_taken { 0x8013DEAC } else { 0x8013DE90 };
            }
            0x8013DE90 => {
                p.cycles += 7;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002DC8));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002DC8), p.r[2]);
                p.r[2] = 0u32 | 0x4;
                p.pc = 0x8013DEAC;
            }
            0x8013DEAC => {
                p.cycles += 4;
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006F94), p.r[2]);
                p.pc = 0x8013E6E0;
                return;
            }
            0x8013DEBC => {
                p.cycles += 29;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006F4C));
                                p.w8(p.r[2].wrapping_add(0x00000000), 0u32 as u8);
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006F58));
                                p.w8(p.r[2].wrapping_add(0x00000000), 0u32 as u8);
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006F4C));
                p.r[4] = 0x00020000;
                p.w8(p.r[2].wrapping_add(0x00000000), 0u32 as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006F58));
                p.r[2] = 0u32 | 0x80;
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006F5C));
                p.r[4] = p.r[4] | 0x943;
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[4]);
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006F60));
                p.r[2] = 0u32 | 0x1323;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFB060));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8013DF84 } else { 0x8013DF30 };
            }
            0x8013DF30 => {
                p.cycles += 2;
                p.r[3] = p.r[29].wrapping_add(0x00000028);
                p.r[4] = p.r[29].wrapping_add(0x0000002C);
                p.pc = 0x8013DF38;
            }
            0x8013DF38 => {
                p.cycles += 10;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006F54));
                                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if p.r[3] < p.r[4] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8013DF38 } else { 0x8013DF60 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013DF60 => {
                p.cycles += 3;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.r[4] = 0x80170000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00006F54));
                p.pc = 0x8013DF6C;
            }
            0x8013DF6C => {
                p.cycles += 6;
                                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if p.r[3] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8013DF6C } else { 0x8013DF84 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013DF84 => {
                p.cycles += 5;
                p.r[2] = 0x80200000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFAC54));
                                let b_taken = p.r[2] == 0u32;
                p.r[8] = 0x11000000;
                p.pc = if b_taken { 0x8013DFC4 } else { 0x8013DF98 };
            }
            0x8013DF98 => {
                p.cycles += 9;
                p.r[6] = 0u32 | 0x8;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[5] = 0x801B0000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00002DC8));
                p.r[4] = 0x80190000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x0000390C));
                p.r[5] = p.r[5] << 11;
                p.r[31] = 0x8013DFBC;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.pc = 0x8013E6F0;
                return;
            }
            0x8013DFBC => {
                p.cycles += 2;
                p.pc = 0x8013DFE8;
                return;
            }
            0x8013DFC4 => {
                p.cycles += 9;
                p.r[4] = 0u32 | 0x3;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[5] = 0x80190000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x0000390C));
                p.r[7] = 0u32 | 0x8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.r[31] = 0x8013DFE8;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.pc = 0x8013E724;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013dfe8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013DFE8 => {
                p.cycles += 8;
                p.r[4] = 0x80170000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00006F7C));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[3] = 0x01000000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x8013E020 } else { 0x8013E008 };
            }
            0x8013E008 => {
                p.cycles += 1;
                p.r[4] = 0x01000000;
                p.pc = 0x8013E00C;
            }
            0x8013E00C => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                p.r[2] = p.r[2] & p.r[4];
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8013E00C } else { 0x8013E020 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013E020 => {
                p.cycles += 21;
                p.r[2] = 0x80190000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000390C));
                p.r[3] = 0x00020000;
                p.r[4] = p.op_lwl(p.r[29].wrapping_add(0x0000002B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[29].wrapping_add(0x00000028), p.r[4]);
                                p.op_swl(p.r[2].wrapping_add(0x0000001F), p.r[4]);
                p.op_swr(p.r[2].wrapping_add(0x0000001C), p.r[4]);
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006F5C));
                p.r[3] = p.r[3] | 0x843;
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[3]);
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006F60));
                p.r[2] = 0u32 | 0x1325;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = 0x80200000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFAC5C));
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x8013E0E4 } else { 0x8013E074 };
            }
            0x8013E074 => {
                p.cycles += 5;
                p.r[4] = 0x801B0000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFB938));
                                let b_taken = p.r[4] == 0u32;
                p.pc = if b_taken { 0x8013E0E4 } else { 0x8013E088 };
            }
            0x8013E088 => {
                p.cycles += 7;
                p.r[3] = 0x80190000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x0000390C));
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000008)) as u32;
                                let b_taken = p.r[4] == p.r[2];
                p.pc = if b_taken { 0x8013E0DC } else { 0x8013E0A4 };
            }
            0x8013E0A4 => {
                p.cycles += 6;
                p.w16(p.r[3].wrapping_add(0x00000000), 0u32 as u16);
                p.r[2] = 0x80200000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFAC54));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013E6E0 } else { 0x8013E0BC };
                if b_taken { return; }
            }
            0x8013E0BC => {
                p.cycles += 8;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002DC8));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002DC8), p.r[2]);
                p.pc = 0x8013E6E0;
                return;
            }
            0x8013E0DC => {
                p.cycles += 2;
                p.r[1] = 0x80200000;
                p.w32(p.r[1].wrapping_add(0xFFFFAC5C), 0u32);
                p.pc = 0x8013E0E4;
            }
            0x8013E0E4 => {
                p.cycles += 8;
                p.r[4] = 0x80190000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x0000390C));
                                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x160;
                p.r[2] = p.r[2] & 0xFFFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8013E120 } else { 0x8013E104 };
            }
            0x8013E104 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00002B24));
                p.r[2] = p.r[2] >> 10;
                p.r[2] = p.r[2] & 0x1F;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x8013E168 } else { 0x8013E120 };
            }
            0x8013E120 => {
                p.cycles += 5;
                p.r[2] = 0x80200000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFAC54));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013E144 } else { 0x8013E134 };
            }
            0x8013E134 => {
                p.cycles += 4;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002DC8), 0u32);
                p.pc = 0x8013E148;
            }
            0x8013E144 => {
                p.cycles += 1;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                p.pc = 0x8013E148;
            }
            0x8013E148 => {
                p.cycles += 8;
                p.r[3] = 0x80190000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x0000390C));
                p.r[2] = 0u32 | 0x5;
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006F94), p.r[2]);
                p.w16(p.r[3].wrapping_add(0x00000000), 0u32 as u16);
                p.pc = 0x8013E6E0;
                return;
            }
            0x8013E168 => {
                p.cycles += 6;
                p.r[3] = 0x801B0000;
                p.r[3] = (p.r16(p.r[3].wrapping_add(0xFFFFB058)) as i16 as i32) as u32;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x8013E1A4 } else { 0x8013E180 };
            }
            0x8013E180 => {
                p.cycles += 5;
                p.r[3] = 0x801A0000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00005B04));
                                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x8013E228 } else { 0x8013E194 };
                if b_taken { return; }
            }
            0x8013E194 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000008)) as u32;
                                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x8013E228 } else { 0x8013E1A4 };
                if b_taken { return; }
            }
            0x8013E1A4 => {
                p.cycles += 10;
                p.r[4] = 0x80200000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFF8AAC));
                p.r[5] = 0x80200000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFF8AA8));
                p.r[1] = 0x801A0000;
                p.w32(p.r[1].wrapping_add(0x00005B04), 0u32);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0xFFFFB058), 0u32 as u16);
                p.r[31] = 0x8013E1CC;
                p.r[5] = p.r[5].wrapping_sub(p.r[4]);
                p.pc = 0x8013DC54;
                return;
            }
            0x8013E1CC => {
                p.cycles += 12;
                p.r[2] = 0x80200000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFF8AAC));
                p.r[3] = 0x80190000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x0000390C));
                p.r[1] = 0x80200000;
                p.w32(p.r[1].wrapping_add(0xFFFF8AA8), p.r[2]);
                p.w16(p.r[3].wrapping_add(0x00000000), 0u32 as u16);
                p.r[2] = 0x80200000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFAC54));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x6;
                p.pc = if b_taken { 0x8013E218 } else { 0x8013E1FC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013e1fc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013E1FC => {
                p.cycles += 7;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002DC8));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002DC8), p.r[2]);
                p.r[2] = 0u32 | 0x6;
                p.pc = 0x8013E218;
            }
            0x8013E218 => {
                p.cycles += 4;
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006F94), p.r[2]);
                p.pc = 0x8013E6E0;
                return;
            }
            0x8013E228 => {
                p.cycles += 7;
                p.r[3] = 0x80190000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x0000390C));
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000004)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0xA;
                p.pc = if b_taken { 0x8013E490 } else { 0x8013E244 };
                if b_taken { return; }
            }
            0x8013E244 => {
                p.cycles += 10;
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000008)) as u32;
                p.r[3] = 0x80200000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFAC58));
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0xFFFFB058), 0u32 as u16);
                p.r[2] = p.r[2] & 0xFFFF;
                p.r[1] = 0x801A0000;
                p.w32(p.r[1].wrapping_add(0x00005B04), p.r[2]);
                let b_taken = p.r[3] == 0u32;
                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                p.pc = if b_taken { 0x8013E31C } else { 0x8013E26C };
            }
            0x8013E26C => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8013E31C } else { 0x8013E274 };
            }
            0x8013E274 => {
                p.cycles += 10;
                p.r[4] = 0x80200000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFF8AAC));
                p.r[5] = 0x80200000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFF8AA8));
                p.r[1] = 0x801A0000;
                p.w32(p.r[1].wrapping_add(0x00005B04), 0u32);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0xFFFFB058), 0u32 as u16);
                p.r[31] = 0x8013E29C;
                p.r[5] = p.r[5].wrapping_sub(p.r[4]);
                p.pc = 0x8013DC54;
                return;
            }
            0x8013E29C => {
                p.cycles += 14;
                p.r[2] = 0x80200000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFF8AAC));
                p.r[3] = 0x80190000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x0000390C));
                p.r[1] = 0x80200000;
                p.w32(p.r[1].wrapping_add(0xFFFF8AA8), p.r[2]);
                p.w16(p.r[3].wrapping_add(0x00000000), 0u32 as u16);
                p.r[3] = 0x801B0000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFB844));
                p.r[2] = 0u32 | 0x1;
                p.r[1] = 0x80200000;
                p.w32(p.r[1].wrapping_add(0xFFFFAC5C), p.r[2]);
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x8013E2DC } else { 0x8013E2D4 };
            }
            0x8013E2D4 => {
                p.cycles += 2;
                let j_tgt = p.r[3];
                p.r[31] = 0x8013E2DC;
                p.pc = j_tgt;
                return;
            }
            0x8013E2DC => {
                p.cycles += 5;
                p.r[2] = 0x80200000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFAC54));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x7;
                p.pc = if b_taken { 0x8013E30C } else { 0x8013E2F0 };
            }
            0x8013E2F0 => {
                p.cycles += 7;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002DC8));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002DC8), p.r[2]);
                p.r[2] = 0u32 | 0x7;
                p.pc = 0x8013E30C;
            }
            0x8013E30C => {
                p.cycles += 4;
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006F94), p.r[2]);
                p.pc = 0x8013E6E0;
                return;
            }
            0x8013E31C => {
                p.cycles += 12;
                p.r[2] = 0x80200000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFAD34));
                p.r[3] = 0x80200000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFF8AA8));
                p.r[4] = 0x80190000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x0000390C));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[3] = p.r16(p.r[4].wrapping_add(0x00000006)) as u32;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013E478 } else { 0x8013E34C };
                if b_taken { return; }
            }
            0x8013E34C => {
                p.cycles += 5;
                p.r[2] = 0x80200000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFAC58));
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8013E3C8 } else { 0x8013E360 };
            }
            0x8013E360 => {
                p.cycles += 8;
                p.w16(p.r[4].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[3] = 0x801B0000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFB844));
                p.r[2] = 0u32 | 0x1;
                p.r[1] = 0x80200000;
                p.w32(p.r[1].wrapping_add(0xFFFFAC5C), p.r[2]);
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x8013E388 } else { 0x8013E380 };
            }
            0x8013E380 => {
                p.cycles += 2;
                let j_tgt = p.r[3];
                p.r[31] = 0x8013E388;
                p.pc = j_tgt;
                return;
            }
            0x8013E388 => {
                p.cycles += 5;
                p.r[2] = 0x80200000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFAC54));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x8;
                p.pc = if b_taken { 0x8013E3B8 } else { 0x8013E39C };
            }
            0x8013E39C => {
                p.cycles += 7;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002DC8));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002DC8), p.r[2]);
                p.r[2] = 0u32 | 0x8;
                p.pc = 0x8013E3B8;
            }
            0x8013E3B8 => {
                p.cycles += 4;
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006F94), p.r[2]);
                p.pc = 0x8013E6E0;
                return;
            }
            0x8013E3C8 => {
                p.cycles += 7;
                p.r[2] = 0x80200000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFAC64));
                                p.r[2] = (p.r16(p.r[2].wrapping_add(0x00000000)) as i16 as i32) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8013E428 } else { 0x8013E3E4 };
                if b_taken { return; }
            }
            0x8013E3E4 => {
                p.cycles += 6;
                p.w16(p.r[4].wrapping_add(0x00000000), 0u32 as u16);
                p.r[2] = 0x80200000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFAC54));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x9;
                p.pc = if b_taken { 0x8013E418 } else { 0x8013E3FC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013e3fc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013E3FC => {
                p.cycles += 7;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002DC8));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002DC8), p.r[2]);
                p.r[2] = 0u32 | 0x9;
                p.pc = 0x8013E418;
            }
            0x8013E418 => {
                p.cycles += 4;
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006F94), p.r[2]);
                p.pc = 0x8013E6E0;
                return;
            }
            0x8013E428 => {
                p.cycles += 8;
                p.w16(p.r[4].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[5] = 0x80200000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFFAC64));
                p.r[4] = 0x80190000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x0000390C));
                p.r[3] = 0u32.wrapping_add(0u32);
                p.r[1] = 0x80200000;
                p.w32(p.r[1].wrapping_add(0xFFFF8AA8), 0u32);
                p.pc = 0x8013E448;
            }
            0x8013E448 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = if p.r[3] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8013E448 } else { 0x8013E464 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013E464 => {
                p.cycles += 5;
                p.r[2] = 0x80200000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFAC64));
                                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x0000390C), p.r[2]);
                p.pc = 0x8013E478;
            }
            0x8013E478 => {
                p.cycles += 6;
                p.r[2] = 0x80200000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFF8AA8));
                                p.r[1] = 0x80200000;
                p.w32(p.r[1].wrapping_add(0xFFFF8AAC), p.r[2]);
                p.r[2] = 0u32 | 0xA;
                p.pc = 0x8013E490;
            }
            0x8013E490 => {
                p.cycles += 25;
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006F94), p.r[2]);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0xFFFFB058)) as u32;
                p.r[3] = 0x80200000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFAD34));
                p.r[4] = 0x80200000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFF8AA8));
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0xFFFFB058), p.r[2] as u16);
                p.r[2] = 0x80200000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFAC64));
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[4] << 6;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 5;
                p.r[4] = 0x801B0000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFB05C));
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[1] = 0x80200000;
                p.w32(p.r[1].wrapping_add(0xFFFFAC60), p.r[3]);
                let b_taken = p.r[4] == 0u32;
                p.r[8] = 0x11000000;
                p.pc = if b_taken { 0x8013E520 } else { 0x8013E4F4 };
            }
            0x8013E4F4 => {
                p.cycles += 11;
                p.r[3] = 0x00020000;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006F5C));
                p.r[3] = p.r[3] | 0x943;
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[3]);
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006F60));
                p.r[2] = 0u32 | 0x1323;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x8013E53C;
            }
            0x8013E520 => {
                p.cycles += 7;
                p.r[3] = 0x21020000;
                p.r[3] = p.r[3] | 0x843;
                p.r[8] = 0x11400000;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006F5C));
                p.r[8] = p.r[8] | 0x100;
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[3]);
                p.pc = 0x8013E53C;
            }
            0x8013E53C => {
                p.cycles += 8;
                p.r[2] = 0x80190000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000390C));
                                p.r[3] = p.r16(p.r[2].wrapping_add(0x00000006)) as u32;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000004)) as u32;
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[2];
                p.r[3] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8013E604 } else { 0x8013E55C };
            }
            0x8013E55C => {
                p.cycles += 6;
                p.r[2] = 0x80200000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFAC54));
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002D0C), p.r[3]);
                let b_taken = p.r[2] == 0u32;
                p.r[6] = 0u32 | 0x1F8;
                p.pc = if b_taken { 0x8013E5B8 } else { 0x8013E574 };
            }
            0x8013E574 => {
                p.cycles += 9;
                p.r[7] = 0u32 | 0x1;
                p.r[5] = 0x801B0000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00002DC8));
                p.r[4] = 0x80200000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFAC60));
                p.r[5] = p.r[5] << 11;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[31] = 0x8013E598;
                p.r[5] = p.r[5].wrapping_add(0x00000020);
                p.pc = 0x8013E6F0;
                return;
            }
            0x8013E598 => {
                p.cycles += 8;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002DC8));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002DC8), p.r[2]);
                p.pc = 0x8013E5DC;
            }
            0x8013E5B8 => {
                p.cycles += 9;
                p.r[4] = 0u32 | 0x3;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[5] = 0x80200000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFFAC60));
                p.r[7] = 0u32 | 0x1F8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.r[31] = 0x8013E5DC;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.pc = 0x8013E724;
                return;
            }
            0x8013E5DC => {
                p.cycles += 10;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFB934));
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0xFFFFB058), 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.w32(p.r[1].wrapping_add(0x00005B04), 0u32);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002B24), p.r[2]);
                p.pc = 0x8013E680;
                return;
            }
            0x8013E604 => {
                p.cycles += 5;
                p.r[2] = 0x80200000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFAC54));
                                let b_taken = p.r[2] == 0u32;
                p.r[6] = 0u32 | 0x1F8;
                p.pc = if b_taken { 0x8013E65C } else { 0x8013E618 };
            }
            0x8013E618 => {
                p.cycles += 9;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[5] = 0x801B0000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00002DC8));
                p.r[4] = 0x80200000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFAC60));
                p.r[5] = p.r[5] << 11;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[31] = 0x8013E63C;
                p.r[5] = p.r[5].wrapping_add(0x00000020);
                p.pc = 0x8013E6F0;
                return;
            }
            0x8013E63C => {
                p.cycles += 8;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002DC8));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002DC8), p.r[2]);
                p.pc = 0x8013E680;
                return;
            }
            0x8013E65C => {
                p.cycles += 9;
                p.r[4] = 0u32 | 0x3;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[5] = 0x80200000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFFAC60));
                p.r[7] = 0u32 | 0x1F8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.r[31] = 0x8013E680;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.pc = 0x8013E724;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013e680(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013E680 => {
                p.cycles += 17;
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006F60));
                p.r[2] = 0u32 | 0x1325;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = 0x80190000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x0000390C));
                p.r[2] = 0u32 | 0x3;
                p.w16(p.r[3].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = 0x80200000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFF8AA8));
                p.r[3] = 0x80200000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFAC54));
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x80200000;
                p.w32(p.r[1].wrapping_add(0xFFFF8AA8), p.r[2]);
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x8013E6E0 } else { 0x8013E6C4 };
            }
            0x8013E6C4 => {
                p.cycles += 5;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002D0C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013E6E0 } else { 0x8013E6D8 };
            }
            0x8013E6D8 => {
                p.cycles += 2;
                p.r[31] = 0x8013E6E0;
                p.pc = 0x8013DAA8;
                return;
            }
            0x8013E6E0 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013E6F0 => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                let b_taken = p.r[6] == 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8013E718 } else { 0x8013E6FC };
            }
            0x8013E6FC => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = if p.r[3] < p.r[6] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8013E6FC } else { 0x8013E718 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013E718 => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013E724 => {
                p.cycles += 23;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.r[19] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.r[20] = p.r[7].wrapping_add(0u32);
                p.r[4] = 0u32.wrapping_add(0u32);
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
                p.pc = if b_taken { 0x8013E7B0 } else { 0x8013E780 };
            }
            0x8013E780 => {
                p.cycles += 2;
                p.r[6] = 0x00010000;
                p.r[3] = 0x01000000;
                p.pc = 0x8013E788;
            }
            0x8013E788 => {
                p.cycles += 2;
                let b_taken = p.r[4] == p.r[6];
                p.pc = if b_taken { 0x8013E7D4 } else { 0x8013E790 };
            }
            0x8013E790 => {
                p.cycles += 7;
                p.r[1] = 0x1F800000;
                p.r[1] = p.r[5].wrapping_add(p.r[1]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001088));
                                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8013E788 } else { 0x8013E7AC };
                if p.cycles >= p.next_event { return; }
            }
            0x8013E7AC => {
                p.cycles += 1;
                p.r[2] = p.r[17] & 0xFF;
                p.pc = 0x8013E7B0;
            }
            0x8013E7B0 => {
                p.cycles += 3;
                p.r[5] = 0u32 | 0x1;
                let b_taken = p.r[2] != p.r[5];
                p.r[2] = p.r[5] << (p.r[16] & 31);
                p.pc = if b_taken { 0x8013E7F8 } else { 0x8013E7BC };
            }
            0x8013E7BC => {
                p.cycles += 6;
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006F68));
                                p.r[4] = p.r8(p.r[3].wrapping_add(0x00000002)) as u32;
                p.r[4] = p.r[4] | p.r[2];
                p.pc = 0x8013E810;
            }
            0x8013E7D4 => {
                p.cycles += 7;
                p.r[1] = 0x1F800000;
                p.r[1] = p.r[5].wrapping_add(p.r[1]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00001088));
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000930);
                p.r[31] = 0x8013E7F0;
                p.pc = 0x801388A8;
                return;
            }
            0x8013E7F0 => {
                p.cycles += 2;
                p.r[2] = p.r[17] & 0xFF;
                p.pc = 0x8013E7B0;
                if p.cycles >= p.next_event { return; }
            }
            0x8013E7F8 => {
                p.cycles += 6;
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006F68));
                                p.r[4] = p.r8(p.r[3].wrapping_add(0x00000002)) as u32;
                p.r[2] = !(0u32 | p.r[2]);
                p.r[4] = p.r[4] & p.r[2];
                p.pc = 0x8013E810;
            }
            0x8013E810 => {
                p.cycles += 40;
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[4] as u8);
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006F68));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[6] = p.r[16] << 2;
                p.r[6] = p.r[6].wrapping_add(0x00000003);
                p.r[2] = 0u32 | 0x1;
                p.r[2] = p.r[2] << (p.r[6] & 31);
                p.r[5] = 0x1F800000;
                p.r[5] = p.r[5] | 0x1080;
                p.r[4] = 0x80170000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00006F64));
                p.r[3] = p.r[16] << 4;
                p.r[6] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[6] = p.r[6] | p.r[2];
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[6]);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[18]);
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.r[2] = p.r[19] << 16;
                p.r[2] = p.r[2] | p.r[20];
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[21]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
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
                p.pc = j_tgt;
                return;
            }
            0x8013E8B0 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.w32(p.r[5].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r[2] >> 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013E954 } else { 0x8013E8CC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013e8cc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013E8CC => {
                p.cycles += 34;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r[2] >> 2;
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.r[3] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                                p.w16(p.r[5].wrapping_add(0x00000010), p.r[3] as u16);
                p.r[3] = p.r16(p.r[4].wrapping_add(0x00000002)) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.w16(p.r[5].wrapping_add(0x00000012), p.r[3] as u16);
                p.r[3] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000004);
                p.w16(p.r[5].wrapping_add(0x00000014), p.r[3] as u16);
                p.r[3] = p.r16(p.r[4].wrapping_add(0x00000002)) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.w32(p.r[5].wrapping_add(0x00000018), p.r[4]);
                p.w16(p.r[5].wrapping_add(0x00000016), p.r[3] as u16);
                p.r[3] = p.r16(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.w16(p.r[5].wrapping_add(0x00000004), p.r[3] as u16);
                p.r[3] = p.r16(p.r[2].wrapping_add(0x00000002)) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000004);
                p.w16(p.r[5].wrapping_add(0x00000006), p.r[3] as u16);
                p.r[3] = p.r16(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.w16(p.r[5].wrapping_add(0x00000008), p.r[3] as u16);
                p.r[3] = p.r16(p.r[2].wrapping_add(0x00000002)) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000004);
                p.w32(p.r[5].wrapping_add(0x0000000C), p.r[2]);
                p.w16(p.r[5].wrapping_add(0x0000000A), p.r[3] as u16);
                p.pc = 0x8013E98C;
            }
            0x8013E954 => {
                p.cycles += 14;
                p.r[4] = p.r[4].wrapping_add(0x00000008);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                                p.w16(p.r[5].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000002)) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.w16(p.r[5].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                                p.w16(p.r[5].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000002)) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.w32(p.r[5].wrapping_add(0x0000000C), p.r[4]);
                p.w16(p.r[5].wrapping_add(0x0000000A), p.r[2] as u16);
                p.pc = 0x8013E98C;
            }
            0x8013E98C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013E994 => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[31] = 0x8013E9C4;
                p.r[21] = p.r[5].wrapping_add(0u32);
                p.pc = 0x8013F33C;
                return;
            }
            0x8013E9C4 => {
                p.cycles += 3;
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[31] = 0x8013E9D0;
                p.r[20] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8013F33C;
                return;
            }
            0x8013E9D0 => {
                p.cycles += 3;
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[31] = 0x8013E9DC;
                p.r[19] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8013F33C;
                return;
            }
            0x8013E9DC => {
                p.cycles += 3;
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[31] = 0x8013E9E8;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8013F260;
                return;
            }
            0x8013E9E8 => {
                p.cycles += 3;
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[31] = 0x8013E9F4;
                p.r[18] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8013F260;
                return;
            }
            0x8013E9F4 => {
                p.cycles += 3;
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[31] = 0x8013EA00;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8013F260;
                return;
            }
            0x8013EA00 => {
                p.cycles += 48;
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
                p.r[2] = p.r[21].wrapping_add(0u32);
                p.r[9] = ((p.r[9] as i32) >> 12) as u32;
                p.r[3] = p.lo;
                p.r[4] = p.r[4].wrapping_add(p.r[9]);
                p.w16(p.r[2].wrapping_add(0x0000000C), p.r[16] as u16);
                p.op_mult(p.r[20], p.r[19]);
                p.w16(p.r[2].wrapping_add(0x00000000), p.r[13] as u16);
                p.w16(p.r[2].wrapping_add(0x00000002), p.r[7] as u16);
                p.w16(p.r[2].wrapping_add(0x00000004), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x00000006), p.r[12] as u16);
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[4] as u16);
                p.pc = 0x8013EAC0;
            }
            0x8013EAC0 => {
                p.cycles += 19;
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
                p.pc = j_tgt;
                return;
            }
            0x8013EB0C => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[31] = 0x8013EB3C;
                p.r[21] = p.r[5].wrapping_add(0u32);
                p.pc = 0x8013F33C;
                return;
            }
            0x8013EB3C => {
                p.cycles += 3;
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[31] = 0x8013EB48;
                p.r[19] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8013F33C;
                return;
            }
            0x8013EB48 => {
                p.cycles += 3;
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[31] = 0x8013EB54;
                p.r[20] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8013F33C;
                return;
            }
            0x8013EB54 => {
                p.cycles += 3;
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[31] = 0x8013EB60;
                p.r[18] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8013F260;
                return;
            }
            0x8013EB60 => {
                p.cycles += 3;
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[31] = 0x8013EB6C;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8013F260;
                return;
            }
            0x8013EB6C => {
                p.cycles += 3;
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[31] = 0x8013EB78;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8013F260;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013eb78(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013EB78 => {
                p.cycles += 48;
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
                p.r[2] = p.r[21].wrapping_add(0u32);
                p.r[3] = p.lo;
                p.r[6] = ((p.r[6] as i32) >> 12) as u32;
                p.w16(p.r[2].wrapping_add(0x00000004), p.r[16] as u16);
                p.op_mult(p.r[20], p.r[19]);
                p.w16(p.r[2].wrapping_add(0x00000000), p.r[12] as u16);
                p.w16(p.r[2].wrapping_add(0x00000006), p.r[8] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000C), p.r[4] as u16);
                p.pc = 0x8013EC38;
            }
            0x8013EC38 => {
                p.cycles += 21;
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
                p.pc = j_tgt;
                return;
            }
            0x8013EC8C => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[31] = 0x8013ECBC;
                p.r[21] = p.r[5].wrapping_add(0u32);
                p.pc = 0x8013F33C;
                return;
            }
            0x8013ECBC => {
                p.cycles += 3;
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[31] = 0x8013ECC8;
                p.r[20] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8013F33C;
                return;
            }
            0x8013ECC8 => {
                p.cycles += 3;
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[31] = 0x8013ECD4;
                p.r[19] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8013F33C;
                return;
            }
            0x8013ECD4 => {
                p.cycles += 3;
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[31] = 0x8013ECE0;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8013F260;
                return;
            }
            0x8013ECE0 => {
                p.cycles += 3;
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[31] = 0x8013ECEC;
                p.r[18] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8013F260;
                return;
            }
            0x8013ECEC => {
                p.cycles += 3;
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[31] = 0x8013ECF8;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8013F260;
                return;
            }
            0x8013ECF8 => {
                p.cycles += 48;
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
                p.r[2] = p.r[21].wrapping_add(0u32);
                p.r[3] = p.lo;
                p.r[10] = ((p.r[10] as i32) >> 12) as u32;
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[18] as u16);
                p.op_mult(p.r[19], p.r[20]);
                p.w16(p.r[2].wrapping_add(0x00000000), p.r[7] as u16);
                p.w16(p.r[2].wrapping_add(0x00000006), p.r[11] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000C), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x00000002), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[10] as u16);
                p.pc = 0x8013EDB8;
            }
            0x8013EDB8 => {
                p.cycles += 19;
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
                p.pc = j_tgt;
                return;
            }
            0x8013EE04 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.r[16] = p.r[4] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.r[31] = 0x8013EE28;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8013F33C;
                return;
            }
            0x8013EE28 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8013EE34;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8013F260;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013ee34(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013EE34 => {
                p.cycles += 48;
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
                p.pc = 0x8013EEF4;
            }
            0x8013EEF4 => {
                p.cycles += 33;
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
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[3] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013EF78 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.r[16] = p.r[4] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.r[31] = 0x8013EF9C;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8013F33C;
                return;
            }
            0x8013EF9C => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8013EFA8;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8013F260;
                return;
            }
            0x8013EFA8 => {
                p.cycles += 48;
                p.r[3] = (p.r16(p.r[17].wrapping_add(0x00000000)) as i16 as i32) as u32;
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
                p.r[3] = (p.r16(p.r[17].wrapping_add(0x00000000)) as i16 as i32) as u32;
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
                p.pc = 0x8013F068;
            }
            0x8013F068 => {
                p.cycles += 33;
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
                                p.w16(p.r[17].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000012)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[3] = p.r16(p.r[29].wrapping_add(0x00000014)) as u32;
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.w16(p.r[2].wrapping_add(0x00000004), p.r[3] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013f0ec(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013F0EC => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.r[16] = p.r[4] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.r[31] = 0x8013F110;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8013F33C;
                return;
            }
            0x8013F110 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8013F11C;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8013F260;
                return;
            }
            0x8013F11C => {
                p.cycles += 48;
                p.r[3] = (p.r16(p.r[17].wrapping_add(0x00000000)) as i16 as i32) as u32;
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
                p.r[3] = (p.r16(p.r[17].wrapping_add(0x00000000)) as i16 as i32) as u32;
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
                p.pc = 0x8013F1DC;
            }
            0x8013F1DC => {
                p.cycles += 33;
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
                                p.w16(p.r[17].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000012)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[3] = p.r16(p.r[29].wrapping_add(0x00000014)) as u32;
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.w16(p.r[2].wrapping_add(0x00000004), p.r[3] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013F260 => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                let b_taken = (p.r[4] as i32) < 0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.pc = if b_taken { 0x8013F27C } else { 0x8013F26C };
            }
            0x8013F26C => {
                p.cycles += 2;
                p.r[31] = 0x8013F274;
                p.r[4] = p.r[4] & 0xFFF;
                p.pc = 0x8013F29C;
                return;
            }
            0x8013F274 => {
                p.cycles += 2;
                p.pc = 0x8013F28C;
            }
            0x8013F27C => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.r[31] = 0x8013F288;
                p.r[4] = p.r[4] & 0xFFF;
                p.pc = 0x8013F29C;
                return;
            }
            0x8013F288 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8013F28C;
            }
            0x8013F28C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013F29C => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < 2049 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[4] as i32) < 1025 { 1 } else { 0 };
                p.pc = if b_taken { 0x8013F2EC } else { 0x8013F2A8 };
            }
            0x8013F2A8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 1;
                p.pc = if b_taken { 0x8013F2C8 } else { 0x8013F2B0 };
            }
            0x8013F2B0 => {
                p.cycles += 6;
                p.r[1] = 0x80170000;
                p.r[1] = p.r[1].wrapping_add(0x00006F9C);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.pc = 0x8013F334;
            }
            0x8013F2C8 => {
                p.cycles += 9;
                p.r[2] = 0u32 | 0x800;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 1;
                p.r[1] = 0x80170000;
                p.r[1] = p.r[1].wrapping_add(0x00006F9C);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.pc = 0x8013F334;
            }
            0x8013F2EC => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < 3073 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[4] << 1;
                p.pc = if b_taken { 0x8013F31C } else { 0x8013F2F8 };
            }
            0x8013F2F8 => {
                p.cycles += 9;
                p.r[2] = 0u32 | 0x1000;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 1;
                p.r[1] = 0x80170000;
                p.r[1] = p.r[1].wrapping_add(0x00006F9C);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8013F334;
            }
            0x8013F31C => {
                p.cycles += 6;
                p.r[1] = 0x80170000;
                p.r[1] = p.r[1].wrapping_add(0x00005F9C);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8013F334;
            }
            0x8013F334 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013F33C => {
                p.cycles += 2;
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x8013F348 } else { 0x8013F344 };
                if b_taken { return; }
            }
            0x8013F344 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x8013F348;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013f348(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013F348 => {
                p.cycles += 4;
                p.r[4] = p.r[4] & 0xFFF;
                p.r[2] = if (p.r[4] as i32) < 2049 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[4] as i32) < 1025 { 1 } else { 0 };
                p.pc = if b_taken { 0x8013F39C } else { 0x8013F358 };
            }
            0x8013F358 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x400;
                p.pc = if b_taken { 0x8013F380 } else { 0x8013F360 };
            }
            0x8013F360 => {
                p.cycles += 8;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 1;
                p.r[1] = 0x80170000;
                p.r[1] = p.r[1].wrapping_add(0x00006F9C);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.pc = 0x8013F3E4;
            }
            0x8013F380 => {
                p.cycles += 7;
                p.r[2] = p.r[4] << 1;
                p.r[1] = 0x80170000;
                p.r[1] = p.r[1].wrapping_add(0x0000679C);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8013F3E4;
            }
            0x8013F39C => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < 3073 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0xC00;
                p.pc = if b_taken { 0x8013F3C4 } else { 0x8013F3A8 };
            }
            0x8013F3A8 => {
                p.cycles += 7;
                p.r[2] = p.r[4] << 1;
                p.r[1] = 0x80170000;
                p.r[1] = p.r[1].wrapping_add(0x0000579C);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.pc = 0x8013F3E4;
            }
            0x8013F3C4 => {
                p.cycles += 8;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 1;
                p.r[1] = 0x80170000;
                p.r[1] = p.r[1].wrapping_add(0x00006F9C);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8013F3E4;
            }
            0x8013F3E4 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013F3EC => {
                p.cycles += 48;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF28);
                p.w32(p.r[29].wrapping_add(0x000000D4), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x000000D0), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x000000CC), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x000000C8), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x000000C4), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x000000C0), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x000000BC), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x000000B8), p.r[16]);
                p.r[6] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                                p.r[6] = p.r[6].wrapping_add(0xFFFFF000);
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[6] as u16);
                p.r[10] = p.r16(p.r[4].wrapping_add(0x00000002)) as u32;
                                p.w16(p.r[29].wrapping_add(0x00000012), p.r[10] as u16);
                p.r[8] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                                p.w16(p.r[29].wrapping_add(0x00000014), p.r[8] as u16);
                p.r[9] = p.r16(p.r[4].wrapping_add(0x00000006)) as u32;
                p.r[22] = p.r[5].wrapping_add(0u32);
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
                p.pc = 0x8013F4AC;
            }
            0x8013F4AC => {
                p.cycles += 57;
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
                p.r[8] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_sub(p.r[7]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[2]);
                p.r[2] = p.lo;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[3]);
                p.pc = 0x8013F590;
            }
            0x8013F590 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = p.r[6].wrapping_add(0u32);
                p.r[2] = p.r[5].wrapping_add(p.r[4]);
                p.pc = 0x8013F59C;
            }
            0x8013F59C => {
                p.cycles += 6;
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[2].wrapping_add(p.r[24]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000020));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8013F5BC } else { 0x8013F5B4 };
            }
            0x8013F5B4 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w32(p.r[3].wrapping_add(0x00000020), p.r[2]);
                p.pc = 0x8013F5BC;
            }
            0x8013F5BC => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[5].wrapping_add(p.r[4]);
                p.pc = if b_taken { 0x8013F59C } else { 0x8013F5C8 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013F5C8 => {
                p.cycles += 4;
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[2] = if (p.r[8] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[6].wrapping_add(0x00000003);
                p.pc = if b_taken { 0x8013F590 } else { 0x8013F5D8 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013F5D8 => {
                p.cycles += 5;
                p.r[9] = 0u32.wrapping_add(0u32);
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[8] = 0u32.wrapping_add(0u32);
                p.r[10] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013F5EC;
            }
            0x8013F5EC => {
                p.cycles += 2;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = p.r[6].wrapping_add(0u32);
                p.pc = 0x8013F5F4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013f5f4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013F5F4 => {
                p.cycles += 7;
                p.r[2] = p.r[5] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[10]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000020));
                                p.r[2] = if (p.r[7] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8013F618 } else { 0x8013F610 };
            }
            0x8013F610 => {
                p.cycles += 2;
                p.r[9] = p.r[5].wrapping_add(0u32);
                p.r[7] = p.r[3].wrapping_add(0u32);
                p.pc = 0x8013F618;
            }
            0x8013F618 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8013F5F4 } else { 0x8013F624 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013F624 => {
                p.cycles += 4;
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[2] = if (p.r[8] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[6].wrapping_add(0x00000003);
                p.pc = if b_taken { 0x8013F5EC } else { 0x8013F634 };
                if b_taken { return; }
            }
            0x8013F634 => {
                p.cycles += 3;
                p.r[2] = if p.r[9] < 0x00000009 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[9] << 2;
                p.pc = if b_taken { 0x8013F6C0 } else { 0x8013F640 };
            }
            0x8013F640 => {
                p.cycles += 7;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(0x00000948);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00000000));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x8013F65C => {
                p.cycles += 8;
                p.r[2] = (p.r16(p.r[29].wrapping_add(0x00000010)) as i16 as i32) as u32;
                p.r[3] = (p.r16(p.r[29].wrapping_add(0x00000012)) as i16 as i32) as u32;
                p.r[4] = (p.r16(p.r[29].wrapping_add(0x00000014)) as i16 as i32) as u32;
                p.r[5] = (p.r16(p.r[29].wrapping_add(0x00000016)) as i16 as i32) as u32;
                p.r[6] = (p.r16(p.r[29].wrapping_add(0x00000018)) as i16 as i32) as u32;
                p.r[7] = (p.r16(p.r[29].wrapping_add(0x0000001A)) as i16 as i32) as u32;
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[2]);
                p.pc = 0x8013F6AC;
            }
            0x8013F67C => {
                p.cycles += 5;
                p.r[2] = (p.r16(p.r[29].wrapping_add(0x00000010)) as i16 as i32) as u32;
                p.r[3] = (p.r16(p.r[29].wrapping_add(0x00000012)) as i16 as i32) as u32;
                p.r[4] = (p.r16(p.r[29].wrapping_add(0x00000014)) as i16 as i32) as u32;
                p.pc = 0x8013F69C;
            }
            0x8013F690 => {
                p.cycles += 3;
                p.r[2] = (p.r16(p.r[29].wrapping_add(0x00000016)) as i16 as i32) as u32;
                p.r[3] = (p.r16(p.r[29].wrapping_add(0x00000018)) as i16 as i32) as u32;
                p.r[4] = (p.r16(p.r[29].wrapping_add(0x0000001A)) as i16 as i32) as u32;
                p.pc = 0x8013F69C;
            }
            0x8013F69C => {
                p.cycles += 4;
                p.r[5] = (p.r16(p.r[29].wrapping_add(0x0000001C)) as i16 as i32) as u32;
                p.r[6] = (p.r16(p.r[29].wrapping_add(0x0000001E)) as i16 as i32) as u32;
                p.r[7] = (p.r16(p.r[29].wrapping_add(0x00000020)) as i16 as i32) as u32;
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[2]);
                p.pc = 0x8013F6AC;
            }
            0x8013F6AC => {
                p.cycles += 5;
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[5]);
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[6]);
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[7]);
                p.pc = 0x8013F6C0;
            }
            0x8013F6C0 => {
                p.cycles += 6;
                p.r[17] = p.r[29].wrapping_add(0x00000058);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = p.r[29].wrapping_add(0x00000068);
                p.r[16] = p.r[29].wrapping_add(0x00000078);
                p.r[31] = 0x8013F6D8;
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801408B8;
                return;
            }
            0x8013F6D8 => {
                p.cycles += 4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[18] = p.r[29].wrapping_add(0x00000088);
                p.r[31] = 0x8013F6E8;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8013FE04;
                return;
            }
            0x8013F6E8 => {
                p.cycles += 10;
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000088)) as u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.w16(p.r[22].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x0000008C)) as u32;
                p.r[17] = p.r[29].wrapping_add(0x000000A8);
                p.w16(p.r[22].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000090)) as u32;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8013F710;
                p.w16(p.r[22].wrapping_add(0x0000000C), p.r[2] as u16);
                p.pc = 0x8013FE04;
                return;
            }
            0x8013F710 => {
                p.cycles += 10;
                p.r[2] = p.r16(p.r[29].wrapping_add(0x000000A8)) as u32;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.w16(p.r[22].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x000000AC)) as u32;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.w16(p.r[22].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x000000B0)) as u32;
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8013F738;
                p.w16(p.r[22].wrapping_add(0x0000000E), p.r[2] as u16);
                p.pc = 0x801408B8;
                return;
            }
            0x8013F738 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8013F744;
                p.r[5] = p.r[29].wrapping_add(0x00000098);
                p.pc = 0x8013FE04;
                return;
            }
            0x8013F744 => {
                p.cycles += 20;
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
                p.pc = j_tgt;
                return;
            }
            0x8013F794 => {
                p.cycles += 30;
                p.r[2] = (p.r16(p.r[4].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = p.r[2].wrapping_add(0xFFFFF000);
                p.w32(p.r[29].wrapping_add(0x00000000), p.r[2]);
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
                p.r[5] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = (p.r16(p.r[4].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = (p.r16(p.r[4].wrapping_add(0x00000010)) as i16 as i32) as u32;
                p.r[6] = p.r[29].wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_add(0xFFFFF000);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.pc = 0x8013F80C;
            }
            0x8013F80C => {
                p.cycles += 2;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[3] = p.r[6].wrapping_add(0u32);
                p.pc = 0x8013F814;
            }
            0x8013F814 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8013F830 } else { 0x8013F824 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013f824(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013F824 => {
                p.cycles += 3;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.pc = 0x8013F830;
            }
            0x8013F830 => {
                p.cycles += 5;
                                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[2] = if (p.r[4] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8013F814 } else { 0x8013F844 };
                if b_taken { return; }
            }
            0x8013F844 => {
                p.cycles += 4;
                p.r[7] = p.r[7].wrapping_add(0x00000001);
                p.r[2] = if (p.r[7] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[6].wrapping_add(0x0000000C);
                p.pc = if b_taken { 0x8013F80C } else { 0x8013F854 };
                if b_taken { return; }
            }
            0x8013F854 => {
                p.cycles += 4;
                p.r[2] = if (p.r[5] as i32) < 20 { 1 } else { 0 };
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013F864 => {
                p.cycles += 25;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                p.r[2] = (p.r16(p.r[3].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = (p.r16(p.r[3].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = (p.r16(p.r[3].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[18] = p.r[29].wrapping_add(0x00000020);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = (p.r16(p.r[3].wrapping_add(0x00000006)) as i16 as i32) as u32;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = (p.r16(p.r[3].wrapping_add(0x00000008)) as i16 as i32) as u32;
                p.r[17] = p.r[29].wrapping_add(0x00000030);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.r[2] = (p.r16(p.r[3].wrapping_add(0x0000000A)) as i16 as i32) as u32;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8013F8C8;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.pc = 0x801408B8;
                return;
            }
            0x8013F8C8 => {
                p.cycles += 4;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8013F8D8;
                p.r[6] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x801408B8;
                return;
            }
            0x8013F8D8 => {
                p.cycles += 3;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8013F8E4;
                p.r[5] = p.r[4].wrapping_add(0u32);
                p.pc = 0x8013FE04;
                return;
            }
            0x8013F8E4 => {
                p.cycles += 3;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x8013F8F0;
                p.r[5] = p.r[4].wrapping_add(0u32);
                p.pc = 0x8013FE04;
                return;
            }
            0x8013F8F0 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8013F8FC;
                p.r[5] = p.r[4].wrapping_add(0u32);
                p.pc = 0x8013FE04;
                return;
            }
            0x8013F8FC => {
                p.cycles += 34;
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000010)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000000), p.r[2] as u16);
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
                p.pc = j_tgt;
                return;
            }
            0x8013F984 => {
                p.cycles += 25;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                p.r[2] = (p.r16(p.r[3].wrapping_add(0x00000006)) as i16 as i32) as u32;
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = (p.r16(p.r[3].wrapping_add(0x00000008)) as i16 as i32) as u32;
                p.r[18] = p.r[29].wrapping_add(0x00000020);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.r[2] = (p.r16(p.r[3].wrapping_add(0x0000000A)) as i16 as i32) as u32;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = (p.r16(p.r[3].wrapping_add(0x0000000C)) as i16 as i32) as u32;
                p.r[17] = p.r[29].wrapping_add(0x00000030);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = (p.r16(p.r[3].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[2]);
                p.r[2] = (p.r16(p.r[3].wrapping_add(0x00000010)) as i16 as i32) as u32;
                p.r[6] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8013F9E8;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.pc = 0x801408B8;
                return;
            }
            0x8013F9E8 => {
                p.cycles += 4;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x8013F9F8;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801408B8;
                return;
            }
            0x8013F9F8 => {
                p.cycles += 3;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8013FA04;
                p.r[5] = p.r[4].wrapping_add(0u32);
                p.pc = 0x8013FE04;
                return;
            }
            0x8013FA04 => {
                p.cycles += 3;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x8013FA10;
                p.r[5] = p.r[4].wrapping_add(0u32);
                p.pc = 0x8013FE04;
                return;
            }
            0x8013FA10 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8013FA1C;
                p.r[5] = p.r[4].wrapping_add(0u32);
                p.pc = 0x8013FE04;
                return;
            }
            0x8013FA1C => {
                p.cycles += 34;
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000010)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000000), p.r[2] as u16);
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
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013faa4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013FAA4 => {
                p.cycles += 25;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                p.r[2] = (p.r16(p.r[3].wrapping_add(0x0000000C)) as i16 as i32) as u32;
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = (p.r16(p.r[3].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                p.r[18] = p.r[29].wrapping_add(0x00000030);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[2]);
                p.r[2] = (p.r16(p.r[3].wrapping_add(0x00000010)) as i16 as i32) as u32;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.r[2] = (p.r16(p.r[3].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = (p.r16(p.r[3].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[16] = p.r[29].wrapping_add(0x00000020);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = (p.r16(p.r[3].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8013FB08;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x801408B8;
                return;
            }
            0x8013FB08 => {
                p.cycles += 4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x8013FB18;
                p.r[6] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x801408B8;
                return;
            }
            0x8013FB18 => {
                p.cycles += 3;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8013FB24;
                p.r[5] = p.r[4].wrapping_add(0u32);
                p.pc = 0x8013FE04;
                return;
            }
            0x8013FB24 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8013FB30;
                p.r[5] = p.r[4].wrapping_add(0u32);
                p.pc = 0x8013FE04;
                return;
            }
            0x8013FB30 => {
                p.cycles += 3;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x8013FB3C;
                p.r[5] = p.r[4].wrapping_add(0u32);
                p.pc = 0x8013FE04;
                return;
            }
            0x8013FB3C => {
                p.cycles += 34;
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000010)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000000), p.r[2] as u16);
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
                p.pc = j_tgt;
                return;
            }
            0x8013FBC4 => {
                p.cycles += 4;
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x000077A0), p.r[31]);
                p.r[31] = 0x8013FBD4;
                p.pc = 0x80140F8C;
                return;
            }
            0x8013FBD4 => {
                p.cycles += 28;
                p.r[31] = 0x80170000;
                p.r[31] = p.r32(p.r[31].wrapping_add(0x000077A0));
                                p.r[2] = p.cop0_read(12);
                p.r[3] = 0x40000000;
                p.r[2] = p.r[2] | p.r[3];
                p.cop0_write(12, p.r[2]);
                                p.r[8] = 0u32.wrapping_add(0x00000155);
                p.gte.write_ctrl(29, p.r[8]);
                                p.r[8] = 0u32.wrapping_add(0x00000100);
                p.gte.write_ctrl(30, p.r[8]);
                                p.r[8] = 0u32.wrapping_add(0x000003E8);
                p.gte.write_ctrl(26, p.r[8]);
                                p.r[8] = 0u32.wrapping_add(0xFFFFEF9E);
                p.gte.write_ctrl(27, p.r[8]);
                                p.r[8] = 0x01400000;
                p.gte.write_ctrl(28, p.r[8]);
                                p.gte.write_ctrl(24, 0u32);
                p.gte.write_ctrl(25, 0u32);
                                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013FC44 => {
                p.cycles += 7;
                p.gte.write_data(30, p.r[4]);
                                                p.r[2] = p.gte.read_data(31);
                p.r[1] = 0u32.wrapping_add(0x00000020);
                let b_taken = p.r[2] == p.r[1];
                p.pc = if b_taken { 0x8013FCC0 } else { 0x8013FC60 };
            }
            0x8013FC60 => {
                p.cycles += 9;
                p.r[8] = p.r[2] & 0x1;
                p.r[10] = 0u32.wrapping_add(0xFFFFFFFE);
                p.r[10] = p.r[2] & p.r[10];
                p.r[9] = 0u32.wrapping_add(0x0000001F);
                p.r[9] = p.r[9].wrapping_sub(p.r[10]);
                p.r[9] = ((p.r[9] as i32) >> 1) as u32;
                p.r[11] = p.r[10].wrapping_add(0xFFFFFFE8);
                let b_taken = (p.r[11] as i32) < 0;
                p.pc = if b_taken { 0x8013FC8C } else { 0x8013FC84 };
            }
            0x8013FC84 => {
                p.cycles += 3;
                p.r[12] = p.r[4] << (p.r[11] & 31);
                let b_taken = 0u32 == 0u32;
                p.r[11] = 0u32.wrapping_add(0x00000018);
                p.pc = if b_taken { 0x8013FC98 } else { 0x8013FC90 };
            }
            0x8013FC8C => {
                p.cycles += 1;
                p.r[11] = 0u32.wrapping_add(0x00000018);
                p.pc = 0x8013FC90;
            }
            0x8013FC90 => {
                p.cycles += 2;
                p.r[11] = p.r[11].wrapping_sub(p.r[10]);
                p.r[12] = ((p.r[4] as i32) >> (p.r[11] & 31)) as u32;
                p.pc = 0x8013FC98;
            }
            0x8013FC98 => {
                p.cycles += 10;
                p.r[12] = p.r[12].wrapping_add(0xFFFFFFC0);
                p.r[12] = p.r[12] << 1;
                p.r[13] = 0x80170000;
                p.r[13] = p.r[13].wrapping_add(p.r[12]);
                p.r[13] = (p.r16(p.r[13].wrapping_add(0x000077B0)) as i16 as i32) as u32;
                                p.r[13] = p.r[13] << (p.r[9] & 31);
                p.r[2] = p.r[13] >> 12;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013FCC0 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[2] = 0u32.wrapping_add(0x00000000);
                p.pc = j_tgt;
                return;
            }
            0x8013FCC8 => {
                p.cycles += 7;
                p.gte.write_data(30, p.r[4]);
                                                p.r[2] = p.gte.read_data(31);
                p.r[1] = 0u32.wrapping_add(0x00000020);
                let b_taken = p.r[2] == p.r[1];
                p.pc = if b_taken { 0x8013FD54 } else { 0x8013FCE4 };
                if b_taken { return; }
            }
            0x8013FCE4 => {
                p.cycles += 9;
                p.r[8] = p.r[2] & 0x1;
                p.r[10] = 0u32.wrapping_add(0xFFFFFFFE);
                p.r[10] = p.r[2] & p.r[10];
                p.r[9] = 0u32.wrapping_add(0x00000013);
                p.r[9] = p.r[9].wrapping_sub(p.r[10]);
                p.r[9] = ((p.r[9] as i32) >> 1) as u32;
                p.r[11] = p.r[10].wrapping_add(0xFFFFFFE8);
                let b_taken = (p.r[11] as i32) < 0;
                p.pc = if b_taken { 0x8013FD10 } else { 0x8013FD08 };
            }
            0x8013FD08 => {
                p.cycles += 3;
                p.r[12] = p.r[4] << (p.r[11] & 31);
                let b_taken = 0u32 == 0u32;
                p.r[11] = 0u32.wrapping_add(0x00000018);
                p.pc = if b_taken { 0x8013FD1C } else { 0x8013FD14 };
                if b_taken { return; }
            }
            0x8013FD10 => {
                p.cycles += 1;
                p.r[11] = 0u32.wrapping_add(0x00000018);
                p.pc = 0x8013FD14;
            }
            0x8013FD14 => {
                p.cycles += 2;
                p.r[11] = p.r[11].wrapping_sub(p.r[10]);
                p.r[12] = ((p.r[4] as i32) >> (p.r[11] & 31)) as u32;
                p.pc = 0x8013FD1C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013fd1c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013FD1C => {
                p.cycles += 8;
                p.r[12] = p.r[12].wrapping_add(0xFFFFFFC0);
                p.r[12] = p.r[12] << 1;
                p.r[13] = 0x80170000;
                p.r[13] = p.r[13].wrapping_add(p.r[12]);
                p.r[13] = (p.r16(p.r[13].wrapping_add(0x000077B0)) as i16 as i32) as u32;
                                let b_taken = (p.r[9] as i32) < 0;
                p.pc = if b_taken { 0x8013FD48 } else { 0x8013FD3C };
            }
            0x8013FD3C => {
                p.cycles += 3;
                p.r[2] = p.r[13] << (p.r[9] & 31);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013FD48 => {
                p.cycles += 3;
                p.r[9] = 0u32.wrapping_sub(p.r[9]);
                let j_tgt = p.r[31];
                p.r[2] = p.r[13] >> (p.r[9] & 31);
                p.pc = j_tgt;
                return;
            }
            0x8013FD54 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[2] = 0u32.wrapping_add(0x00000000);
                p.pc = j_tgt;
                return;
            }
            0x8013FD64 => {
                p.cycles += 7;
                p.gte.write_data(30, p.r[4]);
                                                p.r[2] = p.gte.read_data(31);
                p.r[1] = 0u32.wrapping_add(0x00000020);
                let b_taken = p.r[2] == p.r[1];
                p.pc = if b_taken { 0x8013FDE8 } else { 0x8013FD80 };
            }
            0x8013FD80 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013FDE8 } else { 0x8013FD88 };
            }
            0x8013FD88 => {
                p.cycles += 9;
                p.r[8] = p.r[2] & 0x1;
                p.r[10] = 0u32.wrapping_add(0xFFFFFFFE);
                p.r[10] = p.r[2] & p.r[10];
                p.r[9] = 0u32.wrapping_add(0x0000001F);
                p.r[9] = p.r[9].wrapping_sub(p.r[10]);
                p.r[9] = ((p.r[9] as i32) >> 1) as u32;
                p.r[11] = p.r[10].wrapping_add(0xFFFFFFE8);
                let b_taken = (p.r[11] as i32) < 0;
                p.pc = if b_taken { 0x8013FDB4 } else { 0x8013FDAC };
            }
            0x8013FDAC => {
                p.cycles += 3;
                p.r[12] = p.r[4] << (p.r[11] & 31);
                let b_taken = 0u32 == 0u32;
                p.r[11] = 0u32.wrapping_add(0x00000018);
                p.pc = if b_taken { 0x8013FDC0 } else { 0x8013FDB8 };
            }
            0x8013FDB4 => {
                p.cycles += 1;
                p.r[11] = 0u32.wrapping_add(0x00000018);
                p.pc = 0x8013FDB8;
            }
            0x8013FDB8 => {
                p.cycles += 2;
                p.r[11] = p.r[11].wrapping_sub(p.r[10]);
                p.r[12] = ((p.r[4] as i32) >> (p.r[11] & 31)) as u32;
                p.pc = 0x8013FDC0;
            }
            0x8013FDC0 => {
                p.cycles += 10;
                p.r[12] = p.r[12].wrapping_add(0xFFFFFFC0);
                p.r[12] = p.r[12] << 1;
                p.r[13] = 0x80170000;
                p.r[13] = p.r[13].wrapping_add(p.r[12]);
                p.r[13] = (p.r16(p.r[13].wrapping_add(0x00007944)) as i16 as i32) as u32;
                p.w32(p.r[6].wrapping_add(0x00000000), p.r[9]);
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[13]);
                p.r[2] = 0u32.wrapping_add(0x00000001);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013FDE8 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = j_tgt;
                return;
            }
            0x8013FDF0 => {
                p.cycles += 5;
                p.r[8] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x00000008));
                let b_taken = 0u32 == 0u32;
                p.r[7] = p.r[31].wrapping_add(0u32);
                p.pc = if b_taken { 0x8013FE44 } else { 0x8013FE04 };
            }
            0x8013FE04 => {
                p.cycles += 6;
                p.r[8] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[7] = p.r[31].wrapping_add(0u32);
                p.r[31] = 0x8013FE1C;
                p.pc = 0x8013FE60;
                return;
            }
            0x8013FE1C => {
                p.cycles += 5;
                p.r[31] = p.r[7].wrapping_add(0u32);
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[8]);
                p.w32(p.r[5].wrapping_add(0x00000004), p.r[9]);
                let j_tgt = p.r[31];
                p.w32(p.r[5].wrapping_add(0x00000008), p.r[10]);
                p.pc = j_tgt;
                return;
            }
            0x8013FE30 => {
                p.cycles += 5;
                p.r[8] = (p.r16(p.r[4].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[9] = (p.r16(p.r[4].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[10] = (p.r16(p.r[4].wrapping_add(0x00000004)) as i16 as i32) as u32;
                                p.r[7] = p.r[31].wrapping_add(0u32);
                p.pc = 0x8013FE44;
            }
            0x8013FE44 => {
                p.cycles += 2;
                p.r[31] = 0x8013FE4C;
                p.pc = 0x8013FE60;
                return;
            }
            0x8013FE4C => {
                p.cycles += 5;
                p.r[31] = p.r[7].wrapping_add(0u32);
                p.w16(p.r[5].wrapping_add(0x00000000), p.r[8] as u16);
                p.w16(p.r[5].wrapping_add(0x00000002), p.r[9] as u16);
                let j_tgt = p.r[31];
                p.w16(p.r[5].wrapping_add(0x00000004), p.r[10] as u16);
                p.pc = j_tgt;
                return;
            }
            0x8013FE60 => {
                p.cycles += 21;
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
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFE);
                p.r[3] = p.r[3] & p.r[1];
                p.r[14] = 0u32.wrapping_add(0x0000001F);
                p.r[14] = p.r[14].wrapping_sub(p.r[3]);
                p.r[11] = p.r[3].wrapping_add(0xFFFFFFE8);
                let b_taken = (p.r[11] as i32) < 0;
                p.r[14] = ((p.r[14] as i32) >> 1) as u32;
                p.pc = if b_taken { 0x8013FEBC } else { 0x8013FEB4 };
                if b_taken { return; }
            }
            0x8013FEB4 => {
                p.cycles += 2;
                let b_taken = 0u32 == 0u32;
                p.r[12] = p.r[2] << (p.r[11] & 31);
                p.pc = if b_taken { 0x8013FEC8 } else { 0x8013FEBC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

