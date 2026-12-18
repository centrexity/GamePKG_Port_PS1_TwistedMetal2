// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800DF940 {
        if v_pc >= 0x800DEF08 && v_pc <= 0x800DF064 { f_800def08(p); return; }
        if v_pc >= 0x800DF070 && v_pc <= 0x800DF17C { f_800df070(p); return; }
        if v_pc >= 0x800DF180 && v_pc <= 0x800DF248 { f_800df180(p); return; }
        if v_pc >= 0x800DF254 && v_pc <= 0x800DF32C { f_800df254(p); return; }
        if v_pc >= 0x800DF330 && v_pc <= 0x800DF4AC { f_800df330(p); return; }
        if v_pc >= 0x800DF4B4 && v_pc <= 0x800DF6BC { f_800df4b4(p); return; }
        if v_pc >= 0x800DF6C0 && v_pc <= 0x800DF7F0 { f_800df6c0(p); return; }
        if v_pc >= 0x800DF800 && v_pc <= 0x800DF92C { f_800df800(p); return; }
    } else {
        if v_pc >= 0x800DF940 && v_pc <= 0x800DFAEC { f_800df940(p); return; }
        if v_pc >= 0x800DFAF0 && v_pc <= 0x800DFC24 { f_800dfaf0(p); return; }
        if v_pc >= 0x800DFC30 && v_pc <= 0x800DFD50 { f_800dfc30(p); return; }
        if v_pc >= 0x800DFD60 && v_pc <= 0x800DFE74 { f_800dfd60(p); return; }
        if v_pc >= 0x800DFE80 && v_pc <= 0x800DFFBC { f_800dfe80(p); return; }
        if v_pc >= 0x800DFFC8 && v_pc <= 0x800E00E4 { f_800dffc8(p); return; }
        if v_pc >= 0x800E00F4 && v_pc <= 0x800E0294 { f_800e00f4(p); return; }
        if v_pc >= 0x800E02B8 && v_pc <= 0x800E03EC { f_800e02b8(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800def08(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DEF08 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x66;
                p.pc = 0x800DEFC0;
            }
            0x800DEF10 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x68;
                p.pc = 0x800DEFC0;
            }
            0x800DEF18 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x69;
                p.pc = 0x800DEFC0;
            }
            0x800DEF20 => {
                p.cycles += 4;
                p.w8(p.r[16].wrapping_add(0x000007CD), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x000000EA), p.r[2] as u8);
                p.pc = 0x800DEFCC;
            }
            0x800DEF30 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000007D5)) as u32;
                p.r[3] = 0u32 | 0x5;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = 0u32 | 0x1F;
                p.pc = if b_taken { 0x800DEFCC } else { 0x800DEF48 };
            }
            0x800DEF48 => {
                p.cycles += 2;
                p.r[31] = 0x800DEF50;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x800DEF50 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DEFCC } else { 0x800DEF5C };
            }
            0x800DEF5C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000007D1)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800DEFCC } else { 0x800DEF6C };
            }
            0x800DEF6C => {
                p.cycles += 8;
                p.w8(p.r[16].wrapping_add(0x000007D1), p.r[2] as u8);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000007E0)) as u32;
                p.r[4] = 0u32 | 0x1F;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_add(0x0000000A);
                p.w16(p.r[16].wrapping_add(0x000007E0), p.r[2] as u16);
                p.r[31] = 0x800DEF8C;
                p.pc = 0x800FBBC4;
                return;
            }
            0x800DEF8C => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x18;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x800DEFA0;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x800DEFA0 => {
                p.cycles += 2;
                p.pc = 0x800DEFCC;
            }
            0x800DEFA8 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x1E;
                p.r[31] = 0x800DEFB4;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x800DEFB4 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x6A;
                p.pc = if b_taken { 0x800DF32C } else { 0x800DEFC0 };
                if b_taken { return; }
            }
            0x800DEFC0 => {
                p.cycles += 3;
                p.w8(p.r[16].wrapping_add(0x000007D4), p.r[2] as u8);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[16].wrapping_add(0x000000EC), p.r[2] as u8);
                p.pc = 0x800DEFCC;
            }
            0x800DEFCC => {
                p.cycles += 4;
                p.w8(p.r[16].wrapping_add(0x000000F1), 0u32 as u8);
                p.w32(p.r[16].wrapping_add(0x000000F4), 0u32);
                p.r[4] = 0u32 | 0x1A;
                p.pc = 0x800DF330;
                return;
            }
            0x800DEFDC => {
                p.cycles += 12;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000007D6)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x000007EA)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = if (p.r[3] as i32) < 31 { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800DF034 } else { 0x800DF00C };
            }
            0x800DF00C => {
                p.cycles += 10;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000007D6)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x000007EA)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.pc = 0x800DF038;
            }
            0x800DF034 => {
                p.cycles += 1;
                p.r[3] = 0u32 | 0x1E;
                p.pc = 0x800DF038;
            }
            0x800DF038 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000001F0));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x000001F0), p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000186)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000001F0));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800DF070 } else { 0x800DF064 };
                if b_taken { return; }
            }
            0x800DF064 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000001F0));
                p.pc = 0x800DF080;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800df070(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DF070 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000186)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x800DF080;
            }
            0x800DF080 => {
                p.cycles += 3;
                p.w32(p.r[16].wrapping_add(0x000001F0), p.r[2]);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[3] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800DF08C;
            }
            0x800DF08C => {
                p.cycles += 5;
                p.w16(p.r[3].wrapping_add(0x000007D6), 0u32 as u16);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000002);
                p.pc = if b_taken { 0x800DF08C } else { 0x800DF0A0 };
                if p.cycles >= p.next_event { return; }
            }
            0x800DF0A0 => {
                p.cycles += 7;
                p.r[4] = 0u32 | 0x21;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.w16(p.r[16].wrapping_add(0x000007EA), 0u32 as u16);
                p.w8(p.r[16].wrapping_add(0x000000F1), 0u32 as u8);
                p.w32(p.r[16].wrapping_add(0x000000F4), 0u32);
                p.r[31] = 0x800DF0BC;
                p.pc = 0x800FBBC4;
                return;
            }
            0x800DF0BC => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x18;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800DF324;
                return;
            }
            0x800DF0D0 => {
                p.cycles += 3;
                p.r[17] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x800DF0DC;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x800DF0DC => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x20;
                p.pc = if b_taken { 0x800DF188 } else { 0x800DF0E8 };
                if b_taken { return; }
            }
            0x800DF0E8 => {
                p.cycles += 2;
                p.r[31] = 0x800DF0F0;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x800DF0F0 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x1F;
                p.pc = if b_taken { 0x800DF18C } else { 0x800DF0FC };
                if b_taken { return; }
            }
            0x800DF0FC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000001F4));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800DF148 } else { 0x800DF10C };
            }
            0x800DF10C => {
                p.cycles += 4;
                p.w32(p.r[16].wrapping_add(0x000001F4), 0u32);
                p.r[4] = 0u32 | 0x1F;
                p.r[31] = 0x800DF11C;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x800DF11C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x1F;
                p.pc = if b_taken { 0x800DF18C } else { 0x800DF128 };
                if b_taken { return; }
            }
            0x800DF128 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x1E;
                p.r[31] = 0x800DF134;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x800DF134 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x1F;
                p.pc = if b_taken { 0x800DF18C } else { 0x800DF140 };
                if b_taken { return; }
            }
            0x800DF140 => {
                p.cycles += 2;
                p.r[4] = 0u32 | 0x19;
                p.pc = 0x800DF180;
                return;
            }
            0x800DF148 => {
                p.cycles += 4;
                p.w32(p.r[16].wrapping_add(0x000001F4), p.r[2]);
                p.r[4] = 0u32 | 0x1F;
                p.r[31] = 0x800DF158;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x800DF158 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x1F;
                p.pc = if b_taken { 0x800DF18C } else { 0x800DF164 };
                if b_taken { return; }
            }
            0x800DF164 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x1E;
                p.r[31] = 0x800DF170;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x800DF170 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x1F;
                p.pc = if b_taken { 0x800DF18C } else { 0x800DF17C };
                if b_taken { return; }
            }
            0x800DF17C => {
                p.cycles += 1;
                p.r[4] = 0u32 | 0x1D;
                p.pc = 0x800DF180;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800df180(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DF180 => {
                p.cycles += 2;
                p.r[31] = 0x800DF188;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800FBBC4;
                return;
            }
            0x800DF188 => {
                p.cycles += 1;
                p.r[4] = 0u32 | 0x1F;
                p.pc = 0x800DF18C;
            }
            0x800DF18C => {
                p.cycles += 3;
                p.r[17] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x800DF198;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x800DF198 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x1E;
                p.pc = if b_taken { 0x800DF244 } else { 0x800DF1A4 };
            }
            0x800DF1A4 => {
                p.cycles += 2;
                p.r[31] = 0x800DF1AC;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x800DF1AC => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x1E;
                p.pc = if b_taken { 0x800DF248 } else { 0x800DF1B8 };
            }
            0x800DF1B8 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000007C8));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800DF204 } else { 0x800DF1C8 };
            }
            0x800DF1C8 => {
                p.cycles += 4;
                p.w32(p.r[16].wrapping_add(0x000007C8), 0u32);
                p.r[4] = 0u32 | 0x21;
                p.r[31] = 0x800DF1D8;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x800DF1D8 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x1E;
                p.pc = if b_taken { 0x800DF248 } else { 0x800DF1E4 };
            }
            0x800DF1E4 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x20;
                p.r[31] = 0x800DF1F0;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x800DF1F0 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x1E;
                p.pc = if b_taken { 0x800DF248 } else { 0x800DF1FC };
            }
            0x800DF1FC => {
                p.cycles += 2;
                p.pc = 0x800DF23C;
            }
            0x800DF204 => {
                p.cycles += 4;
                p.w32(p.r[16].wrapping_add(0x000007C8), p.r[2]);
                p.r[4] = 0u32 | 0x21;
                p.r[31] = 0x800DF214;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x800DF214 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x1E;
                p.pc = if b_taken { 0x800DF248 } else { 0x800DF220 };
            }
            0x800DF220 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x20;
                p.r[31] = 0x800DF22C;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x800DF22C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x1E;
                p.pc = if b_taken { 0x800DF248 } else { 0x800DF238 };
            }
            0x800DF238 => {
                p.cycles += 1;
                p.r[4] = 0u32 | 0x1A;
                p.pc = 0x800DF23C;
            }
            0x800DF23C => {
                p.cycles += 2;
                p.r[31] = 0x800DF244;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800FBBC4;
                return;
            }
            0x800DF244 => {
                p.cycles += 1;
                p.r[4] = 0u32 | 0x1E;
                p.pc = 0x800DF248;
            }
            0x800DF248 => {
                p.cycles += 3;
                p.r[17] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x800DF254;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800df254(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DF254 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x1F;
                p.pc = if b_taken { 0x800DF288 } else { 0x800DF260 };
            }
            0x800DF260 => {
                p.cycles += 2;
                p.r[31] = 0x800DF268;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x800DF268 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x21;
                p.pc = if b_taken { 0x800DF28C } else { 0x800DF274 };
            }
            0x800DF274 => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[16].wrapping_add(0x000007D0), p.r[2] as u8);
                p.r[4] = 0u32 | 0x18;
                p.r[31] = 0x800DF288;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800FBBC4;
                return;
            }
            0x800DF288 => {
                p.cycles += 1;
                p.r[4] = 0u32 | 0x21;
                p.pc = 0x800DF28C;
            }
            0x800DF28C => {
                p.cycles += 3;
                p.r[17] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x800DF298;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x800DF298 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x20;
                p.pc = if b_taken { 0x800DF30C } else { 0x800DF2A4 };
            }
            0x800DF2A4 => {
                p.cycles += 2;
                p.r[31] = 0x800DF2AC;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x800DF2AC => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x1F;
                p.pc = if b_taken { 0x800DF30C } else { 0x800DF2B8 };
            }
            0x800DF2B8 => {
                p.cycles += 2;
                p.r[31] = 0x800DF2C0;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x800DF2C0 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x1E;
                p.pc = if b_taken { 0x800DF30C } else { 0x800DF2CC };
            }
            0x800DF2CC => {
                p.cycles += 2;
                p.r[31] = 0x800DF2D4;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x800DF2D4 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DF30C } else { 0x800DF2E0 };
            }
            0x800DF2E0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000001F4));
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x1B;
                p.pc = if b_taken { 0x800DF304 } else { 0x800DF2F0 };
            }
            0x800DF2F0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000007C8));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DF304 } else { 0x800DF300 };
            }
            0x800DF300 => {
                p.cycles += 1;
                p.r[4] = 0u32 | 0x17;
                p.pc = 0x800DF304;
            }
            0x800DF304 => {
                p.cycles += 2;
                p.r[31] = 0x800DF30C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800FBBC4;
                return;
            }
            0x800DF30C => {
                p.cycles += 6;
                p.r[4] = 0u32 | 0x18;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x63;
                p.w8(p.r[16].wrapping_add(0x000000F1), 0u32 as u8);
                p.w32(p.r[16].wrapping_add(0x000000F4), 0u32);
                p.pc = 0x800DF324;
            }
            0x800DF324 => {
                p.cycles += 2;
                p.r[31] = 0x800DF32C;
                p.pc = 0x800D3334;
                return;
            }
            0x800DF32C => {
                p.cycles += 1;
                p.r[4] = 0u32 | 0x1A;
                p.pc = 0x800DF330;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800df330(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DF330 => {
                p.cycles += 1;
                p.r[17] = p.r[19].wrapping_add(0u32);
                p.pc = 0x800DF334;
            }
            0x800DF334 => {
                p.cycles += 2;
                p.r[31] = 0x800DF33C;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x800DF33C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x1B;
                p.pc = if b_taken { 0x800DF388 } else { 0x800DF348 };
            }
            0x800DF348 => {
                p.cycles += 2;
                p.r[31] = 0x800DF350;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x800DF350 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x16;
                p.pc = if b_taken { 0x800DF388 } else { 0x800DF35C };
            }
            0x800DF35C => {
                p.cycles += 2;
                p.r[31] = 0x800DF364;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x800DF364 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x17;
                p.pc = if b_taken { 0x800DF388 } else { 0x800DF370 };
            }
            0x800DF370 => {
                p.cycles += 2;
                p.r[31] = 0x800DF378;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x800DF378 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800DF388 } else { 0x800DF384 };
            }
            0x800DF384 => {
                p.cycles += 1;
                p.w8(p.r[16].wrapping_add(0x000000F0), p.r[2] as u8);
                p.pc = 0x800DF388;
            }
            0x800DF388 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000F1)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DF3CC } else { 0x800DF398 };
            }
            0x800DF398 => {
                p.cycles += 9;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000F2)) as u32;
                                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < 8 { 1 } else { 0 };
                p.w8(p.r[16].wrapping_add(0x000000F2), p.r[3] as u8);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DF3CC } else { 0x800DF3BC };
            }
            0x800DF3BC => {
                p.cycles += 4;
                p.w8(p.r[16].wrapping_add(0x000000F1), 0u32 as u8);
                p.w32(p.r[16].wrapping_add(0x000000F4), 0u32);
                p.w8(p.r[16].wrapping_add(0x000007CD), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x000000F2), 0u32 as u8);
                p.pc = 0x800DF3CC;
            }
            0x800DF3CC => {
                p.cycles += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800DF3EC => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = if b_taken { 0x800DF410 } else { 0x800DF404 };
            }
            0x800DF404 => {
                p.cycles += 3;
                p.r[16] = p.r[4].wrapping_add(0x000006DC);
                p.r[17] = p.r[4].wrapping_add(0x00000114);
                p.pc = 0x800DF418;
            }
            0x800DF410 => {
                p.cycles += 2;
                p.r[16] = p.r[4].wrapping_add(0x0000071C);
                p.r[17] = p.r[4].wrapping_add(0x0000009C);
                p.pc = 0x800DF418;
            }
            0x800DF418 => {
                p.cycles += 35;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000010)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x0000002C), p.r[3]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000012)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000030), p.r[3]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000014)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000034), p.r[3]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000044));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000038), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000003C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000048));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x0000003C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000040));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000004C));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000040), p.r[2]);
                p.r[31] = 0x800DF4A4;
                p.pc = 0x80156B1C;
                return;
            }
            0x800DF4A4 => {
                p.cycles += 2;
                p.r[31] = 0x800DF4AC;
                p.r[4] = p.r[16].wrapping_add(0x0000002C);
                p.pc = 0x8015686C;
                return;
            }
            0x800DF4AC => {
                p.cycles += 2;
                p.r[31] = 0x800DF4B4;
                p.r[4] = p.r[16].wrapping_add(0x00000038);
                p.pc = 0x8015686C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800df4b4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DF4B4 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                                p.w16(p.r[29].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000003C));
                                p.w16(p.r[29].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000040));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[5] = p.r[16].wrapping_add(0x00000090);
                p.r[31] = 0x800DF4E0;
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[2] as u16);
                p.pc = 0x801409D4;
                return;
            }
            0x800DF4E0 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                                p.w16(p.r[29].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.w16(p.r[29].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[5] = p.r[16].wrapping_add(0x00000050);
                p.r[31] = 0x800DF50C;
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[2] as u16);
                p.pc = 0x801409D4;
                return;
            }
            0x800DF50C => {
                p.cycles += 28;
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000010)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000030)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000001C)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000016)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000012)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000032)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[29].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000001E)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[29].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000018)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[5] = p.r[16].wrapping_add(0x00000070);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[31] = 0x800DF57C;
                p.w16(p.r[29].wrapping_add(0x00000012), p.r[2] as u16);
                p.pc = 0x801409D4;
                return;
            }
            0x800DF57C => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800DF594 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB8);
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[17]);
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[16]);
                p.pc = if b_taken { 0x800DF5BC } else { 0x800DF5B0 };
            }
            0x800DF5B0 => {
                p.cycles += 3;
                p.r[17] = p.r[4].wrapping_add(0x000006DC);
                p.r[18] = p.r[4].wrapping_add(0x0000014C);
                p.pc = 0x800DF5C4;
            }
            0x800DF5BC => {
                p.cycles += 2;
                p.r[17] = p.r[4].wrapping_add(0x0000071C);
                p.r[18] = p.r[4].wrapping_add(0x000004FC);
                p.pc = 0x800DF5C4;
            }
            0x800DF5C4 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000008)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DF5E0 } else { 0x800DF5DC };
            }
            0x800DF5DC => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x0000001F);
                p.pc = 0x800DF5E0;
            }
            0x800DF5E0 => {
                p.cycles += 8;
                p.r[2] = ((p.r[2] as i32) >> 5) as u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DF604 } else { 0x800DF600 };
            }
            0x800DF600 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x0000001F);
                p.pc = 0x800DF604;
            }
            0x800DF604 => {
                p.cycles += 8;
                p.r[2] = ((p.r[2] as i32) >> 5) as u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000C)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = p.r[17].wrapping_add(0x00000090);
                p.pc = if b_taken { 0x800DF628 } else { 0x800DF624 };
            }
            0x800DF624 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x0000001F);
                p.pc = 0x800DF628;
            }
            0x800DF628 => {
                p.cycles += 5;
                p.r[2] = ((p.r[2] as i32) >> 5) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = p.r[29].wrapping_add(0x00000020);
                p.r[31] = 0x800DF63C;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x80154118;
                return;
            }
            0x800DF63C => {
                p.cycles += 15;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000024), p.r[2]);
                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000048)) as u32;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[4] = p.r[29].wrapping_add(0x00000030);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DF67C } else { 0x800DF678 };
            }
            0x800DF678 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800DF67C;
            }
            0x800DF67C => {
                p.cycles += 8;
                p.r[3] = p.r[3] << 16;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = p.r[3] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[31] = 0x800DF69C;
                p.r[16] = p.r[2].wrapping_add(0x00000010);
                p.pc = 0x80156ABC;
                return;
            }
            0x800DF69C => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000030));
                                p.r[2] = if (p.r[5] as i32) < 1024 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.op_mult(p.r[16], p.r[5]);
                p.pc = if b_taken { 0x800DF6FC } else { 0x800DF6B0 };
                if b_taken { return; }
            }
            0x800DF6B0 => {
                p.cycles += 3;
                p.r[4] = p.lo;
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x800DF6C0 } else { 0x800DF6BC };
                if b_taken { return; }
            }
            0x800DF6BC => {
                p.cycles += 1;
                p.r[4] = p.r[4].wrapping_add(0x000003FF);
                p.pc = 0x800DF6C0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800df6c0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DF6C0 => {
                p.cycles += 11;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000042)) as u32;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000042)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[5]);
                p.r[4] = ((p.r[4] as i32) >> 10) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[2] = p.lo;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.pc = if b_taken { 0x800DF6F0 } else { 0x800DF6EC };
            }
            0x800DF6EC => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x000003FF);
                p.pc = 0x800DF6F0;
            }
            0x800DF6F0 => {
                p.cycles += 3;
                p.r[2] = ((p.r[2] as i32) >> 10) as u32;
                p.r[2] = p.r[3].wrapping_sub(p.r[2]);
                p.pc = 0x800DF740;
            }
            0x800DF6FC => {
                p.cycles += 5;
                p.r[3] = p.r[5].wrapping_add(0xFFFFFC00);
                p.op_mult(p.r[16], p.r[3]);
                p.r[4] = p.lo;
                let b_taken = (p.r[4] as i32) >= 0;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[3]);
                p.pc = if b_taken { 0x800DF714 } else { 0x800DF710 };
            }
            0x800DF710 => {
                p.cycles += 1;
                p.r[4] = p.r[4].wrapping_add(0x000003FF);
                p.pc = 0x800DF714;
            }
            0x800DF714 => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000046)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[4] as i32) >> 10) as u32;
                p.r[3] = p.lo;
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[4] = p.r[16].wrapping_sub(p.r[2]);
                p.pc = if b_taken { 0x800DF73C } else { 0x800DF738 };
            }
            0x800DF738 => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x000003FF);
                p.pc = 0x800DF73C;
            }
            0x800DF73C => {
                p.cycles += 1;
                p.r[2] = ((p.r[3] as i32) >> 10) as u32;
                p.pc = 0x800DF740;
            }
            0x800DF740 => {
                p.cycles += 12;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w32(p.r[17].wrapping_add(0x00000028), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[29] = p.r[29].wrapping_add(0x00000048);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800DF770 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000009D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DF7C8 } else { 0x800DF788 };
            }
            0x800DF788 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000239)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DF7B8 } else { 0x800DF798 };
            }
            0x800DF798 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x000000B5)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DF7B8 } else { 0x800DF7A8 };
            }
            0x800DF7A8 => {
                p.cycles += 2;
                p.r[31] = 0x800DF7B0;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x800DF7E0;
                return;
            }
            0x800DF7B0 => {
                p.cycles += 2;
                p.pc = 0x800DF7D0;
            }
            0x800DF7B8 => {
                p.cycles += 2;
                p.r[31] = 0x800DF7C0;
                p.pc = 0x800DFD14;
                return;
            }
            0x800DF7C0 => {
                p.cycles += 2;
                p.pc = 0x800DF7D0;
            }
            0x800DF7C8 => {
                p.cycles += 2;
                p.r[31] = 0x800DF7D0;
                p.pc = 0x800DF8A0;
                return;
            }
            0x800DF7D0 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800DF7E0 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[5] = p.r[5] & 0xFF;
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.pc = if b_taken { 0x800DF800 } else { 0x800DF7F0 };
                if b_taken { return; }
            }
            0x800DF7F0 => {
                p.cycles += 4;
                p.r[5] = p.r[4].wrapping_add(0x0000009C);
                p.r[6] = p.r[4].wrapping_add(0x000006DC);
                p.r[4] = p.r[4].wrapping_add(0x0000014C);
                p.pc = 0x800DF80C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800df800(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DF800 => {
                p.cycles += 3;
                p.r[5] = p.r[4].wrapping_add(0x0000006C);
                p.r[6] = p.r[4].wrapping_add(0x0000071C);
                p.r[4] = p.r[4].wrapping_add(0x000004FC);
                p.pc = 0x800DF80C;
            }
            0x800DF80C => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[6].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000B4));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DF828 } else { 0x800DF824 };
            }
            0x800DF824 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800DF828;
            }
            0x800DF828 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DF83C } else { 0x800DF834 };
            }
            0x800DF834 => {
                p.cycles += 2;
                p.r[31] = 0x800DF83C;
                p.r[4] = p.r[6].wrapping_add(0u32);
                p.pc = 0x800DF990;
                return;
            }
            0x800DF83C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800DF84C => {
                p.cycles += 3;
                p.r[5] = p.r[5] & 0xFF;
                let b_taken = p.r[5] == 0u32;
                p.r[2] = p.r[4].wrapping_add(0x0000009C);
                p.pc = if b_taken { 0x800DF860 } else { 0x800DF858 };
            }
            0x800DF858 => {
                p.cycles += 2;
                p.r[4] = p.r[4].wrapping_add(0x000006DC);
                p.pc = 0x800DF868;
            }
            0x800DF860 => {
                p.cycles += 2;
                p.r[2] = p.r[4].wrapping_add(0x0000006C);
                p.r[4] = p.r[4].wrapping_add(0x0000071C);
                p.pc = 0x800DF868;
            }
            0x800DF868 => {
                p.cycles += 14;
                p.w8(p.r[2].wrapping_add(0x00000001), 0u32 as u8);
                p.w16(p.r[4].wrapping_add(0x00000014), 0u32 as u16);
                p.w32(p.r[4].wrapping_add(0x0000004C), 0u32);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000002C));
                                p.w32(p.r[4].wrapping_add(0x00000038), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000030));
                                p.w32(p.r[4].wrapping_add(0x0000003C), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                                p.w32(p.r[4].wrapping_add(0x00000040), p.r[2]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800DF8A0 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000D6)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DF8E8 } else { 0x800DF8C0 };
            }
            0x800DF8C0 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000006E6)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000020C));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DF8DC } else { 0x800DF8D8 };
            }
            0x800DF8D8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800DF8DC;
            }
            0x800DF8DC => {
                p.cycles += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800DF964 } else { 0x800DF8E8 };
                if b_taken { return; }
            }
            0x800DF8E8 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000006E6)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000020C));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DF904 } else { 0x800DF900 };
            }
            0x800DF900 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800DF904;
            }
            0x800DF904 => {
                p.cycles += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800DF940 } else { 0x800DF910 };
                if b_taken { return; }
            }
            0x800DF910 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000006F0)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x000001B2)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DF92C } else { 0x800DF928 };
            }
            0x800DF928 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800DF92C;
            }
            0x800DF92C => {
                p.cycles += 5;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800DF964 } else { 0x800DF940 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800df940(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DF940 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000D6)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800DF964 } else { 0x800DF950 };
            }
            0x800DF950 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0x000006DC);
                p.r[31] = 0x800DF95C;
                p.r[5] = p.r[16].wrapping_add(0x0000009C);
                p.pc = 0x800DF990;
                return;
            }
            0x800DF95C => {
                p.cycles += 2;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800DF974;
            }
            0x800DF964 => {
                p.cycles += 3;
                p.w8(p.r[16].wrapping_add(0x0000009D), p.r[2] as u8);
                p.r[31] = 0x800DF970;
                p.r[4] = p.r[16].wrapping_add(0x000006DC);
                p.pc = 0x800DFDF0;
                return;
            }
            0x800DF970 => {
                p.cycles += 1;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800DF974;
            }
            0x800DF974 => {
                p.cycles += 2;
                p.r[31] = 0x800DF97C;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x800DFB28;
                return;
            }
            0x800DF97C => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800DF990 => {
                p.cycles += 7;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[5].wrapping_add(0x00000001), 0u32 as u8);
                p.w8(p.r[5].wrapping_add(0x00000019), p.r[2] as u8);
                p.r[2] = p.r8(p.r[5].wrapping_add(0x0000000C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DF9B8 } else { 0x800DF9AC };
            }
            0x800DF9AC => {
                p.cycles += 3;
                p.w32(p.r[4].wrapping_add(0x0000004C), 0u32);
                p.pc = 0x800DFA18;
            }
            0x800DF9B8 => {
                p.cycles += 24;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[4].wrapping_add(0x00000044), p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000012)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[4].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000014)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[4].wrapping_add(0x0000004C), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000002C));
                                p.w32(p.r[4].wrapping_add(0x00000038), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000030));
                                p.w32(p.r[4].wrapping_add(0x0000003C), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                                p.w32(p.r[4].wrapping_add(0x00000040), p.r[2]);
                p.pc = 0x800DFA18;
            }
            0x800DFA18 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800DFA20 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = if b_taken { 0x800DFA50 } else { 0x800DFA3C };
            }
            0x800DFA3C => {
                p.cycles += 5;
                p.r[17] = p.r[4].wrapping_add(0x000006DC);
                p.r[18] = p.r[4].wrapping_add(0x0000009C);
                p.r[4] = p.r8(p.r[4].wrapping_add(0x0000009D)) as u32;
                p.pc = 0x800DFA5C;
            }
            0x800DFA50 => {
                p.cycles += 3;
                p.r[17] = p.r[4].wrapping_add(0x0000071C);
                p.r[18] = p.r[4].wrapping_add(0x0000006C);
                p.r[4] = p.r8(p.r[4].wrapping_add(0x00000452)) as u32;
                p.pc = 0x800DFA5C;
            }
            0x800DFA5C => {
                p.cycles += 3;
                                let b_taken = p.r[4] == 0u32;
                p.pc = if b_taken { 0x800DFB08 } else { 0x800DFA68 };
                if b_taken { return; }
            }
            0x800DFA68 => {
                p.cycles += 5;
                p.r[16] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[16] = p.r[16] << 16;
                p.r[31] = 0x800DFA7C;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.pc = 0x8015531C;
                return;
            }
            0x800DFA7C => {
                p.cycles += 18;
                p.r[4] = 0x51EB0000;
                p.r[4] = p.r[4] | 0x851F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.op_mult(p.r[3], p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[2] = ((p.r[6] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DFB08 } else { 0x800DFAC4 };
                if b_taken { return; }
            }
            0x800DFAC4 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000040));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800DFADC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800DFADC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DFAF0 } else { 0x800DFAEC };
                if b_taken { return; }
            }
            0x800DFAEC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800DFAF0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dfaf0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DFAF0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 513 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800DFB08 } else { 0x800DFAFC };
            }
            0x800DFAFC => {
                p.cycles += 3;
                p.w8(p.r[18].wrapping_add(0x00000002), p.r[2] as u8);
                p.pc = 0x800DFB0C;
            }
            0x800DFB08 => {
                p.cycles += 1;
                p.w8(p.r[18].wrapping_add(0x00000002), 0u32 as u8);
                p.pc = 0x800DFB0C;
            }
            0x800DFB0C => {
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
            0x800DFB28 => {
                p.cycles += 3;
                p.r[5] = p.r[5] & 0xFF;
                let b_taken = p.r[5] == 0u32;
                p.pc = if b_taken { 0x800DFB78 } else { 0x800DFB34 };
            }
            0x800DFB34 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x000000D0)) as u32;
                p.r[7] = p.r[4].wrapping_add(0x0000014C);
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[4].wrapping_add(0x000006DC);
                p.pc = if b_taken { 0x800DFB54 } else { 0x800DFB44 };
            }
            0x800DFB44 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x000000D1)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DFB64 } else { 0x800DFB54 };
            }
            0x800DFB54 => {
                p.cycles += 4;
                p.r[3] = p.r16(p.r[4].wrapping_add(0x000001B0)) as u32;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x000001BA)) as u32;
                p.r[3] = p.r[3] << 16;
                p.pc = 0x800DFBA4;
            }
            0x800DFB64 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x000001B0)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x800DFBD0;
            }
            0x800DFB78 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000044)) as u32;
                p.r[7] = p.r[4].wrapping_add(0x000004FC);
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[4].wrapping_add(0x0000071C);
                p.pc = if b_taken { 0x800DFB98 } else { 0x800DFB88 };
            }
            0x800DFB88 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000045)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DFBC0 } else { 0x800DFB98 };
            }
            0x800DFB98 => {
                p.cycles += 3;
                p.r[3] = p.r16(p.r[4].wrapping_add(0x00000560)) as u32;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000056A)) as u32;
                p.r[3] = p.r[3] << 16;
                p.pc = 0x800DFBA4;
            }
            0x800DFBA4 => {
                p.cycles += 7;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[4] = p.lo;
                p.pc = 0x800DFBD0;
            }
            0x800DFBC0 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000560)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[4] = ((p.r[2] as i32) >> 15) as u32;
                p.pc = 0x800DFBD0;
            }
            0x800DFBD0 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DFBF8 } else { 0x800DFBEC };
            }
            0x800DFBEC => {
                p.cycles += 3;
                p.r[6] = p.r32(p.r[7].wrapping_add(0x000000B8));
                p.pc = 0x800DFC08;
            }
            0x800DFBF8 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[6] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x800DFC08;
            }
            0x800DFC08 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000C0));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DFC24 } else { 0x800DFC20 };
            }
            0x800DFC20 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800DFC24;
            }
            0x800DFC24 => {
                p.cycles += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800DFD0C } else { 0x800DFC30 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dfc30(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DFC30 => {
                p.cycles += 9;
                p.r[3] = p.r16(p.r[7].wrapping_add(0x00000070)) as u32;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = p.r[4].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DFC58 } else { 0x800DFC54 };
            }
            0x800DFC54 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800DFC58;
            }
            0x800DFC58 => {
                p.cycles += 7;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[6]);
                let b_taken = p.r[6] != 0u32;
                p.pc = if b_taken { 0x800DFC78 } else { 0x800DFC74 };
            }
            0x800DFC74 => {
                p.cycles += 1;
                p.on_break(0x800DFC74);
                return;
            }
            0x800DFC78 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[6] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800DFC90 } else { 0x800DFC84 };
            }
            0x800DFC84 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800DFC90 } else { 0x800DFC8C };
            }
            0x800DFC8C => {
                p.cycles += 1;
                p.on_break(0x800DFC8C);
                return;
            }
            0x800DFC90 => {
                p.cycles += 7;
                p.r[3] = p.lo;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DFCB0 } else { 0x800DFCAC };
            }
            0x800DFCAC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800DFCB0;
            }
            0x800DFCB0 => {
                p.cycles += 4;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DFD0C } else { 0x800DFCC0 };
            }
            0x800DFCC0 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800DFCE4 } else { 0x800DFCD4 };
            }
            0x800DFCD4 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000CC));
                p.r[2] = p.r16(p.r[5].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800DFD08;
            }
            0x800DFCE4 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DFD0C } else { 0x800DFCF8 };
            }
            0x800DFCF8 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000CC));
                p.r[2] = p.r16(p.r[5].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.pc = 0x800DFD08;
            }
            0x800DFD08 => {
                p.cycles += 1;
                p.w16(p.r[5].wrapping_add(0x0000000A), p.r[2] as u16);
                p.pc = 0x800DFD0C;
            }
            0x800DFD0C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800DFD14 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000005BD)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[17] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800DFD50 } else { 0x800DFD38 };
            }
            0x800DFD38 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000605)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DFD60 } else { 0x800DFD48 };
                if b_taken { return; }
            }
            0x800DFD48 => {
                p.cycles += 2;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = 0x800DFD78;
                return;
            }
            0x800DFD50 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000605)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17] & 0xFF;
                p.pc = if b_taken { 0x800DFD7C } else { 0x800DFD60 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dfd60(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DFD60 => {
                p.cycles += 2;
                p.r[31] = 0x800DFD68;
                p.pc = 0x80155370;
                return;
            }
            0x800DFD68 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17] & 0xFF;
                p.pc = if b_taken { 0x800DFD7C } else { 0x800DFD74 };
            }
            0x800DFD74 => {
                p.cycles += 1;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = 0x800DFD78;
            }
            0x800DFD78 => {
                p.cycles += 1;
                p.r[2] = p.r[17] & 0xFF;
                p.pc = 0x800DFD7C;
            }
            0x800DFD7C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DFDD8 } else { 0x800DFD84 };
            }
            0x800DFD84 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000D6)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800DFDA0 } else { 0x800DFD94 };
            }
            0x800DFD94 => {
                p.cycles += 3;
                p.w8(p.r[16].wrapping_add(0x0000009D), p.r[2] as u8);
                p.r[31] = 0x800DFDA0;
                p.r[4] = p.r[16].wrapping_add(0x000006DC);
                p.pc = 0x800DFDF0;
                return;
            }
            0x800DFDA0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000B8)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DFDC0 } else { 0x800DFDB0 };
            }
            0x800DFDB0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000A7)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800DFDD0 } else { 0x800DFDC0 };
            }
            0x800DFDC0 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800DFDCC;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x800DFDFC;
                return;
            }
            0x800DFDCC => {
                p.cycles += 1;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800DFDD0;
            }
            0x800DFDD0 => {
                p.cycles += 2;
                p.r[31] = 0x800DFDD8;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x800E0208;
                return;
            }
            0x800DFDD8 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800DFDF0 => {
                p.cycles += 3;
                p.w32(p.r[4].wrapping_add(0x0000004C), 0u32);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800DFDFC => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[22]);
                p.r[22] = p.r[5].wrapping_add(0u32);
                p.r[2] = p.r[22] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = if b_taken { 0x800DFE44 } else { 0x800DFE2C };
            }
            0x800DFE2C => {
                p.cycles += 6;
                p.r[20] = p.r[4].wrapping_add(0x0000014C);
                p.r[17] = p.r[4].wrapping_add(0x000006DC);
                p.r[19] = p.r[4].wrapping_add(0x0000009C);
                p.r[18] = p.r[4].wrapping_add(0x000000D0);
                p.r[21] = p.r[4].wrapping_add(0x00000234);
                p.pc = 0x800DFE58;
            }
            0x800DFE44 => {
                p.cycles += 5;
                p.r[20] = p.r[4].wrapping_add(0x000004FC);
                p.r[17] = p.r[4].wrapping_add(0x0000071C);
                p.r[19] = p.r[4].wrapping_add(0x0000006C);
                p.r[18] = p.r[4].wrapping_add(0x00000044);
                p.r[21] = p.r[4].wrapping_add(0x000000D8);
                p.pc = 0x800DFE58;
            }
            0x800DFE58 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[20].wrapping_add(0x000000B4));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DFE74 } else { 0x800DFE70 };
            }
            0x800DFE70 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800DFE74;
            }
            0x800DFE74 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E01D4 } else { 0x800DFE80 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dfe80(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DFE80 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000040));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800DFE98;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800DFE98 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DFEAC } else { 0x800DFEA8 };
            }
            0x800DFEA8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800DFEAC;
            }
            0x800DFEAC => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 1423 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DFF14 } else { 0x800DFEB8 };
            }
            0x800DFEB8 => {
                p.cycles += 5;
                p.r[16] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[16] = p.r[16] << 16;
                p.r[31] = 0x800DFECC;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.pc = 0x8015531C;
                return;
            }
            0x800DFECC => {
                p.cycles += 18;
                p.r[4] = 0x51EB0000;
                p.r[4] = p.r[4] | 0x851F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.op_mult(p.r[3], p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[2] = ((p.r[6] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E01DC } else { 0x800DFF14 };
                if b_taken { return; }
            }
            0x800DFF14 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800DFF4C } else { 0x800DFF24 };
            }
            0x800DFF24 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800DFF98 } else { 0x800DFF34 };
            }
            0x800DFF34 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000000F)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DFF88 } else { 0x800DFF44 };
            }
            0x800DFF44 => {
                p.cycles += 2;
                p.pc = 0x800DFF5C;
            }
            0x800DFF4C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DFF78 } else { 0x800DFF5C };
            }
            0x800DFF5C => {
                p.cycles += 2;
                p.r[31] = 0x800DFF64;
                p.pc = 0x8015531C;
                return;
            }
            0x800DFF64 => {
                p.cycles += 5;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[16] = p.r[3].wrapping_add(p.r[2]);
                p.pc = 0x800DFF98;
            }
            0x800DFF78 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000000F)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800DFF98 } else { 0x800DFF88 };
            }
            0x800DFF88 => {
                p.cycles += 2;
                p.r[31] = 0x800DFF90;
                p.pc = 0x8015531C;
                return;
            }
            0x800DFF90 => {
                p.cycles += 2;
                p.r[2] = p.r[2] << 16;
                p.r[16] = ((p.r[2] as i32) >> 15) as u32;
                p.pc = 0x800DFF98;
            }
            0x800DFF98 => {
                p.cycles += 2;
                let b_taken = (p.r[16] as i32) <= 0;
                p.pc = if b_taken { 0x800E002C } else { 0x800DFFA0 };
                if b_taken { return; }
            }
            0x800DFFA0 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[20].wrapping_add(0x000000C0));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DFFBC } else { 0x800DFFB8 };
            }
            0x800DFFB8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800DFFBC;
            }
            0x800DFFBC => {
                p.cycles += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800E0048 } else { 0x800DFFC8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dffc8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DFFC8 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[20].wrapping_add(0x000000C0));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DFFE4 } else { 0x800DFFE0 };
            }
            0x800DFFE0 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800DFFE4;
            }
            0x800DFFE4 => {
                p.cycles += 6;
                p.r[4] = p.r[3] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800E0010 } else { 0x800DFFFC };
            }
            0x800DFFFC => {
                p.cycles += 2;
                p.r[31] = 0x800E0004;
                p.pc = 0x8015531C;
                return;
            }
            0x800E0004 => {
                p.cycles += 3;
                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 15) as u32;
                p.pc = 0x800E0048;
            }
            0x800E0010 => {
                p.cycles += 2;
                p.r[31] = 0x800E0018;
                p.pc = 0x8015531C;
                return;
            }
            0x800E0018 => {
                p.cycles += 5;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.pc = 0x800E0048;
            }
            0x800E002C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000003)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800E0048 } else { 0x800E003C };
            }
            0x800E003C => {
                p.cycles += 2;
                p.r[31] = 0x800E0044;
                p.pc = 0x8015531C;
                return;
            }
            0x800E0044 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = 0x800E0048;
            }
            0x800E0048 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x00000003)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16] >> 31;
                p.pc = if b_taken { 0x800E006C } else { 0x800E0058 };
            }
            0x800E0058 => {
                p.cycles += 5;
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[16] = ((p.r[2] as i32) >> 1) as u32;
                p.r[2] = p.r[3] >> 31;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[2] as i32) >> 1) as u32;
                p.pc = 0x800E006C;
            }
            0x800E006C => {
                p.cycles += 15;
                p.r[4] = 0xB60B0000;
                p.r[4] = p.r[4] | 0x60B7;
                p.r[2] = p.r[3].wrapping_add(p.r[16]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[2] = p.r[2] << 12;
                p.op_mult(p.r[2], p.r[4]);
                p.r[4] = p.r8(p.r[18].wrapping_add(0x00000003)) as u32;
                p.r[6] = p.hi;
                p.r[3] = p.r[6].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 8) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                let b_taken = p.r[4] == 0u32;
                p.r[5] = p.r[3].wrapping_sub(p.r[2]);
                p.pc = if b_taken { 0x800E00B4 } else { 0x800E00A8 };
            }
            0x800E00A8 => {
                p.cycles += 3;
                p.r[2] = p.r[5] << 1;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.pc = 0x800E00C8;
            }
            0x800E00B4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000004)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[22] & 0xFF;
                p.pc = if b_taken { 0x800E00CC } else { 0x800E00C4 };
            }
            0x800E00C4 => {
                p.cycles += 1;
                p.r[5] = p.r[5] << 1;
                p.pc = 0x800E00C8;
            }
            0x800E00C8 => {
                p.cycles += 1;
                p.r[2] = p.r[22] & 0xFF;
                p.pc = 0x800E00CC;
            }
            0x800E00CC => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E010C } else { 0x800E00D4 };
                if b_taken { return; }
            }
            0x800E00D4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000001C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E010C } else { 0x800E00E4 };
                if b_taken { return; }
            }
            0x800E00E4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E010C } else { 0x800E00F4 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e00f4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E00F4 => {
                p.cycles += 2;
                p.r[31] = 0x800E00FC;
                p.pc = 0x8015531C;
                return;
            }
            0x800E00FC => {
                p.cycles += 4;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[5] = p.r[3].wrapping_add(p.r[2]);
                p.pc = 0x800E010C;
            }
            0x800E010C => {
                p.cycles += 16;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x0000007A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[5], p.r[2]);
                p.r[2] = p.lo;
                p.r[3] = 0x51EB0000;
                p.r[3] = p.r[3] | 0x851F;
                p.op_mult(p.r[2], p.r[3]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[3] = ((p.r[6] as i32) >> 6) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[4] as i32) <= 0;
                p.r[5] = p.r[5].wrapping_sub(p.r[3]);
                p.pc = if b_taken { 0x800E0194 } else { 0x800E014C };
            }
            0x800E014C => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000040));
                p.r[4] = p.r[17].wrapping_add(0x00000040);
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.w32(p.r[17].wrapping_add(0x00000040), p.r[2]);
                p.r[31] = 0x800E0164;
                p.pc = 0x80156ABC;
                return;
            }
            0x800E0164 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000040));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800E017C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800E017C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E01DC } else { 0x800E018C };
            }
            0x800E018C => {
                p.cycles += 2;
                p.pc = 0x800E01D4;
            }
            0x800E0194 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000040));
                p.r[4] = p.r[17].wrapping_add(0x00000040);
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                p.w32(p.r[17].wrapping_add(0x00000040), p.r[2]);
                p.r[31] = 0x800E01AC;
                p.pc = 0x80156ABC;
                return;
            }
            0x800E01AC => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000040));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800E01C4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800E01C4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E01DC } else { 0x800E01D4 };
            }
            0x800E01D4 => {
                p.cycles += 2;
                p.r[31] = 0x800E01DC;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x800DF990;
                return;
            }
            0x800E01DC => {
                p.cycles += 11;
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
                p.pc = j_tgt;
                return;
            }
            0x800E0208 => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = if b_taken { 0x800E0248 } else { 0x800E0230 };
            }
            0x800E0230 => {
                p.cycles += 6;
                p.r[21] = p.r[4].wrapping_add(0x0000009C);
                p.r[17] = p.r[4].wrapping_add(0x0000014C);
                p.r[19] = p.r[4].wrapping_add(0x000006DC);
                p.r[16] = p.r[4].wrapping_add(0x000000D0);
                p.r[20] = p.r[4].wrapping_add(0x000005A4);
                p.pc = 0x800E025C;
            }
            0x800E0248 => {
                p.cycles += 5;
                p.r[21] = p.r[4].wrapping_add(0x0000006C);
                p.r[17] = p.r[4].wrapping_add(0x000004FC);
                p.r[19] = p.r[4].wrapping_add(0x0000071C);
                p.r[16] = p.r[4].wrapping_add(0x00000044);
                p.r[20] = p.r[4].wrapping_add(0x000005E4);
                p.pc = 0x800E025C;
            }
            0x800E025C => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000040));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800E0274;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800E0274 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E0288 } else { 0x800E0284 };
            }
            0x800E0284 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800E0288;
            }
            0x800E0288 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 682 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[3] as i32) < 1024 { 1 } else { 0 };
                p.pc = if b_taken { 0x800E02B8 } else { 0x800E0294 };
                if b_taken { return; }
            }
            0x800E0294 => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000CC));
                p.r[3] = 0x55550000;
                p.r[3] = p.r[3] | 0x5556;
                p.r[2] = p.r[2] << 1;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[18] = p.r[6].wrapping_sub(p.r[2]);
                p.pc = 0x800E0354;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e02b8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E02B8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[3] as i32) < 1422 { 1 } else { 0 };
                p.pc = if b_taken { 0x800E02E4 } else { 0x800E02C0 };
            }
            0x800E02C0 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000CC));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[18] = ((p.r[2] as i32) >> 2) as u32;
                p.pc = if b_taken { 0x800E0354 } else { 0x800E02D8 };
            }
            0x800E02D8 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_add(0x00000003);
                p.r[18] = ((p.r[2] as i32) >> 2) as u32;
                p.pc = 0x800E0354;
            }
            0x800E02E4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E02F8 } else { 0x800E02EC };
            }
            0x800E02EC => {
                p.cycles += 3;
                p.r[18] = p.r32(p.r[17].wrapping_add(0x000000CC));
                p.pc = 0x800E0354;
            }
            0x800E02F8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000003)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E031C } else { 0x800E0308 };
            }
            0x800E0308 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000CC));
                                p.r[2] = p.r[3] << 1;
                p.r[18] = p.r[2].wrapping_add(p.r[3]);
                p.pc = 0x800E0354;
            }
            0x800E031C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x00000004)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E0338 } else { 0x800E032C };
            }
            0x800E032C => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000CC));
                p.r[18] = p.r[2] << 1;
                p.pc = 0x800E0354;
            }
            0x800E0338 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000CC));
                                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[3] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[18] = ((p.r[3] as i32) >> 1) as u32;
                p.pc = 0x800E0354;
            }
            0x800E0354 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E055C } else { 0x800E0364 };
                if b_taken { return; }
            }
            0x800E0364 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E055C } else { 0x800E0374 };
                if b_taken { return; }
            }
            0x800E0374 => {
                p.cycles += 2;
                p.r[31] = 0x800E037C;
                p.pc = 0x8015531C;
                return;
            }
            0x800E037C => {
                p.cycles += 9;
                p.r[3] = p.r16(p.r[20].wrapping_add(0x0000002C)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E03A4 } else { 0x800E03A0 };
            }
            0x800E03A0 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x0000001F);
                p.pc = 0x800E03A4;
            }
            0x800E03A4 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 5) as u32;
                p.r[2] = p.r[2] << 5;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800E055C } else { 0x800E03B4 };
                if b_taken { return; }
            }
            0x800E03B4 => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000CC));
                p.r[2] = p.r[2] << 1;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = p.lo;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E03E0 } else { 0x800E03DC };
            }
            0x800E03DC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800E03E0;
            }
            0x800E03E0 => {
                p.cycles += 3;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E03F0 } else { 0x800E03EC };
                if b_taken { return; }
            }
            0x800E03EC => {
                p.cycles += 1;
                p.on_break(0x800E03EC);
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

