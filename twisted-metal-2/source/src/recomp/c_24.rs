// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800F2A74 {
        if v_pc >= 0x800F1C90 && v_pc <= 0x800F1E5C { f_800f1c90(p); return; }
        if v_pc >= 0x800F1E68 && v_pc <= 0x800F2024 { f_800f1e68(p); return; }
        if v_pc >= 0x800F2028 && v_pc <= 0x800F21B0 { f_800f2028(p); return; }
        if v_pc >= 0x800F21B8 && v_pc <= 0x800F23B4 { f_800f21b8(p); return; }
        if v_pc >= 0x800F23D4 && v_pc <= 0x800F2578 { f_800f23d4(p); return; }
        if v_pc >= 0x800F2590 && v_pc <= 0x800F2770 { f_800f2590(p); return; }
        if v_pc >= 0x800F2778 && v_pc <= 0x800F2938 { f_800f2778(p); return; }
        if v_pc >= 0x800F2940 && v_pc <= 0x800F2A60 { f_800f2940(p); return; }
    } else {
        if v_pc >= 0x800F2A74 && v_pc <= 0x800F2B7C { f_800f2a74(p); return; }
        if v_pc >= 0x800F2B94 && v_pc <= 0x800F2D3C { f_800f2b94(p); return; }
        if v_pc >= 0x800F2D64 && v_pc <= 0x800F2F88 { f_800f2d64(p); return; }
        if v_pc >= 0x800F2F8C && v_pc <= 0x800F309C { f_800f2f8c(p); return; }
        if v_pc >= 0x800F30A0 && v_pc <= 0x800F31C0 { f_800f30a0(p); return; }
        if v_pc >= 0x800F31CC && v_pc <= 0x800F3340 { f_800f31cc(p); return; }
        if v_pc >= 0x800F3354 && v_pc <= 0x800F34D4 { f_800f3354(p); return; }
        if v_pc >= 0x800F3594 && v_pc <= 0x800F3830 { f_800f3594(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800f1c90(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F1C90 => {
                p.cycles += 1;
                p.r[4] = p.r[3].wrapping_add(0u32);
                p.pc = 0x800F1C94;
            }
            0x800F1C94 => {
                p.cycles += 8;
                p.w16(p.r[16].wrapping_add(0x0000001E), p.r[4] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000020), p.r[2] as u16);
                p.w8(p.r[16].wrapping_add(0x00000006), 0u32 as u8);
                p.pc = 0x800F1F8C;
                return;
            }
            0x800F1CB4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F1D88 } else { 0x800F1CC4 };
            }
            0x800F1CC4 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000012)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 61 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F1CEC } else { 0x800F1CE0 };
            }
            0x800F1CE0 => {
                p.cycles += 3;
                p.w16(p.r[16].wrapping_add(0x0000001E), p.r[18] as u16);
                p.pc = 0x800F1D2C;
            }
            0x800F1CEC => {
                p.cycles += 16;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000012)) as u32;
                p.r[3] = p.r[17] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[3] = p.lo;
                p.r[2] = 0x88880000;
                p.r[2] = p.r[2] | 0x8889;
                p.op_mult(p.r[3], p.r[2]);
                p.r[6] = p.hi;
                p.r[2] = p.r[6].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 5) as u32;
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x0000001E), p.r[2] as u16);
                p.pc = 0x800F1D2C;
            }
            0x800F1D2C => {
                p.cycles += 10;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000020), p.r[2] as u16);
                p.w8(p.r[16].wrapping_add(0x00000006), 0u32 as u8);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800F1F48 } else { 0x800F1D54 };
                if b_taken { return; }
            }
            0x800F1D54 => {
                p.cycles += 2;
                p.r[31] = 0x800F1D5C;
                p.pc = 0x8015531C;
                return;
            }
            0x800F1D5C => {
                p.cycles += 9;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000022), p.r[3] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                p.pc = if b_taken { 0x800F1F88 } else { 0x800F1D80 };
                if b_taken { return; }
            }
            0x800F1D80 => {
                p.cycles += 2;
                p.pc = 0x800F1F8C;
                return;
            }
            0x800F1D88 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F1EF0 } else { 0x800F1D98 };
                if b_taken { return; }
            }
            0x800F1D98 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F1DB4 } else { 0x800F1DB0 };
            }
            0x800F1DB0 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800F1DB4;
            }
            0x800F1DB4 => {
                p.cycles += 6;
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = ((p.r[2] as i32) >> 1) as u32;
                p.r[2] = if (p.r[3] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x2;
                p.pc = if b_taken { 0x800F1DD0 } else { 0x800F1DCC };
            }
            0x800F1DCC => {
                p.cycles += 1;
                p.r[4] = p.r[3].wrapping_add(0u32);
                p.pc = 0x800F1DD0;
            }
            0x800F1DD0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F1E68 } else { 0x800F1DE0 };
                if b_taken { return; }
            }
            0x800F1DE0 => {
                p.cycles += 13;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x00000022), p.r[2] as u16);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F1F8C } else { 0x800F1E14 };
                if b_taken { return; }
            }
            0x800F1E14 => {
                p.cycles += 15;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w16(p.r[16].wrapping_add(0x0000001E), p.r[3] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F1E5C } else { 0x800F1E50 };
            }
            0x800F1E50 => {
                p.cycles += 3;
                p.w8(p.r[16].wrapping_add(0x00000006), 0u32 as u8);
                p.pc = 0x800F1F8C;
                return;
            }
            0x800F1E5C => {
                p.cycles += 3;
                p.w16(p.r[16].wrapping_add(0x0000001E), 0u32 as u16);
                p.pc = 0x800F1F88;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f1e68(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F1E68 => {
                p.cycles += 13;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x00000022), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000020)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F1F8C } else { 0x800F1E9C };
            }
            0x800F1E9C => {
                p.cycles += 15;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000020)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w16(p.r[16].wrapping_add(0x00000020), p.r[3] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000020)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < -2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800F1EE4 } else { 0x800F1ED8 };
            }
            0x800F1ED8 => {
                p.cycles += 3;
                p.w8(p.r[16].wrapping_add(0x00000006), p.r[2] as u8);
                p.pc = 0x800F1F8C;
            }
            0x800F1EE4 => {
                p.cycles += 3;
                p.w16(p.r[16].wrapping_add(0x0000001E), 0u32 as u16);
                p.pc = 0x800F1F88;
            }
            0x800F1EF0 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F1F8C } else { 0x800F1F00 };
            }
            0x800F1F00 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800F1F48 } else { 0x800F1F14 };
            }
            0x800F1F14 => {
                p.cycles += 2;
                p.r[31] = 0x800F1F1C;
                p.pc = 0x8015531C;
                return;
            }
            0x800F1F1C => {
                p.cycles += 9;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000022), p.r[3] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                p.pc = if b_taken { 0x800F1F88 } else { 0x800F1F40 };
            }
            0x800F1F40 => {
                p.cycles += 2;
                p.pc = 0x800F1F8C;
            }
            0x800F1F48 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F1F8C } else { 0x800F1F5C };
            }
            0x800F1F5C => {
                p.cycles += 2;
                p.r[31] = 0x800F1F64;
                p.pc = 0x8015531C;
                return;
            }
            0x800F1F64 => {
                p.cycles += 9;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000022), p.r[3] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800F1F8C } else { 0x800F1F88 };
            }
            0x800F1F88 => {
                p.cycles += 1;
                p.w16(p.r[16].wrapping_add(0x00000022), 0u32 as u16);
                p.pc = 0x800F1F8C;
            }
            0x800F1F8C => {
                p.cycles += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800F1FA8 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F1FF4 } else { 0x800F1FCC };
            }
            0x800F1FCC => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000012)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 61 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800F20B0 } else { 0x800F1FE8 };
                if b_taken { return; }
            }
            0x800F1FE8 => {
                p.cycles += 3;
                p.w8(p.r[16].wrapping_add(0x00000002), p.r[2] as u8);
                p.pc = 0x800F20B0;
                return;
            }
            0x800F1FF4 => {
                p.cycles += 2;
                p.r[31] = 0x800F1FFC;
                p.pc = 0x8015531C;
                return;
            }
            0x800F1FFC => {
                p.cycles += 10;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x0000001C)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000044));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F2028 } else { 0x800F2024 };
                if b_taken { return; }
            }
            0x800F2024 => {
                p.cycles += 1;
                p.on_break(0x800F2024);
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f2028(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F2028 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800F2040 } else { 0x800F2034 };
            }
            0x800F2034 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x800F2040 } else { 0x800F203C };
            }
            0x800F203C => {
                p.cycles += 1;
                p.on_break(0x800F203C);
                return;
            }
            0x800F2040 => {
                p.cycles += 5;
                p.r[3] = p.lo;
                                p.r[3] = if (p.r[17] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x800F2078 } else { 0x800F2054 };
            }
            0x800F2054 => {
                p.cycles += 3;
                p.r[5] = p.r[16].wrapping_add(0x0000003C);
                p.r[31] = 0x800F2060;
                p.r[6] = 0u32 | 0xC;
                p.pc = 0x80138878;
                return;
            }
            0x800F2060 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_add(0x00000010);
                p.r[31] = 0x800F2078;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x80111314;
                return;
            }
            0x800F2078 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x800F20B0 } else { 0x800F2088 };
            }
            0x800F2088 => {
                p.cycles += 3;
                p.r[5] = p.r[16].wrapping_add(0x0000003C);
                p.r[31] = 0x800F2094;
                p.r[6] = 0u32 | 0xC;
                p.pc = 0x80138878;
                return;
            }
            0x800F2094 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_add(0x00000010);
                p.r[31] = 0x800F20AC;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x80111314;
                return;
            }
            0x800F20AC => {
                p.cycles += 1;
                p.w8(p.r[16].wrapping_add(0x00000002), 0u32 as u8);
                p.pc = 0x800F20B0;
            }
            0x800F20B0 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800F20C8 => {
                p.cycles += 31;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = p.r[4].wrapping_add(0u32);
                p.r[2] = p.r[18] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0u32 | 0x7D00;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0xFFFF985C), p.r[3]);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFF99F8);
                p.r[3] = p.r[18] << 2;
                p.r[4] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[2].wrapping_add(0x0000008C);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[4].wrapping_add(0x00000000), 0u32);
                p.w32(p.r[3].wrapping_add(0x00000000), 0u32);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[3] = p.r8(p.r[1].wrapping_add(0xFFFFAF92)) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAFB5)) as u32;
                p.r[16] = p.r[3] & 0xFF;
                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[16] << 3;
                p.pc = if b_taken { 0x800F2188 } else { 0x800F2144 };
            }
            0x800F2144 => {
                p.cycles += 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.r[17] = p.r[2] << 2;
                p.pc = 0x800F214C;
            }
            0x800F214C => {
                p.cycles += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x0000041A)) as i16 as i32) as u32;
                                let b_taken = p.r[2] != p.r[18];
                p.pc = if b_taken { 0x800F216C } else { 0x800F2164 };
            }
            0x800F2164 => {
                p.cycles += 2;
                p.r[31] = 0x800F216C;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800F220C;
                return;
            }
            0x800F216C => {
                p.cycles += 7;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAFB5)) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[17] = p.r[17].wrapping_add(0x0000001C);
                p.pc = if b_taken { 0x800F214C } else { 0x800F2188 };
                if p.cycles >= p.next_event { return; }
            }
            0x800F2188 => {
                p.cycles += 2;
                p.r[31] = 0x800F2190;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800F2288;
                return;
            }
            0x800F2190 => {
                p.cycles += 5;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.w8(p.r[1].wrapping_add(0xFFFFAA3D), 0u32 as u8);
                p.r[31] = 0x800F21A4;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011CEDC;
                return;
            }
            0x800F21A4 => {
                p.cycles += 3;
                p.r[17] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[17] as i32) <= 0;
                p.pc = if b_taken { 0x800F21F0 } else { 0x800F21B0 };
                if b_taken { return; }
            }
            0x800F21B0 => {
                p.cycles += 2;
                p.r[31] = 0x800F21B8;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f21b8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F21B8 => {
                p.cycles += 7;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x000000C8)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[18];
                p.r[5] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800F21E0 } else { 0x800F21D4 };
            }
            0x800F21D4 => {
                p.cycles += 3;
                p.r[6] = 0u32 | 0x5;
                p.r[31] = 0x800F21E0;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x800E5FFC;
                return;
            }
            0x800F21E0 => {
                p.cycles += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[17] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F21B0 } else { 0x800F21F0 };
                if b_taken { return; }
            }
            0x800F21F0 => {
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
            0x800F220C => {
                p.cycles += 31;
                p.r[2] = p.r[4] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0u32 | 0x7D00;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x0000042C), p.r[3]);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x00000430), p.r[3]);
                p.r[3] = 0u32 | 0x7D00;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000424), p.r[3] as u16);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000426), p.r[3] as u16);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000428), p.r[3] as u16);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x0000042A), p.r[3] as u16);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x0000041E), 0u32 as u16);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x0000041C), 0u32 as u16);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800F2288 => {
                p.cycles += 10;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000AD8));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                let b_taken = (p.r[2] as i32) <= 0;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.pc = if b_taken { 0x800F22EC } else { 0x800F22B0 };
            }
            0x800F22B0 => {
                p.cycles += 1;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = 0x800F22B4;
            }
            0x800F22B4 => {
                p.cycles += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00001DFF)) as i8 as i32) as u32;
                                let b_taken = p.r[2] != p.r[18];
                p.pc = if b_taken { 0x800F22D4 } else { 0x800F22CC };
            }
            0x800F22CC => {
                p.cycles += 2;
                p.r[31] = 0x800F22D4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800F2308;
                return;
            }
            0x800F22D4 => {
                p.cycles += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000AD8));
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x800F22B4 } else { 0x800F22EC };
                if p.cycles >= p.next_event { return; }
            }
            0x800F22EC => {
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
            0x800F2308 => {
                p.cycles += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000AD8));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[12] = 0u32.wrapping_add(0u32);
                let b_taken = (p.r[2] as i32) <= 0;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.pc = if b_taken { 0x800F2408 } else { 0x800F2320 };
                if b_taken { return; }
            }
            0x800F2320 => {
                p.cycles += 6;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r[2].wrapping_add(0x00001DF2);
                p.r[13] = p.r[2].wrapping_add(0x00000002);
                p.r[9] = p.r[2].wrapping_add(0x0000000C);
                p.r[8] = 0u32.wrapping_add(0u32);
                p.r[10] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800F2338;
            }
            0x800F2338 => {
                p.cycles += 4;
                p.r[2] = (p.r8(p.r[9].wrapping_add(0x00000000)) as i8 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800F23E8 } else { 0x800F2348 };
                if b_taken { return; }
            }
            0x800F2348 => {
                p.cycles += 2;
                p.r[11] = p.r[8].wrapping_add(0u32);
                p.r[3] = p.r[7] << 1;
                p.pc = 0x800F2350;
            }
            0x800F2350 => {
                p.cycles += 7;
                p.r[2] = p.r[3].wrapping_add(p.r[10]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[4];
                p.pc = if b_taken { 0x800F23D4 } else { 0x800F236C };
                if b_taken { return; }
            }
            0x800F236C => {
                p.cycles += 7;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[8]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00001DFE)) as i8 as i32) as u32;
                                p.r[2] = if (p.r[7] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[7].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F23B4 } else { 0x800F2388 };
            }
            0x800F2388 => {
                p.cycles += 1;
                p.r[6] = p.r[3].wrapping_add(p.r[13]);
                p.pc = 0x800F238C;
            }
            0x800F238C => {
                p.cycles += 10;
                p.r[2] = p.r[6].wrapping_add(p.r[8]);
                p.r[3] = p.r16(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[10]);
                p.w16(p.r[2].wrapping_add(0x00000000), p.r[3] as u16);
                p.r[2] = (p.r8(p.r[9].wrapping_add(0x00000000)) as i8 as i32) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[6].wrapping_add(0x00000002);
                p.pc = if b_taken { 0x800F238C } else { 0x800F23B4 };
                if p.cycles >= p.next_event { return; }
            }
            0x800F23B4 => {
                p.cycles += 8;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[11]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00001DFE)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[11]);
                p.w8(p.r[1].wrapping_add(0x00001DFE), p.r[2] as u8);
                p.pc = 0x800F23D4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f23d4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F23D4 => {
                p.cycles += 5;
                p.r[2] = (p.r8(p.r[9].wrapping_add(0x00000000)) as i8 as i32) as u32;
                p.r[7] = p.r[7].wrapping_add(0x00000001);
                p.r[2] = if (p.r[7] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[7] << 1;
                p.pc = if b_taken { 0x800F2350 } else { 0x800F23E8 };
                if b_taken { return; }
            }
            0x800F23E8 => {
                p.cycles += 8;
                p.r[9] = p.r[9].wrapping_add(0x00000018);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000AD8));
                p.r[8] = p.r[8].wrapping_add(0x00000018);
                p.r[12] = p.r[12].wrapping_add(0x00000001);
                p.r[2] = if (p.r[12] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[10] = p.r[10].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x800F2338 } else { 0x800F2408 };
                if b_taken { return; }
            }
            0x800F2408 => {
                p.cycles += 2;
                p.r[31] = 0x800F2410;
                p.pc = 0x80101A04;
                return;
            }
            0x800F2410 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800F2420 => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.r[20] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[31] = 0x800F2448;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = 0x8011D0E0;
                return;
            }
            0x800F2448 => {
                p.cycles += 3;
                p.r[19] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[19] as i32) <= 0;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800F2518 } else { 0x800F2454 };
            }
            0x800F2454 => {
                p.cycles += 2;
                p.r[31] = 0x800F245C;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011D0EC;
                return;
            }
            0x800F245C => {
                p.cycles += 7;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000046A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[18];
                p.pc = if b_taken { 0x800F24E0 } else { 0x800F2478 };
            }
            0x800F2478 => {
                p.cycles += 13;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00001DFF)) as i8 as i32) as u32;
                                let b_taken = p.r[2] == p.r[18];
                p.pc = if b_taken { 0x800F24E0 } else { 0x800F24AC };
            }
            0x800F24AC => {
                p.cycles += 13;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000466)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00001DFF)) as i8 as i32) as u32;
                                let b_taken = p.r[2] != p.r[18];
                p.pc = if b_taken { 0x800F2508 } else { 0x800F24E0 };
            }
            0x800F24E0 => {
                p.cycles += 2;
                p.r[31] = 0x800F24E8;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800E971C;
                return;
            }
            0x800F24E8 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800F24F4;
                p.r[5] = p.r[20].wrapping_add(0u32);
                p.pc = 0x800F763C;
                return;
            }
            0x800F24F4 => {
                p.cycles += 2;
                p.r[31] = 0x800F24FC;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800E8DFC;
                return;
            }
            0x800F24FC => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800F2508;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800F6F6C;
                return;
            }
            0x800F2508 => {
                p.cycles += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F2454 } else { 0x800F2518 };
                if p.cycles >= p.next_event { return; }
            }
            0x800F2518 => {
                p.cycles += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800F253C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000018)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800F2568 } else { 0x800F254C };
            }
            0x800F254C => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000028)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] ^ p.r[5];
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800F2568;
            }
            0x800F2568 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000060)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F2594 } else { 0x800F2578 };
                if b_taken { return; }
            }
            0x800F2578 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000070)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[5];
                p.pc = if b_taken { 0x800F2594 } else { 0x800F2590 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f2590(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F2590 => {
                p.cycles += 1;
                p.r[3] = 0u32 | 0x1;
                p.pc = 0x800F2594;
            }
            0x800F2594 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x000000A8)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F25C0 } else { 0x800F25A4 };
            }
            0x800F25A4 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x000000B8)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[5];
                p.pc = if b_taken { 0x800F25C0 } else { 0x800F25BC };
            }
            0x800F25BC => {
                p.cycles += 1;
                p.r[3] = 0u32 | 0x1;
                p.pc = 0x800F25C0;
            }
            0x800F25C0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x000000F0)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F25EC } else { 0x800F25D0 };
            }
            0x800F25D0 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000100)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[5];
                p.pc = if b_taken { 0x800F25EC } else { 0x800F25E8 };
            }
            0x800F25E8 => {
                p.cycles += 1;
                p.r[3] = 0u32 | 0x1;
                p.pc = 0x800F25EC;
            }
            0x800F25EC => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x800F25F4 => {
                p.cycles += 11;
                p.r[10] = p.r[4].wrapping_add(0u32);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[10]);
                p.r[3] = p.r8(p.r[1].wrapping_add(0xFFFFAF92)) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[10]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAFB5)) as u32;
                p.r[8] = p.r[3] & 0xFF;
                p.r[2] = if (p.r[2] as i32) < (p.r[8] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[8] << 3;
                p.pc = if b_taken { 0x800F26D4 } else { 0x800F2620 };
            }
            0x800F2620 => {
                p.cycles += 12;
                p.r[2] = p.r[2].wrapping_sub(p.r[8]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r[3].wrapping_add(0x0000042A);
                p.r[7] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r[3].wrapping_add(0xFFFFFFFE);
                p.r[6] = p.r[2].wrapping_add(p.r[4]);
                p.r[4] = p.r[3].wrapping_add(0xFFFFFFFC);
                p.r[4] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFA);
                p.r[3] = p.r[2].wrapping_add(p.r[3]);
                p.r[9] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800F2650;
            }
            0x800F2650 => {
                p.cycles += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[9]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x0000041A)) as i16 as i32) as u32;
                                let b_taken = p.r[2] != p.r[10];
                p.pc = if b_taken { 0x800F26A8 } else { 0x800F2668 };
            }
            0x800F2668 => {
                p.cycles += 16;
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.w16(p.r[3].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.w16(p.r[4].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = p.r16(p.r[6].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.w16(p.r[6].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = p.r16(p.r[7].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.w16(p.r[7].wrapping_add(0x00000000), p.r[2] as u16);
                p.pc = 0x800F26A8;
            }
            0x800F26A8 => {
                p.cycles += 11;
                p.r[7] = p.r[7].wrapping_add(0x0000001C);
                p.r[6] = p.r[6].wrapping_add(0x0000001C);
                p.r[4] = p.r[4].wrapping_add(0x0000001C);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[10]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAFB5)) as u32;
                p.r[3] = p.r[3].wrapping_add(0x0000001C);
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[2] = if (p.r[2] as i32) < (p.r[8] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[9] = p.r[9].wrapping_add(0x0000001C);
                p.pc = if b_taken { 0x800F2650 } else { 0x800F26D4 };
                if p.cycles >= p.next_event { return; }
            }
            0x800F26D4 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800F26DC => {
                p.cycles += 10;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r8(p.r[1].wrapping_add(0xFFFFAF92)) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAFB5)) as u32;
                p.r[3] = p.r[3] & 0xFF;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3] << 3;
                p.pc = if b_taken { 0x800F2770 } else { 0x800F2704 };
            }
            0x800F2704 => {
                p.cycles += 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[6] = p.r[2] << 2;
                p.pc = 0x800F270C;
            }
            0x800F270C => {
                p.cycles += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x0000041A)) as i16 as i32) as u32;
                                let b_taken = p.r[2] != p.r[4];
                p.pc = if b_taken { 0x800F2754 } else { 0x800F2724 };
            }
            0x800F2724 => {
                p.cycles += 12;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.w16(p.r[1].wrapping_add(0x00000424), p.r[5] as u16);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.w16(p.r[1].wrapping_add(0x00000426), p.r[5] as u16);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.w16(p.r[1].wrapping_add(0x00000428), p.r[5] as u16);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.w16(p.r[1].wrapping_add(0x0000042A), p.r[5] as u16);
                p.pc = 0x800F2754;
            }
            0x800F2754 => {
                p.cycles += 7;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAFB5)) as u32;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[6] = p.r[6].wrapping_add(0x0000001C);
                p.pc = if b_taken { 0x800F270C } else { 0x800F2770 };
                if p.cycles >= p.next_event { return; }
            }
            0x800F2770 => {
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

pub fn f_800f2778(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F2778 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.r[22] = p.r[5].wrapping_add(0u32);
                p.r[2] = p.r[22] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = if b_taken { 0x800F27C4 } else { 0x800F27B0 };
            }
            0x800F27B0 => {
                p.cycles += 5;
                p.r[17] = p.r[19].wrapping_add(0x000006DC);
                p.r[20] = p.r[19].wrapping_add(0x0000014C);
                p.r[21] = p.r[19].wrapping_add(0x000005A4);
                p.r[23] = p.r[19].wrapping_add(0x0000009C);
                p.pc = 0x800F27EC;
            }
            0x800F27C4 => {
                p.cycles += 9;
                p.r[17] = p.r[19].wrapping_add(0x0000071C);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000576)) as u32;
                p.r[20] = p.r[19].wrapping_add(0x000004FC);
                p.r[21] = p.r[19].wrapping_add(0x000005E4);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 51 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[23] = p.r[19].wrapping_add(0x0000006C);
                p.pc = if b_taken { 0x800F27EC } else { 0x800F27E8 };
            }
            0x800F27E8 => {
                p.cycles += 1;
                p.w8(p.r[19].wrapping_add(0x0000007E), 0u32 as u8);
                p.pc = 0x800F27EC;
            }
            0x800F27EC => {
                p.cycles += 6;
                p.r[16] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[18] = 0x51EB0000;
                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                let b_taken = (p.r[16] as i32) >= 0;
                p.pc = if b_taken { 0x800F2808 } else { 0x800F2804 };
            }
            0x800F2804 => {
                p.cycles += 1;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                p.pc = 0x800F2808;
            }
            0x800F2808 => {
                p.cycles += 2;
                p.r[31] = 0x800F2810;
                p.r[18] = p.r[18] | 0x851F;
                p.pc = 0x8015531C;
                return;
            }
            0x800F2810 => {
                p.cycles += 18;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.op_mult(p.r[2], p.r[18]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[16] = if (p.r[16] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[16] == 0u32;
                p.pc = if b_taken { 0x800F28A0 } else { 0x800F2858 };
            }
            0x800F2858 => {
                p.cycles += 2;
                p.r[31] = 0x800F2860;
                p.pc = 0x8015531C;
                return;
            }
            0x800F2860 => {
                p.cycles += 16;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.op_mult(p.r[2], p.r[18]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[16] = p.r[3] << 5;
                p.pc = 0x800F28BC;
            }
            0x800F28A0 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F28BC } else { 0x800F28B8 };
            }
            0x800F28B8 => {
                p.cycles += 1;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                p.pc = 0x800F28BC;
            }
            0x800F28BC => {
                p.cycles += 2;
                p.r[31] = 0x800F28C4;
                p.pc = 0x8015531C;
                return;
            }
            0x800F28C4 => {
                p.cycles += 18;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[3] = p.r[4] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                p.pc = if b_taken { 0x800F2910 } else { 0x800F290C };
            }
            0x800F290C => {
                p.cycles += 1;
                p.on_break(0x800F290C);
                return;
            }
            0x800F2910 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800F2928 } else { 0x800F291C };
            }
            0x800F291C => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800F2928 } else { 0x800F2924 };
            }
            0x800F2924 => {
                p.cycles += 1;
                p.on_break(0x800F2924);
                return;
            }
            0x800F2928 => {
                p.cycles += 4;
                p.r[18] = p.lo;
                                let b_taken = (p.r[18] as i32) >= 0;
                p.pc = if b_taken { 0x800F2988 } else { 0x800F2938 };
                if b_taken { return; }
            }
            0x800F2938 => {
                p.cycles += 2;
                p.r[31] = 0x800F2940;
                p.pc = 0x8015531C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f2940(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F2940 => {
                p.cycles += 9;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[3] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = if (p.r[3] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800F29D4 } else { 0x800F2964 };
            }
            0x800F2964 => {
                p.cycles += 2;
                p.r[31] = 0x800F296C;
                p.pc = 0x8015531C;
                return;
            }
            0x800F296C => {
                p.cycles += 7;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[3] << 4;
                p.r[18] = p.r[3].wrapping_sub(p.r[2]);
                p.pc = 0x800F29D4;
            }
            0x800F2988 => {
                p.cycles += 2;
                p.r[31] = 0x800F2990;
                p.pc = 0x8015531C;
                return;
            }
            0x800F2990 => {
                p.cycles += 9;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[18] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F29D4 } else { 0x800F29B4 };
            }
            0x800F29B4 => {
                p.cycles += 2;
                p.r[31] = 0x800F29BC;
                p.pc = 0x8015531C;
                return;
            }
            0x800F29BC => {
                p.cycles += 6;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[3] << 4;
                p.r[18] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800F29D4;
            }
            0x800F29D4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[23].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F2A60 } else { 0x800F29E4 };
            }
            0x800F29E4 => {
                p.cycles += 2;
                p.r[31] = 0x800F29EC;
                p.pc = 0x80138888;
                return;
            }
            0x800F29EC => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800F2A00 } else { 0x800F29F8 };
            }
            0x800F29F8 => {
                p.cycles += 2;
                p.r[31] = 0x800F2A00;
                p.r[5] = p.r[17].wrapping_add(0x00000020);
                p.pc = 0x80112C90;
                return;
            }
            0x800F2A00 => {
                p.cycles += 2;
                p.r[31] = 0x800F2A08;
                p.pc = 0x80138888;
                return;
            }
            0x800F2A08 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[22] & 0xFF;
                p.pc = if b_taken { 0x800F2A24 } else { 0x800F2A14 };
            }
            0x800F2A14 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0x00000020);
                p.r[31] = 0x800F2A20;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80112528;
                return;
            }
            0x800F2A20 => {
                p.cycles += 1;
                p.r[2] = p.r[22] & 0xFF;
                p.pc = 0x800F2A24;
            }
            0x800F2A24 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x6;
                p.pc = if b_taken { 0x800F2A3C } else { 0x800F2A2C };
            }
            0x800F2A2C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000034)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F2A4C } else { 0x800F2A3C };
            }
            0x800F2A3C => {
                p.cycles += 4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x800F2A4C;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x800F2A4C => {
                p.cycles += 5;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = p.r[22] & 0xFF;
                p.r[6] = 0u32 | 0x4;
                p.r[31] = 0x800F2A60;
                p.r[7] = 0u32 | 0x1;
                p.pc = 0x800E5FFC;
                return;
            }
            0x800F2A60 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000012)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800F2AEC } else { 0x800F2A74 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f2a74(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F2A74 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[31] = 0x800F2A80;
                p.pc = 0x8013F260;
                return;
            }
            0x800F2A80 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F2A8C } else { 0x800F2A88 };
            }
            0x800F2A88 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800F2A8C;
            }
            0x800F2A8C => {
                p.cycles += 4;
                p.op_mult(p.r[2], p.r[18]);
                p.r[3] = p.lo;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800F2AA0 } else { 0x800F2A9C };
            }
            0x800F2A9C => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                p.pc = 0x800F2AA0;
            }
            0x800F2AA0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.r[2] = if (p.r[2] as i32) < 1706 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[18] = p.r[18].wrapping_add(p.r[3]);
                p.pc = if b_taken { 0x800F2AE0 } else { 0x800F2AB4 };
            }
            0x800F2AB4 => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[17].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[2] as i32) < 1706 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F2B50 } else { 0x800F2AD8 };
            }
            0x800F2AD8 => {
                p.cycles += 2;
                p.pc = 0x800F2B7C;
            }
            0x800F2AE0 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.pc = 0x800F2B78;
            }
            0x800F2AEC => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[31] = 0x800F2AF8;
                p.pc = 0x8013F260;
                return;
            }
            0x800F2AF8 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F2B04 } else { 0x800F2B00 };
            }
            0x800F2B00 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800F2B04;
            }
            0x800F2B04 => {
                p.cycles += 4;
                p.op_mult(p.r[2], p.r[18]);
                p.r[3] = p.lo;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800F2B18 } else { 0x800F2B14 };
            }
            0x800F2B14 => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                p.pc = 0x800F2B18;
            }
            0x800F2B18 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.r[2] = if (p.r[2] as i32) < 1707 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = p.r[18].wrapping_add(p.r[3]);
                p.pc = if b_taken { 0x800F2B6C } else { 0x800F2B2C };
            }
            0x800F2B2C => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                                p.r[2] = p.r[2].wrapping_sub(p.r[18]);
                p.w32(p.r[17].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[2] as i32) < 1707 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F2B7C } else { 0x800F2B50 };
            }
            0x800F2B50 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x00000020)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[20].wrapping_add(0x00000020), p.r[2] as u16);
                p.r[2] = p.r16(p.r[20].wrapping_add(0x00000020)) as u32;
                p.pc = 0x800F2B7C;
            }
            0x800F2B6C => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                                p.r[2] = p.r[2].wrapping_sub(p.r[18]);
                p.pc = 0x800F2B78;
            }
            0x800F2B78 => {
                p.cycles += 1;
                p.w32(p.r[17].wrapping_add(0x00000030), p.r[2]);
                p.pc = 0x800F2B7C;
            }
            0x800F2B7C => {
                p.cycles += 6;
                p.r[16] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[19] = 0x51EB0000;
                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                let b_taken = (p.r[16] as i32) >= 0;
                p.pc = if b_taken { 0x800F2B98 } else { 0x800F2B94 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f2b94(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F2B94 => {
                p.cycles += 1;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                p.pc = 0x800F2B98;
            }
            0x800F2B98 => {
                p.cycles += 2;
                p.r[31] = 0x800F2BA0;
                p.r[19] = p.r[19] | 0x851F;
                p.pc = 0x8015531C;
                return;
            }
            0x800F2BA0 => {
                p.cycles += 16;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.op_mult(p.r[3], p.r[19]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[16] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[16] != 0u32;
                p.pc = if b_taken { 0x800F2C60 } else { 0x800F2BE0 };
            }
            0x800F2BE0 => {
                p.cycles += 6;
                p.r[16] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                let b_taken = (p.r[16] as i32) >= 0;
                p.pc = if b_taken { 0x800F2BFC } else { 0x800F2BF8 };
            }
            0x800F2BF8 => {
                p.cycles += 1;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                p.pc = 0x800F2BFC;
            }
            0x800F2BFC => {
                p.cycles += 2;
                p.r[31] = 0x800F2C04;
                p.pc = 0x8015531C;
                return;
            }
            0x800F2C04 => {
                p.cycles += 18;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.op_mult(p.r[3], p.r[19]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[16] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[16] == 0u32;
                p.pc = if b_taken { 0x800F2CA8 } else { 0x800F2C4C };
            }
            0x800F2C4C => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x00000020)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800F2CA8 } else { 0x800F2C60 };
            }
            0x800F2C60 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = p.r[18] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F2C78 } else { 0x800F2C74 };
            }
            0x800F2C74 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800F2C78;
            }
            0x800F2C78 => {
                p.cycles += 2;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800F2C84 } else { 0x800F2C80 };
            }
            0x800F2C80 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800F2C84;
            }
            0x800F2C84 => {
                p.cycles += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800F2DC4 } else { 0x800F2C90 };
                if b_taken { return; }
            }
            0x800F2C90 => {
                p.cycles += 6;
                p.w8(p.r[23].wrapping_add(0x00000012), 0u32 as u8);
                p.w16(p.r[17].wrapping_add(0x00000012), 0u32 as u16);
                p.w32(p.r[17].wrapping_add(0x00000030), 0u32);
                p.w16(p.r[20].wrapping_add(0x00000020), 0u32 as u16);
                p.pc = 0x800F2DC4;
                return;
            }
            0x800F2CA8 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[31] = 0x800F2CB4;
                p.pc = 0x8013F260;
                return;
            }
            0x800F2CB4 => {
                p.cycles += 8;
                p.r[3] = p.r16(p.r[20].wrapping_add(0x00000048)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = p.lo;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800F2CD8 } else { 0x800F2CD4 };
            }
            0x800F2CD4 => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                p.pc = 0x800F2CD8;
            }
            0x800F2CD8 => {
                p.cycles += 20;
                p.r[2] = p.r32(p.r[21].wrapping_add(0x0000005C));
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[21].wrapping_add(0x0000005C), p.r[2]);
                p.r[2] = p.r32(p.r[21].wrapping_add(0x000000A4));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[21].wrapping_add(0x000000A4), p.r[2]);
                p.r[2] = p.r32(p.r[21].wrapping_add(0x000000EC));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[21].wrapping_add(0x000000EC), p.r[2]);
                p.r[2] = p.r32(p.r[21].wrapping_add(0x00000134));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[21].wrapping_add(0x00000134), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F2D8C } else { 0x800F2D28 };
                if b_taken { return; }
            }
            0x800F2D28 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800F2D64 } else { 0x800F2D3C };
                if b_taken { return; }
            }
            0x800F2D3C => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[20].wrapping_add(0x000000CC));
                p.r[3] = 0x55550000;
                p.r[3] = p.r[3] | 0x5556;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.pc = 0x800F2D88;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f2d64(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F2D64 => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[20].wrapping_add(0x000000CC));
                p.r[3] = 0x55550000;
                p.r[3] = p.r[3] | 0x5556;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.pc = 0x800F2D88;
            }
            0x800F2D88 => {
                p.cycles += 1;
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[3] as u16);
                p.pc = 0x800F2D8C;
            }
            0x800F2D8C => {
                p.cycles += 13;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[17].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[23].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[6] = 0u32 | 0x5F;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800F2DC0;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80156B8C;
                return;
            }
            0x800F2DC0 => {
                p.cycles += 1;
                p.w32(p.r[17].wrapping_add(0x00000034), p.r[2]);
                p.pc = 0x800F2DC4;
            }
            0x800F2DC4 => {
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
            0x800F2DF4 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[23]);
                p.r[23] = p.r[5].wrapping_add(0u32);
                p.r[2] = p.r[23] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = if b_taken { 0x800F2E40 } else { 0x800F2E2C };
            }
            0x800F2E2C => {
                p.cycles += 5;
                p.r[17] = p.r[19].wrapping_add(0x000006DC);
                p.r[20] = p.r[19].wrapping_add(0x0000014C);
                p.r[21] = p.r[19].wrapping_add(0x000005A4);
                p.r[22] = p.r[19].wrapping_add(0x0000009C);
                p.pc = 0x800F2E68;
            }
            0x800F2E40 => {
                p.cycles += 9;
                p.r[17] = p.r[19].wrapping_add(0x0000071C);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000576)) as u32;
                p.r[20] = p.r[19].wrapping_add(0x000004FC);
                p.r[21] = p.r[19].wrapping_add(0x000005E4);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 51 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[22] = p.r[19].wrapping_add(0x0000006C);
                p.pc = if b_taken { 0x800F2E68 } else { 0x800F2E64 };
            }
            0x800F2E64 => {
                p.cycles += 1;
                p.w8(p.r[19].wrapping_add(0x0000008C), 0u32 as u8);
                p.pc = 0x800F2E68;
            }
            0x800F2E68 => {
                p.cycles += 6;
                p.r[16] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[18] = 0x51EB0000;
                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                let b_taken = (p.r[16] as i32) >= 0;
                p.pc = if b_taken { 0x800F2E84 } else { 0x800F2E80 };
            }
            0x800F2E80 => {
                p.cycles += 1;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                p.pc = 0x800F2E84;
            }
            0x800F2E84 => {
                p.cycles += 2;
                p.r[31] = 0x800F2E8C;
                p.r[18] = p.r[18] | 0x851F;
                p.pc = 0x8015531C;
                return;
            }
            0x800F2E8C => {
                p.cycles += 18;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.op_mult(p.r[2], p.r[18]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[16] = if (p.r[16] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[16] == 0u32;
                p.pc = if b_taken { 0x800F2F1C } else { 0x800F2ED4 };
            }
            0x800F2ED4 => {
                p.cycles += 2;
                p.r[31] = 0x800F2EDC;
                p.pc = 0x8015531C;
                return;
            }
            0x800F2EDC => {
                p.cycles += 16;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.op_mult(p.r[2], p.r[18]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[16] = p.r[3] << 5;
                p.pc = 0x800F2F38;
            }
            0x800F2F1C => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F2F38 } else { 0x800F2F34 };
            }
            0x800F2F34 => {
                p.cycles += 1;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                p.pc = 0x800F2F38;
            }
            0x800F2F38 => {
                p.cycles += 2;
                p.r[31] = 0x800F2F40;
                p.pc = 0x8015531C;
                return;
            }
            0x800F2F40 => {
                p.cycles += 18;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[3] = p.r[4] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                p.pc = if b_taken { 0x800F2F8C } else { 0x800F2F88 };
                if b_taken { return; }
            }
            0x800F2F88 => {
                p.cycles += 1;
                p.on_break(0x800F2F88);
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f2f8c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F2F8C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800F2FA4 } else { 0x800F2F98 };
            }
            0x800F2F98 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800F2FA4 } else { 0x800F2FA0 };
            }
            0x800F2FA0 => {
                p.cycles += 1;
                p.on_break(0x800F2FA0);
                return;
            }
            0x800F2FA4 => {
                p.cycles += 4;
                p.r[18] = p.lo;
                                let b_taken = (p.r[18] as i32) >= 0;
                p.pc = if b_taken { 0x800F3004 } else { 0x800F2FB4 };
            }
            0x800F2FB4 => {
                p.cycles += 2;
                p.r[31] = 0x800F2FBC;
                p.pc = 0x8015531C;
                return;
            }
            0x800F2FBC => {
                p.cycles += 9;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[3] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = if (p.r[3] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800F3050 } else { 0x800F2FE0 };
            }
            0x800F2FE0 => {
                p.cycles += 2;
                p.r[31] = 0x800F2FE8;
                p.pc = 0x8015531C;
                return;
            }
            0x800F2FE8 => {
                p.cycles += 7;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[3] << 4;
                p.r[18] = p.r[3].wrapping_sub(p.r[2]);
                p.pc = 0x800F3050;
            }
            0x800F3004 => {
                p.cycles += 2;
                p.r[31] = 0x800F300C;
                p.pc = 0x8015531C;
                return;
            }
            0x800F300C => {
                p.cycles += 9;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[18] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F3050 } else { 0x800F3030 };
            }
            0x800F3030 => {
                p.cycles += 2;
                p.r[31] = 0x800F3038;
                p.pc = 0x8015531C;
                return;
            }
            0x800F3038 => {
                p.cycles += 6;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[3] << 4;
                p.r[18] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800F3050;
            }
            0x800F3050 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F30B0 } else { 0x800F3060 };
                if b_taken { return; }
            }
            0x800F3060 => {
                p.cycles += 2;
                p.r[31] = 0x800F3068;
                p.pc = 0x80138888;
                return;
            }
            0x800F3068 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800F307C } else { 0x800F3074 };
            }
            0x800F3074 => {
                p.cycles += 2;
                p.r[31] = 0x800F307C;
                p.r[5] = p.r[17].wrapping_add(0x00000020);
                p.pc = 0x80112C90;
                return;
            }
            0x800F307C => {
                p.cycles += 2;
                p.r[31] = 0x800F3084;
                p.pc = 0x80138888;
                return;
            }
            0x800F3084 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F30A0 } else { 0x800F3090 };
                if b_taken { return; }
            }
            0x800F3090 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0x00000020);
                p.r[31] = 0x800F309C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80112528;
                return;
            }
            0x800F309C => {
                p.cycles += 1;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x800F30A0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f30a0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F30A0 => {
                p.cycles += 4;
                p.r[5] = p.r[23] & 0xFF;
                p.r[6] = 0u32 | 0x4;
                p.r[31] = 0x800F30B0;
                p.r[7] = 0u32 | 0x1;
                p.pc = 0x800E5FFC;
                return;
            }
            0x800F30B0 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000002C));
                p.r[31] = 0x800F30BC;
                p.pc = 0x8013F260;
                return;
            }
            0x800F30BC => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F30C8 } else { 0x800F30C4 };
            }
            0x800F30C4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800F30C8;
            }
            0x800F30C8 => {
                p.cycles += 4;
                p.op_mult(p.r[2], p.r[18]);
                p.r[3] = p.lo;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800F30DC } else { 0x800F30D8 };
            }
            0x800F30D8 => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                p.pc = 0x800F30DC;
            }
            0x800F30DC => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000002C));
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.r[2] = if (p.r[2] as i32) < 1706 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[18] = p.r[18].wrapping_add(p.r[3]);
                p.pc = if b_taken { 0x800F3130 } else { 0x800F30F0 };
            }
            0x800F30F0 => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000002C));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[17].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000002C));
                                p.r[2] = if (p.r[2] as i32) < 1706 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F3140 } else { 0x800F3114 };
            }
            0x800F3114 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x00000020)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[20].wrapping_add(0x00000020), p.r[2] as u16);
                p.r[2] = p.r16(p.r[20].wrapping_add(0x00000020)) as u32;
                p.pc = 0x800F3140;
            }
            0x800F3130 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000002C));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[17].wrapping_add(0x0000002C), p.r[2]);
                p.pc = 0x800F3140;
            }
            0x800F3140 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000012)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800F31CC } else { 0x800F3154 };
                if b_taken { return; }
            }
            0x800F3154 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[31] = 0x800F3160;
                p.pc = 0x8013F260;
                return;
            }
            0x800F3160 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F316C } else { 0x800F3168 };
            }
            0x800F3168 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800F316C;
            }
            0x800F316C => {
                p.cycles += 4;
                p.op_mult(p.r[2], p.r[18]);
                p.r[3] = p.lo;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800F3180 } else { 0x800F317C };
            }
            0x800F317C => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                p.pc = 0x800F3180;
            }
            0x800F3180 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.r[2] = if (p.r[2] as i32) < 1706 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[18] = p.r[18].wrapping_add(p.r[3]);
                p.pc = if b_taken { 0x800F31C0 } else { 0x800F3194 };
            }
            0x800F3194 => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[17].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[2] as i32) < 1706 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F3230 } else { 0x800F31B8 };
                if b_taken { return; }
            }
            0x800F31B8 => {
                p.cycles += 2;
                p.pc = 0x800F325C;
                return;
            }
            0x800F31C0 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.pc = 0x800F3258;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f31cc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F31CC => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[31] = 0x800F31D8;
                p.pc = 0x8013F260;
                return;
            }
            0x800F31D8 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F31E4 } else { 0x800F31E0 };
            }
            0x800F31E0 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800F31E4;
            }
            0x800F31E4 => {
                p.cycles += 4;
                p.op_mult(p.r[2], p.r[18]);
                p.r[3] = p.lo;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800F31F8 } else { 0x800F31F4 };
            }
            0x800F31F4 => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                p.pc = 0x800F31F8;
            }
            0x800F31F8 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.r[2] = if (p.r[2] as i32) < 1707 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = p.r[18].wrapping_add(p.r[3]);
                p.pc = if b_taken { 0x800F324C } else { 0x800F320C };
            }
            0x800F320C => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                                p.r[2] = p.r[2].wrapping_sub(p.r[18]);
                p.w32(p.r[17].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[2] as i32) < 1707 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F325C } else { 0x800F3230 };
            }
            0x800F3230 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x00000020)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[20].wrapping_add(0x00000020), p.r[2] as u16);
                p.r[2] = p.r16(p.r[20].wrapping_add(0x00000020)) as u32;
                p.pc = 0x800F325C;
            }
            0x800F324C => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                                p.r[2] = p.r[2].wrapping_sub(p.r[18]);
                p.pc = 0x800F3258;
            }
            0x800F3258 => {
                p.cycles += 1;
                p.w32(p.r[17].wrapping_add(0x00000030), p.r[2]);
                p.pc = 0x800F325C;
            }
            0x800F325C => {
                p.cycles += 6;
                p.r[16] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[19] = 0x51EB0000;
                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                let b_taken = (p.r[16] as i32) >= 0;
                p.pc = if b_taken { 0x800F3278 } else { 0x800F3274 };
            }
            0x800F3274 => {
                p.cycles += 1;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                p.pc = 0x800F3278;
            }
            0x800F3278 => {
                p.cycles += 2;
                p.r[31] = 0x800F3280;
                p.r[19] = p.r[19] | 0x851F;
                p.pc = 0x8015531C;
                return;
            }
            0x800F3280 => {
                p.cycles += 16;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.op_mult(p.r[3], p.r[19]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[16] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[16] != 0u32;
                p.pc = if b_taken { 0x800F3340 } else { 0x800F32C0 };
            }
            0x800F32C0 => {
                p.cycles += 6;
                p.r[16] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                let b_taken = (p.r[16] as i32) >= 0;
                p.pc = if b_taken { 0x800F32DC } else { 0x800F32D8 };
            }
            0x800F32D8 => {
                p.cycles += 1;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                p.pc = 0x800F32DC;
            }
            0x800F32DC => {
                p.cycles += 2;
                p.r[31] = 0x800F32E4;
                p.pc = 0x8015531C;
                return;
            }
            0x800F32E4 => {
                p.cycles += 18;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.op_mult(p.r[3], p.r[19]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[16] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[16] == 0u32;
                p.pc = if b_taken { 0x800F3388 } else { 0x800F332C };
                if b_taken { return; }
            }
            0x800F332C => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x00000020)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800F3388 } else { 0x800F3340 };
                if b_taken { return; }
            }
            0x800F3340 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000002C));
                p.r[2] = p.r[18] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F3358 } else { 0x800F3354 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f3354(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F3354 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800F3358;
            }
            0x800F3358 => {
                p.cycles += 2;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800F3364 } else { 0x800F3360 };
            }
            0x800F3360 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800F3364;
            }
            0x800F3364 => {
                p.cycles += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800F34A4 } else { 0x800F3370 };
            }
            0x800F3370 => {
                p.cycles += 6;
                p.w8(p.r[22].wrapping_add(0x00000020), 0u32 as u8);
                p.w16(p.r[17].wrapping_add(0x00000012), 0u32 as u16);
                p.w32(p.r[17].wrapping_add(0x0000002C), 0u32);
                p.w16(p.r[20].wrapping_add(0x00000020), 0u32 as u16);
                p.pc = 0x800F34A4;
            }
            0x800F3388 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000002C));
                p.r[31] = 0x800F3394;
                p.pc = 0x8013F260;
                return;
            }
            0x800F3394 => {
                p.cycles += 8;
                p.r[3] = p.r16(p.r[20].wrapping_add(0x0000004A)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = p.lo;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800F33B8 } else { 0x800F33B4 };
            }
            0x800F33B4 => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                p.pc = 0x800F33B8;
            }
            0x800F33B8 => {
                p.cycles += 20;
                p.r[2] = p.r32(p.r[21].wrapping_add(0x0000005C));
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[21].wrapping_add(0x0000005C), p.r[2]);
                p.r[2] = p.r32(p.r[21].wrapping_add(0x000000A4));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[21].wrapping_add(0x000000A4), p.r[2]);
                p.r[2] = p.r32(p.r[21].wrapping_add(0x000000EC));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[21].wrapping_add(0x000000EC), p.r[2]);
                p.r[2] = p.r32(p.r[21].wrapping_add(0x00000134));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[21].wrapping_add(0x00000134), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F346C } else { 0x800F3408 };
            }
            0x800F3408 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800F3444 } else { 0x800F341C };
            }
            0x800F341C => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[20].wrapping_add(0x000000CC));
                p.r[3] = 0x55550000;
                p.r[3] = p.r[3] | 0x5556;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.pc = 0x800F3468;
            }
            0x800F3444 => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[20].wrapping_add(0x000000CC));
                p.r[3] = 0x55550000;
                p.r[3] = p.r[3] | 0x5556;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.pc = 0x800F3468;
            }
            0x800F3468 => {
                p.cycles += 1;
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[3] as u16);
                p.pc = 0x800F346C;
            }
            0x800F346C => {
                p.cycles += 13;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[17].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[22].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[6] = 0u32 | 0x5F;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800F34A0;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80156B8C;
                return;
            }
            0x800F34A0 => {
                p.cycles += 1;
                p.w32(p.r[17].wrapping_add(0x00000034), p.r[2]);
                p.pc = 0x800F34A4;
            }
            0x800F34A4 => {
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
            0x800F34D4 => {
                p.cycles += 48;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w16(p.r[4].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = 0u32 | 0xF;
                p.w8(p.r[4].wrapping_add(0x00000018), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000020), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000001B), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000001A), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000060), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000068), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000063), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000062), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x000000A8), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x000000B0), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x000000AB), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x000000AA), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x000000F0), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x000000F8), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x000000F3), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x000000F2), 0u32 as u8);
                p.w16(p.r[4].wrapping_add(0x0000003C), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000084), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000CC), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000114), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x0000003E), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000086), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000CE), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000116), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000028), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000070), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000B8), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000100), 0u32 as u16);
                p.w32(p.r[4].wrapping_add(0x0000005C), 0u32);
                p.w16(p.r[4].wrapping_add(0x0000002E), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000032), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000030), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x0000003A), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000036), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000040), p.r[2] as u16);
                p.w32(p.r[4].wrapping_add(0x000000A4), 0u32);
                p.w16(p.r[4].wrapping_add(0x00000076), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x0000007A), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000078), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000082), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x0000007E), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000088), p.r[2] as u16);
                p.w32(p.r[4].wrapping_add(0x000000EC), 0u32);
                p.w16(p.r[4].wrapping_add(0x000000BE), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000C2), 0u32 as u16);
                p.pc = 0x800F3594;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f3594(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F3594 => {
                p.cycles += 37;
                p.w16(p.r[4].wrapping_add(0x000000C0), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000CA), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000C6), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000D0), p.r[2] as u16);
                p.w32(p.r[4].wrapping_add(0x00000134), 0u32);
                p.w16(p.r[4].wrapping_add(0x00000106), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x0000010A), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000108), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000112), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x0000010E), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000118), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000022), 0u32 as u16);
                p.w8(p.r[4].wrapping_add(0x00000019), 0u32 as u8);
                p.w16(p.r[4].wrapping_add(0x00000044), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x0000002A), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x0000002C), 0u32 as u16);
                p.w32(p.r[4].wrapping_add(0x0000005C), 0u32);
                p.w16(p.r[4].wrapping_add(0x0000006A), 0u32 as u16);
                p.w8(p.r[4].wrapping_add(0x00000061), 0u32 as u8);
                p.w16(p.r[4].wrapping_add(0x0000008C), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000072), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000074), 0u32 as u16);
                p.w32(p.r[4].wrapping_add(0x000000A4), 0u32);
                p.w16(p.r[4].wrapping_add(0x000000B2), 0u32 as u16);
                p.w8(p.r[4].wrapping_add(0x000000A9), 0u32 as u8);
                p.w16(p.r[4].wrapping_add(0x000000D4), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000BA), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000BC), 0u32 as u16);
                p.w32(p.r[4].wrapping_add(0x000000EC), 0u32);
                p.w16(p.r[4].wrapping_add(0x000000FA), 0u32 as u16);
                p.w8(p.r[4].wrapping_add(0x000000F1), 0u32 as u8);
                p.w16(p.r[4].wrapping_add(0x0000011C), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000102), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000104), 0u32 as u16);
                p.w32(p.r[4].wrapping_add(0x00000134), 0u32);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800F3628 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w16(p.r[4].wrapping_add(0x00000028), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x00000070), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x000000B8), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x00000100), p.r[5] as u16);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0xFFFF985C));
                p.r[31] = 0x800F3660;
                p.pc = 0x800F3670;
                return;
            }
            0x800F3660 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800F3670 => {
                p.cycles += 42;
                p.w32(p.r[4].wrapping_add(0x0000005C), p.r[5]);
                p.w32(p.r[4].wrapping_add(0x000000A4), p.r[5]);
                p.w32(p.r[4].wrapping_add(0x000000EC), p.r[5]);
                p.w32(p.r[4].wrapping_add(0x00000134), p.r[5]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000005C));
                                p.w16(p.r[4].wrapping_add(0x00000034), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A4));
                                p.w16(p.r[4].wrapping_add(0x0000007C), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000EC));
                                p.w16(p.r[4].wrapping_add(0x000000C4), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000134));
                                p.w16(p.r[4].wrapping_add(0x0000010C), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000005C));
                                p.w16(p.r[4].wrapping_add(0x0000003C), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A4));
                                p.w16(p.r[4].wrapping_add(0x00000084), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000EC));
                                p.w16(p.r[4].wrapping_add(0x000000CC), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000134));
                                p.w16(p.r[4].wrapping_add(0x00000114), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000005C));
                                p.w16(p.r[4].wrapping_add(0x0000003E), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A4));
                                p.w16(p.r[4].wrapping_add(0x00000086), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000EC));
                                p.w16(p.r[4].wrapping_add(0x000000CE), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000134));
                                p.w16(p.r[4].wrapping_add(0x00000116), p.r[2] as u16);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800F3718 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[3] = 0x801B0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFAAC9);
                p.r[2] = p.r[4] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[31] = 0x800F3750;
                p.r[16] = p.r[16] & 0xFF;
                p.pc = 0x8015531C;
                return;
            }
            0x800F3750 => {
                p.cycles += 21;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.op_mult(p.r[16], p.r[3]);
                p.r[16] = p.lo;
                p.r[2] = 0x51EB0000;
                p.r[2] = p.r[2] | 0x851F;
                p.op_mult(p.r[16], p.r[2]);
                p.r[16] = ((p.r[16] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[2] = ((p.r[6] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.r[2] = p.r[2] << 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800F37A4 => {
                p.cycles += 4;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r[2].wrapping_add(0x00002B28);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800F37B4 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFA8);
                p.r[7] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.r[6] = p.r[6] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[31]);
                let b_taken = p.r[6] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[16]);
                p.pc = if b_taken { 0x800F3800 } else { 0x800F37D4 };
            }
            0x800F37D4 => {
                p.cycles += 11;
                p.r[2] = p.r8(p.r[7].wrapping_add(0x0000044A)) as u32;
                p.r[3] = p.r8(p.r[7].wrapping_add(0x0000044B)) as u32;
                p.r[4] = p.r8(p.r[7].wrapping_add(0x0000044C)) as u32;
                p.r[6] = p.r32(p.r[7].wrapping_add(0x0000049C));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x000004A0));
                p.r[8] = p.r32(p.r[7].wrapping_add(0x000004DC));
                p.r[9] = p.r32(p.r[7].wrapping_add(0x000004E0));
                p.r[10] = p.r32(p.r[7].wrapping_add(0x000004B4));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x000004B8));
                p.r[2] = p.r[2] & 0xFF;
                p.pc = 0x800F3828;
            }
            0x800F3800 => {
                p.cycles += 10;
                p.r[2] = p.r8(p.r[7].wrapping_add(0x0000044D)) as u32;
                p.r[3] = p.r8(p.r[7].wrapping_add(0x0000044E)) as u32;
                p.r[4] = p.r8(p.r[7].wrapping_add(0x0000044F)) as u32;
                p.r[6] = p.r32(p.r[7].wrapping_add(0x000004A4));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x000004A8));
                p.r[8] = p.r32(p.r[7].wrapping_add(0x000004E4));
                p.r[9] = p.r32(p.r[7].wrapping_add(0x000004E8));
                p.r[10] = p.r32(p.r[7].wrapping_add(0x000004BC));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x000004C0));
                p.r[2] = p.r[2] & 0xFF;
                p.pc = 0x800F3828;
            }
            0x800F3828 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[3] & 0xFF;
                p.pc = if b_taken { 0x800F3934 } else { 0x800F3830 };
                if b_taken { return; }
            }
            0x800F3830 => {
                p.cycles += 2;
                let b_taken = p.r[5] == 0u32;
                p.pc = if b_taken { 0x800F3898 } else { 0x800F3838 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

