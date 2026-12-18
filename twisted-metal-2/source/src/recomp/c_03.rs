// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800D2CC8 {
        if v_pc < 0x800D25D4 {
            if v_pc >= 0x800D2000 && v_pc <= 0x800D20D0 { f_800d2000(p); return; }
            if v_pc >= 0x800D20DC && v_pc <= 0x800D21A4 { f_800d20dc(p); return; }
            if v_pc >= 0x800D21AC && v_pc <= 0x800D2278 { f_800d21ac(p); return; }
            if v_pc >= 0x800D2280 && v_pc <= 0x800D234C { f_800d2280(p); return; }
            if v_pc >= 0x800D2358 && v_pc <= 0x800D241C { f_800d2358(p); return; }
            if v_pc >= 0x800D2424 && v_pc <= 0x800D24F4 { f_800d2424(p); return; }
            if v_pc >= 0x800D24FC && v_pc <= 0x800D25CC { f_800d24fc(p); return; }
        } else {
            if v_pc >= 0x800D25D4 && v_pc <= 0x800D269C { f_800d25d4(p); return; }
            if v_pc >= 0x800D26A4 && v_pc <= 0x800D276C { f_800d26a4(p); return; }
            if v_pc >= 0x800D2778 && v_pc <= 0x800D2844 { f_800d2778(p); return; }
            if v_pc >= 0x800D284C && v_pc <= 0x800D291C { f_800d284c(p); return; }
            if v_pc >= 0x800D2924 && v_pc <= 0x800D2A28 { f_800d2924(p); return; }
            if v_pc >= 0x800D2A30 && v_pc <= 0x800D2B10 { f_800d2a30(p); return; }
            if v_pc >= 0x800D2B18 && v_pc <= 0x800D2BC8 { f_800d2b18(p); return; }
            if v_pc >= 0x800D2BE8 && v_pc <= 0x800D2CC0 { f_800d2be8(p); return; }
        }
    } else {
        if v_pc < 0x800D3528 {
            if v_pc >= 0x800D2CC8 && v_pc <= 0x800D2DBC { f_800d2cc8(p); return; }
            if v_pc >= 0x800D2DC4 && v_pc <= 0x800D2E98 { f_800d2dc4(p); return; }
            if v_pc >= 0x800D2EA0 && v_pc <= 0x800D2F68 { f_800d2ea0(p); return; }
            if v_pc >= 0x800D2F70 && v_pc <= 0x800D3044 { f_800d2f70(p); return; }
            if v_pc >= 0x800D304C && v_pc <= 0x800D311C { f_800d304c(p); return; }
            if v_pc >= 0x800D3124 && v_pc <= 0x800D3234 { f_800d3124(p); return; }
            if v_pc >= 0x800D3238 && v_pc <= 0x800D3518 { f_800d3238(p); return; }
        } else {
            if v_pc >= 0x800D3528 && v_pc <= 0x800D3690 { f_800d3528(p); return; }
            if v_pc >= 0x800D369C && v_pc <= 0x800D37B4 { f_800d369c(p); return; }
            if v_pc >= 0x800D37C0 && v_pc <= 0x800D38CC { f_800d37c0(p); return; }
            if v_pc >= 0x800D38D8 && v_pc <= 0x800D3A30 { f_800d38d8(p); return; }
            if v_pc >= 0x800D3A34 && v_pc <= 0x800D3BA0 { f_800d3a34(p); return; }
            if v_pc >= 0x800D3BB8 && v_pc <= 0x800D3CF0 { f_800d3bb8(p); return; }
            if v_pc >= 0x800D3CF8 && v_pc <= 0x800D3DEC { f_800d3cf8(p); return; }
            if v_pc >= 0x800D3E1C && v_pc <= 0x800D3FE8 { f_800d3e1c(p); return; }
        }
    }
    p.on_uncompiled();
}

