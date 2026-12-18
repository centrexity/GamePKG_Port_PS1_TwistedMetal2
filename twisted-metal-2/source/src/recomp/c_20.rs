// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800EC540 {
        if v_pc >= 0x800EBB1C && v_pc <= 0x800EBC50 { f_800ebb1c(p); return; }
        if v_pc >= 0x800EBC78 && v_pc <= 0x800EBD84 { f_800ebc78(p); return; }
        if v_pc >= 0x800EBD94 && v_pc <= 0x800EBE74 { f_800ebd94(p); return; }
        if v_pc >= 0x800EBE88 && v_pc <= 0x800EBFE4 { f_800ebe88(p); return; }
        if v_pc >= 0x800EBFEC && v_pc <= 0x800EC160 { f_800ebfec(p); return; }
        if v_pc >= 0x800EC164 && v_pc <= 0x800EC2AC { f_800ec164(p); return; }
        if v_pc >= 0x800EC2BC && v_pc <= 0x800EC3DC { f_800ec2bc(p); return; }
        if v_pc >= 0x800EC3E0 && v_pc <= 0x800EC534 { f_800ec3e0(p); return; }
    } else {
        if v_pc >= 0x800EC540 && v_pc <= 0x800EC6F4 { f_800ec540(p); return; }
        if v_pc >= 0x800EC6FC && v_pc <= 0x800EC85C { f_800ec6fc(p); return; }
        if v_pc >= 0x800EC868 && v_pc <= 0x800EC9EC { f_800ec868(p); return; }
        if v_pc >= 0x800ECA04 && v_pc <= 0x800ECB6C { f_800eca04(p); return; }
        if v_pc >= 0x800ECB70 && v_pc <= 0x800ECCEC { f_800ecb70(p); return; }
        if v_pc >= 0x800ECD08 && v_pc <= 0x800ECE54 { f_800ecd08(p); return; }
        if v_pc >= 0x800ECE64 && v_pc <= 0x800ECFC0 { f_800ece64(p); return; }
        if v_pc >= 0x800ECFCC && v_pc <= 0x800ED19C { f_800ecfcc(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800ebb1c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EBB1C => {
                p.cycles += 3;
                p.w8(p.r[16].wrapping_add(0x00000054), p.r[2] as u8);
                p.pc = 0x800EBB5C;
            }
            0x800EBB28 => {
                p.cycles += 2;
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EBB5C } else { 0x800EBB30 };
            }
            0x800EBB30 => {
                p.cycles += 4;
                p.w8(p.r[16].wrapping_add(0x00000053), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000045), p.r[2] as u8);
                p.pc = 0x800EBB5C;
            }
            0x800EBB40 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000459)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EBB5C } else { 0x800EBB50 };
            }
            0x800EBB50 => {
                p.cycles += 1;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800EBB54;
            }
            0x800EBB54 => {
                p.cycles += 2;
                p.r[31] = 0x800EBB5C;
                p.pc = 0x800EB5F4;
                return;
            }
            0x800EBB5C => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800EBB74 => {
                p.cycles += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800EBBB4;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CF0C;
                return;
            }
            0x800EBBB4 => {
                p.cycles += 4;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                p.r[21] = 0u32.wrapping_add(0u32);
                let b_taken = p.r[3] == 0u32;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EBBDC } else { 0x800EBBC4 };
            }
            0x800EBBC4 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x000000C8)) as u32;
                p.r[22] = p.r[4].wrapping_add(0x000006DC);
                p.r[17] = p.r[4].wrapping_add(0x0000014C);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000090));
                p.r[2] = p.r[2] << 16;
                p.pc = 0x800EBBF0;
            }
            0x800EBBDC => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000046A)) as u32;
                p.r[22] = p.r[4].wrapping_add(0x0000071C);
                p.r[17] = p.r[4].wrapping_add(0x000004FC);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[2] = p.r[2] << 16;
                p.pc = 0x800EBBF0;
            }
            0x800EBBF0 => {
                p.cycles += 2;
                p.r[31] = 0x800EBBF8;
                p.r[19] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x80129AF8;
                return;
            }
            0x800EBBF8 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x5;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800EBC50 } else { 0x800EBC04 };
            }
            0x800EBC04 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[31] = 0x800EBC10;
                p.pc = 0x8011D854;
                return;
            }
            0x800EBC10 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EBC40 } else { 0x800EBC1C };
            }
            0x800EBC1C => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000046A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[19] != p.r[2];
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EBC44 } else { 0x800EBC34 };
            }
            0x800EBC34 => {
                p.cycles += 3;
                p.w8(p.r[16].wrapping_add(0x0000003B), p.r[2] as u8);
                p.pc = 0x800EBC44;
            }
            0x800EBC40 => {
                p.cycles += 1;
                p.w8(p.r[16].wrapping_add(0x0000003B), 0u32 as u8);
                p.pc = 0x800EBC44;
            }
            0x800EBC44 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000003B)) as u32;
                p.pc = 0x800EBE48;
                return;
            }
            0x800EBC50 => {
                p.cycles += 10;
                p.r[2] = p.r16(p.r[22].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000B8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[3] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800EBC9C } else { 0x800EBC78 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ebc78(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EBC78 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000455)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EBCA4 } else { 0x800EBC88 };
            }
            0x800EBC88 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000468)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800EBCA4 } else { 0x800EBC9C };
            }
            0x800EBC9C => {
                p.cycles += 2;
                p.r[21] = 0u32.wrapping_add(0u32);
                p.pc = 0x800EBE18;
                return;
            }
            0x800EBCA4 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                p.r[3] = 0u32 | 0x1;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800EBE18 } else { 0x800EBCBC };
                if b_taken { return; }
            }
            0x800EBCBC => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000046A)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000744));
                p.r[3] = p.r32(p.r[22].wrapping_add(0x00000028));
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000474)) as u32;
                p.r[20] = p.r[4].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 16;
                let b_taken = p.r[5] != 0u32;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = if b_taken { 0x800EBE18 } else { 0x800EBCDC };
                if b_taken { return; }
            }
            0x800EBCDC => {
                p.cycles += 2;
                p.r[31] = 0x800EBCE4;
                p.pc = 0x8011D514;
                return;
            }
            0x800EBCE4 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EBD08 } else { 0x800EBCF0 };
            }
            0x800EBCF0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[19] = p.r[17].wrapping_add(0u32);
                p.r[2] = if (p.r[2] as i32) < 601 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = 0u32 | 0xC80;
                p.pc = if b_taken { 0x800EBD08 } else { 0x800EBD04 };
            }
            0x800EBD04 => {
                p.cycles += 1;
                p.r[20] = 0u32.wrapping_add(0u32);
                p.pc = 0x800EBD08;
            }
            0x800EBD08 => {
                p.cycles += 2;
                let b_taken = p.r[17] == p.r[19];
                p.r[3] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EBD98 } else { 0x800EBD10 };
                if b_taken { return; }
            }
            0x800EBD10 => {
                p.cycles += 2;
                p.r[31] = 0x800EBD18;
                p.pc = 0x80129AF8;
                return;
            }
            0x800EBD18 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x5;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800EBD38 } else { 0x800EBD24 };
            }
            0x800EBD24 => {
                p.cycles += 5;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAA60)) as u32;
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.pc = 0x800EBD94;
                return;
            }
            0x800EBD38 => {
                p.cycles += 3;
                p.r[2] = if (p.r[20] as i32) < 401 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EBD84 } else { 0x800EBD44 };
            }
            0x800EBD44 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000024)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800EBD60 } else { 0x800EBD5C };
            }
            0x800EBD5C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800EBD60;
            }
            0x800EBD60 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 796 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EBD7C } else { 0x800EBD6C };
            }
            0x800EBD6C => {
                p.cycles += 4;
                p.r[18] = 0u32 | 0x640;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = p.r[3] & 0xFF;
                p.pc = 0x800EBD9C;
                return;
            }
            0x800EBD7C => {
                p.cycles += 2;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = 0x800EBD98;
                return;
            }
            0x800EBD84 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000047A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = if (0u32 as i32) < (p.r[2] as i32) { 1 } else { 0 };
                p.pc = 0x800EBD94;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ebd94(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EBD94 => {
                p.cycles += 1;
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800EBD98;
            }
            0x800EBD98 => {
                p.cycles += 1;
                p.r[2] = p.r[3] & 0xFF;
                p.pc = 0x800EBD9C;
            }
            0x800EBD9C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EBE18 } else { 0x800EBDA4 };
            }
            0x800EBDA4 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000524)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[20] as i32) < -199 { 1 } else { 0 };
                p.pc = if b_taken { 0x800EBE18 } else { 0x800EBDC0 };
            }
            0x800EBDC0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EBE18 } else { 0x800EBDC8 };
            }
            0x800EBDC8 => {
                p.cycles += 2;
                p.r[31] = 0x800EBDD0;
                p.pc = 0x8011D508;
                return;
            }
            0x800EBDD0 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[18] as i32) < 320 { 1 } else { 0 };
                p.pc = if b_taken { 0x800EBDE4 } else { 0x800EBDDC };
            }
            0x800EBDDC => {
                p.cycles += 2;
                p.r[18] = p.r[18] << 1;
                p.r[2] = if (p.r[18] as i32) < 320 { 1 } else { 0 };
                p.pc = 0x800EBDE4;
            }
            0x800EBDE4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[18] as i32) < 4801 { 1 } else { 0 };
                p.pc = if b_taken { 0x800EBDF4 } else { 0x800EBDEC };
            }
            0x800EBDEC => {
                p.cycles += 2;
                p.r[18] = 0u32 | 0x140;
                p.pc = 0x800EBE00;
            }
            0x800EBDF4 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EBE00 } else { 0x800EBDFC };
            }
            0x800EBDFC => {
                p.cycles += 1;
                p.r[18] = 0u32 | 0x12C0;
                p.pc = 0x800EBE00;
            }
            0x800EBE00 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.r[2] = if (p.r[2] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EBE18 } else { 0x800EBE14 };
            }
            0x800EBE14 => {
                p.cycles += 1;
                p.r[21] = 0u32 | 0x1;
                p.pc = 0x800EBE18;
            }
            0x800EBE18 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[2] = 0u32 | 0xF0;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = p.r[21].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EBE48 } else { 0x800EBE28 };
            }
            0x800EBE28 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800EBE34;
                p.r[5] = p.r[22].wrapping_add(0u32);
                p.pc = 0x800EBE74;
                return;
            }
            0x800EBE34 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[21].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EBE48 } else { 0x800EBE40 };
            }
            0x800EBE40 => {
                p.cycles += 2;
                p.r[21] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r[21].wrapping_add(0u32);
                p.pc = 0x800EBE48;
            }
            0x800EBE48 => {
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
            0x800EBE74 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000024));
                                p.r[2] = if (p.r[2] as i32) < -12000 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EBFEC } else { 0x800EBE88 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ebe88(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EBE88 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000024));
                                p.r[2] = if (p.r[2] as i32) < -9840 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EBECC } else { 0x800EBE9C };
            }
            0x800EBE9C => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000020));
                                p.r[2] = if (p.r[2] as i32) < -8000 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EBFEC } else { 0x800EBEB0 };
                if b_taken { return; }
            }
            0x800EBEB0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000020));
                                p.r[2] = if (p.r[2] as i32) < 9601 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EBFF0 } else { 0x800EBEC4 };
                if b_taken { return; }
            }
            0x800EBEC4 => {
                p.cycles += 2;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = 0x800EBFF0;
                return;
            }
            0x800EBECC => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000024));
                                p.r[2] = if (p.r[2] as i32) < 801 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EBF04 } else { 0x800EBEE0 };
            }
            0x800EBEE0 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000046A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EBFF0 } else { 0x800EBEFC };
                if b_taken { return; }
            }
            0x800EBEFC => {
                p.cycles += 2;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = 0x800EBFF0;
                return;
            }
            0x800EBF04 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000024));
                                p.r[2] = if (p.r[2] as i32) < -8799 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EBF74 } else { 0x800EBF18 };
            }
            0x800EBF18 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000024));
                                p.r[2] = if (p.r[2] as i32) < -5600 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EBF74 } else { 0x800EBF2C };
            }
            0x800EBF2C => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000020));
                                p.r[2] = if (p.r[2] as i32) < 4321 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EBF54 } else { 0x800EBF40 };
            }
            0x800EBF40 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000024));
                                p.r[2] = if (p.r[2] as i32) < 5280 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EBFEC } else { 0x800EBF54 };
                if b_taken { return; }
            }
            0x800EBF54 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000020));
                                p.r[2] = if (p.r[2] as i32) < -5279 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EBFF0 } else { 0x800EBF68 };
                if b_taken { return; }
            }
            0x800EBF68 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000024));
                p.r[2] = if (p.r[2] as i32) < -4320 { 1 } else { 0 };
                p.pc = 0x800EBFE4;
            }
            0x800EBF74 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000740));
                                p.r[2] = if (p.r[2] as i32) < -8799 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EBFF0 } else { 0x800EBF88 };
                if b_taken { return; }
            }
            0x800EBF88 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000740));
                                p.r[2] = if (p.r[2] as i32) < -5600 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EBFF0 } else { 0x800EBF9C };
                if b_taken { return; }
            }
            0x800EBF9C => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000073C));
                                p.r[2] = if (p.r[2] as i32) < 4321 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EBFC4 } else { 0x800EBFB0 };
            }
            0x800EBFB0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000740));
                                p.r[2] = if (p.r[2] as i32) < 5280 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EBFEC } else { 0x800EBFC4 };
                if b_taken { return; }
            }
            0x800EBFC4 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000073C));
                                p.r[2] = if (p.r[2] as i32) < -5279 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EBFF0 } else { 0x800EBFD8 };
                if b_taken { return; }
            }
            0x800EBFD8 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000740));
                                p.r[2] = if (p.r[2] as i32) < -4320 { 1 } else { 0 };
                p.pc = 0x800EBFE4;
            }
            0x800EBFE4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EBFF0 } else { 0x800EBFEC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ebfec(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EBFEC => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = 0x800EBFF0;
            }
            0x800EBFF0 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x800EBFF8 => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800EC024;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CF0C;
                return;
            }
            0x800EC024 => {
                p.cycles += 4;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[3] != 0u32;
                p.r[16] = p.r[2].wrapping_add(0x000006DC);
                p.pc = if b_taken { 0x800EC038 } else { 0x800EC034 };
            }
            0x800EC034 => {
                p.cycles += 1;
                p.r[16] = p.r[2].wrapping_add(0x0000071C);
                p.pc = 0x800EC038;
            }
            0x800EC038 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000750));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[4] = p.r[29].wrapping_add(0x00000014);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800EC050;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800EC050 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000003C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EC160 } else { 0x800EC060 };
            }
            0x800EC060 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000014));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800EC074 } else { 0x800EC070 };
            }
            0x800EC070 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800EC074;
            }
            0x800EC074 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 1024 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EC0A8 } else { 0x800EC080 };
            }
            0x800EC080 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800EC0A8 } else { 0x800EC094 };
            }
            0x800EC094 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x800EC164;
                return;
            }
            0x800EC0A8 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                p.pc = if b_taken { 0x800EC160 } else { 0x800EC0BC };
            }
            0x800EC0BC => {
                p.cycles += 6;
                p.r[16] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                p.r[18] = 0x51EB0000;
                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                let b_taken = (p.r[16] as i32) >= 0;
                p.pc = if b_taken { 0x800EC0D8 } else { 0x800EC0D4 };
            }
            0x800EC0D4 => {
                p.cycles += 1;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                p.pc = 0x800EC0D8;
            }
            0x800EC0D8 => {
                p.cycles += 2;
                p.r[31] = 0x800EC0E0;
                p.r[18] = p.r[18] | 0x851F;
                p.pc = 0x8015531C;
                return;
            }
            0x800EC0E0 => {
                p.cycles += 16;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.op_mult(p.r[3], p.r[18]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[2] = ((p.r[6] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[16] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[16] == 0u32;
                p.pc = if b_taken { 0x800EC160 } else { 0x800EC120 };
            }
            0x800EC120 => {
                p.cycles += 2;
                p.r[31] = 0x800EC128;
                p.pc = 0x8015531C;
                return;
            }
            0x800EC128 => {
                p.cycles += 14;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.op_mult(p.r[3], p.r[18]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[2] = ((p.r[6] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.pc = 0x800EC164;
                return;
            }
            0x800EC160 => {
                p.cycles += 1;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000005C0));
                p.pc = 0x800EC164;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ec164(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EC164 => {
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
            0x800EC180 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000054)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800EC1B4 } else { 0x800EC1A4 };
            }
            0x800EC1A4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000077)) as u32;
                                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800EC1B4;
            }
            0x800EC1B4 => {
                p.cycles += 5;
                p.w8(p.r[16].wrapping_add(0x00000054), p.r[3] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000053)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800EC1D8 } else { 0x800EC1C8 };
            }
            0x800EC1C8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000077)) as u32;
                                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800EC1D8;
            }
            0x800EC1D8 => {
                p.cycles += 5;
                p.w8(p.r[16].wrapping_add(0x00000053), p.r[3] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000053)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800EC1FC } else { 0x800EC1EC };
            }
            0x800EC1EC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000054)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EC200 } else { 0x800EC1FC };
            }
            0x800EC1FC => {
                p.cycles += 1;
                p.r[3] = 0u32 | 0x1;
                p.pc = 0x800EC200;
            }
            0x800EC200 => {
                p.cycles += 5;
                p.w8(p.r[16].wrapping_add(0x00000072), p.r[3] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000057)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800EC224 } else { 0x800EC214 };
            }
            0x800EC214 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000079)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EC228 } else { 0x800EC224 };
            }
            0x800EC224 => {
                p.cycles += 1;
                p.r[3] = 0u32 | 0x1;
                p.pc = 0x800EC228;
            }
            0x800EC228 => {
                p.cycles += 5;
                p.w8(p.r[16].wrapping_add(0x00000057), p.r[3] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000056)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800EC25C } else { 0x800EC23C };
            }
            0x800EC23C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000079)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EC25C } else { 0x800EC24C };
            }
            0x800EC24C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000007E)) as u32;
                                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800EC25C;
            }
            0x800EC25C => {
                p.cycles += 5;
                p.w8(p.r[16].wrapping_add(0x00000056), p.r[3] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000052)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800EC290 } else { 0x800EC270 };
            }
            0x800EC270 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000079)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EC290 } else { 0x800EC280 };
            }
            0x800EC280 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000007E)) as u32;
                                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800EC290;
            }
            0x800EC290 => {
                p.cycles += 5;
                p.w8(p.r[16].wrapping_add(0x00000052), p.r[3] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000089)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EC2AC } else { 0x800EC2A4 };
            }
            0x800EC2A4 => {
                p.cycles += 2;
                p.w8(p.r[16].wrapping_add(0x00000056), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000047), 0u32 as u8);
                p.pc = 0x800EC2AC;
            }
            0x800EC2AC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000047)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[17] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EC2E4 } else { 0x800EC2BC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ec2bc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EC2BC => {
                p.cycles += 2;
                p.r[31] = 0x800EC2C4;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011D5F4;
                return;
            }
            0x800EC2C4 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = p.r[17] & 0xFF;
                p.pc = if b_taken { 0x800EC2E8 } else { 0x800EC2CC };
            }
            0x800EC2CC => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000005C4));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                p.r[17] = p.r[3].wrapping_add(0u32);
                p.pc = 0x800EC2E4;
            }
            0x800EC2E4 => {
                p.cycles += 1;
                p.r[2] = p.r[17] & 0xFF;
                p.pc = 0x800EC2E8;
            }
            0x800EC2E8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EC364 } else { 0x800EC2F0 };
            }
            0x800EC2F0 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[31] = 0x800EC2FC;
                p.pc = 0x800FE4F0;
                return;
            }
            0x800EC2FC => {
                p.cycles += 8;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000054E)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[4] = p.r[3] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EC320 } else { 0x800EC31C };
            }
            0x800EC31C => {
                p.cycles += 1;
                p.r[4] = p.r[4].wrapping_add(0x00000003);
                p.pc = 0x800EC320;
            }
            0x800EC320 => {
                p.cycles += 4;
                p.r[2] = ((p.r[4] as i32) >> 2) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17] & 0xFF;
                p.pc = if b_taken { 0x800EC338 } else { 0x800EC330 };
            }
            0x800EC330 => {
                p.cycles += 2;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r[17] & 0xFF;
                p.pc = 0x800EC338;
            }
            0x800EC338 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EC364 } else { 0x800EC340 };
            }
            0x800EC340 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000088)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EC38C } else { 0x800EC350 };
            }
            0x800EC350 => {
                p.cycles += 5;
                p.w8(p.r[16].wrapping_add(0x00000088), p.r[2] as u8);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x800EC384;
            }
            0x800EC364 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000088)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EC38C } else { 0x800EC374 };
            }
            0x800EC374 => {
                p.cycles += 4;
                p.w8(p.r[16].wrapping_add(0x00000088), 0u32 as u8);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x800EC384;
            }
            0x800EC384 => {
                p.cycles += 2;
                p.r[31] = 0x800EC38C;
                p.r[4] = p.r[4].wrapping_add(0x00000006);
                p.pc = 0x80124384;
                return;
            }
            0x800EC38C => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800EC3A4 => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800EC3CC;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CF0C;
                return;
            }
            0x800EC3CC => {
                p.cycles += 4;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[3] != 0u32;
                p.r[17] = p.r[2].wrapping_add(0x000006DC);
                p.pc = if b_taken { 0x800EC3E0 } else { 0x800EC3DC };
                if b_taken { return; }
            }
            0x800EC3DC => {
                p.cycles += 1;
                p.r[17] = p.r[2].wrapping_add(0x0000071C);
                p.pc = 0x800EC3E0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ec3e0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EC3E0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000077)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EC428 } else { 0x800EC3F0 };
            }
            0x800EC3F0 => {
                p.cycles += 8;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000020));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000073C));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000024));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000740));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = p.r[3] != 0u32;
                p.r[4] = p.r[5].wrapping_sub(p.r[4]);
                p.pc = if b_taken { 0x800EC414 } else { 0x800EC410 };
            }
            0x800EC410 => {
                p.cycles += 1;
                p.r[3] = 0u32 | 0x1;
                p.pc = 0x800EC414;
            }
            0x800EC414 => {
                p.cycles += 2;
                p.r[31] = 0x800EC41C;
                p.r[5] = p.r[3].wrapping_add(0u32);
                p.pc = 0x80140E04;
                return;
            }
            0x800EC41C => {
                p.cycles += 3;
                p.w16(p.r[16].wrapping_add(0x00000022), p.r[2] as u16);
                p.r[31] = 0x800EC428;
                p.r[4] = p.r[16].wrapping_add(0x00000022);
                p.pc = 0x80156B1C;
                return;
            }
            0x800EC428 => {
                p.cycles += 7;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000750));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                p.r[4] = p.r[16].wrapping_add(0x00000020);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x00000020), p.r[2] as u16);
                p.r[31] = 0x800EC444;
                p.pc = 0x80156B1C;
                return;
            }
            0x800EC444 => {
                p.cycles += 8;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                p.r[4] = p.r[16].wrapping_add(0x00000024);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(0xFFFFF800);
                p.w16(p.r[16].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[31] = 0x800EC464;
                p.pc = 0x80156B1C;
                return;
            }
            0x800EC464 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000020)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800EC480 } else { 0x800EC47C };
            }
            0x800EC47C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800EC480;
            }
            0x800EC480 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 1537 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EC498 } else { 0x800EC48C };
            }
            0x800EC48C => {
                p.cycles += 3;
                p.w32(p.r[16].wrapping_add(0x000000D4), p.r[2]);
                p.pc = 0x800EC4EC;
            }
            0x800EC498 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000020)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 513 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x800EC4C0 } else { 0x800EC4B4 };
            }
            0x800EC4B4 => {
                p.cycles += 3;
                p.w32(p.r[16].wrapping_add(0x000000D4), p.r[2]);
                p.pc = 0x800EC4EC;
            }
            0x800EC4C0 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000020)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < -512 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x800EC4E8 } else { 0x800EC4DC };
            }
            0x800EC4DC => {
                p.cycles += 3;
                p.w32(p.r[16].wrapping_add(0x000000D4), p.r[2]);
                p.pc = 0x800EC4EC;
            }
            0x800EC4E8 => {
                p.cycles += 1;
                p.w32(p.r[16].wrapping_add(0x000000D4), 0u32);
                p.pc = 0x800EC4EC;
            }
            0x800EC4EC => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800EC504 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000006C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800EC534 } else { 0x800EC528 };
            }
            0x800EC528 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x1E;
                p.w16(p.r[16].wrapping_add(0x00000476), p.r[2] as u16);
                p.w8(p.r[16].wrapping_add(0x00000041), 0u32 as u8);
                p.pc = 0x800EC534;
            }
            0x800EC534 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800EC540;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800EB5F4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ec540(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EC540 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000079)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EC5F4 } else { 0x800EC550 };
            }
            0x800EC550 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EC570 } else { 0x800EC560 };
            }
            0x800EC560 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000006D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EC878 } else { 0x800EC570 };
                if b_taken { return; }
            }
            0x800EC570 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800EC5B4 } else { 0x800EC584 };
            }
            0x800EC584 => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000005C8));
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000726), p.r[3] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                p.pc = if b_taken { 0x800EC5DC } else { 0x800EC5AC };
            }
            0x800EC5AC => {
                p.cycles += 2;
                p.pc = 0x800EC878;
                return;
            }
            0x800EC5B4 => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000005C8));
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000726), p.r[3] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800EC878 } else { 0x800EC5DC };
                if b_taken { return; }
            }
            0x800EC5DC => {
                p.cycles += 4;
                p.w16(p.r[16].wrapping_add(0x00000726), 0u32 as u16);
                p.r[4] = p.r[16].wrapping_add(0x0000071C);
                p.r[31] = 0x800EC5EC;
                p.r[5] = p.r[16].wrapping_add(0x0000006C);
                p.pc = 0x800DF990;
                return;
            }
            0x800EC5EC => {
                p.cycles += 2;
                p.pc = 0x800EC878;
                return;
            }
            0x800EC5F4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000041)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EC6E4 } else { 0x800EC604 };
            }
            0x800EC604 => {
                p.cycles += 2;
                p.r[31] = 0x800EC60C;
                p.pc = 0x8015531C;
                return;
            }
            0x800EC60C => {
                p.cycles += 7;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000476)) as u32;
                p.r[4] = p.r[16].wrapping_add(0x0000071C);
                p.r[5] = p.r[16].wrapping_add(0x0000006C);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000476), p.r[3] as u16);
                p.r[31] = 0x800EC628;
                p.pc = 0x800DF990;
                return;
            }
            0x800EC628 => {
                p.cycles += 2;
                p.r[31] = 0x800EC630;
                p.pc = 0x8015531C;
                return;
            }
            0x800EC630 => {
                p.cycles += 21;
                p.r[4] = 0x51EB0000;
                p.r[4] = p.r[4] | 0x851F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.op_mult(p.r[3], p.r[4]);
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                p.r[6] = 0u32 | 0x5F;
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[7] = p.hi;
                p.r[5] = ((p.r[7] as i32) >> 5) as u32;
                p.r[5] = p.r[5].wrapping_sub(p.r[3]);
                p.r[31] = 0x800EC684;
                p.r[5] = p.r[5] << 5;
                p.pc = 0x80156C70;
                return;
            }
            0x800EC684 => {
                p.cycles += 4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.w16(p.r[16].wrapping_add(0x00000726), p.r[2] as u16);
                p.r[31] = 0x800EC694;
                p.pc = 0x800E89E8;
                return;
            }
            0x800EC694 => {
                p.cycles += 6;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x0000048E)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000750));
                p.r[6] = 0u32 | 0x5F;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800EC6AC;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80156B8C;
                return;
            }
            0x800EC6AC => {
                p.cycles += 8;
                p.w32(p.r[16].wrapping_add(0x00000750), p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000476)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 31 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EC878 } else { 0x800EC6CC };
                if b_taken { return; }
            }
            0x800EC6CC => {
                p.cycles += 6;
                p.w8(p.r[16].wrapping_add(0x00000453), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000041), 0u32 as u8);
                p.w16(p.r[16].wrapping_add(0x00000476), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000726), 0u32 as u16);
                p.pc = 0x800EC878;
                return;
            }
            0x800EC6E4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000059C));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EC70C } else { 0x800EC6F4 };
                if b_taken { return; }
            }
            0x800EC6F4 => {
                p.cycles += 2;
                p.r[31] = 0x800EC6FC;
                p.pc = 0x8015531C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ec6fc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EC6FC => {
                p.cycles += 4;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x000000DE)) as u32;
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x000000DE), p.r[3] as u16);
                p.pc = 0x800EC70C;
            }
            0x800EC70C => {
                p.cycles += 6;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000494)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000750));
                p.r[6] = 0u32 | 0x5F;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800EC724;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80156B8C;
                return;
            }
            0x800EC724 => {
                p.cycles += 8;
                p.w32(p.r[16].wrapping_add(0x00000750), p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000000DE)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 31 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EC76C } else { 0x800EC744 };
            }
            0x800EC744 => {
                p.cycles += 10;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000046A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAA60)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EC82C } else { 0x800EC76C };
            }
            0x800EC76C => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EC82C } else { 0x800EC77C };
            }
            0x800EC77C => {
                p.cycles += 2;
                p.r[31] = 0x800EC784;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800F02D0;
                return;
            }
            0x800EC784 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EC79C } else { 0x800EC790 };
            }
            0x800EC790 => {
                p.cycles += 3;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000005C8));
                p.pc = 0x800EC7B8;
            }
            0x800EC79C => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000005C8));
                p.r[3] = 0x55550000;
                p.r[3] = p.r[3] | 0x5556;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[7] = p.hi;
                p.r[3] = p.r[7].wrapping_sub(p.r[2]);
                p.pc = 0x800EC7B8;
            }
            0x800EC7B8 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800EC7FC } else { 0x800EC7CC };
            }
            0x800EC7CC => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x00000726), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[2] = p.r[17] & 0xFF;
                p.pc = if b_taken { 0x800EC834 } else { 0x800EC7F0 };
            }
            0x800EC7F0 => {
                p.cycles += 3;
                p.w16(p.r[16].wrapping_add(0x00000726), 0u32 as u16);
                p.r[2] = p.r[17] & 0xFF;
                p.pc = 0x800EC834;
            }
            0x800EC7FC => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x00000726), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = p.r[17] & 0xFF;
                p.pc = if b_taken { 0x800EC834 } else { 0x800EC820 };
            }
            0x800EC820 => {
                p.cycles += 3;
                p.w16(p.r[16].wrapping_add(0x00000726), 0u32 as u16);
                p.r[2] = p.r[17] & 0xFF;
                p.pc = 0x800EC834;
            }
            0x800EC82C => {
                p.cycles += 2;
                p.r[17] = 0u32 | 0x1;
                p.r[2] = p.r[17] & 0xFF;
                p.pc = 0x800EC834;
            }
            0x800EC834 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0x0000071C);
                p.pc = if b_taken { 0x800EC878 } else { 0x800EC83C };
                if b_taken { return; }
            }
            0x800EC83C => {
                p.cycles += 2;
                p.r[31] = 0x800EC844;
                p.r[5] = p.r[16].wrapping_add(0x0000006C);
                p.pc = 0x800DF990;
                return;
            }
            0x800EC844 => {
                p.cycles += 2;
                p.r[31] = 0x800EC84C;
                p.r[4] = p.r[16].wrapping_add(0x000000D8);
                p.pc = 0x800E4D54;
                return;
            }
            0x800EC84C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000003F)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EC868 } else { 0x800EC85C };
                if b_taken { return; }
            }
            0x800EC85C => {
                p.cycles += 3;
                p.w8(p.r[16].wrapping_add(0x00000041), p.r[2] as u8);
                p.pc = 0x800EC870;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ec868(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EC868 => {
                p.cycles += 2;
                p.w8(p.r[16].wrapping_add(0x00000041), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000453), 0u32 as u8);
                p.pc = 0x800EC870;
            }
            0x800EC870 => {
                p.cycles += 2;
                p.r[31] = 0x800EC878;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800E9578;
                return;
            }
            0x800EC878 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800EC890 => {
                p.cycles += 4;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[4].wrapping_add(0x0000003D), p.r[2] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800EC8A0 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[31] = 0x800EC8C0;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.pc = 0x8011CEE8;
                return;
            }
            0x800EC8C0 => {
                p.cycles += 2;
                p.r[31] = 0x800EC8C8;
                p.r[17] = p.r[2].wrapping_add(0x000006FC);
                p.pc = 0x8011CEDC;
                return;
            }
            0x800EC8C8 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x800EC8E8 } else { 0x800EC8D4 };
            }
            0x800EC8D4 => {
                p.cycles += 2;
                p.r[31] = 0x800EC8DC;
                p.pc = 0x8011EDAC;
                return;
            }
            0x800EC8DC => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x2;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EC904 } else { 0x800EC8E8 };
            }
            0x800EC8E8 => {
                p.cycles += 3;
                p.w8(p.r[16].wrapping_add(0x00000000), 0u32 as u8);
                p.r[31] = 0x800EC8F4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011C98C;
                return;
            }
            0x800EC8F4 => {
                p.cycles += 2;
                p.r[31] = 0x800EC8FC;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8011D0EC;
                return;
            }
            0x800EC8FC => {
                p.cycles += 2;
                p.pc = 0x800EC91C;
            }
            0x800EC904 => {
                p.cycles += 4;
                p.w8(p.r[16].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800EC914;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8011C8E4;
                return;
            }
            0x800EC914 => {
                p.cycles += 2;
                p.r[31] = 0x800EC91C;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x800EC91C => {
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
            0x800EC938 => {
                p.cycles += 21;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[4].wrapping_add(0x0000000D), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000000E), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000010), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000000F), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000013), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000012), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000000), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000001), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000003), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000019), p.r[2] as u8);
                p.w8(p.r[4].wrapping_add(0x00000017), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000018), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000001A), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000001B), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000001C), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000001E), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000005), 0u32 as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800EC98C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800EC994 => {
                p.cycles += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.r[21] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[23]);
                p.r[23] = p.r[5].wrapping_add(0u32);
                p.r[2] = p.r[23] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = if b_taken { 0x800EC9EC } else { 0x800EC9D0 };
            }
            0x800EC9D0 => {
                p.cycles += 7;
                p.r[18] = p.r[21].wrapping_add(0x000006DC);
                p.r[22] = p.r[21].wrapping_add(0x0000014C);
                p.r[19] = p.r[21].wrapping_add(0x0000009C);
                p.r[17] = p.r[21].wrapping_add(0x000005A4);
                p.r[20] = p.r[21].wrapping_add(0x00000234);
                p.r[30] = p.r[21].wrapping_add(0x000000D0);
                p.pc = 0x800ECA04;
                return;
            }
            0x800EC9EC => {
                p.cycles += 6;
                p.r[18] = p.r[21].wrapping_add(0x0000071C);
                p.r[22] = p.r[21].wrapping_add(0x000004FC);
                p.r[19] = p.r[21].wrapping_add(0x0000006C);
                p.r[17] = p.r[21].wrapping_add(0x000005E4);
                p.r[20] = p.r[21].wrapping_add(0x000000D8);
                p.r[30] = p.r[21].wrapping_add(0x00000044);
                p.pc = 0x800ECA04;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800eca04(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800ECA04 => {
                p.cycles += 4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[16] = p.r[17].wrapping_add(0x00000018);
                p.r[31] = 0x800ECA14;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800EDBA8;
                return;
            }
            0x800ECA14 => {
                p.cycles += 7;
                p.r[4] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[5] = p.r32(p.r[22].wrapping_add(0x000000B8));
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.r[7] = p.r[2] & 0xFF;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800ECA30;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x800EE3A4;
                return;
            }
            0x800ECA30 => {
                p.cycles += 4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[16] = p.r[17].wrapping_add(0x00000060);
                p.r[31] = 0x800ECA40;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800EDBA8;
                return;
            }
            0x800ECA40 => {
                p.cycles += 7;
                p.r[4] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[5] = p.r32(p.r[22].wrapping_add(0x000000B8));
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.r[7] = p.r[2] & 0xFF;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800ECA5C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x800EE3A4;
                return;
            }
            0x800ECA5C => {
                p.cycles += 4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[16] = p.r[17].wrapping_add(0x000000A8);
                p.r[31] = 0x800ECA6C;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800EDBA8;
                return;
            }
            0x800ECA6C => {
                p.cycles += 7;
                p.r[4] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[5] = p.r32(p.r[22].wrapping_add(0x000000B8));
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.r[7] = p.r[2] & 0xFF;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800ECA88;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x800EE3A4;
                return;
            }
            0x800ECA88 => {
                p.cycles += 4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[16] = p.r[17].wrapping_add(0x000000F0);
                p.r[31] = 0x800ECA98;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800EDBA8;
                return;
            }
            0x800ECA98 => {
                p.cycles += 7;
                p.r[4] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[5] = p.r32(p.r[22].wrapping_add(0x000000B8));
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.r[7] = p.r[2] & 0xFF;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800ECAB4;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x800EE3A4;
                return;
            }
            0x800ECAB4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000019)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800ECAF4 } else { 0x800ECAC4 };
            }
            0x800ECAC4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000061)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800ECAF4 } else { 0x800ECAD4 };
            }
            0x800ECAD4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000A9)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800ECAF4 } else { 0x800ECAE4 };
            }
            0x800ECAE4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000F1)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800ECAF8 } else { 0x800ECAF4 };
            }
            0x800ECAF4 => {
                p.cycles += 1;
                p.r[3] = 0u32 | 0x1;
                p.pc = 0x800ECAF8;
            }
            0x800ECAF8 => {
                p.cycles += 5;
                p.w8(p.r[19].wrapping_add(0x0000000B), p.r[3] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000019)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800ECB3C } else { 0x800ECB0C };
            }
            0x800ECB0C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000061)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800ECB3C } else { 0x800ECB1C };
            }
            0x800ECB1C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000A9)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800ECB3C } else { 0x800ECB2C };
            }
            0x800ECB2C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000F1)) as u32;
                                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800ECB3C;
            }
            0x800ECB3C => {
                p.cycles += 5;
                p.w8(p.r[19].wrapping_add(0x0000000C), p.r[3] as u8);
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000000C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800ECB88 } else { 0x800ECB50 };
                if b_taken { return; }
            }
            0x800ECB50 => {
                p.cycles += 7;
                p.w8(p.r[19].wrapping_add(0x0000001B), p.r[2] as u8);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000005C));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000A4));
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x800ECB70 } else { 0x800ECB6C };
                if b_taken { return; }
            }
            0x800ECB6C => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x800ECB70;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ecb70(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800ECB70 => {
                p.cycles += 5;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800ECB88 } else { 0x800ECB84 };
            }
            0x800ECB84 => {
                p.cycles += 1;
                p.w16(p.r[17].wrapping_add(0x00000002), p.r[4] as u16);
                p.pc = 0x800ECB88;
            }
            0x800ECB88 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x800ECBA4 } else { 0x800ECB98 };
            }
            0x800ECB98 => {
                p.cycles += 2;
                p.r[31] = 0x800ECBA0;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800DFDF0;
                return;
            }
            0x800ECBA0 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800ECBA4;
            }
            0x800ECBA4 => {
                p.cycles += 5;
                p.w16(p.r[17].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000018)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800ECC08 } else { 0x800ECBB8 };
            }
            0x800ECBB8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000019)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[16] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800ECBE8 } else { 0x800ECBC8 };
            }
            0x800ECBC8 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000084)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000005C));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x0000000A);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800ECC08 } else { 0x800ECBE8 };
            }
            0x800ECBE8 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000022)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000002E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[17].wrapping_add(0x00000004), p.r[2]);
                p.pc = 0x800ECC08;
            }
            0x800ECC08 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000060)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800ECC98 } else { 0x800ECC18 };
            }
            0x800ECC18 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000061)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[16] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800ECC48 } else { 0x800ECC28 };
            }
            0x800ECC28 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000084)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000A4));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x0000000A);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800ECC98 } else { 0x800ECC48 };
            }
            0x800ECC48 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                p.pc = if b_taken { 0x800ECC78 } else { 0x800ECC5C };
            }
            0x800ECC5C => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000076)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800ECC98 } else { 0x800ECC78 };
            }
            0x800ECC78 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000006A)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000076)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[17].wrapping_add(0x00000004), p.r[2]);
                p.pc = 0x800ECC98;
            }
            0x800ECC98 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000A8)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800ECD28 } else { 0x800ECCA8 };
                if b_taken { return; }
            }
            0x800ECCA8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000A9)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[16] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800ECCD8 } else { 0x800ECCB8 };
            }
            0x800ECCB8 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000000CC)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000EC));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x0000000A);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800ECD28 } else { 0x800ECCD8 };
                if b_taken { return; }
            }
            0x800ECCD8 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                p.pc = if b_taken { 0x800ECD08 } else { 0x800ECCEC };
                if b_taken { return; }
            }
            0x800ECCEC => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000000BE)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800ECD28 } else { 0x800ECD08 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ecd08(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800ECD08 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000000B2)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000000BE)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[17].wrapping_add(0x00000004), p.r[2]);
                p.pc = 0x800ECD28;
            }
            0x800ECD28 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000F0)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16] & 0xFF;
                p.pc = if b_taken { 0x800ECDBC } else { 0x800ECD38 };
            }
            0x800ECD38 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000F1)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[16] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800ECD68 } else { 0x800ECD48 };
            }
            0x800ECD48 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000114)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000134));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x0000000A);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16] & 0xFF;
                p.pc = if b_taken { 0x800ECDBC } else { 0x800ECD68 };
            }
            0x800ECD68 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                p.pc = if b_taken { 0x800ECD98 } else { 0x800ECD7C };
            }
            0x800ECD7C => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000106)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[2] = p.r[16] & 0xFF;
                p.pc = if b_taken { 0x800ECDBC } else { 0x800ECD98 };
            }
            0x800ECD98 => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000000FA)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000106)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[17].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r[16] & 0xFF;
                p.pc = 0x800ECDBC;
            }
            0x800ECDBC => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800ECDDC } else { 0x800ECDC4 };
            }
            0x800ECDC4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000000A)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0xE;
                p.pc = if b_taken { 0x800ECE0C } else { 0x800ECDD4 };
            }
            0x800ECDD4 => {
                p.cycles += 2;
                p.pc = 0x800ECE08;
            }
            0x800ECDDC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000000A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.pc = if b_taken { 0x800ECE0C } else { 0x800ECDEC };
            }
            0x800ECDEC => {
                p.cycles += 6;
                p.r[5] = 0u32 | 0x3;
                p.r[6] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x1;
                p.r[2] = p.r[23] & 0xFF;
                p.r[31] = 0x800ECE04;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x800E4D8C;
                return;
            }
            0x800ECE04 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x27;
                p.pc = 0x800ECE08;
            }
            0x800ECE08 => {
                p.cycles += 1;
                p.w16(p.r[20].wrapping_add(0x0000000E), p.r[2] as u16);
                p.pc = 0x800ECE0C;
            }
            0x800ECE0C => {
                p.cycles += 5;
                p.w8(p.r[19].wrapping_add(0x0000000A), p.r[16] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000020)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800ECE50 } else { 0x800ECE20 };
            }
            0x800ECE20 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000068)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800ECE50 } else { 0x800ECE30 };
            }
            0x800ECE30 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000B0)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800ECE50 } else { 0x800ECE40 };
            }
            0x800ECE40 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000F8)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800ECE54 } else { 0x800ECE50 };
            }
            0x800ECE50 => {
                p.cycles += 1;
                p.r[3] = 0u32 | 0x1;
                p.pc = 0x800ECE54;
            }
            0x800ECE54 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000020)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[20] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800ECE94 } else { 0x800ECE64 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ece64(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800ECE64 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000068)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] & 0xFF;
                p.pc = if b_taken { 0x800ECE98 } else { 0x800ECE74 };
            }
            0x800ECE74 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000B0)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] & 0xFF;
                p.pc = if b_taken { 0x800ECE98 } else { 0x800ECE84 };
            }
            0x800ECE84 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000F8)) as u32;
                                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.r[20] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800ECE94;
            }
            0x800ECE94 => {
                p.cycles += 1;
                p.r[2] = p.r[3] & 0xFF;
                p.pc = 0x800ECE98;
            }
            0x800ECE98 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800ED018 } else { 0x800ECEA0 };
                if b_taken { return; }
            }
            0x800ECEA0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800ECED0 } else { 0x800ECEB0 };
            }
            0x800ECEB0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000025)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800ECED0 } else { 0x800ECEC0 };
            }
            0x800ECEC0 => {
                p.cycles += 4;
                p.w16(p.r[18].wrapping_add(0x0000000A), 0u32 as u16);
                p.w8(p.r[19].wrapping_add(0x00000025), p.r[2] as u8);
                p.r[2] = p.r[23] & 0xFF;
                p.pc = 0x800ED020;
                return;
            }
            0x800ECED0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000025)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[23] & 0xFF;
                p.pc = if b_taken { 0x800ED020 } else { 0x800ECEE0 };
                if b_taken { return; }
            }
            0x800ECEE0 => {
                p.cycles += 5;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000026)) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800ECEF4;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x80118EFC;
                return;
            }
            0x800ECEF4 => {
                p.cycles += 21;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[18].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[18].wrapping_add(0x00000024), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[18].wrapping_add(0x00000028), p.r[2]);
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000026)) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800ECF48;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x80118F18;
                return;
            }
            0x800ECF48 => {
                p.cycles += 8;
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000034));
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[18].wrapping_add(0x00000034), p.r[3]);
                p.r[2] = p.r8(p.r[30].wrapping_add(0x00000013)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[20] & 0xFF;
                p.pc = if b_taken { 0x800ECF78 } else { 0x800ECF68 };
            }
            0x800ECF68 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[16] = 0u32.wrapping_add(0xFFFFFFFE);
                p.pc = if b_taken { 0x800ECF84 } else { 0x800ECF70 };
            }
            0x800ECF70 => {
                p.cycles += 2;
                p.r[16] = 0u32 | 0x2;
                p.pc = 0x800ECF84;
            }
            0x800ECF78 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[16] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x800ECF84 } else { 0x800ECF80 };
            }
            0x800ECF80 => {
                p.cycles += 1;
                p.r[16] = 0u32 | 0x1;
                p.pc = 0x800ECF84;
            }
            0x800ECF84 => {
                p.cycles += 5;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000026)) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800ECF98;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x80117B20;
                return;
            }
            0x800ECF98 => {
                p.cycles += 7;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800ECFC0 } else { 0x800ECFB4 };
            }
            0x800ECFB4 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.pc = 0x800ECFCC;
                return;
            }
            0x800ECFC0 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.pc = 0x800ECFCC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ecfcc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800ECFCC => {
                p.cycles += 7;
                p.w32(p.r[18].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800ED000 } else { 0x800ECFE8 };
            }
            0x800ECFE8 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w32(p.r[18].wrapping_add(0x00000024), p.r[2]);
                p.r[2] = p.r[23] & 0xFF;
                p.pc = 0x800ED020;
            }
            0x800ED000 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.w32(p.r[18].wrapping_add(0x00000024), p.r[2]);
                p.r[2] = p.r[23] & 0xFF;
                p.pc = 0x800ED020;
            }
            0x800ED018 => {
                p.cycles += 2;
                p.w8(p.r[19].wrapping_add(0x00000025), 0u32 as u8);
                p.r[2] = p.r[23] & 0xFF;
                p.pc = 0x800ED020;
            }
            0x800ED020 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.pc = if b_taken { 0x800ED0EC } else { 0x800ED028 };
            }
            0x800ED028 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000030));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800ED03C } else { 0x800ED038 };
            }
            0x800ED038 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800ED03C;
            }
            0x800ED03C => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 57 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800ED0EC } else { 0x800ED048 };
            }
            0x800ED048 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800ED0EC } else { 0x800ED058 };
            }
            0x800ED058 => {
                p.cycles += 24;
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000060)) as u32;
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000030));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                p.r[3] = 0x300C0000;
                p.r[3] = p.r[3] | 0x301;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[8] = p.hi;
                p.r[4] = ((p.r[8] as i32) >> 6) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.op_mult(p.r[4], p.r[3]);
                p.r[3] = p.r32(p.r[22].wrapping_add(0x000000B8));
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800ED0BC } else { 0x800ED0B8 };
            }
            0x800ED0B8 => {
                p.cycles += 1;
                p.on_break(0x800ED0B8);
                return;
            }
            0x800ED0BC => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800ED0D4 } else { 0x800ED0C8 };
            }
            0x800ED0C8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800ED0D4 } else { 0x800ED0D0 };
            }
            0x800ED0D0 => {
                p.cycles += 1;
                p.on_break(0x800ED0D0);
                return;
            }
            0x800ED0D4 => {
                p.cycles += 6;
                p.r[3] = p.lo;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000014)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[18].wrapping_add(0x00000014), p.r[2] as u16);
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.pc = 0x800ED0EC;
            }
            0x800ED0EC => {
                p.cycles += 2;
                p.r[31] = 0x800ED0F4;
                p.r[5] = p.r[23] & 0xFF;
                p.pc = 0x800ED128;
                return;
            }
            0x800ED0F4 => {
                p.cycles += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800ED128 => {
                p.cycles += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB8);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[23]);
                p.r[23] = p.r[5].wrapping_add(0u32);
                p.r[2] = p.r[23] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.pc = if b_taken { 0x800ED1AC } else { 0x800ED164 };
                if b_taken { return; }
            }
            0x800ED164 => {
                p.cycles += 14;
                p.r[6] = p.r32(p.r[18].wrapping_add(0x00000090));
                p.r[22] = p.r[18].wrapping_add(0x000006DC);
                p.r[21] = p.r[18].wrapping_add(0x0000014C);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[6]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000001F4));
                p.r[4] = p.r16(p.r[18].wrapping_add(0x00000000)) as u32;
                p.r[19] = p.r[18].wrapping_add(0x0000009C);
                p.r[16] = p.r[18].wrapping_add(0x000005A4);
                p.r[6] = p.r[18].wrapping_add(0x000007C8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[6]);
                p.r[30] = p.r[2].wrapping_add(0u32);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800ED19C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CB50;
                return;
            }
            0x800ED19C => {
                p.cycles += 4;
                p.r[20] = p.r[2].wrapping_add(0u32);
                p.r[17] = p.r32(p.r[18].wrapping_add(0x000000CC));
                p.pc = 0x800ED1FC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

