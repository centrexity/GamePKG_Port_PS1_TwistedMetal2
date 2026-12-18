// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800D4040 {
        if v_pc >= 0x800D3684 && v_pc <= 0x800D376C { f_800d3684(p); return; }
        if v_pc >= 0x800D3778 && v_pc <= 0x800D3850 { f_800d3778(p); return; }
        if v_pc >= 0x800D3860 && v_pc <= 0x800D3944 { f_800d3860(p); return; }
        if v_pc >= 0x800D3958 && v_pc <= 0x800D3A80 { f_800d3958(p); return; }
        if v_pc >= 0x800D3AA0 && v_pc <= 0x800D3BD8 { f_800d3aa0(p); return; }
        if v_pc >= 0x800D3BE8 && v_pc <= 0x800D3CDC { f_800d3be8(p); return; }
        if v_pc >= 0x800D3CE8 && v_pc <= 0x800D3DA4 { f_800d3ce8(p); return; }
        if v_pc >= 0x800D3DAC && v_pc <= 0x800D4024 { f_800d3dac(p); return; }
    } else {
        if v_pc >= 0x800D4040 && v_pc <= 0x800D413C { f_800d4040(p); return; }
        if v_pc >= 0x800D4164 && v_pc <= 0x800D4278 { f_800d4164(p); return; }
        if v_pc >= 0x800D4280 && v_pc <= 0x800D43F8 { f_800d4280(p); return; }
        if v_pc >= 0x800D4408 && v_pc <= 0x800D45E4 { f_800d4408(p); return; }
        if v_pc >= 0x800D45F0 && v_pc <= 0x800D46E4 { f_800d45f0(p); return; }
        if v_pc >= 0x800D46F0 && v_pc <= 0x800D47D0 { f_800d46f0(p); return; }
        if v_pc >= 0x800D47E0 && v_pc <= 0x800D48CC { f_800d47e0(p); return; }
        if v_pc >= 0x800D48DC && v_pc <= 0x800D49C8 { f_800d48dc(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800d3684(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D3684 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x0000003C)) as u32;
                p.pc = 0x800D373C;
            }
            0x800D3690 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x0000003D)) as u32;
                p.pc = 0x800D373C;
            }
            0x800D369C => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x0000003E)) as u32;
                p.pc = 0x800D373C;
            }
            0x800D36A8 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x0000003F)) as u32;
                p.pc = 0x800D373C;
            }
            0x800D36B4 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000040)) as u32;
                p.pc = 0x800D373C;
            }
            0x800D36C0 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000041)) as u32;
                p.pc = 0x800D373C;
            }
            0x800D36CC => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000042)) as u32;
                p.pc = 0x800D373C;
            }
            0x800D36D8 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000043)) as u32;
                p.pc = 0x800D373C;
            }
            0x800D36E4 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000044)) as u32;
                p.pc = 0x800D373C;
            }
            0x800D36F0 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000045)) as u32;
                p.pc = 0x800D373C;
            }
            0x800D36FC => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000046)) as u32;
                p.pc = 0x800D373C;
            }
            0x800D3708 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000047)) as u32;
                p.pc = 0x800D373C;
            }
            0x800D3714 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000048)) as u32;
                p.pc = 0x800D373C;
            }
            0x800D3720 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000049)) as u32;
                p.pc = 0x800D373C;
            }
            0x800D372C => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x0000004A)) as u32;
                p.pc = 0x800D373C;
            }
            0x800D3738 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x800D373C;
            }
            0x800D373C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D3744 => {
                p.cycles += 4;
                p.r[4] = p.r[4].wrapping_add(0xFFFFFFEE);
                p.r[2] = if p.r[4] < 0x00000030 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 2;
                p.pc = if b_taken { 0x800D383C } else { 0x800D3754 };
                if b_taken { return; }
            }
            0x800D3754 => {
                p.cycles += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFEA20));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x800D376C => {
                p.cycles += 3;
                p.w8(p.r[28].wrapping_add(0x00000039), p.r[5] as u8);
                p.pc = 0x800D383C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d3778(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D3778 => {
                p.cycles += 3;
                p.w8(p.r[28].wrapping_add(0x0000003A), p.r[5] as u8);
                p.pc = 0x800D383C;
            }
            0x800D3784 => {
                p.cycles += 3;
                p.w8(p.r[28].wrapping_add(0x0000003B), p.r[5] as u8);
                p.pc = 0x800D383C;
            }
            0x800D3790 => {
                p.cycles += 3;
                p.w8(p.r[28].wrapping_add(0x0000003C), p.r[5] as u8);
                p.pc = 0x800D383C;
            }
            0x800D379C => {
                p.cycles += 3;
                p.w8(p.r[28].wrapping_add(0x0000003D), p.r[5] as u8);
                p.pc = 0x800D383C;
            }
            0x800D37A8 => {
                p.cycles += 3;
                p.w8(p.r[28].wrapping_add(0x0000003E), p.r[5] as u8);
                p.pc = 0x800D383C;
            }
            0x800D37B4 => {
                p.cycles += 3;
                p.w8(p.r[28].wrapping_add(0x0000003F), p.r[5] as u8);
                p.pc = 0x800D383C;
            }
            0x800D37C0 => {
                p.cycles += 3;
                p.w8(p.r[28].wrapping_add(0x00000040), p.r[5] as u8);
                p.pc = 0x800D383C;
            }
            0x800D37CC => {
                p.cycles += 3;
                p.w8(p.r[28].wrapping_add(0x00000041), p.r[5] as u8);
                p.pc = 0x800D383C;
            }
            0x800D37D8 => {
                p.cycles += 3;
                p.w8(p.r[28].wrapping_add(0x00000042), p.r[5] as u8);
                p.pc = 0x800D383C;
            }
            0x800D37E4 => {
                p.cycles += 3;
                p.w8(p.r[28].wrapping_add(0x00000043), p.r[5] as u8);
                p.pc = 0x800D383C;
            }
            0x800D37F0 => {
                p.cycles += 3;
                p.w8(p.r[28].wrapping_add(0x00000044), p.r[5] as u8);
                p.pc = 0x800D383C;
            }
            0x800D37FC => {
                p.cycles += 3;
                p.w8(p.r[28].wrapping_add(0x00000045), p.r[5] as u8);
                p.pc = 0x800D383C;
            }
            0x800D3808 => {
                p.cycles += 3;
                p.w8(p.r[28].wrapping_add(0x00000046), p.r[5] as u8);
                p.pc = 0x800D383C;
            }
            0x800D3814 => {
                p.cycles += 3;
                p.w8(p.r[28].wrapping_add(0x00000047), p.r[5] as u8);
                p.pc = 0x800D383C;
            }
            0x800D3820 => {
                p.cycles += 3;
                p.w8(p.r[28].wrapping_add(0x00000048), p.r[5] as u8);
                p.pc = 0x800D383C;
            }
            0x800D382C => {
                p.cycles += 3;
                p.w8(p.r[28].wrapping_add(0x00000049), p.r[5] as u8);
                p.pc = 0x800D383C;
            }
            0x800D3838 => {
                p.cycles += 1;
                p.w8(p.r[28].wrapping_add(0x0000004A), p.r[5] as u8);
                p.pc = 0x800D383C;
            }
            0x800D383C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D3844 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000031)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D3850 => {
                p.cycles += 4;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[28].wrapping_add(0x00000031), p.r[2] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d3860(p: &mut Psx) {
    match p.pc {
            0x800D3860 => {
                p.cycles += 3;
                p.w8(p.r[28].wrapping_add(0x00000031), 0u32 as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D386C => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000032)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D3878 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000033)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D3884 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000034)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D3890 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000035)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D389C => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000036)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D38A8 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000037)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D38B4 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000038)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D38C0 => {
                p.cycles += 3;
                p.w8(p.r[28].wrapping_add(0x00000032), p.r[4] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D38CC => {
                p.cycles += 3;
                p.w8(p.r[28].wrapping_add(0x00000033), p.r[4] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D38D8 => {
                p.cycles += 3;
                p.w8(p.r[28].wrapping_add(0x00000034), p.r[4] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D38E4 => {
                p.cycles += 3;
                p.w8(p.r[28].wrapping_add(0x00000035), p.r[4] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D38F0 => {
                p.cycles += 3;
                p.w8(p.r[28].wrapping_add(0x00000036), p.r[4] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D38FC => {
                p.cycles += 3;
                p.w8(p.r[28].wrapping_add(0x00000037), p.r[4] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D3908 => {
                p.cycles += 3;
                p.w8(p.r[28].wrapping_add(0x00000038), p.r[4] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D3914 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000050), p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D3920 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000050));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D392C => {
                p.cycles += 3;
                p.w8(p.r[28].wrapping_add(0x00000030), p.r[4] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D3938 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000030)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D3944 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000004C));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[3] = 0u32 | 0xA;
                let b_taken = p.r[2] == p.r[3];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.pc = if b_taken { 0x800D3964 } else { 0x800D3958 };
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_800d3958(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D3958 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x0000004C), p.r[3]);
                p.pc = 0x800D396C;
            }
            0x800D3964 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0xB;
                p.w32(p.r[28].wrapping_add(0x0000004C), p.r[2]);
                p.pc = 0x800D396C;
            }
            0x800D396C => {
                p.cycles += 12;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000BCC));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x0000004C));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x800D399C;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x800D399C => {
                p.cycles += 2;
                p.r[31] = 0x800D39A4;
                p.pc = 0x800D362C;
                return;
            }
            0x800D39A4 => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000E24));
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[6] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D39C0 } else { 0x800D39BC };
            }
            0x800D39BC => {
                p.cycles += 1;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.pc = 0x800D39C0;
            }
            0x800D39C0 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000E28));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E0C), p.r[3]);
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[6] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D39E4 } else { 0x800D39E0 };
            }
            0x800D39E0 => {
                p.cycles += 1;
                p.r[5] = p.r[6].wrapping_add(0u32);
                p.pc = 0x800D39E4;
            }
            0x800D39E4 => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E0C), p.r[5]);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[31] = 0x800D3A00;
                p.r[6] = p.r[5].wrapping_add(0u32);
                p.pc = 0x80145F8C;
                return;
            }
            0x800D3A00 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D3A10 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x800D3A20;
                p.pc = 0x8015EE20;
                return;
            }
            0x800D3A20 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800D3A34 } else { 0x800D3A28 };
            }
            0x800D3A28 => {
                p.cycles += 2;
                p.r[31] = 0x800D3A30;
                p.pc = 0x8015EE14;
                return;
            }
            0x800D3A30 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x800D3A34;
            }
            0x800D3A34 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D3A44 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[17] = 0u32 | 0x320;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.pc = 0x800D3A5C;
            }
            0x800D3A5C => {
                p.cycles += 2;
                let b_taken = (p.r[16] as i32) <= 0;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x800D3AEC } else { 0x800D3A64 };
                if b_taken { return; }
            }
            0x800D3A64 => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000E24));
                                p.r[2] = if (p.r[4] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D3A80 } else { 0x800D3A7C };
            }
            0x800D3A7C => {
                p.cycles += 1;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.pc = 0x800D3A80;
            }
            0x800D3A80 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000E28));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E0C), p.r[3]);
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[16] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D3AA4 } else { 0x800D3AA0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d3aa0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D3AA0 => {
                p.cycles += 1;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800D3AA4;
            }
            0x800D3AA4 => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E0C), p.r[5]);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[31] = 0x800D3AC0;
                p.r[6] = p.r[5].wrapping_add(0u32);
                p.pc = 0x80145F8C;
                return;
            }
            0x800D3AC0 => {
                p.cycles += 2;
                let b_taken = (p.r[17] as i32) <= 0;
                p.pc = if b_taken { 0x800D3AE4 } else { 0x800D3AC8 };
            }
            0x800D3AC8 => {
                p.cycles += 4;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFE948);
                p.r[31] = 0x800D3AD8;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x801388B8;
                return;
            }
            0x800D3AD8 => {
                p.cycles += 3;
                p.r[17] = p.r[17].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[17] as i32) > 0;
                p.pc = if b_taken { 0x800D3AC8 } else { 0x800D3AE4 };
                if p.cycles >= p.next_event { return; }
            }
            0x800D3AE4 => {
                p.cycles += 2;
                p.r[17] = 0u32 | 0x320;
                p.pc = 0x800D3A5C;
                return;
            }
            0x800D3AEC => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D3B04 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000054), p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D3B10 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000058), p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D3B1C => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000054));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D3B28 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000058));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D3B34 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x800D3B50;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = 0x80138888;
                return;
            }
            0x800D3B50 => {
                p.cycles += 3;
                p.r[3] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800D3B60 } else { 0x800D3B5C };
            }
            0x800D3B5C => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x00001FFF);
                p.pc = 0x800D3B60;
            }
            0x800D3B60 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000028));
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3] << 1;
                p.r[3] = p.r[3].wrapping_add(0x0000000C);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D3BA0 } else { 0x800D3B80 };
            }
            0x800D3B80 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000002C));
                                let b_taken = p.r[3] == p.r[2];
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D3BA0 } else { 0x800D3B90 };
            }
            0x800D3B90 => {
                p.cycles += 4;
                p.r[17] = 0u32 | 0x1;
                p.w32(p.r[28].wrapping_add(0x00000028), p.r[16]);
                p.w32(p.r[28].wrapping_add(0x0000002C), p.r[3]);
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D3BA0;
            }
            0x800D3BA0 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D3BB8 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000034)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D3BE8 } else { 0x800D3BD8 };
                if b_taken { return; }
            }
            0x800D3BD8 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[2] = 0u32 | 0xF0;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x800D3C18 } else { 0x800D3BE8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d3be8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D3BE8 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000082E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D3C10 } else { 0x800D3C04 };
            }
            0x800D3C04 => {
                p.cycles += 2;
                p.r[31] = 0x800D3C0C;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800D3C2C;
                return;
            }
            0x800D3C0C => {
                p.cycles += 1;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800D3C10;
            }
            0x800D3C10 => {
                p.cycles += 2;
                p.r[31] = 0x800D3C18;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8010388C;
                return;
            }
            0x800D3C18 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D3C2C => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000D4));
                                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800D3C54 } else { 0x800D3C44 };
            }
            0x800D3C44 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x800D3C64 } else { 0x800D3C4C };
            }
            0x800D3C4C => {
                p.cycles += 2;
                p.pc = 0x800D3C6C;
            }
            0x800D3C54 => {
                p.cycles += 2;
                p.r[31] = 0x800D3C5C;
                p.pc = 0x800D4124;
                return;
            }
            0x800D3C5C => {
                p.cycles += 2;
                p.pc = 0x800D3C6C;
            }
            0x800D3C64 => {
                p.cycles += 2;
                p.r[31] = 0x800D3C6C;
                p.pc = 0x800D420C;
                return;
            }
            0x800D3C6C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D3C7C => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[31] = 0x800D3C98;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.pc = 0x80129AF8;
                return;
            }
            0x800D3C98 => {
                p.cycles += 2;
                p.r[31] = 0x800D3CA0;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8011D5F4;
                return;
            }
            0x800D3CA0 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x80;
                let b_taken = p.r[3] == p.r[2];
                p.r[18] = p.r[16].wrapping_add(0x00000808);
                p.pc = if b_taken { 0x800D3F0C } else { 0x800D3CB4 };
                if b_taken { return; }
            }
            0x800D3CB4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 129 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x40;
                p.pc = if b_taken { 0x800D3D48 } else { 0x800D3CC0 };
                if b_taken { return; }
            }
            0x800D3CC0 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x800D3E4C } else { 0x800D3CC8 };
                if b_taken { return; }
            }
            0x800D3CC8 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 65 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x20;
                p.pc = if b_taken { 0x800D3D0C } else { 0x800D3CD4 };
                if b_taken { return; }
            }
            0x800D3CD4 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x800D3DEC } else { 0x800D3CDC };
                if b_taken { return; }
            }
            0x800D3CDC => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 33 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x10;
                p.pc = if b_taken { 0x800D3CF8 } else { 0x800D3CE8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d3ce8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D3CE8 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x800D3DD0 } else { 0x800D3CF0 };
                if b_taken { return; }
            }
            0x800D3CF0 => {
                p.cycles += 2;
                p.pc = 0x800D4060;
                return;
            }
            0x800D3CF8 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x30;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x800D3E1C } else { 0x800D3D04 };
                if b_taken { return; }
            }
            0x800D3D04 => {
                p.cycles += 2;
                p.pc = 0x800D4060;
                return;
            }
            0x800D3D0C => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x60;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x800D3EAC } else { 0x800D3D18 };
                if b_taken { return; }
            }
            0x800D3D18 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 97 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x50;
                p.pc = if b_taken { 0x800D3D34 } else { 0x800D3D24 };
            }
            0x800D3D24 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x800D3E7C } else { 0x800D3D2C };
                if b_taken { return; }
            }
            0x800D3D2C => {
                p.cycles += 2;
                p.pc = 0x800D4060;
                return;
            }
            0x800D3D34 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x70;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x800D3EDC } else { 0x800D3D40 };
                if b_taken { return; }
            }
            0x800D3D40 => {
                p.cycles += 2;
                p.pc = 0x800D4060;
                return;
            }
            0x800D3D48 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xC0;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x800D3FB8 } else { 0x800D3D54 };
                if b_taken { return; }
            }
            0x800D3D54 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 193 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xA0;
                p.pc = if b_taken { 0x800D3D98 } else { 0x800D3D60 };
            }
            0x800D3D60 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x800D3F58 } else { 0x800D3D68 };
                if b_taken { return; }
            }
            0x800D3D68 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 161 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x90;
                p.pc = if b_taken { 0x800D3D84 } else { 0x800D3D74 };
            }
            0x800D3D74 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x800D3F3C } else { 0x800D3D7C };
                if b_taken { return; }
            }
            0x800D3D7C => {
                p.cycles += 2;
                p.pc = 0x800D4060;
                return;
            }
            0x800D3D84 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xB0;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x800D3F88 } else { 0x800D3D90 };
                if b_taken { return; }
            }
            0x800D3D90 => {
                p.cycles += 2;
                p.pc = 0x800D4060;
                return;
            }
            0x800D3D98 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xE0;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 225 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D4024 } else { 0x800D3DA4 };
                if b_taken { return; }
            }
            0x800D3DA4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xD0;
                p.pc = if b_taken { 0x800D3DBC } else { 0x800D3DAC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d3dac(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D3DAC => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x800D3FE8 } else { 0x800D3DB4 };
            }
            0x800D3DB4 => {
                p.cycles += 2;
                p.pc = 0x800D4060;
                return;
            }
            0x800D3DBC => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xF0;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x800D4040 } else { 0x800D3DC8 };
                if b_taken { return; }
            }
            0x800D3DC8 => {
                p.cycles += 2;
                p.pc = 0x800D4060;
                return;
            }
            0x800D3DD0 => {
                p.cycles += 7;
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x00002608);
                p.w32(p.r[16].wrapping_add(0x00000840), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x00002614);
                p.pc = 0x800D4054;
                return;
            }
            0x800D3DEC => {
                p.cycles += 12;
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x00002620);
                p.w32(p.r[16].wrapping_add(0x00000840), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x0000262C);
                p.r[3] = p.r[17] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.w32(p.r[16].wrapping_add(0x00000844), p.r[2]);
                p.r[2] = p.r[4] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(0x00000011);
                p.pc = 0x800D4014;
            }
            0x800D3E1C => {
                p.cycles += 12;
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x00002638);
                p.w32(p.r[16].wrapping_add(0x00000840), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x00002644);
                p.r[3] = p.r[17] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.w32(p.r[16].wrapping_add(0x00000844), p.r[2]);
                p.r[2] = p.r[4] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(0x00000011);
                p.pc = 0x800D4014;
            }
            0x800D3E4C => {
                p.cycles += 12;
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x00002650);
                p.w32(p.r[16].wrapping_add(0x00000840), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x0000265C);
                p.r[3] = p.r[17] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.w32(p.r[16].wrapping_add(0x00000844), p.r[2]);
                p.r[2] = p.r[4] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(0x00000016);
                p.pc = 0x800D4014;
            }
            0x800D3E7C => {
                p.cycles += 12;
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x00002668);
                p.w32(p.r[16].wrapping_add(0x00000840), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x00002674);
                p.r[3] = p.r[17] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.w32(p.r[16].wrapping_add(0x00000844), p.r[2]);
                p.r[2] = p.r[4] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(0x00000011);
                p.pc = 0x800D4014;
            }
            0x800D3EAC => {
                p.cycles += 12;
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x00002680);
                p.w32(p.r[16].wrapping_add(0x00000840), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x0000268C);
                p.r[3] = p.r[17] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.w32(p.r[16].wrapping_add(0x00000844), p.r[2]);
                p.r[2] = p.r[4] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(0x00000011);
                p.pc = 0x800D4014;
            }
            0x800D3EDC => {
                p.cycles += 12;
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x00002698);
                p.w32(p.r[16].wrapping_add(0x00000840), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x000026A4);
                p.r[3] = p.r[17] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.w32(p.r[16].wrapping_add(0x00000844), p.r[2]);
                p.r[2] = p.r[4] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(0x00000011);
                p.pc = 0x800D4014;
            }
            0x800D3F0C => {
                p.cycles += 12;
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x000026B0);
                p.w32(p.r[16].wrapping_add(0x00000840), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x000026BC);
                p.r[3] = p.r[17] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.w32(p.r[16].wrapping_add(0x00000844), p.r[2]);
                p.r[2] = p.r[4] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(0x00000011);
                p.pc = 0x800D4014;
            }
            0x800D3F3C => {
                p.cycles += 7;
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x000026C8);
                p.w32(p.r[16].wrapping_add(0x00000840), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x000026D4);
                p.r[3] = p.r[17] << 1;
                p.pc = 0x800D4000;
            }
            0x800D3F58 => {
                p.cycles += 12;
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x000026E0);
                p.w32(p.r[16].wrapping_add(0x00000840), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x000026EC);
                p.r[3] = p.r[17] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.w32(p.r[16].wrapping_add(0x00000844), p.r[2]);
                p.r[2] = p.r[4] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(0x00000011);
                p.pc = 0x800D4014;
            }
            0x800D3F88 => {
                p.cycles += 12;
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x000026F8);
                p.w32(p.r[16].wrapping_add(0x00000840), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x00002704);
                p.r[3] = p.r[17] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.w32(p.r[16].wrapping_add(0x00000844), p.r[2]);
                p.r[2] = p.r[4] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(0x00000011);
                p.pc = 0x800D4014;
            }
            0x800D3FB8 => {
                p.cycles += 12;
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x00002710);
                p.w32(p.r[16].wrapping_add(0x00000840), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x0000271C);
                p.r[3] = p.r[17] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.w32(p.r[16].wrapping_add(0x00000844), p.r[2]);
                p.r[2] = p.r[4] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(0x00000014);
                p.pc = 0x800D4014;
            }
            0x800D3FE8 => {
                p.cycles += 6;
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x00002728);
                p.w32(p.r[16].wrapping_add(0x00000840), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x00002734);
                p.r[3] = p.r[17] << 1;
                p.pc = 0x800D4000;
            }
            0x800D4000 => {
                p.cycles += 5;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.w32(p.r[16].wrapping_add(0x00000844), p.r[2]);
                p.r[2] = p.r[4] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(0x0000001E);
                p.pc = 0x800D4014;
            }
            0x800D4014 => {
                p.cycles += 4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[16].wrapping_add(0x00000812), p.r[3] as u8);
                p.pc = 0x800D4060;
                return;
            }
            0x800D4024 => {
                p.cycles += 7;
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x00002740);
                p.w32(p.r[16].wrapping_add(0x00000840), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x0000274C);
                p.pc = 0x800D4054;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d4040(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D4040 => {
                p.cycles += 5;
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x00002758);
                p.w32(p.r[16].wrapping_add(0x00000840), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x00002764);
                p.pc = 0x800D4054;
            }
            0x800D4054 => {
                p.cycles += 3;
                p.w32(p.r[16].wrapping_add(0x00000844), p.r[2]);
                p.r[2] = 0u32 | 0x64;
                p.w8(p.r[16].wrapping_add(0x00000812), p.r[2] as u8);
                p.pc = 0x800D4060;
            }
            0x800D4060 => {
                p.cycles += 2;
                p.r[31] = 0x800D4068;
                p.pc = 0x80129AF8;
                return;
            }
            0x800D4068 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x6;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x800D4088 } else { 0x800D4074 };
            }
            0x800D4074 => {
                p.cycles += 2;
                p.r[31] = 0x800D407C;
                p.pc = 0x80129AF8;
                return;
            }
            0x800D407C => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x5;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800D4098 } else { 0x800D4088 };
            }
            0x800D4088 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x0000002D);
                p.w8(p.r[18].wrapping_add(0x0000000A), p.r[2] as u8);
                p.pc = 0x800D4098;
            }
            0x800D4098 => {
                p.cycles += 2;
                p.r[31] = 0x800D40A0;
                p.pc = 0x8011EDAC;
                return;
            }
            0x800D40A0 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x2;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800D40BC } else { 0x800D40AC };
            }
            0x800D40AC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x0000000F);
                p.w8(p.r[18].wrapping_add(0x0000000A), p.r[2] as u8);
                p.pc = 0x800D40BC;
            }
            0x800D40BC => {
                p.cycles += 2;
                p.r[31] = 0x800D40C4;
                p.pc = 0x8011EDAC;
                return;
            }
            0x800D40C4 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x3;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800D40E8 } else { 0x800D40D0 };
            }
            0x800D40D0 => {
                p.cycles += 2;
                p.r[31] = 0x800D40D8;
                p.pc = 0x8011D0E0;
                return;
            }
            0x800D40D8 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0u32 | 0x64;
                p.pc = if b_taken { 0x800D40E8 } else { 0x800D40E4 };
            }
            0x800D40E4 => {
                p.cycles += 1;
                p.w8(p.r[18].wrapping_add(0x0000000A), p.r[2] as u8);
                p.pc = 0x800D40E8;
            }
            0x800D40E8 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = if p.r[2] < 0x00000064 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32 | 0x64;
                p.pc = if b_taken { 0x800D4100 } else { 0x800D40FC };
            }
            0x800D40FC => {
                p.cycles += 1;
                p.r[3] = p.r8(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.pc = 0x800D4100;
            }
            0x800D4100 => {
                p.cycles += 9;
                                p.w8(p.r[18].wrapping_add(0x0000000A), p.r[3] as u8);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D4124 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x800D413C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80138888;
                return;
            }
            0x800D413C => {
                p.cycles += 10;
                p.r[3] = 0x63E70000;
                p.r[3] = p.r[3] | 0x63F;
                p.op_mult(p.r[2], p.r[3]);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000840));
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[3] = ((p.r[6] as i32) >> 7) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.pc = 0x800D4164;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d4164(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D4164 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000000)) as u32;
                                p.r[16] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = if (p.r[3] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[4] as i32) < 8 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D4190 } else { 0x800D417C };
            }
            0x800D417C => {
                p.cycles += 4;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 9 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x800D4164 } else { 0x800D418C };
                if p.cycles >= p.next_event { return; }
            }
            0x800D418C => {
                p.cycles += 1;
                p.r[2] = if (p.r[4] as i32) < 8 { 1 } else { 0 };
                p.pc = 0x800D4190;
            }
            0x800D4190 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x8;
                p.pc = if b_taken { 0x800D41D4 } else { 0x800D4198 };
            }
            0x800D4198 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = 0u32 | 0xA0;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x800D41C4 } else { 0x800D41A8 };
            }
            0x800D41A8 => {
                p.cycles += 2;
                let b_taken = p.r[4] != 0u32;
                p.r[2] = 0u32 | 0x6B;
                p.pc = if b_taken { 0x800D41C8 } else { 0x800D41B0 };
            }
            0x800D41B0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000815)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x6B;
                p.pc = if b_taken { 0x800D41C8 } else { 0x800D41C0 };
            }
            0x800D41C0 => {
                p.cycles += 1;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x800D41C4;
            }
            0x800D41C4 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x6B;
                p.pc = 0x800D41C8;
            }
            0x800D41C8 => {
                p.cycles += 3;
                p.w8(p.r[17].wrapping_add(0x00000815), p.r[4] as u8);
                p.pc = 0x800D41F0;
            }
            0x800D41D4 => {
                p.cycles += 2;
                let b_taken = p.r[4] != p.r[2];
                p.r[2] = 0u32 | 0x8;
                p.pc = if b_taken { 0x800D41E8 } else { 0x800D41DC };
            }
            0x800D41DC => {
                p.cycles += 3;
                p.w8(p.r[17].wrapping_add(0x00000815), p.r[2] as u8);
                p.r[2] = 0u32 | 0x64;
                p.pc = 0x800D41F0;
            }
            0x800D41E8 => {
                p.cycles += 2;
                p.w8(p.r[17].wrapping_add(0x00000815), p.r[2] as u8);
                p.r[2] = 0u32 | 0x6B;
                p.pc = 0x800D41F0;
            }
            0x800D41F0 => {
                p.cycles += 7;
                p.w8(p.r[17].wrapping_add(0x00000814), p.r[2] as u8);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D420C => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x800D4224;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80138888;
                return;
            }
            0x800D4224 => {
                p.cycles += 10;
                p.r[3] = 0x63E70000;
                p.r[3] = p.r[3] | 0x63F;
                p.op_mult(p.r[2], p.r[3]);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000844));
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[3] = ((p.r[6] as i32) >> 7) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.pc = 0x800D424C;
            }
            0x800D424C => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000000)) as u32;
                                p.r[16] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = if (p.r[3] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[4] as i32) < 8 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D4278 } else { 0x800D4264 };
            }
            0x800D4264 => {
                p.cycles += 4;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x800D424C } else { 0x800D4274 };
                if p.cycles >= p.next_event { return; }
            }
            0x800D4274 => {
                p.cycles += 1;
                p.r[2] = if (p.r[4] as i32) < 8 { 1 } else { 0 };
                p.pc = 0x800D4278;
            }
            0x800D4278 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x6B;
                p.pc = if b_taken { 0x800D428C } else { 0x800D4280 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d4280(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D4280 => {
                p.cycles += 3;
                p.w8(p.r[17].wrapping_add(0x00000815), p.r[4] as u8);
                p.pc = 0x800D42C4;
            }
            0x800D428C => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x9;
                let b_taken = p.r[4] != p.r[2];
                p.r[2] = 0u32 | 0x8;
                p.pc = if b_taken { 0x800D42A4 } else { 0x800D4298 };
            }
            0x800D4298 => {
                p.cycles += 3;
                p.w8(p.r[17].wrapping_add(0x00000815), p.r[2] as u8);
                p.r[2] = 0u32 | 0x65;
                p.pc = 0x800D42C4;
            }
            0x800D42A4 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x8;
                let b_taken = p.r[4] != p.r[2];
                p.r[2] = 0u32 | 0x8;
                p.pc = if b_taken { 0x800D42BC } else { 0x800D42B0 };
            }
            0x800D42B0 => {
                p.cycles += 3;
                p.w8(p.r[17].wrapping_add(0x00000815), p.r[2] as u8);
                p.r[2] = 0u32 | 0x64;
                p.pc = 0x800D42C4;
            }
            0x800D42BC => {
                p.cycles += 2;
                p.w8(p.r[17].wrapping_add(0x00000815), p.r[2] as u8);
                p.r[2] = 0u32 | 0x6B;
                p.pc = 0x800D42C4;
            }
            0x800D42C4 => {
                p.cycles += 7;
                p.w8(p.r[17].wrapping_add(0x00000814), p.r[2] as u8);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D42E0 => {
                p.cycles += 4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[4] = 0x801B0000;
                p.r[4] = p.r[4].wrapping_add(0xFFFFB064);
                p.pc = 0x800D42F0;
            }
            0x800D42F0 => {
                p.cycles += 6;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.w8(p.r[4].wrapping_add(0x00000000), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000001), 0u32 as u8);
                p.w16(p.r[4].wrapping_add(0x0000000C), p.r[6] as u16);
                p.w8(p.r[4].wrapping_add(0x00000004), 0u32 as u8);
                p.r[2] = p.r[4].wrapping_add(p.r[3]);
                p.pc = 0x800D4308;
            }
            0x800D4308 => {
                p.cycles += 5;
                p.w8(p.r[2].wrapping_add(0x00000005), 0u32 as u8);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[4].wrapping_add(p.r[3]);
                p.pc = if b_taken { 0x800D4308 } else { 0x800D431C };
                if p.cycles >= p.next_event { return; }
            }
            0x800D431C => {
                p.cycles += 4;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x000000C4);
                p.pc = if b_taken { 0x800D42F0 } else { 0x800D432C };
                if p.cycles >= p.next_event { return; }
            }
            0x800D432C => {
                p.cycles += 4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[4] = 0x801B0000;
                p.r[4] = p.r[4].wrapping_add(0xFFFFB438);
                p.pc = 0x800D433C;
            }
            0x800D433C => {
                p.cycles += 6;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.w8(p.r[4].wrapping_add(0x00000000), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000001), 0u32 as u8);
                p.w16(p.r[4].wrapping_add(0x0000000C), p.r[6] as u16);
                p.w8(p.r[4].wrapping_add(0x00000004), 0u32 as u8);
                p.r[2] = p.r[4].wrapping_add(p.r[3]);
                p.pc = 0x800D4354;
            }
            0x800D4354 => {
                p.cycles += 5;
                p.w8(p.r[2].wrapping_add(0x00000005), 0u32 as u8);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[4].wrapping_add(p.r[3]);
                p.pc = if b_taken { 0x800D4354 } else { 0x800D4368 };
                if p.cycles >= p.next_event { return; }
            }
            0x800D4368 => {
                p.cycles += 4;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x000000C4);
                p.pc = if b_taken { 0x800D433C } else { 0x800D4378 };
                if p.cycles >= p.next_event { return; }
            }
            0x800D4378 => {
                p.cycles += 9;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[3] = 0u32.wrapping_add(0u32);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002DCC), 0u32 as u8);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002DD8), 0u32);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002DD1), 0u32 as u8);
                p.pc = 0x800D439C;
            }
            0x800D439C => {
                p.cycles += 14;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w32(p.r[1].wrapping_add(0x00002B58), 0u32);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0xFFFFAFDC), 0u32);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0xFFFFAFE0), 0u32);
                p.r[3] = p.r[3].wrapping_add(0x00000014);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x800D439C } else { 0x800D43D4 };
                if p.cycles >= p.next_event { return; }
            }
            0x800D43D4 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D43DC => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x801B0000;
                p.r[16] = p.r[16].wrapping_add(0xFFFFB064);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.pc = 0x800D43F8;
            }
            0x800D43F8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D4420 } else { 0x800D4408 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d4408(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D4408 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000044));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000048));
                p.r[6] = p.r32(p.r[16].wrapping_add(0x0000004C));
                p.r[31] = 0x800D441C;
                p.pc = 0x800EFF34;
                return;
            }
            0x800D441C => {
                p.cycles += 1;
                p.w16(p.r[16].wrapping_add(0x0000000C), p.r[2] as u16);
                p.pc = 0x800D4420;
            }
            0x800D4420 => {
                p.cycles += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x000000C4);
                p.pc = if b_taken { 0x800D43F8 } else { 0x800D4430 };
                if b_taken { return; }
            }
            0x800D4430 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D4448 => {
                p.cycles += 38;
                p.r[3] = p.r[6] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[6]);
                p.r[3] = p.r[3] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[6]);
                p.r[3] = p.r[3] << 2;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFB064);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000024), p.r[4]);
                p.r[6] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                p.r[7] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[2] = p.r[6] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[2].wrapping_add(0x00000038), p.r[7]);
                p.r[6] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                p.r[7] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[2] = p.r[6] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[2].wrapping_add(0x0000003C), p.r[7]);
                p.r[4] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[3].wrapping_add(0x00000040), p.r[5]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D44E0 => {
                p.cycles += 9;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFB064);
                let j_tgt = p.r[31];
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.pc = j_tgt;
                return;
            }
            0x800D4504 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[6] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[17] = 0u32 | 0x1;
                p.r[31] = 0x800D4538;
                p.r[18] = 0u32 | 0xC4;
                p.pc = 0x800EFF34;
                return;
            }
            0x800D4538 => {
                p.cycles += 1;
                p.r[19] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D453C;
            }
            0x800D453C => {
                p.cycles += 7;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFB064);
                p.r[7] = p.r[18].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[7].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D4A7C } else { 0x800D4558 };
                if b_taken { return; }
            }
            0x800D4558 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[7].wrapping_add(0x0000000C)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[19] == p.r[2];
                p.pc = if b_taken { 0x800D4A74 } else { 0x800D4570 };
                if b_taken { return; }
            }
            0x800D4570 => {
                p.cycles += 10;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000044));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000048));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x0000004C));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x800D459C } else { 0x800D4598 };
            }
            0x800D4598 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x800D459C;
            }
            0x800D459C => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D45AC } else { 0x800D45A8 };
            }
            0x800D45A8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D45AC;
            }
            0x800D45AC => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800D45BC } else { 0x800D45B8 };
            }
            0x800D45B8 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800D45BC;
            }
            0x800D45BC => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D45F8 } else { 0x800D45C8 };
                if b_taken { return; }
            }
            0x800D45C8 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x0000004C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D45E4 } else { 0x800D45E0 };
            }
            0x800D45E0 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D45E4;
            }
            0x800D45E4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D467C } else { 0x800D45F0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d45f0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D45F0 => {
                p.cycles += 2;
                p.pc = 0x800D4620;
            }
            0x800D45F8 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000048));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D4614 } else { 0x800D4610 };
            }
            0x800D4610 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D4614;
            }
            0x800D4614 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D467C } else { 0x800D4620 };
            }
            0x800D4620 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x00000048));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x0000004C));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D4640 } else { 0x800D463C };
            }
            0x800D463C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D4640;
            }
            0x800D4640 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800D4650 } else { 0x800D464C };
            }
            0x800D464C => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800D4650;
            }
            0x800D4650 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D466C } else { 0x800D465C };
            }
            0x800D465C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x0000004C));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800D468C;
            }
            0x800D466C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000048));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800D468C;
            }
            0x800D467C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000044));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800D468C;
            }
            0x800D468C => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D4698 } else { 0x800D4694 };
            }
            0x800D4694 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D4698;
            }
            0x800D4698 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 100 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D4A74 } else { 0x800D46A8 };
                if b_taken { return; }
            }
            0x800D46A8 => {
                p.cycles += 10;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000050));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000054));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x00000058));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x800D46D4 } else { 0x800D46D0 };
            }
            0x800D46D0 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x800D46D4;
            }
            0x800D46D4 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D46E4 } else { 0x800D46E0 };
            }
            0x800D46E0 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D46E4;
            }
            0x800D46E4 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800D46F4 } else { 0x800D46F0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d46f0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D46F0 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800D46F4;
            }
            0x800D46F4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D4730 } else { 0x800D4700 };
            }
            0x800D4700 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000058));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D471C } else { 0x800D4718 };
            }
            0x800D4718 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D471C;
            }
            0x800D471C => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D47B4 } else { 0x800D4728 };
            }
            0x800D4728 => {
                p.cycles += 2;
                p.pc = 0x800D4758;
            }
            0x800D4730 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000054));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D474C } else { 0x800D4748 };
            }
            0x800D4748 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D474C;
            }
            0x800D474C => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D47B4 } else { 0x800D4758 };
            }
            0x800D4758 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x00000054));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000058));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D4778 } else { 0x800D4774 };
            }
            0x800D4774 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D4778;
            }
            0x800D4778 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800D4788 } else { 0x800D4784 };
            }
            0x800D4784 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800D4788;
            }
            0x800D4788 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D47A4 } else { 0x800D4794 };
            }
            0x800D4794 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000058));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800D47C4;
            }
            0x800D47A4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000054));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800D47C4;
            }
            0x800D47B4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000050));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800D47C4;
            }
            0x800D47C4 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D47D0 } else { 0x800D47CC };
            }
            0x800D47CC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D47D0;
            }
            0x800D47D0 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 100 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D4A74 } else { 0x800D47E0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d47e0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D47E0 => {
                p.cycles += 10;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x0000005C));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000060));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x00000064));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x800D480C } else { 0x800D4808 };
            }
            0x800D4808 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x800D480C;
            }
            0x800D480C => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D481C } else { 0x800D4818 };
            }
            0x800D4818 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D481C;
            }
            0x800D481C => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800D482C } else { 0x800D4828 };
            }
            0x800D4828 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800D482C;
            }
            0x800D482C => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D4868 } else { 0x800D4838 };
            }
            0x800D4838 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000064));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D4854 } else { 0x800D4850 };
            }
            0x800D4850 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D4854;
            }
            0x800D4854 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D48EC } else { 0x800D4860 };
                if b_taken { return; }
            }
            0x800D4860 => {
                p.cycles += 2;
                p.pc = 0x800D4890;
            }
            0x800D4868 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000060));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D4884 } else { 0x800D4880 };
            }
            0x800D4880 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D4884;
            }
            0x800D4884 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D48EC } else { 0x800D4890 };
                if b_taken { return; }
            }
            0x800D4890 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x00000060));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000064));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D48B0 } else { 0x800D48AC };
            }
            0x800D48AC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D48B0;
            }
            0x800D48B0 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800D48C0 } else { 0x800D48BC };
            }
            0x800D48BC => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800D48C0;
            }
            0x800D48C0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D48DC } else { 0x800D48CC };
                if b_taken { return; }
            }
            0x800D48CC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000064));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800D48FC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d48dc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D48DC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000060));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800D48FC;
            }
            0x800D48EC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x0000005C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800D48FC;
            }
            0x800D48FC => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D4908 } else { 0x800D4904 };
            }
            0x800D4904 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D4908;
            }
            0x800D4908 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 100 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D4A74 } else { 0x800D4918 };
                if b_taken { return; }
            }
            0x800D4918 => {
                p.cycles += 10;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000068));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x0000006C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x00000070));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x800D4944 } else { 0x800D4940 };
            }
            0x800D4940 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x800D4944;
            }
            0x800D4944 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D4954 } else { 0x800D4950 };
            }
            0x800D4950 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D4954;
            }
            0x800D4954 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800D4964 } else { 0x800D4960 };
            }
            0x800D4960 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800D4964;
            }
            0x800D4964 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D49A0 } else { 0x800D4970 };
            }
            0x800D4970 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000070));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D498C } else { 0x800D4988 };
            }
            0x800D4988 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D498C;
            }
            0x800D498C => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D4A48 } else { 0x800D4998 };
                if b_taken { return; }
            }
            0x800D4998 => {
                p.cycles += 2;
                p.pc = 0x800D49C8;
            }
            0x800D49A0 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x0000006C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D49BC } else { 0x800D49B8 };
            }
            0x800D49B8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D49BC;
            }
            0x800D49BC => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D4A48 } else { 0x800D49C8 };
                if b_taken { return; }
            }
            0x800D49C8 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x0000006C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000070));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D49E8 } else { 0x800D49E4 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