pub fn f_800d2000(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D2000 => {
                cyc += 3;
                p.r[2] = 0x00000052;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 83 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B00; return; }
                cur_pc = 0x800D200C;
            }
            0x800D200C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000050;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B60; return; }
                cur_pc = 0x800D2014;
            }
            0x800D2014 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2A00; return; }
                cur_pc = 0x800D201C;
            }
            0x800D201C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2024 => {
                cyc += 3;
                p.r[2] = 0x00000062;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 99 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B00; return; }
                cur_pc = 0x800D2030;
            }
            0x800D2030 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000057;
                cur_pc = if b_taken { 0x800D207C } else { 0x800D2038 };
            }
            0x800D2038 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 88 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B88; return; }
                cur_pc = 0x800D2040;
            }
            0x800D2040 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000055;
                cur_pc = if b_taken { 0x800D2060 } else { 0x800D2048 };
            }
            0x800D2048 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000056;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B74; return; }
                cur_pc = 0x800D2050;
            }
            0x800D2050 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2FE4; return; }
                cur_pc = 0x800D2058;
            }
            0x800D2058 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2060 => {
                cyc += 3;
                p.r[2] = 0x00000058;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000060;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B9C; return; }
                cur_pc = 0x800D206C;
            }
            0x800D206C => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2A14; return; }
                cur_pc = 0x800D2074;
            }
            0x800D2074 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D207C => {
                cyc += 3;
                p.r[2] = 0x00000065;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 102 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B74; return; }
                cur_pc = 0x800D2088;
            }
            0x800D2088 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000063;
                cur_pc = if b_taken { 0x800D20A8 } else { 0x800D2090 };
            }
            0x800D2090 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000064;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B60; return; }
                cur_pc = 0x800D2098;
            }
            0x800D2098 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2FE4; return; }
                cur_pc = 0x800D20A0;
            }
            0x800D20A0 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D20A8 => {
                cyc += 3;
                p.r[2] = 0x00000067;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 103 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B88; return; }
                cur_pc = 0x800D20B4;
            }
            0x800D20B4 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2FE4; return; }
                cur_pc = 0x800D20BC;
            }
            0x800D20BC => {
                cyc += 3;
                p.r[2] = 0x00000068;
                let b_taken = p.r[16] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2BA0; return; }
                cur_pc = 0x800D20C8;
            }
            0x800D20C8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D20D0 => {
                cyc += 3;
                p.r[2] = 0x000000A3;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 164 { 1 } else { 0 };
                p.cycles = cyc; p.pc = if b_taken { 0x800D2B60 } else { 0x800D20DC }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d20dc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D20DC => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000086;
                if b_taken { p.cycles = cyc; p.pc = 0x800D224C; return; }
                cur_pc = 0x800D20E4;
            }
            0x800D20E4 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 135 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2FE0; return; }
                cur_pc = 0x800D20EC;
            }
            0x800D20EC => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000077;
                cur_pc = if b_taken { 0x800D2190 } else { 0x800D20F4 };
            }
            0x800D20F4 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 120 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B88; return; }
                cur_pc = 0x800D20FC;
            }
            0x800D20FC => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000074;
                cur_pc = if b_taken { 0x800D2148 } else { 0x800D2104 };
            }
            0x800D2104 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 117 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2FE0; return; }
                cur_pc = 0x800D210C;
            }
            0x800D210C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000072;
                cur_pc = if b_taken { 0x800D212C } else { 0x800D2114 };
            }
            0x800D2114 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000073;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B00; return; }
                cur_pc = 0x800D211C;
            }
            0x800D211C => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[16];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B64; return; }
                cur_pc = 0x800D2124;
            }
            0x800D2124 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D212C => {
                cyc += 3;
                p.r[2] = 0x00000075;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000076;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B74; return; }
                cur_pc = 0x800D2138;
            }
            0x800D2138 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2FE4; return; }
                cur_pc = 0x800D2140;
            }
            0x800D2140 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2148 => {
                cyc += 3;
                p.r[2] = 0x00000082;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 131 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B00; return; }
                cur_pc = 0x800D2154;
            }
            0x800D2154 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000078;
                cur_pc = if b_taken { 0x800D2174 } else { 0x800D215C };
            }
            0x800D215C => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000080;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B9C; return; }
                cur_pc = 0x800D2164;
            }
            0x800D2164 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2A3C; return; }
                cur_pc = 0x800D216C;
            }
            0x800D216C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2174 => {
                cyc += 3;
                p.r[2] = 0x00000084;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 133 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2FE0; return; }
                cur_pc = 0x800D2180;
            }
            0x800D2180 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B78; return; }
                cur_pc = 0x800D2188;
            }
            0x800D2188 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D2B60; return;
            }
            0x800D2190 => {
                cyc += 3;
                p.r[2] = 0x00000094;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 149 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2FE0; return; }
                cur_pc = 0x800D219C;
            }
            0x800D219C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000090;
                if b_taken { p.cycles = cyc; p.pc = 0x800D21E8; return; }
                cur_pc = 0x800D21A4;
            }
            0x800D21A4 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 145 { 1 } else { 0 };
                p.cycles = cyc; p.pc = if b_taken { 0x800D2A50 } else { 0x800D21AC }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d21ac(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D21AC => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000087;
                cur_pc = if b_taken { 0x800D21CC } else { 0x800D21B4 };
            }
            0x800D21B4 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000088;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B88; return; }
                cur_pc = 0x800D21BC;
            }
            0x800D21BC => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2BA0; return; }
                cur_pc = 0x800D21C4;
            }
            0x800D21C4 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D21CC => {
                cyc += 3;
                p.r[2] = 0x00000092;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000093;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B00; return; }
                cur_pc = 0x800D21D8;
            }
            0x800D21D8 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[16];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B64; return; }
                cur_pc = 0x800D21E0;
            }
            0x800D21E0 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D21E8 => {
                cyc += 3;
                p.r[2] = 0x00000097;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 152 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B88; return; }
                cur_pc = 0x800D21F4;
            }
            0x800D21F4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000095;
                cur_pc = if b_taken { 0x800D2214 } else { 0x800D21FC };
            }
            0x800D21FC => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000096;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B74; return; }
                cur_pc = 0x800D2204;
            }
            0x800D2204 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2FE4; return; }
                cur_pc = 0x800D220C;
            }
            0x800D220C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2214 => {
                cyc += 3;
                p.r[2] = 0x000000A0;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 161 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2A64; return; }
                cur_pc = 0x800D2220;
            }
            0x800D2220 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000098;
                cur_pc = if b_taken { 0x800D2238 } else { 0x800D2228 };
            }
            0x800D2228 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2BA0; return; }
                cur_pc = 0x800D2230;
            }
            0x800D2230 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2238 => {
                cyc += 3;
                p.r[2] = 0x000000A2;
                let b_taken = p.r[16] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B00; return; }
                cur_pc = 0x800D2244;
            }
            0x800D2244 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D224C => {
                cyc += 3;
                p.r[2] = 0x000000B8;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 185 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B9C; return; }
                cur_pc = 0x800D2258;
            }
            0x800D2258 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000B0;
                if b_taken { p.cycles = cyc; p.pc = 0x800D22FC; return; }
                cur_pc = 0x800D2260;
            }
            0x800D2260 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 177 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2A84; return; }
                cur_pc = 0x800D2268;
            }
            0x800D2268 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000A6;
                if b_taken { p.cycles = cyc; p.pc = 0x800D22B4; return; }
                cur_pc = 0x800D2270;
            }
            0x800D2270 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 167 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2FE0; return; }
                cur_pc = 0x800D2278;
            }
            0x800D2278 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000A4;
                p.cycles = cyc; p.pc = if b_taken { 0x800D2298 } else { 0x800D2280 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d2280(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D2280 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x000000A5;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2FE0; return; }
                cur_pc = 0x800D2288;
            }
            0x800D2288 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[16];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B78; return; }
                cur_pc = 0x800D2290;
            }
            0x800D2290 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2298 => {
                cyc += 3;
                p.r[2] = 0x000000A7;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x000000A8;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B88; return; }
                cur_pc = 0x800D22A4;
            }
            0x800D22A4 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2BA0; return; }
                cur_pc = 0x800D22AC;
            }
            0x800D22AC => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D22B4 => {
                cyc += 3;
                p.r[2] = 0x000000B4;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 181 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2FE0; return; }
                cur_pc = 0x800D22C0;
            }
            0x800D22C0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000B2;
                cur_pc = if b_taken { 0x800D22E0 } else { 0x800D22C8 };
            }
            0x800D22C8 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x000000B3;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B30; return; }
                cur_pc = 0x800D22D0;
            }
            0x800D22D0 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[16];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B64; return; }
                cur_pc = 0x800D22D8;
            }
            0x800D22D8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D22E0 => {
                cyc += 3;
                p.r[2] = 0x000000B6;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 183 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2FE0; return; }
                cur_pc = 0x800D22EC;
            }
            0x800D22EC => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B88; return; }
                cur_pc = 0x800D22F4;
            }
            0x800D22F4 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D2B78; return;
            }
            0x800D22FC => {
                cyc += 3;
                p.r[2] = 0x000000C7;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 200 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B88; return; }
                cur_pc = 0x800D2308;
            }
            0x800D2308 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000C3;
                cur_pc = if b_taken { 0x800D234C } else { 0x800D2310 };
            }
            0x800D2310 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 196 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B60; return; }
                cur_pc = 0x800D2318;
            }
            0x800D2318 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000C0;
                cur_pc = if b_taken { 0x800D2338 } else { 0x800D2320 };
            }
            0x800D2320 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x000000C2;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2A98; return; }
                cur_pc = 0x800D2328;
            }
            0x800D2328 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B40; return; }
                cur_pc = 0x800D2330;
            }
            0x800D2330 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2338 => {
                cyc += 3;
                p.r[2] = 0x000000C5;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[16];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B78; return; }
                cur_pc = 0x800D2344;
            }
            0x800D2344 => {
                cyc += 2;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D2FE4; return;
            }
            0x800D234C => {
                cyc += 3;
                p.r[2] = 0x000000CA;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 203 { 1 } else { 0 };
                p.cycles = cyc; p.pc = if b_taken { 0x800D30C0 } else { 0x800D2358 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d2358(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D2358 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000C8;
                cur_pc = if b_taken { 0x800D2378 } else { 0x800D2360 };
            }
            0x800D2360 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x000000C9;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B9C; return; }
                cur_pc = 0x800D2368;
            }
            0x800D2368 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D30B0; return; }
                cur_pc = 0x800D2370;
            }
            0x800D2370 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2378 => {
                cyc += 3;
                p.r[2] = 0x000000D2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 211 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B00; return; }
                cur_pc = 0x800D2384;
            }
            0x800D2384 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000D0;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B60; return; }
                cur_pc = 0x800D238C;
            }
            0x800D238C => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2AAC; return; }
                cur_pc = 0x800D2394;
            }
            0x800D2394 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D239C => {
                cyc += 3;
                p.r[2] = 0x000002AC;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 685 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2F2C; return; }
                cur_pc = 0x800D23A8;
            }
            0x800D23A8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x0000019B;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2660; return; }
                cur_pc = 0x800D23B0;
            }
            0x800D23B0 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 412 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2D48; return; }
                cur_pc = 0x800D23B8;
            }
            0x800D23B8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000F0;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2520; return; }
                cur_pc = 0x800D23C0;
            }
            0x800D23C0 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 241 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2AE4; return; }
                cur_pc = 0x800D23C8;
            }
            0x800D23C8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000E2;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2478; return; }
                cur_pc = 0x800D23D0;
            }
            0x800D23D0 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 227 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B50; return; }
                cur_pc = 0x800D23D8;
            }
            0x800D23D8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000D7;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2424; return; }
                cur_pc = 0x800D23E0;
            }
            0x800D23E0 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 216 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B88; return; }
                cur_pc = 0x800D23E8;
            }
            0x800D23E8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000D5;
                cur_pc = if b_taken { 0x800D2408 } else { 0x800D23F0 };
            }
            0x800D23F0 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x000000D6;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B74; return; }
                cur_pc = 0x800D23F8;
            }
            0x800D23F8 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2FE4; return; }
                cur_pc = 0x800D2400;
            }
            0x800D2400 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2408 => {
                cyc += 3;
                p.r[2] = 0x000000D8;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x000000E0;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B9C; return; }
                cur_pc = 0x800D2414;
            }
            0x800D2414 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2AC0; return; }
                cur_pc = 0x800D241C;
            }
            0x800D241C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d2424(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D2424 => {
                cyc += 3;
                p.r[2] = 0x000000E5;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 230 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B74; return; }
                cur_pc = 0x800D2430;
            }
            0x800D2430 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000E3;
                cur_pc = if b_taken { 0x800D2450 } else { 0x800D2438 };
            }
            0x800D2438 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x000000E4;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B60; return; }
                cur_pc = 0x800D2440;
            }
            0x800D2440 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2FE4; return; }
                cur_pc = 0x800D2448;
            }
            0x800D2448 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2450 => {
                cyc += 3;
                p.r[2] = 0x000000E7;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 231 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B88; return; }
                cur_pc = 0x800D245C;
            }
            0x800D245C => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2FE4; return; }
                cur_pc = 0x800D2464;
            }
            0x800D2464 => {
                cyc += 3;
                p.r[2] = 0x000000E8;
                let b_taken = p.r[16] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2BA0; return; }
                cur_pc = 0x800D2470;
            }
            0x800D2470 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2478 => {
                cyc += 3;
                p.r[2] = 0x000000F7;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 248 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B88; return; }
                cur_pc = 0x800D2484;
            }
            0x800D2484 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000F4;
                cur_pc = if b_taken { 0x800D24D0 } else { 0x800D248C };
            }
            0x800D248C => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 245 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2FE0; return; }
                cur_pc = 0x800D2494;
            }
            0x800D2494 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000F2;
                cur_pc = if b_taken { 0x800D24B4 } else { 0x800D249C };
            }
            0x800D249C => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x000000F3;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B10; return; }
                cur_pc = 0x800D24A4;
            }
            0x800D24A4 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[16];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B64; return; }
                cur_pc = 0x800D24AC;
            }
            0x800D24AC => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D24B4 => {
                cyc += 3;
                p.r[2] = 0x000000F5;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x000000F6;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B74; return; }
                cur_pc = 0x800D24C0;
            }
            0x800D24C0 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2FE4; return; }
                cur_pc = 0x800D24C8;
            }
            0x800D24C8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D24D0 => {
                cyc += 3;
                p.r[2] = 0x00000191;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 402 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2D48; return; }
                cur_pc = 0x800D24DC;
            }
            0x800D24DC => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000F8;
                if b_taken { p.cycles = cyc; p.pc = 0x800D24FC; return; }
                cur_pc = 0x800D24E4;
            }
            0x800D24E4 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x000000F9;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B9C; return; }
                cur_pc = 0x800D24EC;
            }
            0x800D24EC => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2BB0; return; }
                cur_pc = 0x800D24F4;
            }
            0x800D24F4 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d24fc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D24FC => {
                cyc += 3;
                p.r[2] = if (p.r[16] as i32) < 403 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[16] as i32) < 405 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D3178; return; }
                cur_pc = 0x800D2508;
            }
            0x800D2508 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000196;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2D48; return; }
                cur_pc = 0x800D2510;
            }
            0x800D2510 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2D48; return; }
                cur_pc = 0x800D2518;
            }
            0x800D2518 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2520 => {
                cyc += 3;
                p.r[2] = 0x0000028C;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 653 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2E80; return; }
                cur_pc = 0x800D252C;
            }
            0x800D252C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 511 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800D25C0 } else { 0x800D2534 };
            }
            0x800D2534 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 500 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800D2578 } else { 0x800D253C };
            }
            0x800D253C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 420 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2BC8; return; }
                cur_pc = 0x800D2544;
            }
            0x800D2544 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 417 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800D2564 } else { 0x800D254C };
            }
            0x800D254C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x0000019D;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2D48; return; }
                cur_pc = 0x800D2554;
            }
            0x800D2554 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2D48; return; }
                cur_pc = 0x800D255C;
            }
            0x800D255C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2564 => {
                cyc += 3;
                p.r[2] = 0x000001AE;
                let b_taken = p.r[16] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2D48; return; }
                cur_pc = 0x800D2570;
            }
            0x800D2570 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2578 => {
                cyc += 3;
                p.r[2] = if (p.r[16] as i32) < 518 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 516 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800D259C } else { 0x800D2584 };
            }
            0x800D2584 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000202;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2C90; return; }
                cur_pc = 0x800D258C;
            }
            0x800D258C => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2C94; return; }
                cur_pc = 0x800D2594;
            }
            0x800D2594 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D259C => {
                cyc += 3;
                p.r[2] = if (p.r[16] as i32) < 519 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[16] as i32) < 521 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D3178; return; }
                cur_pc = 0x800D25A8;
            }
            0x800D25A8 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000028A;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2BC8; return; }
                cur_pc = 0x800D25B0;
            }
            0x800D25B0 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2E10; return; }
                cur_pc = 0x800D25B8;
            }
            0x800D25B8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D25C0 => {
                cyc += 3;
                p.r[2] = 0x00000295;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 662 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2E40; return; }
                cur_pc = 0x800D25CC;
            }
            0x800D25CC => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000290;
                p.cycles = cyc; p.pc = if b_taken { 0x800D2618 } else { 0x800D25D4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d25d4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D25D4 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 657 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2E60; return; }
                cur_pc = 0x800D25DC;
            }
            0x800D25DC => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x0000028D;
                cur_pc = if b_taken { 0x800D25FC } else { 0x800D25E4 };
            }
            0x800D25E4 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x0000028E;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2E70; return; }
                cur_pc = 0x800D25EC;
            }
            0x800D25EC => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2E20; return; }
                cur_pc = 0x800D25F4;
            }
            0x800D25F4 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D25FC => {
                cyc += 3;
                p.r[2] = 0x00000292;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000294;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2E90; return; }
                cur_pc = 0x800D2608;
            }
            0x800D2608 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2E30; return; }
                cur_pc = 0x800D2610;
            }
            0x800D2610 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2618 => {
                cyc += 3;
                p.r[2] = if (p.r[16] as i32) < 674 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 670 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800D2644 } else { 0x800D2624 };
            }
            0x800D2624 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000296;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2FA4; return; }
                cur_pc = 0x800D262C;
            }
            0x800D262C => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x0000029D;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2E50; return; }
                cur_pc = 0x800D2634;
            }
            0x800D2634 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2F80; return; }
                cur_pc = 0x800D263C;
            }
            0x800D263C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2644 => {
                cyc += 3;
                p.r[2] = 0x000002A9;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x000002AB;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2EEC; return; }
                cur_pc = 0x800D2650;
            }
            0x800D2650 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2F1C; return; }
                cur_pc = 0x800D2658;
            }
            0x800D2658 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2660 => {
                cyc += 3;
                p.r[2] = 0x00000914;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 2325 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2D04; return; }
                cur_pc = 0x800D266C;
            }
            0x800D266C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000514;
                if b_taken { p.cycles = cyc; p.pc = 0x800D27C8; return; }
                cur_pc = 0x800D2674;
            }
            0x800D2674 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 1301 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D3178; return; }
                cur_pc = 0x800D267C;
            }
            0x800D267C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000002B2;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2730; return; }
                cur_pc = 0x800D2684;
            }
            0x800D2684 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 691 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2F38; return; }
                cur_pc = 0x800D268C;
            }
            0x800D268C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000002AF;
                if b_taken { p.cycles = cyc; p.pc = 0x800D26D8; return; }
                cur_pc = 0x800D2694;
            }
            0x800D2694 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 688 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2F70; return; }
                cur_pc = 0x800D269C;
            }
            0x800D269C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000002AD;
                p.cycles = cyc; p.pc = if b_taken { 0x800D26BC } else { 0x800D26A4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d26a4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D26A4 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x000002AE;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2EA0; return; }
                cur_pc = 0x800D26AC;
            }
            0x800D26AC => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2EB0; return; }
                cur_pc = 0x800D26B4;
            }
            0x800D26B4 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D26BC => {
                cyc += 3;
                p.r[2] = 0x000002B0;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x000002B1;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2EB8; return; }
                cur_pc = 0x800D26C8;
            }
            0x800D26C8 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2EC8; return; }
                cur_pc = 0x800D26D0;
            }
            0x800D26D0 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D26D8 => {
                cyc += 3;
                p.r[2] = 0x000002B5;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 694 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2D18; return; }
                cur_pc = 0x800D26E4;
            }
            0x800D26E4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000002B3;
                cur_pc = if b_taken { 0x800D2704 } else { 0x800D26EC };
            }
            0x800D26EC => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x000002B4;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2F48; return; }
                cur_pc = 0x800D26F4;
            }
            0x800D26F4 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D30D0; return; }
                cur_pc = 0x800D26FC;
            }
            0x800D26FC => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2704 => {
                cyc += 3;
                p.r[2] = 0x000004EC;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 1260 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2D28; return; }
                cur_pc = 0x800D2710;
            }
            0x800D2710 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[16] as i32) < 1294 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D3178; return; }
                cur_pc = 0x800D2718;
            }
            0x800D2718 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 1290 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D3178; return; }
                cur_pc = 0x800D2720;
            }
            0x800D2720 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16];
                if b_taken { p.cycles = cyc; p.pc = 0x800D3178; return; }
                cur_pc = 0x800D2728;
            }
            0x800D2728 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D2D38; return;
            }
            0x800D2730 => {
                cyc += 3;
                p.r[2] = 0x000008A4;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 2213 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2CD0; return; }
                cur_pc = 0x800D273C;
            }
            0x800D273C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000008A0;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2780; return; }
                cur_pc = 0x800D2744;
            }
            0x800D2744 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 2209 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2CBC; return; }
                cur_pc = 0x800D274C;
            }
            0x800D274C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 2203 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800D276C } else { 0x800D2754 };
            }
            0x800D2754 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 2201 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D3178; return; }
                cur_pc = 0x800D275C;
            }
            0x800D275C => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800D3178; return; }
                cur_pc = 0x800D2764;
            }
            0x800D2764 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D2CC0; return;
            }
            0x800D276C => {
                cyc += 3;
                p.r[2] = if (p.r[16] as i32) < 2211 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = if b_taken { 0x800D3178 } else { 0x800D2778 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d2778(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D2778 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D2CD4; return;
            }
            0x800D2780 => {
                cyc += 3;
                p.r[2] = 0x000008FD;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 2302 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2CBC; return; }
                cur_pc = 0x800D278C;
            }
            0x800D278C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000008A6;
                cur_pc = if b_taken { 0x800D27AC } else { 0x800D2794 };
            }
            0x800D2794 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x000008A9;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2CD0; return; }
                cur_pc = 0x800D279C;
            }
            0x800D279C => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2CD4; return; }
                cur_pc = 0x800D27A4;
            }
            0x800D27A4 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D27AC => {
                cyc += 3;
                p.r[2] = if (p.r[16] as i32) < 2321 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[16] as i32) < 2323 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D3178; return; }
                cur_pc = 0x800D27B8;
            }
            0x800D27B8 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2CC0; return; }
                cur_pc = 0x800D27C0;
            }
            0x800D27C0 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D2CD0; return;
            }
            0x800D27C8 => {
                cyc += 3;
                p.r[2] = 0x00000C82;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 3203 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D3124; return; }
                cur_pc = 0x800D27D4;
            }
            0x800D27D4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000BBE;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2880; return; }
                cur_pc = 0x800D27DC;
            }
            0x800D27DC => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 3007 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D304C; return; }
                cur_pc = 0x800D27E4;
            }
            0x800D27E4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000BBB;
                cur_pc = if b_taken { 0x800D2830 } else { 0x800D27EC };
            }
            0x800D27EC => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 3004 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D3008; return; }
                cur_pc = 0x800D27F4;
            }
            0x800D27F4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000915;
                cur_pc = if b_taken { 0x800D2814 } else { 0x800D27FC };
            }
            0x800D27FC => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000916;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2CE4; return; }
                cur_pc = 0x800D2804;
            }
            0x800D2804 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2CC0; return; }
                cur_pc = 0x800D280C;
            }
            0x800D280C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2814 => {
                cyc += 3;
                p.r[2] = 0x00000BBC;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000BBD;
                if b_taken { p.cycles = cyc; p.pc = 0x800D3028; return; }
                cur_pc = 0x800D2820;
            }
            0x800D2820 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800D303C; return; }
                cur_pc = 0x800D2828;
            }
            0x800D2828 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2830 => {
                cyc += 3;
                p.r[2] = 0x00000C1E;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 3103 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D3178; return; }
                cur_pc = 0x800D283C;
            }
            0x800D283C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000C1C;
                if b_taken { p.cycles = cyc; p.pc = 0x800D285C; return; }
                cur_pc = 0x800D2844;
            }
            0x800D2844 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000C1D;
                p.cycles = cyc; p.pc = if b_taken { 0x800D30E0 } else { 0x800D284C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d284c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D284C => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800D30F0; return; }
                cur_pc = 0x800D2854;
            }
            0x800D2854 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D285C => {
                cyc += 3;
                p.r[2] = 0x00000C80;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 3201 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D3100; return; }
                cur_pc = 0x800D2868;
            }
            0x800D2868 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000C1F;
                if b_taken { p.cycles = cyc; p.pc = 0x800D3114; return; }
                cur_pc = 0x800D2870;
            }
            0x800D2870 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2ED0; return; }
                cur_pc = 0x800D2878;
            }
            0x800D2878 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2880 => {
                cyc += 3;
                p.r[2] = if (p.r[16] as i32) < 4005 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 4001 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800D28D0 } else { 0x800D288C };
            }
            0x800D288C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 3505 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2FC8; return; }
                cur_pc = 0x800D2894;
            }
            0x800D2894 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 3503 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800D28BC } else { 0x800D289C };
            }
            0x800D289C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000C83;
                if b_taken { p.cycles = cyc; p.pc = 0x800D315C; return; }
                cur_pc = 0x800D28A4;
            }
            0x800D28A4 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000C84;
                if b_taken { p.cycles = cyc; p.pc = 0x800D3138; return; }
                cur_pc = 0x800D28AC;
            }
            0x800D28AC => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800D314C; return; }
                cur_pc = 0x800D28B4;
            }
            0x800D28B4 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D28BC => {
                cyc += 3;
                p.r[2] = 0x00000FA0;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2FB8; return; }
                cur_pc = 0x800D28C8;
            }
            0x800D28C8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D28D0 => {
                cyc += 3;
                p.r[2] = if (p.r[16] as i32) < 4010 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 4006 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800D28EC } else { 0x800D28DC };
            }
            0x800D28DC => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2FF4; return; }
                cur_pc = 0x800D28E4;
            }
            0x800D28E4 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D2FE0; return;
            }
            0x800D28EC => {
                cyc += 3;
                p.r[2] = 0x00001389;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 5002 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D3070; return; }
                cur_pc = 0x800D28F8;
            }
            0x800D28F8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00001388;
                cur_pc = if b_taken { 0x800D2910 } else { 0x800D2900 };
            }
            0x800D2900 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800D3060; return; }
                cur_pc = 0x800D2908;
            }
            0x800D2908 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2910 => {
                cyc += 3;
                p.r[2] = 0x000013EC;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800D3084; return; }
                cur_pc = 0x800D291C;
            }
            0x800D291C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d2924(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D2924 => {
                cyc += 2;
                p.r[31] = 0x800D292C;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D1D64; return;
            }
            0x800D292C => {
                cyc += 6;
                p.r[16] = p.r[2];
                p.r[2] = 0x00000FFE;
                p.w32(p.r[16], p.r[2]);
                p.w32(p.r[16].wrapping_add(0x0000000C), 0u32);
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2944 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000001C));
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D3178; return; }
                cur_pc = 0x800D2954;
            }
            0x800D2954 => {
                cyc += 2;
                p.r[31] = 0x800D295C;
                p.cycles = cyc; p.pc = 0x801495F8; return;
            }
            0x800D295C => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x800D2968;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x801495A8; return;
            }
            0x800D2968 => {
                cyc += 4;
                p.r[2] = 0x00000001;
                p.w32(p.r[28].wrapping_add(0x0000001C), p.r[2]);
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2978 => {
                cyc += 2;
                p.r[31] = 0x800D2980;
                p.cycles = cyc; p.pc = 0x8014952C; return;
            }
            0x800D2980 => {
                cyc += 4;
                p.r[16] = p.r[2];
                p.r[4] = p.r[2];
                p.r[31] = 0x800D2990;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x801495A8; return;
            }
            0x800D2990 => {
                cyc += 2;
                p.r[31] = 0x800D2998;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x800D2998 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800D29A4;
                p.r[5] = p.r[2];
                p.cycles = cyc; p.pc = 0x80156344; return;
            }
            0x800D29A4 => {
                cyc += 3;
                p.w32(p.r[16].wrapping_add(0x0000000C), 0u32);
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D29B0 => {
                cyc += 2;
                p.r[31] = 0x800D29B8;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D1D64; return;
            }
            0x800D29B8 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[5] = 0x00000010;
                p.cycles = cyc; p.pc = 0x800D2AD0; return;
            }
            0x800D29C4 => {
                cyc += 2;
                p.r[31] = 0x800D29CC;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D1D64; return;
            }
            0x800D29CC => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[5] = 0x00000020;
                p.cycles = cyc; p.pc = 0x800D2AD0; return;
            }
            0x800D29D8 => {
                cyc += 2;
                p.r[31] = 0x800D29E0;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D1D64; return;
            }
            0x800D29E0 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[5] = 0x00000030;
                p.cycles = cyc; p.pc = 0x800D2AD0; return;
            }
            0x800D29EC => {
                cyc += 2;
                p.r[31] = 0x800D29F4;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D1D64; return;
            }
            0x800D29F4 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[5] = 0x00000040;
                p.cycles = cyc; p.pc = 0x800D2AD0; return;
            }
            0x800D2A00 => {
                cyc += 2;
                p.r[31] = 0x800D2A08;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D1D64; return;
            }
            0x800D2A08 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[5] = 0x00000050;
                p.cycles = cyc; p.pc = 0x800D2AD0; return;
            }
            0x800D2A14 => {
                cyc += 2;
                p.r[31] = 0x800D2A1C;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D1D64; return;
            }
            0x800D2A1C => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[5] = 0x00000060;
                p.cycles = cyc; p.pc = 0x800D2AD0; return;
            }
            0x800D2A28 => {
                cyc += 2;
                p.r[31] = 0x800D2A30;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D1D64; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d2a30(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D2A30 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[5] = 0x00000070;
                cur_pc = 0x800D2AD0;
            }
            0x800D2A3C => {
                cyc += 2;
                p.r[31] = 0x800D2A44;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D1D64; return;
            }
            0x800D2A44 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[5] = 0x00000080;
                cur_pc = 0x800D2AD0;
            }
            0x800D2A50 => {
                cyc += 2;
                p.r[31] = 0x800D2A58;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D1D64; return;
            }
            0x800D2A58 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[5] = 0x00000090;
                cur_pc = 0x800D2AD0;
            }
            0x800D2A64 => {
                cyc += 2;
                p.r[31] = 0x800D2A6C;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D1D64; return;
            }
            0x800D2A6C => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x800D2A78;
                p.r[5] = 0x000000A0;
                p.cycles = cyc; p.pc = 0x8011961C; return;
            }
            0x800D2A78 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[5] = 0x000000A0;
                p.cycles = cyc; p.pc = 0x800D2BB4; return;
            }
            0x800D2A84 => {
                cyc += 2;
                p.r[31] = 0x800D2A8C;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D1D64; return;
            }
            0x800D2A8C => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[5] = 0x000000B0;
                cur_pc = 0x800D2AD0;
            }
            0x800D2A98 => {
                cyc += 2;
                p.r[31] = 0x800D2AA0;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D1D64; return;
            }
            0x800D2AA0 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[5] = 0x000000C0;
                cur_pc = 0x800D2AD0;
            }
            0x800D2AAC => {
                cyc += 2;
                p.r[31] = 0x800D2AB4;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D1D64; return;
            }
            0x800D2AB4 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[5] = 0x000000D0;
                cur_pc = 0x800D2AD0;
            }
            0x800D2AC0 => {
                cyc += 2;
                p.r[31] = 0x800D2AC8;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D1D64; return;
            }
            0x800D2AC8 => {
                cyc += 2;
                p.r[4] = p.r[2];
                p.r[5] = 0x000000E0;
                cur_pc = 0x800D2AD0;
            }
            0x800D2AD0 => {
                cyc += 2;
                p.r[31] = 0x800D2AD8;
                p.cycles = cyc; p.pc = 0x8011961C; return;
            }
            0x800D2AD8 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000520), p.r[17]);
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2AE4 => {
                cyc += 2;
                p.r[31] = 0x800D2AEC;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D1D64; return;
            }
            0x800D2AEC => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x800D2AF8;
                p.r[5] = 0x000000F0;
                p.cycles = cyc; p.pc = 0x8011961C; return;
            }
            0x800D2AF8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2B00 => {
                cyc += 2;
                p.r[31] = 0x800D2B08;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8012478C; return;
            }
            0x800D2B08 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2B10 => {
                cyc += 2;
                p.r[31] = 0x800D2B18;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80114AA8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d2b18(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D2B18 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2B20 => {
                cyc += 2;
                p.r[31] = 0x800D2B28;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x801149B8; return;
            }
            0x800D2B28 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2B30 => {
                cyc += 2;
                p.r[31] = 0x800D2B38;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80114AF8; return;
            }
            0x800D2B38 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2B40 => {
                cyc += 2;
                p.r[31] = 0x800D2B48;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80114A58; return;
            }
            0x800D2B48 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2B50 => {
                cyc += 2;
                p.r[31] = 0x800D2B58;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80114A08; return;
            }
            0x800D2B58 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2B60 => {
                cyc += 1;
                p.r[4] = p.r[16];
                cur_pc = 0x800D2B64;
            }
            0x800D2B64 => {
                cyc += 2;
                p.r[31] = 0x800D2B6C;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80114EEC; return;
            }
            0x800D2B6C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2B74 => {
                cyc += 1;
                p.r[4] = p.r[16];
                cur_pc = 0x800D2B78;
            }
            0x800D2B78 => {
                cyc += 2;
                p.r[31] = 0x800D2B80;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x801152A8; return;
            }
            0x800D2B80 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2B88 => {
                cyc += 3;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x00000520));
                p.r[31] = 0x800D2B94;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80124C40; return;
            }
            0x800D2B94 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2B9C => {
                cyc += 1;
                p.r[4] = p.r[17];
                cur_pc = 0x800D2BA0;
            }
            0x800D2BA0 => {
                cyc += 2;
                p.r[31] = 0x800D2BA8;
                p.r[5] = 0x00000002;
                p.cycles = cyc; p.pc = 0x801489B4; return;
            }
            0x800D2BA8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2BB0 => {
                cyc += 1;
                p.r[5] = 0x000000F9;
                cur_pc = 0x800D2BB4;
            }
            0x800D2BB4 => {
                cyc += 2;
                p.r[31] = 0x800D2BBC;
                p.cycles = cyc; p.pc = 0x80109038; return;
            }
            0x800D2BBC => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000520), p.r[17]);
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2BC8 => {
                cyc += 8;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000528));
                p.r[4] = p.r[17];
                p.r[5] = p.r[16];
                p.r[18] = p.r[3] & 0xFFFF;
                p.w16(p.r[17].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[31] = 0x800D2BE8;
                p.cycles = cyc; p.pc = 0x80123F78; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d2be8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D2BE8 => {
                cyc += 4;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r[16];
                p.r[31] = 0x800D2BF8;
                p.r[6] = p.r[19];
                p.cycles = cyc; p.pc = 0x80124F38; return;
            }
            0x800D2BF8 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000528));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x00000528), p.r[2]);
                p.r[2] = 0x000001FC;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0x000001FD;
                cur_pc = if b_taken { 0x800D2C20 } else { 0x800D2C14 };
            }
            0x800D2C14 => {
                cyc += 2;
                p.r[31] = 0x800D2C1C;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80127398; return;
            }
            0x800D2C1C => {
                cyc += 1;
                p.r[2] = 0x000001FD;
                cur_pc = 0x800D2C20;
            }
            0x800D2C20 => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0x000001FE;
                cur_pc = if b_taken { 0x800D2C34 } else { 0x800D2C28 };
            }
            0x800D2C28 => {
                cyc += 2;
                p.r[31] = 0x800D2C30;
                p.cycles = cyc; p.pc = 0x8012774C; return;
            }
            0x800D2C30 => {
                cyc += 1;
                p.r[2] = 0x000001FE;
                cur_pc = 0x800D2C34;
            }
            0x800D2C34 => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0x000001FA;
                cur_pc = if b_taken { 0x800D2C4C } else { 0x800D2C3C };
            }
            0x800D2C3C => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800D2C48;
                p.r[5] = p.r[18];
                p.cycles = cyc; p.pc = 0x80127AE4; return;
            }
            0x800D2C48 => {
                cyc += 1;
                p.r[2] = 0x000001FA;
                cur_pc = 0x800D2C4C;
            }
            0x800D2C4C => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0x000001FB;
                cur_pc = if b_taken { 0x800D2C6C } else { 0x800D2C54 };
            }
            0x800D2C54 => {
                cyc += 2;
                p.r[31] = 0x800D2C5C;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D1D64; return;
            }
            0x800D2C5C => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x800D2C68;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80117978; return;
            }
            0x800D2C68 => {
                cyc += 1;
                p.r[2] = 0x000001FB;
                cur_pc = 0x800D2C6C;
            }
            0x800D2C6C => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D3178; return; }
                cur_pc = 0x800D2C74;
            }
            0x800D2C74 => {
                cyc += 2;
                p.r[31] = 0x800D2C7C;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D1D64; return;
            }
            0x800D2C7C => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x800D2C88;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80117978; return;
            }
            0x800D2C88 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2C90 => {
                cyc += 1;
                p.r[4] = p.r[17];
                cur_pc = 0x800D2C94;
            }
            0x800D2C94 => {
                cyc += 2;
                p.r[31] = 0x800D2C9C;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80123F78; return;
            }
            0x800D2C9C => {
                cyc += 6;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r[16];
                p.r[6] = p.r[17];
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800D2CB4;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80125888; return;
            }
            0x800D2CB4 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2CBC => {
                cyc += 1;
                p.r[4] = p.r[17];
                cur_pc = 0x800D2CC0;
            }
            0x800D2CC0 => {
                cyc += 2;
                p.r[31] = 0x800D2CC8;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x800D6F00; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d2cc8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D2CC8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2CD0 => {
                cyc += 1;
                p.r[4] = p.r[17];
                cur_pc = 0x800D2CD4;
            }
            0x800D2CD4 => {
                cyc += 2;
                p.r[31] = 0x800D2CDC;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80109038; return;
            }
            0x800D2CDC => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2CE4 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800D2CF0;
                p.r[5] = 0x00000915;
                p.cycles = cyc; p.pc = 0x80109038; return;
            }
            0x800D2CF0 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800D2CFC;
                p.r[5] = 0x00000915;
                p.cycles = cyc; p.pc = 0x80123F78; return;
            }
            0x800D2CFC => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2D04 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800D2D10;
                p.r[5] = 0x00000914;
                p.cycles = cyc; p.pc = 0x80123F78; return;
            }
            0x800D2D10 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2D18 => {
                cyc += 2;
                p.r[31] = 0x800D2D20;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80115C08; return;
            }
            0x800D2D20 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2D28 => {
                cyc += 2;
                p.r[31] = 0x800D2D30;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800FAA0C; return;
            }
            0x800D2D30 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2D38 => {
                cyc += 2;
                p.r[31] = 0x800D2D40;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x800FD00C; return;
            }
            0x800D2D40 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2D48 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[17]) as u32;
                p.r[3] = 0x00000001;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800D2D9C } else { 0x800D2D5C };
            }
            0x800D2D5C => {
                cyc += 2;
                p.r[31] = 0x800D2D64;
                p.cycles = cyc; p.pc = 0x8011EDAC; return;
            }
            0x800D2D64 => {
                cyc += 3;
                p.r[3] = 0x00000004;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0x000001A2;
                cur_pc = if b_taken { 0x800D2D84 } else { 0x800D2D70 };
            }
            0x800D2D70 => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[2];
                cur_pc = if b_taken { 0x800D2D84 } else { 0x800D2D78 };
            }
            0x800D2D78 => {
                cyc += 3;
                p.w8(p.r[17].wrapping_add(0x00000014), 0u32 as u8);
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2D84 => {
                cyc += 6;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x00000524));
                p.r[4] = p.r[19];
                p.r[5] = p.r[16];
                p.w16(p.r[17].wrapping_add(0x00000016), p.r[6] as u16);
                p.cycles = cyc; p.pc = 0x800D2DE8; return;
            }
            0x800D2D9C => {
                cyc += 6;
                p.r[2] = p.r8(p.r[17]) as u32;
                                p.r[18] = p.r[2] & 0xFF;
                p.r[2] = 0x00000004;
                let b_taken = p.r[18] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D3178; return; }
                cur_pc = 0x800D2DB4;
            }
            0x800D2DB4 => {
                cyc += 2;
                p.r[31] = 0x800D2DBC;
                p.cycles = cyc; p.pc = 0x8011EDAC; return;
            }
            0x800D2DBC => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[18];
                p.r[2] = 0x000001A2;
                p.cycles = cyc; p.pc = if b_taken { 0x800D2DD8 } else { 0x800D2DC4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d2dc4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D2DC4 => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[2];
                cur_pc = if b_taken { 0x800D2DD8 } else { 0x800D2DCC };
            }
            0x800D2DCC => {
                cyc += 3;
                p.w8(p.r[17].wrapping_add(0x00000012), 0u32 as u8);
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2DD8 => {
                cyc += 4;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x00000524));
                p.r[4] = p.r[19];
                p.r[5] = p.r[16];
                p.w16(p.r[17].wrapping_add(0x00000010), p.r[6] as u16);
                cur_pc = 0x800D2DE8;
            }
            0x800D2DE8 => {
                cyc += 2;
                p.r[31] = 0x800D2DF0;
                p.cycles = cyc; p.pc = 0x8010AE58; return;
            }
            0x800D2DF0 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000524));
                p.r[4] = p.r[17];
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x00000524), p.r[2]);
                p.r[31] = 0x800D2E08;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x801248C8; return;
            }
            0x800D2E08 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2E10 => {
                cyc += 2;
                p.r[31] = 0x800D2E18;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80112870; return;
            }
            0x800D2E18 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2E20 => {
                cyc += 2;
                p.r[31] = 0x800D2E28;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x801128CC; return;
            }
            0x800D2E28 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2E30 => {
                cyc += 2;
                p.r[31] = 0x800D2E38;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80112950; return;
            }
            0x800D2E38 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2E40 => {
                cyc += 2;
                p.r[31] = 0x800D2E48;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80112978; return;
            }
            0x800D2E48 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2E50 => {
                cyc += 2;
                p.r[31] = 0x800D2E58;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x801129A0; return;
            }
            0x800D2E58 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2E60 => {
                cyc += 2;
                p.r[31] = 0x800D2E68;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x801129C8; return;
            }
            0x800D2E68 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2E70 => {
                cyc += 2;
                p.r[31] = 0x800D2E78;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x801129F0; return;
            }
            0x800D2E78 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2E80 => {
                cyc += 2;
                p.r[31] = 0x800D2E88;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80112A4C; return;
            }
            0x800D2E88 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2E90 => {
                cyc += 2;
                p.r[31] = 0x800D2E98;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80112AB0; return;
            }
            0x800D2E98 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d2ea0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D2EA0 => {
                cyc += 2;
                p.r[31] = 0x800D2EA8;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80119420; return;
            }
            0x800D2EA8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2EB0 => {
                cyc += 2;
                p.r[5] = 0x000002AE;
                cur_pc = 0x800D2F50;
            }
            0x800D2EB8 => {
                cyc += 2;
                p.r[31] = 0x800D2EC0;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80119080; return;
            }
            0x800D2EC0 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2EC8 => {
                cyc += 2;
                p.r[5] = 0x000002B1;
                cur_pc = 0x800D2F50;
            }
            0x800D2ED0 => {
                cyc += 2;
                p.r[31] = 0x800D2ED8;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D1D64; return;
            }
            0x800D2ED8 => {
                cyc += 2;
                p.r[31] = 0x800D2EE0;
                p.r[4] = p.r[2];
                p.cycles = cyc; p.pc = 0x80119090; return;
            }
            0x800D2EE0 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[5] = 0x00000C1F;
                cur_pc = 0x800D2F50;
            }
            0x800D2EEC => {
                cyc += 1;
                p.r[16] = 0x00000000;
                cur_pc = 0x800D2EF0;
            }
            0x800D2EF0 => {
                cyc += 2;
                p.r[31] = 0x800D2EF8;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D1D64; return;
            }
            0x800D2EF8 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x800D2F04;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80119598; return;
            }
            0x800D2F04 => {
                cyc += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D3178; return; }
                cur_pc = 0x800D2F14;
            }
            0x800D2F14 => {
                cyc += 2;
                cur_pc = 0x800D2EF0;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800D2F1C => {
                cyc += 2;
                p.r[31] = 0x800D2F24;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011912C; return;
            }
            0x800D2F24 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2F2C => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[5] = 0x000002AC;
                cur_pc = 0x800D2F50;
            }
            0x800D2F38 => {
                cyc += 2;
                p.r[31] = 0x800D2F40;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x801192C4; return;
            }
            0x800D2F40 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2F48 => {
                cyc += 2;
                p.r[4] = p.r[17];
                p.r[5] = 0x000002B3;
                cur_pc = 0x800D2F50;
            }
            0x800D2F50 => {
                cyc += 2;
                p.r[31] = 0x800D2F58;
                p.cycles = cyc; p.pc = 0x80123F78; return;
            }
            0x800D2F58 => {
                cyc += 2;
                p.r[31] = 0x800D2F60;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80151338; return;
            }
            0x800D2F60 => {
                cyc += 2;
                p.r[31] = 0x800D2F68;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x801512F8; return;
            }
            0x800D2F68 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d2f70(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D2F70 => {
                cyc += 2;
                p.r[31] = 0x800D2F78;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80112928; return;
            }
            0x800D2F78 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2F80 => {
                cyc += 2;
                p.r[31] = 0x800D2F88;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D1D64; return;
            }
            0x800D2F88 => {
                cyc += 2;
                p.r[31] = 0x800D2F90;
                p.r[4] = p.r[2];
                p.cycles = cyc; p.pc = 0x80119584; return;
            }
            0x800D2F90 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800D2F9C;
                p.r[5] = 0x0000029D;
                p.cycles = cyc; p.pc = 0x80123F78; return;
            }
            0x800D2F9C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2FA4 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800D2FB0;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80112B9C; return;
            }
            0x800D2FB0 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2FB8 => {
                cyc += 2;
                p.r[31] = 0x800D2FC0;
                p.r[5] = 0x00000FA0;
                p.cycles = cyc; p.pc = 0x80123F78; return;
            }
            0x800D2FC0 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2FC8 => {
                cyc += 4;
                p.r[4] = p.r[17];
                p.r[5] = p.r[19];
                p.r[31] = 0x800D2FD8;
                p.r[6] = p.r[16].wrapping_add(0xFFFFF060);
                p.cycles = cyc; p.pc = 0x800D4448; return;
            }
            0x800D2FD8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2FE0 => {
                cyc += 1;
                p.r[4] = p.r[17];
                cur_pc = 0x800D2FE4;
            }
            0x800D2FE4 => {
                cyc += 2;
                p.r[31] = 0x800D2FEC;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80123F78; return;
            }
            0x800D2FEC => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D2FF4 => {
                cyc += 3;
                p.r[5] = p.r[19];
                p.r[31] = 0x800D3000;
                p.r[6] = p.r[16].wrapping_add(0xFFFFF05B);
                p.cycles = cyc; p.pc = 0x800D54C0; return;
            }
            0x800D3000 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D3008 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800D3014;
                p.r[5] = 0x00000BBB;
                p.cycles = cyc; p.pc = 0x80123F78; return;
            }
            0x800D3014 => {
                cyc += 3;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[31] = 0x800D3020;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x800D65FC; return;
            }
            0x800D3020 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D3028 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800D3034;
                p.r[5] = 0x00000BBC;
                p.cycles = cyc; p.pc = 0x80123F78; return;
            }
            0x800D3034 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D303C => {
                cyc += 2;
                p.r[31] = 0x800D3044;
                p.r[5] = 0x00000BBD;
                p.cycles = cyc; p.pc = 0x80123F78; return;
            }
            0x800D3044 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d304c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D304C => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800D3058;
                p.r[5] = p.r[19];
                p.cycles = cyc; p.pc = 0x800D5F54; return;
            }
            0x800D3058 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D3060 => {
                cyc += 2;
                p.r[31] = 0x800D3068;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801489B4; return;
            }
            0x800D3068 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D3070 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800D307C;
                p.r[5] = 0x00000003;
                p.cycles = cyc; p.pc = 0x801489B4; return;
            }
            0x800D307C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D3084 => {
                cyc += 2;
                p.r[31] = 0x800D308C;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x801489B4; return;
            }
            0x800D308C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17]) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D3178; return; }
                cur_pc = 0x800D309C;
            }
            0x800D309C => {
                cyc += 3;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000014)) as u32;
                p.r[31] = 0x800D30A8;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x800D6638; return;
            }
            0x800D30A8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D30B0 => {
                cyc += 2;
                p.r[31] = 0x800D30B8;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80115188; return;
            }
            0x800D30B8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D30C0 => {
                cyc += 2;
                p.r[31] = 0x800D30C8;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x801151D0; return;
            }
            0x800D30C8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D30D0 => {
                cyc += 2;
                p.r[31] = 0x800D30D8;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80124BF4; return;
            }
            0x800D30D8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D30E0 => {
                cyc += 2;
                p.r[31] = 0x800D30E8;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80116280; return;
            }
            0x800D30E8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D30F0 => {
                cyc += 2;
                p.r[31] = 0x800D30F8;
                p.r[5] = 0x00000C1D;
                p.cycles = cyc; p.pc = 0x80123F78; return;
            }
            0x800D30F8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D3100 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800D310C;
                p.r[5] = 0x00000C80;
                p.cycles = cyc; p.pc = 0x80123F78; return;
            }
            0x800D310C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D3114 => {
                cyc += 2;
                p.r[31] = 0x800D311C;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D6DE8; return;
            }
            0x800D311C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d3124(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D3124 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800D3130;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800D6E30; return;
            }
            0x800D3130 => {
                cyc += 2;
                cur_pc = 0x800D3178;
            }
            0x800D3138 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800D3144;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800D6E30; return;
            }
            0x800D3144 => {
                cyc += 2;
                cur_pc = 0x800D3178;
            }
            0x800D314C => {
                cyc += 2;
                p.r[31] = 0x800D3154;
                p.r[5] = 0x00000002;
                p.cycles = cyc; p.pc = 0x800D6E30; return;
            }
            0x800D3154 => {
                cyc += 2;
                cur_pc = 0x800D3178;
            }
            0x800D315C => {
                cyc += 2;
                p.r[31] = 0x800D3164;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D1D64; return;
            }
            0x800D3164 => {
                cyc += 5;
                p.r[4] = p.r[2];
                p.r[5] = p.r[16].wrapping_add(0xFFFFF251);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800D3178;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80128130; return;
            }
            0x800D3178 => {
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
            0x800D3198 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x0000001C), 0u32);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D31A4 => {
                cyc += 4;
                p.r[8] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                p.r[9] = p.r8(p.r[29].wrapping_add(0x00000014)) as u32;
                let b_taken = (p.r[5] as i32) <= 0;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x800D3234 } else { 0x800D31B4 };
            }
            0x800D31B4 => {
                cyc += 2;
                let b_taken = (p.r[6] as i32) <= 0;
                p.r[2] = p.r[7] & 0xFF;
                cur_pc = if b_taken { 0x800D3234 } else { 0x800D31BC };
            }
            0x800D31BC => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800D31D4 } else { 0x800D31C4 };
            }
            0x800D31C4 => {
                cyc += 2;
                let b_taken = p.r[8] != 0u32;
                cur_pc = if b_taken { 0x800D31D4 } else { 0x800D31CC };
            }
            0x800D31CC => {
                cyc += 2;
                let b_taken = p.r[9] == 0u32;
                cur_pc = if b_taken { 0x800D3234 } else { 0x800D31D4 };
            }
            0x800D31D4 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < 100 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[4] as i32) < 55 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800D31E8 } else { 0x800D31E0 };
            }
            0x800D31E0 => {
                cyc += 2;
                p.r[2] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D323C; return;
            }
            0x800D31E8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4].wrapping_add(0xFFFFFFC9);
                cur_pc = if b_taken { 0x800D31F8 } else { 0x800D31F0 };
            }
            0x800D31F0 => {
                cyc += 2;
                p.r[3] = p.r[4].wrapping_add(0x00000032);
                p.cycles = cyc; p.pc = 0x800D3238; return;
            }
            0x800D31F8 => {
                cyc += 3;
                p.r[2] = if p.r[2] < 0x00000021 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 1;
                cur_pc = if b_taken { 0x800D321C } else { 0x800D3204 };
            }
            0x800D3204 => {
                cyc += 6;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[3] = p.r[2].wrapping_add(0xFFFFFFE2);
                p.cycles = cyc; p.pc = 0x800D3238; return;
            }
            0x800D321C => {
                cyc += 4;
                p.r[2] = p.r[4].wrapping_add(0xFFFFFFA8);
                p.r[2] = if p.r[2] < 0x0000000C { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 1;
                if b_taken { p.cycles = cyc; p.pc = 0x800D3238; return; }
                cur_pc = 0x800D322C;
            }
            0x800D322C => {
                cyc += 2;
                p.r[3] = p.r[2].wrapping_add(0xFFFFFF97);
                p.cycles = cyc; p.pc = 0x800D3238; return;
            }
            0x800D3234 => {
                cyc += 1;
                p.r[3] = p.r[4];
                p.cycles = cyc; p.pc = 0x800D3238; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d3238(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D3238 => {
                cyc += 1;
                p.r[2] = p.r[3];
                cur_pc = 0x800D323C;
            }
            0x800D323C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D3244 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[3] = p.r[4];
                p.r[8] = p.r[5];
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x602F2];
                p.r[9] = p.r[6];
                p.r[5] = p.r[3];
                p.r[6] = p.r[8];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[7]);
                p.r[7] = p.r[9];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x800D327C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.cycles = cyc; p.pc = 0x8012854C; return;
            }
            0x800D327C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D328C => {
                cyc += 8;
                p.r[2] = p.r[4];
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x602F2];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[6] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x800D32AC;
                p.r[5] = p.r[2];
                p.cycles = cyc; p.pc = 0x80128740; return;
            }
            0x800D32AC => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D32BC => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[3] = p.r[4];
                p.r[8] = p.r[5];
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x602F2];
                p.r[9] = p.r[6];
                p.r[5] = p.r[3];
                p.r[6] = p.r[8];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[7]);
                p.r[7] = p.r[9];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x800D32F4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.cycles = cyc; p.pc = 0x80128494; return;
            }
            0x800D32F4 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D3304 => {
                cyc += 8;
                p.r[2] = p.r[4];
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x602F2];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[6] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x800D3324;
                p.r[5] = p.r[2];
                p.cycles = cyc; p.pc = 0x80128848; return;
            }
            0x800D3324 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D3334 => {
                cyc += 21;
                p.r[9] = p.r[5];
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x602F2];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x000000C8));
                p.r[8] = p.r[4];
                p.r[4] = p.r16(p.r[3].wrapping_add(0x00000008)) as u32;
                p.r[10] = p.r[6];
                p.r[2] = 0xFFFFFFFF;
                p.r[6] = p.r[9];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[7]);
                p.r[7] = p.r[10];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[4] = p.r[5].wrapping_add(p.r[4]);
                let j_tgt = p.r[2];
                p.r[31] = 0x800D3388;
                p.r[5] = p.r[8];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D3388 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D3398 => {
                cyc += 21;
                p.r[9] = p.r[5];
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x602F2];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x000000C8));
                p.r[8] = p.r[4];
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[4] = p.r16(p.r[3].wrapping_add(0x00000008)) as u32;
                p.r[10] = p.r[6];
                p.r[6] = p.r[9];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[7]);
                p.r[7] = p.r[10];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[4] = p.r[5].wrapping_add(p.r[4]);
                let j_tgt = p.r[2];
                p.r[31] = 0x800D33EC;
                p.r[5] = p.r[8];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D33EC => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D33FC => {
                cyc += 22;
                p.r[10] = p.r[6];
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x602F2];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[9] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[5] = p.r32(p.r[6].wrapping_add(0x000000C8));
                p.r[8] = p.r[4];
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[4] = p.r16(p.r[5].wrapping_add(0x00000008)) as u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[7]);
                p.r[7] = p.r[10];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[3]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x0000000C));
                p.r[5] = p.r[8];
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[4] = p.r[6].wrapping_add(p.r[4]);
                let j_tgt = p.r[2];
                p.r[31] = 0x800D3454;
                p.r[6] = p.r[9];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D3454 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D3464 => {
                cyc += 7;
                p.r[5] = p.r[4];
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x602F2];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x800D3480;
                p.r[6] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x801289B0; return;
            }
            0x800D3480 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D3490 => {
                cyc += 8;
                p.r[2] = p.r[4];
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x602F2];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[6] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x800D34B0;
                p.r[5] = p.r[2];
                p.cycles = cyc; p.pc = 0x801289B0; return;
            }
            0x800D34B0 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D34C0 => {
                cyc += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x602F2];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x800D34D8;
                p.cycles = cyc; p.pc = 0x80160428; return;
            }
            0x800D34D8 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D34E8 => {
                cyc += 12;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x602F2];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x800D3518;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D3518 => {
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

pub fn f_800d3528(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D3528 => {
                cyc += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x602F2];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x800D3540;
                p.cycles = cyc; p.pc = 0x801605B4; return;
            }
            0x800D3540 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D3550 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x800D3560;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8015DBE8; return;
            }
            0x800D3560 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D3570 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x800D3580;
                p.cycles = cyc; p.pc = 0x8015DBE8; return;
            }
            0x800D3580 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D3590 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x603A1];
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D35A0 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x6039D];
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D35B0 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x6038B];
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D35C0 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x60383];
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D35D0 => {
                cyc += 6;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x60389];
                                p.r[2] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[4];
                cur_pc = if b_taken { 0x800D35EC } else { 0x800D35E8 };
            }
            0x800D35E8 => {
                cyc += 1;
                p.r[5] = p.r[3];
                cur_pc = 0x800D35EC;
            }
            0x800D35EC => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x6038A];
                p.r[1] = 0x80180000;
                p.w32_ram(0x60386, p.r[5]);
                p.r[3] = p.r[2];
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800D3610 } else { 0x800D360C };
            }
            0x800D360C => {
                cyc += 1;
                p.r[3] = p.r[4];
                cur_pc = 0x800D3610;
            }
            0x800D3610 => {
                cyc += 4;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60386, p.r[3]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D3620 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000024), p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D362C => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000024));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D3638 => {
                cyc += 4;
                p.r[4] = p.r[4].wrapping_add(0xFFFFFFEE);
                p.r[2] = if p.r[4] < 0x00000030 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x800D3738; return; }
                cur_pc = 0x800D3648;
            }
            0x800D3648 => {
                cyc += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFE960));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D3660 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000039)) as u32;
                p.cycles = cyc; p.pc = 0x800D373C; return;
            }
            0x800D366C => {
                cyc += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x0000003A)) as u32;
                p.cycles = cyc; p.pc = 0x800D373C; return;
            }
            0x800D3678 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x0000003B)) as u32;
                p.cycles = cyc; p.pc = 0x800D373C; return;
            }
            0x800D3684 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x0000003C)) as u32;
                p.cycles = cyc; p.pc = 0x800D373C; return;
            }
            0x800D3690 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x0000003D)) as u32;
                p.cycles = cyc; p.pc = 0x800D373C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d369c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D369C => {
                cyc += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x0000003E)) as u32;
                cur_pc = 0x800D373C;
            }
            0x800D36A8 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x0000003F)) as u32;
                cur_pc = 0x800D373C;
            }
            0x800D36B4 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000040)) as u32;
                cur_pc = 0x800D373C;
            }
            0x800D36C0 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000041)) as u32;
                cur_pc = 0x800D373C;
            }
            0x800D36CC => {
                cyc += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000042)) as u32;
                cur_pc = 0x800D373C;
            }
            0x800D36D8 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000043)) as u32;
                cur_pc = 0x800D373C;
            }
            0x800D36E4 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000044)) as u32;
                cur_pc = 0x800D373C;
            }
            0x800D36F0 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000045)) as u32;
                cur_pc = 0x800D373C;
            }
            0x800D36FC => {
                cyc += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000046)) as u32;
                cur_pc = 0x800D373C;
            }
            0x800D3708 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000047)) as u32;
                cur_pc = 0x800D373C;
            }
            0x800D3714 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000048)) as u32;
                cur_pc = 0x800D373C;
            }
            0x800D3720 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000049)) as u32;
                cur_pc = 0x800D373C;
            }
            0x800D372C => {
                cyc += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x0000004A)) as u32;
                cur_pc = 0x800D373C;
            }
            0x800D3738 => {
                cyc += 1;
                p.r[2] = 0x00000000;
                cur_pc = 0x800D373C;
            }
            0x800D373C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D3744 => {
                cyc += 4;
                p.r[4] = p.r[4].wrapping_add(0xFFFFFFEE);
                p.r[2] = if p.r[4] < 0x00000030 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x800D383C; return; }
                cur_pc = 0x800D3754;
            }
            0x800D3754 => {
                cyc += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFEA20));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D376C => {
                cyc += 3;
                p.w8(p.r[28].wrapping_add(0x00000039), p.r[5] as u8);
                p.cycles = cyc; p.pc = 0x800D383C; return;
            }
            0x800D3778 => {
                cyc += 3;
                p.w8(p.r[28].wrapping_add(0x0000003A), p.r[5] as u8);
                p.cycles = cyc; p.pc = 0x800D383C; return;
            }
            0x800D3784 => {
                cyc += 3;
                p.w8(p.r[28].wrapping_add(0x0000003B), p.r[5] as u8);
                p.cycles = cyc; p.pc = 0x800D383C; return;
            }
            0x800D3790 => {
                cyc += 3;
                p.w8(p.r[28].wrapping_add(0x0000003C), p.r[5] as u8);
                p.cycles = cyc; p.pc = 0x800D383C; return;
            }
            0x800D379C => {
                cyc += 3;
                p.w8(p.r[28].wrapping_add(0x0000003D), p.r[5] as u8);
                p.cycles = cyc; p.pc = 0x800D383C; return;
            }
            0x800D37A8 => {
                cyc += 3;
                p.w8(p.r[28].wrapping_add(0x0000003E), p.r[5] as u8);
                p.cycles = cyc; p.pc = 0x800D383C; return;
            }
            0x800D37B4 => {
                cyc += 3;
                p.w8(p.r[28].wrapping_add(0x0000003F), p.r[5] as u8);
                p.cycles = cyc; p.pc = 0x800D383C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d37c0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D37C0 => {
                cyc += 3;
                p.w8(p.r[28].wrapping_add(0x00000040), p.r[5] as u8);
                cur_pc = 0x800D383C;
            }
            0x800D37CC => {
                cyc += 3;
                p.w8(p.r[28].wrapping_add(0x00000041), p.r[5] as u8);
                cur_pc = 0x800D383C;
            }
            0x800D37D8 => {
                cyc += 3;
                p.w8(p.r[28].wrapping_add(0x00000042), p.r[5] as u8);
                cur_pc = 0x800D383C;
            }
            0x800D37E4 => {
                cyc += 3;
                p.w8(p.r[28].wrapping_add(0x00000043), p.r[5] as u8);
                cur_pc = 0x800D383C;
            }
            0x800D37F0 => {
                cyc += 3;
                p.w8(p.r[28].wrapping_add(0x00000044), p.r[5] as u8);
                cur_pc = 0x800D383C;
            }
            0x800D37FC => {
                cyc += 3;
                p.w8(p.r[28].wrapping_add(0x00000045), p.r[5] as u8);
                cur_pc = 0x800D383C;
            }
            0x800D3808 => {
                cyc += 3;
                p.w8(p.r[28].wrapping_add(0x00000046), p.r[5] as u8);
                cur_pc = 0x800D383C;
            }
            0x800D3814 => {
                cyc += 3;
                p.w8(p.r[28].wrapping_add(0x00000047), p.r[5] as u8);
                cur_pc = 0x800D383C;
            }
            0x800D3820 => {
                cyc += 3;
                p.w8(p.r[28].wrapping_add(0x00000048), p.r[5] as u8);
                cur_pc = 0x800D383C;
            }
            0x800D382C => {
                cyc += 3;
                p.w8(p.r[28].wrapping_add(0x00000049), p.r[5] as u8);
                cur_pc = 0x800D383C;
            }
            0x800D3838 => {
                cyc += 1;
                p.w8(p.r[28].wrapping_add(0x0000004A), p.r[5] as u8);
                cur_pc = 0x800D383C;
            }
            0x800D383C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D3844 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000031)) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D3850 => {
                cyc += 4;
                p.r[2] = 0x00000001;
                p.w8(p.r[28].wrapping_add(0x00000031), p.r[2] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D3860 => {
                cyc += 3;
                p.w8(p.r[28].wrapping_add(0x00000031), 0u32 as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D386C => {
                cyc += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000032)) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D3878 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000033)) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D3884 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000034)) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D3890 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000035)) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D389C => {
                cyc += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000036)) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D38A8 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000037)) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D38B4 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000038)) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D38C0 => {
                cyc += 3;
                p.w8(p.r[28].wrapping_add(0x00000032), p.r[4] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D38CC => {
                cyc += 3;
                p.w8(p.r[28].wrapping_add(0x00000033), p.r[4] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d38d8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D38D8 => {
                cyc += 3;
                p.w8(p.r[28].wrapping_add(0x00000034), p.r[4] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D38E4 => {
                cyc += 3;
                p.w8(p.r[28].wrapping_add(0x00000035), p.r[4] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D38F0 => {
                cyc += 3;
                p.w8(p.r[28].wrapping_add(0x00000036), p.r[4] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D38FC => {
                cyc += 3;
                p.w8(p.r[28].wrapping_add(0x00000037), p.r[4] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D3908 => {
                cyc += 3;
                p.w8(p.r[28].wrapping_add(0x00000038), p.r[4] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D3914 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000050), p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D3920 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000050));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D392C => {
                cyc += 3;
                p.w8(p.r[28].wrapping_add(0x00000030), p.r[4] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D3938 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000030)) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D3944 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000004C));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[3] = 0x0000000A;
                let b_taken = p.r[2] == p.r[3];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                cur_pc = if b_taken { 0x800D3964 } else { 0x800D3958 };
            }
            0x800D3958 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x0000004C), p.r[3]);
                cur_pc = 0x800D396C;
            }
            0x800D3964 => {
                cyc += 2;
                p.r[2] = 0x0000000B;
                p.w32(p.r[28].wrapping_add(0x0000004C), p.r[2]);
                cur_pc = 0x800D396C;
            }
            0x800D396C => {
                cyc += 12;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x602F3];
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x0000004C));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x800D399C;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D399C => {
                cyc += 2;
                p.r[31] = 0x800D39A4;
                p.cycles = cyc; p.pc = 0x800D362C; return;
            }
            0x800D39A4 => {
                cyc += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60389];
                p.r[3] = p.r[2];
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[6] = p.r[3];
                cur_pc = if b_taken { 0x800D39C0 } else { 0x800D39BC };
            }
            0x800D39BC => {
                cyc += 1;
                p.r[3] = p.r[4];
                cur_pc = 0x800D39C0;
            }
            0x800D39C0 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x6038A];
                p.r[1] = 0x80180000;
                p.w32_ram(0x60383, p.r[3]);
                p.r[5] = p.r[2];
                p.r[2] = if (p.r[6] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800D39E4 } else { 0x800D39E0 };
            }
            0x800D39E0 => {
                cyc += 1;
                p.r[5] = p.r[6];
                cur_pc = 0x800D39E4;
            }
            0x800D39E4 => {
                cyc += 7;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60383, p.r[5]);
                p.r[4] = 0x00000000;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[31] = 0x800D3A00;
                p.r[6] = p.r[5];
                p.cycles = cyc; p.pc = 0x80145F8C; return;
            }
            0x800D3A00 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D3A10 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x800D3A20;
                p.cycles = cyc; p.pc = 0x8015EE20; return;
            }
            0x800D3A20 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x800D3A34; return; }
                cur_pc = 0x800D3A28;
            }
            0x800D3A28 => {
                cyc += 2;
                p.r[31] = 0x800D3A30;
                p.cycles = cyc; p.pc = 0x8015EE14; return;
            }
            0x800D3A30 => {
                cyc += 1;
                p.r[2] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800D3A34; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d3a34(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D3A34 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D3A44 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[17] = 0x00000320;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                cur_pc = 0x800D3A5C;
            }
            0x800D3A5C => {
                cyc += 2;
                let b_taken = (p.r[16] as i32) <= 0;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                cur_pc = if b_taken { 0x800D3AEC } else { 0x800D3A64 };
            }
            0x800D3A64 => {
                cyc += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60389];
                                p.r[2] = if (p.r[4] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[16];
                cur_pc = if b_taken { 0x800D3A80 } else { 0x800D3A7C };
            }
            0x800D3A7C => {
                cyc += 1;
                p.r[3] = p.r[4];
                cur_pc = 0x800D3A80;
            }
            0x800D3A80 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x6038A];
                p.r[1] = 0x80180000;
                p.w32_ram(0x60383, p.r[3]);
                p.r[5] = p.r[2];
                p.r[2] = if (p.r[16] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800D3AA4 } else { 0x800D3AA0 };
            }
            0x800D3AA0 => {
                cyc += 1;
                p.r[5] = p.r[16];
                cur_pc = 0x800D3AA4;
            }
            0x800D3AA4 => {
                cyc += 7;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60383, p.r[5]);
                p.r[4] = 0x00000000;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[31] = 0x800D3AC0;
                p.r[6] = p.r[5];
                p.cycles = cyc; p.pc = 0x80145F8C; return;
            }
            0x800D3AC0 => {
                cyc += 2;
                let b_taken = (p.r[17] as i32) <= 0;
                cur_pc = if b_taken { 0x800D3AE4 } else { 0x800D3AC8 };
            }
            0x800D3AC8 => {
                cyc += 4;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CE948;
                p.r[31] = 0x800D3AD8;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x801388B8; return;
            }
            0x800D3AD8 => {
                cyc += 3;
                p.r[17] = p.r[17].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[17] as i32) > 0;
                cur_pc = if b_taken { 0x800D3AC8 } else { 0x800D3AE4 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800D3AE4 => {
                cyc += 2;
                p.r[17] = 0x00000320;
                cur_pc = 0x800D3A5C;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800D3AEC => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D3B04 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000054), p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D3B10 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000058), p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D3B1C => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000054));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D3B28 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000058));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D3B34 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x800D3B50;
                p.r[17] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D3B50 => {
                cyc += 3;
                p.r[3] = p.r[2];
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800D3B60 } else { 0x800D3B5C };
            }
            0x800D3B5C => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x00001FFF);
                cur_pc = 0x800D3B60;
            }
            0x800D3B60 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000028));
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3] << 1;
                p.r[3] = p.r[3].wrapping_add(0x0000000C);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[17];
                cur_pc = if b_taken { 0x800D3BA0 } else { 0x800D3B80 };
            }
            0x800D3B80 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000002C));
                                let b_taken = p.r[3] == p.r[2];
                p.r[2] = p.r[17];
                cur_pc = if b_taken { 0x800D3BA0 } else { 0x800D3B90 };
            }
            0x800D3B90 => {
                cyc += 4;
                p.r[17] = 0x00000001;
                p.w32(p.r[28].wrapping_add(0x00000028), p.r[16]);
                p.w32(p.r[28].wrapping_add(0x0000002C), p.r[3]);
                p.r[2] = 0x00000001;
                cur_pc = 0x800D3BA0;
            }
            0x800D3BA0 => {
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

pub fn f_800d3bb8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D3BB8 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000034)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800D3BE8 } else { 0x800D3BD8 };
            }
            0x800D3BD8 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[2] = 0x000000F0;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x800D3C18 } else { 0x800D3BE8 };
            }
            0x800D3BE8 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000082E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x800D3C10 } else { 0x800D3C04 };
            }
            0x800D3C04 => {
                cyc += 2;
                p.r[31] = 0x800D3C0C;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800D3C2C; return;
            }
            0x800D3C0C => {
                cyc += 1;
                p.r[4] = p.r[16];
                cur_pc = 0x800D3C10;
            }
            0x800D3C10 => {
                cyc += 2;
                p.r[31] = 0x800D3C18;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8010388C; return;
            }
            0x800D3C18 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D3C2C => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000D4));
                                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800D3C54 } else { 0x800D3C44 };
            }
            0x800D3C44 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x800D3C64 } else { 0x800D3C4C };
            }
            0x800D3C4C => {
                cyc += 2;
                cur_pc = 0x800D3C6C;
            }
            0x800D3C54 => {
                cyc += 2;
                p.r[31] = 0x800D3C5C;
                p.cycles = cyc; p.pc = 0x800D4124; return;
            }
            0x800D3C5C => {
                cyc += 2;
                cur_pc = 0x800D3C6C;
            }
            0x800D3C64 => {
                cyc += 2;
                p.r[31] = 0x800D3C6C;
                p.cycles = cyc; p.pc = 0x800D420C; return;
            }
            0x800D3C6C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D3C7C => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[31] = 0x800D3C98;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x800D3C98 => {
                cyc += 2;
                p.r[31] = 0x800D3CA0;
                p.r[17] = p.r[2];
                p.cycles = cyc; p.pc = 0x8011D5F4; return;
            }
            0x800D3CA0 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[4] = p.r[2];
                p.r[2] = 0x00000080;
                let b_taken = p.r[3] == p.r[2];
                p.r[18] = p.r[16].wrapping_add(0x00000808);
                if b_taken { p.cycles = cyc; p.pc = 0x800D3F0C; return; }
                cur_pc = 0x800D3CB4;
            }
            0x800D3CB4 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 129 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000040;
                if b_taken { p.cycles = cyc; p.pc = 0x800D3D48; return; }
                cur_pc = 0x800D3CC0;
            }
            0x800D3CC0 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D3E4C; return; }
                cur_pc = 0x800D3CC8;
            }
            0x800D3CC8 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 65 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000020;
                if b_taken { p.cycles = cyc; p.pc = 0x800D3D0C; return; }
                cur_pc = 0x800D3CD4;
            }
            0x800D3CD4 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D3DEC; return; }
                cur_pc = 0x800D3CDC;
            }
            0x800D3CDC => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 33 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000010;
                if b_taken { p.cycles = cyc; p.pc = 0x800D3CF8; return; }
                cur_pc = 0x800D3CE8;
            }
            0x800D3CE8 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D3DD0; return; }
                cur_pc = 0x800D3CF0;
            }
            0x800D3CF0 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D4060; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d3cf8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D3CF8 => {
                cyc += 3;
                p.r[2] = 0x00000030;
                let b_taken = p.r[3] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D3E1C; return; }
                cur_pc = 0x800D3D04;
            }
            0x800D3D04 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D4060; return;
            }
            0x800D3D0C => {
                cyc += 3;
                p.r[2] = 0x00000060;
                let b_taken = p.r[3] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D3EAC; return; }
                cur_pc = 0x800D3D18;
            }
            0x800D3D18 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 97 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000050;
                cur_pc = if b_taken { 0x800D3D34 } else { 0x800D3D24 };
            }
            0x800D3D24 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D3E7C; return; }
                cur_pc = 0x800D3D2C;
            }
            0x800D3D2C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D4060; return;
            }
            0x800D3D34 => {
                cyc += 3;
                p.r[2] = 0x00000070;
                let b_taken = p.r[3] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D3EDC; return; }
                cur_pc = 0x800D3D40;
            }
            0x800D3D40 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D4060; return;
            }
            0x800D3D48 => {
                cyc += 3;
                p.r[2] = 0x000000C0;
                let b_taken = p.r[3] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D3FB8; return; }
                cur_pc = 0x800D3D54;
            }
            0x800D3D54 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 193 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000A0;
                cur_pc = if b_taken { 0x800D3D98 } else { 0x800D3D60 };
            }
            0x800D3D60 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D3F58; return; }
                cur_pc = 0x800D3D68;
            }
            0x800D3D68 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 161 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000090;
                cur_pc = if b_taken { 0x800D3D84 } else { 0x800D3D74 };
            }
            0x800D3D74 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D3F3C; return; }
                cur_pc = 0x800D3D7C;
            }
            0x800D3D7C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D4060; return;
            }
            0x800D3D84 => {
                cyc += 3;
                p.r[2] = 0x000000B0;
                let b_taken = p.r[3] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D3F88; return; }
                cur_pc = 0x800D3D90;
            }
            0x800D3D90 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D4060; return;
            }
            0x800D3D98 => {
                cyc += 3;
                p.r[2] = 0x000000E0;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 225 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D4024; return; }
                cur_pc = 0x800D3DA4;
            }
            0x800D3DA4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000D0;
                cur_pc = if b_taken { 0x800D3DBC } else { 0x800D3DAC };
            }
            0x800D3DAC => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D3FE8; return; }
                cur_pc = 0x800D3DB4;
            }
            0x800D3DB4 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D4060; return;
            }
            0x800D3DBC => {
                cyc += 3;
                p.r[2] = 0x000000F0;
                let b_taken = p.r[3] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D4040; return; }
                cur_pc = 0x800D3DC8;
            }
            0x800D3DC8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D4060; return;
            }
            0x800D3DD0 => {
                cyc += 7;
                p.r[2] = 0x80160000;
                p.r[2] = 0x80162608;
                p.w32(p.r[16].wrapping_add(0x00000840), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = 0x80162614;
                p.cycles = cyc; p.pc = 0x800D4054; return;
            }
            0x800D3DEC => {
                cyc += 12;
                p.r[2] = 0x80160000;
                p.r[2] = 0x80162620;
                p.w32(p.r[16].wrapping_add(0x00000840), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = 0x8016262C;
                p.r[3] = p.r[17] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.w32(p.r[16].wrapping_add(0x00000844), p.r[2]);
                p.r[2] = p.r[4] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(0x00000011);
                p.cycles = cyc; p.pc = 0x800D4014; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d3e1c(p: &mut Psx) {
    match p.pc {
            0x800D3E1C => {
                p.cycles += 12;
                p.r[2] = 0x80160000;
                p.r[2] = 0x80162638;
                p.w32(p.r[16].wrapping_add(0x00000840), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = 0x80162644;
                p.r[3] = p.r[17] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.w32(p.r[16].wrapping_add(0x00000844), p.r[2]);
                p.r[2] = p.r[4] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(0x00000011);
                p.pc = 0x800D4014; return;
            }
            0x800D3E4C => {
                p.cycles += 12;
                p.r[2] = 0x80160000;
                p.r[2] = 0x80162650;
                p.w32(p.r[16].wrapping_add(0x00000840), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = 0x8016265C;
                p.r[3] = p.r[17] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.w32(p.r[16].wrapping_add(0x00000844), p.r[2]);
                p.r[2] = p.r[4] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(0x00000016);
                p.pc = 0x800D4014; return;
            }
            0x800D3E7C => {
                p.cycles += 12;
                p.r[2] = 0x80160000;
                p.r[2] = 0x80162668;
                p.w32(p.r[16].wrapping_add(0x00000840), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = 0x80162674;
                p.r[3] = p.r[17] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.w32(p.r[16].wrapping_add(0x00000844), p.r[2]);
                p.r[2] = p.r[4] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(0x00000011);
                p.pc = 0x800D4014; return;
            }
            0x800D3EAC => {
                p.cycles += 12;
                p.r[2] = 0x80160000;
                p.r[2] = 0x80162680;
                p.w32(p.r[16].wrapping_add(0x00000840), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = 0x8016268C;
                p.r[3] = p.r[17] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.w32(p.r[16].wrapping_add(0x00000844), p.r[2]);
                p.r[2] = p.r[4] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(0x00000011);
                p.pc = 0x800D4014; return;
            }
            0x800D3EDC => {
                p.cycles += 12;
                p.r[2] = 0x80160000;
                p.r[2] = 0x80162698;
                p.w32(p.r[16].wrapping_add(0x00000840), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = 0x801626A4;
                p.r[3] = p.r[17] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.w32(p.r[16].wrapping_add(0x00000844), p.r[2]);
                p.r[2] = p.r[4] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(0x00000011);
                p.pc = 0x800D4014; return;
            }
            0x800D3F0C => {
                p.cycles += 12;
                p.r[2] = 0x80160000;
                p.r[2] = 0x801626B0;
                p.w32(p.r[16].wrapping_add(0x00000840), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = 0x801626BC;
                p.r[3] = p.r[17] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.w32(p.r[16].wrapping_add(0x00000844), p.r[2]);
                p.r[2] = p.r[4] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(0x00000011);
                p.pc = 0x800D4014; return;
            }
            0x800D3F3C => {
                p.cycles += 7;
                p.r[2] = 0x80160000;
                p.r[2] = 0x801626C8;
                p.w32(p.r[16].wrapping_add(0x00000840), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = 0x801626D4;
                p.r[3] = p.r[17] << 1;
                p.pc = 0x800D4000; return;
            }
            0x800D3F58 => {
                p.cycles += 12;
                p.r[2] = 0x80160000;
                p.r[2] = 0x801626E0;
                p.w32(p.r[16].wrapping_add(0x00000840), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = 0x801626EC;
                p.r[3] = p.r[17] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.w32(p.r[16].wrapping_add(0x00000844), p.r[2]);
                p.r[2] = p.r[4] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(0x00000011);
                p.pc = 0x800D4014; return;
            }
            0x800D3F88 => {
                p.cycles += 12;
                p.r[2] = 0x80160000;
                p.r[2] = 0x801626F8;
                p.w32(p.r[16].wrapping_add(0x00000840), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = 0x80162704;
                p.r[3] = p.r[17] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.w32(p.r[16].wrapping_add(0x00000844), p.r[2]);
                p.r[2] = p.r[4] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(0x00000011);
                p.pc = 0x800D4014; return;
            }
            0x800D3FB8 => {
                p.cycles += 12;
                p.r[2] = 0x80160000;
                p.r[2] = 0x80162710;
                p.w32(p.r[16].wrapping_add(0x00000840), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = 0x8016271C;
                p.r[3] = p.r[17] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.w32(p.r[16].wrapping_add(0x00000844), p.r[2]);
                p.r[2] = p.r[4] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(0x00000014);
                p.pc = 0x800D4014; return;
            }
            0x800D3FE8 => {
                p.cycles += 6;
                p.r[2] = 0x80160000;
                p.r[2] = 0x80162728;
                p.w32(p.r[16].wrapping_add(0x00000840), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = 0x80162734;
                p.r[3] = p.r[17] << 1;
                p.pc = 0x800D4000; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

