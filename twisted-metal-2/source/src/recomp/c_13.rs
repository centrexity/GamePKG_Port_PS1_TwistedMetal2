// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800E27B8 {
        if v_pc >= 0x800E1C0C && v_pc <= 0x800E1CFC { f_800e1c0c(p); return; }
        if v_pc >= 0x800E1D04 && v_pc <= 0x800E1E44 { f_800e1d04(p); return; }
        if v_pc >= 0x800E1E84 && v_pc <= 0x800E1F94 { f_800e1e84(p); return; }
        if v_pc >= 0x800E1FA0 && v_pc <= 0x800E215C { f_800e1fa0(p); return; }
        if v_pc >= 0x800E2194 && v_pc <= 0x800E22B0 { f_800e2194(p); return; }
        if v_pc >= 0x800E22C4 && v_pc <= 0x800E242C { f_800e22c4(p); return; }
        if v_pc >= 0x800E2438 && v_pc <= 0x800E2634 { f_800e2438(p); return; }
        if v_pc >= 0x800E2650 && v_pc <= 0x800E27B4 { f_800e2650(p); return; }
    } else {
        if v_pc >= 0x800E27B8 && v_pc <= 0x800E2A20 { f_800e27b8(p); return; }
        if v_pc >= 0x800E2A48 && v_pc <= 0x800E2BE4 { f_800e2a48(p); return; }
        if v_pc >= 0x800E2BE8 && v_pc <= 0x800E2D5C { f_800e2be8(p); return; }
        if v_pc >= 0x800E2D90 && v_pc <= 0x800E2F24 { f_800e2d90(p); return; }
        if v_pc >= 0x800E2F30 && v_pc <= 0x800E3154 { f_800e2f30(p); return; }
        if v_pc >= 0x800E3164 && v_pc <= 0x800E3268 { f_800e3164(p); return; }
        if v_pc >= 0x800E3270 && v_pc <= 0x800E33B0 { f_800e3270(p); return; }
        if v_pc >= 0x800E33BC && v_pc <= 0x800E352C { f_800e33bc(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800e1c0c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E1C0C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800E1C10;
            }
            0x800E1C10 => {
                p.cycles += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800E1C28 } else { 0x800E1C1C };
            }
            0x800E1C1C => {
                p.cycles += 3;
                p.r[21] = p.r32(p.r[8].wrapping_add(0x000000C4));
                p.r[4] = p.r[29].wrapping_add(0x00000060);
                p.pc = 0x800E1C30;
            }
            0x800E1C28 => {
                p.cycles += 2;
                p.r[21] = p.r32(p.r[8].wrapping_add(0x00000034));
                p.r[4] = p.r[29].wrapping_add(0x00000060);
                p.pc = 0x800E1C30;
            }
            0x800E1C30 => {
                p.cycles += 3;
                p.r[2] = p.r[22].wrapping_sub(p.r[21]);
                p.r[31] = 0x800E1C3C;
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[2]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800E1C3C => {
                p.cycles += 12;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000C8));
                p.r[5] = p.r16(p.r[23].wrapping_add(0x00000018)) as u32;
                p.r[2] = p.r16(p.r[9].wrapping_add(0x00000018)) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[3] = p.r16(p.r[23].wrapping_add(0x0000001A)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[9].wrapping_add(0x0000001A)) as u32;
                let b_taken = (p.r[5] as i32) >= 0;
                p.pc = if b_taken { 0x800E1C70 } else { 0x800E1C6C };
            }
            0x800E1C6C => {
                p.cycles += 1;
                p.r[5] = 0u32.wrapping_sub(p.r[5]);
                p.pc = 0x800E1C70;
            }
            0x800E1C70 => {
                p.cycles += 8;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[23].wrapping_add(0x0000001C)) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800E1C94 } else { 0x800E1C90 };
            }
            0x800E1C90 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800E1C94;
            }
            0x800E1C94 => {
                p.cycles += 9;
                p.r[4] = p.r16(p.r[9].wrapping_add(0x0000001C)) as u32;
                p.r[5] = p.r[5].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E1CBC } else { 0x800E1CB8 };
            }
            0x800E1CB8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800E1CBC;
            }
            0x800E1CBC => {
                p.cycles += 2;
                p.r[31] = 0x800E1CC4;
                p.r[17] = p.r[5].wrapping_add(p.r[2]);
                p.pc = 0x800D1C18;
                return;
            }
            0x800E1CC4 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[23].wrapping_add(0x00000020);
                p.pc = if b_taken { 0x800E1CDC } else { 0x800E1CCC };
            }
            0x800E1CCC => {
                p.cycles += 2;
                p.r[31] = 0x800E1CD4;
                p.r[4] = p.r[23].wrapping_add(0x00000020);
                p.pc = 0x800D3550;
                return;
            }
            0x800E1CD4 => {
                p.cycles += 2;
                p.r[2] = p.r[17].wrapping_add(0xFFFFFC18);
                p.pc = 0x800E1CE8;
            }
            0x800E1CDC => {
                p.cycles += 2;
                p.r[31] = 0x800E1CE4;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x800E1CE4 => {
                p.cycles += 1;
                p.r[2] = p.r[17].wrapping_add(0xFFFFFC18);
                p.pc = 0x800E1CE8;
            }
            0x800E1CE8 => {
                p.cycles += 3;
                p.r[2] = if p.r[2] < 0x000003E8 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E1D40 } else { 0x800E1CF4 };
                if b_taken { return; }
            }
            0x800E1CF4 => {
                p.cycles += 2;
                p.r[31] = 0x800E1CFC;
                p.pc = 0x800D3590;
                return;
            }
            0x800E1CFC => {
                p.cycles += 2;
                p.r[31] = 0x800E1D04;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e1d04(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E1D04 => {
                p.cycles += 15;
                p.r[4] = 0x10620000;
                p.r[4] = p.r[4] | 0x4DD3;
                p.r[3] = p.r[17] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.r[3] = p.r[3] << 4;
                p.op_mult(p.r[3], p.r[4]);
                p.r[4] = 0u32 | 0x5;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[7] = ((p.r[8] as i32) >> 7) as u32;
                p.r[7] = p.r[7].wrapping_sub(p.r[3]);
                p.r[7] = p.r[7].wrapping_add(0x00000033);
                p.pc = 0x800E1D60;
            }
            0x800E1D40 => {
                p.cycles += 2;
                p.r[31] = 0x800E1D48;
                p.pc = 0x800D3590;
                return;
            }
            0x800E1D48 => {
                p.cycles += 2;
                p.r[31] = 0x800E1D50;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x800E1D50 => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0x5;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800E1D60;
            }
            0x800E1D60 => {
                p.cycles += 2;
                p.r[31] = 0x800E1D68;
                p.pc = 0x800D3334;
                return;
            }
            0x800E1D68 => {
                p.cycles += 3;
                p.r[2] = if (p.r[17] as i32) < 1000 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E1DC4 } else { 0x800E1D74 };
            }
            0x800E1D74 => {
                p.cycles += 2;
                p.r[31] = 0x800E1D7C;
                p.pc = 0x800D3590;
                return;
            }
            0x800E1D7C => {
                p.cycles += 2;
                p.r[31] = 0x800E1D84;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x800E1D84 => {
                p.cycles += 16;
                p.r[4] = 0x10620000;
                p.r[4] = p.r[4] | 0x4DD3;
                p.r[3] = p.r[17] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.r[3] = p.r[3] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.op_mult(p.r[3], p.r[4]);
                p.r[4] = 0u32 | 0x3;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[9] = p.hi;
                p.r[7] = ((p.r[9] as i32) >> 6) as u32;
                p.r[7] = p.r[7].wrapping_sub(p.r[3]);
                p.r[7] = p.r[7].wrapping_add(0x00000032);
                p.pc = 0x800E1DE4;
            }
            0x800E1DC4 => {
                p.cycles += 2;
                p.r[31] = 0x800E1DCC;
                p.pc = 0x800D3590;
                return;
            }
            0x800E1DCC => {
                p.cycles += 2;
                p.r[31] = 0x800E1DD4;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x800E1DD4 => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0x3;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800E1DE4;
            }
            0x800E1DE4 => {
                p.cycles += 2;
                p.r[31] = 0x800E1DEC;
                p.pc = 0x800D3334;
                return;
            }
            0x800E1DEC => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000090));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000098));
                p.r[31] = 0x800E1DFC;
                p.pc = 0x8011EB78;
                return;
            }
            0x800E1DFC => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000098));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000090));
                p.r[31] = 0x800E1E0C;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8011EB78;
                return;
            }
            0x800E1E0C => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000004));
                                let b_taken = p.r[3] != 0u32;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E1E24 } else { 0x800E1E1C };
            }
            0x800E1E1C => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.pc = 0x800E1E24;
            }
            0x800E1E24 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[31] = 0x800E1E34;
                p.pc = 0x80140E04;
                return;
            }
            0x800E1E34 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[31] = 0x800E1E44;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80140E04;
                return;
            }
            0x800E1E44 => {
                p.cycles += 16;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.w16(p.r[18].wrapping_add(0x0000000A), p.r[16] as u16);
                p.w16(p.r[19].wrapping_add(0x0000000A), p.r[5] as u16);
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000090)) as u32;
                                p.w16(p.r[19].wrapping_add(0x00000014), p.r[8] as u16);
                p.r[9] = p.r16(p.r[29].wrapping_add(0x00000098)) as u32;
                                p.w16(p.r[18].wrapping_add(0x00000014), p.r[9] as u16);
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000068)) as u32;
                                p.r[2] = p.r[8] << 16;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[4] as i32) < 9 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E1F04 } else { 0x800E1E84 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e1e84(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E1E84 => {
                p.cycles += 7;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000C8));
                p.r[3] = p.r16(p.r[23].wrapping_add(0x0000001A)) as u32;
                p.r[2] = p.r16(p.r[9].wrapping_add(0x0000001A)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800E1EA4 } else { 0x800E1EA0 };
            }
            0x800E1EA0 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800E1EA4;
            }
            0x800E1EA4 => {
                p.cycles += 4;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E1EB8 } else { 0x800E1EB4 };
            }
            0x800E1EB4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800E1EB8;
            }
            0x800E1EB8 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E1EE0 } else { 0x800E1EC4 };
            }
            0x800E1EC4 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[9].wrapping_add(0x0000001A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E1EE0 } else { 0x800E1EDC };
            }
            0x800E1EDC => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800E1EE0;
            }
            0x800E1EE0 => {
                p.cycles += 2;
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E1EEC } else { 0x800E1EE8 };
            }
            0x800E1EE8 => {
                p.cycles += 1;
                p.r[2] = p.r[3].wrapping_add(0x0000001F);
                p.pc = 0x800E1EEC;
            }
            0x800E1EEC => {
                p.cycles += 4;
                p.r[3] = ((p.r[2] as i32) >> 5) as u32;
                p.r[2] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E1F00 } else { 0x800E1EFC };
            }
            0x800E1EFC => {
                p.cycles += 1;
                p.w16(p.r[29].wrapping_add(0x00000068), p.r[3] as u16);
                p.pc = 0x800E1F00;
            }
            0x800E1F00 => {
                p.cycles += 1;
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000068)) as u32;
                p.pc = 0x800E1F04;
            }
            0x800E1F04 => {
                p.cycles += 19;
                p.r[2] = p.r16(p.r[30].wrapping_add(0x0000007A)) as u32;
                p.r[3] = p.r16(p.r[30].wrapping_add(0x0000007A)) as u32;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000C0));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[2] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] << 3;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[9].wrapping_add(0x0000007A)) as u32;
                p.r[4] = p.r[4] << 2;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.op_div(p.r[4], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800E1F54 } else { 0x800E1F50 };
            }
            0x800E1F50 => {
                p.cycles += 1;
                p.on_break(0x800E1F50);
                return;
            }
            0x800E1F54 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E1F6C } else { 0x800E1F60 };
            }
            0x800E1F60 => {
                p.cycles += 2;
                let b_taken = p.r[4] != p.r[1];
                p.pc = if b_taken { 0x800E1F6C } else { 0x800E1F68 };
            }
            0x800E1F68 => {
                p.cycles += 1;
                p.on_break(0x800E1F68);
                return;
            }
            0x800E1F6C => {
                p.cycles += 9;
                p.r[20] = p.lo;
                p.r[21] = p.r[21].wrapping_sub(p.r[5]);
                p.w32(p.r[29].wrapping_add(0x000000A8), p.r[21]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000A8));
                p.r[22] = p.r[22].wrapping_sub(p.r[16]);
                p.w32(p.r[29].wrapping_add(0x000000A0), p.r[22]);
                p.r[2] = 0u32 | 0x64;
                let b_taken = (p.r[8] as i32) >= 0;
                p.r[3] = p.r[8].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E1F94 } else { 0x800E1F90 };
            }
            0x800E1F90 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800E1F94;
            }
            0x800E1F94 => {
                p.cycles += 3;
                p.r[21] = p.r[2].wrapping_sub(p.r[20]);
                let b_taken = (p.r[22] as i32) >= 0;
                p.r[2] = p.r[22].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E1FA4 } else { 0x800E1FA0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e1fa0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E1FA0 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800E1FA4;
            }
            0x800E1FA4 => {
                p.cycles += 5;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                p.w8(p.r[29].wrapping_add(0x00000078), p.r[2] as u8);
                p.r[2] = if (p.r[21] as i32) < (p.r[20] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[21] << 1;
                p.pc = if b_taken { 0x800E1FFC } else { 0x800E1FB8 };
            }
            0x800E1FB8 => {
                p.cycles += 7;
                p.r[2] = p.r[2].wrapping_add(p.r[21]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[21]);
                p.r[2] = p.r[2] << 2;
                p.op_div(p.r[2], p.r[20]);
                let b_taken = p.r[20] != 0u32;
                p.pc = if b_taken { 0x800E1FD8 } else { 0x800E1FD4 };
            }
            0x800E1FD4 => {
                p.cycles += 1;
                p.on_break(0x800E1FD4);
                return;
            }
            0x800E1FD8 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[20] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E1FF0 } else { 0x800E1FE4 };
            }
            0x800E1FE4 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800E1FF0 } else { 0x800E1FEC };
            }
            0x800E1FEC => {
                p.cycles += 1;
                p.on_break(0x800E1FEC);
                return;
            }
            0x800E1FF0 => {
                p.cycles += 3;
                p.r[21] = p.lo;
                p.r[20] = 0u32 | 0x64;
                p.pc = 0x800E2040;
            }
            0x800E1FFC => {
                p.cycles += 8;
                p.r[2] = p.r[20] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[20]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[20]);
                p.r[2] = p.r[2] << 2;
                p.op_div(p.r[2], p.r[21]);
                let b_taken = p.r[21] != 0u32;
                p.pc = if b_taken { 0x800E2020 } else { 0x800E201C };
            }
            0x800E201C => {
                p.cycles += 1;
                p.on_break(0x800E201C);
                return;
            }
            0x800E2020 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[21] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E2038 } else { 0x800E202C };
            }
            0x800E202C => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800E2038 } else { 0x800E2034 };
            }
            0x800E2034 => {
                p.cycles += 1;
                p.on_break(0x800E2034);
                return;
            }
            0x800E2038 => {
                p.cycles += 2;
                p.r[20] = p.lo;
                p.r[21] = 0u32 | 0x64;
                p.pc = 0x800E2040;
            }
            0x800E2040 => {
                p.cycles += 41;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000F0));
                                p.r[2] = p.r32(p.r[9].wrapping_add(0x0000000C));
                                p.op_mult(p.r[2], p.r[20]);
                p.r[2] = p.r32(p.r[9].wrapping_add(0x00000010));
                p.r[4] = p.lo;
                                                p.op_mult(p.r[2], p.r[20]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000F8));
                                p.r[2] = p.r32(p.r[8].wrapping_add(0x0000000C));
                p.r[5] = p.lo;
                                                p.op_mult(p.r[2], p.r[21]);
                p.r[2] = p.r32(p.r[8].wrapping_add(0x00000010));
                p.r[10] = p.lo;
                                                p.op_mult(p.r[2], p.r[21]);
                p.r[22] = 0x51EB0000;
                p.r[3] = p.lo;
                p.r[22] = p.r[22] | 0x851F;
                p.r[2] = p.r[4].wrapping_add(p.r[10]);
                p.op_mult(p.r[2], p.r[22]);
                p.r[10] = p.hi;
                p.r[3] = p.r[5].wrapping_add(p.r[3]);
                                p.op_mult(p.r[3], p.r[22]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[4] = ((p.r[10] as i32) >> 6) as u32;
                p.r[17] = p.r[4].wrapping_sub(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = p.hi;
                p.r[2] = ((p.r[5] as i32) >> 6) as u32;
                p.r[16] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800E20E4;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80140E04;
                return;
            }
            0x800E20E4 => {
                p.cycles += 10;
                p.op_mult(p.r[17], p.r[17]);
                p.r[3] = p.lo;
                                                p.op_mult(p.r[16], p.r[16]);
                p.w16(p.r[18].wrapping_add(0x00000008), p.r[2] as u16);
                p.w16(p.r[19].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[10] = p.lo;
                p.r[31] = 0x800E210C;
                p.r[4] = p.r[3].wrapping_add(p.r[10]);
                p.pc = 0x8013FC44;
                return;
            }
            0x800E210C => {
                p.cycles += 2;
                p.r[31] = 0x800E2114;
                p.r[16] = p.r[2] << 5;
                p.pc = 0x8015531C;
                return;
            }
            0x800E2114 => {
                p.cycles += 16;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.op_mult(p.r[3], p.r[22]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[10] = p.hi;
                p.r[2] = ((p.r[10] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[21].wrapping_add(0x0000000A);
                p.pc = if b_taken { 0x800E2194 } else { 0x800E2154 };
                if b_taken { return; }
            }
            0x800E2154 => {
                p.cycles += 2;
                p.r[31] = 0x800E215C;
                p.pc = 0x8015531C;
                return;
            }
            0x800E215C => {
                p.cycles += 14;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.op_mult(p.r[3], p.r[22]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[16] = p.r[2] << 5;
                p.r[2] = p.r[21].wrapping_add(0x0000000A);
                p.pc = 0x800E2194;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e2194(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E2194 => {
                p.cycles += 5;
                p.r[2] = if (p.r[2] as i32) < (p.r[20] as i32) { 1 } else { 0 };
                p.w16(p.r[18].wrapping_add(0x00000006), p.r[16] as u16);
                p.w16(p.r[19].wrapping_add(0x00000006), p.r[16] as u16);
                let b_taken = p.r[2] == 0u32;
                p.op_mult(p.r[16], p.r[20]);
                p.pc = if b_taken { 0x800E2210 } else { 0x800E21A8 };
            }
            0x800E21A8 => {
                p.cycles += 6;
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[21]);
                let b_taken = p.r[21] != 0u32;
                p.pc = if b_taken { 0x800E21C4 } else { 0x800E21C0 };
            }
            0x800E21C0 => {
                p.cycles += 1;
                p.on_break(0x800E21C0);
                return;
            }
            0x800E21C4 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[21] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E21DC } else { 0x800E21D0 };
            }
            0x800E21D0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800E21DC } else { 0x800E21D8 };
            }
            0x800E21D8 => {
                p.cycles += 1;
                p.on_break(0x800E21D8);
                return;
            }
            0x800E21DC => {
                p.cycles += 10;
                p.r[2] = p.lo;
                                p.w16(p.r[19].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r[16] << 1;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E2280 } else { 0x800E2204 };
            }
            0x800E2204 => {
                p.cycles += 3;
                p.w16(p.r[19].wrapping_add(0x00000006), p.r[3] as u16);
                p.pc = 0x800E2280;
            }
            0x800E2210 => {
                p.cycles += 4;
                p.r[2] = p.r[20].wrapping_add(0x0000000A);
                p.r[2] = if (p.r[2] as i32) < (p.r[21] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.op_mult(p.r[16], p.r[21]);
                p.pc = if b_taken { 0x800E2280 } else { 0x800E2220 };
            }
            0x800E2220 => {
                p.cycles += 6;
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[20]);
                let b_taken = p.r[20] != 0u32;
                p.pc = if b_taken { 0x800E223C } else { 0x800E2238 };
            }
            0x800E2238 => {
                p.cycles += 1;
                p.on_break(0x800E2238);
                return;
            }
            0x800E223C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[20] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E2254 } else { 0x800E2248 };
            }
            0x800E2248 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800E2254 } else { 0x800E2250 };
            }
            0x800E2250 => {
                p.cycles += 1;
                p.on_break(0x800E2250);
                return;
            }
            0x800E2254 => {
                p.cycles += 10;
                p.r[2] = p.lo;
                                p.w16(p.r[18].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r[16] << 1;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E2280 } else { 0x800E227C };
            }
            0x800E227C => {
                p.cycles += 1;
                p.w16(p.r[18].wrapping_add(0x00000006), p.r[3] as u16);
                p.pc = 0x800E2280;
            }
            0x800E2280 => {
                p.cycles += 7;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000C0));
                p.r[2] = p.r32(p.r[30].wrapping_add(0x000000B8));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x000000B8));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E22A8 } else { 0x800E229C };
            }
            0x800E229C => {
                p.cycles += 3;
                p.r[3] = p.r32(p.r[8].wrapping_add(0x000000B8));
                p.r[2] = p.r[16] << 4;
                p.pc = 0x800E22B0;
            }
            0x800E22A8 => {
                p.cycles += 2;
                p.r[3] = p.r32(p.r[30].wrapping_add(0x000000B8));
                p.r[2] = p.r[16] << 4;
                p.pc = 0x800E22B0;
            }
            0x800E22B0 => {
                p.cycles += 5;
                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.r[2] = p.r[2] << 3;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800E22C8 } else { 0x800E22C4 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e22c4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E22C4 => {
                p.cycles += 1;
                p.on_break(0x800E22C4);
                return;
            }
            0x800E22C8 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E22E0 } else { 0x800E22D4 };
            }
            0x800E22D4 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800E22E0 } else { 0x800E22DC };
            }
            0x800E22DC => {
                p.cycles += 1;
                p.on_break(0x800E22DC);
                return;
            }
            0x800E22E0 => {
                p.cycles += 14;
                p.r[2] = p.lo;
                                p.r[2] = p.r[2].wrapping_add(0x00000028);
                p.w16(p.r[18].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000012)) as u32;
                                p.w16(p.r[19].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r32(p.r[30].wrapping_add(0x000000B8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800E2324 } else { 0x800E2318 };
            }
            0x800E2318 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[30].wrapping_add(0x000000B8));
                p.pc = 0x800E2350;
            }
            0x800E2324 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r32(p.r[30].wrapping_add(0x000000B8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E2354 } else { 0x800E2344 };
            }
            0x800E2344 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[30].wrapping_add(0x000000B8));
                                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800E2350;
            }
            0x800E2350 => {
                p.cycles += 1;
                p.w16(p.r[18].wrapping_add(0x00000006), p.r[2] as u16);
                p.pc = 0x800E2354;
            }
            0x800E2354 => {
                p.cycles += 8;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000C0));
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r32(p.r[9].wrapping_add(0x000000B8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800E2380 } else { 0x800E2374 };
            }
            0x800E2374 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[9].wrapping_add(0x000000B8));
                p.pc = 0x800E23B0;
            }
            0x800E2380 => {
                p.cycles += 9;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000C0));
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r32(p.r[8].wrapping_add(0x000000B8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E23B4 } else { 0x800E23A4 };
            }
            0x800E23A4 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[8].wrapping_add(0x000000B8));
                                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800E23B0;
            }
            0x800E23B0 => {
                p.cycles += 1;
                p.w16(p.r[19].wrapping_add(0x00000006), p.r[2] as u16);
                p.pc = 0x800E23B4;
            }
            0x800E23B4 => {
                p.cycles += 6;
                p.w16(p.r[18].wrapping_add(0x00000010), 0u32 as u16);
                p.w16(p.r[19].wrapping_add(0x00000010), 0u32 as u16);
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000078)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E2634 } else { 0x800E23CC };
                if b_taken { return; }
            }
            0x800E23CC => {
                p.cycles += 9;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000C8));
                                p.r[3] = p.r32(p.r[9].wrapping_add(0x00000034));
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r[19].wrapping_add(0x00000010);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[19].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[31] = 0x800E23F0;
                p.pc = 0x80156B1C;
                return;
            }
            0x800E23F0 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000010)) as u32;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000A0));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[8], p.r[2]);
                p.r[9] = p.lo;
                let b_taken = (p.r[9] as i32) <= 0;
                p.pc = if b_taken { 0x800E247C } else { 0x800E2410 };
                if b_taken { return; }
            }
            0x800E2410 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E242C } else { 0x800E2428 };
            }
            0x800E2428 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800E242C;
            }
            0x800E242C => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 512 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E2464 } else { 0x800E2438 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e2438(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E2438 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E2458 } else { 0x800E244C };
            }
            0x800E244C => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000400);
                p.pc = 0x800E2470;
            }
            0x800E2458 => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFC00);
                p.pc = 0x800E2470;
            }
            0x800E2464 => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.pc = 0x800E2470;
            }
            0x800E2470 => {
                p.cycles += 3;
                p.w16(p.r[19].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[31] = 0x800E247C;
                p.r[4] = p.r[19].wrapping_add(0x00000010);
                p.pc = 0x80156B1C;
                return;
            }
            0x800E247C => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[23].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r[20] << 1;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E2498 } else { 0x800E2494 };
            }
            0x800E2494 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800E2498;
            }
            0x800E2498 => {
                p.cycles += 8;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.r32(p.r[30].wrapping_add(0x000000B8));
                p.r[3] = p.lo;
                                                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E24BC } else { 0x800E24B8 };
            }
            0x800E24B8 => {
                p.cycles += 1;
                p.on_break(0x800E24B8);
                return;
            }
            0x800E24BC => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E24D4 } else { 0x800E24C8 };
            }
            0x800E24C8 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x800E24D4 } else { 0x800E24D0 };
            }
            0x800E24D0 => {
                p.cycles += 1;
                p.on_break(0x800E24D0);
                return;
            }
            0x800E24D4 => {
                p.cycles += 5;
                p.r[3] = p.lo;
                                p.r[2] = if (p.r[3] as i32) < 101 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E24FC } else { 0x800E24E8 };
            }
            0x800E24E8 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000012)) as u32;
                p.r[3] = 0u32 | 0x64;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 15) as u32;
                p.w16(p.r[19].wrapping_add(0x00000012), p.r[2] as u16);
                p.pc = 0x800E24FC;
            }
            0x800E24FC => {
                p.cycles += 18;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                p.r[3] = 0x51EB0000;
                p.r[3] = p.r[3] | 0x851F;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[19].wrapping_add(0x00000010), p.r[3] as u16);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000A0));
                                let b_taken = (p.r[9] as i32) >= 0;
                p.r[3] = p.r[9].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E2548 } else { 0x800E2544 };
            }
            0x800E2544 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800E2548;
            }
            0x800E2548 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 227 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E25C8 } else { 0x800E2554 };
            }
            0x800E2554 => {
                p.cycles += 29;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                p.r[3] = 0x24160000;
                p.r[3] = p.r[3] | 0x8E19;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[19].wrapping_add(0x00000010), p.r[3] as u16);
                p.r[4] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[3] = 0x66660000;
                p.r[3] = p.r[3] | 0x6667;
                p.r[4] = p.r[4] << 16;
                p.r[2] = ((p.r[4] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 3) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[19].wrapping_add(0x00000006), p.r[3] as u16);
                p.pc = 0x800E289C;
                return;
            }
            0x800E25C8 => {
                p.cycles += 27;
                p.r[4] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[5] = 0x66660000;
                p.r[5] = p.r[5] | 0x6667;
                p.r[4] = p.r[4] << 16;
                p.r[2] = ((p.r[4] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[5]);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[9] = p.hi;
                p.r[2] = ((p.r[9] as i32) >> 3) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[19].wrapping_add(0x00000006), p.r[3] as u16);
                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000006)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[2] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[5]);
                p.r[4] = p.r16(p.r[18].wrapping_add(0x00000006)) as u32;
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 3) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w16(p.r[18].wrapping_add(0x00000006), p.r[4] as u16);
                p.pc = 0x800E289C;
                return;
            }
            0x800E2634 => {
                p.cycles += 7;
                p.r[3] = p.r32(p.r[23].wrapping_add(0x00000034));
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r[18].wrapping_add(0x00000010);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[18].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[31] = 0x800E2650;
                p.pc = 0x80156B1C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e2650(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E2650 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000010)) as u32;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000A8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[9], p.r[2]);
                p.r[8] = p.lo;
                let b_taken = (p.r[8] as i32) <= 0;
                p.pc = if b_taken { 0x800E26DC } else { 0x800E2670 };
            }
            0x800E2670 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E268C } else { 0x800E2688 };
            }
            0x800E2688 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800E268C;
            }
            0x800E268C => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 512 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E26C4 } else { 0x800E2698 };
            }
            0x800E2698 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E26B8 } else { 0x800E26AC };
            }
            0x800E26AC => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000400);
                p.pc = 0x800E26D0;
            }
            0x800E26B8 => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFC00);
                p.pc = 0x800E26D0;
            }
            0x800E26C4 => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.pc = 0x800E26D0;
            }
            0x800E26D0 => {
                p.cycles += 3;
                p.w16(p.r[18].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[31] = 0x800E26DC;
                p.r[4] = p.r[18].wrapping_add(0x00000010);
                p.pc = 0x80156B1C;
                return;
            }
            0x800E26DC => {
                p.cycles += 8;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000C8));
                                p.r[2] = p.r16(p.r[9].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r[21] << 1;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E2700 } else { 0x800E26FC };
            }
            0x800E26FC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800E2700;
            }
            0x800E2700 => {
                p.cycles += 10;
                p.op_mult(p.r[2], p.r[3]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000C0));
                                p.r[2] = p.r32(p.r[8].wrapping_add(0x000000B8));
                p.r[3] = p.lo;
                                                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E272C } else { 0x800E2728 };
            }
            0x800E2728 => {
                p.cycles += 1;
                p.on_break(0x800E2728);
                return;
            }
            0x800E272C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E2744 } else { 0x800E2738 };
            }
            0x800E2738 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x800E2744 } else { 0x800E2740 };
            }
            0x800E2740 => {
                p.cycles += 1;
                p.on_break(0x800E2740);
                return;
            }
            0x800E2744 => {
                p.cycles += 5;
                p.r[3] = p.lo;
                                p.r[2] = if (p.r[3] as i32) < 101 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E276C } else { 0x800E2758 };
            }
            0x800E2758 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000012)) as u32;
                p.r[3] = 0u32 | 0x64;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 15) as u32;
                p.w16(p.r[18].wrapping_add(0x00000012), p.r[2] as u16);
                p.pc = 0x800E276C;
            }
            0x800E276C => {
                p.cycles += 18;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                p.r[3] = 0x51EB0000;
                p.r[3] = p.r[3] | 0x851F;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[18].wrapping_add(0x00000010), p.r[3] as u16);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000A8));
                                let b_taken = (p.r[9] as i32) >= 0;
                p.r[3] = p.r[9].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E27B8 } else { 0x800E27B4 };
                if b_taken { return; }
            }
            0x800E27B4 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800E27B8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e27b8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E27B8 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 227 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E2838 } else { 0x800E27C4 };
            }
            0x800E27C4 => {
                p.cycles += 29;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                p.r[3] = 0x24160000;
                p.r[3] = p.r[3] | 0x8E19;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[18].wrapping_add(0x00000010), p.r[3] as u16);
                p.r[4] = p.r16(p.r[18].wrapping_add(0x00000006)) as u32;
                p.r[3] = 0x66660000;
                p.r[3] = p.r[3] | 0x6667;
                p.r[4] = p.r[4] << 16;
                p.r[2] = ((p.r[4] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000006)) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 3) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[18].wrapping_add(0x00000006), p.r[3] as u16);
                p.pc = 0x800E289C;
            }
            0x800E2838 => {
                p.cycles += 25;
                p.r[4] = p.r16(p.r[18].wrapping_add(0x00000006)) as u32;
                p.r[5] = 0x66660000;
                p.r[5] = p.r[5] | 0x6667;
                p.r[4] = p.r[4] << 16;
                p.r[2] = ((p.r[4] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[5]);
                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000006)) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[9] = p.hi;
                p.r[2] = ((p.r[9] as i32) >> 3) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[18].wrapping_add(0x00000006), p.r[3] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[2] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[5]);
                p.r[4] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 3) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w16(p.r[19].wrapping_add(0x00000006), p.r[4] as u16);
                p.pc = 0x800E289C;
            }
            0x800E289C => {
                p.cycles += 8;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000D0));
                                p.r[2] = p.r16(p.r[9].wrapping_add(0x0000000C)) as u32;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000088));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[8];
                p.pc = if b_taken { 0x800E2930 } else { 0x800E28BC };
            }
            0x800E28BC => {
                p.cycles += 8;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000D8));
                                p.r[2] = p.r16(p.r[9].wrapping_add(0x0000000C)) as u32;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000080));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[8];
                p.pc = if b_taken { 0x800E2930 } else { 0x800E28DC };
            }
            0x800E28DC => {
                p.cycles += 9;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000D0));
                                p.r[2] = p.r16(p.r[9].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E2930 } else { 0x800E2900 };
            }
            0x800E2900 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[9].wrapping_add(0x00000012)) as u32;
                p.r[8] = 0u32 | 0x1;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 80 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w8(p.r[29].wrapping_add(0x00000070), p.r[8] as u8);
                p.pc = if b_taken { 0x800E2930 } else { 0x800E291C };
            }
            0x800E291C => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0x50;
                p.w16(p.r[9].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000D8));
                                p.w16(p.r[9].wrapping_add(0x00000012), p.r[2] as u16);
                p.pc = 0x800E2930;
            }
            0x800E2930 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000070)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E2C40 } else { 0x800E2940 };
                if b_taken { return; }
            }
            0x800E2940 => {
                p.cycles += 8;
                p.w16(p.r[29].wrapping_add(0x00000018), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x0000001A), 0u32 as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[20] = p.r[29].wrapping_add(0x00000040);
                p.r[5] = p.r[20].wrapping_add(0u32);
                p.r[31] = 0x800E2960;
                p.w16(p.r[29].wrapping_add(0x0000001C), p.r[2] as u16);
                p.pc = 0x801409D4;
                return;
            }
            0x800E2960 => {
                p.cycles += 7;
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E2980 } else { 0x800E297C };
            }
            0x800E297C => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x0000001F);
                p.pc = 0x800E2980;
            }
            0x800E2980 => {
                p.cycles += 9;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[22] = p.r[29].wrapping_add(0x00000020);
                p.r[5] = p.r[22].wrapping_add(0u32);
                p.r[21] = p.r[29].wrapping_add(0x00000030);
                p.r[6] = p.r[21].wrapping_add(0u32);
                p.r[2] = ((p.r[2] as i32) >> 5) as u32;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.r[31] = 0x800E29A4;
                p.w32(p.r[29].wrapping_add(0x00000028), 0u32);
                p.pc = 0x80154118;
                return;
            }
            0x800E29A4 => {
                p.cycles += 15;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000F0));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x0000000C));
                                p.r[17] = p.r[3].wrapping_sub(p.r[2]);
                p.op_mult(p.r[17], p.r[17]);
                p.r[3] = p.r32(p.r[8].wrapping_add(0x00000010));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[4] = p.lo;
                p.r[16] = p.r[3].wrapping_sub(p.r[2]);
                                p.op_mult(p.r[16], p.r[16]);
                p.r[3] = p.lo;
                p.r[31] = 0x800E29E0;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.pc = 0x8013FC44;
                return;
            }
            0x800E29E0 => {
                p.cycles += 9;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000C0));
                p.r[16] = p.r[2] << 5;
                p.r[3] = p.r32(p.r[8].wrapping_add(0x000000B8));
                p.r[2] = p.r[16] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800E2A08 } else { 0x800E2A04 };
            }
            0x800E2A04 => {
                p.cycles += 1;
                p.on_break(0x800E2A04);
                return;
            }
            0x800E2A08 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E2A20 } else { 0x800E2A14 };
            }
            0x800E2A14 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800E2A20 } else { 0x800E2A1C };
            }
            0x800E2A1C => {
                p.cycles += 1;
                p.on_break(0x800E2A1C);
                return;
            }
            0x800E2A20 => {
                p.cycles += 10;
                p.r[2] = p.lo;
                                p.w16(p.r[18].wrapping_add(0x00000004), p.r[2] as u16);
                p.w16(p.r[29].wrapping_add(0x00000018), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x0000001A), 0u32 as u16);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[5] = p.r[20].wrapping_add(0u32);
                p.r[31] = 0x800E2A48;
                p.w16(p.r[29].wrapping_add(0x0000001C), p.r[2] as u16);
                p.pc = 0x801409D4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e2a48(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E2A48 => {
                p.cycles += 7;
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E2A68 } else { 0x800E2A64 };
            }
            0x800E2A64 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x0000001F);
                p.pc = 0x800E2A68;
            }
            0x800E2A68 => {
                p.cycles += 7;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[5] = p.r[22].wrapping_add(0u32);
                p.r[6] = p.r[21].wrapping_add(0u32);
                p.r[2] = ((p.r[2] as i32) >> 5) as u32;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.r[31] = 0x800E2A84;
                p.w32(p.r[29].wrapping_add(0x00000028), 0u32);
                p.pc = 0x80154118;
                return;
            }
            0x800E2A84 => {
                p.cycles += 15;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000F8));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x0000000C));
                                p.r[17] = p.r[3].wrapping_sub(p.r[2]);
                p.op_mult(p.r[17], p.r[17]);
                p.r[3] = p.r32(p.r[8].wrapping_add(0x00000010));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[4] = p.lo;
                p.r[16] = p.r[3].wrapping_sub(p.r[2]);
                                p.op_mult(p.r[16], p.r[16]);
                p.r[3] = p.lo;
                p.r[31] = 0x800E2AC0;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.pc = 0x8013FC44;
                return;
            }
            0x800E2AC0 => {
                p.cycles += 8;
                p.r[16] = p.r[2] << 5;
                p.r[3] = p.r32(p.r[30].wrapping_add(0x000000B8));
                p.r[2] = p.r[16] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800E2AE4 } else { 0x800E2AE0 };
            }
            0x800E2AE0 => {
                p.cycles += 1;
                p.on_break(0x800E2AE0);
                return;
            }
            0x800E2AE4 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E2AFC } else { 0x800E2AF0 };
            }
            0x800E2AF0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800E2AFC } else { 0x800E2AF8 };
            }
            0x800E2AF8 => {
                p.cycles += 1;
                p.on_break(0x800E2AF8);
                return;
            }
            0x800E2AFC => {
                p.cycles += 7;
                p.r[2] = p.lo;
                                p.w16(p.r[19].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000078)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E2B54 } else { 0x800E2B18 };
            }
            0x800E2B18 => {
                p.cycles += 15;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w16(p.r[18].wrapping_add(0x00000004), p.r[3] as u16);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 15) as u32;
                p.w16(p.r[19].wrapping_add(0x00000004), p.r[2] as u16);
                p.pc = 0x800E2B88;
            }
            0x800E2B54 => {
                p.cycles += 13;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w16(p.r[19].wrapping_add(0x00000004), p.r[3] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 15) as u32;
                p.w16(p.r[18].wrapping_add(0x00000004), p.r[2] as u16);
                p.pc = 0x800E2B88;
            }
            0x800E2B88 => {
                p.cycles += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000A0));
                                let b_taken = (p.r[8] as i32) >= 0;
                p.pc = if b_taken { 0x800E2B9C } else { 0x800E2B98 };
            }
            0x800E2B98 => {
                p.cycles += 1;
                p.r[8] = 0u32.wrapping_sub(p.r[8]);
                p.pc = 0x800E2B9C;
            }
            0x800E2B9C => {
                p.cycles += 3;
                p.r[2] = if (p.r[8] as i32) < 1024 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x000000A0), p.r[8]);
                p.pc = if b_taken { 0x800E2BD4 } else { 0x800E2BA8 };
            }
            0x800E2BA8 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[8]);
                p.r[2] = p.lo;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E2BCC } else { 0x800E2BC8 };
            }
            0x800E2BC8 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x000003FF);
                p.pc = 0x800E2BCC;
            }
            0x800E2BCC => {
                p.cycles += 2;
                p.r[2] = ((p.r[2] as i32) >> 10) as u32;
                p.w16(p.r[18].wrapping_add(0x00000004), p.r[2] as u16);
                p.pc = 0x800E2BD4;
            }
            0x800E2BD4 => {
                p.cycles += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000A8));
                                let b_taken = (p.r[8] as i32) >= 0;
                p.pc = if b_taken { 0x800E2BE8 } else { 0x800E2BE4 };
                if b_taken { return; }
            }
            0x800E2BE4 => {
                p.cycles += 1;
                p.r[8] = 0u32.wrapping_sub(p.r[8]);
                p.pc = 0x800E2BE8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e2be8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E2BE8 => {
                p.cycles += 3;
                p.r[2] = if (p.r[8] as i32) < 1024 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x000000A8), p.r[8]);
                p.pc = if b_taken { 0x800E2C20 } else { 0x800E2BF4 };
            }
            0x800E2BF4 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[8]);
                p.r[2] = p.lo;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E2C18 } else { 0x800E2C14 };
            }
            0x800E2C14 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x000003FF);
                p.pc = 0x800E2C18;
            }
            0x800E2C18 => {
                p.cycles += 2;
                p.r[2] = ((p.r[2] as i32) >> 10) as u32;
                p.w16(p.r[19].wrapping_add(0x00000004), p.r[2] as u16);
                p.pc = 0x800E2C20;
            }
            0x800E2C20 => {
                p.cycles += 8;
                p.r[9] = p.r16(p.r[29].wrapping_add(0x00000088)) as u32;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000D0));
                                p.w16(p.r[8].wrapping_add(0x0000000C), p.r[9] as u16);
                p.r[9] = p.r16(p.r[29].wrapping_add(0x00000080)) as u32;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000D8));
                                p.w16(p.r[8].wrapping_add(0x0000000C), p.r[9] as u16);
                p.pc = 0x800E2C40;
            }
            0x800E2C40 => {
                p.cycles += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000B0));
                                let b_taken = p.r[8] == 0u32;
                p.pc = if b_taken { 0x800E2C9C } else { 0x800E2C50 };
            }
            0x800E2C50 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r32(p.r[23].wrapping_add(0x00000040));
                p.r[4] = p.r[29].wrapping_add(0x00000064);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[31] = 0x800E2C70;
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[3]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800E2C70 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000064));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E2C84 } else { 0x800E2C80 };
            }
            0x800E2C80 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800E2C84;
            }
            0x800E2C84 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 513 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E2C9C } else { 0x800E2C90 };
            }
            0x800E2C90 => {
                p.cycles += 3;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000B0));
                                p.w8(p.r[9].wrapping_add(0x0000000B), p.r[2] as u8);
                p.pc = 0x800E2C9C;
            }
            0x800E2C9C => {
                p.cycles += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000B8));
                                let b_taken = p.r[8] == 0u32;
                p.pc = if b_taken { 0x800E2CFC } else { 0x800E2CAC };
            }
            0x800E2CAC => {
                p.cycles += 9;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000C8));
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r32(p.r[9].wrapping_add(0x00000040));
                p.r[4] = p.r[29].wrapping_add(0x00000064);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[31] = 0x800E2CD0;
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[3]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800E2CD0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000064));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E2CE4 } else { 0x800E2CE0 };
            }
            0x800E2CE0 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800E2CE4;
            }
            0x800E2CE4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 513 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E2CFC } else { 0x800E2CF0 };
            }
            0x800E2CF0 => {
                p.cycles += 3;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000B8));
                                p.w8(p.r[8].wrapping_add(0x0000000B), p.r[2] as u8);
                p.pc = 0x800E2CFC;
            }
            0x800E2CFC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000070)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E2D5C } else { 0x800E2D0C };
            }
            0x800E2D0C => {
                p.cycles += 20;
                p.w8(p.r[18].wrapping_add(0x00000000), 0u32 as u8);
                p.w8(p.r[19].wrapping_add(0x00000000), 0u32 as u8);
                p.w16(p.r[18].wrapping_add(0x0000000C), 0u32 as u16);
                p.w16(p.r[19].wrapping_add(0x0000000C), 0u32 as u16);
                p.r[2] = p.r32(p.r[23].wrapping_add(0x00000040));
                                p.w16(p.r[18].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000C8));
                                p.r[2] = p.r32(p.r[9].wrapping_add(0x00000040));
                                p.w16(p.r[19].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = p.r16(p.r[23].wrapping_add(0x0000000A)) as u32;
                                p.w16(p.r[18].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[2] = p.r16(p.r[9].wrapping_add(0x0000000A)) as u32;
                                p.w16(p.r[19].wrapping_add(0x00000006), p.r[2] as u16);
                p.pc = 0x800E2D90;
                return;
            }
            0x800E2D5C => {
                p.cycles += 13;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000E0));
                                p.w8(p.r[8].wrapping_add(0x00000019), 0u32 as u8);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000E8));
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[9].wrapping_add(0x00000019), 0u32 as u8);
                p.w8(p.r[18].wrapping_add(0x00000000), p.r[2] as u8);
                p.w8(p.r[19].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w8(p.r[18].wrapping_add(0x00000001), 0u32 as u8);
                p.w8(p.r[19].wrapping_add(0x00000001), 0u32 as u8);
                p.w8(p.r[18].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[19].wrapping_add(0x00000003), p.r[2] as u8);
                p.pc = 0x800E2D90;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e2d90(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E2D90 => {
                p.cycles += 16;
                p.r[8] = p.r8(p.r[29].wrapping_add(0x00000070)) as u32;
                                p.r[2] = p.r[8].wrapping_add(0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000124));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000120));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000011C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000118));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000114));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000110));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000010C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000108));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000104));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000100));
                p.r[29] = p.r[29].wrapping_add(0x00000128);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800E2DD0 => {
                p.cycles += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFA0);
                p.w8(p.r[29].wrapping_add(0x00000018), p.r[5] as u8);
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[20]);
                p.r[20] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[16]);
                p.pc = if b_taken { 0x800E2E38 } else { 0x800E2E0C };
            }
            0x800E2E0C => {
                p.cycles += 9;
                p.r[17] = p.r[20].wrapping_add(0x00000234);
                p.r[4] = p.r16(p.r[20].wrapping_add(0x00000000)) as u32;
                p.r[22] = p.r[20].wrapping_add(0x0000014C);
                p.r[19] = p.r[20].wrapping_add(0x000006DC);
                p.r[8] = p.r[20].wrapping_add(0x0000009C);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[8]);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800E2E30;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CB50;
                return;
            }
            0x800E2E30 => {
                p.cycles += 2;
                p.r[23] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800E2E60;
            }
            0x800E2E38 => {
                p.cycles += 9;
                p.r[17] = p.r[20].wrapping_add(0x000000D8);
                p.r[4] = p.r16(p.r[20].wrapping_add(0x00000004)) as u32;
                p.r[22] = p.r[20].wrapping_add(0x000004FC);
                p.r[19] = p.r[20].wrapping_add(0x0000071C);
                p.r[8] = p.r[20].wrapping_add(0x0000006C);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[8]);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800E2E5C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CB70;
                return;
            }
            0x800E2E5C => {
                p.cycles += 1;
                p.r[23] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800E2E60;
            }
            0x800E2E60 => {
                p.cycles += 5;
                p.w8(p.r[17].wrapping_add(0x0000034C), 0u32 as u8);
                p.r[2] = p.r32(p.r[23].wrapping_add(0x000000B4));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[18] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800E3144 } else { 0x800E2E74 };
                if b_taken { return; }
            }
            0x800E2E74 => {
                p.cycles += 2;
                p.r[16] = p.r[17].wrapping_add(0u32);
                p.r[21] = 0u32.wrapping_add(0u32);
                p.pc = 0x800E2E7C;
            }
            0x800E2E7C => {
                p.cycles += 6;
                p.r[2] = p.r[18] << 5;
                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000001C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E312C } else { 0x800E2E94 };
                if b_taken { return; }
            }
            0x800E2E94 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000019E)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E312C } else { 0x800E2EA4 };
                if b_taken { return; }
            }
            0x800E2EA4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000019D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E312C } else { 0x800E2EB4 };
                if b_taken { return; }
            }
            0x800E2EB4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000034C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E2ED4 } else { 0x800E2EC4 };
            }
            0x800E2EC4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000034E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E2EF4 } else { 0x800E2ED4 };
            }
            0x800E2ED4 => {
                p.cycles += 4;
                p.r[4] = p.r[17].wrapping_add(0x0000034C);
                p.r[5] = p.r[16].wrapping_add(0x0000019C);
                p.r[31] = 0x800E2EE4;
                p.r[6] = 0u32 | 0x24;
                p.pc = 0x80138878;
                return;
            }
            0x800E2EE4 => {
                p.cycles += 4;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[17].wrapping_add(0x0000034C), p.r[2] as u8);
                p.pc = 0x800E312C;
                return;
            }
            0x800E2EF4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000034D)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E2F18 } else { 0x800E2F04 };
            }
            0x800E2F04 => {
                p.cycles += 4;
                p.r[4] = p.r[17].wrapping_add(0x0000034C);
                p.r[5] = p.r[21].wrapping_add(0x0000019C);
                p.r[31] = 0x800E2F14;
                p.r[5] = p.r[17].wrapping_add(p.r[5]);
                p.pc = 0x800E35F4;
                return;
            }
            0x800E2F14 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x800E2F18;
            }
            0x800E2F18 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0x0000034C);
                p.pc = if b_taken { 0x800E2F38 } else { 0x800E2F24 };
                if b_taken { return; }
            }
            0x800E2F24 => {
                p.cycles += 3;
                p.r[5] = p.r[16].wrapping_add(0x0000019C);
                p.r[31] = 0x800E2F30;
                p.r[6] = 0u32 | 0x24;
                p.pc = 0x80138878;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e2f30(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E2F30 => {
                p.cycles += 2;
                p.pc = 0x800E312C;
            }
            0x800E2F38 => {
                p.cycles += 9;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000034F)) as u32;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x0000019F)) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = p.r[3] << 24;
                p.r[3] = ((p.r[3] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E2F68 } else { 0x800E2F5C };
            }
            0x800E2F5C => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000019F)) as u32;
                p.pc = 0x800E2F6C;
            }
            0x800E2F68 => {
                p.cycles += 1;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000034F)) as u32;
                p.pc = 0x800E2F6C;
            }
            0x800E2F6C => {
                p.cycles += 33;
                                p.w8(p.r[17].wrapping_add(0x0000034F), p.r[2] as u8);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000001A0)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000350)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w16(p.r[17].wrapping_add(0x00000350), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000001A2)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000352)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w16(p.r[17].wrapping_add(0x00000352), p.r[2] as u16);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000354)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000001A4)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E2FF4 } else { 0x800E2FF0 };
            }
            0x800E2FF0 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800E2FF4;
            }
            0x800E2FF4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 2049 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.pc = if b_taken { 0x800E3008 } else { 0x800E3000 };
            }
            0x800E3000 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800E3024;
            }
            0x800E3008 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000354)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x000001A4)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.pc = 0x800E3024;
            }
            0x800E3024 => {
                p.cycles += 13;
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w16(p.r[17].wrapping_add(0x00000354), p.r[2] as u16);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000358)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000001A8)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E305C } else { 0x800E3058 };
            }
            0x800E3058 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800E305C;
            }
            0x800E305C => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 2049 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.pc = if b_taken { 0x800E3070 } else { 0x800E3068 };
            }
            0x800E3068 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800E308C;
            }
            0x800E3070 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000358)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x000001A8)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.pc = 0x800E308C;
            }
            0x800E308C => {
                p.cycles += 13;
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w16(p.r[17].wrapping_add(0x00000358), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000035A)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x000001AA)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E30CC } else { 0x800E30C0 };
            }
            0x800E30C0 => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000001AA)) as u32;
                                p.w16(p.r[17].wrapping_add(0x0000035A), p.r[2] as u16);
                p.pc = 0x800E30CC;
            }
            0x800E30CC => {
                p.cycles += 24;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000364));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000001B4));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w32(p.r[17].wrapping_add(0x00000364), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000368));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000001B8));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w32(p.r[17].wrapping_add(0x00000368), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000036C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000001BC));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w32(p.r[17].wrapping_add(0x0000036C), p.r[2]);
                p.pc = 0x800E312C;
            }
            0x800E312C => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[23].wrapping_add(0x000000B4));
                p.r[16] = p.r[16].wrapping_add(0x00000024);
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[21] = p.r[21].wrapping_add(0x00000024);
                p.pc = if b_taken { 0x800E2E7C } else { 0x800E3144 };
                if b_taken { return; }
            }
            0x800E3144 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000034C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E330C } else { 0x800E3154 };
                if b_taken { return; }
            }
            0x800E3154 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E3174 } else { 0x800E3164 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e3164(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E3164 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000356)) as u32;
                p.r[2] = p.r32(p.r[20].wrapping_add(0x000007A0));
                p.pc = 0x800E317C;
            }
            0x800E3174 => {
                p.cycles += 2;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000356)) as u32;
                p.r[2] = p.r32(p.r[20].wrapping_add(0x000007E0));
                p.pc = 0x800E317C;
            }
            0x800E317C => {
                p.cycles += 7;
                p.r[4] = p.r16(p.r[20].wrapping_add(0x000006F4)) as u32;
                p.r[3] = p.r16(p.r[20].wrapping_add(0x000006F6)) as u32;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x000006F8)) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x800E319C } else { 0x800E3198 };
            }
            0x800E3198 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x800E319C;
            }
            0x800E319C => {
                p.cycles += 4;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800E31B0 } else { 0x800E31AC };
            }
            0x800E31AC => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800E31B0;
            }
            0x800E31B0 => {
                p.cycles += 5;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E31C8 } else { 0x800E31C4 };
            }
            0x800E31C4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800E31C8;
            }
            0x800E31C8 => {
                p.cycles += 2;
                p.r[31] = 0x800E31D0;
                p.r[18] = p.r[4].wrapping_add(p.r[2]);
                p.pc = 0x800D1C18;
                return;
            }
            0x800E31D0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[19].wrapping_add(0x00000020);
                p.pc = if b_taken { 0x800E31E8 } else { 0x800E31D8 };
            }
            0x800E31D8 => {
                p.cycles += 2;
                p.r[31] = 0x800E31E0;
                p.r[4] = p.r[19].wrapping_add(0x00000020);
                p.pc = 0x800D3550;
                return;
            }
            0x800E31E0 => {
                p.cycles += 2;
                p.pc = 0x800E31F0;
            }
            0x800E31E8 => {
                p.cycles += 2;
                p.r[31] = 0x800E31F0;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x800E31F0 => {
                p.cycles += 6;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r8(p.r[8].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[18].wrapping_add(0xFFFFFC18);
                p.pc = if b_taken { 0x800E330C } else { 0x800E3208 };
                if b_taken { return; }
            }
            0x800E3208 => {
                p.cycles += 3;
                p.r[2] = if p.r[2] < 0x000003E8 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E3260 } else { 0x800E3214 };
            }
            0x800E3214 => {
                p.cycles += 2;
                p.r[31] = 0x800E321C;
                p.pc = 0x800D3590;
                return;
            }
            0x800E321C => {
                p.cycles += 2;
                p.r[31] = 0x800E3224;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x800E3224 => {
                p.cycles += 15;
                p.r[4] = 0x10620000;
                p.r[4] = p.r[4] | 0x4DD3;
                p.r[3] = p.r[18] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[18]);
                p.r[3] = p.r[3] << 4;
                p.op_mult(p.r[3], p.r[4]);
                p.r[4] = 0u32 | 0x5;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[7] = ((p.r[8] as i32) >> 7) as u32;
                p.r[7] = p.r[7].wrapping_sub(p.r[3]);
                p.r[7] = p.r[7].wrapping_add(0x00000033);
                p.pc = 0x800E3280;
                return;
            }
            0x800E3260 => {
                p.cycles += 2;
                p.r[31] = 0x800E3268;
                p.pc = 0x800D3590;
                return;
            }
            0x800E3268 => {
                p.cycles += 2;
                p.r[31] = 0x800E3270;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e3270(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E3270 => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0x5;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800E3280;
            }
            0x800E3280 => {
                p.cycles += 2;
                p.r[31] = 0x800E3288;
                p.pc = 0x800D3334;
                return;
            }
            0x800E3288 => {
                p.cycles += 3;
                p.r[2] = if (p.r[18] as i32) < 1000 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E32E4 } else { 0x800E3294 };
            }
            0x800E3294 => {
                p.cycles += 2;
                p.r[31] = 0x800E329C;
                p.pc = 0x800D3590;
                return;
            }
            0x800E329C => {
                p.cycles += 2;
                p.r[31] = 0x800E32A4;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x800E32A4 => {
                p.cycles += 16;
                p.r[4] = 0x10620000;
                p.r[4] = p.r[4] | 0x4DD3;
                p.r[3] = p.r[18] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[18]);
                p.r[3] = p.r[3] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[18]);
                p.op_mult(p.r[3], p.r[4]);
                p.r[4] = 0u32 | 0x3;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[7] = ((p.r[8] as i32) >> 6) as u32;
                p.r[7] = p.r[7].wrapping_sub(p.r[3]);
                p.r[7] = p.r[7].wrapping_add(0x00000032);
                p.pc = 0x800E3304;
            }
            0x800E32E4 => {
                p.cycles += 2;
                p.r[31] = 0x800E32EC;
                p.pc = 0x800D3590;
                return;
            }
            0x800E32EC => {
                p.cycles += 2;
                p.r[31] = 0x800E32F4;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x800E32F4 => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0x3;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800E3304;
            }
            0x800E3304 => {
                p.cycles += 2;
                p.r[31] = 0x800E330C;
                p.pc = 0x800D3334;
                return;
            }
            0x800E330C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000034C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E332C } else { 0x800E331C };
            }
            0x800E331C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000034E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E3584 } else { 0x800E332C };
                if b_taken { return; }
            }
            0x800E332C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[23].wrapping_add(0x000000B4));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[18] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800E3584 } else { 0x800E333C };
                if b_taken { return; }
            }
            0x800E333C => {
                p.cycles += 3;
                p.r[30] = 0u32 | 0x1;
                p.r[21] = 0u32 | 0x274;
                p.r[16] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800E3348;
            }
            0x800E3348 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000274)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E3584 } else { 0x800E3358 };
                if b_taken { return; }
            }
            0x800E3358 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000034C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0x0000034C);
                p.pc = if b_taken { 0x800E3378 } else { 0x800E3368 };
            }
            0x800E3368 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000034E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E351C } else { 0x800E3378 };
                if b_taken { return; }
            }
            0x800E3378 => {
                p.cycles += 3;
                p.r[5] = p.r[16].wrapping_add(0x00000274);
                p.r[31] = 0x800E3384;
                p.r[6] = 0u32 | 0x24;
                p.pc = 0x80138878;
                return;
            }
            0x800E3384 => {
                p.cycles += 11;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000035E)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000360)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000014), p.r[2] as u16);
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000360)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800E33B0;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CFD0;
                return;
            }
            0x800E33B0 => {
                p.cycles += 3;
                p.r[3] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800E356C } else { 0x800E33BC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e33bc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E33BC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[3].wrapping_add(0x0000014C);
                p.pc = if b_taken { 0x800E33D4 } else { 0x800E33CC };
            }
            0x800E33CC => {
                p.cycles += 2;
                p.r[5] = p.r[3].wrapping_add(0x000006DC);
                p.pc = 0x800E33DC;
            }
            0x800E33D4 => {
                p.cycles += 2;
                p.r[4] = p.r[3].wrapping_add(0x000004FC);
                p.r[5] = p.r[3].wrapping_add(0x0000071C);
                p.pc = 0x800E33DC;
            }
            0x800E33DC => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[22].wrapping_add(0x000000C8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800E356C } else { 0x800E33F8 };
                if b_taken { return; }
            }
            0x800E33F8 => {
                p.cycles += 9;
                p.r[3] = p.r16(p.r[4].wrapping_add(0x0000007A)) as u32;
                p.r[2] = p.r16(p.r[22].wrapping_add(0x0000007A)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E356C } else { 0x800E341C };
                if b_taken { return; }
            }
            0x800E341C => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000034));
                p.r[4] = p.r[29].wrapping_add(0x00000014);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800E3434;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800E3434 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000014));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E3448 } else { 0x800E3444 };
            }
            0x800E3444 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800E3448;
            }
            0x800E3448 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 1480 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E356C } else { 0x800E3454 };
                if b_taken { return; }
            }
            0x800E3454 => {
                p.cycles += 6;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.w8(p.r[8].wrapping_add(0x00000020), p.r[30] as u8);
                p.w8(p.r[8].wrapping_add(0x00000001), p.r[30] as u8);
                p.r[31] = 0x800E346C;
                p.pc = 0x800DFDF0;
                return;
            }
            0x800E346C => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000358)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800E3498 } else { 0x800E3480 };
            }
            0x800E3480 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000040));
                                p.r[2] = p.r[2].wrapping_add(0x000000AA);
                p.w16(p.r[17].wrapping_add(0x00000354), p.r[2] as u16);
                p.r[2] = 0u32 | 0xAA;
                p.pc = 0x800E34AC;
            }
            0x800E3498 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000040));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFF56);
                p.w16(p.r[17].wrapping_add(0x00000354), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFF56);
                p.pc = 0x800E34AC;
            }
            0x800E34AC => {
                p.cycles += 11;
                p.w16(p.r[17].wrapping_add(0x00000358), p.r[2] as u16);
                p.r[2] = p.r32(p.r[22].wrapping_add(0x000000C8));
                                p.w16(p.r[17].wrapping_add(0x00000352), p.r[2] as u16);
                p.w16(p.r[17].wrapping_add(0x0000035E), 0u32 as u16);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000040));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.w16(p.r[19].wrapping_add(0x00000002), p.r[2] as u16);
                p.w16(p.r[22].wrapping_add(0x00000020), 0u32 as u16);
                let b_taken = (p.r[3] as i32) <= 0;
                p.pc = if b_taken { 0x800E34E8 } else { 0x800E34D8 };
            }
            0x800E34D8 => {
                p.cycles += 4;
                p.w16(p.r[19].wrapping_add(0x00000012), p.r[30] as u16);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000040));
                p.r[2] = p.r[2].wrapping_add(0x00000400);
                p.pc = 0x800E34FC;
            }
            0x800E34E8 => {
                p.cycles += 5;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w16(p.r[19].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000040));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFC00);
                p.pc = 0x800E34FC;
            }
            0x800E34FC => {
                p.cycles += 6;
                p.w16(p.r[19].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[5] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[6] = 0u32 | 0xA;
                p.r[31] = 0x800E3514;
                p.r[7] = 0u32 | 0x1;
                p.pc = 0x800E5FFC;
                return;
            }
            0x800E3514 => {
                p.cycles += 2;
                p.pc = 0x800E356C;
                return;
            }
            0x800E351C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000034D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17].wrapping_add(p.r[21]);
                p.pc = if b_taken { 0x800E353C } else { 0x800E352C };
                if b_taken { return; }
            }
            0x800E352C => {
                p.cycles += 2;
                p.r[31] = 0x800E3534;
                p.r[5] = p.r[17].wrapping_add(0x0000034C);
                p.pc = 0x800E35F4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

