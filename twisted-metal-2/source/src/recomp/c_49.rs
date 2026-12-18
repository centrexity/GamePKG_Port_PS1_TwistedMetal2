// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8011C724 {
        if v_pc >= 0x8011BBB4 && v_pc <= 0x8011BD5C { f_8011bbb4(p); return; }
        if v_pc >= 0x8011BD74 && v_pc <= 0x8011BF38 { f_8011bd74(p); return; }
        if v_pc >= 0x8011BF48 && v_pc <= 0x8011C014 { f_8011bf48(p); return; }
        if v_pc >= 0x8011C018 && v_pc <= 0x8011C13C { f_8011c018(p); return; }
        if v_pc >= 0x8011C14C && v_pc <= 0x8011C2BC { f_8011c14c(p); return; }
        if v_pc >= 0x8011C2C8 && v_pc <= 0x8011C400 { f_8011c2c8(p); return; }
        if v_pc >= 0x8011C420 && v_pc <= 0x8011C5F4 { f_8011c420(p); return; }
        if v_pc >= 0x8011C600 && v_pc <= 0x8011C710 { f_8011c600(p); return; }
    } else {
        if v_pc >= 0x8011C724 && v_pc <= 0x8011C838 { f_8011c724(p); return; }
        if v_pc >= 0x8011C840 && v_pc <= 0x8011C948 { f_8011c840(p); return; }
        if v_pc >= 0x8011C94C && v_pc <= 0x8011CB50 { f_8011c94c(p); return; }
        if v_pc >= 0x8011CB70 && v_pc <= 0x8011CCD4 { f_8011cb70(p); return; }
        if v_pc >= 0x8011CCE0 && v_pc <= 0x8011CE60 { f_8011cce0(p); return; }
        if v_pc >= 0x8011CE9C && v_pc <= 0x8011D07C { f_8011ce9c(p); return; }
        if v_pc >= 0x8011D08C && v_pc <= 0x8011D1E0 { f_8011d08c(p); return; }
        if v_pc >= 0x8011D1FC && v_pc <= 0x8011D344 { f_8011d1fc(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_8011bbb4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011BBB4 => {
                p.cycles += 2;
                p.r[31] = 0x8011BBBC;
                p.pc = 0x800D181C;
                return;
            }
            0x8011BBBC => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011BBD4 => {
                p.cycles += 24;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = p.r[4] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[2] << 2;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFF90FC));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0xFFFF9092)) as i16 as i32) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x8011BC38 } else { 0x8011BC34 };
            }
            0x8011BC34 => {
                p.cycles += 1;
                p.on_break(0x8011BC34);
                return;
            }
            0x8011BC38 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8011BC50 } else { 0x8011BC44 };
            }
            0x8011BC44 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x8011BC50 } else { 0x8011BC4C };
            }
            0x8011BC4C => {
                p.cycles += 1;
                p.on_break(0x8011BC4C);
                return;
            }
            0x8011BC50 => {
                p.cycles += 5;
                p.r[3] = p.lo;
                                p.r[2] = if (p.r[3] as i32) < 41 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[3] as i32) < 13 { 1 } else { 0 };
                p.pc = if b_taken { 0x8011BCC4 } else { 0x8011BC64 };
            }
            0x8011BC64 => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0xFFFF905D)) as i8 as i32) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011BDFC } else { 0x8011BC7C };
                if b_taken { return; }
            }
            0x8011BC7C => {
                p.cycles += 8;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFF8B8C));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[6] = (p.r8(p.r[1].wrapping_add(0xFFFF905C)) as i8 as i32) as u32;
                p.r[31] = 0x8011BC9C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80124718;
                return;
            }
            0x8011BC9C => {
                p.cycles += 5;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFF8B8C));
                p.r[31] = 0x8011BCB0;
                p.pc = 0x80114E10;
                return;
            }
            0x8011BCB0 => {
                p.cycles += 5;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0xFFFF905D), 0u32 as u8);
                p.pc = 0x8011BDFC;
                return;
            }
            0x8011BCC4 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8011BD1C } else { 0x8011BCCC };
            }
            0x8011BCCC => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0xFFFF905D)) as i8 as i32) as u32;
                                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x8011BDFC } else { 0x8011BCE4 };
                if b_taken { return; }
            }
            0x8011BCE4 => {
                p.cycles += 8;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFF8B8C));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[6] = (p.r8(p.r[1].wrapping_add(0xFFFF905C)) as i8 as i32) as u32;
                p.r[31] = 0x8011BD04;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80124718;
                return;
            }
            0x8011BD04 => {
                p.cycles += 6;
                p.r[2] = 0u32 | 0x1;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0xFFFF905D), p.r[2] as u8);
                p.pc = 0x8011BDFC;
                return;
            }
            0x8011BD1C => {
                p.cycles += 2;
                let b_taken = (p.r[3] as i32) <= 0;
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x8011BD74 } else { 0x8011BD24 };
                if b_taken { return; }
            }
            0x8011BD24 => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0xFFFF905D)) as i8 as i32) as u32;
                                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x8011BDFC } else { 0x8011BD3C };
                if b_taken { return; }
            }
            0x8011BD3C => {
                p.cycles += 8;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFF8B8C));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[6] = (p.r8(p.r[1].wrapping_add(0xFFFF905C)) as i8 as i32) as u32;
                p.r[31] = 0x8011BD5C;
                p.r[5] = 0u32 | 0x2;
                p.pc = 0x80124718;
                return;
            }
            0x8011BD5C => {
                p.cycles += 6;
                p.r[2] = 0u32 | 0x2;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0xFFFF905D), p.r[2] as u8);
                p.pc = 0x8011BDFC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011bd74(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011BD74 => {
                p.cycles += 2;
                let b_taken = (p.r[4] as i32) > 0;
                p.pc = if b_taken { 0x8011BDFC } else { 0x8011BD7C };
            }
            0x8011BD7C => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFF8BC8)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8011BDCC } else { 0x8011BD94 };
            }
            0x8011BD94 => {
                p.cycles += 5;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFF8B8C));
                p.r[31] = 0x8011BDA8;
                p.pc = 0x80114E88;
                return;
            }
            0x8011BDA8 => {
                p.cycles += 9;
                p.r[4] = 0x80190000;
                p.r[4] = p.r[4].wrapping_add(0xFFFF8B5C);
                p.r[4] = p.r[16].wrapping_add(p.r[4]);
                p.r[2] = 0u32 | 0x1;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0xFFFF8BC8), p.r[2] as u8);
                p.r[31] = 0x8011BDCC;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011BE10;
                return;
            }
            0x8011BDCC => {
                p.cycles += 2;
                p.r[31] = 0x8011BDD4;
                p.pc = 0x80129AF8;
                return;
            }
            0x8011BDD4 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x3;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8011BDFC } else { 0x8011BDE0 };
            }
            0x8011BDE0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000064C));
                                p.r[2] = if (p.r[2] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011BDFC } else { 0x8011BDF4 };
            }
            0x8011BDF4 => {
                p.cycles += 2;
                p.r[31] = 0x8011BDFC;
                p.pc = 0x800F603C;
                return;
            }
            0x8011BDFC => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011BE10 => {
                p.cycles += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[23]);
                p.r[23] = p.r[5].wrapping_add(0u32);
                p.r[2] = p.r[23] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.pc = if b_taken { 0x8011BE98 } else { 0x8011BE4C };
            }
            0x8011BE4C => {
                p.cycles += 17;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[17].wrapping_add(0x000000AD), p.r[2] as u8);
                p.r[19] = p.r32(p.r[17].wrapping_add(0x00000090));
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[18] = p.r[17].wrapping_add(0x000006DC);
                p.r[20] = p.r[17].wrapping_add(0x0000014C);
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00000FF4);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 14) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005DC));
                p.r[21] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[16] = p.r32(p.r[17].wrapping_add(0x00000810));
                p.r[30] = p.r32(p.r[17].wrapping_add(0x000000CC));
                let b_taken = p.r[3] != 0u32;
                p.r[22] = p.r[17].wrapping_add(0x0000009C);
                p.pc = if b_taken { 0x8011C208 } else { 0x8011BE90 };
                if b_taken { return; }
            }
            0x8011BE90 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0xC0;
                p.pc = 0x8011BEF0;
            }
            0x8011BE98 => {
                p.cycles += 16;
                p.r[19] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFD650);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 14) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[21] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[16] = p.r32(p.r[17].wrapping_add(0x00000850));
                p.r[30] = p.r32(p.r[17].wrapping_add(0x00000098));
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000020)) as u32;
                p.r[18] = p.r[17].wrapping_add(0x0000071C);
                p.r[20] = p.r[17].wrapping_add(0x000004FC);
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[22] = p.r[17].wrapping_add(0x0000006C);
                p.pc = if b_taken { 0x8011BEE4 } else { 0x8011BED8 };
            }
            0x8011BED8 => {
                p.cycles += 3;
                p.w8(p.r[17].wrapping_add(0x0000007D), 0u32 as u8);
                p.r[2] = 0u32 | 0xC0;
                p.pc = 0x8011BEF0;
            }
            0x8011BEE4 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[17].wrapping_add(0x0000007D), p.r[2] as u8);
                p.r[2] = 0u32 | 0xC0;
                p.pc = 0x8011BEF0;
            }
            0x8011BEF0 => {
                p.cycles += 2;
                let b_taken = p.r[19] != p.r[2];
                p.pc = if b_taken { 0x8011BF38 } else { 0x8011BEF8 };
            }
            0x8011BEF8 => {
                p.cycles += 2;
                let b_taken = p.r[16] == 0u32;
                p.pc = if b_taken { 0x8011BF60 } else { 0x8011BF00 };
                if b_taken { return; }
            }
            0x8011BF00 => {
                p.cycles += 8;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x0000000E)) as u32;
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x8011BF20;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x800F5D20;
                return;
            }
            0x8011BF20 => {
                p.cycles += 6;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w8(p.r[16].wrapping_add(0x00000000), 0u32 as u8);
                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.w8(p.r[16].wrapping_add(0x00000007), 0u32 as u8);
                p.pc = 0x8011BF60;
                return;
            }
            0x8011BF38 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x0000001D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011BF60 } else { 0x8011BF48 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011bf48(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011BF48 => {
                p.cycles += 6;
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x8011BF60;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x800F5D20;
                return;
            }
            0x8011BF60 => {
                p.cycles += 2;
                p.r[31] = 0x8011BF68;
                p.pc = 0x800D1C18;
                return;
            }
            0x8011BF68 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.pc = if b_taken { 0x8011BF80 } else { 0x8011BF70 };
            }
            0x8011BF70 => {
                p.cycles += 2;
                p.r[31] = 0x8011BF78;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.pc = 0x800D3550;
                return;
            }
            0x8011BF78 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x60;
                p.pc = 0x8011BF8C;
            }
            0x8011BF80 => {
                p.cycles += 2;
                p.r[31] = 0x8011BF88;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x8011BF88 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x60;
                p.pc = 0x8011BF8C;
            }
            0x8011BF8C => {
                p.cycles += 2;
                let b_taken = p.r[19] == p.r[2];
                p.r[2] = 0u32 | 0x30;
                p.pc = if b_taken { 0x8011BFA4 } else { 0x8011BF94 };
            }
            0x8011BF94 => {
                p.cycles += 2;
                let b_taken = p.r[19] == p.r[2];
                p.r[2] = 0u32 | 0xA0;
                p.pc = if b_taken { 0x8011BFA4 } else { 0x8011BF9C };
            }
            0x8011BF9C => {
                p.cycles += 2;
                let b_taken = p.r[19] != p.r[2];
                p.pc = if b_taken { 0x8011BFC8 } else { 0x8011BFA4 };
            }
            0x8011BFA4 => {
                p.cycles += 2;
                p.r[31] = 0x8011BFAC;
                p.pc = 0x800D3590;
                return;
            }
            0x8011BFAC => {
                p.cycles += 2;
                p.r[31] = 0x8011BFB4;
                p.r[16] = p.r[2] >> 1;
                p.pc = 0x800D35A0;
                return;
            }
            0x8011BFB4 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x1A;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x8011C018;
                return;
            }
            0x8011BFC8 => {
                p.cycles += 2;
                p.r[31] = 0x8011BFD0;
                p.pc = 0x800D3590;
                return;
            }
            0x8011BFD0 => {
                p.cycles += 3;
                p.r[2] = if p.r[2] < 0x000003E8 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x19;
                p.pc = if b_taken { 0x8011BFE8 } else { 0x8011BFDC };
            }
            0x8011BFDC => {
                p.cycles += 3;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011C014;
            }
            0x8011BFE8 => {
                p.cycles += 2;
                p.r[31] = 0x8011BFF0;
                p.pc = 0x800D3590;
                return;
            }
            0x8011BFF0 => {
                p.cycles += 6;
                p.r[3] = 0xAAAA0000;
                p.r[3] = p.r[3] | 0xAAAB;
                p.op_multu(p.r[2], p.r[3]);
                p.r[8] = p.hi;
                p.r[31] = 0x8011C008;
                p.r[16] = p.r[8] >> 1;
                p.pc = 0x800D35A0;
                return;
            }
            0x8011C008 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x19;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8011C014;
            }
            0x8011C014 => {
                p.cycles += 1;
                p.r[7] = 0u32 | 0x2F;
                p.pc = 0x8011C018;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011c018(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011C018 => {
                p.cycles += 2;
                p.r[31] = 0x8011C020;
                p.pc = 0x800D3334;
                return;
            }
            0x8011C020 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x9;
                p.r[31] = 0x8011C02C;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3304;
                return;
            }
            0x8011C02C => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xA0;
                let b_taken = p.r[19] != p.r[2];
                p.pc = if b_taken { 0x8011C040 } else { 0x8011C038 };
            }
            0x8011C038 => {
                p.cycles += 2;
                p.r[31] = 0x8011C040;
                p.r[4] = 0u32 | 0x35;
                p.pc = 0x800D3464;
                return;
            }
            0x8011C040 => {
                p.cycles += 2;
                p.r[31] = 0x8011C048;
                p.pc = 0x80129AF8;
                return;
            }
            0x8011C048 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x6;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8011C0B0 } else { 0x8011C054 };
            }
            0x8011C054 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[21] << 2;
                p.pc = if b_taken { 0x8011C0B0 } else { 0x8011C068 };
            }
            0x8011C068 => {
                p.cycles += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00007AD4);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[31] = 0x8011C080;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80149604;
                return;
            }
            0x8011C080 => {
                p.cycles += 3;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.r[31] = 0x8011C08C;
                p.r[5] = 0u32 | 0x7D0;
                p.pc = 0x80119174;
                return;
            }
            0x8011C08C => {
                p.cycles += 3;
                p.r[2] = p.r[23] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x22;
                p.pc = if b_taken { 0x8011C0F0 } else { 0x8011C098 };
            }
            0x8011C098 => {
                p.cycles += 4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8011C0A8;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x8011C0A8 => {
                p.cycles += 2;
                p.pc = 0x8011C0F0;
            }
            0x8011C0B0 => {
                p.cycles += 2;
                p.r[31] = 0x8011C0B8;
                p.pc = 0x80129AF8;
                return;
            }
            0x8011C0B8 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x8;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8011C0FC } else { 0x8011C0C4 };
            }
            0x8011C0C4 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                                p.r[2] = if (p.r[2] as i32) < -40 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[21] << 2;
                p.pc = if b_taken { 0x8011C0FC } else { 0x8011C0D8 };
            }
            0x8011C0D8 => {
                p.cycles += 6;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00007AD4);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[31] = 0x8011C0F0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80149604;
                return;
            }
            0x8011C0F0 => {
                p.cycles += 3;
                p.w16(p.r[20].wrapping_add(0x00000026), 0u32 as u16);
                p.pc = 0x8011C1AC;
                return;
            }
            0x8011C0FC => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000020));
                                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8011C128;
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.pc = 0x8011216C;
                return;
            }
            0x8011C128 => {
                p.cycles += 5;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = p.r[23] & 0xFF;
                p.r[6] = 0u32 | 0x4;
                p.r[31] = 0x8011C13C;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x800E5FFC;
                return;
            }
            0x8011C13C => {
                p.cycles += 4;
                p.r[16] = p.r[18].wrapping_add(0x00000020);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8011C14C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801116E0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011c14c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011C14C => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8011C158;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011160C;
                return;
            }
            0x8011C158 => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[22].wrapping_add(0x00000013), p.r[2] as u8);
                p.r[2] = 0u32 | 0xF0;
                let b_taken = p.r[19] != p.r[2];
                p.r[2] = 0u32 | 0x78;
                p.pc = if b_taken { 0x8011C1A8 } else { 0x8011C16C };
            }
            0x8011C16C => {
                p.cycles += 13;
                p.r[2] = 0u32 | 0x168;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00007AD4);
                p.w16(p.r[20].wrapping_add(0x00000026), p.r[2] as u16);
                p.r[2] = p.r[21] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000118));
                p.r[5] = 0u32 | 0xF;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8011C1A0;
                p.r[7] = 0u32 | 0x2;
                p.pc = 0x800E5628;
                return;
            }
            0x8011C1A0 => {
                p.cycles += 2;
                p.pc = 0x8011C1AC;
            }
            0x8011C1A8 => {
                p.cycles += 1;
                p.w16(p.r[20].wrapping_add(0x00000026), p.r[2] as u16);
                p.pc = 0x8011C1AC;
            }
            0x8011C1AC => {
                p.cycles += 2;
                let b_taken = p.r[30] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x8011C1D8 } else { 0x8011C1B4 };
            }
            0x8011C1B4 => {
                p.cycles += 4;
                p.w32(p.r[30].wrapping_add(0x00000008), 0u32);
                p.r[2] = p.r[23] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011C1D0 } else { 0x8011C1C4 };
            }
            0x8011C1C4 => {
                p.cycles += 3;
                p.w32(p.r[17].wrapping_add(0x000000CC), 0u32);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011C1D8;
            }
            0x8011C1D0 => {
                p.cycles += 2;
                p.w32(p.r[17].wrapping_add(0x00000098), 0u32);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011C1D8;
            }
            0x8011C1D8 => {
                p.cycles += 12;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x2;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[22].wrapping_add(0x00000010), p.r[2] as u8);
                p.w8(p.r[22].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = 0u32 | 0x21C;
                p.w16(p.r[20].wrapping_add(0x0000001A), p.r[2] as u16);
                p.r[2] = p.r[23] & 0xFF;
                p.w8(p.r[20].wrapping_add(0x00000002), 0u32 as u8);
                p.r[31] = 0x8011C208;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x800E4D8C;
                return;
            }
            0x8011C208 => {
                p.cycles += 13;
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
                p.pc = j_tgt;
                return;
            }
            0x8011C23C => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000064C));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011C248 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.w32(p.r[28].wrapping_add(0x0000064C), 0u32);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8011C2A4 } else { 0x8011C264 };
            }
            0x8011C264 => {
                p.cycles += 2;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011C26C;
            }
            0x8011C26C => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF90FC));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x8011C294 } else { 0x8011C284 };
            }
            0x8011C284 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000064C));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x0000064C), p.r[2]);
                p.pc = 0x8011C294;
            }
            0x8011C294 => {
                p.cycles += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000854);
                p.pc = if b_taken { 0x8011C26C } else { 0x8011C2A4 };
                if p.cycles >= p.next_event { return; }
            }
            0x8011C2A4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000064C));
                                let b_taken = (p.r[2] as i32) > 0;
                p.pc = if b_taken { 0x8011C3D8 } else { 0x8011C2B4 };
                if b_taken { return; }
            }
            0x8011C2B4 => {
                p.cycles += 2;
                p.r[31] = 0x8011C2BC;
                p.pc = 0x80129AF8;
                return;
            }
            0x8011C2BC => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x8;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0u32 | 0xF0;
                p.pc = if b_taken { 0x8011C3D8 } else { 0x8011C2C8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011c2c8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011C2C8 => {
                p.cycles += 6;
                p.r[16] = 0x80190000;
                p.r[16] = p.r[16].wrapping_add(0xFFFF8B8C);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000000));
                                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x8011C3D8 } else { 0x8011C2E0 };
            }
            0x8011C2E0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000658));
                                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8011C3D8 } else { 0x8011C2F0 };
            }
            0x8011C2F0 => {
                p.cycles += 5;
                p.r[2] = 0x80190000;
                p.r[2] = (p.r16(p.r[2].wrapping_add(0xFFFF907E)) as i16 as i32) as u32;
                p.w32(p.r[28].wrapping_add(0x0000064C), p.r[3]);
                let b_taken = (p.r[2] as i32) > 0;
                p.r[2] = if (p.r[2] as i32) < 121 { 1 } else { 0 };
                p.pc = if b_taken { 0x8011C3C0 } else { 0x8011C304 };
            }
            0x8011C304 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000658), p.r[3]);
                p.r[31] = 0x8011C310;
                p.r[4] = p.r[16].wrapping_add(0x000004CC);
                p.pc = 0x800FF5BC;
                return;
            }
            0x8011C310 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0xFFFFFFD0);
                p.r[31] = 0x8011C31C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800FDFC4;
                return;
            }
            0x8011C31C => {
                p.cycles += 6;
                p.r[4] = 0u32 | 0x3;
                p.r[1] = 0x80190000;
                p.w8(p.r[1].wrapping_add(0xFFFF8BC8), 0u32 as u8);
                p.w32(p.r[28].wrapping_add(0x000005C0), 0u32);
                p.r[31] = 0x8011C334;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800D181C;
                return;
            }
            0x8011C334 => {
                p.cycles += 6;
                p.r[2] = 0x80190000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFF929C));
                                p.r[2] = if (p.r[2] as i32) < -13680 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFCE00);
                p.pc = if b_taken { 0x8011C35C } else { 0x8011C34C };
            }
            0x8011C34C => {
                p.cycles += 4;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF929C), p.r[2]);
                p.r[2] = 0u32 | 0x1E0;
                p.w32(p.r[16].wrapping_add(0x00000714), p.r[2]);
                p.pc = 0x8011C35C;
            }
            0x8011C35C => {
                p.cycles += 6;
                p.r[3] = 0x80190000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFF9298));
                                p.r[2] = if (p.r[3] as i32) < 9601 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[3] as i32) < -7200 { 1 } else { 0 };
                p.pc = if b_taken { 0x8011C37C } else { 0x8011C374 };
            }
            0x8011C374 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x2580;
                p.pc = 0x8011C384;
            }
            0x8011C37C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFDA80);
                p.pc = if b_taken { 0x8011C398 } else { 0x8011C384 };
            }
            0x8011C384 => {
                p.cycles += 5;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF9298), p.r[2]);
                p.r[2] = 0u32 | 0x1E0;
                p.w32(p.r[16].wrapping_add(0x00000714), p.r[2]);
                p.pc = 0x8011C3D8;
            }
            0x8011C398 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < -4800 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFED40);
                p.pc = if b_taken { 0x8011C3D8 } else { 0x8011C3A4 };
            }
            0x8011C3A4 => {
                p.cycles += 7;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF9298), p.r[2]);
                p.r[2] = 0u32 | 0x1E0;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF92A0), p.r[2]);
                p.pc = 0x8011C3D8;
            }
            0x8011C3C0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0xFFFFFFD0);
                p.pc = if b_taken { 0x8011C3D8 } else { 0x8011C3C8 };
            }
            0x8011C3C8 => {
                p.cycles += 4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0xC;
                p.r[31] = 0x8011C3D8;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x800E5FFC;
                return;
            }
            0x8011C3D8 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011C3EC => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000658)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011C3F8 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011C400 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x8011C420;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800DE5F8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011c420(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011C420 => {
                p.cycles += 2;
                p.r[31] = 0x8011C428;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8011C530;
                return;
            }
            0x8011C428 => {
                p.cycles += 2;
                p.r[31] = 0x8011C430;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800DC88C;
                return;
            }
            0x8011C430 => {
                p.cycles += 22;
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
                p.r[6] = 0u32 | 0x8;
                p.w32(p.r[17].wrapping_add(0x000000B0), p.r[2]);
                p.r[31] = 0x8011C488;
                p.pc = 0x8015465C;
                return;
            }
            0x8011C488 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011C4A0 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x8011C4C0;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800E7EDC;
                return;
            }
            0x8011C4C0 => {
                p.cycles += 22;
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
                p.r[6] = 0u32 | 0x8;
                p.w32(p.r[17].wrapping_add(0x000000B0), p.r[2]);
                p.r[31] = 0x8011C518;
                p.pc = 0x8015465C;
                return;
            }
            0x8011C518 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011C530 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[18] = p.r32(p.r[16].wrapping_add(0x0000010C));
                p.r[3] = p.r8(p.r[16].wrapping_add(0x000000A7)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != 0u32;
                p.r[19] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x8011C8C4 } else { 0x8011C568 };
                if b_taken { return; }
            }
            0x8011C568 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000009C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8011C8C4 } else { 0x8011C578 };
                if b_taken { return; }
            }
            0x8011C578 => {
                p.cycles += 2;
                p.r[31] = 0x8011C580;
                p.pc = 0x800D1C18;
                return;
            }
            0x8011C580 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011C6E4 } else { 0x8011C588 };
                if b_taken { return; }
            }
            0x8011C588 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000D7)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[17] << 2;
                p.pc = if b_taken { 0x8011C648 } else { 0x8011C598 };
                if b_taken { return; }
            }
            0x8011C598 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000B9C);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011C8C4 } else { 0x8011C5B4 };
                if b_taken { return; }
            }
            0x8011C5B4 => {
                p.cycles += 3;
                p.w32(p.r[3].wrapping_add(0x00000000), 0u32);
                p.r[31] = 0x8011C5C0;
                p.pc = 0x800D1C18;
                return;
            }
            0x8011C5C0 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8011C600 } else { 0x8011C5CC };
                if b_taken { return; }
            }
            0x8011C5CC => {
                p.cycles += 2;
                p.r[31] = 0x8011C5D4;
                p.r[4] = 0u32 | 0x2;
                p.pc = 0x800D1C24;
                return;
            }
            0x8011C5D4 => {
                p.cycles += 2;
                p.r[31] = 0x8011C5DC;
                p.pc = 0x800D19E0;
                return;
            }
            0x8011C5DC => {
                p.cycles += 4;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[31] = 0x8011C5EC;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80119CA0;
                return;
            }
            0x8011C5EC => {
                p.cycles += 2;
                p.r[31] = 0x8011C5F4;
                p.pc = 0x800D1B74;
                return;
            }
            0x8011C5F4 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x3;
                p.pc = 0x8011C630;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011c600(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011C600 => {
                p.cycles += 2;
                p.r[31] = 0x8011C608;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x800D1C24;
                return;
            }
            0x8011C608 => {
                p.cycles += 2;
                p.r[31] = 0x8011C610;
                p.pc = 0x800D19E0;
                return;
            }
            0x8011C610 => {
                p.cycles += 4;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x5;
                p.r[31] = 0x8011C620;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80119CA0;
                return;
            }
            0x8011C620 => {
                p.cycles += 2;
                p.r[31] = 0x8011C628;
                p.pc = 0x800D1B74;
                return;
            }
            0x8011C628 => {
                p.cycles += 2;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x6;
                p.pc = 0x8011C630;
            }
            0x8011C630 => {
                p.cycles += 2;
                p.r[31] = 0x8011C638;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80119CA0;
                return;
            }
            0x8011C638 => {
                p.cycles += 2;
                p.r[31] = 0x8011C640;
                p.pc = 0x800FB0B0;
                return;
            }
            0x8011C640 => {
                p.cycles += 2;
                p.pc = 0x8011C8C4;
                return;
            }
            0x8011C648 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000DA)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[17] << 2;
                p.pc = if b_taken { 0x8011C688 } else { 0x8011C658 };
            }
            0x8011C658 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000B9C);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011C8C4 } else { 0x8011C674 };
                if b_taken { return; }
            }
            0x8011C674 => {
                p.cycles += 3;
                p.w32(p.r[3].wrapping_add(0x00000000), 0u32);
                p.r[31] = 0x8011C680;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800FCFA4;
                return;
            }
            0x8011C680 => {
                p.cycles += 2;
                p.pc = 0x8011C8C4;
                return;
            }
            0x8011C688 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000DB)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[17] << 2;
                p.pc = if b_taken { 0x8011C6C8 } else { 0x8011C698 };
            }
            0x8011C698 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000B9C);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011C8C4 } else { 0x8011C6B4 };
                if b_taken { return; }
            }
            0x8011C6B4 => {
                p.cycles += 3;
                p.w32(p.r[3].wrapping_add(0x00000000), 0u32);
                p.r[31] = 0x8011C6C0;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800FCFE4;
                return;
            }
            0x8011C6C0 => {
                p.cycles += 2;
                p.pc = 0x8011C8C4;
                return;
            }
            0x8011C6C8 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000B9C);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x8011C8C4;
                return;
            }
            0x8011C6E4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000D7)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[17] << 2;
                p.pc = if b_taken { 0x8011C754 } else { 0x8011C6F4 };
                if b_taken { return; }
            }
            0x8011C6F4 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000B9C);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011C860 } else { 0x8011C710 };
                if b_taken { return; }
            }
            0x8011C710 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x000005E0)) as u32;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.w32(p.r[3].wrapping_add(0x00000000), 0u32);
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if p.r[18] < 0x00000005 { 1 } else { 0 };
                p.pc = if b_taken { 0x8011C734 } else { 0x8011C724 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011c724(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011C724 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x8011C744 } else { 0x8011C72C };
            }
            0x8011C72C => {
                p.cycles += 2;
                p.r[18] = 0u32 | 0x2;
                p.pc = 0x8011C744;
            }
            0x8011C734 => {
                p.cycles += 3;
                p.r[2] = if p.r[18] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x8011C744 } else { 0x8011C740 };
            }
            0x8011C740 => {
                p.cycles += 1;
                p.r[18] = 0u32 | 0x7;
                p.pc = 0x8011C744;
            }
            0x8011C744 => {
                p.cycles += 2;
                p.r[31] = 0x8011C74C;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800E7380;
                return;
            }
            0x8011C74C => {
                p.cycles += 2;
                p.pc = 0x8011C860;
                return;
            }
            0x8011C754 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000DA)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[17] << 2;
                p.pc = if b_taken { 0x8011C794 } else { 0x8011C764 };
            }
            0x8011C764 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000B9C);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011C860 } else { 0x8011C780 };
                if b_taken { return; }
            }
            0x8011C780 => {
                p.cycles += 3;
                p.w32(p.r[3].wrapping_add(0x00000000), 0u32);
                p.r[31] = 0x8011C78C;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800FCFA4;
                return;
            }
            0x8011C78C => {
                p.cycles += 2;
                p.pc = 0x8011C860;
                return;
            }
            0x8011C794 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000DB)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[17] << 2;
                p.pc = if b_taken { 0x8011C7D4 } else { 0x8011C7A4 };
            }
            0x8011C7A4 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000B9C);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011C860 } else { 0x8011C7C0 };
                if b_taken { return; }
            }
            0x8011C7C0 => {
                p.cycles += 3;
                p.w32(p.r[3].wrapping_add(0x00000000), 0u32);
                p.r[31] = 0x8011C7CC;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800FCFE4;
                return;
            }
            0x8011C7CC => {
                p.cycles += 2;
                p.pc = 0x8011C860;
                return;
            }
            0x8011C7D4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000E6)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[17] << 2;
                p.pc = if b_taken { 0x8011C80C } else { 0x8011C7E4 };
            }
            0x8011C7E4 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000B9C);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011C860 } else { 0x8011C800 };
                if b_taken { return; }
            }
            0x8011C800 => {
                p.cycles += 3;
                p.w32(p.r[3].wrapping_add(0x00000000), 0u32);
                p.pc = 0x8011C860;
                return;
            }
            0x8011C80C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000D9)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[17] << 2;
                p.pc = if b_taken { 0x8011C84C } else { 0x8011C81C };
                if b_taken { return; }
            }
            0x8011C81C => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000B9C);
                p.r[16] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011C860 } else { 0x8011C838 };
                if b_taken { return; }
            }
            0x8011C838 => {
                p.cycles += 2;
                p.r[31] = 0x8011C840;
                p.pc = 0x800D1BB8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011c840(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011C840 => {
                p.cycles += 3;
                p.w32(p.r[16].wrapping_add(0x00000000), 0u32);
                p.pc = 0x8011C860;
            }
            0x8011C84C => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000B9C);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x8011C860;
            }
            0x8011C860 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x000005E0)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8011C890 } else { 0x8011C870 };
            }
            0x8011C870 => {
                p.cycles += 2;
                p.r[31] = 0x8011C878;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8014A6A8;
                return;
            }
            0x8011C878 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8011C8C4 } else { 0x8011C884 };
            }
            0x8011C884 => {
                p.cycles += 3;
                p.w8(p.r[28].wrapping_add(0x000005E0), p.r[2] as u8);
                p.pc = 0x8011C8C4;
            }
            0x8011C890 => {
                p.cycles += 2;
                let b_taken = p.r[18] == p.r[19];
                p.r[2] = 0u32 | 0x4;
                p.pc = if b_taken { 0x8011C8C4 } else { 0x8011C898 };
            }
            0x8011C898 => {
                p.cycles += 2;
                let b_taken = p.r[18] != p.r[2];
                p.r[4] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8011C8BC } else { 0x8011C8A0 };
            }
            0x8011C8A0 => {
                p.cycles += 2;
                p.r[31] = 0x8011C8A8;
                p.pc = 0x800D1C00;
                return;
            }
            0x8011C8A8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8011C8BC } else { 0x8011C8B0 };
            }
            0x8011C8B0 => {
                p.cycles += 2;
                p.r[31] = 0x8011C8B8;
                p.pc = 0x800D1BB8;
                return;
            }
            0x8011C8B8 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011C8BC;
            }
            0x8011C8BC => {
                p.cycles += 2;
                p.r[31] = 0x8011C8C4;
                p.pc = 0x800D1B94;
                return;
            }
            0x8011C8C4 => {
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
            0x8011C8E4 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.r[10] = p.r[4].wrapping_add(0u32);
                p.r[12] = p.r[5].wrapping_add(0u32);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000640));
                p.r[9] = 0u32 | 0x7FFF;
                p.r[6] = 0u32.wrapping_add(0u32);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[8] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8011C97C } else { 0x8011C904 };
                if b_taken { return; }
            }
            0x8011C904 => {
                p.cycles += 2;
                p.r[11] = p.r[2].wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011C90C;
            }
            0x8011C90C => {
                p.cycles += 11;
                p.r[3] = p.r32(p.r[10].wrapping_add(0x00000000));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[7]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFF820C));
                p.r[2] = p.r32(p.r[10].wrapping_add(0x00000004));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[7]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0xFFFF8210));
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8011C93C } else { 0x8011C938 };
            }
            0x8011C938 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8011C93C;
            }
            0x8011C93C => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8011C94C } else { 0x8011C948 };
                if b_taken { return; }
            }
            0x8011C948 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8011C94C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011c94c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011C94C => {
                p.cycles += 4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = if (p.r[3] as i32) < (p.r[9] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011C96C } else { 0x8011C95C };
            }
            0x8011C95C => {
                p.cycles += 2;
                let b_taken = p.r[6] == p.r[12];
                p.pc = if b_taken { 0x8011C96C } else { 0x8011C964 };
            }
            0x8011C964 => {
                p.cycles += 2;
                p.r[8] = p.r[6].wrapping_add(0u32);
                p.r[9] = p.r[3].wrapping_add(0u32);
                p.pc = 0x8011C96C;
            }
            0x8011C96C => {
                p.cycles += 4;
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[2] = if (p.r[6] as i32) < (p.r[11] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = p.r[7].wrapping_add(0x00000814);
                p.pc = if b_taken { 0x8011C90C } else { 0x8011C97C };
                if b_taken { return; }
            }
            0x8011C97C => {
                p.cycles += 4;
                p.r[2] = p.r[8].wrapping_add(0u32);
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011C98C => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.r[10] = p.r[4].wrapping_add(0u32);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[9] = 0u32 | 0x7FFF;
                p.r[7] = 0u32.wrapping_add(0u32);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[8] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8011CA30 } else { 0x8011C9A8 };
            }
            0x8011C9A8 => {
                p.cycles += 2;
                p.r[11] = p.r[2].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011C9B0;
            }
            0x8011C9B0 => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF90FC));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x8011CA20 } else { 0x8011C9C8 };
            }
            0x8011C9C8 => {
                p.cycles += 11;
                p.r[3] = p.r32(p.r[10].wrapping_add(0x00000000));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFF9298));
                p.r[2] = p.r32(p.r[10].wrapping_add(0x00000004));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0xFFFF929C));
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8011C9F8 } else { 0x8011C9F4 };
            }
            0x8011C9F4 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8011C9F8;
            }
            0x8011C9F8 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8011CA08 } else { 0x8011CA04 };
            }
            0x8011CA04 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8011CA08;
            }
            0x8011CA08 => {
                p.cycles += 4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = if (p.r[3] as i32) < (p.r[9] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011CA20 } else { 0x8011CA18 };
            }
            0x8011CA18 => {
                p.cycles += 2;
                p.r[8] = p.r[7].wrapping_add(0u32);
                p.r[9] = p.r[3].wrapping_add(0u32);
                p.pc = 0x8011CA20;
            }
            0x8011CA20 => {
                p.cycles += 4;
                p.r[7] = p.r[7].wrapping_add(0x00000001);
                p.r[2] = if (p.r[7] as i32) < (p.r[11] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[6].wrapping_add(0x00000854);
                p.pc = if b_taken { 0x8011C9B0 } else { 0x8011CA30 };
                if p.cycles >= p.next_event { return; }
            }
            0x8011CA30 => {
                p.cycles += 4;
                p.r[2] = p.r[8].wrapping_add(0u32);
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011CA40 => {
                p.cycles += 22;
                p.r[2] = p.r[4] << 7;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF820C));
                                p.w32(p.r[5].wrapping_add(0x00000000), p.r[3]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF8210));
                                p.w32(p.r[5].wrapping_add(0x00000004), p.r[3]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF8214));
                                p.w32(p.r[5].wrapping_add(0x00000008), p.r[2]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011CA98 => {
                p.cycles += 24;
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
                                p.w32(p.r[5].wrapping_add(0x00000000), p.r[3]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF929C));
                                p.w32(p.r[5].wrapping_add(0x00000004), p.r[3]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF92A0));
                                p.w32(p.r[5].wrapping_add(0x00000008), p.r[2]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011CAF8 => {
                p.cycles += 22;
                p.r[2] = p.r[4] << 7;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF8218));
                                p.w16(p.r[5].wrapping_add(0x00000000), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF821C));
                                p.w16(p.r[5].wrapping_add(0x00000002), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF8220));
                                p.w16(p.r[5].wrapping_add(0x00000004), p.r[2] as u16);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011CB50 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000FEC);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011cb70(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011CB70 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[4] << 2;
                p.pc = if b_taken { 0x8011CB94 } else { 0x8011CB84 };
            }
            0x8011CB84 => {
                p.cycles += 4;
                p.r[2] = 0x80190000;
                p.r[2] = p.r[2].wrapping_add(0xFFFF8B38);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.pc = 0x8011CB94;
            }
            0x8011CB94 => {
                p.cycles += 7;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFF8B38);
                p.r[2] = p.r[4] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011CBB0 => {
                p.cycles += 8;
                p.r[4] = p.r[4] << 16;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x0000100C);
                p.r[4] = ((p.r[4] as i32) >> 14) as u32;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[4].wrapping_add(0x00000000), 0u32);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011CBD0 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x8011CBE4;
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.pc = 0x8015531C;
                return;
            }
            0x8011CBE4 => {
                p.cycles += 13;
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
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x8011CC1C } else { 0x8011CC18 };
            }
            0x8011CC18 => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x0000001F);
                p.pc = 0x8011CC1C;
            }
            0x8011CC1C => {
                p.cycles += 15;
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
                p.pc = if b_taken { 0x8011CC5C } else { 0x8011CC58 };
            }
            0x8011CC58 => {
                p.cycles += 1;
                p.on_break(0x8011CC58);
                return;
            }
            0x8011CC5C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8011CC74 } else { 0x8011CC68 };
            }
            0x8011CC68 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x8011CC74 } else { 0x8011CC70 };
            }
            0x8011CC70 => {
                p.cycles += 1;
                p.on_break(0x8011CC70);
                return;
            }
            0x8011CC74 => {
                p.cycles += 10;
                p.r[5] = p.lo;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x0000100C);
                p.r[2] = p.r[16] << 2;
                p.r[16] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.r[3] = p.r[5].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8011CCA0 } else { 0x8011CC9C };
            }
            0x8011CC9C => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8011CCA0;
            }
            0x8011CCA0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[3] as i32) < 11 { 1 } else { 0 };
                p.pc = if b_taken { 0x8011CCB8 } else { 0x8011CCAC };
            }
            0x8011CCAC => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[6] = 0u32 | 0x46;
                p.pc = 0x8011CCE8;
                return;
            }
            0x8011CCB8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[3] as i32) < 6 { 1 } else { 0 };
                p.pc = if b_taken { 0x8011CCCC } else { 0x8011CCC0 };
            }
            0x8011CCC0 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[6] = 0u32 | 0x50;
                p.pc = 0x8011CCE8;
                return;
            }
            0x8011CCCC => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8011CCE0 } else { 0x8011CCD4 };
                if b_taken { return; }
            }
            0x8011CCD4 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[6] = 0u32 | 0x5A;
                p.pc = 0x8011CCE8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011cce0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011CCE0 => {
                p.cycles += 2;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[6] = 0u32 | 0x5F;
                p.pc = 0x8011CCE8;
            }
            0x8011CCE8 => {
                p.cycles += 2;
                p.r[31] = 0x8011CCF0;
                p.pc = 0x80156C70;
                return;
            }
            0x8011CCF0 => {
                p.cycles += 6;
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011CD08 => {
                p.cycles += 14;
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
                p.r[2] = 0u32 | 0x7;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x8011CD80 } else { 0x8011CD40 };
            }
            0x8011CD40 => {
                p.cycles += 2;
                p.r[31] = 0x8011CD48;
                p.pc = 0x8015531C;
                return;
            }
            0x8011CD48 => {
                p.cycles += 14;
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
                p.pc = 0x8011CD94;
            }
            0x8011CD80 => {
                p.cycles += 2;
                p.r[31] = 0x8011CD88;
                p.pc = 0x8015531C;
                return;
            }
            0x8011CD88 => {
                p.cycles += 3;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0xFFFF81F6)) as i16 as i32) as u32;
                p.pc = 0x8011CD94;
            }
            0x8011CD94 => {
                p.cycles += 3;
                                let b_taken = (p.r[3] as i32) >= 0;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x8011CDA4 } else { 0x8011CDA0 };
            }
            0x8011CDA0 => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x0000001F);
                p.pc = 0x8011CDA4;
            }
            0x8011CDA4 => {
                p.cycles += 15;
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
                p.pc = if b_taken { 0x8011CDE4 } else { 0x8011CDE0 };
            }
            0x8011CDE0 => {
                p.cycles += 1;
                p.on_break(0x8011CDE0);
                return;
            }
            0x8011CDE4 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8011CDFC } else { 0x8011CDF0 };
            }
            0x8011CDF0 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x8011CDFC } else { 0x8011CDF8 };
            }
            0x8011CDF8 => {
                p.cycles += 1;
                p.on_break(0x8011CDF8);
                return;
            }
            0x8011CDFC => {
                p.cycles += 6;
                p.r[2] = p.lo;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011CE14 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x8011CE28;
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.pc = 0x8015531C;
                return;
            }
            0x8011CE28 => {
                p.cycles += 13;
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
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x8011CE60 } else { 0x8011CE5C };
            }
            0x8011CE5C => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x0000001F);
                p.pc = 0x8011CE60;
            }
            0x8011CE60 => {
                p.cycles += 15;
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
                p.pc = if b_taken { 0x8011CEA0 } else { 0x8011CE9C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011ce9c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011CE9C => {
                p.cycles += 1;
                p.on_break(0x8011CE9C);
                return;
            }
            0x8011CEA0 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8011CEB8 } else { 0x8011CEAC };
            }
            0x8011CEAC => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x8011CEB8 } else { 0x8011CEB4 };
            }
            0x8011CEB4 => {
                p.cycles += 1;
                p.on_break(0x8011CEB4);
                return;
            }
            0x8011CEB8 => {
                p.cycles += 6;
                p.r[2] = p.lo;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011CED0 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000614));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011CEDC => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000640));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011CEE8 => {
                p.cycles += 9;
                p.r[2] = p.r[4] << 7;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00007B10);
                let j_tgt = p.r[31];
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.pc = j_tgt;
                return;
            }
            0x8011CF0C => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[6] = p.r[4].wrapping_add(0u32);
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x000079FC);
                p.r[2] = p.r[6] << 2;
                p.r[4] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x8011CF90 } else { 0x8011CF38 };
            }
            0x8011CF38 => {
                p.cycles += 14;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[5].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[4] = p.r[6] << 5;
                p.r[4] = p.r[4].wrapping_add(p.r[6]);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[6]);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[6]);
                p.r[4] = p.r[4] << 2;
                p.r[2] = 0x80190000;
                p.r[2] = p.r[2].wrapping_add(0xFFFF9298);
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[31] = 0x8011CF70;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8011C8E4;
                return;
            }
            0x8011CF70 => {
                p.cycles += 8;
                p.r[3] = p.r[2] << 7;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00007B10);
                p.r[3] = p.r[3] << 2;
                p.pc = 0x8011CFC0;
            }
            0x8011CF90 => {
                p.cycles += 12;
                p.w8(p.r[5].wrapping_add(0x00000000), 0u32 as u8);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[3] = p.r[2] << 5;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[2] = 0x80190000;
                p.r[2] = p.r[2].wrapping_add(0xFFFF8B5C);
                p.pc = 0x8011CFC0;
            }
            0x8011CFC0 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x8011CFD0 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00007A5C);
                p.r[3] = p.r[4] << 2;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[6] = p.r32(p.r[2].wrapping_add(0x00000000));
                                let b_taken = (p.r[6] as i32) < 0;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8011D074 } else { 0x8011CFF0 };
            }
            0x8011CFF0 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00007A20);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[6] << 7;
                p.pc = if b_taken { 0x8011D038 } else { 0x8011D00C };
            }
            0x8011D00C => {
                p.cycles += 11;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00007B10);
                p.r[7] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[5].wrapping_add(0x00000000), p.r[2] as u8);
                p.pc = 0x8011D074;
            }
            0x8011D038 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x8011D074 } else { 0x8011D048 };
            }
            0x8011D048 => {
                p.cycles += 11;
                p.r[2] = p.r[6] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFF8B5C);
                p.r[7] = p.r[2].wrapping_add(p.r[3]);
                p.w8(p.r[5].wrapping_add(0x00000000), 0u32 as u8);
                p.pc = 0x8011D074;
            }
            0x8011D074 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[7].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x8011D07C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000640));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8011D0CC } else { 0x8011D08C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011d08c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011D08C => {
                p.cycles += 4;
                p.r[7] = p.r[2].wrapping_add(0u32);
                p.r[6] = 0x80180000;
                p.r[6] = p.r[6].wrapping_add(0x00007B10);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011D09C;
            }
            0x8011D09C => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00007B12)) as i16 as i32) as u32;
                                let b_taken = p.r[2] != p.r[4];
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8011D0BC } else { 0x8011D0B4 };
            }
            0x8011D0B4 => {
                p.cycles += 2;
                p.r[2] = p.r[6].wrapping_add(0u32);
                p.pc = 0x8011D0D4;
            }
            0x8011D0BC => {
                p.cycles += 4;
                p.r[6] = p.r[6].wrapping_add(0x00000814);
                p.r[2] = if (p.r[3] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x00000814);
                p.pc = if b_taken { 0x8011D09C } else { 0x8011D0CC };
                if p.cycles >= p.next_event { return; }
            }
            0x8011D0CC => {
                p.cycles += 2;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00007B10);
                p.pc = 0x8011D0D4;
            }
            0x8011D0D4 => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011D0E0 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011D0EC => {
                p.cycles += 3;
                p.r[2] = if p.r[4] < 0x00000009 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8011D0FC } else { 0x8011D0F8 };
            }
            0x8011D0F8 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011D0FC;
            }
            0x8011D0FC => {
                p.cycles += 11;
                p.r[2] = p.r[4] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFF8B5C);
                let j_tgt = p.r[31];
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.pc = j_tgt;
                return;
            }
            0x8011D128 => {
                p.cycles += 13;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005D8));
                                p.r[2] = p.r[3] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFF8B5C);
                let j_tgt = p.r[31];
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.pc = j_tgt;
                return;
            }
            0x8011D15C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000614));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8011D1AC } else { 0x8011D16C };
            }
            0x8011D16C => {
                p.cycles += 5;
                p.r[7] = p.r[2].wrapping_add(0u32);
                p.r[6] = 0x80180000;
                p.r[6] = p.r[6].wrapping_add(0x00007AD4);
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00007A98);
                p.pc = 0x8011D180;
            }
            0x8011D180 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                let b_taken = p.r[2] != p.r[4];
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8011D19C } else { 0x8011D190 };
            }
            0x8011D190 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.pc = 0x8011D1C0;
            }
            0x8011D19C => {
                p.cycles += 4;
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                p.r[2] = if (p.r[5] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8011D180 } else { 0x8011D1AC };
                if p.cycles >= p.next_event { return; }
            }
            0x8011D1AC => {
                p.cycles += 5;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00007AD4);
                p.r[2] = p.r[5] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.pc = 0x8011D1C0;
            }
            0x8011D1C0 => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011D1CC => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000614));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.r[8] = 0u32.wrapping_add(0u32);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[9] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8011D270 } else { 0x8011D1E0 };
                if b_taken { return; }
            }
            0x8011D1E0 => {
                p.cycles += 7;
                p.r[11] = 0u32 | 0x1;
                p.r[7] = 0x80180000;
                p.r[7] = p.r[7].wrapping_add(0x00007A5C);
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00007A20);
                p.r[10] = 0x80180000;
                p.r[10] = p.r[10].wrapping_add(0x00007AD4);
                p.pc = 0x8011D1FC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011d1fc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011D1FC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[10].wrapping_add(0x00000000));
                                let b_taken = p.r[2] != p.r[4];
                p.pc = if b_taken { 0x8011D248 } else { 0x8011D20C };
            }
            0x8011D20C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8011D228 } else { 0x8011D21C };
            }
            0x8011D21C => {
                p.cycles += 3;
                p.w8(p.r[5].wrapping_add(0x00000000), p.r[11] as u8);
                p.pc = 0x8011D23C;
            }
            0x8011D228 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                let b_taken = p.r[2] != p.r[11];
                p.pc = if b_taken { 0x8011D248 } else { 0x8011D238 };
            }
            0x8011D238 => {
                p.cycles += 1;
                p.w8(p.r[5].wrapping_add(0x00000000), 0u32 as u8);
                p.pc = 0x8011D23C;
            }
            0x8011D23C => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000000));
                p.r[8] = 0u32 | 0x1;
                p.w32(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x8011D248;
            }
            0x8011D248 => {
                p.cycles += 7;
                p.r[7] = p.r[7].wrapping_add(0x00000004);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000614));
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.r[9] = p.r[9].wrapping_add(0x00000001);
                p.r[2] = if (p.r[9] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[10] = p.r[10].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8011D270 } else { 0x8011D264 };
            }
            0x8011D264 => {
                p.cycles += 3;
                p.r[2] = p.r[8] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011D1FC } else { 0x8011D270 };
                if p.cycles >= p.next_event { return; }
            }
            0x8011D270 => {
                p.cycles += 4;
                p.r[2] = p.r[8].wrapping_add(0u32);
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011D280 => {
                p.cycles += 5;
                p.r[5] = p.r[5] & 0xFF;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFD650);
                let b_taken = p.r[5] == 0u32;
                p.r[2] = p.r[4] << 2;
                p.pc = if b_taken { 0x8011D29C } else { 0x8011D294 };
            }
            0x8011D294 => {
                p.cycles += 2;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00000FF4);
                p.pc = 0x8011D29C;
            }
            0x8011D29C => {
                p.cycles += 11;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00007AD4);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000118));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011D2C8 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000614));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.r[7] = 0u32.wrapping_add(0u32);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[8] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8011D378 } else { 0x8011D2DC };
                if b_taken { return; }
            }
            0x8011D2DC => {
                p.cycles += 7;
                p.r[11] = 0u32 | 0x1;
                p.r[10] = 0x80180000;
                p.r[10] = p.r[10].wrapping_add(0x00007A5C);
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00007A20);
                p.r[9] = 0x80180000;
                p.r[9] = p.r[9].wrapping_add(0x00007AD4);
                p.pc = 0x8011D2F8;
            }
            0x8011D2F8 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[9].wrapping_add(0x00000000));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000118));
                                let b_taken = p.r[2] != p.r[4];
                p.pc = if b_taken { 0x8011D350 } else { 0x8011D310 };
                if b_taken { return; }
            }
            0x8011D310 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8011D32C } else { 0x8011D320 };
            }
            0x8011D320 => {
                p.cycles += 3;
                p.w8(p.r[5].wrapping_add(0x00000000), p.r[11] as u8);
                p.r[7] = 0u32 | 0x1;
                p.pc = 0x8011D344;
            }
            0x8011D32C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                let b_taken = p.r[2] != p.r[11];
                p.pc = if b_taken { 0x8011D344 } else { 0x8011D33C };
            }
            0x8011D33C => {
                p.cycles += 2;
                p.w8(p.r[5].wrapping_add(0x00000000), 0u32 as u8);
                p.r[7] = 0u32 | 0x1;
                p.pc = 0x8011D344;
            }
            0x8011D344 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[10].wrapping_add(0x00000000));
                                p.w32(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x8011D350;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

