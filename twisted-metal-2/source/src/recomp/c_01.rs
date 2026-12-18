// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800D2270 {
        if v_pc >= 0x800D1BF0 && v_pc <= 0x800D1D20 { f_800d1bf0(p); return; }
        if v_pc >= 0x800D1D3C && v_pc <= 0x800D1E40 { f_800d1d3c(p); return; }
        if v_pc >= 0x800D1E48 && v_pc <= 0x800D1EF0 { f_800d1e48(p); return; }
        if v_pc >= 0x800D1EF8 && v_pc <= 0x800D1FA0 { f_800d1ef8(p); return; }
        if v_pc >= 0x800D1FA8 && v_pc <= 0x800D2050 { f_800d1fa8(p); return; }
        if v_pc >= 0x800D2058 && v_pc <= 0x800D2104 { f_800d2058(p); return; }
        if v_pc >= 0x800D210C && v_pc <= 0x800D21B4 { f_800d210c(p); return; }
        if v_pc >= 0x800D21BC && v_pc <= 0x800D2268 { f_800d21bc(p); return; }
    } else {
        if v_pc >= 0x800D2270 && v_pc <= 0x800D2318 { f_800d2270(p); return; }
        if v_pc >= 0x800D2320 && v_pc <= 0x800D23C8 { f_800d2320(p); return; }
        if v_pc >= 0x800D23D0 && v_pc <= 0x800D2478 { f_800d23d0(p); return; }
        if v_pc >= 0x800D2484 && v_pc <= 0x800D252C { f_800d2484(p); return; }
        if v_pc >= 0x800D2534 && v_pc <= 0x800D25DC { f_800d2534(p); return; }
        if v_pc >= 0x800D25E4 && v_pc <= 0x800D268C { f_800d25e4(p); return; }
        if v_pc >= 0x800D2694 && v_pc <= 0x800D273C { f_800d2694(p); return; }
        if v_pc >= 0x800D2744 && v_pc <= 0x800D27EC { f_800d2744(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800d1bf0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D1BF0 => {
                p.cycles += 1;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.pc = 0x800D1BF4;
            }
            0x800D1BF4 => {
                p.cycles += 1;
                p.w32(p.r[28].wrapping_add(0x00000518), p.r[4]);
                p.pc = 0x800D1BF8;
            }
            0x800D1BF8 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D1C00 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000008));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D1C0C => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000008), 0u32);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D1C18 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D1C24 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000010), p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D1C30 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D1C38 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000510));
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x0000118C);
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x800D1C5C } else { 0x800D1C4C };
            }
            0x800D1C4C => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x0000130C);
                p.pc = 0x800D1C64;
            }
            0x800D1C5C => {
                p.cycles += 2;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x0000128C);
                p.pc = 0x800D1C64;
            }
            0x800D1C64 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000514), p.r[2]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D1C70 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = 0x80010000;
                p.r[16] = p.r[16] | 0x9C40;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[16] = 0x80010000;
                p.r[16] = p.r[16] | 0x9C44;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[16] = 0x80010000;
                let b_taken = p.r[4] == 0u32;
                p.r[16] = p.r[16] | 0x9C48;
                p.pc = if b_taken { 0x800D1CAC } else { 0x800D1CA8 };
            }
            0x800D1CA8 => {
                p.cycles += 1;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.pc = 0x800D1CAC;
            }
            0x800D1CAC => {
                p.cycles += 8;
                p.r[16] = 0x80010000;
                p.r[16] = p.r[16] | 0x9C4C;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[16] = 0x80010000;
                p.r[16] = p.r[16] | 0x9C50;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[31] = 0x800D1CCC;
                p.pc = 0x8015166C;
                return;
            }
            0x800D1CCC => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[16] = 0x80010000;
                p.r[16] = p.r[16] | 0x9C58;
                p.w32(p.r[28].wrapping_add(0x0000051C), p.r[2]);
                p.r[18] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[17] = 0u32.wrapping_add(0u32);
                p.r[16] = 0x80010000;
                p.w32(p.r[28].wrapping_add(0x00000524), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000528), 0u32);
                let b_taken = p.r[18] == 0u32;
                p.r[16] = p.r[16] | 0x9C5C;
                p.pc = if b_taken { 0x800D1D48 } else { 0x800D1CF8 };
                if b_taken { return; }
            }
            0x800D1CF8 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D1D20 } else { 0x800D1D08 };
            }
            0x800D1D08 => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0xFFFFE910);
                p.r[31] = 0x800D1D18;
                p.pc = 0x801388A8;
                return;
            }
            0x800D1D18 => {
                p.cycles += 2;
                p.pc = 0x800D1D48;
                return;
            }
            0x800D1D20 => {
                p.cycles += 7;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[5] = p.r32(p.r[28].wrapping_add(0x0000051C));
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.r[6] = 0x800D0000;
                p.r[6] = p.r[6].wrapping_add(0x00001DB0);
                p.r[31] = 0x800D1D3C;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = 0x8014ABF8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d1d3c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D1D3C => {
                p.cycles += 3;
                p.r[2] = if p.r[17] < p.r[18] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D1CF8 } else { 0x800D1D48 };
                if b_taken { return; }
            }
            0x800D1D48 => {
                p.cycles += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D1D64 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x800D1D7C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x8014952C;
                return;
            }
            0x800D1D7C => {
                p.cycles += 3;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800D1D88;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80149444;
                return;
            }
            0x800D1D88 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800D1D94;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801495A8;
                return;
            }
            0x800D1D94 => {
                p.cycles += 7;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D1DB0 => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[6].wrapping_add(0u32);
                p.r[2] = if (p.r[16] as i32) < 9000 { 1 } else { 0 };
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.pc = if b_taken { 0x800D1DEC } else { 0x800D1DDC };
            }
            0x800D1DDC => {
                p.cycles += 2;
                p.r[31] = 0x800D1DE4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80121E18;
                return;
            }
            0x800D1DE4 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D1DEC => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xD4;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 213 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2FE0 } else { 0x800D1DF8 };
                if b_taken { return; }
            }
            0x800D1DF8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x70;
                p.pc = if b_taken { 0x800D239C } else { 0x800D1E00 };
                if b_taken { return; }
            }
            0x800D1E00 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 113 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2A28 } else { 0x800D1E08 };
                if b_taken { return; }
            }
            0x800D1E08 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x37;
                p.pc = if b_taken { 0x800D20D0 } else { 0x800D1E10 };
                if b_taken { return; }
            }
            0x800D1E10 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 56 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2B88 } else { 0x800D1E18 };
                if b_taken { return; }
            }
            0x800D1E18 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x22;
                p.pc = if b_taken { 0x800D1F6C } else { 0x800D1E20 };
                if b_taken { return; }
            }
            0x800D1E20 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 35 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2B20 } else { 0x800D1E28 };
                if b_taken { return; }
            }
            0x800D1E28 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x13;
                p.pc = if b_taken { 0x800D1ED4 } else { 0x800D1E30 };
                if b_taken { return; }
            }
            0x800D1E30 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 20 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2B60 } else { 0x800D1E38 };
                if b_taken { return; }
            }
            0x800D1E38 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x800D1E84 } else { 0x800D1E40 };
                if b_taken { return; }
            }
            0x800D1E40 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 4 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2924 } else { 0x800D1E48 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d1e48(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D1E48 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800D1E68 } else { 0x800D1E50 };
            }
            0x800D1E50 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x800D2944 } else { 0x800D1E58 };
                if b_taken { return; }
            }
            0x800D1E58 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.pc = if b_taken { 0x800D2978 } else { 0x800D1E60 };
                if b_taken { return; }
            }
            0x800D1E60 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D1E68 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x10;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x12;
                p.pc = if b_taken { 0x800D29B0 } else { 0x800D1E74 };
                if b_taken { return; }
            }
            0x800D1E74 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.pc = if b_taken { 0x800D2B00 } else { 0x800D1E7C };
                if b_taken { return; }
            }
            0x800D1E7C => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D1E84 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x16;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 23 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2FE0 } else { 0x800D1E90 };
                if b_taken { return; }
            }
            0x800D1E90 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x14;
                p.pc = if b_taken { 0x800D1EB0 } else { 0x800D1E98 };
            }
            0x800D1E98 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x15;
                p.pc = if b_taken { 0x800D2FE0 } else { 0x800D1EA0 };
                if b_taken { return; }
            }
            0x800D1EA0 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D2B78 } else { 0x800D1EA8 };
                if b_taken { return; }
            }
            0x800D1EA8 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D1EB0 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x18;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 24 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2B9C } else { 0x800D1EBC };
                if b_taken { return; }
            }
            0x800D1EBC => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x20;
                p.pc = if b_taken { 0x800D2B88 } else { 0x800D1EC4 };
                if b_taken { return; }
            }
            0x800D1EC4 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.pc = if b_taken { 0x800D29C4 } else { 0x800D1ECC };
                if b_taken { return; }
            }
            0x800D1ECC => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D1ED4 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x28;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 41 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2B9C } else { 0x800D1EE0 };
                if b_taken { return; }
            }
            0x800D1EE0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x25;
                p.pc = if b_taken { 0x800D1F2C } else { 0x800D1EE8 };
                if b_taken { return; }
            }
            0x800D1EE8 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 38 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2B74 } else { 0x800D1EF0 };
                if b_taken { return; }
            }
            0x800D1EF0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x23;
                p.pc = if b_taken { 0x800D1F10 } else { 0x800D1EF8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d1ef8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D1EF8 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x24;
                p.pc = if b_taken { 0x800D2B60 } else { 0x800D1F00 };
                if b_taken { return; }
            }
            0x800D1F00 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D2FE4 } else { 0x800D1F08 };
                if b_taken { return; }
            }
            0x800D1F08 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D1F10 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x26;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x27;
                p.pc = if b_taken { 0x800D2FE0 } else { 0x800D1F1C };
                if b_taken { return; }
            }
            0x800D1F1C => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.pc = if b_taken { 0x800D2B88 } else { 0x800D1F24 };
                if b_taken { return; }
            }
            0x800D1F24 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D1F2C => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x33;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 52 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2B60 } else { 0x800D1F38 };
                if b_taken { return; }
            }
            0x800D1F38 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x30;
                p.pc = if b_taken { 0x800D1F58 } else { 0x800D1F40 };
            }
            0x800D1F40 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x32;
                p.pc = if b_taken { 0x800D29D8 } else { 0x800D1F48 };
                if b_taken { return; }
            }
            0x800D1F48 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.pc = if b_taken { 0x800D2B00 } else { 0x800D1F50 };
                if b_taken { return; }
            }
            0x800D1F50 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D1F58 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x35;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D2B78 } else { 0x800D1F64 };
                if b_taken { return; }
            }
            0x800D1F64 => {
                p.cycles += 2;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D2FE4;
                return;
            }
            0x800D1F6C => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x54;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 85 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2FE0 } else { 0x800D1F78 };
                if b_taken { return; }
            }
            0x800D1F78 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x45;
                p.pc = if b_taken { 0x800D2024 } else { 0x800D1F80 };
                if b_taken { return; }
            }
            0x800D1F80 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 70 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2B74 } else { 0x800D1F88 };
                if b_taken { return; }
            }
            0x800D1F88 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x42;
                p.pc = if b_taken { 0x800D1FD4 } else { 0x800D1F90 };
                if b_taken { return; }
            }
            0x800D1F90 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 67 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2B00 } else { 0x800D1F98 };
                if b_taken { return; }
            }
            0x800D1F98 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x38;
                p.pc = if b_taken { 0x800D1FB8 } else { 0x800D1FA0 };
                if b_taken { return; }
            }
            0x800D1FA0 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x40;
                p.pc = if b_taken { 0x800D2B9C } else { 0x800D1FA8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d1fa8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D1FA8 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.pc = if b_taken { 0x800D29EC } else { 0x800D1FB0 };
                if b_taken { return; }
            }
            0x800D1FB0 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D1FB8 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x43;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x44;
                p.pc = if b_taken { 0x800D2B60 } else { 0x800D1FC4 };
                if b_taken { return; }
            }
            0x800D1FC4 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D2FE4 } else { 0x800D1FCC };
                if b_taken { return; }
            }
            0x800D1FCC => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D1FD4 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x48;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 73 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2B9C } else { 0x800D1FE0 };
                if b_taken { return; }
            }
            0x800D1FE0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x46;
                p.pc = if b_taken { 0x800D2000 } else { 0x800D1FE8 };
            }
            0x800D1FE8 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x47;
                p.pc = if b_taken { 0x800D2FE0 } else { 0x800D1FF0 };
                if b_taken { return; }
            }
            0x800D1FF0 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.pc = if b_taken { 0x800D2B88 } else { 0x800D1FF8 };
                if b_taken { return; }
            }
            0x800D1FF8 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2000 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x52;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 83 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2B00 } else { 0x800D200C };
                if b_taken { return; }
            }
            0x800D200C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x50;
                p.pc = if b_taken { 0x800D2B60 } else { 0x800D2014 };
                if b_taken { return; }
            }
            0x800D2014 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.pc = if b_taken { 0x800D2A00 } else { 0x800D201C };
                if b_taken { return; }
            }
            0x800D201C => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2024 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x62;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 99 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2B00 } else { 0x800D2030 };
                if b_taken { return; }
            }
            0x800D2030 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x57;
                p.pc = if b_taken { 0x800D207C } else { 0x800D2038 };
                if b_taken { return; }
            }
            0x800D2038 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 88 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2B88 } else { 0x800D2040 };
                if b_taken { return; }
            }
            0x800D2040 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x55;
                p.pc = if b_taken { 0x800D2060 } else { 0x800D2048 };
                if b_taken { return; }
            }
            0x800D2048 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x56;
                p.pc = if b_taken { 0x800D2B74 } else { 0x800D2050 };
                if b_taken { return; }
            }
            0x800D2050 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D2FE4 } else { 0x800D2058 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d2058(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D2058 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2060 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x58;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x60;
                p.pc = if b_taken { 0x800D2B9C } else { 0x800D206C };
                if b_taken { return; }
            }
            0x800D206C => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.pc = if b_taken { 0x800D2A14 } else { 0x800D2074 };
                if b_taken { return; }
            }
            0x800D2074 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D207C => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x65;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 102 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2B74 } else { 0x800D2088 };
                if b_taken { return; }
            }
            0x800D2088 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x63;
                p.pc = if b_taken { 0x800D20A8 } else { 0x800D2090 };
            }
            0x800D2090 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x64;
                p.pc = if b_taken { 0x800D2B60 } else { 0x800D2098 };
                if b_taken { return; }
            }
            0x800D2098 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D2FE4 } else { 0x800D20A0 };
                if b_taken { return; }
            }
            0x800D20A0 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D20A8 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x67;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 103 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2B88 } else { 0x800D20B4 };
                if b_taken { return; }
            }
            0x800D20B4 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D2FE4 } else { 0x800D20BC };
                if b_taken { return; }
            }
            0x800D20BC => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x68;
                let b_taken = p.r[16] == p.r[2];
                p.pc = if b_taken { 0x800D2BA0 } else { 0x800D20C8 };
                if b_taken { return; }
            }
            0x800D20C8 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D20D0 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xA3;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 164 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2B60 } else { 0x800D20DC };
                if b_taken { return; }
            }
            0x800D20DC => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x86;
                p.pc = if b_taken { 0x800D224C } else { 0x800D20E4 };
                if b_taken { return; }
            }
            0x800D20E4 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 135 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2FE0 } else { 0x800D20EC };
                if b_taken { return; }
            }
            0x800D20EC => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x77;
                p.pc = if b_taken { 0x800D2190 } else { 0x800D20F4 };
                if b_taken { return; }
            }
            0x800D20F4 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 120 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2B88 } else { 0x800D20FC };
                if b_taken { return; }
            }
            0x800D20FC => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x74;
                p.pc = if b_taken { 0x800D2148 } else { 0x800D2104 };
                if b_taken { return; }
            }
            0x800D2104 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 117 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2FE0 } else { 0x800D210C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d210c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D210C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x72;
                p.pc = if b_taken { 0x800D212C } else { 0x800D2114 };
            }
            0x800D2114 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x73;
                p.pc = if b_taken { 0x800D2B00 } else { 0x800D211C };
                if b_taken { return; }
            }
            0x800D211C => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D2B64 } else { 0x800D2124 };
                if b_taken { return; }
            }
            0x800D2124 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D212C => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x75;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x76;
                p.pc = if b_taken { 0x800D2B74 } else { 0x800D2138 };
                if b_taken { return; }
            }
            0x800D2138 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D2FE4 } else { 0x800D2140 };
                if b_taken { return; }
            }
            0x800D2140 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2148 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x82;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 131 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2B00 } else { 0x800D2154 };
                if b_taken { return; }
            }
            0x800D2154 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x78;
                p.pc = if b_taken { 0x800D2174 } else { 0x800D215C };
            }
            0x800D215C => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x80;
                p.pc = if b_taken { 0x800D2B9C } else { 0x800D2164 };
                if b_taken { return; }
            }
            0x800D2164 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.pc = if b_taken { 0x800D2A3C } else { 0x800D216C };
                if b_taken { return; }
            }
            0x800D216C => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2174 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x84;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 133 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2FE0 } else { 0x800D2180 };
                if b_taken { return; }
            }
            0x800D2180 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D2B78 } else { 0x800D2188 };
                if b_taken { return; }
            }
            0x800D2188 => {
                p.cycles += 2;
                p.pc = 0x800D2B60;
                return;
            }
            0x800D2190 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x94;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 149 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2FE0 } else { 0x800D219C };
                if b_taken { return; }
            }
            0x800D219C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x90;
                p.pc = if b_taken { 0x800D21E8 } else { 0x800D21A4 };
                if b_taken { return; }
            }
            0x800D21A4 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 145 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2A50 } else { 0x800D21AC };
                if b_taken { return; }
            }
            0x800D21AC => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x87;
                p.pc = if b_taken { 0x800D21CC } else { 0x800D21B4 };
                if b_taken { return; }
            }
            0x800D21B4 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x88;
                p.pc = if b_taken { 0x800D2B88 } else { 0x800D21BC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d21bc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D21BC => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D2BA0 } else { 0x800D21C4 };
                if b_taken { return; }
            }
            0x800D21C4 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D21CC => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x92;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x93;
                p.pc = if b_taken { 0x800D2B00 } else { 0x800D21D8 };
                if b_taken { return; }
            }
            0x800D21D8 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D2B64 } else { 0x800D21E0 };
                if b_taken { return; }
            }
            0x800D21E0 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D21E8 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x97;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 152 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2B88 } else { 0x800D21F4 };
                if b_taken { return; }
            }
            0x800D21F4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x95;
                p.pc = if b_taken { 0x800D2214 } else { 0x800D21FC };
            }
            0x800D21FC => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x96;
                p.pc = if b_taken { 0x800D2B74 } else { 0x800D2204 };
                if b_taken { return; }
            }
            0x800D2204 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D2FE4 } else { 0x800D220C };
                if b_taken { return; }
            }
            0x800D220C => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2214 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xA0;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 161 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2A64 } else { 0x800D2220 };
                if b_taken { return; }
            }
            0x800D2220 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x98;
                p.pc = if b_taken { 0x800D2238 } else { 0x800D2228 };
            }
            0x800D2228 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D2BA0 } else { 0x800D2230 };
                if b_taken { return; }
            }
            0x800D2230 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2238 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xA2;
                let b_taken = p.r[16] == p.r[2];
                p.pc = if b_taken { 0x800D2B00 } else { 0x800D2244 };
                if b_taken { return; }
            }
            0x800D2244 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D224C => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xB8;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 185 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2B9C } else { 0x800D2258 };
                if b_taken { return; }
            }
            0x800D2258 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xB0;
                p.pc = if b_taken { 0x800D22FC } else { 0x800D2260 };
                if b_taken { return; }
            }
            0x800D2260 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 177 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2A84 } else { 0x800D2268 };
                if b_taken { return; }
            }
            0x800D2268 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xA6;
                p.pc = if b_taken { 0x800D22B4 } else { 0x800D2270 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d2270(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D2270 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 167 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2FE0 } else { 0x800D2278 };
                if b_taken { return; }
            }
            0x800D2278 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xA4;
                p.pc = if b_taken { 0x800D2298 } else { 0x800D2280 };
            }
            0x800D2280 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0xA5;
                p.pc = if b_taken { 0x800D2FE0 } else { 0x800D2288 };
                if b_taken { return; }
            }
            0x800D2288 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D2B78 } else { 0x800D2290 };
                if b_taken { return; }
            }
            0x800D2290 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2298 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xA7;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0xA8;
                p.pc = if b_taken { 0x800D2B88 } else { 0x800D22A4 };
                if b_taken { return; }
            }
            0x800D22A4 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D2BA0 } else { 0x800D22AC };
                if b_taken { return; }
            }
            0x800D22AC => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D22B4 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xB4;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 181 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2FE0 } else { 0x800D22C0 };
                if b_taken { return; }
            }
            0x800D22C0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xB2;
                p.pc = if b_taken { 0x800D22E0 } else { 0x800D22C8 };
            }
            0x800D22C8 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0xB3;
                p.pc = if b_taken { 0x800D2B30 } else { 0x800D22D0 };
                if b_taken { return; }
            }
            0x800D22D0 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D2B64 } else { 0x800D22D8 };
                if b_taken { return; }
            }
            0x800D22D8 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D22E0 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xB6;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 183 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2FE0 } else { 0x800D22EC };
                if b_taken { return; }
            }
            0x800D22EC => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D2B88 } else { 0x800D22F4 };
                if b_taken { return; }
            }
            0x800D22F4 => {
                p.cycles += 2;
                p.pc = 0x800D2B78;
                return;
            }
            0x800D22FC => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xC7;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 200 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2B88 } else { 0x800D2308 };
                if b_taken { return; }
            }
            0x800D2308 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xC3;
                p.pc = if b_taken { 0x800D234C } else { 0x800D2310 };
                if b_taken { return; }
            }
            0x800D2310 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 196 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2B60 } else { 0x800D2318 };
                if b_taken { return; }
            }
            0x800D2318 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xC0;
                p.pc = if b_taken { 0x800D2338 } else { 0x800D2320 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d2320(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D2320 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0xC2;
                p.pc = if b_taken { 0x800D2A98 } else { 0x800D2328 };
                if b_taken { return; }
            }
            0x800D2328 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.pc = if b_taken { 0x800D2B40 } else { 0x800D2330 };
                if b_taken { return; }
            }
            0x800D2330 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2338 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xC5;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D2B78 } else { 0x800D2344 };
                if b_taken { return; }
            }
            0x800D2344 => {
                p.cycles += 2;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D2FE4;
                return;
            }
            0x800D234C => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xCA;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 203 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D30C0 } else { 0x800D2358 };
                if b_taken { return; }
            }
            0x800D2358 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xC8;
                p.pc = if b_taken { 0x800D2378 } else { 0x800D2360 };
            }
            0x800D2360 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0xC9;
                p.pc = if b_taken { 0x800D2B9C } else { 0x800D2368 };
                if b_taken { return; }
            }
            0x800D2368 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.pc = if b_taken { 0x800D30B0 } else { 0x800D2370 };
                if b_taken { return; }
            }
            0x800D2370 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2378 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xD2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 211 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2B00 } else { 0x800D2384 };
                if b_taken { return; }
            }
            0x800D2384 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xD0;
                p.pc = if b_taken { 0x800D2B60 } else { 0x800D238C };
                if b_taken { return; }
            }
            0x800D238C => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.pc = if b_taken { 0x800D2AAC } else { 0x800D2394 };
                if b_taken { return; }
            }
            0x800D2394 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D239C => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x2AC;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 685 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2F2C } else { 0x800D23A8 };
                if b_taken { return; }
            }
            0x800D23A8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x19B;
                p.pc = if b_taken { 0x800D2660 } else { 0x800D23B0 };
                if b_taken { return; }
            }
            0x800D23B0 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 412 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2D48 } else { 0x800D23B8 };
                if b_taken { return; }
            }
            0x800D23B8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xF0;
                p.pc = if b_taken { 0x800D2520 } else { 0x800D23C0 };
                if b_taken { return; }
            }
            0x800D23C0 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 241 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2AE4 } else { 0x800D23C8 };
                if b_taken { return; }
            }
            0x800D23C8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xE2;
                p.pc = if b_taken { 0x800D2478 } else { 0x800D23D0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d23d0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D23D0 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 227 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2B50 } else { 0x800D23D8 };
                if b_taken { return; }
            }
            0x800D23D8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xD7;
                p.pc = if b_taken { 0x800D2424 } else { 0x800D23E0 };
            }
            0x800D23E0 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 216 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2B88 } else { 0x800D23E8 };
                if b_taken { return; }
            }
            0x800D23E8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xD5;
                p.pc = if b_taken { 0x800D2408 } else { 0x800D23F0 };
            }
            0x800D23F0 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0xD6;
                p.pc = if b_taken { 0x800D2B74 } else { 0x800D23F8 };
                if b_taken { return; }
            }
            0x800D23F8 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D2FE4 } else { 0x800D2400 };
                if b_taken { return; }
            }
            0x800D2400 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2408 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xD8;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0xE0;
                p.pc = if b_taken { 0x800D2B9C } else { 0x800D2414 };
                if b_taken { return; }
            }
            0x800D2414 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.pc = if b_taken { 0x800D2AC0 } else { 0x800D241C };
                if b_taken { return; }
            }
            0x800D241C => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2424 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xE5;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 230 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2B74 } else { 0x800D2430 };
                if b_taken { return; }
            }
            0x800D2430 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xE3;
                p.pc = if b_taken { 0x800D2450 } else { 0x800D2438 };
            }
            0x800D2438 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0xE4;
                p.pc = if b_taken { 0x800D2B60 } else { 0x800D2440 };
                if b_taken { return; }
            }
            0x800D2440 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D2FE4 } else { 0x800D2448 };
                if b_taken { return; }
            }
            0x800D2448 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2450 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xE7;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 231 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2B88 } else { 0x800D245C };
                if b_taken { return; }
            }
            0x800D245C => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D2FE4 } else { 0x800D2464 };
                if b_taken { return; }
            }
            0x800D2464 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xE8;
                let b_taken = p.r[16] == p.r[2];
                p.pc = if b_taken { 0x800D2BA0 } else { 0x800D2470 };
                if b_taken { return; }
            }
            0x800D2470 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2478 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xF7;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 248 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2B88 } else { 0x800D2484 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d2484(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D2484 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xF4;
                p.pc = if b_taken { 0x800D24D0 } else { 0x800D248C };
            }
            0x800D248C => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 245 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2FE0 } else { 0x800D2494 };
                if b_taken { return; }
            }
            0x800D2494 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xF2;
                p.pc = if b_taken { 0x800D24B4 } else { 0x800D249C };
            }
            0x800D249C => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0xF3;
                p.pc = if b_taken { 0x800D2B10 } else { 0x800D24A4 };
                if b_taken { return; }
            }
            0x800D24A4 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D2B64 } else { 0x800D24AC };
                if b_taken { return; }
            }
            0x800D24AC => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D24B4 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xF5;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0xF6;
                p.pc = if b_taken { 0x800D2B74 } else { 0x800D24C0 };
                if b_taken { return; }
            }
            0x800D24C0 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D2FE4 } else { 0x800D24C8 };
                if b_taken { return; }
            }
            0x800D24C8 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D24D0 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x191;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 402 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2D48 } else { 0x800D24DC };
                if b_taken { return; }
            }
            0x800D24DC => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xF8;
                p.pc = if b_taken { 0x800D24FC } else { 0x800D24E4 };
            }
            0x800D24E4 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0xF9;
                p.pc = if b_taken { 0x800D2B9C } else { 0x800D24EC };
                if b_taken { return; }
            }
            0x800D24EC => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D2BB0 } else { 0x800D24F4 };
                if b_taken { return; }
            }
            0x800D24F4 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D24FC => {
                p.cycles += 3;
                p.r[2] = if (p.r[16] as i32) < 403 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[16] as i32) < 405 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D3178 } else { 0x800D2508 };
                if b_taken { return; }
            }
            0x800D2508 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x196;
                p.pc = if b_taken { 0x800D2D48 } else { 0x800D2510 };
                if b_taken { return; }
            }
            0x800D2510 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.pc = if b_taken { 0x800D2D48 } else { 0x800D2518 };
                if b_taken { return; }
            }
            0x800D2518 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2520 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x28C;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 653 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2E80 } else { 0x800D252C };
                if b_taken { return; }
            }
            0x800D252C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 511 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D25C0 } else { 0x800D2534 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d2534(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D2534 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 500 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2578 } else { 0x800D253C };
            }
            0x800D253C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 420 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2BC8 } else { 0x800D2544 };
                if b_taken { return; }
            }
            0x800D2544 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 417 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2564 } else { 0x800D254C };
            }
            0x800D254C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x19D;
                p.pc = if b_taken { 0x800D2D48 } else { 0x800D2554 };
                if b_taken { return; }
            }
            0x800D2554 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.pc = if b_taken { 0x800D2D48 } else { 0x800D255C };
                if b_taken { return; }
            }
            0x800D255C => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2564 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x1AE;
                let b_taken = p.r[16] == p.r[2];
                p.pc = if b_taken { 0x800D2D48 } else { 0x800D2570 };
                if b_taken { return; }
            }
            0x800D2570 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2578 => {
                p.cycles += 3;
                p.r[2] = if (p.r[16] as i32) < 518 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 516 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D259C } else { 0x800D2584 };
            }
            0x800D2584 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x202;
                p.pc = if b_taken { 0x800D2C90 } else { 0x800D258C };
                if b_taken { return; }
            }
            0x800D258C => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D2C94 } else { 0x800D2594 };
                if b_taken { return; }
            }
            0x800D2594 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D259C => {
                p.cycles += 3;
                p.r[2] = if (p.r[16] as i32) < 519 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[16] as i32) < 521 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D3178 } else { 0x800D25A8 };
                if b_taken { return; }
            }
            0x800D25A8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x28A;
                p.pc = if b_taken { 0x800D2BC8 } else { 0x800D25B0 };
                if b_taken { return; }
            }
            0x800D25B0 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.pc = if b_taken { 0x800D2E10 } else { 0x800D25B8 };
                if b_taken { return; }
            }
            0x800D25B8 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D25C0 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x295;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 662 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2E40 } else { 0x800D25CC };
                if b_taken { return; }
            }
            0x800D25CC => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x290;
                p.pc = if b_taken { 0x800D2618 } else { 0x800D25D4 };
                if b_taken { return; }
            }
            0x800D25D4 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 657 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2E60 } else { 0x800D25DC };
                if b_taken { return; }
            }
            0x800D25DC => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x28D;
                p.pc = if b_taken { 0x800D25FC } else { 0x800D25E4 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d25e4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D25E4 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x28E;
                p.pc = if b_taken { 0x800D2E70 } else { 0x800D25EC };
                if b_taken { return; }
            }
            0x800D25EC => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.pc = if b_taken { 0x800D2E20 } else { 0x800D25F4 };
                if b_taken { return; }
            }
            0x800D25F4 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D25FC => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x292;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x294;
                p.pc = if b_taken { 0x800D2E90 } else { 0x800D2608 };
                if b_taken { return; }
            }
            0x800D2608 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.pc = if b_taken { 0x800D2E30 } else { 0x800D2610 };
                if b_taken { return; }
            }
            0x800D2610 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2618 => {
                p.cycles += 3;
                p.r[2] = if (p.r[16] as i32) < 674 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 670 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2644 } else { 0x800D2624 };
            }
            0x800D2624 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x296;
                p.pc = if b_taken { 0x800D2FA4 } else { 0x800D262C };
                if b_taken { return; }
            }
            0x800D262C => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x29D;
                p.pc = if b_taken { 0x800D2E50 } else { 0x800D2634 };
                if b_taken { return; }
            }
            0x800D2634 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.pc = if b_taken { 0x800D2F80 } else { 0x800D263C };
                if b_taken { return; }
            }
            0x800D263C => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2644 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x2A9;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x2AB;
                p.pc = if b_taken { 0x800D2EEC } else { 0x800D2650 };
                if b_taken { return; }
            }
            0x800D2650 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.pc = if b_taken { 0x800D2F1C } else { 0x800D2658 };
                if b_taken { return; }
            }
            0x800D2658 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2660 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x914;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 2325 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2D04 } else { 0x800D266C };
                if b_taken { return; }
            }
            0x800D266C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x514;
                p.pc = if b_taken { 0x800D27C8 } else { 0x800D2674 };
                if b_taken { return; }
            }
            0x800D2674 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 1301 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D3178 } else { 0x800D267C };
                if b_taken { return; }
            }
            0x800D267C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x2B2;
                p.pc = if b_taken { 0x800D2730 } else { 0x800D2684 };
                if b_taken { return; }
            }
            0x800D2684 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 691 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2F38 } else { 0x800D268C };
                if b_taken { return; }
            }
            0x800D268C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x2AF;
                p.pc = if b_taken { 0x800D26D8 } else { 0x800D2694 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d2694(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D2694 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 688 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2F70 } else { 0x800D269C };
                if b_taken { return; }
            }
            0x800D269C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x2AD;
                p.pc = if b_taken { 0x800D26BC } else { 0x800D26A4 };
            }
            0x800D26A4 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x2AE;
                p.pc = if b_taken { 0x800D2EA0 } else { 0x800D26AC };
                if b_taken { return; }
            }
            0x800D26AC => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D2EB0 } else { 0x800D26B4 };
                if b_taken { return; }
            }
            0x800D26B4 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D26BC => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x2B0;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x2B1;
                p.pc = if b_taken { 0x800D2EB8 } else { 0x800D26C8 };
                if b_taken { return; }
            }
            0x800D26C8 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D2EC8 } else { 0x800D26D0 };
                if b_taken { return; }
            }
            0x800D26D0 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D26D8 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x2B5;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 694 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2D18 } else { 0x800D26E4 };
                if b_taken { return; }
            }
            0x800D26E4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x2B3;
                p.pc = if b_taken { 0x800D2704 } else { 0x800D26EC };
            }
            0x800D26EC => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x2B4;
                p.pc = if b_taken { 0x800D2F48 } else { 0x800D26F4 };
                if b_taken { return; }
            }
            0x800D26F4 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.pc = if b_taken { 0x800D30D0 } else { 0x800D26FC };
                if b_taken { return; }
            }
            0x800D26FC => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D2704 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x4EC;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 1260 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2D28 } else { 0x800D2710 };
                if b_taken { return; }
            }
            0x800D2710 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[16] as i32) < 1294 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D3178 } else { 0x800D2718 };
                if b_taken { return; }
            }
            0x800D2718 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 1290 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D3178 } else { 0x800D2720 };
                if b_taken { return; }
            }
            0x800D2720 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D3178 } else { 0x800D2728 };
                if b_taken { return; }
            }
            0x800D2728 => {
                p.cycles += 2;
                p.pc = 0x800D2D38;
                return;
            }
            0x800D2730 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x8A4;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 2213 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2CD0 } else { 0x800D273C };
                if b_taken { return; }
            }
            0x800D273C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x8A0;
                p.pc = if b_taken { 0x800D2780 } else { 0x800D2744 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d2744(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D2744 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 2209 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2CBC } else { 0x800D274C };
                if b_taken { return; }
            }
            0x800D274C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 2203 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D276C } else { 0x800D2754 };
            }
            0x800D2754 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 2201 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D3178 } else { 0x800D275C };
                if b_taken { return; }
            }
            0x800D275C => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D3178 } else { 0x800D2764 };
                if b_taken { return; }
            }
            0x800D2764 => {
                p.cycles += 2;
                p.pc = 0x800D2CC0;
                return;
            }
            0x800D276C => {
                p.cycles += 3;
                p.r[2] = if (p.r[16] as i32) < 2211 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D3178 } else { 0x800D2778 };
                if b_taken { return; }
            }
            0x800D2778 => {
                p.cycles += 2;
                p.pc = 0x800D2CD4;
                return;
            }
            0x800D2780 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x8FD;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 2302 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D2CBC } else { 0x800D278C };
                if b_taken { return; }
            }
            0x800D278C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x8A6;
                p.pc = if b_taken { 0x800D27AC } else { 0x800D2794 };
            }
            0x800D2794 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x8A9;
                p.pc = if b_taken { 0x800D2CD0 } else { 0x800D279C };
                if b_taken { return; }
            }
            0x800D279C => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D2CD4 } else { 0x800D27A4 };
                if b_taken { return; }
            }
            0x800D27A4 => {
                p.cycles += 2;
                p.pc = 0x800D3178;
                return;
            }
            0x800D27AC => {
                p.cycles += 3;
                p.r[2] = if (p.r[16] as i32) < 2321 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[16] as i32) < 2323 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D3178 } else { 0x800D27B8 };
                if b_taken { return; }
            }
            0x800D27B8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D2CC0 } else { 0x800D27C0 };
                if b_taken { return; }
            }
            0x800D27C0 => {
                p.cycles += 2;
                p.pc = 0x800D2CD0;
                return;
            }
            0x800D27C8 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xC82;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 3203 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D3124 } else { 0x800D27D4 };
                if b_taken { return; }
            }
            0x800D27D4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xBBE;
                p.pc = if b_taken { 0x800D2880 } else { 0x800D27DC };
                if b_taken { return; }
            }
            0x800D27DC => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 3007 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D304C } else { 0x800D27E4 };
                if b_taken { return; }
            }
            0x800D27E4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xBBB;
                p.pc = if b_taken { 0x800D2830 } else { 0x800D27EC };
                if b_taken { return; }
            }
            0x800D27EC => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 3004 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D3008 } else { 0x800D27F4 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

