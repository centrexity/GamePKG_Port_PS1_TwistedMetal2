// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800EB01C {
        if v_pc >= 0x800EA614 && v_pc <= 0x800EA708 { f_800ea614(p); return; }
        if v_pc >= 0x800EA710 && v_pc <= 0x800EA818 { f_800ea710(p); return; }
        if v_pc >= 0x800EA834 && v_pc <= 0x800EA9EC { f_800ea834(p); return; }
        if v_pc >= 0x800EAA08 && v_pc <= 0x800EAB10 { f_800eaa08(p); return; }
        if v_pc >= 0x800EAB14 && v_pc <= 0x800EAC7C { f_800eab14(p); return; }
        if v_pc >= 0x800EAC8C && v_pc <= 0x800EAD7C { f_800eac8c(p); return; }
        if v_pc >= 0x800EAD84 && v_pc <= 0x800EAE6C { f_800ead84(p); return; }
        if v_pc >= 0x800EAE70 && v_pc <= 0x800EB014 { f_800eae70(p); return; }
    } else {
        if v_pc >= 0x800EB01C && v_pc <= 0x800EB0FC { f_800eb01c(p); return; }
        if v_pc >= 0x800EB100 && v_pc <= 0x800EB2DC { f_800eb100(p); return; }
        if v_pc >= 0x800EB2E4 && v_pc <= 0x800EB4B0 { f_800eb2e4(p); return; }
        if v_pc >= 0x800EB4B8 && v_pc <= 0x800EB5EC { f_800eb4b8(p); return; }
        if v_pc >= 0x800EB5F4 && v_pc <= 0x800EB784 { f_800eb5f4(p); return; }
        if v_pc >= 0x800EB790 && v_pc <= 0x800EB8B8 { f_800eb790(p); return; }
        if v_pc >= 0x800EB8CC && v_pc <= 0x800EB9E0 { f_800eb8cc(p); return; }
        if v_pc >= 0x800EB9E4 && v_pc <= 0x800EBB14 { f_800eb9e4(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800ea614(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EA614 => {
                p.cycles += 2;
                p.r[18] = 0u32 | 0x1;
                p.pc = 0x800EA6C8;
            }
            0x800EA61C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EA688 } else { 0x800EA624 };
            }
            0x800EA624 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000490)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800EA640 } else { 0x800EA63C };
            }
            0x800EA63C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800EA640;
            }
            0x800EA640 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EA67C } else { 0x800EA64C };
            }
            0x800EA64C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000452)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EA66C } else { 0x800EA65C };
            }
            0x800EA65C => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = 0u32 | 0xF0;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EA6C4 } else { 0x800EA66C };
            }
            0x800EA66C => {
                p.cycles += 4;
                p.w8(p.r[17].wrapping_add(0x00000456), p.r[2] as u8);
                p.w16(p.r[17].wrapping_add(0x00000554), 0u32 as u16);
                p.r[2] = p.r[18] & 0xFF;
                p.pc = 0x800EA6CC;
            }
            0x800EA67C => {
                p.cycles += 3;
                p.w16(p.r[17].wrapping_add(0x00000490), p.r[4] as u16);
                p.r[2] = p.r[18] & 0xFF;
                p.pc = 0x800EA6CC;
            }
            0x800EA688 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = 0u32 | 0xF0;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = p.r[18] & 0xFF;
                p.pc = if b_taken { 0x800EA6CC } else { 0x800EA698 };
            }
            0x800EA698 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000004C4));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000004C8));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EA6C4 } else { 0x800EA6B0 };
            }
            0x800EA6B0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000004C4));
                                p.r[2] = if (p.r[2] as i32) < 80 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[18] & 0xFF;
                p.pc = if b_taken { 0x800EA6CC } else { 0x800EA6C4 };
            }
            0x800EA6C4 => {
                p.cycles += 1;
                p.r[18] = 0u32 | 0x1;
                p.pc = 0x800EA6C8;
            }
            0x800EA6C8 => {
                p.cycles += 1;
                p.r[2] = p.r[18] & 0xFF;
                p.pc = 0x800EA6CC;
            }
            0x800EA6CC => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EA718 } else { 0x800EA6D4 };
                if b_taken { return; }
            }
            0x800EA6D4 => {
                p.cycles += 2;
                p.r[31] = 0x800EA6DC;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800F68D8;
                return;
            }
            0x800EA6DC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000452)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EA6F8 } else { 0x800EA6EC };
            }
            0x800EA6EC => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000005B0));
                                p.w16(p.r[17].wrapping_add(0x00000726), p.r[2] as u16);
                p.pc = 0x800EA6F8;
            }
            0x800EA6F8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000006D)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0x0000071C);
                p.pc = if b_taken { 0x800EAA4C } else { 0x800EA708 };
                if b_taken { return; }
            }
            0x800EA708 => {
                p.cycles += 2;
                p.r[31] = 0x800EA710;
                p.r[5] = p.r[17].wrapping_add(0x0000006C);
                p.pc = 0x800DF990;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ea710(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EA710 => {
                p.cycles += 2;
                p.pc = 0x800EAA4C;
                return;
            }
            0x800EA718 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[31] = 0x800EA724;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800EAAAC;
                return;
            }
            0x800EA724 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EA758 } else { 0x800EA730 };
            }
            0x800EA730 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000014));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EA74C } else { 0x800EA740 };
            }
            0x800EA740 => {
                p.cycles += 3;
                p.w8(p.r[17].wrapping_add(0x00000053), p.r[2] as u8);
                p.pc = 0x800EA760;
            }
            0x800EA74C => {
                p.cycles += 3;
                p.w8(p.r[17].wrapping_add(0x00000054), p.r[2] as u8);
                p.pc = 0x800EA760;
            }
            0x800EA758 => {
                p.cycles += 2;
                p.w8(p.r[17].wrapping_add(0x00000054), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000053), 0u32 as u8);
                p.pc = 0x800EA760;
            }
            0x800EA760 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000452)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EA780 } else { 0x800EA770 };
            }
            0x800EA770 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = 0u32 | 0xF0;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x800EA7C8 } else { 0x800EA780 };
            }
            0x800EA780 => {
                p.cycles += 2;
                p.r[31] = 0x800EA788;
                p.r[4] = p.r[17].wrapping_add(0x0000071C);
                p.pc = 0x800DFDF0;
                return;
            }
            0x800EA788 => {
                p.cycles += 6;
                p.r[3] = 0u32 | 0x1;
                p.w8(p.r[17].wrapping_add(0x00000046), p.r[3] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000053)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EA7AC } else { 0x800EA7A0 };
            }
            0x800EA7A0 => {
                p.cycles += 3;
                p.w8(p.r[17].wrapping_add(0x00000045), p.r[3] as u8);
                p.pc = 0x800EA7E0;
            }
            0x800EA7AC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000054)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EA7E0 } else { 0x800EA7BC };
            }
            0x800EA7BC => {
                p.cycles += 3;
                p.w8(p.r[17].wrapping_add(0x00000044), p.r[3] as u8);
                p.pc = 0x800EA7E0;
            }
            0x800EA7C8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000006D)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0x0000071C);
                p.pc = if b_taken { 0x800EA7E0 } else { 0x800EA7D8 };
            }
            0x800EA7D8 => {
                p.cycles += 2;
                p.r[31] = 0x800EA7E0;
                p.r[5] = p.r[17].wrapping_add(0x0000006C);
                p.pc = 0x800DF990;
                return;
            }
            0x800EA7E0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000457)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EA9EC } else { 0x800EA7F0 };
                if b_taken { return; }
            }
            0x800EA7F0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000077)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EA9EC } else { 0x800EA800 };
                if b_taken { return; }
            }
            0x800EA800 => {
                p.cycles += 6;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000073C));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000740));
                p.r[6] = p.r32(p.r[17].wrapping_add(0x000004F4));
                p.r[7] = p.r32(p.r[17].wrapping_add(0x000004F8));
                p.r[31] = 0x800EA818;
                p.pc = 0x800E9DF0;
                return;
            }
            0x800EA818 => {
                p.cycles += 7;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000048A)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x0000001C);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[31] = 0x800EA834;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[3]);
                p.pc = 0x80156ABC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ea834(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EA834 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000482)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800EA894 } else { 0x800EA844 };
            }
            0x800EA844 => {
                p.cycles += 12;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000482)) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800EA878 } else { 0x800EA874 };
            }
            0x800EA874 => {
                p.cycles += 1;
                p.on_break(0x800EA874);
                return;
            }
            0x800EA878 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800EA890 } else { 0x800EA884 };
            }
            0x800EA884 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800EA890 } else { 0x800EA88C };
            }
            0x800EA88C => {
                p.cycles += 1;
                p.on_break(0x800EA88C);
                return;
            }
            0x800EA890 => {
                p.cycles += 1;
                p.r[16] = p.lo;
                p.pc = 0x800EA894;
            }
            0x800EA894 => {
                p.cycles += 10;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000048A)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000480)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800EA8BC;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800EA8BC => {
                p.cycles += 20;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.op_mult(p.r[6], p.r[16]);
                p.r[6] = p.lo;
                p.r[2] = 0x51EB0000;
                p.r[2] = p.r[2] | 0x851F;
                p.op_mult(p.r[6], p.r[2]);
                p.r[5] = p.r16(p.r[17].wrapping_add(0x0000048A)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000024);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000750));
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[6] = ((p.r[6] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.r[18] = p.r[5].wrapping_sub(p.r[2]);
                p.r[3] = p.r[18].wrapping_sub(p.r[3]);
                p.r[31] = 0x800EA90C;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[3]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800EA90C => {
                p.cycles += 4;
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000024));
                                let b_taken = (p.r[16] as i32) >= 0;
                p.pc = if b_taken { 0x800EA920 } else { 0x800EA91C };
            }
            0x800EA91C => {
                p.cycles += 1;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                p.pc = 0x800EA920;
            }
            0x800EA920 => {
                p.cycles += 2;
                p.r[31] = 0x800EA928;
                p.pc = 0x8015531C;
                return;
            }
            0x800EA928 => {
                p.cycles += 9;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = if (p.r[3] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0x00000750);
                p.pc = if b_taken { 0x800EA958 } else { 0x800EA94C };
            }
            0x800EA94C => {
                p.cycles += 3;
                p.w8(p.r[17].wrapping_add(0x00000457), 0u32 as u8);
                p.pc = 0x800EAA4C;
                return;
            }
            0x800EA958 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.w16(p.r[17].wrapping_add(0x0000071C), p.r[2] as u16);
                p.r[2] = p.r[18].wrapping_sub(p.r[2]);
                p.w32(p.r[17].wrapping_add(0x00000750), p.r[2]);
                p.r[31] = 0x800EA974;
                p.pc = 0x80156ABC;
                return;
            }
            0x800EA974 => {
                p.cycles += 9;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000071C)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000560)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EA9AC } else { 0x800EA998 };
            }
            0x800EA998 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000560)) as u32;
                                p.w16(p.r[17].wrapping_add(0x0000071C), p.r[2] as u16);
                p.pc = 0x800EAA4C;
                return;
            }
            0x800EA9AC => {
                p.cycles += 10;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000071C)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000560)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800EAA4C } else { 0x800EA9D4 };
                if b_taken { return; }
            }
            0x800EA9D4 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000560)) as u32;
                                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w16(p.r[17].wrapping_add(0x0000071C), p.r[2] as u16);
                p.pc = 0x800EAA4C;
                return;
            }
            0x800EA9EC => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000071C)) as u32;
                p.r[4] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EAA0C } else { 0x800EAA08 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800eaa08(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EAA08 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x800EAA0C;
            }
            0x800EAA0C => {
                p.cycles += 5;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800EAA2C } else { 0x800EAA20 };
            }
            0x800EAA20 => {
                p.cycles += 3;
                p.w16(p.r[17].wrapping_add(0x0000071C), p.r[4] as u16);
                p.pc = 0x800EAA4C;
            }
            0x800EAA2C => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000071C)) as u32;
                p.r[3] = 0u32.wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EAA4C } else { 0x800EAA48 };
            }
            0x800EAA48 => {
                p.cycles += 1;
                p.w16(p.r[17].wrapping_add(0x0000071C), p.r[3] as u16);
                p.pc = 0x800EAA4C;
            }
            0x800EAA4C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000456)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EAA90 } else { 0x800EAA5C };
            }
            0x800EAA5C => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000726)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000005C0));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EAA90 } else { 0x800EAA78 };
            }
            0x800EAA78 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000452)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EAA90 } else { 0x800EAA88 };
            }
            0x800EAA88 => {
                p.cycles += 2;
                p.w8(p.r[17].wrapping_add(0x00000056), p.r[2] as u8);
                p.w8(p.r[17].wrapping_add(0x00000057), 0u32 as u8);
                p.pc = 0x800EAA90;
            }
            0x800EAA90 => {
                p.cycles += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800EAAAC => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000071C)) as u32;
                let b_taken = (p.r[5] as i32) >= 0;
                p.r[3] = p.r[5].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EAABC } else { 0x800EAAB8 };
            }
            0x800EAAB8 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800EAABC;
            }
            0x800EAABC => {
                p.cycles += 4;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800EAAD0 } else { 0x800EAACC };
            }
            0x800EAACC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800EAAD0;
            }
            0x800EAAD0 => {
                p.cycles += 4;
                p.r[2] = p.r[2] << 1;
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EAAF8 } else { 0x800EAAE0 };
            }
            0x800EAAE0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 1025 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[3] as i32) < 57 { 1 } else { 0 };
                p.pc = if b_taken { 0x800EAAF4 } else { 0x800EAAEC };
            }
            0x800EAAEC => {
                p.cycles += 2;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x800EAAF8;
            }
            0x800EAAF4 => {
                p.cycles += 1;
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800EAAF8;
            }
            0x800EAAF8 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000730)) as u32;
                p.r[3] = p.r16(p.r[4].wrapping_add(0x0000056C)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800EAB14 } else { 0x800EAB10 };
                if b_taken { return; }
            }
            0x800EAB10 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800EAB14;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800eab14(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EAB14 => {
                p.cycles += 5;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EAB2C } else { 0x800EAB28 };
            }
            0x800EAB28 => {
                p.cycles += 1;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x800EAB2C;
            }
            0x800EAB2C => {
                p.cycles += 2;
                let b_taken = (p.r[5] as i32) >= 0;
                p.r[2] = p.r[5].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EAB38 } else { 0x800EAB34 };
            }
            0x800EAB34 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800EAB38;
            }
            0x800EAB38 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 170 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EAB48 } else { 0x800EAB44 };
            }
            0x800EAB44 => {
                p.cycles += 1;
                p.w8(p.r[4].wrapping_add(0x00000457), 0u32 as u8);
                p.pc = 0x800EAB48;
            }
            0x800EAB48 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[6].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x800EAB50 => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000006D)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[20] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800EAB8C } else { 0x800EAB80 };
            }
            0x800EAB80 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0x0000071C);
                p.r[31] = 0x800EAB8C;
                p.r[5] = p.r[17].wrapping_add(0x0000006C);
                p.pc = 0x800DF990;
                return;
            }
            0x800EAB8C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000004D8));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EABA4 } else { 0x800EAB9C };
            }
            0x800EAB9C => {
                p.cycles += 2;
                p.r[31] = 0x800EABA4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800EB544;
                return;
            }
            0x800EABA4 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000004C4));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000004C8));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EABD4 } else { 0x800EABBC };
            }
            0x800EABBC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000452)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EABD4 } else { 0x800EABCC };
            }
            0x800EABCC => {
                p.cycles += 2;
                p.w8(p.r[17].wrapping_add(0x0000045B), p.r[2] as u8);
                p.w8(p.r[17].wrapping_add(0x0000003B), 0u32 as u8);
                p.pc = 0x800EABD4;
            }
            0x800EABD4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000045B)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[16] = p.r[17].wrapping_add(0x0000071C);
                p.pc = if b_taken { 0x800EACB0 } else { 0x800EABE4 };
                if b_taken { return; }
            }
            0x800EABE4 => {
                p.cycles += 2;
                p.r[31] = 0x800EABEC;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800DFDF0;
                return;
            }
            0x800EABEC => {
                p.cycles += 10;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[17].wrapping_add(0x00000057), p.r[2] as u8);
                p.w8(p.r[17].wrapping_add(0x00000056), 0u32 as u8);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000726)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000005B8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EB100 } else { 0x800EAC14 };
                if b_taken { return; }
            }
            0x800EAC14 => {
                p.cycles += 17;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000726)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w16(p.r[17].wrapping_add(0x00000726), p.r[3] as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000004C4));
                                p.w32(p.r[17].wrapping_add(0x000004C8), p.r[2]);
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000494)) as u32;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000750));
                p.r[6] = 0u32 | 0x5F;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800EAC58;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80156B8C;
                return;
            }
            0x800EAC58 => {
                p.cycles += 9;
                p.w32(p.r[17].wrapping_add(0x00000750), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000494)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000750));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[31] = 0x800EAC7C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800EAC7C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800EAC90 } else { 0x800EAC8C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800eac8c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EAC8C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800EAC90;
            }
            0x800EAC90 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 56 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EB100 } else { 0x800EAC9C };
                if b_taken { return; }
            }
            0x800EAC9C => {
                p.cycles += 2;
                p.r[31] = 0x800EACA4;
                p.r[5] = p.r[17].wrapping_add(0x0000006C);
                p.pc = 0x800DF990;
                return;
            }
            0x800EACA4 => {
                p.cycles += 3;
                p.w8(p.r[17].wrapping_add(0x0000045B), 0u32 as u8);
                p.pc = 0x800EB100;
                return;
            }
            0x800EACB0 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000486)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000004C4));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800EAD5C } else { 0x800EACCC };
            }
            0x800EACCC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000004D8));
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EAD04 } else { 0x800EACDC };
            }
            0x800EACDC => {
                p.cycles += 2;
                p.r[31] = 0x800EACE4;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800F763C;
                return;
            }
            0x800EACE4 => {
                p.cycles += 2;
                p.r[31] = 0x800EACEC;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800E8DFC;
                return;
            }
            0x800EACEC => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800EACF8;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x800F6F6C;
                return;
            }
            0x800EACF8 => {
                p.cycles += 3;
                p.w32(p.r[17].wrapping_add(0x000004D8), 0u32);
                p.pc = 0x800EB100;
                return;
            }
            0x800EAD04 => {
                p.cycles += 2;
                p.r[31] = 0x800EAD0C;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800E971C;
                return;
            }
            0x800EAD0C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000452)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EB100 } else { 0x800EAD1C };
                if b_taken { return; }
            }
            0x800EAD1C => {
                p.cycles += 2;
                p.r[31] = 0x800EAD24;
                p.pc = 0x8011EDC4;
                return;
            }
            0x800EAD24 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EAD4C } else { 0x800EAD30 };
            }
            0x800EAD30 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000047A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EB100 } else { 0x800EAD4C };
                if b_taken { return; }
            }
            0x800EAD4C => {
                p.cycles += 2;
                p.r[31] = 0x800EAD54;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800E9BB4;
                return;
            }
            0x800EAD54 => {
                p.cycles += 2;
                p.pc = 0x800EB100;
                return;
            }
            0x800EAD5C => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000004C4));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000004D8));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EAD94 } else { 0x800EAD74 };
                if b_taken { return; }
            }
            0x800EAD74 => {
                p.cycles += 2;
                p.r[31] = 0x800EAD7C;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800F763C;
                return;
            }
            0x800EAD7C => {
                p.cycles += 2;
                p.r[31] = 0x800EAD84;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800E8DFC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ead84(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EAD84 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800EAD90;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x800F6F6C;
                return;
            }
            0x800EAD90 => {
                p.cycles += 1;
                p.w32(p.r[17].wrapping_add(0x000004D8), 0u32);
                p.pc = 0x800EAD94;
            }
            0x800EAD94 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000003B)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EAE0C } else { 0x800EADA4 };
            }
            0x800EADA4 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = 0u32 | 0xC0;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x800EADC0 } else { 0x800EADB4 };
            }
            0x800EADB4 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[19] = p.r[2].wrapping_add(0xFFFFFF88);
                p.pc = 0x800EADF8;
            }
            0x800EADC0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000003C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EADE4 } else { 0x800EADD0 };
            }
            0x800EADD0 => {
                p.cycles += 3;
                p.r[19] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[31] = 0x800EADDC;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800EBFF8;
                return;
            }
            0x800EADDC => {
                p.cycles += 2;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800EADFC;
            }
            0x800EADE4 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000016)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[19] = p.r[3].wrapping_sub(p.r[2]);
                p.pc = 0x800EADF8;
            }
            0x800EADF8 => {
                p.cycles += 1;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800EADFC;
            }
            0x800EADFC => {
                p.cycles += 2;
                p.r[31] = 0x800EAE04;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800EB5F4;
                return;
            }
            0x800EAE04 => {
                p.cycles += 2;
                p.pc = 0x800EAE14;
            }
            0x800EAE0C => {
                p.cycles += 2;
                p.r[19] = p.r32(p.r[17].wrapping_add(0x000004C4));
                p.r[18] = p.r32(p.r[17].wrapping_add(0x000005C0));
                p.pc = 0x800EAE14;
            }
            0x800EAE14 => {
                p.cycles += 2;
                let b_taken = (p.r[19] as i32) > 0;
                p.pc = if b_taken { 0x800EAE54 } else { 0x800EAE1C };
            }
            0x800EAE1C => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000020)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800EAE38 } else { 0x800EAE34 };
            }
            0x800EAE34 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800EAE38;
            }
            0x800EAE38 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 113 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EB0FC } else { 0x800EAE44 };
                if b_taken { return; }
            }
            0x800EAE44 => {
                p.cycles += 4;
                p.w8(p.r[17].wrapping_add(0x00000056), p.r[2] as u8);
                p.w8(p.r[17].wrapping_add(0x0000003B), 0u32 as u8);
                p.pc = 0x800EB100;
                return;
            }
            0x800EAE54 => {
                p.cycles += 6;
                p.r[16] = p.r16(p.r[17].wrapping_add(0x00000726)) as u32;
                                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                let b_taken = (p.r[16] as i32) >= 0;
                p.pc = if b_taken { 0x800EAE70 } else { 0x800EAE6C };
                if b_taken { return; }
            }
            0x800EAE6C => {
                p.cycles += 1;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                p.pc = 0x800EAE70;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800eae70(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EAE70 => {
                p.cycles += 2;
                p.r[31] = 0x800EAE78;
                p.pc = 0x8015531C;
                return;
            }
            0x800EAE78 => {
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
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[16] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[16] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EB0E4 } else { 0x800EAEC0 };
                if b_taken { return; }
            }
            0x800EAEC0 => {
                p.cycles += 5;
                p.r[2] = 0x001F0000;
                p.r[2] = p.r[2] | 0xFFFF;
                p.r[2] = if (p.r[2] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EB0E4 } else { 0x800EAED4 };
                if b_taken { return; }
            }
            0x800EAED4 => {
                p.cycles += 15;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000464)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000046A)) as u32;
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0x00001DFF)) as i8 as i32) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x800EAFE4 } else { 0x800EAF10 };
            }
            0x800EAF10 => {
                p.cycles += 20;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000462)) as u32;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000464)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = (p.r8(p.r[1].wrapping_add(0x00001DFF)) as i8 as i32) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[5] = (p.r8(p.r[1].wrapping_add(0x00001DFF)) as i8 as i32) as u32;
                p.r[31] = 0x800EAF60;
                p.pc = 0x800F3718;
                return;
            }
            0x800EAF60 => {
                p.cycles += 3;
                p.r[18] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[18] == 0u32;
                p.pc = if b_taken { 0x800EAFE4 } else { 0x800EAF6C };
            }
            0x800EAF6C => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000726)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[20] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EAFAC } else { 0x800EAF88 };
            }
            0x800EAF88 => {
                p.cycles += 6;
                p.w8(p.r[17].wrapping_add(0x00000056), p.r[20] as u8);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000005B4));
                                p.r[2] = if (p.r[2] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[20] & 0xFF;
                p.pc = if b_taken { 0x800EAFEC } else { 0x800EAFA0 };
            }
            0x800EAFA0 => {
                p.cycles += 3;
                p.w8(p.r[17].wrapping_add(0x00000047), p.r[20] as u8);
                p.r[2] = p.r[20] & 0xFF;
                p.pc = 0x800EAFEC;
            }
            0x800EAFAC => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000726)) as u32;
                p.r[3] = p.r[18].wrapping_add(0u32);
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[18] as i32) >= 0;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = if b_taken { 0x800EAFC4 } else { 0x800EAFC0 };
            }
            0x800EAFC0 => {
                p.cycles += 1;
                p.r[3] = p.r[18].wrapping_add(0x00000003);
                p.pc = 0x800EAFC4;
            }
            0x800EAFC4 => {
                p.cycles += 5;
                p.r[2] = ((p.r[3] as i32) >> 2) as u32;
                p.r[2] = p.r[18].wrapping_add(p.r[2]);
                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[20] & 0xFF;
                p.pc = if b_taken { 0x800EAFEC } else { 0x800EAFD8 };
            }
            0x800EAFD8 => {
                p.cycles += 3;
                p.w8(p.r[17].wrapping_add(0x00000057), p.r[20] as u8);
                p.r[2] = p.r[20] & 0xFF;
                p.pc = 0x800EAFEC;
            }
            0x800EAFE4 => {
                p.cycles += 2;
                p.r[18] = p.r32(p.r[17].wrapping_add(0x000005C0));
                p.r[2] = p.r[20] & 0xFF;
                p.pc = 0x800EAFEC;
            }
            0x800EAFEC => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EB100 } else { 0x800EAFF4 };
                if b_taken { return; }
            }
            0x800EAFF4 => {
                p.cycles += 3;
                p.r[16] = p.r32(p.r[17].wrapping_add(0x000005C8));
                p.r[31] = 0x800EB000;
                p.pc = 0x8011D5F4;
                return;
            }
            0x800EB000 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) > 0;
                p.pc = if b_taken { 0x800EB01C } else { 0x800EB008 };
                if b_taken { return; }
            }
            0x800EB008 => {
                p.cycles += 2;
                let b_taken = (p.r[16] as i32) >= 0;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EB014 } else { 0x800EB010 };
            }
            0x800EB010 => {
                p.cycles += 1;
                p.r[2] = p.r[16].wrapping_add(0x00000007);
                p.pc = 0x800EB014;
            }
            0x800EB014 => {
                p.cycles += 2;
                p.r[16] = ((p.r[2] as i32) >> 3) as u32;
                p.pc = 0x800EB038;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800eb01c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EB01C => {
                p.cycles += 2;
                p.r[31] = 0x800EB024;
                p.pc = 0x8011D5F4;
                return;
            }
            0x800EB024 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16] >> 31;
                p.pc = if b_taken { 0x800EB038 } else { 0x800EB030 };
            }
            0x800EB030 => {
                p.cycles += 2;
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[16] = ((p.r[2] as i32) >> 1) as u32;
                p.pc = 0x800EB038;
            }
            0x800EB038 => {
                p.cycles += 9;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000726)) as u32;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r[19] << 5;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000726)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] == 0u32;
                p.r[5] = p.r[2].wrapping_sub(p.r[18]);
                p.pc = if b_taken { 0x800EB0A8 } else { 0x800EB05C };
            }
            0x800EB05C => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000726)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[4], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EB07C } else { 0x800EB078 };
            }
            0x800EB078 => {
                p.cycles += 1;
                p.on_break(0x800EB078);
                return;
            }
            0x800EB07C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800EB094 } else { 0x800EB088 };
            }
            0x800EB088 => {
                p.cycles += 2;
                let b_taken = p.r[4] != p.r[1];
                p.pc = if b_taken { 0x800EB094 } else { 0x800EB090 };
            }
            0x800EB090 => {
                p.cycles += 1;
                p.on_break(0x800EB090);
                return;
            }
            0x800EB094 => {
                p.cycles += 5;
                p.r[2] = p.lo;
                                                p.op_mult(p.r[2], p.r[16]);
                p.r[4] = p.lo;
                p.pc = 0x800EB0A8;
            }
            0x800EB0A8 => {
                p.cycles += 2;
                let b_taken = (p.r[5] as i32) < 0;
                p.r[2] = if (p.r[4] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x800EB0D4 } else { 0x800EB0B0 };
            }
            0x800EB0B0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] >> 31;
                p.pc = if b_taken { 0x800EB0C0 } else { 0x800EB0B8 };
            }
            0x800EB0B8 => {
                p.cycles += 2;
                p.r[7] = 0u32 | 0x1;
                p.pc = 0x800EB0D8;
            }
            0x800EB0C0 => {
                p.cycles += 5;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[2] = if (p.r[5] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[6] & 0xFF;
                p.pc = if b_taken { 0x800EB0DC } else { 0x800EB0D4 };
            }
            0x800EB0D4 => {
                p.cycles += 1;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x800EB0D8;
            }
            0x800EB0D8 => {
                p.cycles += 1;
                p.r[2] = p.r[6] & 0xFF;
                p.pc = 0x800EB0DC;
            }
            0x800EB0DC => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EB0F0 } else { 0x800EB0E4 };
            }
            0x800EB0E4 => {
                p.cycles += 3;
                p.w8(p.r[17].wrapping_add(0x00000056), p.r[2] as u8);
                p.pc = 0x800EB100;
                return;
            }
            0x800EB0F0 => {
                p.cycles += 3;
                p.r[2] = p.r[7] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EB100 } else { 0x800EB0FC };
                if b_taken { return; }
            }
            0x800EB0FC => {
                p.cycles += 1;
                p.w8(p.r[17].wrapping_add(0x00000057), p.r[2] as u8);
                p.pc = 0x800EB100;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800eb100(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EB100 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = 0u32 | 0xF0;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x800EB520 } else { 0x800EB110 };
                if b_taken { return; }
            }
            0x800EB110 => {
                p.cycles += 2;
                p.r[31] = 0x800EB118;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800F6DDC;
                return;
            }
            0x800EB118 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000045C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EB138 } else { 0x800EB128 };
            }
            0x800EB128 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000045D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EB308 } else { 0x800EB138 };
                if b_taken { return; }
            }
            0x800EB138 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000004C4));
                                p.r[2] = if (p.r[2] as i32) < 3600 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EB520 } else { 0x800EB14C };
                if b_taken { return; }
            }
            0x800EB14C => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000004C4));
                                p.r[2] = if (p.r[2] as i32) < 3201 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EB520 } else { 0x800EB160 };
                if b_taken { return; }
            }
            0x800EB160 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000045C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EB1E4 } else { 0x800EB170 };
            }
            0x800EB170 => {
                p.cycles += 6;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0xC;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w8(p.r[17].wrapping_add(0x0000045C), 0u32 as u8);
                p.r[31] = 0x800EB188;
                p.pc = 0x800E5FFC;
                return;
            }
            0x800EB188 => {
                p.cycles += 2;
                p.r[31] = 0x800EB190;
                p.pc = 0x8015531C;
                return;
            }
            0x800EB190 => {
                p.cycles += 21;
                p.r[4] = 0x51EB0000;
                p.r[4] = p.r[4] | 0x851F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.op_mult(p.r[3], p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.w16(p.r[17].wrapping_add(0x00000726), p.r[2] as u16);
                p.pc = 0x800EB2B8;
            }
            0x800EB1E4 => {
                p.cycles += 8;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0xD;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[17].wrapping_add(0x0000045D), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x0000045E), p.r[2] as u8);
                p.r[31] = 0x800EB204;
                p.pc = 0x800E5FFC;
                return;
            }
            0x800EB204 => {
                p.cycles += 2;
                p.r[31] = 0x800EB20C;
                p.pc = 0x8015531C;
                return;
            }
            0x800EB20C => {
                p.cycles += 24;
                p.r[4] = 0x51EB0000;
                p.r[4] = p.r[4] | 0x851F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.op_mult(p.r[3], p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.w16(p.r[17].wrapping_add(0x00000726), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000464)) as u32;
                p.r[3] = 0u32 | 0x2;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.r[2] = 0u32 | 0x75;
                p.pc = if b_taken { 0x800EB2B4 } else { 0x800EB26C };
            }
            0x800EB26C => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000464)) as u32;
                p.r[3] = 0u32 | 0x28;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.r[2] = 0u32 | 0x75;
                p.pc = if b_taken { 0x800EB2B4 } else { 0x800EB284 };
            }
            0x800EB284 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000464)) as u32;
                p.r[3] = 0u32 | 0xB;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.r[2] = 0u32 | 0x70;
                p.pc = if b_taken { 0x800EB2B4 } else { 0x800EB29C };
            }
            0x800EB29C => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000464)) as u32;
                p.r[3] = 0u32 | 0x2C;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0u32 | 0x70;
                p.pc = if b_taken { 0x800EB2B8 } else { 0x800EB2B4 };
            }
            0x800EB2B4 => {
                p.cycles += 1;
                p.w16(p.r[17].wrapping_add(0x00000464), p.r[2] as u16);
                p.pc = 0x800EB2B8;
            }
            0x800EB2B8 => {
                p.cycles += 8;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x000004E4));
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000073C));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000004E8));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000740));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = p.r[3] != 0u32;
                p.r[4] = p.r[5].wrapping_sub(p.r[4]);
                p.pc = if b_taken { 0x800EB2DC } else { 0x800EB2D8 };
            }
            0x800EB2D8 => {
                p.cycles += 1;
                p.r[3] = 0u32 | 0x1;
                p.pc = 0x800EB2DC;
            }
            0x800EB2DC => {
                p.cycles += 2;
                p.r[31] = 0x800EB2E4;
                p.r[5] = p.r[3].wrapping_add(0u32);
                p.pc = 0x80140E04;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800eb2e4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EB2E4 => {
                p.cycles += 4;
                p.r[4] = p.r[17].wrapping_add(0x0000075C);
                p.w32(p.r[17].wrapping_add(0x0000075C), p.r[2]);
                p.r[31] = 0x800EB2F4;
                p.pc = 0x80156ABC;
                return;
            }
            0x800EB2F4 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000075C));
                                p.w32(p.r[17].wrapping_add(0x00000750), p.r[2]);
                p.pc = 0x800EB520;
                return;
            }
            0x800EB308 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000045E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EB520 } else { 0x800EB318 };
                if b_taken { return; }
            }
            0x800EB318 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000022)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800EB338 } else { 0x800EB32C };
            }
            0x800EB32C => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000750));
                p.r[5] = 0u32 | 0x400;
                p.pc = 0x800EB340;
            }
            0x800EB338 => {
                p.cycles += 2;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000750));
                p.r[5] = 0u32.wrapping_add(0xFFFFFC00);
                p.pc = 0x800EB340;
            }
            0x800EB340 => {
                p.cycles += 2;
                p.r[31] = 0x800EB348;
                p.r[6] = 0u32 | 0x5A;
                p.pc = 0x80156B8C;
                return;
            }
            0x800EB348 => {
                p.cycles += 5;
                p.w32(p.r[17].wrapping_add(0x00000750), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000078)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EB508 } else { 0x800EB35C };
                if b_taken { return; }
            }
            0x800EB35C => {
                p.cycles += 11;
                p.w16(p.r[17].wrapping_add(0x00000726), 0u32 as u16);
                p.w8(p.r[17].wrapping_add(0x00000056), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000057), p.r[4] as u8);
                p.w8(p.r[17].wrapping_add(0x00000455), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000460), 0u32 as u8);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000464)) as u32;
                p.r[3] = 0u32 | 0x70;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x800EB3A0 } else { 0x800EB388 };
            }
            0x800EB388 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000464)) as u32;
                p.r[3] = 0u32 | 0x75;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800EB3B0 } else { 0x800EB3A0 };
            }
            0x800EB3A0 => {
                p.cycles += 4;
                p.w8(p.r[17].wrapping_add(0x00000455), p.r[4] as u8);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000464)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000468), p.r[2] as u16);
                p.pc = 0x800EB3B0;
            }
            0x800EB3B0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000455)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EB474 } else { 0x800EB3C0 };
            }
            0x800EB3C0 => {
                p.cycles += 12;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000464)) as u32;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000073C));
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                p.r[31] = 0x800EB3F0;
                p.r[6] = 0u32 | 0x5A;
                p.pc = 0x80156C70;
                return;
            }
            0x800EB3F0 => {
                p.cycles += 13;
                p.w32(p.r[17].wrapping_add(0x0000073C), p.r[2]);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000464)) as u32;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000740));
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                p.r[31] = 0x800EB424;
                p.r[6] = 0u32 | 0x5A;
                p.pc = 0x80156C70;
                return;
            }
            0x800EB424 => {
                p.cycles += 17;
                p.w32(p.r[17].wrapping_add(0x00000740), p.r[2]);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000464)) as u32;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x0000053E)) as u32;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000744));
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00001DF0)) as i16 as i32) as u32;
                p.r[6] = 0u32 | 0x5A;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[31] = 0x800EB468;
                p.r[5] = p.r[2].wrapping_add(p.r[5]);
                p.pc = 0x80156C70;
                return;
            }
            0x800EB468 => {
                p.cycles += 3;
                p.w32(p.r[17].wrapping_add(0x00000744), p.r[2]);
                p.pc = 0x800EB47C;
            }
            0x800EB474 => {
                p.cycles += 2;
                p.w8(p.r[17].wrapping_add(0x0000045E), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x0000045F), p.r[2] as u8);
                p.pc = 0x800EB47C;
            }
            0x800EB47C => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000083E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 121 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x6;
                p.pc = if b_taken { 0x800EB4F0 } else { 0x800EB498 };
                if b_taken { return; }
            }
            0x800EB498 => {
                p.cycles += 6;
                p.w8(p.r[17].wrapping_add(0x00000815), p.r[2] as u8);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000028));
                                p.r[2] = if (p.r[2] as i32) < 4000 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EB4CC } else { 0x800EB4B0 };
                if b_taken { return; }
            }
            0x800EB4B0 => {
                p.cycles += 2;
                p.r[31] = 0x800EB4B8;
                p.pc = 0x80138888;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800eb4b8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EB4B8 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x800EB4C8 } else { 0x800EB4C4 };
            }
            0x800EB4C4 => {
                p.cycles += 1;
                p.w8(p.r[17].wrapping_add(0x00000815), p.r[2] as u8);
                p.pc = 0x800EB4C8;
            }
            0x800EB4C8 => {
                p.cycles += 1;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800EB4CC;
            }
            0x800EB4CC => {
                p.cycles += 7;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[2] = 0u32 | 0x1;
                p.w16(p.r[17].wrapping_add(0x0000082E), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x0000083E), 0u32 as u16);
                p.w8(p.r[17].wrapping_add(0x0000005E), p.r[2] as u8);
                p.r[31] = 0x800EB4E8;
                p.pc = 0x8010388C;
                return;
            }
            0x800EB4E8 => {
                p.cycles += 2;
                p.pc = 0x800EB508;
            }
            0x800EB4F0 => {
                p.cycles += 2;
                p.r[31] = 0x800EB4F8;
                p.pc = 0x8015531C;
                return;
            }
            0x800EB4F8 => {
                p.cycles += 4;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000083E)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[17].wrapping_add(0x0000083E), p.r[3] as u16);
                p.pc = 0x800EB508;
            }
            0x800EB508 => {
                p.cycles += 2;
                p.r[31] = 0x800EB510;
                p.pc = 0x80118B20;
                return;
            }
            0x800EB510 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EB520 } else { 0x800EB51C };
            }
            0x800EB51C => {
                p.cycles += 1;
                p.w8(p.r[17].wrapping_add(0x0000045E), 0u32 as u8);
                p.pc = 0x800EB520;
            }
            0x800EB520 => {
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
            0x800EB544 => {
                p.cycles += 10;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000484)) as u32;
                                p.w16(p.r[4].wrapping_add(0x00000486), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000726)) as u32;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000005C0));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EB5EC } else { 0x800EB56C };
            }
            0x800EB56C => {
                p.cycles += 14;
                p.r[3] = p.r16(p.r[4].wrapping_add(0x00000484)) as u32;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000726)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000005C0));
                p.r[3] = p.lo;
                                                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EB5A8 } else { 0x800EB5A4 };
            }
            0x800EB5A4 => {
                p.cycles += 1;
                p.on_break(0x800EB5A4);
                return;
            }
            0x800EB5A8 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800EB5C0 } else { 0x800EB5B4 };
            }
            0x800EB5B4 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x800EB5C0 } else { 0x800EB5BC };
            }
            0x800EB5BC => {
                p.cycles += 1;
                p.on_break(0x800EB5BC);
                return;
            }
            0x800EB5C0 => {
                p.cycles += 10;
                p.r[2] = p.lo;
                                p.w16(p.r[4].wrapping_add(0x00000486), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000486)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 160 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xA0;
                p.pc = if b_taken { 0x800EB5EC } else { 0x800EB5E8 };
            }
            0x800EB5E8 => {
                p.cycles += 1;
                p.w16(p.r[4].wrapping_add(0x00000486), p.r[2] as u16);
                p.pc = 0x800EB5EC;
            }
            0x800EB5EC => {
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

pub fn f_800eb5f4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EB5F4 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.r[31] = 0x800EB618;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x800F37B4;
                return;
            }
            0x800EB618 => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.w32(p.r[16].wrapping_add(0x000004B0), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x000004AC), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000498), 0u32);
                p.w8(p.r[16].wrapping_add(0x00000449), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000459), 0u32 as u8);
                let b_taken = p.r[17] == 0u32;
                p.pc = if b_taken { 0x800EB6FC } else { 0x800EB63C };
            }
            0x800EB63C => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000047A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x800EB6FC } else { 0x800EB650 };
            }
            0x800EB650 => {
                p.cycles += 2;
                let b_taken = p.r[17] != p.r[2];
                p.r[2] = 0u32.wrapping_add(0xFFFFFFB8);
                p.pc = if b_taken { 0x800EB65C } else { 0x800EB658 };
            }
            0x800EB658 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x48;
                p.pc = 0x800EB65C;
            }
            0x800EB65C => {
                p.cycles += 8;
                p.w32(p.r[16].wrapping_add(0x000004AC), p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000047A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EB68C } else { 0x800EB67C };
            }
            0x800EB67C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004AC));
                                p.r[2] = p.r[2] << 1;
                p.w32(p.r[16].wrapping_add(0x000004AC), p.r[2]);
                p.pc = 0x800EB68C;
            }
            0x800EB68C => {
                p.cycles += 8;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000004C4));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000486)) as u32;
                p.r[3] = p.r[3].wrapping_add(0xFFFFFE70);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[2] = if (p.r[4] as i32) < 800 { 1 } else { 0 };
                p.pc = if b_taken { 0x800EB6B8 } else { 0x800EB6AC };
            }
            0x800EB6AC => {
                p.cycles += 3;
                p.w32(p.r[16].wrapping_add(0x000004AC), 0u32);
                p.pc = 0x800EB6FC;
            }
            0x800EB6B8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EB6F4 } else { 0x800EB6C0 };
            }
            0x800EB6C0 => {
                p.cycles += 13;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000004AC));
                                p.op_mult(p.r[3], p.r[4]);
                p.r[3] = p.lo;
                p.r[2] = 0x51EB0000;
                p.r[2] = p.r[2] | 0x851F;
                p.op_mult(p.r[3], p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[7] = p.hi;
                p.r[2] = ((p.r[7] as i32) >> 8) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x000004AC), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x800EB6F4;
            }
            0x800EB6F4 => {
                p.cycles += 2;
                p.w32(p.r[16].wrapping_add(0x00000498), p.r[17]);
                p.w8(p.r[16].wrapping_add(0x00000449), p.r[2] as u8);
                p.pc = 0x800EB6FC;
            }
            0x800EB6FC => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800EB714 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[17]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000045E)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EBB5C } else { 0x800EB738 };
                if b_taken { return; }
            }
            0x800EB738 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000003B)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EB790 } else { 0x800EB748 };
                if b_taken { return; }
            }
            0x800EB748 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x000004C4));
                p.r[31] = 0x800EB754;
                p.pc = 0x800EBB74;
                return;
            }
            0x800EB754 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EB784 } else { 0x800EB760 };
            }
            0x800EB760 => {
                p.cycles += 6;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000750));
                p.r[6] = 0u32 | 0x5A;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800EB778;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80156B8C;
                return;
            }
            0x800EB778 => {
                p.cycles += 3;
                p.w32(p.r[16].wrapping_add(0x00000750), p.r[2]);
                p.pc = 0x800EBB5C;
                return;
            }
            0x800EB784 => {
                p.cycles += 3;
                p.w8(p.r[16].wrapping_add(0x0000003B), 0u32 as u8);
                p.pc = 0x800EBB5C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800eb790(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EB790 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000498));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EB9A0 } else { 0x800EB7A0 };
                if b_taken { return; }
            }
            0x800EB7A0 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000474)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EB7C0 } else { 0x800EB7B0 };
            }
            0x800EB7B0 => {
                p.cycles += 4;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000494)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000750));
                p.r[6] = 0u32 | 0x50;
                p.pc = 0x800EB7CC;
            }
            0x800EB7C0 => {
                p.cycles += 3;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000494)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000750));
                p.r[6] = 0u32 | 0x5A;
                p.pc = 0x800EB7CC;
            }
            0x800EB7CC => {
                p.cycles += 3;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800EB7D8;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80156B8C;
                return;
            }
            0x800EB7D8 => {
                p.cycles += 7;
                p.w32(p.r[16].wrapping_add(0x00000750), p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000024)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800EB7F8 } else { 0x800EB7F4 };
            }
            0x800EB7F4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800EB7F8;
            }
            0x800EB7F8 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 113 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EBB5C } else { 0x800EB804 };
                if b_taken { return; }
            }
            0x800EB804 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000020)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800EB820 } else { 0x800EB81C };
            }
            0x800EB81C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800EB820;
            }
            0x800EB820 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 227 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800EB8D4 } else { 0x800EB82C };
                if b_taken { return; }
            }
            0x800EB82C => {
                p.cycles += 5;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000020);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800EB840;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CF0C;
                return;
            }
            0x800EB840 => {
                p.cycles += 4;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000020)) as u32;
                                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800EB85C } else { 0x800EB850 };
            }
            0x800EB850 => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x000001C6)) as u32;
                p.r[2] = p.r[2] << 16;
                p.pc = 0x800EB868;
            }
            0x800EB85C => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000576)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.pc = 0x800EB868;
            }
            0x800EB868 => {
                p.cycles += 8;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000576)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17] & 0xFF;
                p.pc = if b_taken { 0x800EB96C } else { 0x800EB888 };
                if b_taken { return; }
            }
            0x800EB888 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.r[2] = if (p.r[2] as i32) < 600 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EB8B8 } else { 0x800EB89C };
            }
            0x800EB89C => {
                p.cycles += 5;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.r[5] = p.r8(p.r[29].wrapping_add(0x00000020)) as u32;
                p.r[6] = 0u32 | 0x7;
                p.r[31] = 0x800EB8B0;
                p.r[7] = 0u32 | 0x1;
                p.pc = 0x800E5FFC;
                return;
            }
            0x800EB8B0 => {
                p.cycles += 2;
                p.r[2] = p.r[17] & 0xFF;
                p.pc = 0x800EB96C;
                return;
            }
            0x800EB8B8 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.r[2] = if (p.r[2] as i32) < 1200 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17] & 0xFF;
                p.pc = if b_taken { 0x800EB96C } else { 0x800EB8CC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800eb8cc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EB8CC => {
                p.cycles += 2;
                p.r[17] = 0u32 | 0x1;
                p.pc = 0x800EB968;
            }
            0x800EB8D4 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000020)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800EB8F0 } else { 0x800EB8EC };
            }
            0x800EB8EC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800EB8F0;
            }
            0x800EB8F0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 1821 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[17] & 0xFF;
                p.pc = if b_taken { 0x800EB96C } else { 0x800EB8FC };
            }
            0x800EB8FC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000045A)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[17] & 0xFF;
                p.pc = if b_taken { 0x800EB96C } else { 0x800EB90C };
            }
            0x800EB90C => {
                p.cycles += 2;
                p.r[31] = 0x800EB914;
                p.pc = 0x80138888;
                return;
            }
            0x800EB914 => {
                p.cycles += 19;
                p.r[3] = 0x51EB0000;
                p.r[3] = p.r[3] | 0x851F;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[4] = ((p.r[8] as i32) >> 5) as u32;
                p.r[5] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r[5] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[3] = p.r[3] << 3;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x0000058C)) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[3] = p.r[3] << 2;
                p.r[5] = p.r[2].wrapping_sub(p.r[3]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[4] = if (p.r[5] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[4] == 0u32;
                p.r[2] = p.r[17] & 0xFF;
                p.pc = if b_taken { 0x800EB96C } else { 0x800EB960 };
            }
            0x800EB960 => {
                p.cycles += 2;
                p.r[17] = 0u32 | 0x1;
                p.w8(p.r[16].wrapping_add(0x0000045A), p.r[17] as u8);
                p.pc = 0x800EB968;
            }
            0x800EB968 => {
                p.cycles += 1;
                p.r[2] = p.r[17] & 0xFF;
                p.pc = 0x800EB96C;
            }
            0x800EB96C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EBB5C } else { 0x800EB974 };
                if b_taken { return; }
            }
            0x800EB974 => {
                p.cycles += 3;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x800EB980;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x800F37B4;
                return;
            }
            0x800EB980 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EB998 } else { 0x800EB990 };
            }
            0x800EB990 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x800EBB54;
                return;
            }
            0x800EB998 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0x2;
                p.pc = 0x800EBB54;
                return;
            }
            0x800EB9A0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000459)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EBA00 } else { 0x800EB9B0 };
                if b_taken { return; }
            }
            0x800EB9B0 => {
                p.cycles += 3;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x800EB9BC;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x800F37B4;
                return;
            }
            0x800EB9BC => {
                p.cycles += 6;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000004B0));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004AC));
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x800EB9D8 } else { 0x800EB9D4 };
            }
            0x800EB9D4 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x800EB9D8;
            }
            0x800EB9D8 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800EB9E4 } else { 0x800EB9E0 };
                if b_taken { return; }
            }
            0x800EB9E0 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800EB9E4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800eb9e4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EB9E4 => {
                p.cycles += 6;
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EBA18 } else { 0x800EB9FC };
            }
            0x800EB9FC => {
                p.cycles += 1;
                p.w8(p.r[16].wrapping_add(0x00000459), p.r[2] as u8);
                p.pc = 0x800EBA00;
            }
            0x800EBA00 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000494)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.pc = 0x800EBA60;
            }
            0x800EBA18 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000498));
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x800EBA40 } else { 0x800EBA28 };
            }
            0x800EBA28 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000494)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x000000AA);
                p.pc = 0x800EBA54;
            }
            0x800EBA40 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000494)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFF56);
                p.pc = 0x800EBA54;
            }
            0x800EBA54 => {
                p.cycles += 3;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.r[31] = 0x800EBA60;
                p.r[4] = p.r[29].wrapping_add(0x00000024);
                p.pc = 0x80156ABC;
                return;
            }
            0x800EBA60 => {
                p.cycles += 10;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000730)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000028);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000750));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[5] = p.r[5].wrapping_sub(p.r[3]);
                p.r[31] = 0x800EBA88;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[5]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800EBA88 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000028));
                                let b_taken = (p.r[4] as i32) >= 0;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EBA9C } else { 0x800EBA98 };
            }
            0x800EBA98 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800EBA9C;
            }
            0x800EBA9C => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 57 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EBB40 } else { 0x800EBAA8 };
                if b_taken { return; }
            }
            0x800EBAA8 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000498));
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x800EBAF4 } else { 0x800EBAB8 };
            }
            0x800EBAB8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000459)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EBADC } else { 0x800EBAC8 };
            }
            0x800EBAC8 => {
                p.cycles += 2;
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EBB5C } else { 0x800EBAD0 };
                if b_taken { return; }
            }
            0x800EBAD0 => {
                p.cycles += 3;
                p.w8(p.r[16].wrapping_add(0x00000053), p.r[2] as u8);
                p.pc = 0x800EBB5C;
                return;
            }
            0x800EBADC => {
                p.cycles += 2;
                let b_taken = (p.r[4] as i32) <= 0;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EBB5C } else { 0x800EBAE4 };
                if b_taken { return; }
            }
            0x800EBAE4 => {
                p.cycles += 4;
                p.w8(p.r[16].wrapping_add(0x00000054), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000044), p.r[2] as u8);
                p.pc = 0x800EBB5C;
                return;
            }
            0x800EBAF4 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000498));
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x800EBB5C } else { 0x800EBB04 };
                if b_taken { return; }
            }
            0x800EBB04 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000459)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EBB28 } else { 0x800EBB14 };
                if b_taken { return; }
            }
            0x800EBB14 => {
                p.cycles += 2;
                let b_taken = (p.r[4] as i32) <= 0;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EBB5C } else { 0x800EBB1C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

