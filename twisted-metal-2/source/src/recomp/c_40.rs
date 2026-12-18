// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8010DA98 {
        if v_pc >= 0x8010CDC0 && v_pc <= 0x8010D06C { f_8010cdc0(p); return; }
        if v_pc >= 0x8010D070 && v_pc <= 0x8010D284 { f_8010d070(p); return; }
        if v_pc >= 0x8010D290 && v_pc <= 0x8010D37C { f_8010d290(p); return; }
        if v_pc >= 0x8010D380 && v_pc <= 0x8010D528 { f_8010d380(p); return; }
        if v_pc >= 0x8010D544 && v_pc <= 0x8010D65C { f_8010d544(p); return; }
        if v_pc >= 0x8010D668 && v_pc <= 0x8010D7F4 { f_8010d668(p); return; }
        if v_pc >= 0x8010D808 && v_pc <= 0x8010D93C { f_8010d808(p); return; }
        if v_pc >= 0x8010D948 && v_pc <= 0x8010DA90 { f_8010d948(p); return; }
    } else {
        if v_pc >= 0x8010DA98 && v_pc <= 0x8010DD18 { f_8010da98(p); return; }
        if v_pc >= 0x8010DD30 && v_pc <= 0x8010DEF8 { f_8010dd30(p); return; }
        if v_pc >= 0x8010DEFC && v_pc <= 0x8010E01C { f_8010defc(p); return; }
        if v_pc >= 0x8010E040 && v_pc <= 0x8010E228 { f_8010e040(p); return; }
        if v_pc >= 0x8010E22C && v_pc <= 0x8010E318 { f_8010e22c(p); return; }
        if v_pc >= 0x8010E320 && v_pc <= 0x8010E540 { f_8010e320(p); return; }
        if v_pc >= 0x8010E544 && v_pc <= 0x8010E634 { f_8010e544(p); return; }
        if v_pc >= 0x8010E640 && v_pc <= 0x8010E744 { f_8010e640(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_8010cdc0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010CDC0 => {
                p.cycles += 38;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x0000489C));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x000048A0));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x000048A4));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000B0), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[5] = p.r[29].wrapping_add(0x00000030);
                p.r[6] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[30]);
                p.r[31] = 0x8010CE58;
                p.r[7] = p.r[4].wrapping_add(0x00000080);
                p.pc = 0x8014E66C;
                return;
            }
            0x8010CE58 => {
                p.cycles += 6;
                p.r[3] = p.r16(p.r[29].wrapping_add(0x00000052)) as u32;
                                p.r[2] = p.r[3].wrapping_add(0xFFFFFD65);
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3].wrapping_add(0xFFFFFE6F);
                p.pc = if b_taken { 0x8010CE7C } else { 0x8010CE70 };
            }
            0x8010CE70 => {
                p.cycles += 3;
                p.r[2] = if p.r[2] < 0x00000028 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010CE80 } else { 0x8010CE7C };
            }
            0x8010CE7C => {
                p.cycles += 1;
                p.w32(p.r[29].wrapping_add(0x00000034), 0u32);
                p.pc = 0x8010CE80;
            }
            0x8010CE80 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000034));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010D170 } else { 0x8010CE90 };
                if b_taken { return; }
            }
            0x8010CE90 => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x0000488A)) as i16 as i32) as u32;
                                p.r[2] = if (p.r[2] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010CF34 } else { 0x8010CEAC };
            }
            0x8010CEAC => {
                p.cycles += 6;
                p.r[4] = p.r16(p.r[29].wrapping_add(0x00000052)) as u32;
                                p.r[2] = p.r[4].wrapping_add(0xFFFFFE0C);
                p.r[2] = if p.r[2] < 0x00000015 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010CF34 } else { 0x8010CEC4 };
            }
            0x8010CEC4 => {
                p.cycles += 7;
                p.r[5] = (p.r16(p.r[29].wrapping_add(0x00000050)) as i16 as i32) as u32;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[6] = (p.r8(p.r[1].wrapping_add(0x00004888)) as i8 as i32) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x8010CEE0;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x80125118;
                return;
            }
            0x8010CEE0 => {
                p.cycles += 21;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.w16(p.r[1].wrapping_add(0x0000488C), 0u32 as u16);
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x000048B4));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(0x00000050);
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8010CF34;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x8011160C;
                return;
            }
            0x8010CF34 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000034));
                                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[29].wrapping_add(0x00000038);
                p.pc = if b_taken { 0x8010D170 } else { 0x8010CF44 };
                if b_taken { return; }
            }
            0x8010CF44 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[6] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.r[31] = 0x8010CF5C;
                p.r[6] = p.r[6].wrapping_add(0x000000A4);
                p.pc = 0x8010DB98;
                return;
            }
            0x8010CF5C => {
                p.cycles += 12;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x0000488E)) as u32;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000210));
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[9].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x0000488E)) as i16 as i32) as u32;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x8010CFC4 } else { 0x8010CF8C };
            }
            0x8010CF8C => {
                p.cycles += 14;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00004888)) as u32;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[6] = 0x80180000;
                p.r[6] = p.r[6].wrapping_add(0x00000AF4);
                p.r[2] = p.r[2] << 1;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.w8(p.r[1].wrapping_add(0x00004888), p.r[2] as u8);
                p.r[31] = 0x8010CFC4;
                p.r[5] = 0u32 | 0x64;
                p.pc = 0x80114C5C;
                return;
            }
            0x8010CFC4 => {
                p.cycles += 12;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[3] = p.r[3].wrapping_add(0x00000014);
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.op_mult(p.r[3], p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[3]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[4] = p.lo;
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x8010CFF8 } else { 0x8010CFF4 };
            }
            0x8010CFF4 => {
                p.cycles += 1;
                p.r[4] = p.r[4].wrapping_add(0x00000FFF);
                p.pc = 0x8010CFF8;
            }
            0x8010CFF8 => {
                p.cycles += 14;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x000000A8));
                p.r[3] = ((p.r[4] as i32) >> 12) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[5].wrapping_add(0x000000A8), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.op_mult(p.r[3], p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[3] = p.lo;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010D034 } else { 0x8010D030 };
            }
            0x8010D030 => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                p.pc = 0x8010D034;
            }
            0x8010D034 => {
                p.cycles += 14;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.op_mult(p.r[3], p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[3] = p.lo;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010D070 } else { 0x8010D06C };
                if b_taken { return; }
            }
            0x8010D06C => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                p.pc = 0x8010D070;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010d070(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010D070 => {
                p.cycles += 15;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B0));
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000B0), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x000001F8));
                p.r[6] = 0u32 | 0x1;
                p.r[9] = 0x80180000;
                p.r[9] = p.r[9].wrapping_add(0x000048A8);
                p.r[2] = p.r[19].wrapping_add(p.r[9]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[31] = 0x8010D0AC;
                p.r[7] = p.r[4].wrapping_add(0x00000080);
                p.pc = 0x8014E66C;
                return;
            }
            0x8010D0AC => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000052)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFD65);
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010D0C8 } else { 0x8010D0C4 };
            }
            0x8010D0C4 => {
                p.cycles += 1;
                p.w32(p.r[29].wrapping_add(0x00000034), 0u32);
                p.pc = 0x8010D0C8;
            }
            0x8010D0C8 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000034));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010D170 } else { 0x8010D0D8 };
            }
            0x8010D0D8 => {
                p.cycles += 38;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x0000489C));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x000048A0));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x000048A4));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000B0), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x000048B4));
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x000000A4)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.pc = 0x8010D170;
            }
            0x8010D170 => {
                p.cycles += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[31] = 0x8010D184;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x800EF340;
                return;
            }
            0x8010D184 => {
                p.cycles += 9;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000B0));
                p.r[5] = p.r[2].wrapping_add(0x00000010);
                p.r[3] = if (p.r[3] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x8010D1B4 } else { 0x8010D1A8 };
            }
            0x8010D1A8 => {
                p.cycles += 3;
                p.w32(p.r[4].wrapping_add(0x000000B0), p.r[5]);
                p.pc = 0x8010D1D4;
            }
            0x8010D1B4 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x000000B0));
                p.r[31] = 0x8010D1C0;
                p.r[6] = 0u32 | 0x46;
                p.pc = 0x80156C70;
                return;
            }
            0x8010D1C0 => {
                p.cycles += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x000048B4));
                                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.pc = 0x8010D1D4;
            }
            0x8010D1D4 => {
                p.cycles += 4;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000001D8));
                                let b_taken = (p.r[9] as i32) <= 0;
                p.r[20] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8010D4E8 } else { 0x8010D1E4 };
                if b_taken { return; }
            }
            0x8010D1E4 => {
                p.cycles += 2;
                p.r[18] = p.r[19].wrapping_add(0u32);
                p.r[21] = p.r[22].wrapping_add(0u32);
                p.pc = 0x8010D1EC;
            }
            0x8010D1EC => {
                p.cycles += 2;
                p.r[31] = 0x8010D1F4;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.pc = 0x8011CB50;
                return;
            }
            0x8010D1F4 => {
                p.cycles += 3;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x8010D200;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x8010D200 => {
                p.cycles += 5;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000001F0));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x8010D4D4 } else { 0x8010D214 };
                if b_taken { return; }
            }
            0x8010D214 => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x0000488A)) as i16 as i32) as u32;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000118));
                                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8010D24C } else { 0x8010D230 };
            }
            0x8010D230 => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x0000488C)) as i16 as i32) as u32;
                                p.r[2] = if (p.r[2] as i32) < 398 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010D4D4 } else { 0x8010D24C };
                if b_taken { return; }
            }
            0x8010D24C => {
                p.cycles += 13;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[7] = p.r32(p.r[1].wrapping_add(0x000048B4));
                                p.r[4] = p.r32(p.r[7].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000006FC));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000700));
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[6] = p.r32(p.r[17].wrapping_add(0x00000704));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x8010D284 } else { 0x8010D280 };
            }
            0x8010D280 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x8010D284;
            }
            0x8010D284 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010D294 } else { 0x8010D290 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010d290(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010D290 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010D294;
            }
            0x8010D294 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010D2A4 } else { 0x8010D2A0 };
            }
            0x8010D2A0 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010D2A4;
            }
            0x8010D2A4 => {
                p.cycles += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x8010D2E0 } else { 0x8010D2B0 };
            }
            0x8010D2B0 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000704));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010D2CC } else { 0x8010D2C8 };
            }
            0x8010D2C8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010D2CC;
            }
            0x8010D2CC => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010D398 } else { 0x8010D2D8 };
                if b_taken { return; }
            }
            0x8010D2D8 => {
                p.cycles += 2;
                p.pc = 0x8010D308;
            }
            0x8010D2E0 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000700));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010D2FC } else { 0x8010D2F8 };
            }
            0x8010D2F8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010D2FC;
            }
            0x8010D2FC => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010D398 } else { 0x8010D308 };
                if b_taken { return; }
            }
            0x8010D308 => {
                p.cycles += 11;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[6] = p.r32(p.r[1].wrapping_add(0x000048B4));
                                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000700));
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000704));
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010D338 } else { 0x8010D334 };
            }
            0x8010D334 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010D338;
            }
            0x8010D338 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010D348 } else { 0x8010D344 };
            }
            0x8010D344 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010D348;
            }
            0x8010D348 => {
                p.cycles += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x8010D364 } else { 0x8010D354 };
            }
            0x8010D354 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000704));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010D374;
            }
            0x8010D364 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000700));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010D374;
            }
            0x8010D374 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010D380 } else { 0x8010D37C };
                if b_taken { return; }
            }
            0x8010D37C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010D380;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010d380(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010D380 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 20 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010D3D4 } else { 0x8010D390 };
            }
            0x8010D390 => {
                p.cycles += 2;
                p.pc = 0x8010D4D4;
            }
            0x8010D398 => {
                p.cycles += 10;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000048B4));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000006FC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010D3C4 } else { 0x8010D3C0 };
            }
            0x8010D3C0 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010D3C4;
            }
            0x8010D3C4 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 20 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010D4D4 } else { 0x8010D3D4 };
            }
            0x8010D3D4 => {
                p.cycles += 21;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.w16(p.r[1].wrapping_add(0x0000488C), 0u32 as u16);
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x000048B4));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(0x00000050);
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8010D428;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x8011160C;
                return;
            }
            0x8010D428 => {
                p.cycles += 13;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[7] = (p.r8(p.r[1].wrapping_add(0x00004888)) as i8 as i32) as u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x0000488A)) as i16 as i32) as u32;
                                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000118));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8010D45C;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x800DC65C;
                return;
            }
            0x8010D45C => {
                p.cycles += 5;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x1;
                p.r[6] = 0u32 | 0x4;
                p.r[31] = 0x8010D470;
                p.r[7] = 0u32 | 0x1;
                p.pc = 0x800E5FFC;
                return;
            }
            0x8010D470 => {
                p.cycles += 9;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000710));
                p.r[2] = p.r16(p.r[2].wrapping_add(0x000000A4)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x000001B8);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x8010D494;
                p.w16(p.r[29].wrapping_add(0x000001B8), p.r[2] as u16);
                p.pc = 0x80156B1C;
                return;
            }
            0x8010D494 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[29].wrapping_add(0x000001B8)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFDFF);
                p.r[2] = if p.r[2] < 0x000003FF { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8010D4B0 } else { 0x8010D4AC };
            }
            0x8010D4AC => {
                p.cycles += 1;
                p.w8(p.r[17].wrapping_add(0x000000BA), p.r[2] as u8);
                p.pc = 0x8010D4B0;
            }
            0x8010D4B0 => {
                p.cycles += 4;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[16] = p.r[29].wrapping_add(0x00000020);
                p.r[31] = 0x8010D4C0;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8013FE04;
                return;
            }
            0x8010D4C0 => {
                p.cycles += 5;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x1;
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8010D4D4;
                p.r[7] = 0u32 | 0x320;
                p.pc = 0x800E5F24;
                return;
            }
            0x8010D4D4 => {
                p.cycles += 5;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000001D8));
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.r[2] = if (p.r[20] as i32) < (p.r[9] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010D1EC } else { 0x8010D4E8 };
                if b_taken { return; }
            }
            0x8010D4E8 => {
                p.cycles += 4;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000001E0));
                                let b_taken = (p.r[9] as i32) <= 0;
                p.r[20] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8010D808 } else { 0x8010D4F8 };
                if b_taken { return; }
            }
            0x8010D4F8 => {
                p.cycles += 2;
                p.r[18] = p.r[19].wrapping_add(0u32);
                p.r[21] = p.r[22].wrapping_add(0u32);
                p.pc = 0x8010D500;
            }
            0x8010D500 => {
                p.cycles += 2;
                p.r[31] = 0x8010D508;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.pc = 0x8011CB70;
                return;
            }
            0x8010D508 => {
                p.cycles += 3;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x8010D514;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.pc = 0x8011D0EC;
                return;
            }
            0x8010D514 => {
                p.cycles += 5;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000005A0));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x8010D7F4 } else { 0x8010D528 };
                if b_taken { return; }
            }
            0x8010D528 => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x0000488A)) as i16 as i32) as u32;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000118));
                                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8010D560 } else { 0x8010D544 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010d544(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010D544 => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x0000488C)) as i16 as i32) as u32;
                                p.r[2] = if (p.r[2] as i32) < 396 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010D7F4 } else { 0x8010D560 };
                if b_taken { return; }
            }
            0x8010D560 => {
                p.cycles += 13;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[7] = p.r32(p.r[1].wrapping_add(0x000048B4));
                                p.r[4] = p.r32(p.r[7].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000073C));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000740));
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[6] = p.r32(p.r[17].wrapping_add(0x00000744));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x8010D598 } else { 0x8010D594 };
            }
            0x8010D594 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x8010D598;
            }
            0x8010D598 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010D5A8 } else { 0x8010D5A4 };
            }
            0x8010D5A4 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010D5A8;
            }
            0x8010D5A8 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010D5B8 } else { 0x8010D5B4 };
            }
            0x8010D5B4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010D5B8;
            }
            0x8010D5B8 => {
                p.cycles += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x8010D5F4 } else { 0x8010D5C4 };
            }
            0x8010D5C4 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000744));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010D5E0 } else { 0x8010D5DC };
            }
            0x8010D5DC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010D5E0;
            }
            0x8010D5E0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010D6AC } else { 0x8010D5EC };
                if b_taken { return; }
            }
            0x8010D5EC => {
                p.cycles += 2;
                p.pc = 0x8010D61C;
            }
            0x8010D5F4 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000740));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010D610 } else { 0x8010D60C };
            }
            0x8010D60C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010D610;
            }
            0x8010D610 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010D6AC } else { 0x8010D61C };
                if b_taken { return; }
            }
            0x8010D61C => {
                p.cycles += 11;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[6] = p.r32(p.r[1].wrapping_add(0x000048B4));
                                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000740));
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000744));
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010D64C } else { 0x8010D648 };
            }
            0x8010D648 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010D64C;
            }
            0x8010D64C => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010D65C } else { 0x8010D658 };
            }
            0x8010D658 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010D65C;
            }
            0x8010D65C => {
                p.cycles += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x8010D678 } else { 0x8010D668 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010d668(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010D668 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000744));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010D688;
            }
            0x8010D678 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000740));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010D688;
            }
            0x8010D688 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010D694 } else { 0x8010D690 };
            }
            0x8010D690 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010D694;
            }
            0x8010D694 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 20 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010D6E8 } else { 0x8010D6A4 };
            }
            0x8010D6A4 => {
                p.cycles += 2;
                p.pc = 0x8010D7F4;
            }
            0x8010D6AC => {
                p.cycles += 10;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000048B4));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000073C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010D6D8 } else { 0x8010D6D4 };
            }
            0x8010D6D4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010D6D8;
            }
            0x8010D6D8 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 20 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010D7F4 } else { 0x8010D6E8 };
            }
            0x8010D6E8 => {
                p.cycles += 21;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.w16(p.r[1].wrapping_add(0x0000488C), 0u32 as u16);
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x000048B4));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(0x00000050);
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8010D73C;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x8011160C;
                return;
            }
            0x8010D73C => {
                p.cycles += 13;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[7] = (p.r8(p.r[1].wrapping_add(0x00004888)) as i8 as i32) as u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x0000488A)) as i16 as i32) as u32;
                                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000118));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8010D770;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x800DC65C;
                return;
            }
            0x8010D770 => {
                p.cycles += 5;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x4;
                p.r[31] = 0x8010D784;
                p.r[7] = 0u32 | 0x1;
                p.pc = 0x800E5FFC;
                return;
            }
            0x8010D784 => {
                p.cycles += 9;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000750));
                p.r[2] = p.r16(p.r[2].wrapping_add(0x000000A4)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x000001B8);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x8010D7A8;
                p.w16(p.r[29].wrapping_add(0x000001B8), p.r[2] as u16);
                p.pc = 0x80156B1C;
                return;
            }
            0x8010D7A8 => {
                p.cycles += 4;
                p.r[2] = (p.r16(p.r[29].wrapping_add(0x000001B8)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010D7BC } else { 0x8010D7B8 };
            }
            0x8010D7B8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010D7BC;
            }
            0x8010D7BC => {
                p.cycles += 4;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFDFF);
                p.r[2] = if p.r[2] < 0x000003FF { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8010D7D0 } else { 0x8010D7CC };
            }
            0x8010D7CC => {
                p.cycles += 1;
                p.w8(p.r[17].wrapping_add(0x0000008A), p.r[2] as u8);
                p.pc = 0x8010D7D0;
            }
            0x8010D7D0 => {
                p.cycles += 4;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[16] = p.r[29].wrapping_add(0x00000020);
                p.r[31] = 0x8010D7E0;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8013FE04;
                return;
            }
            0x8010D7E0 => {
                p.cycles += 5;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8010D7F4;
                p.r[7] = 0u32 | 0x320;
                p.pc = 0x800E5F24;
                return;
            }
            0x8010D7F4 => {
                p.cycles += 5;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000001E0));
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.r[2] = if (p.r[20] as i32) < (p.r[9] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010D500 } else { 0x8010D808 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010d808(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010D808 => {
                p.cycles += 2;
                p.r[31] = 0x8010D810;
                p.r[20] = 0u32.wrapping_add(0u32);
                p.pc = 0x80126454;
                return;
            }
            0x8010D810 => {
                p.cycles += 2;
                p.r[17] = p.r[19].wrapping_add(0u32);
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8010D818;
            }
            0x8010D818 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x8010D9E0 } else { 0x8010D830 };
                if b_taken { return; }
            }
            0x8010D830 => {
                p.cycles += 21;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFF0FC);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.w32(p.r[29].wrapping_add(0x000001C0), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x000001C4), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x000001C8), p.r[4]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[7] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[8] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[8].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[5] = p.r32(p.r[8].wrapping_add(0x000000AC));
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[6] = p.r32(p.r[8].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x8010D888 } else { 0x8010D884 };
            }
            0x8010D884 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x8010D888;
            }
            0x8010D888 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010D898 } else { 0x8010D894 };
            }
            0x8010D894 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010D898;
            }
            0x8010D898 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010D8A8 } else { 0x8010D8A4 };
            }
            0x8010D8A4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010D8A8;
            }
            0x8010D8A8 => {
                p.cycles += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x8010D8E4 } else { 0x8010D8B4 };
            }
            0x8010D8B4 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010D8D0 } else { 0x8010D8CC };
            }
            0x8010D8CC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010D8D0;
            }
            0x8010D8D0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010D99C } else { 0x8010D8DC };
                if b_taken { return; }
            }
            0x8010D8DC => {
                p.cycles += 2;
                p.pc = 0x8010D90C;
            }
            0x8010D8E4 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010D900 } else { 0x8010D8FC };
            }
            0x8010D8FC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010D900;
            }
            0x8010D900 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010D99C } else { 0x8010D90C };
                if b_taken { return; }
            }
            0x8010D90C => {
                p.cycles += 11;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[6] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[7] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010D93C } else { 0x8010D938 };
            }
            0x8010D938 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010D93C;
            }
            0x8010D93C => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010D94C } else { 0x8010D948 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010d948(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010D948 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010D94C;
            }
            0x8010D94C => {
                p.cycles += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x8010D968 } else { 0x8010D958 };
            }
            0x8010D958 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010D978;
            }
            0x8010D968 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010D978;
            }
            0x8010D978 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010D984 } else { 0x8010D980 };
            }
            0x8010D980 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010D984;
            }
            0x8010D984 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.pc = if b_taken { 0x8010D9D8 } else { 0x8010D994 };
            }
            0x8010D994 => {
                p.cycles += 2;
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.pc = 0x8010D9E4;
            }
            0x8010D99C => {
                p.cycles += 10;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[3].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010D9C8 } else { 0x8010D9C4 };
            }
            0x8010D9C4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010D9C8;
            }
            0x8010D9C8 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.pc = if b_taken { 0x8010D9E0 } else { 0x8010D9D8 };
            }
            0x8010D9D8 => {
                p.cycles += 2;
                p.r[31] = 0x8010D9E0;
                p.r[5] = p.r[29].wrapping_add(0x000001C0);
                p.pc = 0x80127228;
                return;
            }
            0x8010D9E0 => {
                p.cycles += 1;
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.pc = 0x8010D9E4;
            }
            0x8010D9E4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[20] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x0000003C);
                p.pc = if b_taken { 0x8010D818 } else { 0x8010D9F0 };
                if b_taken { return; }
            }
            0x8010D9F0 => {
                p.cycles += 4;
                p.r[3] = (p.r16(p.r[23].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[2] = 0u32 | 0x64;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x8010DA1C } else { 0x8010DA00 };
            }
            0x8010DA00 => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[6] = 0x80180000;
                p.r[6] = p.r[6].wrapping_add(0x00000AF4);
                p.r[31] = 0x8010DA1C;
                p.r[5] = 0u32 | 0x64;
                p.pc = 0x80114C5C;
                return;
            }
            0x8010DA1C => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x0000488C)) as i16 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010DA98 } else { 0x8010DA34 };
                if b_taken { return; }
            }
            0x8010DA34 => {
                p.cycles += 8;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x000048B4));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010DB08 } else { 0x8010DA54 };
                if b_taken { return; }
            }
            0x8010DA54 => {
                p.cycles += 15;
                p.w32(p.r[3].wrapping_add(0x00000008), 0u32);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000048B4));
                                p.r[3] = p.r32(p.r[2].wrapping_add(0x000000B0));
                                p.r[3] = p.r[3].wrapping_add(0x00000050);
                p.w32(p.r[2].wrapping_add(0x000000B0), p.r[3]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8010DA90;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x8011160C;
                return;
            }
            0x8010DA90 => {
                p.cycles += 2;
                p.pc = 0x8010DB08;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010da98(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010DA98 => {
                p.cycles += 2;
                p.r[31] = 0x8010DAA0;
                p.pc = 0x800D1C18;
                return;
            }
            0x8010DAA0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8010DAC4 } else { 0x8010DAA8 };
            }
            0x8010DAA8 => {
                p.cycles += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[31] = 0x8010DABC;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x800D3550;
                return;
            }
            0x8010DABC => {
                p.cycles += 2;
                p.pc = 0x8010DAD8;
            }
            0x8010DAC4 => {
                p.cycles += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[31] = 0x8010DAD8;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x800D3570;
                return;
            }
            0x8010DAD8 => {
                p.cycles += 2;
                p.r[31] = 0x8010DAE0;
                p.pc = 0x800D3590;
                return;
            }
            0x8010DAE0 => {
                p.cycles += 2;
                p.r[31] = 0x8010DAE8;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x8010DAE8 => {
                p.cycles += 8;
                p.r[4] = 0u32 | 0x12;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000001D0));
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x63;
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.r[31] = 0x8010DB08;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x800D33FC;
                return;
            }
            0x8010DB08 => {
                p.cycles += 12;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000210));
                p.r[23] = p.r[23].wrapping_add(0x00000030);
                p.r[9] = p.r[9].wrapping_add(0x00000030);
                p.w32(p.r[29].wrapping_add(0x00000210), p.r[9]);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000001D0));
                p.r[19] = p.r[19].wrapping_add(0x00000030);
                p.r[22] = p.r[22].wrapping_add(0x00000030);
                p.r[30] = p.r[30].wrapping_add(0x00000030);
                p.r[9] = p.r[9].wrapping_add(0x00000001);
                p.r[2] = if (p.r[9] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x000001D0), p.r[9]);
                p.pc = if b_taken { 0x8010CCC4 } else { 0x8010DB38 };
                if b_taken { return; }
            }
            0x8010DB38 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x000001E8)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010DB64 } else { 0x8010DB48 };
            }
            0x8010DB48 => {
                p.cycles += 2;
                p.r[31] = 0x8010DB50;
                p.r[4] = 0u32 | 0x12;
                p.pc = 0x800D3638;
                return;
            }
            0x8010DB50 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010DB64 } else { 0x8010DB5C };
            }
            0x8010DB5C => {
                p.cycles += 2;
                p.r[31] = 0x8010DB64;
                p.r[4] = 0u32 | 0x12;
                p.pc = 0x800D3464;
                return;
            }
            0x8010DB64 => {
                p.cycles += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000023C));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000238));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000234));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000230));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000022C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000228));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000224));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000220));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000021C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000218));
                p.r[29] = p.r[29].wrapping_add(0x00000240);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8010DB98 => {
                p.cycles += 48;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB8);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[3] = 0x63E70000;
                p.r[3] = p.r[3] | 0x63F;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[7] = p.hi;
                p.r[7] = ((p.r[7] as i32) >> 4) as u32;
                p.r[7] = p.r[7].wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[7]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000004));
                                p.op_mult(p.r[2], p.r[3]);
                p.r[16] = p.r[6].wrapping_add(0u32);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[6] = ((p.r[8] as i32) >> 4) as u32;
                p.r[6] = p.r[6].wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[6]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000008));
                                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.hi;
                p.r[5] = ((p.r[3] as i32) >> 4) as u32;
                p.r[5] = p.r[5].wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[5]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.op_mult(p.r[2], p.r[7]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[8] = p.lo;
                                                p.op_mult(p.r[2], p.r[6]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[3] = p.lo;
                                                p.op_mult(p.r[2], p.r[5]);
                p.r[9] = p.lo;
                p.r[2] = p.r[8].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(p.r[9]);
                p.op_mult(p.r[2], p.r[7]);
                p.r[7] = p.lo;
                p.r[3] = 0x68DB0000;
                p.pc = 0x8010DC58;
            }
            0x8010DC58 => {
                p.cycles += 44;
                p.r[3] = p.r[3] | 0x8BAD;
                p.op_mult(p.r[7], p.r[3]);
                p.r[8] = p.hi;
                                                p.op_mult(p.r[2], p.r[6]);
                p.r[6] = p.lo;
                                                p.op_mult(p.r[2], p.r[5]);
                p.r[2] = p.lo;
                                                p.op_mult(p.r[6], p.r[3]);
                p.r[11] = p.hi;
                                                p.op_mult(p.r[2], p.r[3]);
                p.r[7] = ((p.r[7] as i32) >> 31) as u32;
                p.r[6] = ((p.r[6] as i32) >> 31) as u32;
                p.r[3] = ((p.r[8] as i32) >> 12) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[7]);
                p.r[5] = ((p.r[11] as i32) >> 12) as u32;
                p.r[5] = p.r[5].wrapping_sub(p.r[6]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[5]);
                p.r[9] = p.hi;
                p.r[6] = ((p.r[9] as i32) >> 12) as u32;
                p.r[6] = p.r[6].wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[6]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[3] = p.r[3] << 1;
                p.r[7] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[7]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[5] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[6] = p.r[6] << 1;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[3]);
                p.pc = if b_taken { 0x8010DD0C } else { 0x8010DD08 };
            }
            0x8010DD08 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x8010DD0C;
            }
            0x8010DD0C => {
                p.cycles += 3;
                p.r[4] = p.r[7].wrapping_add(0u32);
                p.r[31] = 0x8010DD18;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80140E04;
                return;
            }
            0x8010DD18 => {
                p.cycles += 6;
                p.w16(p.r[16].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[29] = p.r[29].wrapping_add(0x00000048);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010dd30(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010DD30 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.r[20] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x00004A80);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.r[19] = p.r[16].wrapping_add(0xFFFFFFFC);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = p.r[16].wrapping_add(0xFFFFFFF8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.pc = 0x8010DD64;
            }
            0x8010DD64 => {
                p.cycles += 4;
                p.r[2] = (p.r16(p.r[18].wrapping_add(0x00000000)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x8010DE14 } else { 0x8010DD74 };
            }
            0x8010DD74 => {
                p.cycles += 8;
                p.r[2] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w16(p.r[1].wrapping_add(0x00004A78), p.r[2] as u16);
                p.r[2] = (p.r16(p.r[18].wrapping_add(0x00000000)) as i16 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010DDB8 } else { 0x8010DD94 };
            }
            0x8010DD94 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[4] = (p.r16(p.r[1].wrapping_add(0x00004A7A)) as i16 as i32) as u32;
                p.r[31] = 0x8010DDB4;
                p.pc = 0x8011CEE8;
                return;
            }
            0x8010DDB4 => {
                p.cycles += 1;
                p.w8(p.r[2].wrapping_add(0x000000AA), 0u32 as u8);
                p.pc = 0x8010DDB8;
            }
            0x8010DDB8 => {
                p.cycles += 6;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[5] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[6] = 0u32 | 0xC;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.r[31] = 0x8010DDD0;
                p.r[5] = p.r[5].wrapping_add(0x000000A8);
                p.pc = 0x80138878;
                return;
            }
            0x8010DDD0 => {
                p.cycles += 12;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[5] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[6] = 0u32 | 0x8;
                p.r[4] = p.r[4].wrapping_add(0x000000A0);
                p.r[31] = 0x8010DE00;
                p.r[5] = p.r[5].wrapping_add(0x000000A0);
                p.pc = 0x80138878;
                return;
            }
            0x8010DE00 => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.r[4] = p.r[5].wrapping_add(0x000000A0);
                p.r[31] = 0x8010DE14;
                p.r[5] = p.r[5].wrapping_add(0x00000080);
                p.pc = 0x801409D4;
                return;
            }
            0x8010DE14 => {
                p.cycles += 7;
                p.r[16] = p.r[16].wrapping_add(0x0000000C);
                p.r[19] = p.r[19].wrapping_add(0x0000000C);
                p.r[18] = p.r[18].wrapping_add(0x0000000C);
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.r[2] = if (p.r[20] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x0000000C);
                p.pc = if b_taken { 0x8010DD64 } else { 0x8010DE30 };
                if p.cycles >= p.next_event { return; }
            }
            0x8010DE30 => {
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
            0x8010DE54 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[31] = 0x8010DE74;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = 0x8011CEDC;
                return;
            }
            0x8010DE74 => {
                p.cycles += 3;
                p.r[20] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[19] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8010E01C } else { 0x8010DE80 };
                if b_taken { return; }
            }
            0x8010DE80 => {
                p.cycles += 2;
                p.r[31] = 0x8010DE88;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x8011CB50;
                return;
            }
            0x8010DE88 => {
                p.cycles += 3;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x8010DE94;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x8010DE94 => {
                p.cycles += 5;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000007CC)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010E00C } else { 0x8010DEA8 };
                if b_taken { return; }
            }
            0x8010DEA8 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000007FC)) as u32;
                p.r[3] = 0u32 | 0x78;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8010DEE0 } else { 0x8010DEC0 };
            }
            0x8010DEC0 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000090));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x14;
                p.r[31] = 0x8010DED4;
                p.r[4] = p.r[4].wrapping_add(0x00000008);
                p.pc = 0x80148740;
                return;
            }
            0x8010DED4 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000090));
                p.r[31] = 0x8010DEE0;
                p.pc = 0x80114E88;
                return;
            }
            0x8010DEE0 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000007FC)) as u32;
                p.r[3] = 0u32 | 0x5F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8010DEFC } else { 0x8010DEF8 };
                if b_taken { return; }
            }
            0x8010DEF8 => {
                p.cycles += 1;
                p.w32(p.r[16].wrapping_add(0x00000008), 0u32);
                p.pc = 0x8010DEFC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010defc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010DEFC => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000007FC)) as u32;
                p.r[3] = 0u32 | 0x19;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8010DF38 } else { 0x8010DF14 };
            }
            0x8010DF14 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000090));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8010DF24;
                p.r[4] = p.r[4].wrapping_add(0x00000008);
                p.pc = 0x80148868;
                return;
            }
            0x8010DF24 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000090));
                p.r[31] = 0x8010DF30;
                p.pc = 0x80114E10;
                return;
            }
            0x8010DF30 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.pc = 0x8010DF38;
            }
            0x8010DF38 => {
                p.cycles += 12;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000007FC)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[17].wrapping_add(0x000007FC), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000007FC)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000007FC)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 95 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010DF84 } else { 0x8010DF68 };
            }
            0x8010DF68 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000007FC)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 26 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010DFF4 } else { 0x8010DF84 };
            }
            0x8010DF84 => {
                p.cycles += 6;
                p.r[16] = p.r[16].wrapping_add(0x000000A8);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x333;
                p.r[6] = 0u32 | 0x333;
                p.r[31] = 0x8010DF9C;
                p.r[7] = 0u32 | 0x333;
                p.pc = 0x8010BDE8;
                return;
            }
            0x8010DF9C => {
                p.cycles += 2;
                p.r[31] = 0x8010DFA4;
                p.r[18] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D1C18;
                return;
            }
            0x8010DFA4 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x8010DFBC } else { 0x8010DFAC };
            }
            0x8010DFAC => {
                p.cycles += 2;
                p.r[31] = 0x8010DFB4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800D3550;
                return;
            }
            0x8010DFB4 => {
                p.cycles += 2;
                p.pc = 0x8010DFC4;
            }
            0x8010DFBC => {
                p.cycles += 2;
                p.r[31] = 0x8010DFC4;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x8010DFC4 => {
                p.cycles += 2;
                p.r[31] = 0x8010DFCC;
                p.pc = 0x800D3590;
                return;
            }
            0x8010DFCC => {
                p.cycles += 2;
                p.r[31] = 0x8010DFD4;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x8010DFD4 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x16;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x8010DFE8;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x8010DFE8 => {
                p.cycles += 3;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x8010DFF4;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80111384;
                return;
            }
            0x8010DFF4 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000007FC)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                p.pc = if b_taken { 0x8010E00C } else { 0x8010E008 };
            }
            0x8010E008 => {
                p.cycles += 1;
                p.w8(p.r[17].wrapping_add(0x000007CC), 0u32 as u8);
                p.pc = 0x8010E00C;
            }
            0x8010E00C => {
                p.cycles += 4;
                p.r[19] = p.r[19].wrapping_add(0x00000001);
                p.r[2] = if (p.r[19] as i32) < (p.r[20] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010DE80 } else { 0x8010E01C };
                if b_taken { return; }
            }
            0x8010E01C => {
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
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010e040(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010E040 => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF80);
                p.w32(p.r[29].wrapping_add(0x0000007C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000078), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000074), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[17]);
                p.r[31] = 0x8010E070;
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[16]);
                p.pc = 0x8011CEDC;
                return;
            }
            0x8010E070 => {
                p.cycles += 2;
                p.r[31] = 0x8010E078;
                p.r[23] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8011D0E0;
                return;
            }
            0x8010E078 => {
                p.cycles += 6;
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x00004DC0);
                p.r[3] = (p.r16(p.r[16].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[30] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[3] as i32) <= 0;
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x8010EE24 } else { 0x8010E090 };
                if b_taken { return; }
            }
            0x8010E090 => {
                p.cycles += 9;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000564));
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00004DD0));
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[6] = 0u32 | 0xC;
                p.w16(p.r[16].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.r[31] = 0x8010E0B4;
                p.r[5] = p.r[5].wrapping_add(0x000000A8);
                p.pc = 0x80138878;
                return;
            }
            0x8010E0B4 => {
                p.cycles += 7;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000568));
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00004DD0));
                p.r[6] = 0u32 | 0xC;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.r[31] = 0x8010E0D0;
                p.r[5] = p.r[5].wrapping_add(0x000000A8);
                p.pc = 0x80138878;
                return;
            }
            0x8010E0D0 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000568));
                                p.r[5] = p.r32(p.r[2].wrapping_add(0x000000B0));
                p.r[4] = p.r32(p.r[2].wrapping_add(0x000000B0));
                p.r[6] = 0u32 | 0x5A;
                p.r[31] = 0x8010E0EC;
                p.r[5] = p.r[5].wrapping_add(0x00000078);
                p.pc = 0x80156C70;
                return;
            }
            0x8010E0EC => {
                p.cycles += 9;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000568));
                                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[4] = p.r16(p.r[3].wrapping_add(0x000000A0)) as u32;
                p.r[5] = 0u32 | 0x31C;
                p.r[6] = 0u32 | 0x5F;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x8010E110;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x80156B8C;
                return;
            }
            0x8010E110 => {
                p.cycles += 8;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000568));
                                p.w16(p.r[3].wrapping_add(0x000000A0), p.r[2] as u16);
                p.r[4] = 0x80180000;
                p.r[4] = (p.r16(p.r[4].wrapping_add(0x00004DC4)) as i16 as i32) as u32;
                p.r[5] = 0u32 | 0x2AA;
                p.r[31] = 0x8010E130;
                p.r[6] = 0u32 | 0x5A;
                p.pc = 0x80156B8C;
                return;
            }
            0x8010E130 => {
                p.cycles += 10;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x00000568));
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00004DC4), p.r[2] as u16);
                p.r[3] = p.r16(p.r[6].wrapping_add(0x000000A4)) as u32;
                p.r[4] = p.r[6].wrapping_add(0x000000A0);
                p.r[5] = p.r[6].wrapping_add(0x00000080);
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[6].wrapping_add(0x000000A4), p.r[3] as u16);
                p.r[31] = 0x8010E158;
                p.pc = 0x801409D4;
                return;
            }
            0x8010E158 => {
                p.cycles += 2;
                p.r[31] = 0x8010E160;
                p.pc = 0x80138888;
                return;
            }
            0x8010E160 => {
                p.cycles += 12;
                p.r[3] = 0x66660000;
                p.r[3] = p.r[3] | 0x6667;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[9] = p.hi;
                p.r[4] = ((p.r[9] as i32) >> 2) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r[4] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 1;
                let b_taken = p.r[2] != p.r[3];
                p.r[6] = 0u32 | 0x333;
                p.pc = if b_taken { 0x8010E1C4 } else { 0x8010E190 };
            }
            0x8010E190 => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00004DD0));
                p.r[5] = 0u32 | 0x333;
                p.r[7] = 0u32 | 0x333;
                p.r[31] = 0x8010E1A8;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x8010BDE8;
                return;
            }
            0x8010E1A8 => {
                p.cycles += 4;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.w32(p.r[28].wrapping_add(0x00000540), p.r[4]);
                p.r[31] = 0x8010E1B8;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801124BC;
                return;
            }
            0x8010E1B8 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000540));
                p.r[31] = 0x8010E1C4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111314;
                return;
            }
            0x8010E1C4 => {
                p.cycles += 2;
                let b_taken = (p.r[23] as i32) <= 0;
                p.r[18] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8010E584 } else { 0x8010E1CC };
                if b_taken { return; }
            }
            0x8010E1CC => {
                p.cycles += 5;
                p.r[22] = p.r[16].wrapping_add(0x00000010);
                p.r[19] = 0x80180000;
                p.r[19] = p.r[19].wrapping_add(0x00003F38);
                p.r[21] = p.r[19].wrapping_add(0x00000004);
                p.r[20] = 0u32 | 0x1;
                p.pc = 0x8010E1E0;
            }
            0x8010E1E0 => {
                p.cycles += 2;
                p.r[31] = 0x8010E1E8;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8011CB50;
                return;
            }
            0x8010E1E8 => {
                p.cycles += 3;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x8010E1F4;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x8010E1F4 => {
                p.cycles += 13;
                p.r[7] = 0x80180000;
                p.r[7] = p.r32(p.r[7].wrapping_add(0x00004DD0));
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.r[4] = p.r32(p.r[7].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000006FC));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000700));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[6] = p.r32(p.r[17].wrapping_add(0x00000704));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x8010E22C } else { 0x8010E228 };
                if b_taken { return; }
            }
            0x8010E228 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x8010E22C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010e22c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010E22C => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010E23C } else { 0x8010E238 };
            }
            0x8010E238 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010E23C;
            }
            0x8010E23C => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010E24C } else { 0x8010E248 };
            }
            0x8010E248 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010E24C;
            }
            0x8010E24C => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010E288 } else { 0x8010E258 };
            }
            0x8010E258 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000704));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010E274 } else { 0x8010E270 };
            }
            0x8010E270 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010E274;
            }
            0x8010E274 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010E33C } else { 0x8010E280 };
                if b_taken { return; }
            }
            0x8010E280 => {
                p.cycles += 2;
                p.pc = 0x8010E2B0;
            }
            0x8010E288 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000700));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010E2A4 } else { 0x8010E2A0 };
            }
            0x8010E2A0 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010E2A4;
            }
            0x8010E2A4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010E33C } else { 0x8010E2B0 };
                if b_taken { return; }
            }
            0x8010E2B0 => {
                p.cycles += 10;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00004DD0));
                                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000700));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000704));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010E2DC } else { 0x8010E2D8 };
            }
            0x8010E2D8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010E2DC;
            }
            0x8010E2DC => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010E2EC } else { 0x8010E2E8 };
            }
            0x8010E2E8 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010E2EC;
            }
            0x8010E2EC => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010E308 } else { 0x8010E2F8 };
            }
            0x8010E2F8 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000704));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010E318;
            }
            0x8010E308 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000700));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010E318;
            }
            0x8010E318 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010E324 } else { 0x8010E320 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010e320(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010E320 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010E324;
            }
            0x8010E324 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010E570 } else { 0x8010E334 };
                if b_taken { return; }
            }
            0x8010E334 => {
                p.cycles += 2;
                p.pc = 0x8010E374;
            }
            0x8010E33C => {
                p.cycles += 9;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004DD0));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000006FC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010E364 } else { 0x8010E360 };
            }
            0x8010E360 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010E364;
            }
            0x8010E364 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010E570 } else { 0x8010E374 };
                if b_taken { return; }
            }
            0x8010E374 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[22].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == p.r[16];
                p.pc = if b_taken { 0x8010E570 } else { 0x8010E384 };
                if b_taken { return; }
            }
            0x8010E384 => {
                p.cycles += 21;
                p.w8(p.r[17].wrapping_add(0x000000B2), p.r[20] as u8);
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000564));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000006FC));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[19].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000700));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[19].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000704));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[19].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000A9)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[5] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8010E424 } else { 0x8010E3D8 };
            }
            0x8010E3D8 => {
                p.cycles += 8;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x3;
                p.r[7] = 0u32 | 0x1;
                p.r[2] = 0u32 | 0x3C;
                p.w8(p.r[17].wrapping_add(0x000000A9), p.r[20] as u8);
                p.w16(p.r[17].wrapping_add(0x00000166), p.r[2] as u16);
                p.r[31] = 0x8010E3F8;
                p.pc = 0x800E5FFC;
                return;
            }
            0x8010E3F8 => {
                p.cycles += 11;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004DD0));
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[19]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000118));
                                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000118));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8010E424;
                p.r[7] = 0u32 | 0x4;
                p.pc = 0x800DC65C;
                return;
            }
            0x8010E424 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000564));
                p.r[31] = 0x8010E430;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x800F3FB4;
                return;
            }
            0x8010E430 => {
                p.cycles += 6;
                p.r[4] = p.r32(p.r[22].wrapping_add(0x00000000));
                p.r[5] = 0u32 | 0x333;
                p.r[6] = 0u32 | 0x333;
                p.r[7] = 0u32 | 0x333;
                p.r[31] = 0x8010E448;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x8010BDE8;
                return;
            }
            0x8010E448 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000540), p.r[2]);
                p.r[31] = 0x8010E454;
                p.pc = 0x80138888;
                return;
            }
            0x8010E454 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010E46C } else { 0x8010E460 };
            }
            0x8010E460 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000540));
                p.r[31] = 0x8010E46C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80112310;
                return;
            }
            0x8010E46C => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0x00000B44);
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x00003F44);
                p.r[31] = 0x8010E484;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801409D4;
                return;
            }
            0x8010E484 => {
                p.cycles += 4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x8010E494;
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x80154118;
                return;
            }
            0x8010E494 => {
                p.cycles += 39;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004DD0));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x000006FC), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004DD0));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000700), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004DD0));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000704), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000708));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFF8F);
                p.w32(p.r[17].wrapping_add(0x00000708), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000070C));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFF8F);
                p.w32(p.r[17].wrapping_add(0x0000070C), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000710));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFF8F);
                p.w32(p.r[17].wrapping_add(0x00000710), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000166)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[20];
                p.pc = if b_taken { 0x8010E574 } else { 0x8010E530 };
                if b_taken { return; }
            }
            0x8010E530 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[21].wrapping_add(0x00000000));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010E544 } else { 0x8010E540 };
                if b_taken { return; }
            }
            0x8010E540 => {
                p.cycles += 1;
                p.w32(p.r[21].wrapping_add(0x00000000), p.r[3]);
                p.pc = 0x8010E544;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010e544(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010E544 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[5] = p.r32(p.r[21].wrapping_add(0x00000000));
                p.r[31] = 0x8010E554;
                p.pc = 0x80140E04;
                return;
            }
            0x8010E554 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000090));
                p.r[2] = p.r[2] << 16;
                p.r[5] = ((p.r[2] as i32) >> 16) as u32;
                p.r[31] = 0x8010E568;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x800F5D20;
                return;
            }
            0x8010E568 => {
                p.cycles += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x8010E578;
            }
            0x8010E570 => {
                p.cycles += 1;
                p.w8(p.r[17].wrapping_add(0x000000B2), 0u32 as u8);
                p.pc = 0x8010E574;
            }
            0x8010E574 => {
                p.cycles += 1;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x8010E578;
            }
            0x8010E578 => {
                p.cycles += 3;
                p.r[2] = if (p.r[18] as i32) < (p.r[23] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010E1E0 } else { 0x8010E584 };
                if b_taken { return; }
            }
            0x8010E584 => {
                p.cycles += 2;
                let b_taken = (p.r[30] as i32) <= 0;
                p.r[18] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8010E93C } else { 0x8010E58C };
                if b_taken { return; }
            }
            0x8010E58C => {
                p.cycles += 5;
                p.r[21] = 0x80180000;
                p.r[21] = p.r[21].wrapping_add(0x00004DD0);
                p.r[19] = 0x80180000;
                p.r[19] = p.r[19].wrapping_add(0x00003F38);
                p.r[20] = p.r[19].wrapping_add(0x00000004);
                p.pc = 0x8010E5A0;
            }
            0x8010E5A0 => {
                p.cycles += 2;
                p.r[31] = 0x8010E5A8;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8011CB70;
                return;
            }
            0x8010E5A8 => {
                p.cycles += 3;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x8010E5B4;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8011D0EC;
                return;
            }
            0x8010E5B4 => {
                p.cycles += 13;
                p.r[7] = 0x80180000;
                p.r[7] = p.r32(p.r[7].wrapping_add(0x00004DD0));
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.r[4] = p.r32(p.r[7].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000073C));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000740));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[6] = p.r32(p.r[17].wrapping_add(0x00000744));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x8010E5EC } else { 0x8010E5E8 };
            }
            0x8010E5E8 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x8010E5EC;
            }
            0x8010E5EC => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010E5FC } else { 0x8010E5F8 };
            }
            0x8010E5F8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010E5FC;
            }
            0x8010E5FC => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010E60C } else { 0x8010E608 };
            }
            0x8010E608 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010E60C;
            }
            0x8010E60C => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010E648 } else { 0x8010E618 };
                if b_taken { return; }
            }
            0x8010E618 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000744));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010E634 } else { 0x8010E630 };
            }
            0x8010E630 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010E634;
            }
            0x8010E634 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010E6FC } else { 0x8010E640 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010e640(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010E640 => {
                p.cycles += 2;
                p.pc = 0x8010E670;
            }
            0x8010E648 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000740));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010E664 } else { 0x8010E660 };
            }
            0x8010E660 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010E664;
            }
            0x8010E664 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010E6FC } else { 0x8010E670 };
            }
            0x8010E670 => {
                p.cycles += 10;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00004DD0));
                                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000740));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000744));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010E69C } else { 0x8010E698 };
            }
            0x8010E698 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010E69C;
            }
            0x8010E69C => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010E6AC } else { 0x8010E6A8 };
            }
            0x8010E6A8 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010E6AC;
            }
            0x8010E6AC => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010E6C8 } else { 0x8010E6B8 };
            }
            0x8010E6B8 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000744));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010E6D8;
            }
            0x8010E6C8 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000740));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010E6D8;
            }
            0x8010E6D8 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010E6E4 } else { 0x8010E6E0 };
            }
            0x8010E6E0 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010E6E4;
            }
            0x8010E6E4 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010E734 } else { 0x8010E6F4 };
            }
            0x8010E6F4 => {
                p.cycles += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x8010E930;
                return;
            }
            0x8010E6FC => {
                p.cycles += 9;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004DD0));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000073C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010E724 } else { 0x8010E720 };
            }
            0x8010E720 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010E724;
            }
            0x8010E724 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010E92C } else { 0x8010E734 };
                if b_taken { return; }
            }
            0x8010E734 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[21].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == p.r[16];
                p.pc = if b_taken { 0x8010E92C } else { 0x8010E744 };
                if b_taken { return; }
            }
            0x8010E744 => {
                p.cycles += 20;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000564));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000073C));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[19].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000740));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[19].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000744));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[19].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000079)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8010E7E4 } else { 0x8010E794 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

