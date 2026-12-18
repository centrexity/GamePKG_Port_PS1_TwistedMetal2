// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8010F2C4 {
        if v_pc >= 0x8010E794 && v_pc <= 0x8010E96C { f_8010e794(p); return; }
        if v_pc >= 0x8010E980 && v_pc <= 0x8010EA84 { f_8010e980(p); return; }
        if v_pc >= 0x8010EA94 && v_pc <= 0x8010EBCC { f_8010ea94(p); return; }
        if v_pc >= 0x8010EBD0 && v_pc <= 0x8010ECC0 { f_8010ebd0(p); return; }
        if v_pc >= 0x8010ECE4 && v_pc <= 0x8010EE58 { f_8010ece4(p); return; }
        if v_pc >= 0x8010EE64 && v_pc <= 0x8010F084 { f_8010ee64(p); return; }
        if v_pc >= 0x8010F08C && v_pc <= 0x8010F1A8 { f_8010f08c(p); return; }
        if v_pc >= 0x8010F1AC && v_pc <= 0x8010F2B4 { f_8010f1ac(p); return; }
    } else {
        if v_pc >= 0x8010F2C4 && v_pc <= 0x8010F3B0 { f_8010f2c4(p); return; }
        if v_pc >= 0x8010F3CC && v_pc <= 0x8010F4BC { f_8010f3cc(p); return; }
        if v_pc >= 0x8010F4D8 && v_pc <= 0x8010F734 { f_8010f4d8(p); return; }
        if v_pc >= 0x8010F740 && v_pc <= 0x8010F82C { f_8010f740(p); return; }
        if v_pc >= 0x8010F830 && v_pc <= 0x8010F9C0 { f_8010f830(p); return; }
        if v_pc >= 0x8010F9F8 && v_pc <= 0x8010FC98 { f_8010f9f8(p); return; }
        if v_pc >= 0x8010FCAC && v_pc <= 0x8010FEFC { f_8010fcac(p); return; }
        if v_pc >= 0x8010FF00 && v_pc <= 0x80110084 { f_8010ff00(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_8010e794(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010E794 => {
                p.cycles += 9;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x3;
                p.r[7] = 0u32 | 0x1;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[17].wrapping_add(0x00000079), p.r[2] as u8);
                p.r[2] = 0u32 | 0x3C;
                p.w16(p.r[17].wrapping_add(0x00000516), p.r[2] as u16);
                p.r[31] = 0x8010E7B8;
                p.pc = 0x800E5FFC;
                return;
            }
            0x8010E7B8 => {
                p.cycles += 11;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004DD0));
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[19]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000118));
                                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000118));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8010E7E4;
                p.r[7] = 0u32 | 0x4;
                p.pc = 0x800DC65C;
                return;
            }
            0x8010E7E4 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000564));
                p.r[31] = 0x8010E7F0;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x800F3FB4;
                return;
            }
            0x8010E7F0 => {
                p.cycles += 6;
                p.r[4] = p.r32(p.r[21].wrapping_add(0x00000000));
                p.r[5] = 0u32 | 0x333;
                p.r[6] = 0u32 | 0x333;
                p.r[7] = 0u32 | 0x333;
                p.r[31] = 0x8010E808;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x8010BDE8;
                return;
            }
            0x8010E808 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000540), p.r[2]);
                p.r[31] = 0x8010E814;
                p.pc = 0x80138888;
                return;
            }
            0x8010E814 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010E82C } else { 0x8010E820 };
            }
            0x8010E820 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000540));
                p.r[31] = 0x8010E82C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80112310;
                return;
            }
            0x8010E82C => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0x00000B44);
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x00003F44);
                p.r[31] = 0x8010E844;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801409D4;
                return;
            }
            0x8010E844 => {
                p.cycles += 4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x8010E854;
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x80154118;
                return;
            }
            0x8010E854 => {
                p.cycles += 40;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004DD0));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x0000073C), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004DD0));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000740), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004DD0));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000744), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000748));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFF8F);
                p.w32(p.r[17].wrapping_add(0x00000748), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000074C));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFF8F);
                p.w32(p.r[17].wrapping_add(0x0000074C), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000750));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFEAB);
                p.w32(p.r[17].wrapping_add(0x00000750), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000516)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x8010E92C } else { 0x8010E8F4 };
            }
            0x8010E8F4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000000));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010E908 } else { 0x8010E904 };
            }
            0x8010E904 => {
                p.cycles += 1;
                p.w32(p.r[20].wrapping_add(0x00000000), p.r[3]);
                p.pc = 0x8010E908;
            }
            0x8010E908 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[5] = p.r32(p.r[20].wrapping_add(0x00000000));
                p.r[31] = 0x8010E918;
                p.pc = 0x80140E04;
                return;
            }
            0x8010E918 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = p.r[2] << 16;
                p.r[5] = ((p.r[2] as i32) >> 16) as u32;
                p.r[31] = 0x8010E92C;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x800F5D20;
                return;
            }
            0x8010E92C => {
                p.cycles += 1;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x8010E930;
            }
            0x8010E930 => {
                p.cycles += 3;
                p.r[2] = if (p.r[18] as i32) < (p.r[30] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010E5A0 } else { 0x8010E93C };
                if b_taken { return; }
            }
            0x8010E93C => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004DD0));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000118));
                                p.r[2] = if (p.r[2] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010EB34 } else { 0x8010E95C };
                if b_taken { return; }
            }
            0x8010E95C => {
                p.cycles += 2;
                p.r[31] = 0x8010E964;
                p.pc = 0x801250CC;
                return;
            }
            0x8010E964 => {
                p.cycles += 2;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8010E96C;
            }
            0x8010E96C => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x8010EB20 } else { 0x8010E980 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010e980(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010E980 => {
                p.cycles += 13;
                p.r[7] = 0x80180000;
                p.r[7] = p.r32(p.r[7].wrapping_add(0x00004DD0));
                                p.r[4] = p.r32(p.r[7].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[6] = p.r32(p.r[16].wrapping_add(0x00000010));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x8010E9B8 } else { 0x8010E9B4 };
            }
            0x8010E9B4 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x8010E9B8;
            }
            0x8010E9B8 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010E9C8 } else { 0x8010E9C4 };
            }
            0x8010E9C4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010E9C8;
            }
            0x8010E9C8 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010E9D8 } else { 0x8010E9D4 };
            }
            0x8010E9D4 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010E9D8;
            }
            0x8010E9D8 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010EA14 } else { 0x8010E9E4 };
            }
            0x8010E9E4 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010EA00 } else { 0x8010E9FC };
            }
            0x8010E9FC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010EA00;
            }
            0x8010EA00 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010EAC8 } else { 0x8010EA0C };
                if b_taken { return; }
            }
            0x8010EA0C => {
                p.cycles += 2;
                p.pc = 0x8010EA3C;
            }
            0x8010EA14 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010EA30 } else { 0x8010EA2C };
            }
            0x8010EA2C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010EA30;
            }
            0x8010EA30 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010EAC8 } else { 0x8010EA3C };
                if b_taken { return; }
            }
            0x8010EA3C => {
                p.cycles += 10;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00004DD0));
                                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010EA68 } else { 0x8010EA64 };
            }
            0x8010EA64 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010EA68;
            }
            0x8010EA68 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010EA78 } else { 0x8010EA74 };
            }
            0x8010EA74 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010EA78;
            }
            0x8010EA78 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010EA94 } else { 0x8010EA84 };
                if b_taken { return; }
            }
            0x8010EA84 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010EAA4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010ea94(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010EA94 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010EAA4;
            }
            0x8010EAA4 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010EAB0 } else { 0x8010EAAC };
            }
            0x8010EAAC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010EAB0;
            }
            0x8010EAB0 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010EB00 } else { 0x8010EAC0 };
            }
            0x8010EAC0 => {
                p.cycles += 2;
                p.r[16] = p.r[16].wrapping_add(0x00000014);
                p.pc = 0x8010EB24;
            }
            0x8010EAC8 => {
                p.cycles += 9;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004DD0));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010EAF0 } else { 0x8010EAEC };
            }
            0x8010EAEC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010EAF0;
            }
            0x8010EAF0 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010EB20 } else { 0x8010EB00 };
            }
            0x8010EB00 => {
                p.cycles += 8;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[6] = 0u32 | 0x4;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x8010EB20;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80125118;
                return;
            }
            0x8010EB20 => {
                p.cycles += 1;
                p.r[16] = p.r[16].wrapping_add(0x00000014);
                p.pc = 0x8010EB24;
            }
            0x8010EB24 => {
                p.cycles += 4;
                p.r[2] = p.r[17].wrapping_add(0x000003E8);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010E96C } else { 0x8010EB34 };
                if b_taken { return; }
            }
            0x8010EB34 => {
                p.cycles += 2;
                p.r[31] = 0x8010EB3C;
                p.r[18] = 0u32.wrapping_add(0u32);
                p.pc = 0x80126454;
                return;
            }
            0x8010EB3C => {
                p.cycles += 1;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8010EB40;
            }
            0x8010EB40 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x8010ED00 } else { 0x8010EB58 };
                if b_taken { return; }
            }
            0x8010EB58 => {
                p.cycles += 21;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFF0FC);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[4]);
                p.r[7] = 0x80180000;
                p.r[7] = p.r32(p.r[7].wrapping_add(0x00004DD0));
                p.r[8] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[8].wrapping_add(0x000000A8));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[5] = p.r32(p.r[8].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[6] = p.r32(p.r[8].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x8010EBB0 } else { 0x8010EBAC };
            }
            0x8010EBAC => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x8010EBB0;
            }
            0x8010EBB0 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010EBC0 } else { 0x8010EBBC };
            }
            0x8010EBBC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010EBC0;
            }
            0x8010EBC0 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010EBD0 } else { 0x8010EBCC };
                if b_taken { return; }
            }
            0x8010EBCC => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010EBD0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010ebd0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010EBD0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010EC0C } else { 0x8010EBDC };
            }
            0x8010EBDC => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010EBF8 } else { 0x8010EBF4 };
            }
            0x8010EBF4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010EBF8;
            }
            0x8010EBF8 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010ECC0 } else { 0x8010EC04 };
            }
            0x8010EC04 => {
                p.cycles += 2;
                p.pc = 0x8010EC34;
            }
            0x8010EC0C => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010EC28 } else { 0x8010EC24 };
            }
            0x8010EC24 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010EC28;
            }
            0x8010EC28 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010ECC0 } else { 0x8010EC34 };
            }
            0x8010EC34 => {
                p.cycles += 10;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00004DD0));
                p.r[7] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010EC60 } else { 0x8010EC5C };
            }
            0x8010EC5C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010EC60;
            }
            0x8010EC60 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010EC70 } else { 0x8010EC6C };
            }
            0x8010EC6C => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010EC70;
            }
            0x8010EC70 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010EC8C } else { 0x8010EC7C };
            }
            0x8010EC7C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010EC9C;
            }
            0x8010EC8C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010EC9C;
            }
            0x8010EC9C => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010ECA8 } else { 0x8010ECA4 };
            }
            0x8010ECA4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010ECA8;
            }
            0x8010ECA8 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x8010ECF8 } else { 0x8010ECB8 };
                if b_taken { return; }
            }
            0x8010ECB8 => {
                p.cycles += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x8010ED04;
                return;
            }
            0x8010ECC0 => {
                p.cycles += 9;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004DD0));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[3].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010ECE8 } else { 0x8010ECE4 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010ece4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010ECE4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010ECE8;
            }
            0x8010ECE8 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x8010ED00 } else { 0x8010ECF8 };
            }
            0x8010ECF8 => {
                p.cycles += 2;
                p.r[31] = 0x8010ED00;
                p.r[5] = p.r[29].wrapping_add(0x00000028);
                p.pc = 0x80127228;
                return;
            }
            0x8010ED00 => {
                p.cycles += 1;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x8010ED04;
            }
            0x8010ED04 => {
                p.cycles += 3;
                p.r[2] = if (p.r[18] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x0000003C);
                p.pc = if b_taken { 0x8010EB40 } else { 0x8010ED10 };
                if b_taken { return; }
            }
            0x8010ED10 => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = (p.r16(p.r[2].wrapping_add(0x00004DC0)) as i16 as i32) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010ED5C } else { 0x8010ED24 };
            }
            0x8010ED24 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004DC8));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x8010ED5C } else { 0x8010ED40 };
            }
            0x8010ED40 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004DCC));
                                p.r[2] = p.r8(p.r[2].wrapping_add(0x0000000D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010EE24 } else { 0x8010ED5C };
            }
            0x8010ED5C => {
                p.cycles += 13;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000564));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000568));
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00004DC0), 0u32 as u16);
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.w32(p.r[3].wrapping_add(0x00000008), 0u32);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004DC8));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8010EDA0 } else { 0x8010ED90 };
            }
            0x8010ED90 => {
                p.cycles += 4;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00004DD0));
                                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.pc = 0x8010EDA0;
            }
            0x8010EDA0 => {
                p.cycles += 13;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000564));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(0x00000068);
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004DC8));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                                let b_taken = (p.r[2] as i32) > 0;
                p.pc = if b_taken { 0x8010EDE4 } else { 0x8010EDD4 };
            }
            0x8010EDD4 => {
                p.cycles += 2;
                p.r[31] = 0x8010EDDC;
                p.r[4] = 0u32 | 0xA0;
                p.pc = 0x80114E88;
                return;
            }
            0x8010EDDC => {
                p.cycles += 2;
                p.pc = 0x8010EDEC;
            }
            0x8010EDE4 => {
                p.cycles += 2;
                p.r[31] = 0x8010EDEC;
                p.r[4] = 0u32 | 0xA0;
                p.pc = 0x80114E10;
                return;
            }
            0x8010EDEC => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000564));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[18] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8010EE00;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x8011237C;
                return;
            }
            0x8010EE00 => {
                p.cycles += 2;
                let b_taken = (p.r[23] as i32) <= 0;
                p.pc = if b_taken { 0x8010EE24 } else { 0x8010EE08 };
            }
            0x8010EE08 => {
                p.cycles += 2;
                p.r[31] = 0x8010EE10;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x8010EE10 => {
                p.cycles += 5;
                p.w8(p.r[2].wrapping_add(0x000000B2), 0u32 as u8);
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < (p.r[23] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010EE08 } else { 0x8010EE24 };
                if p.cycles >= p.next_event { return; }
            }
            0x8010EE24 => {
                p.cycles += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000007C));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000074));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000070));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000006C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[29] = p.r[29].wrapping_add(0x00000080);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8010EE58 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x0000011C), 0u32);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010ee64(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010EE64 => {
                p.cycles += 10;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000011C));
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00004818);
                p.r[2] = p.r[4] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 1;
                p.r[3] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = if (p.r[4] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010EE9C } else { 0x8010EE8C };
            }
            0x8010EE8C => {
                p.cycles += 4;
                p.r[2] = p.r[4].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x0000011C), p.r[2]);
                p.pc = 0x8010EEA0;
            }
            0x8010EE9C => {
                p.cycles += 1;
                p.w32(p.r[28].wrapping_add(0x0000011C), 0u32);
                p.pc = 0x8010EEA0;
            }
            0x8010EEA0 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x8010EEA8 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000048));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010EED4 } else { 0x8010EEC8 };
            }
            0x8010EEC8 => {
                p.cycles += 2;
                p.r[31] = 0x8010EED0;
                p.pc = 0x8010EE64;
                return;
            }
            0x8010EED0 => {
                p.cycles += 1;
                p.w32(p.r[16].wrapping_add(0x00000048), p.r[2]);
                p.pc = 0x8010EED4;
            }
            0x8010EED4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000048));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010EF30 } else { 0x8010EEE4 };
            }
            0x8010EEE4 => {
                p.cycles += 19;
                p.w8(p.r[2].wrapping_add(0x00000000), 0u32 as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000048));
                p.r[3] = 0u32 | 0x1;
                p.w8(p.r[2].wrapping_add(0x00000001), p.r[3] as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000048));
                                p.w8(p.r[2].wrapping_add(0x00000002), 0u32 as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000048));
                                p.w8(p.r[2].wrapping_add(0x00000007), 0u32 as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000048));
                                p.w8(p.r[2].wrapping_add(0x00000003), p.r[3] as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000048));
                                p.w16(p.r[2].wrapping_add(0x00000010), 0u32 as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000048));
                                p.w8(p.r[2].wrapping_add(0x0000000B), 0u32 as u8);
                p.pc = 0x8010EF30;
            }
            0x8010EF30 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8010EF44 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                let b_taken = p.r[17] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.pc = if b_taken { 0x8010F004 } else { 0x8010EF7C };
            }
            0x8010EF7C => {
                p.cycles += 5;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000000)) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x8010EF90;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CB50;
                return;
            }
            0x8010EF90 => {
                p.cycles += 13;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[3] = p.r[16].wrapping_add(0x000001F0);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00004DEC), p.r[3]);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00004DE0), p.r[4] as u16);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000001F0));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00004DF0), p.r[3]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000204));
                p.r[18] = p.r[16].wrapping_add(0x000006DC);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[23] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x8010EFC8 } else { 0x8010EFC4 };
            }
            0x8010EFC4 => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x0000001F);
                p.pc = 0x8010EFC8;
            }
            0x8010EFC8 => {
                p.cycles += 15;
                p.r[2] = ((p.r[3] as i32) >> 5) as u32;
                p.r[2] = p.r[2] << 1;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00004DE8), p.r[2]);
                p.r[2] = p.r[16].wrapping_add(0x000006FC);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00004E00), p.r[2]);
                p.r[2] = p.r[16].wrapping_add(0x00000708);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00004E04), p.r[2]);
                p.r[2] = p.r[16].wrapping_add(0x00000236);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00004DD8), p.r[2]);
                p.pc = 0x8010F084;
            }
            0x8010F004 => {
                p.cycles += 5;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x8010F018;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CB70;
                return;
            }
            0x8010F018 => {
                p.cycles += 7;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00004DE0), p.r[3] as u16);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000005B4));
                p.r[18] = p.r[16].wrapping_add(0x0000071C);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[23] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x8010F038 } else { 0x8010F034 };
            }
            0x8010F034 => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x0000001F);
                p.pc = 0x8010F038;
            }
            0x8010F038 => {
                p.cycles += 19;
                p.r[2] = ((p.r[3] as i32) >> 5) as u32;
                p.r[2] = p.r[2] << 1;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00004DE8), p.r[2]);
                p.r[2] = p.r[16].wrapping_add(0x000005A0);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00004DEC), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000005A0));
                p.r[2] = p.r[16].wrapping_add(0x0000073C);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00004E00), p.r[2]);
                p.r[2] = p.r[16].wrapping_add(0x00000748);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00004E04), p.r[2]);
                p.r[2] = p.r[16].wrapping_add(0x000000DA);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00004DD8), p.r[2]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00004DF0), p.r[3]);
                p.pc = 0x8010F084;
            }
            0x8010F084 => {
                p.cycles += 2;
                p.r[31] = 0x8010F08C;
                p.pc = 0x8011CEDC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010f08c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010F08C => {
                p.cycles += 2;
                p.r[31] = 0x8010F094;
                p.r[22] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8011D0E0;
                return;
            }
            0x8010F094 => {
                p.cycles += 14;
                p.r[30] = p.r32(p.r[23].wrapping_add(0x00000118));
                p.r[21] = 0u32 | 0x190;
                p.r[19] = 0u32.wrapping_add(0u32);
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00004DD5);
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[17] as u8);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00004DF4), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00004DF8), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00004DFC), 0u32);
                let b_taken = (p.r[22] as i32) <= 0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = if b_taken { 0x8010F2C4 } else { 0x8010F0CC };
                if b_taken { return; }
            }
            0x8010F0CC => {
                p.cycles += 1;
                p.r[20] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.pc = 0x8010F0D0;
            }
            0x8010F0D0 => {
                p.cycles += 2;
                p.r[31] = 0x8010F0D8;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x8011CB50;
                return;
            }
            0x8010F0D8 => {
                p.cycles += 11;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000A8));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[6] = p.r32(p.r[16].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x8010F108 } else { 0x8010F104 };
            }
            0x8010F104 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x8010F108;
            }
            0x8010F108 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010F118 } else { 0x8010F114 };
            }
            0x8010F114 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010F118;
            }
            0x8010F118 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010F128 } else { 0x8010F124 };
            }
            0x8010F124 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010F128;
            }
            0x8010F128 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010F164 } else { 0x8010F134 };
            }
            0x8010F134 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010F150 } else { 0x8010F14C };
            }
            0x8010F14C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010F150;
            }
            0x8010F150 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010F1E8 } else { 0x8010F15C };
                if b_taken { return; }
            }
            0x8010F15C => {
                p.cycles += 2;
                p.pc = 0x8010F18C;
            }
            0x8010F164 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010F180 } else { 0x8010F17C };
            }
            0x8010F17C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010F180;
            }
            0x8010F180 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010F1E8 } else { 0x8010F18C };
                if b_taken { return; }
            }
            0x8010F18C => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010F1AC } else { 0x8010F1A8 };
                if b_taken { return; }
            }
            0x8010F1A8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010F1AC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010f1ac(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010F1AC => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010F1BC } else { 0x8010F1B8 };
            }
            0x8010F1B8 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010F1BC;
            }
            0x8010F1BC => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010F1D8 } else { 0x8010F1C8 };
            }
            0x8010F1C8 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010F1F8;
            }
            0x8010F1D8 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000AC));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010F1F8;
            }
            0x8010F1E8 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010F1F8;
            }
            0x8010F1F8 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010F204 } else { 0x8010F200 };
            }
            0x8010F200 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010F204;
            }
            0x8010F204 => {
                p.cycles += 9;
                p.r[17] = ((p.r[2] as i32) >> 3) as u32;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x000000AC));
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[3] = p.r[5].wrapping_sub(p.r[3]);
                p.r[5] = p.r[4].wrapping_sub(p.r[2]);
                let b_taken = p.r[5] != 0u32;
                p.pc = if b_taken { 0x8010F22C } else { 0x8010F228 };
            }
            0x8010F228 => {
                p.cycles += 1;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x8010F22C;
            }
            0x8010F22C => {
                p.cycles += 2;
                p.r[31] = 0x8010F234;
                p.r[4] = p.r[3].wrapping_add(0u32);
                p.pc = 0x80140E04;
                return;
            }
            0x8010F234 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000118));
                                let b_taken = p.r[3] == p.r[30];
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x8010F2B4 } else { 0x8010F244 };
            }
            0x8010F244 => {
                p.cycles += 3;
                p.r[2] = if (p.r[17] as i32) < 400 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[17] as i32) < (p.r[21] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x8010F2B4 } else { 0x8010F250 };
            }
            0x8010F250 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010F2B4 } else { 0x8010F258 };
            }
            0x8010F258 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010F270 } else { 0x8010F26C };
            }
            0x8010F26C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010F270;
            }
            0x8010F270 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 682 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8010F2B4 } else { 0x8010F27C };
            }
            0x8010F27C => {
                p.cycles += 7;
                p.w8(p.r[20].wrapping_add(0x00000000), p.r[2] as u8);
                p.w16(p.r[20].wrapping_add(0x0000000E), 0u32 as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000118));
                p.r[21] = p.r[17].wrapping_add(0u32);
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x8010F298;
                p.w16(p.r[20].wrapping_add(0x00000010), p.r[2] as u16);
                p.pc = 0x8011CEE8;
                return;
            }
            0x8010F298 => {
                p.cycles += 7;
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x3C;
                p.r[6] = 0x80180000;
                p.r[6] = p.r[6].wrapping_add(0x00000AF4);
                p.r[2] = p.r[2].wrapping_add(0x000006FC);
                p.r[31] = 0x8010F2B4;
                p.w32(p.r[20].wrapping_add(0x00000034), p.r[2]);
                p.pc = 0x80114C5C;
                return;
            }
            0x8010F2B4 => {
                p.cycles += 4;
                p.r[19] = p.r[19].wrapping_add(0x00000001);
                p.r[2] = if (p.r[19] as i32) < (p.r[22] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010F0D0 } else { 0x8010F2C4 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010f2c4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010F2C4 => {
                p.cycles += 4;
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = (p.r[7] as i32) <= 0;
                p.r[19] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8010F4EC } else { 0x8010F2D4 };
                if b_taken { return; }
            }
            0x8010F2D4 => {
                p.cycles += 2;
                p.r[20] = 0x80180000;
                p.r[20] = p.r[20].wrapping_add(0x00004DD4);
                p.pc = 0x8010F2DC;
            }
            0x8010F2DC => {
                p.cycles += 2;
                p.r[31] = 0x8010F2E4;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x8011D0EC;
                return;
            }
            0x8010F2E4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000005A0));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x8010F4D8 } else { 0x8010F2F4 };
                if b_taken { return; }
            }
            0x8010F2F4 => {
                p.cycles += 2;
                p.r[31] = 0x8010F2FC;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x8011CB70;
                return;
            }
            0x8010F2FC => {
                p.cycles += 11;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000A8));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[6] = p.r32(p.r[16].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x8010F32C } else { 0x8010F328 };
            }
            0x8010F328 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x8010F32C;
            }
            0x8010F32C => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010F33C } else { 0x8010F338 };
            }
            0x8010F338 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010F33C;
            }
            0x8010F33C => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010F34C } else { 0x8010F348 };
            }
            0x8010F348 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010F34C;
            }
            0x8010F34C => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010F388 } else { 0x8010F358 };
            }
            0x8010F358 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010F374 } else { 0x8010F370 };
            }
            0x8010F370 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010F374;
            }
            0x8010F374 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010F40C } else { 0x8010F380 };
                if b_taken { return; }
            }
            0x8010F380 => {
                p.cycles += 2;
                p.pc = 0x8010F3B0;
            }
            0x8010F388 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010F3A4 } else { 0x8010F3A0 };
            }
            0x8010F3A0 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010F3A4;
            }
            0x8010F3A4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010F40C } else { 0x8010F3B0 };
                if b_taken { return; }
            }
            0x8010F3B0 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010F3D0 } else { 0x8010F3CC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010f3cc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010F3CC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010F3D0;
            }
            0x8010F3D0 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010F3E0 } else { 0x8010F3DC };
            }
            0x8010F3DC => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010F3E0;
            }
            0x8010F3E0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010F3FC } else { 0x8010F3EC };
            }
            0x8010F3EC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010F41C;
            }
            0x8010F3FC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000AC));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010F41C;
            }
            0x8010F40C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010F41C;
            }
            0x8010F41C => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010F428 } else { 0x8010F424 };
            }
            0x8010F424 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010F428;
            }
            0x8010F428 => {
                p.cycles += 9;
                p.r[17] = ((p.r[2] as i32) >> 3) as u32;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x000000AC));
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[3] = p.r[5].wrapping_sub(p.r[3]);
                p.r[5] = p.r[4].wrapping_sub(p.r[2]);
                let b_taken = p.r[5] != 0u32;
                p.pc = if b_taken { 0x8010F450 } else { 0x8010F44C };
            }
            0x8010F44C => {
                p.cycles += 1;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x8010F450;
            }
            0x8010F450 => {
                p.cycles += 2;
                p.r[31] = 0x8010F458;
                p.r[4] = p.r[3].wrapping_add(0u32);
                p.pc = 0x80140E04;
                return;
            }
            0x8010F458 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000118));
                                let b_taken = p.r[3] == p.r[30];
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x8010F4D8 } else { 0x8010F468 };
                if b_taken { return; }
            }
            0x8010F468 => {
                p.cycles += 3;
                p.r[2] = if (p.r[17] as i32) < 400 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[17] as i32) < (p.r[21] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x8010F4D8 } else { 0x8010F474 };
                if b_taken { return; }
            }
            0x8010F474 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010F4D8 } else { 0x8010F47C };
                if b_taken { return; }
            }
            0x8010F47C => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010F494 } else { 0x8010F490 };
            }
            0x8010F490 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010F494;
            }
            0x8010F494 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 682 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8010F4D8 } else { 0x8010F4A0 };
                if b_taken { return; }
            }
            0x8010F4A0 => {
                p.cycles += 7;
                p.w8(p.r[20].wrapping_add(0x00000000), p.r[2] as u8);
                p.w16(p.r[20].wrapping_add(0x0000000E), 0u32 as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000118));
                p.r[21] = p.r[17].wrapping_add(0u32);
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x8010F4BC;
                p.w16(p.r[20].wrapping_add(0x00000010), p.r[2] as u16);
                p.pc = 0x8011D0EC;
                return;
            }
            0x8010F4BC => {
                p.cycles += 7;
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x3C;
                p.r[6] = 0x80180000;
                p.r[6] = p.r[6].wrapping_add(0x00000AF4);
                p.r[2] = p.r[2].wrapping_add(0x0000073C);
                p.r[31] = 0x8010F4D8;
                p.w32(p.r[20].wrapping_add(0x00000034), p.r[2]);
                p.pc = 0x80114C5C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010f4d8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010F4D8 => {
                p.cycles += 5;
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[19] = p.r[19].wrapping_add(0x00000001);
                p.r[2] = if (p.r[19] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010F2DC } else { 0x8010F4EC };
                if b_taken { return; }
            }
            0x8010F4EC => {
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
            0x8010F520 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF98);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[20]);
                p.r[20] = 0x80180000;
                p.r[20] = p.r[20].wrapping_add(0x00004DD4);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[16]);
                p.r[2] = (p.r8(p.r[20].wrapping_add(0x00000000)) as i8 as i32) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010F98C } else { 0x8010F554 };
                if b_taken { return; }
            }
            0x8010F554 => {
                p.cycles += 22;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00004E08));
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00004E00));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                                p.r[18] = p.r[3].wrapping_sub(p.r[2]);
                p.op_mult(p.r[18], p.r[18]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[6] = p.lo;
                p.r[16] = p.r[3].wrapping_sub(p.r[2]);
                                p.op_mult(p.r[16], p.r[16]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000008));
                                p.r[19] = p.r[3].wrapping_sub(p.r[2]);
                p.r[8] = p.lo;
                p.r[31] = 0x8010F5AC;
                p.r[4] = p.r[6].wrapping_add(p.r[8]);
                p.pc = 0x8013FC44;
                return;
            }
            0x8010F5AC => {
                p.cycles += 2;
                let b_taken = p.r[16] != 0u32;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x8010F5B8 } else { 0x8010F5B4 };
            }
            0x8010F5B4 => {
                p.cycles += 1;
                p.r[16] = 0u32 | 0x1;
                p.pc = 0x8010F5B8;
            }
            0x8010F5B8 => {
                p.cycles += 2;
                let b_taken = p.r[17] != 0u32;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x8010F5C4 } else { 0x8010F5C0 };
            }
            0x8010F5C0 => {
                p.cycles += 1;
                p.r[17] = 0u32 | 0x1;
                p.pc = 0x8010F5C4;
            }
            0x8010F5C4 => {
                p.cycles += 2;
                p.r[31] = 0x8010F5CC;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80140E04;
                return;
            }
            0x8010F5CC => {
                p.cycles += 4;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8010F5DC;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80140E04;
                return;
            }
            0x8010F5DC => {
                p.cycles += 8;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00004E04));
                                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000008));
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x4B;
                p.r[31] = 0x8010F5FC;
                p.r[18] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80156B8C;
                return;
            }
            0x8010F5FC => {
                p.cycles += 15;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00004E04));
                                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00004DE2)) as u32;
                                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 8 { 1 } else { 0 };
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00004DE2), p.r[3] as u16);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010F6F8 } else { 0x8010F638 };
            }
            0x8010F638 => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00004DF8));
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00004DE8));
                p.r[31] = 0x8010F650;
                p.r[6] = 0u32 | 0x5A;
                p.pc = 0x80156C70;
                return;
            }
            0x8010F650 => {
                p.cycles += 9;
                p.r[4] = p.r[29].wrapping_add(0x00000028);
                p.r[16] = p.r[29].wrapping_add(0x00000030);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00004DF8), p.r[2]);
                p.w16(p.r[29].wrapping_add(0x00000028), p.r[18] as u16);
                p.w16(p.r[29].wrapping_add(0x0000002A), 0u32 as u16);
                p.r[31] = 0x8010F674;
                p.w16(p.r[29].wrapping_add(0x0000002C), p.r[17] as u16);
                p.pc = 0x801409D4;
                return;
            }
            0x8010F674 => {
                p.cycles += 4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[20].wrapping_add(0x00000020);
                p.r[31] = 0x8010F684;
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x80154118;
                return;
            }
            0x8010F684 => {
                p.cycles += 25;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00004E00));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[2]);
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00004E00));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[2]);
                p.r[7] = 0x80180000;
                p.r[7] = p.r32(p.r[7].wrapping_add(0x00004E00));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000008));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1;
                p.r[4] = 0u32 | 0x66;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = 0x8010F6E8;
                p.pc = 0x80124384;
                return;
            }
            0x8010F6E8 => {
                p.cycles += 4;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00004E00));
                p.r[31] = 0x8010F6F8;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011244C;
                return;
            }
            0x8010F6F8 => {
                p.cycles += 14;
                p.r[7] = 0x80180000;
                p.r[7] = p.r32(p.r[7].wrapping_add(0x00004E00));
                p.r[8] = 0x80180000;
                p.r[8] = p.r32(p.r[8].wrapping_add(0x00004E08));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[8].wrapping_add(0x00000000));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[8].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[8].wrapping_add(0x00000008));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x8010F734 } else { 0x8010F730 };
            }
            0x8010F730 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x8010F734;
            }
            0x8010F734 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010F744 } else { 0x8010F740 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010f740(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010F740 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010F744;
            }
            0x8010F744 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010F754 } else { 0x8010F750 };
            }
            0x8010F750 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010F754;
            }
            0x8010F754 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010F790 } else { 0x8010F760 };
            }
            0x8010F760 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010F77C } else { 0x8010F778 };
            }
            0x8010F778 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010F77C;
            }
            0x8010F77C => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010F848 } else { 0x8010F788 };
                if b_taken { return; }
            }
            0x8010F788 => {
                p.cycles += 2;
                p.pc = 0x8010F7B8;
            }
            0x8010F790 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010F7AC } else { 0x8010F7A8 };
            }
            0x8010F7A8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010F7AC;
            }
            0x8010F7AC => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010F848 } else { 0x8010F7B8 };
                if b_taken { return; }
            }
            0x8010F7B8 => {
                p.cycles += 11;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00004E00));
                p.r[7] = 0x80180000;
                p.r[7] = p.r32(p.r[7].wrapping_add(0x00004E08));
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000008));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010F7E8 } else { 0x8010F7E4 };
            }
            0x8010F7E4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010F7E8;
            }
            0x8010F7E8 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010F7F8 } else { 0x8010F7F4 };
            }
            0x8010F7F4 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010F7F8;
            }
            0x8010F7F8 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010F814 } else { 0x8010F804 };
            }
            0x8010F804 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000008));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010F824;
            }
            0x8010F814 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010F824;
            }
            0x8010F824 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010F830 } else { 0x8010F82C };
                if b_taken { return; }
            }
            0x8010F82C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010F830;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010f830(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010F830 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 15 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010F8E0 } else { 0x8010F840 };
            }
            0x8010F840 => {
                p.cycles += 2;
                p.pc = 0x8010F884;
            }
            0x8010F848 => {
                p.cycles += 10;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004E00));
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00004E08));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010F874 } else { 0x8010F870 };
            }
            0x8010F870 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010F874;
            }
            0x8010F874 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 15 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010F8E0 } else { 0x8010F884 };
            }
            0x8010F884 => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00004E08));
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00004DD4), 0u32 as u8);
                p.r[31] = 0x8010F89C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011160C;
                return;
            }
            0x8010F89C => {
                p.cycles += 4;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00004E08));
                p.r[31] = 0x8010F8AC;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011216C;
                return;
            }
            0x8010F8AC => {
                p.cycles += 9;
                p.r[4] = 0x80180000;
                p.r[4] = (p.r16(p.r[4].wrapping_add(0x00004DE4)) as i16 as i32) as u32;
                p.r[2] = 0x80180000;
                p.r[2] = (p.r16(p.r[2].wrapping_add(0x00004DE0)) as i16 as i32) as u32;
                p.r[5] = 0u32 | 0xF;
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8010F8D0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x800E5628;
                return;
            }
            0x8010F8D0 => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0x66;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8010F8E0;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80124384;
                return;
            }
            0x8010F8E0 => {
                p.cycles += 6;
                p.r[2] = 0x80180000;
                p.r[2] = (p.r16(p.r[2].wrapping_add(0x00004DE2)) as i16 as i32) as u32;
                                p.r[2] = if (p.r[2] as i32) < 101 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x66;
                p.pc = if b_taken { 0x8010F93C } else { 0x8010F8F8 };
            }
            0x8010F8F8 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004DD8));
                                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8010F940 } else { 0x8010F914 };
            }
            0x8010F914 => {
                p.cycles += 10;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004DEC));
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00004DF0));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = if (p.r[3] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x8010F98C } else { 0x8010F93C };
            }
            0x8010F93C => {
                p.cycles += 1;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8010F940;
            }
            0x8010F940 => {
                p.cycles += 4;
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00004DD4), 0u32 as u8);
                p.r[31] = 0x8010F950;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80124384;
                return;
            }
            0x8010F950 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004DD8));
                                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010F98C } else { 0x8010F96C };
            }
            0x8010F96C => {
                p.cycles += 4;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00004E00));
                p.r[31] = 0x8010F97C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011160C;
                return;
            }
            0x8010F97C => {
                p.cycles += 4;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00004E00));
                p.r[31] = 0x8010F98C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011216C;
                return;
            }
            0x8010F98C => {
                p.cycles += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[29] = p.r[29].wrapping_add(0x00000068);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8010F9B0 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = (p.r8(p.r[2].wrapping_add(0x00004DD4)) as i8 as i32) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8010F9C0 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF78);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x00004E16);
                p.w32(p.r[29].wrapping_add(0x00000080), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000007C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000078), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000074), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[17]);
                p.r[2] = (p.r16(p.r[16].wrapping_add(0x00000000)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x8010FD1C } else { 0x8010F9F8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010f9f8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010F9F8 => {
                p.cycles += 15;
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00004E70));
                p.r[2] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[16].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = p.r16(p.r[5].wrapping_add(0x000000A0)) as u32;
                                p.w16(p.r[29].wrapping_add(0x00000018), p.r[2] as u16);
                p.r[2] = p.r16(p.r[5].wrapping_add(0x000000A2)) as u32;
                                p.w16(p.r[29].wrapping_add(0x0000001A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[5].wrapping_add(0x000000A4)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[5] = p.r[5].wrapping_add(0x00000080);
                p.r[31] = 0x8010FA34;
                p.w16(p.r[29].wrapping_add(0x0000001C), p.r[2] as u16);
                p.pc = 0x801409D4;
                return;
            }
            0x8010FA34 => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00004E70));
                p.r[5] = p.r[16].wrapping_add(0x00000002);
                p.r[6] = p.r[16].wrapping_add(0x0000000E);
                p.r[31] = 0x8010FA4C;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.pc = 0x80154118;
                return;
            }
            0x8010FA4C => {
                p.cycles += 6;
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00004E70));
                p.r[4] = p.r[16].wrapping_add(0x0000001A);
                p.r[6] = 0u32 | 0xC;
                p.r[31] = 0x8010FA64;
                p.r[5] = p.r[5].wrapping_add(0x000000A8);
                p.pc = 0x80138878;
                return;
            }
            0x8010FA64 => {
                p.cycles += 26;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00004E70));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000E));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00004E70));
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00004E28));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00004E70));
                p.r[18] = 0u32.wrapping_add(0u32);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00004E2C));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B0));
                p.r[21] = p.r[16].wrapping_add(0x0000005A);
                p.r[19] = p.r[16].wrapping_add(0x00000026);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000B0), p.r[2]);
                p.pc = 0x8010FACC;
            }
            0x8010FACC => {
                p.cycles += 7;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[4] = p.r32(p.r[21].wrapping_add(0x00000000));
                p.r[20] = p.r[29].wrapping_add(0x00000030);
                p.r[16] = p.r[20].wrapping_add(p.r[17]);
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8010FAE8;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.pc = 0x80154118;
                return;
            }
            0x8010FAE8 => {
                p.cycles += 25;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00004E70));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[3].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00004E70));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[3].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004E70));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000B0));
                p.r[19] = p.r[19].wrapping_add(0x0000000C);
                p.r[17] = p.r[17].wrapping_add(0x0000000C);
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = if (p.r[18] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[3]);
                p.pc = if b_taken { 0x8010FACC } else { 0x8010FB4C };
                if p.cycles >= p.next_event { return; }
            }
            0x8010FB4C => {
                p.cycles += 3;
                p.r[18] = 0u32.wrapping_add(0u32);
                p.r[17] = p.r[29].wrapping_add(0x00000018);
                p.r[16] = p.r[20].wrapping_add(0u32);
                p.pc = 0x8010FB58;
            }
            0x8010FB58 => {
                p.cycles += 2;
                p.r[31] = 0x8010FB60;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800EF340;
                return;
            }
            0x8010FB60 => {
                p.cycles += 6;
                p.w32(p.r[17].wrapping_add(0x00000008), p.r[2]);
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x0000000C);
                p.pc = if b_taken { 0x8010FB58 } else { 0x8010FB78 };
                if p.cycles >= p.next_event { return; }
            }
            0x8010FB78 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[5] = 0u32 | 0x50;
                p.r[31] = 0x8010FB8C;
                p.r[4] = p.r[2].wrapping_sub(p.r[4]);
                p.pc = 0x80140E04;
                return;
            }
            0x8010FB8C => {
                p.cycles += 9;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00004E70));
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w16(p.r[3].wrapping_add(0x000000A0), p.r[2] as u16);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[5] = 0u32 | 0x50;
                p.r[31] = 0x8010FBB0;
                p.r[4] = p.r[2].wrapping_sub(p.r[4]);
                p.pc = 0x80140E04;
                return;
            }
            0x8010FBB0 => {
                p.cycles += 20;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00004E70));
                                p.w16(p.r[3].wrapping_add(0x000000A2), p.r[2] as u16);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00004E70));
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x000000A0)) as u32;
                                p.w16(p.r[29].wrapping_add(0x00000018), p.r[2] as u16);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x000000A2)) as u32;
                p.r[17] = 0x80180000;
                p.r[17] = p.r[17].wrapping_add(0x00004E70);
                p.w16(p.r[29].wrapping_add(0x0000001A), p.r[2] as u16);
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x000000A4)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[5] = p.r[5].wrapping_add(0x00000080);
                p.r[31] = 0x8010FC00;
                p.w16(p.r[29].wrapping_add(0x0000001C), p.r[2] as u16);
                p.pc = 0x801409D4;
                return;
            }
            0x8010FC00 => {
                p.cycles += 6;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[5] = (p.r16(p.r[17].wrapping_add(0xFFFFFFA2)) as i16 as i32) as u32;
                p.r[6] = 0u32 | 0x14;
                p.r[7] = 0u32 | 0x915;
                p.r[31] = 0x8010FC18;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x800D6FD8;
                return;
            }
            0x8010FC18 => {
                p.cycles += 4;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[16] as i32) < 501 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010FC44 } else { 0x8010FC28 };
            }
            0x8010FC28 => {
                p.cycles += 2;
                let b_taken = (p.r[16] as i32) <= 0;
                p.pc = if b_taken { 0x8010FC98 } else { 0x8010FC30 };
            }
            0x8010FC30 => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00004E10)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010FC98 } else { 0x8010FC44 };
            }
            0x8010FC44 => {
                p.cycles += 8;
                p.r[4] = 0u32 | 0x915;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00004E16), 0u32 as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00004E14), 0u32 as u16);
                p.r[31] = 0x8010FC64;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80124384;
                return;
            }
            0x8010FC64 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8010FC74;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x801116E0;
                return;
            }
            0x8010FC74 => {
                p.cycles += 9;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[3] = (p.r16(p.r[17].wrapping_add(0xFFFFFFA2)) as i16 as i32) as u32;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x19;
                p.r[2] = p.r[17].wrapping_add(0xFFFFFFB4);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[31] = 0x8010FC98;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.pc = 0x800DC65C;
                return;
            }
            0x8010FC98 => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = (p.r16(p.r[2].wrapping_add(0x00004E16)) as i16 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x915;
                p.pc = if b_taken { 0x8010FD1C } else { 0x8010FCAC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010fcac(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010FCAC => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004E70));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00004E14), 0u32 as u16);
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.r[31] = 0x8010FCCC;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80124384;
                return;
            }
            0x8010FCCC => {
                p.cycles += 12;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00004E70));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(0x00000050);
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00004E70));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8010FCFC;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x801117B4;
                return;
            }
            0x8010FCFC => {
                p.cycles += 8;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00004E6C));
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[3].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x0000000E)) as u32;
                p.pc = 0x8010FD1C;
            }
            0x8010FD1C => {
                p.cycles += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000080));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000007C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000074));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000070));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000006C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[29] = p.r[29].wrapping_add(0x00000088);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8010FD44 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF90);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[16]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000079)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x64;
                p.pc = if b_taken { 0x8010FD6C } else { 0x8010FD68 };
            }
            0x8010FD68 => {
                p.cycles += 1;
                p.w16(p.r[28].wrapping_add(0x00000544), p.r[2] as u16);
                p.pc = 0x8010FD6C;
            }
            0x8010FD6C => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[28].wrapping_add(0x0000017A)) as u32;
                p.r[4] = (p.r16(p.r[28].wrapping_add(0x00000178)) as i16 as i32) as u32;
                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                p.w16(p.r[28].wrapping_add(0x0000017A), p.r[3] as u16);
                let b_taken = p.r[4] == 0u32;
                p.pc = if b_taken { 0x8010FF54 } else { 0x8010FD90 };
                if b_taken { return; }
            }
            0x8010FD90 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000079)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010FF54 } else { 0x8010FDA0 };
                if b_taken { return; }
            }
            0x8010FDA0 => {
                p.cycles += 3;
                p.w16(p.r[28].wrapping_add(0x0000017A), 0u32 as u16);
                p.r[31] = 0x8010FDAC;
                p.pc = 0x80138888;
                return;
            }
            0x8010FDAC => {
                p.cycles += 16;
                p.r[3] = 0x10620000;
                p.r[3] = p.r[3] | 0x4DD3;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = p.r16(p.r[28].wrapping_add(0x0000017C)) as u32;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x000000D4));
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[5] = p.r[3] ^ 0x1;
                p.w16(p.r[28].wrapping_add(0x0000017C), p.r[5] as u16);
                p.r[9] = p.hi;
                p.r[3] = ((p.r[9] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3].wrapping_add(0x0000000A);
                p.r[2] = 0u32 | 0x1;
                p.w16(p.r[28].wrapping_add(0x00000178), p.r[3] as u16);
                let b_taken = p.r[4] != p.r[2];
                p.pc = if b_taken { 0x8010FE78 } else { 0x8010FDEC };
            }
            0x8010FDEC => {
                p.cycles += 2;
                let b_taken = p.r[5] != 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFB8);
                p.pc = if b_taken { 0x8010FDF8 } else { 0x8010FDF4 };
            }
            0x8010FDF4 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x48;
                p.pc = 0x8010FDF8;
            }
            0x8010FDF8 => {
                p.cycles += 9;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFFF20);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = 0u32 | 0x38;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[4] = p.r[17].wrapping_add(0x0000076C);
                p.r[5] = p.r[29].wrapping_add(0x00000028);
                p.r[31] = 0x8010FE1C;
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x80154118;
                return;
            }
            0x8010FE1C => {
                p.cycles += 21;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000073C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000740));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000744));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000058);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x8010FE70;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8010A2AC;
                return;
            }
            0x8010FE70 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0xAA;
                p.pc = 0x8010FF00;
                return;
            }
            0x8010FE78 => {
                p.cycles += 2;
                let b_taken = p.r[5] != 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFF88);
                p.pc = if b_taken { 0x8010FE84 } else { 0x8010FE80 };
            }
            0x8010FE80 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x78;
                p.pc = 0x8010FE84;
            }
            0x8010FE84 => {
                p.cycles += 9;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0u32 | 0x110;
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = 0u32 | 0x68;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[4] = p.r[17].wrapping_add(0x0000076C);
                p.r[5] = p.r[29].wrapping_add(0x00000028);
                p.r[31] = 0x8010FEA8;
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x80154118;
                return;
            }
            0x8010FEA8 => {
                p.cycles += 21;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000073C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000740));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000744));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000058);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x8010FEFC;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x80109F94;
                return;
            }
            0x8010FEFC => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0xAA;
                p.pc = 0x8010FF00;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010ff00(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010FF00 => {
                p.cycles += 14;
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000004C), 0u32);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000020)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000750));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] & 0xFFF;
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[3]);
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x8010FF38;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CB70;
                return;
            }
            0x8010FF38 => {
                p.cycles += 7;
                p.r[3] = 0u32 | 0x5;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000118));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[6] = p.r[29].wrapping_add(0x00000048);
                p.r[31] = 0x8010FF54;
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x800D9D38;
                return;
            }
            0x8010FF54 => {
                p.cycles += 13;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000056C));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000A8));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00003F64), p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000AC));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00003F68), p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000B0));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00003F6C), p.r[2]);
                p.r[31] = 0x8010FF88;
                p.pc = 0x8011C3EC;
                return;
            }
            0x8010FF88 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFE8);
                p.pc = if b_taken { 0x8010FF98 } else { 0x8010FF94 };
            }
            0x8010FF94 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0xF0;
                p.pc = 0x8010FF98;
            }
            0x8010FF98 => {
                p.cycles += 6;
                p.w32(p.r[28].wrapping_add(0x0000054C), p.r[2]);
                p.r[2] = (p.r16(p.r[28].wrapping_add(0x00000544)) as i16 as i32) as u32;
                p.r[3] = (p.r16(p.r[28].wrapping_add(0x0000017E)) as i16 as i32) as u32;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFE2);
                let b_taken = p.r[3] != p.r[2];
                p.r[4] = 0u32 | 0x3D;
                p.pc = if b_taken { 0x8010FFC0 } else { 0x8010FFB0 };
            }
            0x8010FFB0 => {
                p.cycles += 4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8010FFC0;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x8010FFC0 => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[28].wrapping_add(0x0000017E)) as u32;
                p.r[4] = (p.r16(p.r[28].wrapping_add(0x00000544)) as i16 as i32) as u32;
                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                p.w16(p.r[28].wrapping_add(0x0000017E), p.r[3] as u16);
                let b_taken = p.r[4] == 0u32;
                p.pc = if b_taken { 0x801101C8 } else { 0x8010FFE4 };
                if b_taken { return; }
            }
            0x8010FFE4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000079)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0x0000073C);
                p.pc = if b_taken { 0x801101C8 } else { 0x8010FFF4 };
                if b_taken { return; }
            }
            0x8010FFF4 => {
                p.cycles += 2;
                p.r[31] = 0x8010FFFC;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8011C8E4;
                return;
            }
            0x8010FFFC => {
                p.cycles += 4;
                p.r[4] = p.r[2] << 16;
                p.w16(p.r[28].wrapping_add(0x00000184), p.r[2] as u16);
                p.r[31] = 0x8011000C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CEE8;
                return;
            }
            0x8011000C => {
                p.cycles += 12;
                p.r[7] = p.r[2].wrapping_add(0u32);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000073C));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000006FC));
                p.r[2] = p.r[7].wrapping_add(0x000006FC);
                p.w32(p.r[28].wrapping_add(0x00000550), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000740));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000700));
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000744));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x00000704));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x80110040 } else { 0x8011003C };
            }
            0x8011003C => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x80110040;
            }
            0x80110040 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80110050 } else { 0x8011004C };
            }
            0x8011004C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80110050;
            }
            0x80110050 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x80110060 } else { 0x8011005C };
            }
            0x8011005C => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x80110060;
            }
            0x80110060 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011009C } else { 0x8011006C };
                if b_taken { return; }
            }
            0x8011006C => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000744));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000704));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80110088 } else { 0x80110084 };
                if b_taken { return; }
            }
            0x80110084 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80110088;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

