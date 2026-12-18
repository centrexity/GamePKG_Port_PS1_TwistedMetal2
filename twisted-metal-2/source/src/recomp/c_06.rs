// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800D7FB4 {
        if v_pc >= 0x800D75DC && v_pc <= 0x800D76BC { f_800d75dc(p); return; }
        if v_pc >= 0x800D76D4 && v_pc <= 0x800D77B0 { f_800d76d4(p); return; }
        if v_pc >= 0x800D77C0 && v_pc <= 0x800D78BC { f_800d77c0(p); return; }
        if v_pc >= 0x800D78C8 && v_pc <= 0x800D79D4 { f_800d78c8(p); return; }
        if v_pc >= 0x800D79E0 && v_pc <= 0x800D7AFC { f_800d79e0(p); return; }
        if v_pc >= 0x800D7B04 && v_pc <= 0x800D7BC8 { f_800d7b04(p); return; }
        if v_pc >= 0x800D7BD0 && v_pc <= 0x800D7CFC { f_800d7bd0(p); return; }
        if v_pc >= 0x800D7D08 && v_pc <= 0x800D7FA4 { f_800d7d08(p); return; }
    } else {
        if v_pc >= 0x800D7FB4 && v_pc <= 0x800D8130 { f_800d7fb4(p); return; }
        if v_pc >= 0x800D8138 && v_pc <= 0x800D82A8 { f_800d8138(p); return; }
        if v_pc >= 0x800D82BC && v_pc <= 0x800D846C { f_800d82bc(p); return; }
        if v_pc >= 0x800D8498 && v_pc <= 0x800D85CC { f_800d8498(p); return; }
        if v_pc >= 0x800D85D4 && v_pc <= 0x800D8794 { f_800d85d4(p); return; }
        if v_pc >= 0x800D87A4 && v_pc <= 0x800D8A4C { f_800d87a4(p); return; }
        if v_pc >= 0x800D8A58 && v_pc <= 0x800D8CEC { f_800d8a58(p); return; }
        if v_pc >= 0x800D8D10 && v_pc <= 0x800D8D58 { f_800d8d10(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800d75dc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D75DC => {
                p.cycles += 1;
                p.w32(p.r[16].wrapping_add(0x0000084C), p.r[2]);
                p.pc = 0x800D75E0;
            }
            0x800D75E0 => {
                p.cycles += 2;
                p.w16(p.r[16].wrapping_add(0x0000051E), 0u32 as u16);
                p.r[2] = 0u32 | 0x14;
                p.pc = 0x800D75E8;
            }
            0x800D75E8 => {
                p.cycles += 2;
                let b_taken = p.r[20] != p.r[2];
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D7368 } else { 0x800D75F0 };
                if b_taken { return; }
            }
            0x800D75F0 => {
                p.cycles += 4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x800D7600;
                p.r[7] = 0u32 | 0x1;
                p.pc = 0x800E5FFC;
                return;
            }
            0x800D7600 => {
                p.cycles += 2;
                p.pc = 0x800D7368;
                return;
            }
            0x800D7608 => {
                p.cycles += 1;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x800D760C;
            }
            0x800D760C => {
                p.cycles += 3;
                p.r[2] = if (p.r[18] as i32) < (p.r[30] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D7390 } else { 0x800D7618 };
                if b_taken { return; }
            }
            0x800D7618 => {
                p.cycles += 3;
                p.r[2] = if (p.r[21] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D77D0 } else { 0x800D7624 };
                if b_taken { return; }
            }
            0x800D7624 => {
                p.cycles += 2;
                p.r[31] = 0x800D762C;
                p.r[18] = 0u32.wrapping_add(0u32);
                p.pc = 0x801250CC;
                return;
            }
            0x800D762C => {
                p.cycles += 3;
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[7] = p.r[2].wrapping_add(0u32);
                p.r[8] = p.r[10].wrapping_add(0x00000001);
                p.pc = 0x800D7638;
            }
            0x800D7638 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[7].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800D77C0 } else { 0x800D764C };
                if b_taken { return; }
            }
            0x800D764C => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[7].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32.wrapping_sub(p.r[21]);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x800D77C0 } else { 0x800D7664 };
                if b_taken { return; }
            }
            0x800D7664 => {
                p.cycles += 10;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000008));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x0000000C));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x00000010));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x800D7690 } else { 0x800D768C };
            }
            0x800D768C => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x800D7690;
            }
            0x800D7690 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D76A0 } else { 0x800D769C };
            }
            0x800D769C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D76A0;
            }
            0x800D76A0 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800D76B0 } else { 0x800D76AC };
            }
            0x800D76AC => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800D76B0;
            }
            0x800D76B0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D76EC } else { 0x800D76BC };
                if b_taken { return; }
            }
            0x800D76BC => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D76D8 } else { 0x800D76D4 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d76d4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D76D4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D76D8;
            }
            0x800D76D8 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D7794 } else { 0x800D76E4 };
            }
            0x800D76E4 => {
                p.cycles += 2;
                p.pc = 0x800D7714;
            }
            0x800D76EC => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D7708 } else { 0x800D7704 };
            }
            0x800D7704 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D7708;
            }
            0x800D7708 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D7794 } else { 0x800D7714 };
            }
            0x800D7714 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x0000000C));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000010));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D7734 } else { 0x800D7730 };
            }
            0x800D7730 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D7734;
            }
            0x800D7734 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800D7744 } else { 0x800D7740 };
            }
            0x800D7740 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800D7744;
            }
            0x800D7744 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D7760 } else { 0x800D7750 };
            }
            0x800D7750 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000010));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800D7770;
            }
            0x800D7760 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800D7770;
            }
            0x800D7770 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D777C } else { 0x800D7778 };
            }
            0x800D7778 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D777C;
            }
            0x800D777C => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[8] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[18].wrapping_add(0x000001F4);
                p.pc = if b_taken { 0x800D7990 } else { 0x800D778C };
                if b_taken { return; }
            }
            0x800D778C => {
                p.cycles += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x800D77C4;
                return;
            }
            0x800D7794 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D77B0 } else { 0x800D77AC };
            }
            0x800D77AC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D77B0;
            }
            0x800D77B0 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[8] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[18].wrapping_add(0x000001F4);
                p.pc = if b_taken { 0x800D7990 } else { 0x800D77C0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d77c0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D77C0 => {
                p.cycles += 1;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x800D77C4;
            }
            0x800D77C4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[18] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = p.r[7].wrapping_add(0x00000014);
                p.pc = if b_taken { 0x800D7638 } else { 0x800D77D0 };
                if b_taken { return; }
            }
            0x800D77D0 => {
                p.cycles += 2;
                p.r[31] = 0x800D77D8;
                p.r[18] = 0u32.wrapping_add(0u32);
                p.pc = 0x80126454;
                return;
            }
            0x800D77D8 => {
                p.cycles += 3;
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[8] = p.r[2].wrapping_add(0u32);
                p.r[9] = p.r[10].wrapping_add(0x00000001);
                p.pc = 0x800D77E4;
            }
            0x800D77E4 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[8].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x800D797C } else { 0x800D77FC };
                if b_taken { return; }
            }
            0x800D77FC => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[8].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0u32 | 0x2;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x800D797C } else { 0x800D7814 };
                if b_taken { return; }
            }
            0x800D7814 => {
                p.cycles += 11;
                p.r[7] = p.r32(p.r[8].wrapping_add(0x00000038));
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000A8));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x800D7844 } else { 0x800D7840 };
            }
            0x800D7840 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x800D7844;
            }
            0x800D7844 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D7854 } else { 0x800D7850 };
            }
            0x800D7850 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D7854;
            }
            0x800D7854 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800D7864 } else { 0x800D7860 };
            }
            0x800D7860 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800D7864;
            }
            0x800D7864 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D78A0 } else { 0x800D7870 };
            }
            0x800D7870 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D788C } else { 0x800D7888 };
            }
            0x800D7888 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D788C;
            }
            0x800D788C => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D794C } else { 0x800D7898 };
                if b_taken { return; }
            }
            0x800D7898 => {
                p.cycles += 2;
                p.pc = 0x800D78C8;
                return;
            }
            0x800D78A0 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D78BC } else { 0x800D78B8 };
            }
            0x800D78B8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D78BC;
            }
            0x800D78BC => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D794C } else { 0x800D78C8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d78c8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D78C8 => {
                p.cycles += 8;
                p.r[6] = p.r32(p.r[8].wrapping_add(0x00000038));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D78EC } else { 0x800D78E8 };
            }
            0x800D78E8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D78EC;
            }
            0x800D78EC => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800D78FC } else { 0x800D78F8 };
            }
            0x800D78F8 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800D78FC;
            }
            0x800D78FC => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D7918 } else { 0x800D7908 };
            }
            0x800D7908 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800D7928;
            }
            0x800D7918 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800D7928;
            }
            0x800D7928 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D7934 } else { 0x800D7930 };
            }
            0x800D7930 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D7934;
            }
            0x800D7934 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[9] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[18].wrapping_add(0x00001770);
                p.pc = if b_taken { 0x800D7990 } else { 0x800D7944 };
            }
            0x800D7944 => {
                p.cycles += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x800D7980;
            }
            0x800D794C => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[8].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800D796C } else { 0x800D7968 };
            }
            0x800D7968 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800D796C;
            }
            0x800D796C => {
                p.cycles += 4;
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[9] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.r[2] = p.r[18].wrapping_add(0x00001770);
                p.pc = if b_taken { 0x800D7990 } else { 0x800D797C };
            }
            0x800D797C => {
                p.cycles += 1;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x800D7980;
            }
            0x800D7980 => {
                p.cycles += 3;
                p.r[2] = if (p.r[18] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[8] = p.r[8].wrapping_add(0x0000003C);
                p.pc = if b_taken { 0x800D77E4 } else { 0x800D798C };
                if b_taken { return; }
            }
            0x800D798C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x800D7990;
            }
            0x800D7990 => {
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
            0x800D79C4 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x800D79D4;
                p.pc = 0x800D7A28;
                return;
            }
            0x800D79D4 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = 0x800D79E0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d79e0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D79E0 => {
                p.cycles += 8;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00005B3C));
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00005B0C), p.r[5] as u16);
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D7A04 } else { 0x800D7A00 };
            }
            0x800D7A00 => {
                p.cycles += 1;
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.pc = 0x800D7A04;
            }
            0x800D7A04 => {
                p.cycles += 4;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x000003D4);
                p.pc = if b_taken { 0x800D79E0 } else { 0x800D7A14 };
                if p.cycles >= p.next_event { return; }
            }
            0x800D7A14 => {
                p.cycles += 5;
                p.w32(p.r[28].wrapping_add(0x0000008C), 0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D7A28 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x924;
                p.pc = 0x800D7A2C;
            }
            0x800D7A2C => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000014C0), 0u32);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFC4);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D7A2C } else { 0x800D7A44 };
                if p.cycles >= p.next_event { return; }
            }
            0x800D7A44 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D7A4C => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.r[19] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[7].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.r[31] = 0x800D7A84;
                p.r[4] = 0u32 | 0x28;
                p.pc = 0x800D876C;
                return;
            }
            0x800D7A84 => {
                p.cycles += 3;
                p.r[3] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[3] as i32) < 0;
                p.r[2] = p.r[3] << 4;
                p.pc = if b_taken { 0x800D7E0C } else { 0x800D7A90 };
                if b_taken { return; }
            }
            0x800D7A90 => {
                p.cycles += 9;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0x00001498);
                p.r[6] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000008));
                let b_taken = (p.r[6] as i32) >= 0;
                p.pc = if b_taken { 0x800D7AB8 } else { 0x800D7AB4 };
            }
            0x800D7AB4 => {
                p.cycles += 1;
                p.r[6] = 0u32.wrapping_sub(p.r[6]);
                p.pc = 0x800D7AB8;
            }
            0x800D7AB8 => {
                p.cycles += 2;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800D7AC4 } else { 0x800D7AC0 };
            }
            0x800D7AC0 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800D7AC4;
            }
            0x800D7AC4 => {
                p.cycles += 2;
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x800D7AD0 } else { 0x800D7ACC };
            }
            0x800D7ACC => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x800D7AD0;
            }
            0x800D7AD0 => {
                p.cycles += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[5] = p.r[2].wrapping_add(p.r[5]);
                p.pc = if b_taken { 0x800D7B04 } else { 0x800D7ADC };
                if b_taken { return; }
            }
            0x800D7ADC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D7AF0 } else { 0x800D7AEC };
            }
            0x800D7AEC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D7AF0;
            }
            0x800D7AF0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[6] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D7B68 } else { 0x800D7AFC };
                if b_taken { return; }
            }
            0x800D7AFC => {
                p.cycles += 2;
                p.pc = 0x800D7B24;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d7b04(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D7B04 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D7B18 } else { 0x800D7B14 };
            }
            0x800D7B14 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D7B18;
            }
            0x800D7B18 => {
                p.cycles += 3;
                p.r[2] = if (p.r[6] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D7B68 } else { 0x800D7B24 };
            }
            0x800D7B24 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800D7B38 } else { 0x800D7B34 };
            }
            0x800D7B34 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800D7B38;
            }
            0x800D7B38 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D7B44 } else { 0x800D7B40 };
            }
            0x800D7B40 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D7B44;
            }
            0x800D7B44 => {
                p.cycles += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800D7B5C } else { 0x800D7B50 };
            }
            0x800D7B50 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.pc = 0x800D7B6C;
            }
            0x800D7B5C => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.pc = 0x800D7B6C;
            }
            0x800D7B68 => {
                p.cycles += 1;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.pc = 0x800D7B6C;
            }
            0x800D7B6C => {
                p.cycles += 3;
                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D7B7C } else { 0x800D7B78 };
            }
            0x800D7B78 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x800D7B7C;
            }
            0x800D7B7C => {
                p.cycles += 2;
                let b_taken = (p.r[4] as i32) > 0;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800D7B88 } else { 0x800D7B84 };
            }
            0x800D7B84 => {
                p.cycles += 1;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x800D7B88;
            }
            0x800D7B88 => {
                p.cycles += 2;
                let b_taken = p.r[18] != p.r[2];
                p.pc = if b_taken { 0x800D7C80 } else { 0x800D7B90 };
                if b_taken { return; }
            }
            0x800D7B90 => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x800D7BBC } else { 0x800D7BB8 };
            }
            0x800D7BB8 => {
                p.cycles += 1;
                p.on_break(0x800D7BB8);
                return;
            }
            0x800D7BBC => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800D7BD4 } else { 0x800D7BC8 };
                if b_taken { return; }
            }
            0x800D7BC8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800D7BD4 } else { 0x800D7BD0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d7bd0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D7BD0 => {
                p.cycles += 1;
                p.on_break(0x800D7BD0);
                return;
            }
            0x800D7BD4 => {
                p.cycles += 13;
                p.r[2] = p.lo;
                                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x800D7C0C } else { 0x800D7C08 };
            }
            0x800D7C08 => {
                p.cycles += 1;
                p.on_break(0x800D7C08);
                return;
            }
            0x800D7C0C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800D7C24 } else { 0x800D7C18 };
            }
            0x800D7C18 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800D7C24 } else { 0x800D7C20 };
            }
            0x800D7C20 => {
                p.cycles += 1;
                p.on_break(0x800D7C20);
                return;
            }
            0x800D7C24 => {
                p.cycles += 13;
                p.r[2] = p.lo;
                                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x800D7C5C } else { 0x800D7C58 };
            }
            0x800D7C58 => {
                p.cycles += 1;
                p.on_break(0x800D7C58);
                return;
            }
            0x800D7C5C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800D7C74 } else { 0x800D7C68 };
            }
            0x800D7C68 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800D7C74 } else { 0x800D7C70 };
            }
            0x800D7C70 => {
                p.cycles += 1;
                p.on_break(0x800D7C70);
                return;
            }
            0x800D7C74 => {
                p.cycles += 3;
                p.r[2] = p.lo;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x800D7D84;
                return;
            }
            0x800D7C80 => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x800D7CAC } else { 0x800D7CA8 };
            }
            0x800D7CA8 => {
                p.cycles += 1;
                p.on_break(0x800D7CA8);
                return;
            }
            0x800D7CAC => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800D7CC4 } else { 0x800D7CB8 };
            }
            0x800D7CB8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800D7CC4 } else { 0x800D7CC0 };
            }
            0x800D7CC0 => {
                p.cycles += 1;
                p.on_break(0x800D7CC0);
                return;
            }
            0x800D7CC4 => {
                p.cycles += 13;
                p.r[2] = p.lo;
                                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x800D7CFC } else { 0x800D7CF8 };
            }
            0x800D7CF8 => {
                p.cycles += 1;
                p.on_break(0x800D7CF8);
                return;
            }
            0x800D7CFC => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800D7D14 } else { 0x800D7D08 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d7d08(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D7D08 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800D7D14 } else { 0x800D7D10 };
            }
            0x800D7D10 => {
                p.cycles += 1;
                p.on_break(0x800D7D10);
                return;
            }
            0x800D7D14 => {
                p.cycles += 13;
                p.r[2] = p.lo;
                                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x800D7D4C } else { 0x800D7D48 };
            }
            0x800D7D48 => {
                p.cycles += 1;
                p.on_break(0x800D7D48);
                return;
            }
            0x800D7D4C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800D7D64 } else { 0x800D7D58 };
            }
            0x800D7D58 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800D7D64 } else { 0x800D7D60 };
            }
            0x800D7D60 => {
                p.cycles += 1;
                p.on_break(0x800D7D60);
                return;
            }
            0x800D7D64 => {
                p.cycles += 6;
                p.r[2] = p.lo;
                                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = if (p.r[18] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0xC;
                p.pc = if b_taken { 0x800D7D88 } else { 0x800D7D7C };
            }
            0x800D7D7C => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0xF;
                p.pc = 0x800D7D88;
            }
            0x800D7D84 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0xC;
                p.pc = 0x800D7D88;
            }
            0x800D7D88 => {
                p.cycles += 33;
                p.w32(p.r[5].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000000));
                                p.w32(p.r[5].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                                p.w32(p.r[5].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000008));
                                p.w32(p.r[5].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.w32(p.r[5].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.w32(p.r[5].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.w32(p.r[5].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000000));
                                p.w32(p.r[5].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                                p.w32(p.r[5].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000008));
                                p.w32(p.r[5].wrapping_add(0x00000008), p.r[2]);
                p.w32(p.r[5].wrapping_add(0x00000024), p.r[18]);
                p.w8(p.r[5].wrapping_add(0x00000034), p.r[19] as u8);
                p.w32(p.r[5].wrapping_add(0x00000030), 0u32);
                p.w32(p.r[5].wrapping_add(0x0000002C), p.r[20]);
                p.w32(p.r[5].wrapping_add(0x00000038), 0u32);
                p.pc = 0x800D7E0C;
            }
            0x800D7E0C => {
                p.cycles += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D7E30 => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFA8);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[17]);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[21]);
                p.r[21] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[19]);
                p.r[19] = p.r[29].wrapping_add(0x00000028);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[20]);
                p.r[20] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[16]);
                p.pc = 0x800D7E60;
            }
            0x800D7E60 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[20]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000014C0));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800D81F8 } else { 0x800D7E78 };
                if b_taken { return; }
            }
            0x800D7E78 => {
                p.cycles += 40;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00001498);
                p.r[16] = p.r[20].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[16].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.w32(p.r[16].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000018));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[18] = 0u32 | 0x3;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.pc = 0x800D7F18;
            }
            0x800D7F18 => {
                p.cycles += 35;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[4]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000018));
                                p.op_mult(p.r[2], p.r[18]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[8] = p.lo;
                p.r[3] = ((p.r[8] as i32) >> 2) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.op_mult(p.r[2], p.r[18]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[8] = p.lo;
                p.r[3] = ((p.r[8] as i32) >> 2) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.op_mult(p.r[2], p.r[18]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[8] = p.lo;
                p.r[3] = ((p.r[8] as i32) >> 2) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                                p.r[2] = if (p.r[2] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D7FB4 } else { 0x800D7FA4 };
                if b_taken { return; }
            }
            0x800D7FA4 => {
                p.cycles += 4;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[6] = 0u32 | 0xA;
                p.pc = 0x800D7FC0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d7fb4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D7FB4 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[6] = 0u32 | 0x5;
                p.pc = 0x800D7FC0;
            }
            0x800D7FC0 => {
                p.cycles += 2;
                p.r[31] = 0x800D7FC8;
                p.r[7] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D6FD8;
                return;
            }
            0x800D7FC8 => {
                p.cycles += 6;
                p.w32(p.r[16].wrapping_add(0x00000030), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x800D7FE8 } else { 0x800D7FE0 };
            }
            0x800D7FE0 => {
                p.cycles += 2;
                p.w32(p.r[16].wrapping_add(0x00000030), 0u32);
                p.r[2] = 0u32 | 0x2;
                p.pc = 0x800D7FE8;
            }
            0x800D7FE8 => {
                p.cycles += 2;
                let b_taken = p.r[18] != p.r[2];
                p.pc = if b_taken { 0x800D80F4 } else { 0x800D7FF0 };
            }
            0x800D7FF0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D80F4 } else { 0x800D8000 };
            }
            0x800D8000 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[31] = 0x800D8014;
                p.r[7] = p.r[16].wrapping_add(0x00000030);
                p.pc = 0x80150A74;
                return;
            }
            0x800D8014 => {
                p.cycles += 8;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x800D80EC } else { 0x800D8034 };
            }
            0x800D8034 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = 0u32 | 0x29B;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x800D80EC } else { 0x800D804C };
            }
            0x800D804C => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = 0u32 | 0x29C;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x800D80EC } else { 0x800D8064 };
            }
            0x800D8064 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = 0u32 | 0xCE5;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x800D80EC } else { 0x800D807C };
            }
            0x800D807C => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 401 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D80B4 } else { 0x800D8098 };
            }
            0x800D8098 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 441 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D80EC } else { 0x800D80B4 };
            }
            0x800D80B4 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 3500 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D80F4 } else { 0x800D80D0 };
            }
            0x800D80D0 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 3510 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D80F4 } else { 0x800D80EC };
            }
            0x800D80EC => {
                p.cycles += 2;
                p.w16(p.r[17].wrapping_add(0x0000000A), 0u32 as u16);
                p.w32(p.r[16].wrapping_add(0x00000030), 0u32);
                p.pc = 0x800D80F4;
            }
            0x800D80F4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800D81EC } else { 0x800D8104 };
                if b_taken { return; }
            }
            0x800D8104 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] != p.r[2];
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D8130 } else { 0x800D8114 };
            }
            0x800D8114 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[4]);
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x800D8130;
            }
            0x800D8130 => {
                p.cycles += 2;
                p.r[31] = 0x800D8138;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111314;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d8138(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D8138 => {
                p.cycles += 2;
                p.r[31] = 0x800D8140;
                p.pc = 0x80138888;
                return;
            }
            0x800D8140 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D8154 } else { 0x800D814C };
            }
            0x800D814C => {
                p.cycles += 2;
                p.r[31] = 0x800D8154;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80112094;
                return;
            }
            0x800D8154 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[2] = 0u32 | 0x8;
                let b_taken = p.r[3] == p.r[2];
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D816C } else { 0x800D8164 };
            }
            0x800D8164 => {
                p.cycles += 2;
                p.r[31] = 0x800D816C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011270C;
                return;
            }
            0x800D816C => {
                p.cycles += 3;
                p.w32(p.r[16].wrapping_add(0x00000028), 0u32);
                p.r[31] = 0x800D8178;
                p.r[18] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80138888;
                return;
            }
            0x800D8178 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D81EC } else { 0x800D8184 };
            }
            0x800D8184 => {
                p.cycles += 2;
                let b_taken = p.r[17] != 0u32;
                p.r[2] = p.r[16].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x800D81B0 } else { 0x800D818C };
            }
            0x800D818C => {
                p.cycles += 9;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[7] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x800D81E4;
            }
            0x800D81B0 => {
                p.cycles += 13;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[6] = p.r16(p.r[17].wrapping_add(0x0000000C)) as u32;
                p.r[2] = p.r[16].wrapping_add(0x00000018);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[7] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[6] = p.r[6] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.pc = 0x800D81E4;
            }
            0x800D81E4 => {
                p.cycles += 2;
                p.r[31] = 0x800D81EC;
                p.pc = 0x800DC65C;
                return;
            }
            0x800D81EC => {
                p.cycles += 3;
                p.r[18] = p.r[18].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[18] as i32) >= 0;
                p.pc = if b_taken { 0x800D7F18 } else { 0x800D81F8 };
                if b_taken { return; }
            }
            0x800D81F8 => {
                p.cycles += 4;
                p.r[21] = p.r[21].wrapping_add(0x00000001);
                p.r[2] = if (p.r[21] as i32) < 40 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[20] = p.r[20].wrapping_add(0x0000003C);
                p.pc = if b_taken { 0x800D7E60 } else { 0x800D8208 };
                if b_taken { return; }
            }
            0x800D8208 => {
                p.cycles += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[29] = p.r[29].wrapping_add(0x00000058);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D8230 => {
                p.cycles += 19;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF68);
                p.w32(p.r[29].wrapping_add(0x00000084), p.r[21]);
                p.r[21] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000074), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000094), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000090), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000008C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000088), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000080), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000007C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000078), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[16]);
                p.r[13] = p.r32(p.r[21].wrapping_add(0x00000000));
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = p.r[29].wrapping_add(0x00000040);
                p.r[6] = p.r[29].wrapping_add(0x00000044);
                p.r[31] = 0x800D827C;
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[13]);
                p.pc = 0x80156614;
                return;
            }
            0x800D827C => {
                p.cycles += 2;
                p.r[31] = 0x800D8284;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801555FC;
                return;
            }
            0x800D8284 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800D8290;
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                p.pc = 0x80155634;
                return;
            }
            0x800D8290 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800D829C;
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[2]);
                p.pc = 0x80156694;
                return;
            }
            0x800D829C => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800D82A8;
                p.r[22] = p.r[2].wrapping_add(0u32);
                p.pc = 0x801566B0;
                return;
            }
            0x800D82A8 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000008C));
                p.r[19] = 0u32.wrapping_add(0u32);
                p.r[16] = 0u32.wrapping_add(0u32);
                let b_taken = (p.r[3] as i32) <= 0;
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[2]);
                p.pc = if b_taken { 0x800D82C8 } else { 0x800D82BC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d82bc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D82BC => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[31] = 0x800D82C8;
                p.pc = 0x800DC590;
                return;
            }
            0x800D82C8 => {
                p.cycles += 3;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[31] = 0x800D82D4;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80109D58;
                return;
            }
            0x800D82D4 => {
                p.cycles += 2;
                p.r[31] = 0x800D82DC;
                p.r[30] = 0u32.wrapping_add(0u32);
                p.pc = 0x8010A7A0;
                return;
            }
            0x800D82DC => {
                p.cycles += 3;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[31] = 0x800D82E8;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801084D8;
                return;
            }
            0x800D82E8 => {
                p.cycles += 4;
                p.r[13] = 0x2AAA0000;
                p.r[13] = p.r[13] | 0xAAAB;
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[13]);
                p.r[23] = 0u32.wrapping_add(0u32);
                p.pc = 0x800D82F8;
            }
            0x800D82F8 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[23]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000014C0));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x800D8708 } else { 0x800D8310 };
                if b_taken { return; }
            }
            0x800D8310 => {
                p.cycles += 20;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00001498);
                p.r[17] = p.r[23].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[22].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[22].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[22].wrapping_add(0x00000008));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[6] = p.r[29].wrapping_add(0x00000020);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[31] = 0x800D8360;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x80153FE4;
                return;
            }
            0x800D8360 => {
                p.cycles += 18;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[3] = p.r32(p.r[22].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[3] = p.r32(p.r[22].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000014));
                p.r[3] = p.r32(p.r[22].wrapping_add(0x00000008));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = p.r[29].wrapping_add(0x00000030);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[31] = 0x800D83A8;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x80153FE4;
                return;
            }
            0x800D83A8 => {
                p.cycles += 4;
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000038));
                let b_taken = (p.r[18] as i32) <= 0;
                p.pc = if b_taken { 0x800D8708 } else { 0x800D83B8 };
                if b_taken { return; }
            }
            0x800D83B8 => {
                p.cycles += 2;
                let b_taken = (p.r[20] as i32) <= 0;
                p.pc = if b_taken { 0x800D8708 } else { 0x800D83C0 };
                if b_taken { return; }
            }
            0x800D83C0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000034)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D8404 } else { 0x800D83D0 };
            }
            0x800D83D0 => {
                p.cycles += 7;
                p.r[19] = p.r32(p.r[21].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[21].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[21].wrapping_add(0x0000000C));
                p.r[3] = p.r[3].wrapping_add(0x00000050);
                p.r[2] = if p.r[3] < p.r[2] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x4;
                p.pc = if b_taken { 0x800D8708 } else { 0x800D83EC };
                if b_taken { return; }
            }
            0x800D83EC => {
                p.cycles += 6;
                p.w32(p.r[21].wrapping_add(0x00000008), p.r[3]);
                p.w8(p.r[19].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x50;
                p.w8(p.r[19].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = if (p.r[18] as i32) < 32001 { 1 } else { 0 };
                p.pc = 0x800D8440;
            }
            0x800D8404 => {
                p.cycles += 7;
                p.r[16] = p.r32(p.r[21].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[21].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[21].wrapping_add(0x0000000C));
                p.r[3] = p.r[3].wrapping_add(0x00000070);
                p.r[2] = if p.r[3] < p.r[2] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D8708 } else { 0x800D8420 };
                if b_taken { return; }
            }
            0x800D8420 => {
                p.cycles += 3;
                p.w32(p.r[21].wrapping_add(0x00000008), p.r[3]);
                p.r[31] = 0x800D842C;
                p.pc = 0x80144CCC;
                return;
            }
            0x800D842C => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000007)) as u32;
                                p.r[2] = p.r[2] & 0xFD;
                p.w8(p.r[16].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = if (p.r[18] as i32) < 32001 { 1 } else { 0 };
                p.pc = 0x800D8440;
            }
            0x800D8440 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D8708 } else { 0x800D8448 };
                if b_taken { return; }
            }
            0x800D8448 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[5] = p.r[2] & 0x1F;
                let b_taken = (p.r[3] as i32) <= 0;
                p.r[4] = p.r[5].wrapping_add(0x000000DF);
                p.pc = if b_taken { 0x800D8718 } else { 0x800D845C };
                if b_taken { return; }
            }
            0x800D845C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000034)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = ((p.r[4] as i32) >> 1) as u32;
                p.pc = if b_taken { 0x800D8498 } else { 0x800D846C };
                if b_taken { return; }
            }
            0x800D846C => {
                p.cycles += 11;
                p.r[2] = ((p.r[4] as i32) >> 2) as u32;
                p.w8(p.r[19].wrapping_add(0x00000004), p.r[4] as u8);
                p.w8(p.r[19].wrapping_add(0x00000005), p.r[4] as u8);
                p.r[4] = p.r[5].wrapping_add(0x000000A3);
                p.w8(p.r[19].wrapping_add(0x00000006), p.r[2] as u8);
                p.r[2] = ((p.r[4] as i32) >> 1) as u32;
                p.w8(p.r[19].wrapping_add(0x0000000C), p.r[4] as u8);
                p.w8(p.r[19].wrapping_add(0x0000000D), p.r[2] as u8);
                p.w8(p.r[19].wrapping_add(0x0000000E), 0u32 as u8);
                p.pc = 0x800D84BC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d8498(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D8498 => {
                p.cycles += 9;
                p.w8(p.r[16].wrapping_add(0x00000004), p.r[4] as u8);
                p.w8(p.r[16].wrapping_add(0x00000005), p.r[4] as u8);
                p.w8(p.r[16].wrapping_add(0x00000006), p.r[4] as u8);
                p.w8(p.r[16].wrapping_add(0x0000000C), p.r[4] as u8);
                p.w8(p.r[16].wrapping_add(0x0000000D), p.r[4] as u8);
                p.w8(p.r[16].wrapping_add(0x0000000E), p.r[4] as u8);
                p.w8(p.r[16].wrapping_add(0x00000014), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000015), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000016), p.r[4] as u8);
                p.pc = 0x800D84BC;
            }
            0x800D84BC => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[13] = p.r32(p.r[29].wrapping_add(0x00000050));
                                p.op_mult(p.r[2], p.r[13]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[18]);
                let b_taken = p.r[18] != 0u32;
                p.pc = if b_taken { 0x800D84E8 } else { 0x800D84E4 };
            }
            0x800D84E4 => {
                p.cycles += 1;
                p.on_break(0x800D84E4);
                return;
            }
            0x800D84E8 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[18] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800D8500 } else { 0x800D84F4 };
            }
            0x800D84F4 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800D8500 } else { 0x800D84FC };
            }
            0x800D84FC => {
                p.cycles += 1;
                p.on_break(0x800D84FC);
                return;
            }
            0x800D8500 => {
                p.cycles += 11;
                p.r[6] = p.lo;
                p.r[13] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.op_mult(p.r[2], p.r[13]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[18]);
                let b_taken = p.r[18] != 0u32;
                p.pc = if b_taken { 0x800D8530 } else { 0x800D852C };
            }
            0x800D852C => {
                p.cycles += 1;
                p.on_break(0x800D852C);
                return;
            }
            0x800D8530 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[18] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800D8548 } else { 0x800D853C };
            }
            0x800D853C => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800D8548 } else { 0x800D8544 };
            }
            0x800D8544 => {
                p.cycles += 1;
                p.on_break(0x800D8544);
                return;
            }
            0x800D8548 => {
                p.cycles += 11;
                p.r[5] = p.lo;
                p.r[13] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                                p.op_mult(p.r[2], p.r[13]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[20]);
                let b_taken = p.r[20] != 0u32;
                p.pc = if b_taken { 0x800D8578 } else { 0x800D8574 };
            }
            0x800D8574 => {
                p.cycles += 1;
                p.on_break(0x800D8574);
                return;
            }
            0x800D8578 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[20] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800D8590 } else { 0x800D8584 };
            }
            0x800D8584 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800D8590 } else { 0x800D858C };
            }
            0x800D858C => {
                p.cycles += 1;
                p.on_break(0x800D858C);
                return;
            }
            0x800D8590 => {
                p.cycles += 11;
                p.r[4] = p.lo;
                p.r[13] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000034));
                                p.op_mult(p.r[2], p.r[13]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[20]);
                let b_taken = p.r[20] != 0u32;
                p.pc = if b_taken { 0x800D85C0 } else { 0x800D85BC };
            }
            0x800D85BC => {
                p.cycles += 1;
                p.on_break(0x800D85BC);
                return;
            }
            0x800D85C0 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[20] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800D85D8 } else { 0x800D85CC };
                if b_taken { return; }
            }
            0x800D85CC => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800D85D8 } else { 0x800D85D4 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d85d4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D85D4 => {
                p.cycles += 1;
                p.on_break(0x800D85D4);
                return;
            }
            0x800D85D8 => {
                p.cycles += 11;
                p.r[3] = p.lo;
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[10] = p.r[6].wrapping_add(p.r[7]);
                p.r[2] = p.r[7] << 1;
                p.r[6] = 0u32.wrapping_sub(p.r[2]);
                p.r[2] = if (p.r[6] as i32) < (p.r[10] as i32) { 1 } else { 0 };
                p.r[12] = p.r[5].wrapping_add(p.r[8]);
                p.r[9] = p.r[4].wrapping_add(p.r[7]);
                let b_taken = p.r[2] == 0u32;
                p.r[11] = p.r[3].wrapping_add(p.r[8]);
                p.pc = if b_taken { 0x800D8708 } else { 0x800D8604 };
            }
            0x800D8604 => {
                p.cycles += 4;
                p.r[5] = p.r[7] << 2;
                p.r[2] = if (p.r[10] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[8] << 1;
                p.pc = if b_taken { 0x800D8708 } else { 0x800D8614 };
            }
            0x800D8614 => {
                p.cycles += 4;
                p.r[4] = 0u32.wrapping_sub(p.r[2]);
                p.r[2] = if (p.r[4] as i32) < (p.r[12] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[8] << 2;
                p.pc = if b_taken { 0x800D8708 } else { 0x800D8624 };
            }
            0x800D8624 => {
                p.cycles += 3;
                p.r[2] = if (p.r[12] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[6] as i32) < (p.r[9] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x800D8708 } else { 0x800D8630 };
            }
            0x800D8630 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[9] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x800D8708 } else { 0x800D8638 };
            }
            0x800D8638 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[4] as i32) < (p.r[11] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x800D8708 } else { 0x800D8640 };
            }
            0x800D8640 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[11] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x800D8708 } else { 0x800D8648 };
            }
            0x800D8648 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D8708 } else { 0x800D8650 };
            }
            0x800D8650 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000034)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[12].wrapping_sub(p.r[11]);
                p.pc = if b_taken { 0x800D8688 } else { 0x800D8660 };
            }
            0x800D8660 => {
                p.cycles += 10;
                p.r[13] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[4] = ((p.r[18] as i32) >> 3) as u32;
                p.r[4] = p.r[4] << 2;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.w16(p.r[19].wrapping_add(0x00000008), p.r[10] as u16);
                p.w16(p.r[19].wrapping_add(0x0000000A), p.r[12] as u16);
                p.w16(p.r[19].wrapping_add(0x00000010), p.r[9] as u16);
                p.w16(p.r[19].wrapping_add(0x00000012), p.r[11] as u16);
                p.r[4] = p.r[13].wrapping_add(p.r[4]);
                p.pc = 0x800D8700;
            }
            0x800D8688 => {
                p.cycles += 30;
                p.r[13] = p.r32(p.r[29].wrapping_add(0x00000068));
                                p.op_mult(p.r[3], p.r[13]);
                p.r[13] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[4] = ((p.r[18] as i32) >> 3) as u32;
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[13].wrapping_add(p.r[4]);
                p.r[13] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[8] = p.hi;
                p.r[6] = p.r[10].wrapping_sub(p.r[9]);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.op_mult(p.r[6], p.r[13]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.w16(p.r[16].wrapping_add(0x00000018), p.r[9] as u16);
                p.w16(p.r[16].wrapping_add(0x0000001A), p.r[11] as u16);
                p.r[2] = ((p.r[8] as i32) >> 1) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[3] = p.r[10].wrapping_sub(p.r[2]);
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[6] = ((p.r[6] as i32) >> 31) as u32;
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[3] as u16);
                p.w16(p.r[16].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[7] = p.hi;
                p.r[3] = ((p.r[7] as i32) >> 1) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                p.r[2] = p.r[12].wrapping_add(p.r[3]);
                p.r[3] = p.r[12].wrapping_sub(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x00000012), p.r[3] as u16);
                p.pc = 0x800D8700;
            }
            0x800D8700 => {
                p.cycles += 2;
                p.r[31] = 0x800D8708;
                p.pc = 0x80144BA0;
                return;
            }
            0x800D8708 => {
                p.cycles += 4;
                p.r[30] = p.r[30].wrapping_add(0x00000001);
                p.r[2] = if (p.r[30] as i32) < 40 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[23] = p.r[23].wrapping_add(0x0000003C);
                p.pc = if b_taken { 0x800D82F8 } else { 0x800D8718 };
                if b_taken { return; }
            }
            0x800D8718 => {
                p.cycles += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000094));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000090));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000008C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000088));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000084));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000080));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000007C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000074));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000070));
                p.r[29] = p.r[29].wrapping_add(0x00000098);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D874C => {
                p.cycles += 8;
                p.r[2] = p.r[4] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000014C0), 0u32);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D876C => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                let b_taken = (p.r[4] as i32) <= 0;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800D87A4 } else { 0x800D8778 };
                if b_taken { return; }
            }
            0x800D8778 => {
                p.cycles += 1;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800D877C;
            }
            0x800D877C => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000014C0));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D87A8 } else { 0x800D8794 };
                if b_taken { return; }
            }
            0x800D8794 => {
                p.cycles += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x0000003C);
                p.pc = if b_taken { 0x800D877C } else { 0x800D87A4 };
                if !b_taken { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d87a4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D87A4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D87A8;
            }
            0x800D87A8 => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D87B4 => {
                p.cycles += 8;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000064));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000064), p.r[2]);
                p.r[31] = 0x800D87D4;
                p.pc = 0x800D7E30;
                return;
            }
            0x800D87D4 => {
                p.cycles += 2;
                p.r[31] = 0x800D87DC;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011CB50;
                return;
            }
            0x800D87DC => {
                p.cycles += 5;
                p.w32(p.r[28].wrapping_add(0x00000530), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D87F0 => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[5] = 0u32 | 0x80;
                p.r[6] = 0x801A0000;
                p.r[6] = p.r[6].wrapping_add(0x00005C54);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x800D8820;
            }
            0x800D8820 => {
                p.cycles += 2;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[3] = p.r[6].wrapping_add(0u32);
                p.pc = 0x800D8828;
            }
            0x800D8828 => {
                p.cycles += 48;
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] & 0x80;
                p.r[2] = p.r[2] | 0x4;
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] & 0x7F;
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = 0u32 | 0x9;
                p.w8(p.r[3].wrapping_add(0x00000001), p.r[7] as u8);
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x2;
                p.w16(p.r[3].wrapping_add(0x00000004), 0u32 as u16);
                p.w16(p.r[3].wrapping_add(0x00000006), p.r[7] as u16);
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3;
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x0000000C)) as u32;
                                p.r[2] = p.r[2] & 0x80;
                p.w8(p.r[3].wrapping_add(0x0000000C), p.r[2] as u8);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2] & 0xF8;
                p.r[2] = p.r[2] | 0x4;
                p.w8(p.r[3].wrapping_add(0x0000000E), p.r[2] as u8);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2] & 0xC7;
                p.w8(p.r[3].wrapping_add(0x0000000E), p.r[2] as u8);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2] & 0x3F;
                p.r[2] = p.r[2] | 0x80;
                p.w8(p.r[3].wrapping_add(0x0000000E), p.r[2] as u8);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x0000000F)) as u32;
                                p.r[2] = p.r[2] & 0xF0;
                p.w8(p.r[3].wrapping_add(0x0000000F), p.r[2] as u8);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x0000000F)) as u32;
                                p.r[2] = p.r[2] & 0x8F;
                p.r[2] = p.r[2] | 0x10;
                p.w8(p.r[3].wrapping_add(0x0000000F), p.r[2] as u8);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x0000000F)) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.pc = 0x800D88E8;
            }
            0x800D88E8 => {
                p.cycles += 10;
                p.r[2] = p.r[2] & 0x7F;
                p.w8(p.r[3].wrapping_add(0x0000000F), p.r[2] as u8);
                p.r[2] = 0u32 | 0x2E;
                p.w8(p.r[3].wrapping_add(0x00000010), p.r[5] as u8);
                p.w8(p.r[3].wrapping_add(0x00000011), p.r[5] as u8);
                p.w8(p.r[3].wrapping_add(0x00000012), p.r[5] as u8);
                p.w8(p.r[3].wrapping_add(0x00000013), p.r[2] as u8);
                p.r[2] = if (p.r[4] as i32) < 18 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000024);
                p.pc = if b_taken { 0x800D8828 } else { 0x800D8910 };
                if p.cycles >= p.next_event { return; }
            }
            0x800D8910 => {
                p.cycles += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[6].wrapping_add(0x000003D4);
                p.pc = if b_taken { 0x800D8820 } else { 0x800D8920 };
                if p.cycles >= p.next_event { return; }
            }
            0x800D8920 => {
                p.cycles += 7;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.r[20] = 0x801A0000;
                p.r[20] = p.r[20].wrapping_add(0x00005B08);
                p.r[19] = p.r[20].wrapping_add(0x0000014C);
                p.r[16] = p.r[20].wrapping_add(0u32);
                p.r[18] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r[20].wrapping_add(0x00000048);
                p.pc = 0x800D893C;
            }
            0x800D893C => {
                p.cycles += 47;
                p.r[2] = p.r[18].wrapping_add(p.r[2]);
                p.w8(p.r[16].wrapping_add(0x000000F4), 0u32 as u8);
                p.w16(p.r[16].wrapping_add(0x000000F6), 0u32 as u16);
                p.w32(p.r[16].wrapping_add(0x000000F8), p.r[2]);
                p.r[2] = 0u32 | 0x12;
                p.w32(p.r[16].wrapping_add(0x000000FC), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000100), p.r[19]);
                p.w32(p.r[16].wrapping_add(0x00000104), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w16(p.r[16].wrapping_add(0x0000010A), p.r[2] as u16);
                p.w32(p.r[16].wrapping_add(0x0000010C), 0u32);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000010E)) as u32;
                                p.r[2] = p.r[2] & 0xFE;
                p.w8(p.r[16].wrapping_add(0x0000010E), p.r[2] as u8);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000010C)) as u32;
                                p.r[2] = p.r[2] & 0xE000;
                p.w16(p.r[16].wrapping_add(0x0000010C), p.r[2] as u16);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000010E)) as u32;
                                p.r[2] = p.r[2] & 0xFD;
                p.w8(p.r[16].wrapping_add(0x0000010E), p.r[2] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000010E)) as u32;
                                p.r[2] = p.r[2] & 0xFB;
                p.w8(p.r[16].wrapping_add(0x0000010E), p.r[2] as u8);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000010E)) as u32;
                                p.r[2] = p.r[2] & 0x8007;
                p.w16(p.r[16].wrapping_add(0x0000010E), p.r[2] as u16);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000010F)) as u32;
                                p.r[2] = p.r[2] & 0x7F;
                p.w8(p.r[16].wrapping_add(0x0000010F), p.r[2] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000010D)) as u32;
                                p.r[2] = p.r[2] | 0x20;
                p.w8(p.r[16].wrapping_add(0x0000010D), p.r[2] as u8);
                p.r[2] = 0u32 | 0x7FFF;
                p.w16(p.r[16].wrapping_add(0x00000108), 0u32 as u16);
                p.w32(p.r[16].wrapping_add(0x00000110), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000114), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000118), 0u32);
                p.w32(p.r[16].wrapping_add(0x0000011C), p.r[2]);
                p.r[31] = 0x800D89F8;
                p.pc = 0x8014952C;
                return;
            }
            0x800D89F8 => {
                p.cycles += 21;
                p.w32(p.r[16].wrapping_add(0x000000F0), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000F0));
                p.r[2] = p.r[16].wrapping_add(0x000000F4);
                p.w32(p.r[3].wrapping_add(0x0000011C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000F0));
                                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000F0));
                                p.w32(p.r[2].wrapping_add(0x000000A8), 0u32);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000F0));
                                p.w32(p.r[2].wrapping_add(0x000000AC), 0u32);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000F0));
                p.r[19] = p.r[19].wrapping_add(0x000003D4);
                p.w32(p.r[2].wrapping_add(0x000000B0), 0u32);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x000000F0));
                p.r[18] = p.r[18].wrapping_add(0x000003D4);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[31] = 0x800D8A4C;
                p.r[16] = p.r[16].wrapping_add(0x000003D4);
                p.pc = 0x80149444;
                return;
            }
            0x800D8A4C => {
                p.cycles += 3;
                p.r[2] = if (p.r[17] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[20].wrapping_add(0x00000048);
                p.pc = if b_taken { 0x800D893C } else { 0x800D8A58 };
                if !b_taken { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d8a58(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D8A58 => {
                p.cycles += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D8A7C => {
                p.cycles += 3;
                p.r[2] = if p.r[4] < 0x00000010 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 4;
                p.pc = if b_taken { 0x800D8ACC } else { 0x800D8A88 };
            }
            0x800D8A88 => {
                p.cycles += 10;
                p.r[8] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x801A0000;
                p.r[3] = p.r[3].wrapping_add(0x00005C54);
                p.r[3] = p.r[2].wrapping_add(p.r[3]);
                p.pc = 0x800D8AB0;
            }
            0x800D8AB0 => {
                p.cycles += 7;
                p.w8(p.r[3].wrapping_add(0x00000010), p.r[5] as u8);
                p.w8(p.r[3].wrapping_add(0x00000011), p.r[6] as u8);
                p.w8(p.r[3].wrapping_add(0x00000012), p.r[7] as u8);
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[2] = if (p.r[8] as i32) < 18 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000024);
                p.pc = if b_taken { 0x800D8AB0 } else { 0x800D8ACC };
                if p.cycles >= p.next_event { return; }
            }
            0x800D8ACC => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D8AD4 => {
                p.cycles += 25;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB8);
                p.r[2] = p.r[4] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x801A0000;
                p.r[3] = p.r[3].wrapping_add(0x00005B08);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                p.r[16] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[31]);
                p.r[3] = p.r8(p.r[16].wrapping_add(0x00000044)) as u32;
                                p.r[3] = p.r[3] << 24;
                p.r[3] = ((p.r[3] as i32) >> 24) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000104), p.r[2]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000044)) as u32;
                                p.r[2] = p.r[2] << 24;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800D8BA8 } else { 0x800D8B38 };
            }
            0x800D8B38 => {
                p.cycles += 5;
                p.r[9] = 0u32 | 0x1;
                p.r[8] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x48;
                p.r[6] = 0u32 | 0x24;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800D8B4C;
            }
            0x800D8B4C => {
                p.cycles += 23;
                p.r[3] = p.r[16].wrapping_add(p.r[7]);
                p.r[7] = p.r[7].wrapping_add(0x0000006C);
                p.r[2] = p.r[16].wrapping_add(p.r[6]);
                p.w16(p.r[4].wrapping_add(0x00000154), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000156), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000150), p.r[9] as u16);
                p.w16(p.r[4].wrapping_add(0x00000152), p.r[9] as u16);
                p.w16(p.r[2].wrapping_add(0x00000154), p.r[9] as u16);
                p.w16(p.r[2].wrapping_add(0x00000156), p.r[9] as u16);
                p.w16(p.r[2].wrapping_add(0x00000150), p.r[8] as u16);
                p.w16(p.r[2].wrapping_add(0x00000152), p.r[8] as u16);
                p.w16(p.r[3].wrapping_add(0x00000154), p.r[8] as u16);
                p.w16(p.r[3].wrapping_add(0x00000156), p.r[8] as u16);
                p.w16(p.r[3].wrapping_add(0x00000150), 0u32 as u16);
                p.w16(p.r[3].wrapping_add(0x00000152), 0u32 as u16);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000044)) as u32;
                p.r[6] = p.r[6].wrapping_add(0x0000006C);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[5] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x0000006C);
                p.pc = if b_taken { 0x800D8B4C } else { 0x800D8BA8 };
                if p.cycles >= p.next_event { return; }
            }
            0x800D8BA8 => {
                p.cycles += 9;
                p.r[2] = 0u32.wrapping_add(0xFFFFFF38);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = p.r[29].wrapping_add(0x00000020);
                p.r[31] = 0x800D8BCC;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.pc = 0x80154118;
                return;
            }
            0x800D8BCC => {
                p.cycles += 22;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000F0));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000F0));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                                p.w32(p.r[3].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000F0));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000B0));
                                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000044)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800D8CCC } else { 0x800D8C24 };
            }
            0x800D8C24 => {
                p.cycles += 1;
                p.r[4] = p.r[5] << 1;
                p.pc = 0x800D8C28;
            }
            0x800D8C28 => {
                p.cycles += 41;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.r[3] = p.r[4] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[16]);
                p.w16(p.r[3].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.w16(p.r[3].wrapping_add(0x0000004A), p.r[2] as u16);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.w16(p.r[3].wrapping_add(0x0000004C), p.r[2] as u16);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[3] = p.r[4] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[16]);
                p.w16(p.r[3].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.w16(p.r[3].wrapping_add(0x0000004A), p.r[2] as u16);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.w16(p.r[3].wrapping_add(0x0000004C), p.r[2] as u16);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[4] = p.r[4] << 3;
                p.r[4] = p.r[4].wrapping_add(p.r[16]);
                p.w16(p.r[4].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.w16(p.r[4].wrapping_add(0x0000004A), p.r[2] as u16);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.w16(p.r[4].wrapping_add(0x0000004C), p.r[2] as u16);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000044)) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[5] << 1;
                p.pc = if b_taken { 0x800D8C28 } else { 0x800D8CCC };
                if p.cycles >= p.next_event { return; }
            }
            0x800D8CCC => {
                p.cycles += 8;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000F0));
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[29] = p.r[29].wrapping_add(0x00000048);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D8CEC => {
                p.cycles += 9;
                p.r[7] = p.r[4].wrapping_add(0u32);
                p.r[2] = p.r8(p.r[7].wrapping_add(0x00000040)) as u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.r[3] = p.r8(p.r[7].wrapping_add(0x00000044)) as u32;
                p.r[9] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r[2] << 24;
                p.r[3] = p.r[3] << 24;
                let b_taken = (p.r[3] as i32) <= 0;
                p.r[8] = ((p.r[2] as i32) >> 24) as u32;
                p.pc = if b_taken { 0x800D90B4 } else { 0x800D8D10 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d8d10(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D8D10 => {
                p.cycles += 11;
                p.r[2] = p.r8(p.r[7].wrapping_add(0x00000044)) as u32;
                p.r[5] = p.r[9] << 3;
                p.r[3] = p.r8(p.r[7].wrapping_add(0x00000044)) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 25) as u32;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 24;
                p.r[3] = ((p.r[3] as i32) >> 24) as u32;
                p.op_div(p.r[5], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800D8D40 } else { 0x800D8D3C };
            }
            0x800D8D3C => {
                p.cycles += 1;
                p.on_break(0x800D8D3C);
                return;
            }
            0x800D8D40 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800D8D58 } else { 0x800D8D4C };
            }
            0x800D8D4C => {
                p.cycles += 2;
                let b_taken = p.r[5] != p.r[1];
                p.pc = if b_taken { 0x800D8D58 } else { 0x800D8D54 };
            }
            0x800D8D54 => {
                p.cycles += 1;
                p.on_break(0x800D8D54);
                return;
            }
            0x800D8D58 => {
                p.cycles += 48;
                p.r[5] = p.lo;
                p.r[6] = p.r[8] << 1;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                p.r[6] = p.r[6].wrapping_add(p.r[8]);
                p.r[4] = p.r[6] << 3;
                p.r[5] = p.r[5] << 3;
                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[4] = p.r[4].wrapping_add(p.r[6]);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[7].wrapping_add(p.r[4]);
                p.w8(p.r[4].wrapping_add(0x00000164), p.r[2] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[4].wrapping_add(0x00000165), p.r[2] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000002)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[4].wrapping_add(0x00000160), p.r[3] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[4].wrapping_add(0x00000161), p.r[2] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.w8(p.r[4].wrapping_add(0x0000016C), p.r[2] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000003)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[4].wrapping_add(0x0000016D), p.r[3] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000534));
                                p.pc = 0x800D8E18;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

