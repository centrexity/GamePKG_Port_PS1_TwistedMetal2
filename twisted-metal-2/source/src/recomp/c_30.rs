// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800FDEC4 {
        if v_pc >= 0x800FD050 && v_pc <= 0x800FD184 { f_800fd050(p); return; }
        if v_pc >= 0x800FD18C && v_pc <= 0x800FD418 { f_800fd18c(p); return; }
        if v_pc >= 0x800FD424 && v_pc <= 0x800FD5E0 { f_800fd424(p); return; }
        if v_pc >= 0x800FD5E8 && v_pc <= 0x800FD7C0 { f_800fd5e8(p); return; }
        if v_pc >= 0x800FD7DC && v_pc <= 0x800FD888 { f_800fd7dc(p); return; }
        if v_pc >= 0x800FD948 && v_pc <= 0x800FDBB8 { f_800fd948(p); return; }
        if v_pc >= 0x800FDBC4 && v_pc <= 0x800FDDE8 { f_800fdbc4(p); return; }
        if v_pc >= 0x800FDDF0 && v_pc <= 0x800FDEB0 { f_800fddf0(p); return; }
    } else {
        if v_pc >= 0x800FDEC4 && v_pc <= 0x800FDFC4 { f_800fdec4(p); return; }
        if v_pc >= 0x800FDFD8 && v_pc <= 0x800FE234 { f_800fdfd8(p); return; }
        if v_pc >= 0x800FE23C && v_pc <= 0x800FE2E4 { f_800fe23c(p); return; }
        if v_pc >= 0x800FE2EC && v_pc <= 0x800FE384 { f_800fe2ec(p); return; }
        if v_pc >= 0x800FE38C && v_pc <= 0x800FE504 { f_800fe38c(p); return; }
        if v_pc >= 0x800FE50C && v_pc <= 0x800FE5B8 { f_800fe50c(p); return; }
        if v_pc >= 0x800FE5C4 && v_pc <= 0x800FE7FC { f_800fe5c4(p); return; }
        if v_pc >= 0x800FE858 && v_pc <= 0x800FEA20 { f_800fe858(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800fd050(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FD050 => {
                p.cycles += 2;
                let b_taken = p.r[4] == p.r[2];
                p.pc = if b_taken { 0x800FD080 } else { 0x800FD058 };
            }
            0x800FD058 => {
                p.cycles += 2;
                p.pc = 0x800FD0B8;
            }
            0x800FD060 => {
                p.cycles += 4;
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x00003EA8);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800FD09C;
            }
            0x800FD070 => {
                p.cycles += 4;
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x00003EB8);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800FD09C;
            }
            0x800FD080 => {
                p.cycles += 4;
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x00003EC8);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800FD09C;
            }
            0x800FD090 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x00003ED8);
                p.pc = 0x800FD09C;
            }
            0x800FD09C => {
                p.cycles += 3;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800FD0A8;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x8014E130;
                return;
            }
            0x800FD0A8 => {
                p.cycles += 4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = p.r[16].wrapping_add(0x00000008);
                p.r[31] = 0x800FD0B8;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x8014E130;
                return;
            }
            0x800FD0B8 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FD0D0 => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.r[19] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[5] = p.r[29].wrapping_add(0x00000020);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[31] = 0x800FD0FC;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.pc = 0x800EC8A0;
                return;
            }
            0x800FD0FC => {
                p.cycles += 3;
                p.r[3] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800FD530 } else { 0x800FD108 };
                if b_taken { return; }
            }
            0x800FD108 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000020)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800FD530 } else { 0x800FD118 };
                if b_taken { return; }
            }
            0x800FD118 => {
                p.cycles += 5;
                p.r[16] = p.r32(p.r[3].wrapping_add(0x00000030));
                p.r[2] = p.r32(p.r[3].wrapping_add(0x000005A0));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = p.r[3].wrapping_add(0x000004FC);
                p.pc = if b_taken { 0x800FD200 } else { 0x800FD12C };
                if b_taken { return; }
            }
            0x800FD12C => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x2;
                p.r[5] = 0u32 | 0x24;
                p.r[6] = 0u32 | 0x96;
                p.r[31] = 0x800FD140;
                p.r[7] = 0u32 | 0x24;
                p.pc = 0x80114284;
                return;
            }
            0x800FD140 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000A6C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800FD170 } else { 0x800FD158 };
            }
            0x800FD158 => {
                p.cycles += 2;
                p.r[31] = 0x800FD160;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800FB878;
                return;
            }
            0x800FD160 => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0x2;
                p.r[5] = 0u32 | 0x30;
                p.r[6] = 0u32 | 0x4F;
                p.pc = 0x800FD1B0;
                return;
            }
            0x800FD170 => {
                p.cycles += 2;
                p.r[31] = 0x800FD178;
                p.pc = 0x800D1C18;
                return;
            }
            0x800FD178 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x2;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800FD19C } else { 0x800FD184 };
                if b_taken { return; }
            }
            0x800FD184 => {
                p.cycles += 2;
                p.r[31] = 0x800FD18C;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800FB878;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fd18c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FD18C => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0x2;
                p.r[5] = 0u32 | 0x30;
                p.r[6] = 0u32 | 0x1D;
                p.pc = 0x800FD1B0;
            }
            0x800FD19C => {
                p.cycles += 2;
                p.r[31] = 0x800FD1A4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800FB878;
                return;
            }
            0x800FD1A4 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x2;
                p.r[5] = 0u32 | 0x30;
                p.r[6] = 0u32 | 0x31;
                p.pc = 0x800FD1B0;
            }
            0x800FD1B0 => {
                p.cycles += 18;
                p.r[7] = p.r[18] << 1;
                p.r[7] = p.r[7].wrapping_add(p.r[18]);
                p.r[7] = p.r[7] << 2;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00002408);
                p.r[7] = p.r[7].wrapping_add(p.r[3]);
                p.r[8] = p.r[18] << 2;
                p.r[8] = p.r[8].wrapping_add(p.r[18]);
                p.r[3] = p.r[8] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[8]);
                p.r[3] = p.r[3] << 3;
                p.r[8] = 0x80180000;
                p.r[8] = p.r[8].wrapping_add(0x00002420);
                p.r[3] = p.r[3].wrapping_add(p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[31] = 0x800FD1F8;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[19]);
                p.pc = 0x80113A14;
                return;
            }
            0x800FD1F8 => {
                p.cycles += 2;
                p.r[31] = 0x800FD200;
                p.r[4] = 0u32 | 0x2;
                p.pc = 0x801142B0;
                return;
            }
            0x800FD200 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000A6C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[18] << 4;
                p.pc = if b_taken { 0x800FD298 } else { 0x800FD218 };
            }
            0x800FD218 => {
                p.cycles += 32;
                p.r[6] = 0x80180000;
                p.r[6] = p.r[6].wrapping_add(0x0000295C);
                p.r[2] = p.r[2].wrapping_sub(p.r[18]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[18]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[18]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[2].wrapping_add(p.r[6]);
                p.r[7] = 0u32 | 0x7;
                p.r[4] = 0u32 | 0x44;
                p.r[5] = 0u32 | 0x59;
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[7] as u16);
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[4] as u16);
                p.w16(p.r[3].wrapping_add(0x00000010), p.r[5] as u16);
                p.w16(p.r[3].wrapping_add(0x00000012), p.r[4] as u16);
                p.r[4] = 0u32 | 0x50;
                p.r[6] = p.r[6].wrapping_add(0x00000024);
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.w16(p.r[3].wrapping_add(0x00000018), p.r[7] as u16);
                p.w16(p.r[3].wrapping_add(0x0000001A), p.r[4] as u16);
                p.w16(p.r[3].wrapping_add(0x00000020), p.r[5] as u16);
                p.r[5] = 0u32 | 0x6;
                p.w16(p.r[3].wrapping_add(0x00000022), p.r[4] as u16);
                p.r[3] = 0u32 | 0x43;
                p.r[4] = 0u32 | 0x5A;
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000C), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000E), p.r[3] as u16);
                p.r[3] = 0u32 | 0x51;
                p.pc = 0x800FD3A8;
            }
            0x800FD298 => {
                p.cycles += 2;
                p.r[31] = 0x800FD2A0;
                p.pc = 0x800D1C18;
                return;
            }
            0x800FD2A0 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x2;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[18] << 4;
                p.pc = if b_taken { 0x800FD32C } else { 0x800FD2AC };
            }
            0x800FD2AC => {
                p.cycles += 32;
                p.r[6] = 0x80180000;
                p.r[6] = p.r[6].wrapping_add(0x0000295C);
                p.r[2] = p.r[2].wrapping_sub(p.r[18]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[18]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[18]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[2].wrapping_add(p.r[6]);
                p.r[7] = 0u32 | 0x7;
                p.r[4] = 0u32 | 0x12;
                p.r[5] = 0u32 | 0x59;
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[7] as u16);
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[4] as u16);
                p.w16(p.r[3].wrapping_add(0x00000010), p.r[5] as u16);
                p.w16(p.r[3].wrapping_add(0x00000012), p.r[4] as u16);
                p.r[4] = 0u32 | 0x1E;
                p.r[6] = p.r[6].wrapping_add(0x00000024);
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.w16(p.r[3].wrapping_add(0x00000018), p.r[7] as u16);
                p.w16(p.r[3].wrapping_add(0x0000001A), p.r[4] as u16);
                p.w16(p.r[3].wrapping_add(0x00000020), p.r[5] as u16);
                p.r[5] = 0u32 | 0x6;
                p.w16(p.r[3].wrapping_add(0x00000022), p.r[4] as u16);
                p.r[3] = 0u32 | 0x11;
                p.r[4] = 0u32 | 0x5A;
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000C), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000E), p.r[3] as u16);
                p.r[3] = 0u32 | 0x1F;
                p.pc = 0x800FD3A8;
            }
            0x800FD32C => {
                p.cycles += 31;
                p.r[6] = 0x80180000;
                p.r[6] = p.r[6].wrapping_add(0x0000295C);
                p.r[2] = p.r[2].wrapping_sub(p.r[18]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[18]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[18]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[2].wrapping_add(p.r[6]);
                p.r[7] = 0u32 | 0x7;
                p.r[4] = 0u32 | 0x26;
                p.r[5] = 0u32 | 0x59;
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[7] as u16);
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[4] as u16);
                p.w16(p.r[3].wrapping_add(0x00000010), p.r[5] as u16);
                p.w16(p.r[3].wrapping_add(0x00000012), p.r[4] as u16);
                p.r[4] = 0u32 | 0x32;
                p.r[6] = p.r[6].wrapping_add(0x00000024);
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.w16(p.r[3].wrapping_add(0x00000018), p.r[7] as u16);
                p.w16(p.r[3].wrapping_add(0x0000001A), p.r[4] as u16);
                p.w16(p.r[3].wrapping_add(0x00000020), p.r[5] as u16);
                p.r[5] = 0u32 | 0x6;
                p.w16(p.r[3].wrapping_add(0x00000022), p.r[4] as u16);
                p.r[3] = 0u32 | 0x25;
                p.r[4] = 0u32 | 0x5A;
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000C), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000E), p.r[3] as u16);
                p.r[3] = 0u32 | 0x33;
                p.pc = 0x800FD3A8;
            }
            0x800FD3A8 => {
                p.cycles += 8;
                p.w16(p.r[2].wrapping_add(0x00000010), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x00000012), p.r[3] as u16);
                p.w16(p.r[2].wrapping_add(0x00000014), p.r[4] as u16);
                p.w16(p.r[2].wrapping_add(0x00000016), p.r[3] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000003A)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800FD3CC } else { 0x800FD3C8 };
            }
            0x800FD3C8 => {
                p.cycles += 1;
                p.w16(p.r[17].wrapping_add(0x0000003A), p.r[2] as u16);
                p.pc = 0x800FD3CC;
            }
            0x800FD3CC => {
                p.cycles += 12;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x000000A4));
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000003A)) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800FD400 } else { 0x800FD3FC };
            }
            0x800FD3FC => {
                p.cycles += 1;
                p.on_break(0x800FD3FC);
                return;
            }
            0x800FD400 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800FD418 } else { 0x800FD40C };
            }
            0x800FD40C => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800FD418 } else { 0x800FD414 };
            }
            0x800FD414 => {
                p.cycles += 1;
                p.on_break(0x800FD414);
                return;
            }
            0x800FD418 => {
                p.cycles += 3;
                p.r[17] = p.lo;
                p.r[31] = 0x800FD424;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800FBDD4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fd424(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FD424 => {
                p.cycles += 14;
                p.r[4] = 0x51EB0000;
                p.r[4] = p.r[4] | 0x851F;
                p.r[3] = p.r[17] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.r[3] = p.r[3] << 1;
                p.op_mult(p.r[3], p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[9] = p.hi;
                p.r[4] = ((p.r[9] as i32) >> 5) as u32;
                p.r[17] = p.r[4].wrapping_sub(p.r[3]);
                let b_taken = (p.r[17] as i32) <= 0;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x800FD470 } else { 0x800FD45C };
            }
            0x800FD45C => {
                p.cycles += 3;
                p.r[2] = if (p.r[17] as i32) < 83 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32 | 0x52;
                p.pc = if b_taken { 0x800FD474 } else { 0x800FD468 };
            }
            0x800FD468 => {
                p.cycles += 2;
                p.r[3] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800FD474;
            }
            0x800FD470 => {
                p.cycles += 1;
                p.r[3] = 0u32 | 0x1;
                p.pc = 0x800FD474;
            }
            0x800FD474 => {
                p.cycles += 3;
                p.r[17] = p.r[3].wrapping_add(0u32);
                let b_taken = p.r[17] == 0u32;
                p.r[2] = p.r[18] << 4;
                p.pc = if b_taken { 0x800FD4F0 } else { 0x800FD480 };
            }
            0x800FD480 => {
                p.cycles += 25;
                p.r[2] = p.r[2].wrapping_sub(p.r[18]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[18]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[18]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0x00002964)) as u32;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[6] = p.r16(p.r[1].wrapping_add(0x00002974)) as u32;
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x0000295C);
                p.r[16] = p.r[2].wrapping_add(p.r[16]);
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.r[6] = p.r[6].wrapping_add(p.r[17]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x0000296C), p.r[3] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x0000297C), p.r[6] as u16);
                p.r[31] = 0x800FD4E4;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800FBD04;
                return;
            }
            0x800FD4E4 => {
                p.cycles += 3;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x800FD4F0;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80144BA0;
                return;
            }
            0x800FD4F0 => {
                p.cycles += 12;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[16] = p.r[18] << 4;
                p.r[16] = p.r[16].wrapping_sub(p.r[18]);
                p.r[16] = p.r[16] << 3;
                p.r[16] = p.r[16].wrapping_sub(p.r[18]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_sub(p.r[18]);
                p.r[16] = p.r[16] << 2;
                p.r[17] = 0x80180000;
                p.r[17] = p.r[17].wrapping_add(0x00002980);
                p.r[31] = 0x800FD520;
                p.r[5] = p.r[16].wrapping_add(p.r[17]);
                p.pc = 0x80144BA0;
                return;
            }
            0x800FD520 => {
                p.cycles += 4;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[17] = p.r[17].wrapping_add(0x00000018);
                p.r[31] = 0x800FD530;
                p.r[5] = p.r[16].wrapping_add(p.r[17]);
                p.pc = 0x80144BA0;
                return;
            }
            0x800FD530 => {
                p.cycles += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FD550 => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[17].wrapping_add(0x00000090), p.r[5]);
                p.w8(p.r[17].wrapping_add(0x0000014C), p.r[2] as u8);
                p.r[31] = 0x800FD57C;
                p.r[16] = p.r[6].wrapping_add(0u32);
                p.pc = 0x800FD6C4;
                return;
            }
            0x800FD57C => {
                p.cycles += 3;
                p.r[16] = p.r[16] & 0xFF;
                let b_taken = p.r[16] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800FD59C } else { 0x800FD588 };
            }
            0x800FD588 => {
                p.cycles += 3;
                p.r[5] = p.r[17].wrapping_add(0x000007C8);
                p.r[31] = 0x800FD594;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x800FDCAC;
                return;
            }
            0x800FD594 => {
                p.cycles += 2;
                p.pc = 0x800FD5C8;
            }
            0x800FD59C => {
                p.cycles += 9;
                p.r[2] = 0u32 | 0x2;
                p.w16(p.r[17].wrapping_add(0x000007D6), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3E8;
                p.w16(p.r[17].wrapping_add(0x000007F8), p.r[2] as u16);
                p.w8(p.r[17].wrapping_add(0x000007CE), 0u32 as u8);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000090));
                p.r[2] = 0u32 | 0xC0;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x800FD5C8 } else { 0x800FD5C0 };
            }
            0x800FD5C0 => {
                p.cycles += 2;
                p.r[31] = 0x800FD5C8;
                p.r[4] = p.r[17].wrapping_add(0x000007C8);
                p.pc = 0x8010EEA8;
                return;
            }
            0x800FD5C8 => {
                p.cycles += 2;
                p.r[31] = 0x800FD5D0;
                p.pc = 0x80109440;
                return;
            }
            0x800FD5D0 => {
                p.cycles += 2;
                p.r[31] = 0x800FD5D8;
                p.pc = 0x80108CF0;
                return;
            }
            0x800FD5D8 => {
                p.cycles += 2;
                p.r[31] = 0x800FD5E0;
                p.pc = 0x800D79C4;
                return;
            }
            0x800FD5E0 => {
                p.cycles += 2;
                p.r[31] = 0x800FD5E8;
                p.pc = 0x80112820;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fd5e8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FD5E8 => {
                p.cycles += 8;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.w8(p.r[17].wrapping_add(0x000007CC), 0u32 as u8);
                p.w16(p.r[17].wrapping_add(0x000007FC), 0u32 as u16);
                p.w8(p.r[17].wrapping_add(0x000000F2), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x000000F1), 0u32 as u8);
                p.w32(p.r[17].wrapping_add(0x000000F4), 0u32);
                p.r[31] = 0x800FD608;
                p.r[18] = 0u32 | 0x1;
                p.pc = 0x800FF764;
                return;
            }
            0x800FD608 => {
                p.cycles += 7;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[6] = 0u32 | 0x2;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w16(p.r[17].wrapping_add(0x000000C8), 0u32 as u16);
                p.r[31] = 0x800FD624;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[18]);
                p.pc = 0x800E4D8C;
                return;
            }
            0x800FD624 => {
                p.cycles += 4;
                p.r[4] = p.r[17].wrapping_add(0x000000D0);
                p.w32(p.r[17].wrapping_add(0x0000008C), 0u32);
                p.r[31] = 0x800FD634;
                p.pc = 0x800EC938;
                return;
            }
            0x800FD634 => {
                p.cycles += 5;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800FD648;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011D660;
                return;
            }
            0x800FD648 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800FD654;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8011D6A4;
                return;
            }
            0x800FD654 => {
                p.cycles += 12;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[17].wrapping_add(0x00000155), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000156), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000157), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000158), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x0000014D), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000235), p.r[2] as u8);
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800FD684;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CB50;
                return;
            }
            0x800FD684 => {
                p.cycles += 3;
                p.r[16] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[16] == 0u32;
                p.pc = if b_taken { 0x800FD6A0 } else { 0x800FD690 };
            }
            0x800FD690 => {
                p.cycles += 2;
                p.r[31] = 0x800FD698;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80153E3C;
                return;
            }
            0x800FD698 => {
                p.cycles += 2;
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[18]);
                p.pc = 0x800FD6A0;
            }
            0x800FD6A0 => {
                p.cycles += 2;
                p.r[31] = 0x800FD6A8;
                p.pc = 0x800FBB6C;
                return;
            }
            0x800FD6A8 => {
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
            0x800FD6C4 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.r[4] = p.r[17].wrapping_add(0x0000009C);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[31] = 0x800FD6E8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x800FDC20;
                return;
            }
            0x800FD6E8 => {
                p.cycles += 15;
                p.r[4] = p.r[17].wrapping_add(0x00000234);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[17].wrapping_add(0x00000094), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000095), 0u32 as u8);
                p.w16(p.r[17].wrapping_add(0x000006E4), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x000006E6), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x000006E8), 0u32 as u16);
                p.w32(p.r[17].wrapping_add(0x000006FC), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000700), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000708), 0u32);
                p.w32(p.r[17].wrapping_add(0x0000070C), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000710), 0u32);
                p.w32(p.r[17].wrapping_add(0x000001EC), p.r[2]);
                p.r[31] = 0x800FD724;
                p.pc = 0x800E4D54;
                return;
            }
            0x800FD724 => {
                p.cycles += 2;
                p.r[31] = 0x800FD72C;
                p.pc = 0x80129AF8;
                return;
            }
            0x800FD72C => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x3;
                let b_taken = p.r[2] == p.r[3];
                p.r[4] = 0u32 | 0x9;
                p.pc = if b_taken { 0x800FD740 } else { 0x800FD738 };
            }
            0x800FD738 => {
                p.cycles += 2;
                p.r[4] = 0x801B0000;
                p.r[4] = (p.r8(p.r[4].wrapping_add(0x00002B55)) as i8 as i32) as u32;
                p.pc = 0x800FD740;
            }
            0x800FD740 => {
                p.cycles += 2;
                p.r[31] = 0x800FD748;
                p.pc = 0x800F636C;
                return;
            }
            0x800FD748 => {
                p.cycles += 28;
                p.r[18] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r[18] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.r[16] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                                p.w32(p.r[17].wrapping_add(0x000006FC), p.r[2]);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                                p.w32(p.r[17].wrapping_add(0x00000700), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000018E)) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[19] = (p.r16(p.r[1].wrapping_add(0x00001DF0)) as i16 as i32) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.w32(p.r[17].wrapping_add(0x00000704), p.r[2]);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00001DFE)) as i8 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800FD804 } else { 0x800FD7B8 };
                if b_taken { return; }
            }
            0x800FD7B8 => {
                p.cycles += 2;
                p.r[31] = 0x800FD7C0;
                p.pc = 0x80138888;
                return;
            }
            0x800FD7C0 => {
                p.cycles += 7;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0x00001DFE)) as i8 as i32) as u32;
                                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800FD7E0 } else { 0x800FD7DC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fd7dc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FD7DC => {
                p.cycles += 1;
                p.on_break(0x800FD7DC);
                return;
            }
            0x800FD7E0 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800FD7F8 } else { 0x800FD7EC };
            }
            0x800FD7EC => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800FD7F8 } else { 0x800FD7F4 };
            }
            0x800FD7F4 => {
                p.cycles += 1;
                p.on_break(0x800FD7F4);
                return;
            }
            0x800FD7F8 => {
                p.cycles += 3;
                p.r[3] = p.hi;
                p.r[4] = p.r[18] << 1;
                p.pc = 0x800FD808;
            }
            0x800FD804 => {
                p.cycles += 1;
                p.r[4] = p.r[18] << 1;
                p.pc = 0x800FD808;
            }
            0x800FD808 => {
                p.cycles += 29;
                p.r[4] = p.r[4].wrapping_add(p.r[18]);
                p.r[4] = p.r[4] << 3;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r[2].wrapping_add(0x00001DF2);
                p.r[3] = p.r[3] << 1;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[6] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                p.r[5] = p.r[5].wrapping_sub(p.r[2]);
                let b_taken = p.r[5] != 0u32;
                p.r[4] = p.r[6].wrapping_sub(p.r[3]);
                p.pc = if b_taken { 0x800FD880 } else { 0x800FD87C };
            }
            0x800FD87C => {
                p.cycles += 1;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x800FD880;
            }
            0x800FD880 => {
                p.cycles += 2;
                p.r[31] = 0x800FD888;
                p.pc = 0x80140E04;
                return;
            }
            0x800FD888 => {
                p.cycles += 48;
                p.r[3] = 0x80160000;
                p.r[3] = p.r[3].wrapping_add(0x00002900);
                p.w32(p.r[17].wrapping_add(0x00000710), p.r[2]);
                p.w16(p.r[17].wrapping_add(0x000006EC), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x000006EE), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x000006F0), 0u32 as u16);
                p.w32(p.r[17].wrapping_add(0x00000720), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000724), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000728), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000714), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000718), 0u32);
                p.w32(p.r[17].wrapping_add(0x0000071C), 0u32);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                                p.w16(p.r[17].wrapping_add(0x0000072C), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00002902)) as u32;
                                p.w16(p.r[17].wrapping_add(0x0000072E), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00002904)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000730), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00002906)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000732), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00002908)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000734), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000290A)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000736), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000290C)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000738), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000290E)) as u32;
                                p.w16(p.r[17].wrapping_add(0x0000073A), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00002910)) as u32;
                                p.w16(p.r[17].wrapping_add(0x0000073C), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.pc = 0x800FD948;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fd948(p: &mut Psx) {
    match p.pc {
            0x800FD948 => {
                p.cycles += 118;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002914));
                                p.w32(p.r[17].wrapping_add(0x00000740), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002918));
                                p.w32(p.r[17].wrapping_add(0x00000744), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000291C));
                                p.w32(p.r[17].wrapping_add(0x00000748), p.r[2]);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                                p.w16(p.r[17].wrapping_add(0x0000076C), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00002902)) as u32;
                                p.w16(p.r[17].wrapping_add(0x0000076E), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00002904)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000770), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00002906)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000772), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00002908)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000774), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000290A)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000776), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000290C)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000778), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000290E)) as u32;
                                p.w16(p.r[17].wrapping_add(0x0000077A), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00002910)) as u32;
                                p.w16(p.r[17].wrapping_add(0x0000077C), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002914));
                                p.w32(p.r[17].wrapping_add(0x00000780), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002918));
                                p.w32(p.r[17].wrapping_add(0x00000784), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000291C));
                                p.w32(p.r[17].wrapping_add(0x00000788), p.r[2]);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                                p.w16(p.r[17].wrapping_add(0x000007A4), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00002902)) as u32;
                                p.w16(p.r[17].wrapping_add(0x000007A6), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00002904)) as u32;
                                p.w16(p.r[17].wrapping_add(0x000007A8), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00002906)) as u32;
                                p.w16(p.r[17].wrapping_add(0x000007AA), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00002908)) as u32;
                                p.w16(p.r[17].wrapping_add(0x000007AC), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000290A)) as u32;
                                p.w16(p.r[17].wrapping_add(0x000007AE), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000290C)) as u32;
                                p.w16(p.r[17].wrapping_add(0x000007B0), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000290E)) as u32;
                                p.w16(p.r[17].wrapping_add(0x000007B2), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00002910)) as u32;
                                p.w16(p.r[17].wrapping_add(0x000007B4), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002914));
                                p.w32(p.r[17].wrapping_add(0x000007B8), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002918));
                                p.w32(p.r[17].wrapping_add(0x000007BC), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000291C));
                                p.w32(p.r[17].wrapping_add(0x000007C0), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000006FC));
                                p.w32(p.r[17].wrapping_add(0x0000078C), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000700));
                                p.w32(p.r[17].wrapping_add(0x00000790), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000704));
                p.r[16] = p.r[17].wrapping_add(0x0000014C);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x64;
                p.w32(p.r[17].wrapping_add(0x00000794), p.r[2]);
                p.r[31] = 0x800FDB20;
                p.pc = 0x800FFECC;
                return;
            }
            0x800FDB20 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000090));
                p.r[31] = 0x800FDB2C;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800FE15C;
                return;
            }
            0x800FDB2C => {
                p.cycles += 13;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000186)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000014);
                p.w16(p.r[17].wrapping_add(0x00000186), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000186)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[17].wrapping_add(0x000001F0), p.r[2]);
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000090));
                p.r[16] = p.r[17].wrapping_add(0x000005A4);
                p.r[31] = 0x800FDB60;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800FF638;
                return;
            }
            0x800FDB60 => {
                p.cycles += 2;
                p.r[31] = 0x800FDB68;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800F34D4;
                return;
            }
            0x800FDB68 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x000006FC));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000700));
                p.r[6] = p.r32(p.r[17].wrapping_add(0x00000704));
                p.r[31] = 0x800FDB7C;
                p.pc = 0x800EFF34;
                return;
            }
            0x800FDB7C => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800FDB88;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800F3628;
                return;
            }
            0x800FDB88 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800FDB94;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x800F3670;
                return;
            }
            0x800FDB94 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800FDBA0;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x800F0944;
                return;
            }
            0x800FDBA0 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800FDBAC;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x800DF84C;
                return;
            }
            0x800FDBAC => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800FDBB8;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x800FDFC4;
                return;
            }
            0x800FDBB8 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800FDBC4;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x800EF48C;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_800fdbc4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FDBC4 => {
                p.cycles += 23;
                p.w16(p.r[17].wrapping_add(0x000000C6), p.r[2] as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000006FC));
                                p.w32(p.r[17].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000700));
                                p.w32(p.r[17].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000704));
                                p.w32(p.r[17].wrapping_add(0x0000001C), p.r[2]);
                p.w16(p.r[17].wrapping_add(0x0000000C), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x0000000E), 0u32 as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000710));
                                p.w16(p.r[17].wrapping_add(0x00000010), p.r[2] as u16);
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
            0x800FDC20 => {
                p.cycles += 35;
                p.w8(p.r[4].wrapping_add(0x00000000), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000001), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000002), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000003), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000006), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000007), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000008), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000009), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000000A), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000000B), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000000D), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000000E), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000001A), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000000F), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000010), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000011), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000012), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000013), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000014), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000017), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000001C), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000001D), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000015), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000001E), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000001F), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000021), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000024), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000022), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000025), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000005), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000026), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000027), 0u32 as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FDCAC => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.r[6] = p.r[6] & 0xFF;
                let b_taken = p.r[6] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.pc = if b_taken { 0x800FDCD0 } else { 0x800FDCC4 };
            }
            0x800FDCC4 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000030));
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = 0x800FDCD8;
            }
            0x800FDCD0 => {
                p.cycles += 2;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000090));
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = 0x800FDCD8;
            }
            0x800FDCD8 => {
                p.cycles += 9;
                p.w8(p.r[16].wrapping_add(0x00000005), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000006), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000004), 0u32 as u8);
                p.w16(p.r[16].wrapping_add(0x00000034), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000028), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000026), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000036), 0u32 as u16);
                p.w8(p.r[16].wrapping_add(0x00000007), 0u32 as u8);
                p.r[2] = p.r[3] << 16;
                p.pc = 0x800FDCFC;
            }
            0x800FDCFC => {
                p.cycles += 10;
                p.r[2] = ((p.r[2] as i32) >> 15) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w16(p.r[2].wrapping_add(0x0000000E), 0u32 as u16);
                p.r[2] = p.r[3].wrapping_add(0x00000001);
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3] << 16;
                p.pc = if b_taken { 0x800FDCFC } else { 0x800FDD24 };
                if p.cycles >= p.next_event { return; }
            }
            0x800FDD24 => {
                p.cycles += 21;
                p.r[2] = 0u32 | 0x2;
                p.w16(p.r[16].wrapping_add(0x0000001E), 0u32 as u16);
                p.w8(p.r[16].wrapping_add(0x0000000D), 0u32 as u8);
                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1;
                p.w16(p.r[16].wrapping_add(0x00000018), p.r[2] as u16);
                p.r[2] = 0u32 | 0x63;
                p.w16(p.r[16].wrapping_add(0x0000002E), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[2] = 0u32 | 0xC8;
                p.w16(p.r[16].wrapping_add(0x00000032), p.r[2] as u16);
                p.r[2] = 0u32 | 0x5;
                p.w16(p.r[16].wrapping_add(0x00000022), p.r[2] as u16);
                p.r[2] = 0u32 | 0x6B;
                p.r[3] = 0u32 | 0x3E8;
                p.w8(p.r[16].wrapping_add(0x0000000C), p.r[2] as u8);
                p.r[2] = 0u32 | 0x80;
                p.w16(p.r[16].wrapping_add(0x00000030), p.r[3] as u16);
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x2BC;
                p.pc = if b_taken { 0x800FDEFC } else { 0x800FDD78 };
                if b_taken { return; }
            }
            0x800FDD78 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < 129 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x40;
                p.pc = if b_taken { 0x800FDE0C } else { 0x800FDD84 };
                if b_taken { return; }
            }
            0x800FDD84 => {
                p.cycles += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x2BC;
                p.pc = if b_taken { 0x800FDEC4 } else { 0x800FDD8C };
                if b_taken { return; }
            }
            0x800FDD8C => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < 65 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x20;
                p.pc = if b_taken { 0x800FDDD0 } else { 0x800FDD98 };
            }
            0x800FDD98 => {
                p.cycles += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x4B0;
                p.pc = if b_taken { 0x800FDEA4 } else { 0x800FDDA0 };
                if b_taken { return; }
            }
            0x800FDDA0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < 33 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x10;
                p.pc = if b_taken { 0x800FDDBC } else { 0x800FDDAC };
            }
            0x800FDDAC => {
                p.cycles += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x168;
                p.pc = if b_taken { 0x800FDE98 } else { 0x800FDDB4 };
                if b_taken { return; }
            }
            0x800FDDB4 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0xA;
                p.pc = 0x800FDF7C;
                return;
            }
            0x800FDDBC => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x30;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x44C;
                p.pc = if b_taken { 0x800FDEB0 } else { 0x800FDDC8 };
                if b_taken { return; }
            }
            0x800FDDC8 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0xA;
                p.pc = 0x800FDF7C;
                return;
            }
            0x800FDDD0 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x60;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x2BC;
                p.pc = if b_taken { 0x800FDEE4 } else { 0x800FDDDC };
                if b_taken { return; }
            }
            0x800FDDDC => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < 97 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x50;
                p.pc = if b_taken { 0x800FDDF8 } else { 0x800FDDE8 };
                if b_taken { return; }
            }
            0x800FDDE8 => {
                p.cycles += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x578;
                p.pc = if b_taken { 0x800FDED0 } else { 0x800FDDF0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fddf0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FDDF0 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0xA;
                p.pc = 0x800FDF7C;
                return;
            }
            0x800FDDF8 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x70;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x640;
                p.pc = if b_taken { 0x800FDEF0 } else { 0x800FDE04 };
                if b_taken { return; }
            }
            0x800FDE04 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0xA;
                p.pc = 0x800FDF7C;
                return;
            }
            0x800FDE0C => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xC0;
                let b_taken = p.r[4] == p.r[2];
                p.pc = if b_taken { 0x800FDF3C } else { 0x800FDE18 };
                if b_taken { return; }
            }
            0x800FDE18 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < 193 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xA0;
                p.pc = if b_taken { 0x800FDE5C } else { 0x800FDE24 };
            }
            0x800FDE24 => {
                p.cycles += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x168;
                p.pc = if b_taken { 0x800FDF1C } else { 0x800FDE2C };
                if b_taken { return; }
            }
            0x800FDE2C => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < 161 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x90;
                p.pc = if b_taken { 0x800FDE48 } else { 0x800FDE38 };
            }
            0x800FDE38 => {
                p.cycles += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x2BC;
                p.pc = if b_taken { 0x800FDF10 } else { 0x800FDE40 };
                if b_taken { return; }
            }
            0x800FDE40 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0xA;
                p.pc = 0x800FDF7C;
                return;
            }
            0x800FDE48 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xB0;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x2BC;
                p.pc = if b_taken { 0x800FDF30 } else { 0x800FDE54 };
                if b_taken { return; }
            }
            0x800FDE54 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0xA;
                p.pc = 0x800FDF7C;
                return;
            }
            0x800FDE5C => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xE0;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x168;
                p.pc = if b_taken { 0x800FDF74 } else { 0x800FDE68 };
                if b_taken { return; }
            }
            0x800FDE68 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < 225 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xD0;
                p.pc = if b_taken { 0x800FDE84 } else { 0x800FDE74 };
            }
            0x800FDE74 => {
                p.cycles += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x190;
                p.pc = if b_taken { 0x800FDF5C } else { 0x800FDE7C };
                if b_taken { return; }
            }
            0x800FDE7C => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0xA;
                p.pc = 0x800FDF7C;
                return;
            }
            0x800FDE84 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xF0;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x2BC;
                p.pc = if b_taken { 0x800FDF68 } else { 0x800FDE90 };
                if b_taken { return; }
            }
            0x800FDE90 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0xA;
                p.pc = 0x800FDF7C;
                return;
            }
            0x800FDE98 => {
                p.cycles += 3;
                p.w16(p.r[16].wrapping_add(0x0000002C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x18;
                p.pc = 0x800FDF7C;
                return;
            }
            0x800FDEA4 => {
                p.cycles += 3;
                p.w16(p.r[16].wrapping_add(0x0000002C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x18;
                p.pc = 0x800FDF7C;
                return;
            }
            0x800FDEB0 => {
                p.cycles += 5;
                p.w16(p.r[16].wrapping_add(0x0000002C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x18;
                p.w16(p.r[16].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3;
                p.pc = 0x800FDF84;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fdec4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FDEC4 => {
                p.cycles += 3;
                p.w16(p.r[16].wrapping_add(0x0000002C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x18;
                p.pc = 0x800FDF7C;
            }
            0x800FDED0 => {
                p.cycles += 5;
                p.w16(p.r[16].wrapping_add(0x0000002C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x18;
                p.w16(p.r[16].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3;
                p.pc = 0x800FDF84;
            }
            0x800FDEE4 => {
                p.cycles += 3;
                p.w16(p.r[16].wrapping_add(0x0000002C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x18;
                p.pc = 0x800FDF7C;
            }
            0x800FDEF0 => {
                p.cycles += 3;
                p.w16(p.r[16].wrapping_add(0x0000002C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x18;
                p.pc = 0x800FDF7C;
            }
            0x800FDEFC => {
                p.cycles += 5;
                p.w16(p.r[16].wrapping_add(0x0000002C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x18;
                p.w16(p.r[16].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = 0u32 | 0x4;
                p.pc = 0x800FDF84;
            }
            0x800FDF10 => {
                p.cycles += 3;
                p.w16(p.r[16].wrapping_add(0x0000002C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x18;
                p.pc = 0x800FDF7C;
            }
            0x800FDF1C => {
                p.cycles += 5;
                p.w16(p.r[16].wrapping_add(0x0000002C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x18;
                p.w16(p.r[16].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3;
                p.pc = 0x800FDF84;
            }
            0x800FDF30 => {
                p.cycles += 3;
                p.w16(p.r[16].wrapping_add(0x0000002C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x18;
                p.pc = 0x800FDF7C;
            }
            0x800FDF3C => {
                p.cycles += 4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.w16(p.r[16].wrapping_add(0x0000002C), p.r[3] as u16);
                p.r[31] = 0x800FDF4C;
                p.pc = 0x8010EEA8;
                return;
            }
            0x800FDF4C => {
                p.cycles += 4;
                p.r[2] = 0u32 | 0x18;
                p.w16(p.r[16].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3;
                p.pc = 0x800FDF84;
            }
            0x800FDF5C => {
                p.cycles += 3;
                p.w16(p.r[16].wrapping_add(0x0000002C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x18;
                p.pc = 0x800FDF7C;
            }
            0x800FDF68 => {
                p.cycles += 3;
                p.w16(p.r[16].wrapping_add(0x0000002C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x18;
                p.pc = 0x800FDF7C;
            }
            0x800FDF74 => {
                p.cycles += 2;
                p.w16(p.r[16].wrapping_add(0x0000002C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x18;
                p.pc = 0x800FDF7C;
            }
            0x800FDF7C => {
                p.cycles += 2;
                p.w16(p.r[16].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = 0u32 | 0x5;
                p.pc = 0x800FDF84;
            }
            0x800FDF84 => {
                p.cycles += 5;
                p.w8(p.r[16].wrapping_add(0x0000000B), p.r[2] as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000044));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800FDF9C } else { 0x800FDF98 };
            }
            0x800FDF98 => {
                p.cycles += 1;
                p.w16(p.r[2].wrapping_add(0x0000000C), 0u32 as u16);
                p.pc = 0x800FDF9C;
            }
            0x800FDF9C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000040));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800FDFB0 } else { 0x800FDFAC };
            }
            0x800FDFAC => {
                p.cycles += 1;
                p.w16(p.r[2].wrapping_add(0x0000000C), 0u32 as u16);
                p.pc = 0x800FDFB0;
            }
            0x800FDFB0 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FDFC4 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = if b_taken { 0x800FDFF4 } else { 0x800FDFD8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fdfd8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FDFD8 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[16] = p.r[4].wrapping_add(0x0000014C);
                p.r[4] = p.r[2] << 16;
                p.r[31] = 0x800FDFEC;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CB50;
                return;
            }
            0x800FDFEC => {
                p.cycles += 2;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800FE00C;
            }
            0x800FDFF4 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                p.r[16] = p.r[4].wrapping_add(0x000004FC);
                p.r[4] = p.r[2] << 16;
                p.r[31] = 0x800FE008;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CB70;
                return;
            }
            0x800FE008 => {
                p.cycles += 1;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800FE00C;
            }
            0x800FE00C => {
                p.cycles += 48;
                p.r[2] = 0u32 | 0x6;
                p.w32(p.r[5].wrapping_add(0x000000B4), p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000048)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w16(p.r[5].wrapping_add(0x000000B8), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000004E)) as u32;
                                p.w16(p.r[5].wrapping_add(0x000000BA), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000042)) as u32;
                p.r[4] = 0u32 | 0x18;
                p.r[2] = p.r[4].wrapping_sub(p.r[2]);
                p.w16(p.r[5].wrapping_add(0x000000BC), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000048)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w16(p.r[5].wrapping_add(0x000000C0), p.r[3] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000004E)) as u32;
                                p.w16(p.r[5].wrapping_add(0x000000C2), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000042)) as u32;
                                p.r[2] = p.r[4].wrapping_sub(p.r[2]);
                p.w16(p.r[5].wrapping_add(0x000000C4), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000048)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w16(p.r[5].wrapping_add(0x000000C8), p.r[3] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000050)) as u32;
                                p.w16(p.r[5].wrapping_add(0x000000CA), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000042)) as u32;
                                p.r[2] = p.r[4].wrapping_sub(p.r[2]);
                p.w16(p.r[5].wrapping_add(0x000000CC), p.r[2] as u16);
                p.pc = 0x800FE0CC;
            }
            0x800FE0CC => {
                p.cycles += 36;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000048)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w16(p.r[5].wrapping_add(0x000000D0), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000050)) as u32;
                                p.w16(p.r[5].wrapping_add(0x000000D2), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000042)) as u32;
                                p.r[2] = p.r[4].wrapping_sub(p.r[2]);
                p.w16(p.r[5].wrapping_add(0x000000D4), p.r[2] as u16);
                p.w16(p.r[5].wrapping_add(0x000000D8), 0u32 as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000004E)) as u32;
                                p.w16(p.r[5].wrapping_add(0x000000DA), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000042)) as u32;
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.w16(p.r[5].wrapping_add(0x000000DC), p.r[4] as u16);
                p.w16(p.r[5].wrapping_add(0x000000E0), 0u32 as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000004E)) as u32;
                                p.w16(p.r[5].wrapping_add(0x000000E2), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000046)) as u32;
                                p.w16(p.r[5].wrapping_add(0x000000E4), p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FE15C => {
                p.cycles += 27;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x19;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.w16(p.r[16].wrapping_add(0x00000068), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3;
                p.w16(p.r[16].wrapping_add(0x0000006E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x4;
                p.w32(p.r[16].wrapping_add(0x0000009C), 0u32);
                p.w16(p.r[16].wrapping_add(0x0000001A), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000022), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000016), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000028), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000003C), 0u32 as u16);
                p.w8(p.r[16].wrapping_add(0x00000003), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000005), p.r[2] as u8);
                p.r[2] = 0u32 | 0x8;
                p.w16(p.r[16].wrapping_add(0x00000034), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w8(p.r[16].wrapping_add(0x00000007), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000008), p.r[2] as u8);
                p.w16(p.r[16].wrapping_add(0x00000092), 0u32 as u16);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800FE1CC } else { 0x800FE1C8 };
            }
            0x800FE1C8 => {
                p.cycles += 1;
                p.w32(p.r[16].wrapping_add(0x000000A8), p.r[2]);
                p.pc = 0x800FE1CC;
            }
            0x800FE1CC => {
                p.cycles += 4;
                p.w8(p.r[16].wrapping_add(0x00000002), 0u32 as u8);
                p.r[2] = 0u32 | 0x80;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 129 { 1 } else { 0 };
                p.pc = if b_taken { 0x800FE33C } else { 0x800FE1DC };
                if b_taken { return; }
            }
            0x800FE1DC => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x40;
                p.pc = if b_taken { 0x800FE260 } else { 0x800FE1E4 };
                if b_taken { return; }
            }
            0x800FE1E4 => {
                p.cycles += 2;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 65 { 1 } else { 0 };
                p.pc = if b_taken { 0x800FE30C } else { 0x800FE1EC };
                if b_taken { return; }
            }
            0x800FE1EC => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x20;
                p.pc = if b_taken { 0x800FE228 } else { 0x800FE1F4 };
            }
            0x800FE1F4 => {
                p.cycles += 2;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 33 { 1 } else { 0 };
                p.pc = if b_taken { 0x800FE2DC } else { 0x800FE1FC };
                if b_taken { return; }
            }
            0x800FE1FC => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x10;
                p.pc = if b_taken { 0x800FE214 } else { 0x800FE204 };
            }
            0x800FE204 => {
                p.cycles += 2;
                let b_taken = p.r[5] == p.r[2];
                p.pc = if b_taken { 0x800FE2CC } else { 0x800FE20C };
                if b_taken { return; }
            }
            0x800FE20C => {
                p.cycles += 2;
                p.pc = 0x800FE3BC;
                return;
            }
            0x800FE214 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x30;
                let b_taken = p.r[5] == p.r[2];
                p.pc = if b_taken { 0x800FE2EC } else { 0x800FE220 };
                if b_taken { return; }
            }
            0x800FE220 => {
                p.cycles += 2;
                p.pc = 0x800FE3BC;
                return;
            }
            0x800FE228 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x60;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 97 { 1 } else { 0 };
                p.pc = if b_taken { 0x800FE2FC } else { 0x800FE234 };
                if b_taken { return; }
            }
            0x800FE234 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x50;
                p.pc = if b_taken { 0x800FE24C } else { 0x800FE23C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fe23c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FE23C => {
                p.cycles += 2;
                let b_taken = p.r[5] == p.r[2];
                p.pc = if b_taken { 0x800FE32C } else { 0x800FE244 };
                if b_taken { return; }
            }
            0x800FE244 => {
                p.cycles += 2;
                p.pc = 0x800FE3BC;
                return;
            }
            0x800FE24C => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x70;
                let b_taken = p.r[5] == p.r[2];
                p.pc = if b_taken { 0x800FE31C } else { 0x800FE258 };
                if b_taken { return; }
            }
            0x800FE258 => {
                p.cycles += 2;
                p.pc = 0x800FE3BC;
                return;
            }
            0x800FE260 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xC0;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 193 { 1 } else { 0 };
                p.pc = if b_taken { 0x800FE36C } else { 0x800FE26C };
                if b_taken { return; }
            }
            0x800FE26C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xA0;
                p.pc = if b_taken { 0x800FE294 } else { 0x800FE274 };
            }
            0x800FE274 => {
                p.cycles += 2;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 161 { 1 } else { 0 };
                p.pc = if b_taken { 0x800FE34C } else { 0x800FE27C };
                if b_taken { return; }
            }
            0x800FE27C => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0xB0;
                p.pc = if b_taken { 0x800FE3BC } else { 0x800FE284 };
                if b_taken { return; }
            }
            0x800FE284 => {
                p.cycles += 2;
                let b_taken = p.r[5] == p.r[2];
                p.pc = if b_taken { 0x800FE35C } else { 0x800FE28C };
                if b_taken { return; }
            }
            0x800FE28C => {
                p.cycles += 2;
                p.pc = 0x800FE3BC;
                return;
            }
            0x800FE294 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xE0;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 225 { 1 } else { 0 };
                p.pc = if b_taken { 0x800FE3AC } else { 0x800FE2A0 };
                if b_taken { return; }
            }
            0x800FE2A0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xD0;
                p.pc = if b_taken { 0x800FE2B8 } else { 0x800FE2A8 };
            }
            0x800FE2A8 => {
                p.cycles += 2;
                let b_taken = p.r[5] == p.r[2];
                p.pc = if b_taken { 0x800FE38C } else { 0x800FE2B0 };
                if b_taken { return; }
            }
            0x800FE2B0 => {
                p.cycles += 2;
                p.pc = 0x800FE3BC;
                return;
            }
            0x800FE2B8 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xF0;
                let b_taken = p.r[5] == p.r[2];
                p.pc = if b_taken { 0x800FE39C } else { 0x800FE2C4 };
                if b_taken { return; }
            }
            0x800FE2C4 => {
                p.cycles += 2;
                p.pc = 0x800FE3BC;
                return;
            }
            0x800FE2CC => {
                p.cycles += 2;
                p.r[31] = 0x800FE2D4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800FE62C;
                return;
            }
            0x800FE2D4 => {
                p.cycles += 2;
                p.pc = 0x800FE3C4;
                return;
            }
            0x800FE2DC => {
                p.cycles += 2;
                p.r[31] = 0x800FE2E4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800FE73C;
                return;
            }
            0x800FE2E4 => {
                p.cycles += 2;
                p.pc = 0x800FE3C4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fe2ec(p: &mut Psx) {
    match p.pc {
            0x800FE2EC => {
                p.cycles += 2;
                p.r[31] = 0x800FE2F4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800FE858;
                return;
            }
            0x800FE2F4 => {
                p.cycles += 2;
                p.pc = 0x800FE3C4;
                return;
            }
            0x800FE2FC => {
                p.cycles += 2;
                p.r[31] = 0x800FE304;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800FEB8C;
                return;
            }
            0x800FE304 => {
                p.cycles += 2;
                p.pc = 0x800FE3C4;
                return;
            }
            0x800FE30C => {
                p.cycles += 2;
                p.r[31] = 0x800FE314;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800FE960;
                return;
            }
            0x800FE314 => {
                p.cycles += 2;
                p.pc = 0x800FE3C4;
                return;
            }
            0x800FE31C => {
                p.cycles += 2;
                p.r[31] = 0x800FE324;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800FEC8C;
                return;
            }
            0x800FE324 => {
                p.cycles += 2;
                p.pc = 0x800FE3C4;
                return;
            }
            0x800FE32C => {
                p.cycles += 2;
                p.r[31] = 0x800FE334;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800FEA68;
                return;
            }
            0x800FE334 => {
                p.cycles += 2;
                p.pc = 0x800FE3C4;
                return;
            }
            0x800FE33C => {
                p.cycles += 2;
                p.r[31] = 0x800FE344;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800FED98;
                return;
            }
            0x800FE344 => {
                p.cycles += 2;
                p.pc = 0x800FE3C4;
                return;
            }
            0x800FE34C => {
                p.cycles += 2;
                p.r[31] = 0x800FE354;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800FEF98;
                return;
            }
            0x800FE354 => {
                p.cycles += 2;
                p.pc = 0x800FE3C4;
                return;
            }
            0x800FE35C => {
                p.cycles += 2;
                p.r[31] = 0x800FE364;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800FF090;
                return;
            }
            0x800FE364 => {
                p.cycles += 2;
                p.pc = 0x800FE3C4;
                return;
            }
            0x800FE36C => {
                p.cycles += 2;
                p.r[31] = 0x800FE374;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800FF19C;
                return;
            }
            0x800FE374 => {
                p.cycles += 2;
                p.r[31] = 0x800FE37C;
                p.r[4] = 0u32 | 0x2E3;
                p.pc = 0x8011526C;
                return;
            }
            0x800FE37C => {
                p.cycles += 2;
                p.r[31] = 0x800FE384;
                p.r[4] = 0u32.wrapping_add(0xFFFFFF8F);
                p.pc = 0x80115230;
                return;
            }
            0x800FE384 => {
                p.cycles += 2;
                p.pc = 0x800FE3C4;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_800fe38c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FE38C => {
                p.cycles += 2;
                p.r[31] = 0x800FE394;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800FF2B0;
                return;
            }
            0x800FE394 => {
                p.cycles += 2;
                p.pc = 0x800FE3C4;
            }
            0x800FE39C => {
                p.cycles += 2;
                p.r[31] = 0x800FE3A4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800FF4BC;
                return;
            }
            0x800FE3A4 => {
                p.cycles += 2;
                p.pc = 0x800FE3C4;
            }
            0x800FE3AC => {
                p.cycles += 2;
                p.r[31] = 0x800FE3B4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800FF3B8;
                return;
            }
            0x800FE3B4 => {
                p.cycles += 2;
                p.pc = 0x800FE3C4;
            }
            0x800FE3BC => {
                p.cycles += 2;
                p.r[31] = 0x800FE3C4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800FEE98;
                return;
            }
            0x800FE3C4 => {
                p.cycles += 6;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000004E)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000050)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800FE3E0 } else { 0x800FE3DC };
            }
            0x800FE3DC => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800FE3E0;
            }
            0x800FE3E0 => {
                p.cycles += 4;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800FE3F4 } else { 0x800FE3F0 };
            }
            0x800FE3F0 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800FE3F4;
            }
            0x800FE3F4 => {
                p.cycles += 7;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x0000004A), p.r[3] as u16);
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000052)) as u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800FE410;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x800FE478;
                return;
            }
            0x800FE410 => {
                p.cycles += 26;
                p.r[2] = 0u32 | 0x3C;
                p.w16(p.r[16].wrapping_add(0x00000014), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000003A)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000008E)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                p.r[3] = 0x51EB0000;
                p.r[3] = p.r[3] | 0x851F;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[3] = ((p.r[6] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x0000008C), p.r[3] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000007C)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000084), p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FE478 => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w16(p.r[4].wrapping_add(0x00000052), p.r[5] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000052)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800FE4A8 } else { 0x800FE4A4 };
            }
            0x800FE4A4 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000003);
                p.pc = 0x800FE4A8;
            }
            0x800FE4A8 => {
                p.cycles += 14;
                p.r[2] = ((p.r[2] as i32) >> 2) as u32;
                p.w16(p.r[4].wrapping_add(0x00000054), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000052)) as u32;
                p.r[3] = 0x55550000;
                p.r[3] = p.r[3] | 0x5556;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 15) as u32;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[2] = p.r[6].wrapping_sub(p.r[2]);
                p.w16(p.r[4].wrapping_add(0x0000005A), p.r[2] as u16);
                p.r[31] = 0x800FE4E0;
                p.pc = 0x800FF878;
                return;
            }
            0x800FE4E0 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FE4F0 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x80;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = if (p.r[4] as i32) < 129 { 1 } else { 0 };
                p.pc = if b_taken { 0x800FE608 } else { 0x800FE4FC };
                if b_taken { return; }
            }
            0x800FE4FC => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x40;
                p.pc = if b_taken { 0x800FE580 } else { 0x800FE504 };
                if b_taken { return; }
            }
            0x800FE504 => {
                p.cycles += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = if (p.r[4] as i32) < 65 { 1 } else { 0 };
                p.pc = if b_taken { 0x800FE5F8 } else { 0x800FE50C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fe50c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FE50C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x20;
                p.pc = if b_taken { 0x800FE548 } else { 0x800FE514 };
            }
            0x800FE514 => {
                p.cycles += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = if (p.r[4] as i32) < 33 { 1 } else { 0 };
                p.pc = if b_taken { 0x800FE5F0 } else { 0x800FE51C };
                if b_taken { return; }
            }
            0x800FE51C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x10;
                p.pc = if b_taken { 0x800FE534 } else { 0x800FE524 };
            }
            0x800FE524 => {
                p.cycles += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x5C;
                p.pc = if b_taken { 0x800FE624 } else { 0x800FE52C };
                if b_taken { return; }
            }
            0x800FE52C => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x77;
                p.pc = 0x800FE624;
                return;
            }
            0x800FE534 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x30;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x7F;
                p.pc = if b_taken { 0x800FE624 } else { 0x800FE540 };
                if b_taken { return; }
            }
            0x800FE540 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x77;
                p.pc = 0x800FE624;
                return;
            }
            0x800FE548 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x60;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = if (p.r[4] as i32) < 97 { 1 } else { 0 };
                p.pc = if b_taken { 0x800FE600 } else { 0x800FE554 };
                if b_taken { return; }
            }
            0x800FE554 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x50;
                p.pc = if b_taken { 0x800FE56C } else { 0x800FE55C };
            }
            0x800FE55C => {
                p.cycles += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x7D;
                p.pc = if b_taken { 0x800FE624 } else { 0x800FE564 };
                if b_taken { return; }
            }
            0x800FE564 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x77;
                p.pc = 0x800FE624;
                return;
            }
            0x800FE56C => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x70;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x6F;
                p.pc = if b_taken { 0x800FE624 } else { 0x800FE578 };
                if b_taken { return; }
            }
            0x800FE578 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x77;
                p.pc = 0x800FE624;
                return;
            }
            0x800FE580 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xC0;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = if (p.r[4] as i32) < 193 { 1 } else { 0 };
                p.pc = if b_taken { 0x800FE618 } else { 0x800FE58C };
                if b_taken { return; }
            }
            0x800FE58C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xA0;
                p.pc = if b_taken { 0x800FE5B8 } else { 0x800FE594 };
            }
            0x800FE594 => {
                p.cycles += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = if (p.r[4] as i32) < 161 { 1 } else { 0 };
                p.pc = if b_taken { 0x800FE610 } else { 0x800FE59C };
                if b_taken { return; }
            }
            0x800FE59C => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x77;
                p.pc = if b_taken { 0x800FE624 } else { 0x800FE5A4 };
                if b_taken { return; }
            }
            0x800FE5A4 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xB0;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x67;
                p.pc = if b_taken { 0x800FE624 } else { 0x800FE5B0 };
                if b_taken { return; }
            }
            0x800FE5B0 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x77;
                p.pc = 0x800FE624;
                return;
            }
            0x800FE5B8 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xE0;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = if (p.r[4] as i32) < 225 { 1 } else { 0 };
                p.pc = if b_taken { 0x800FE620 } else { 0x800FE5C4 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fe5c4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FE5C4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xD0;
                p.pc = if b_taken { 0x800FE5DC } else { 0x800FE5CC };
            }
            0x800FE5CC => {
                p.cycles += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x71;
                p.pc = if b_taken { 0x800FE624 } else { 0x800FE5D4 };
            }
            0x800FE5D4 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x77;
                p.pc = 0x800FE624;
            }
            0x800FE5DC => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xF0;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x7F;
                p.pc = if b_taken { 0x800FE624 } else { 0x800FE5E8 };
            }
            0x800FE5E8 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x77;
                p.pc = 0x800FE624;
            }
            0x800FE5F0 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x60;
                p.pc = 0x800FE624;
            }
            0x800FE5F8 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x65;
                p.pc = 0x800FE624;
            }
            0x800FE600 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x79;
                p.pc = 0x800FE624;
            }
            0x800FE608 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x83;
                p.pc = 0x800FE624;
            }
            0x800FE610 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x8D;
                p.pc = 0x800FE624;
            }
            0x800FE618 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x5C;
                p.pc = 0x800FE624;
            }
            0x800FE620 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x7F;
                p.pc = 0x800FE624;
            }
            0x800FE624 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FE62C => {
                p.cycles += 48;
                p.r[2] = 0u32 | 0x5;
                p.r[3] = 0u32 | 0x2;
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = 0u32 | 0x5C;
                p.w16(p.r[4].wrapping_add(0x0000005C), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000052), p.r[2] as u16);
                p.r[2] = 0u32 | 0x46;
                p.r[5] = 0u32 | 0x4B;
                p.w16(p.r[4].wrapping_add(0x00000056), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3;
                p.r[6] = 0u32 | 0x20;
                p.w16(p.r[4].wrapping_add(0x0000005E), p.r[3] as u16);
                p.r[3] = 0u32 | 0x2C;
                p.w16(p.r[4].wrapping_add(0x0000006A), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x0000006C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x42;
                p.r[7] = 0u32 | 0x50;
                p.w16(p.r[4].wrapping_add(0x00000042), p.r[6] as u16);
                p.w16(p.r[4].wrapping_add(0x00000044), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000046), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = 0u32 | 0x38;
                p.w16(p.r[4].wrapping_add(0x0000004C), p.r[7] as u16);
                p.w16(p.r[4].wrapping_add(0x0000004E), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFDF);
                p.w16(p.r[4].wrapping_add(0x00000050), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFDC);
                p.w16(p.r[4].wrapping_add(0x000000D8), p.r[2] as u16);
                p.r[2] = 0u32 | 0x9;
                p.w16(p.r[4].wrapping_add(0x000000DA), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x000000DC), p.r[2] as u16);
                p.r[2] = 0u32 | 0x78;
                p.w16(p.r[4].wrapping_add(0x000000E0), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E2), p.r[6] as u16);
                p.w16(p.r[4].wrapping_add(0x000000E4), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000003A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1E;
                p.w16(p.r[4].wrapping_add(0x0000007A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000048)) as u32;
                p.r[3] = 0x55550000;
                p.r[3] = p.r[3] | 0x5556;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 15) as u32;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = 0u32 | 0x258;
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_sub(p.r[2]);
                p.pc = 0x800FE6EC;
            }
            0x800FE6EC => {
                p.cycles += 20;
                p.w16(p.r[4].wrapping_add(0x0000003E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x5A;
                p.w16(p.r[4].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = 0u32 | 0x10;
                p.w16(p.r[4].wrapping_add(0x0000002A), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000034), p.r[2] as u16);
                p.r[2] = 0u32 | 0x19;
                p.w8(p.r[4].wrapping_add(0x0000000E), 0u32 as u8);
                p.w16(p.r[4].wrapping_add(0x0000007C), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x0000007E), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x00000080), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000082), p.r[2] as u16);
                p.r[2] = 0u32 | 0x64;
                p.w16(p.r[4].wrapping_add(0x0000008E), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000086), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000088), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000008A), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000090), p.r[7] as u16);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FE73C => {
                p.cycles += 48;
                p.r[2] = 0u32 | 0x8;
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w16(p.r[4].wrapping_add(0x0000005C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x60;
                p.w16(p.r[4].wrapping_add(0x00000052), p.r[2] as u16);
                p.r[2] = 0u32 | 0x19;
                p.r[3] = 0u32 | 0x2;
                p.w16(p.r[4].wrapping_add(0x00000056), p.r[2] as u16);
                p.r[2] = 0u32 | 0x28;
                p.w16(p.r[4].wrapping_add(0x0000005E), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000006A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x4;
                p.w16(p.r[4].wrapping_add(0x0000006C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x42;
                p.w16(p.r[4].wrapping_add(0x0000006E), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000042), p.r[2] as u16);
                p.r[2] = 0u32 | 0x21;
                p.w16(p.r[4].wrapping_add(0x00000044), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000046), p.r[2] as u16);
                p.r[2] = 0u32 | 0x56;
                p.r[3] = 0u32 | 0x64;
                p.w16(p.r[4].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = 0u32 | 0x40;
                p.w16(p.r[4].wrapping_add(0x0000004C), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000004E), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFB4);
                p.w16(p.r[4].wrapping_add(0x00000050), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFE8);
                p.w16(p.r[4].wrapping_add(0x000000D8), p.r[2] as u16);
                p.r[2] = 0u32 | 0x37;
                p.w16(p.r[4].wrapping_add(0x000000DA), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFF4);
                p.w16(p.r[4].wrapping_add(0x000000DC), p.r[2] as u16);
                p.r[2] = 0u32 | 0xC;
                p.w16(p.r[4].wrapping_add(0x000000E0), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E2), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2C;
                p.w16(p.r[4].wrapping_add(0x000000E4), p.r[2] as u16);
                p.r[2] = 0u32 | 0x6E;
                p.w16(p.r[4].wrapping_add(0x0000003A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x23;
                p.w16(p.r[4].wrapping_add(0x0000007A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000048)) as u32;
                                p.w16(p.r[4].wrapping_add(0x0000003E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x5A;
                p.w16(p.r[4].wrapping_add(0x00000024), p.r[2] as u16);
                p.pc = 0x800FE7FC;
            }
            0x800FE7FC => {
                p.cycles += 23;
                p.r[2] = 0u32 | 0x208;
                p.w16(p.r[4].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[4].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0u32 | 0x18;
                p.w16(p.r[4].wrapping_add(0x00000034), p.r[2] as u16);
                p.w8(p.r[4].wrapping_add(0x0000000E), 0u32 as u8);
                p.w16(p.r[4].wrapping_add(0x0000007C), p.r[3] as u16);
                p.r[3] = 0u32 | 0xA;
                p.r[2] = 0u32 | 0x50;
                p.w16(p.r[4].wrapping_add(0x0000007E), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000080), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000082), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000008E), p.r[2] as u16);
                p.r[2] = 0u32 | 0xE10;
                p.w16(p.r[4].wrapping_add(0x00000086), p.r[2] as u16);
                p.r[2] = 0u32 | 0x12C;
                p.w16(p.r[4].wrapping_add(0x00000088), p.r[2] as u16);
                p.r[2] = 0u32 | 0x258;
                p.w16(p.r[4].wrapping_add(0x0000008A), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000090), p.r[3] as u16);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fe858(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FE858 => {
                p.cycles += 48;
                p.r[2] = 0u32 | 0x6;
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = 0u32 | 0x3;
                p.w16(p.r[4].wrapping_add(0x0000005C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x7F;
                p.w16(p.r[4].wrapping_add(0x00000052), p.r[2] as u16);
                p.r[2] = 0u32 | 0x67;
                p.w16(p.r[4].wrapping_add(0x00000056), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2;
                p.r[5] = 0u32 | 0x14;
                p.r[3] = 0u32 | 0x6;
                p.w16(p.r[4].wrapping_add(0x0000005E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x10;
                p.w16(p.r[4].wrapping_add(0x0000006A), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x0000006C), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000042), p.r[2] as u16);
                p.r[2] = 0u32 | 0x11;
                p.w16(p.r[4].wrapping_add(0x00000044), p.r[2] as u16);
                p.r[2] = 0u32 | 0x20;
                p.w16(p.r[4].wrapping_add(0x00000046), p.r[2] as u16);
                p.r[2] = 0u32 | 0x34;
                p.w16(p.r[4].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = 0u32 | 0x4B;
                p.w16(p.r[4].wrapping_add(0x0000004C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3A;
                p.w16(p.r[4].wrapping_add(0x0000004E), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFC2);
                p.w16(p.r[4].wrapping_add(0x00000050), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFE4);
                p.w16(p.r[4].wrapping_add(0x000000D8), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2A;
                p.w16(p.r[4].wrapping_add(0x000000DA), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFF7);
                p.w16(p.r[4].wrapping_add(0x000000DC), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x000000E0), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E2), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1E;
                p.r[3] = 0u32 | 0x64;
                p.w16(p.r[4].wrapping_add(0x000000E4), p.r[2] as u16);
                p.r[2] = 0u32 | 0x19;
                p.w16(p.r[4].wrapping_add(0x0000003A), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000007A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000048)) as u32;
                                p.w16(p.r[4].wrapping_add(0x0000003E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x28;
                p.w16(p.r[4].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = 0u32 | 0x258;
                p.pc = 0x800FE918;
            }
            0x800FE918 => {
                p.cycles += 18;
                p.w16(p.r[4].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2;
                p.w8(p.r[4].wrapping_add(0x0000000E), p.r[2] as u8);
                p.r[2] = 0u32 | 0x50;
                p.w16(p.r[4].wrapping_add(0x0000007C), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x0000007E), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000080), p.r[2] as u16);
                p.r[2] = 0u32 | 0x384;
                p.w16(p.r[4].wrapping_add(0x00000082), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000008E), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x00000086), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000088), p.r[2] as u16);
                p.r[2] = 0u32 | 0x12C;
                p.w16(p.r[4].wrapping_add(0x0000008A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x46;
                p.w16(p.r[4].wrapping_add(0x00000090), p.r[2] as u16);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FE960 => {
                p.cycles += 48;
                p.r[2] = 0u32 | 0x6;
                p.r[3] = 0u32 | 0x2;
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = 0u32 | 0x65;
                p.w16(p.r[4].wrapping_add(0x0000005C), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000052), p.r[2] as u16);
                p.r[2] = 0u32 | 0x6E;
                p.w16(p.r[4].wrapping_add(0x00000056), p.r[2] as u16);
                p.r[2] = 0u32 | 0xF;
                p.w16(p.r[4].wrapping_add(0x0000005E), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000006A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3;
                p.w16(p.r[4].wrapping_add(0x0000006C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1A;
                p.w16(p.r[4].wrapping_add(0x0000006E), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000042), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1F;
                p.w16(p.r[4].wrapping_add(0x00000044), p.r[2] as u16);
                p.r[2] = 0u32 | 0x20;
                p.w16(p.r[4].wrapping_add(0x00000046), p.r[2] as u16);
                p.r[2] = 0u32 | 0x38;
                p.w16(p.r[4].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = 0u32 | 0x5A;
                p.w16(p.r[4].wrapping_add(0x0000004C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x40;
                p.w16(p.r[4].wrapping_add(0x0000004E), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFC3);
                p.w16(p.r[4].wrapping_add(0x00000050), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFE7);
                p.w16(p.r[4].wrapping_add(0x000000D8), p.r[2] as u16);
                p.r[2] = 0u32 | 0x44;
                p.w16(p.r[4].wrapping_add(0x000000DA), p.r[2] as u16);
                p.r[2] = 0u32 | 0xB;
                p.w16(p.r[4].wrapping_add(0x000000DC), p.r[2] as u16);
                p.r[2] = 0u32 | 0xA;
                p.w16(p.r[4].wrapping_add(0x000000E0), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E2), p.r[2] as u16);
                p.r[2] = 0u32 | 0x21;
                p.w16(p.r[4].wrapping_add(0x000000E4), p.r[2] as u16);
                p.r[2] = 0u32 | 0x82;
                p.r[5] = 0u32 | 0x1E;
                p.w16(p.r[4].wrapping_add(0x0000003A), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000007A), p.r[5] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000048)) as u32;
                p.r[3] = 0u32 | 0x3C;
                p.w16(p.r[4].wrapping_add(0x0000003E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1B8;
                p.w16(p.r[4].wrapping_add(0x00000024), p.r[3] as u16);
                p.pc = 0x800FEA20;
            }
            0x800FEA20 => {
                p.cycles += 18;
                p.w16(p.r[4].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x10;
                p.w16(p.r[4].wrapping_add(0x00000034), p.r[2] as u16);
                p.r[2] = 0u32 | 0x28;
                p.w8(p.r[4].wrapping_add(0x0000000E), 0u32 as u8);
                p.w16(p.r[4].wrapping_add(0x0000007C), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000007E), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000080), p.r[2] as u16);
                p.r[2] = 0u32 | 0x64;
                p.w16(p.r[4].wrapping_add(0x00000082), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000008E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x12C;
                p.w16(p.r[4].wrapping_add(0x00000086), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000088), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000008A), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000090), p.r[5] as u16);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

