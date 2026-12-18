// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80110C80 {
        if v_pc >= 0x80110088 && v_pc <= 0x80110178 { f_80110088(p); return; }
        if v_pc >= 0x80110184 && v_pc <= 0x801103F8 { f_80110184(p); return; }
        if v_pc >= 0x80110404 && v_pc <= 0x8011052C { f_80110404(p); return; }
        if v_pc >= 0x80110530 && v_pc <= 0x8011068C { f_80110530(p); return; }
        if v_pc >= 0x80110698 && v_pc <= 0x801107B0 { f_80110698(p); return; }
        if v_pc >= 0x801107BC && v_pc <= 0x801108B4 { f_801107bc(p); return; }
        if v_pc >= 0x801108B8 && v_pc <= 0x80110B14 { f_801108b8(p); return; }
        if v_pc >= 0x80110B20 && v_pc <= 0x80110C74 { f_80110b20(p); return; }
    } else {
        if v_pc >= 0x80110C80 && v_pc <= 0x80110E14 { f_80110c80(p); return; }
        if v_pc >= 0x80110E3C && v_pc <= 0x80110F9C { f_80110e3c(p); return; }
        if v_pc >= 0x80110FD0 && v_pc <= 0x801111DC { f_80110fd0(p); return; }
        if v_pc >= 0x801111E8 && v_pc <= 0x80111454 { f_801111e8(p); return; }
        if v_pc >= 0x80111464 && v_pc <= 0x80111580 { f_80111464(p); return; }
        if v_pc >= 0x80111588 && v_pc <= 0x80111690 { f_80111588(p); return; }
        if v_pc >= 0x80111694 && v_pc <= 0x801117EC { f_80111694(p); return; }
        if v_pc >= 0x801117F4 && v_pc <= 0x801118F8 { f_801117f4(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_80110088(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80110088 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80110148 } else { 0x80110094 };
            }
            0x80110094 => {
                p.cycles += 2;
                p.pc = 0x801100C4;
            }
            0x8011009C => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000740));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000700));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x801100B8 } else { 0x801100B4 };
            }
            0x801100B4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x801100B8;
            }
            0x801100B8 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80110148 } else { 0x801100C4 };
            }
            0x801100C4 => {
                p.cycles += 8;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x00000550));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000740));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000744));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x801100E8 } else { 0x801100E4 };
            }
            0x801100E4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x801100E8;
            }
            0x801100E8 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x801100F8 } else { 0x801100F4 };
            }
            0x801100F4 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x801100F8;
            }
            0x801100F8 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80110114 } else { 0x80110104 };
            }
            0x80110104 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000744));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x80110124;
            }
            0x80110114 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000740));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x80110124;
            }
            0x80110124 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80110130 } else { 0x8011012C };
            }
            0x8011012C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80110130;
            }
            0x80110130 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 500 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801101C8 } else { 0x80110140 };
                if b_taken { return; }
            }
            0x80110140 => {
                p.cycles += 2;
                p.pc = 0x80110178;
            }
            0x80110148 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000550));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000073C));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x80110168 } else { 0x80110164 };
            }
            0x80110164 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x80110168;
            }
            0x80110168 => {
                p.cycles += 4;
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[3] = if (p.r[3] as i32) < 500 { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x801101C8 } else { 0x80110178 };
                if b_taken { return; }
            }
            0x80110178 => {
                p.cycles += 3;
                p.w16(p.r[28].wrapping_add(0x0000017E), 0u32 as u16);
                p.r[31] = 0x80110184;
                p.pc = 0x80138888;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80110184(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80110184 => {
                p.cycles += 17;
                p.r[3] = 0xC86A0000;
                p.r[3] = p.r[3] | 0x7891;
                p.op_mult(p.r[2], p.r[3]);
                p.r[4] = 0u32 | 0x42;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[3] = 0u32 | 0x1;
                p.w16(p.r[28].wrapping_add(0x00000548), p.r[3] as u16);
                p.r[9] = p.hi;
                p.r[3] = p.r[9].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 8) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3].wrapping_add(0x00000064);
                p.w16(p.r[28].wrapping_add(0x00000544), p.r[3] as u16);
                p.r[31] = 0x801101C8;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x801101C8 => {
                p.cycles += 4;
                p.r[2] = (p.r16(p.r[28].wrapping_add(0x00000548)) as i16 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0x0000076C);
                p.pc = if b_taken { 0x8011030C } else { 0x801101D8 };
            }
            0x801101D8 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000054C));
                p.r[5] = p.r[29].wrapping_add(0x00000028);
                p.r[6] = p.r[29].wrapping_add(0x00000038);
                p.w32(p.r[29].wrapping_add(0x00000028), 0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), 0u32);
                p.r[31] = 0x801101F4;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.pc = 0x80153FE4;
                return;
            }
            0x801101F4 => {
                p.cycles += 18;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000073C));
                                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[5]);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000740));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000744));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000056C));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.r[4] = p.r32(p.r[4].wrapping_add(0x000000A8));
                p.r[31] = 0x8011023C;
                p.r[6] = 0u32 | 0x28;
                p.pc = 0x80156C70;
                return;
            }
            0x8011023C => {
                p.cycles += 7;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000056C));
                                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[2]);
                p.r[4] = p.r32(p.r[3].wrapping_add(0x000000AC));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[31] = 0x80110258;
                p.r[6] = 0u32 | 0x28;
                p.pc = 0x80156C70;
                return;
            }
            0x80110258 => {
                p.cycles += 7;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000056C));
                                p.w32(p.r[3].wrapping_add(0x000000AC), p.r[2]);
                p.r[4] = p.r32(p.r[3].wrapping_add(0x000000B0));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[31] = 0x80110274;
                p.r[6] = 0u32 | 0x28;
                p.pc = 0x80156C70;
                return;
            }
            0x80110274 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x0000056C));
                                p.w32(p.r[6].wrapping_add(0x000000B0), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000079)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80110760 } else { 0x80110290 };
                if b_taken { return; }
            }
            0x80110290 => {
                p.cycles += 12;
                p.r[2] = p.r16(p.r[6].wrapping_add(0x000000A2)) as u32;
                p.r[3] = p.r16(p.r[28].wrapping_add(0x00000182)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[6].wrapping_add(0x000000A2), p.r[2] as u16);
                p.r[2] = p.r16(p.r[6].wrapping_add(0x000000A2)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 683 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFF9C);
                p.pc = if b_taken { 0x801102C4 } else { 0x801102C0 };
            }
            0x801102C0 => {
                p.cycles += 1;
                p.w16(p.r[28].wrapping_add(0x00000182), p.r[2] as u16);
                p.pc = 0x801102C4;
            }
            0x801102C4 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[6].wrapping_add(0x000000A2)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < -682 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x64;
                p.pc = if b_taken { 0x801102E4 } else { 0x801102E0 };
            }
            0x801102E0 => {
                p.cycles += 1;
                p.w16(p.r[28].wrapping_add(0x00000182), p.r[2] as u16);
                p.pc = 0x801102E4;
            }
            0x801102E4 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[6].wrapping_add(0x000000A4)) as u32;
                p.r[3] = p.r16(p.r[28].wrapping_add(0x00000180)) as u32;
                p.r[4] = p.r[6].wrapping_add(0x000000A0);
                p.r[5] = p.r[6].wrapping_add(0x00000080);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[6].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[31] = 0x80110304;
                p.pc = 0x801409D4;
                return;
            }
            0x80110304 => {
                p.cycles += 2;
                p.pc = 0x80110760;
                return;
            }
            0x8011030C => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000056C));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000550));
                p.r[4] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[5] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[31] = 0x80110324;
                p.r[6] = 0u32 | 0x46;
                p.pc = 0x80156C70;
                return;
            }
            0x80110324 => {
                p.cycles += 7;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000056C));
                p.r[5] = p.r32(p.r[28].wrapping_add(0x00000550));
                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[2]);
                p.r[4] = p.r32(p.r[3].wrapping_add(0x000000AC));
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[31] = 0x80110340;
                p.r[6] = 0u32 | 0x46;
                p.pc = 0x80156C70;
                return;
            }
            0x80110340 => {
                p.cycles += 7;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000056C));
                p.r[5] = p.r32(p.r[28].wrapping_add(0x00000550));
                p.w32(p.r[3].wrapping_add(0x000000AC), p.r[2]);
                p.r[4] = p.r32(p.r[3].wrapping_add(0x000000B0));
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[31] = 0x8011035C;
                p.r[6] = 0u32 | 0x46;
                p.pc = 0x80156C70;
                return;
            }
            0x8011035C => {
                p.cycles += 10;
                p.r[3] = (p.r16(p.r[28].wrapping_add(0x0000017E)) as i16 as i32) as u32;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x0000056C));
                p.r[4] = p.r[3] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[4] = p.r[4] << 3;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[4] = p.r[4] << 3;
                p.w32(p.r[5].wrapping_add(0x000000B0), p.r[2]);
                p.r[31] = 0x80110384;
                p.pc = 0x8013F260;
                return;
            }
            0x80110384 => {
                p.cycles += 27;
                p.r[4] = 0x80080000;
                p.r[4] = p.r[4] | 0x81;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.op_mult(p.r[3], p.r[4]);
                p.r[5] = p.r32(p.r[28].wrapping_add(0x0000056C));
                p.r[6] = p.r32(p.r[28].wrapping_add(0x00000550));
                p.r[4] = p.r32(p.r[5].wrapping_add(0x000000B0));
                p.r[9] = p.hi;
                p.r[2] = p.r[9].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 11) as u32;
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[5].wrapping_add(0x000000B0), p.r[4]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                                p.r[4] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[4]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.pc = if b_taken { 0x801103F8 } else { 0x801103F0 };
            }
            0x801103F0 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.pc = 0x801103F8;
            }
            0x801103F8 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[31] = 0x80110404;
                p.pc = 0x80140E04;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80110404(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80110404 => {
                p.cycles += 8;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000056C));
                                p.r[4] = p.r16(p.r[3].wrapping_add(0x000000A4)) as u32;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x3C;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80110424;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x80156B8C;
                return;
            }
            0x80110424 => {
                p.cycles += 7;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000056C));
                                p.r[4] = p.r[3].wrapping_add(0x000000A0);
                p.r[5] = p.r[3].wrapping_add(0x00000080);
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[31] = 0x80110440;
                p.pc = 0x801409D4;
                return;
            }
            0x80110440 => {
                p.cycles += 12;
                p.r[7] = p.r32(p.r[28].wrapping_add(0x0000056C));
                p.r[8] = p.r32(p.r[28].wrapping_add(0x00000550));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[8].wrapping_add(0x00000000));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[5] = p.r32(p.r[8].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[6] = p.r32(p.r[8].wrapping_add(0x00000008));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x80110474 } else { 0x80110470 };
            }
            0x80110470 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x80110474;
            }
            0x80110474 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80110484 } else { 0x80110480 };
            }
            0x80110480 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80110484;
            }
            0x80110484 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x80110494 } else { 0x80110490 };
            }
            0x80110490 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x80110494;
            }
            0x80110494 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801104D0 } else { 0x801104A0 };
            }
            0x801104A0 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x801104BC } else { 0x801104B8 };
            }
            0x801104B8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x801104BC;
            }
            0x801104BC => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80110580 } else { 0x801104C8 };
                if b_taken { return; }
            }
            0x801104C8 => {
                p.cycles += 2;
                p.pc = 0x801104F8;
            }
            0x801104D0 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x801104EC } else { 0x801104E8 };
            }
            0x801104E8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x801104EC;
            }
            0x801104EC => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80110580 } else { 0x801104F8 };
                if b_taken { return; }
            }
            0x801104F8 => {
                p.cycles += 9;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x0000056C));
                p.r[7] = p.r32(p.r[28].wrapping_add(0x00000550));
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000008));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80110520 } else { 0x8011051C };
            }
            0x8011051C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80110520;
            }
            0x80110520 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x80110530 } else { 0x8011052C };
                if b_taken { return; }
            }
            0x8011052C => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x80110530;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80110530(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80110530 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011054C } else { 0x8011053C };
            }
            0x8011053C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000008));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8011055C;
            }
            0x8011054C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8011055C;
            }
            0x8011055C => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80110568 } else { 0x80110564 };
            }
            0x80110564 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80110568;
            }
            0x80110568 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 20 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80110724 } else { 0x80110578 };
                if b_taken { return; }
            }
            0x80110578 => {
                p.cycles += 2;
                p.pc = 0x801105B4;
            }
            0x80110580 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000056C));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000550));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x801105A4 } else { 0x801105A0 };
            }
            0x801105A0 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x801105A4;
            }
            0x801105A4 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 20 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80110724 } else { 0x801105B4 };
                if b_taken { return; }
            }
            0x801105B4 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000056C));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801105C4;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x801116E0;
                return;
            }
            0x801105C4 => {
                p.cycles += 19;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x0000056C));
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00003F64));
                p.r[2] = p.r32(p.r[5].wrapping_add(0x000000A8));
                p.r[4] = (p.r16(p.r[28].wrapping_add(0x00000184)) as i16 as i32) as u32;
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x00003F70);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x000000AC));
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00003F68));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00003F78), 0u32);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00003F74), p.r[2]);
                p.r[31] = 0x80110610;
                p.pc = 0x8011CB50;
                return;
            }
            0x80110610 => {
                p.cycles += 10;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000118));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80110638;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x800E5628;
                return;
            }
            0x80110638 => {
                p.cycles += 3;
                p.r[4] = (p.r16(p.r[28].wrapping_add(0x00000184)) as i16 as i32) as u32;
                p.r[31] = 0x80110644;
                p.pc = 0x8011CEE8;
                return;
            }
            0x80110644 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x000000B6)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8011075C } else { 0x80110654 };
                if b_taken { return; }
            }
            0x80110654 => {
                p.cycles += 3;
                p.r[4] = (p.r16(p.r[28].wrapping_add(0x00000184)) as i16 as i32) as u32;
                p.r[31] = 0x80110660;
                p.pc = 0x8011CEE8;
                return;
            }
            0x80110660 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x000000AA)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8011075C } else { 0x80110670 };
                if b_taken { return; }
            }
            0x80110670 => {
                p.cycles += 3;
                p.r[4] = (p.r16(p.r[28].wrapping_add(0x00000184)) as i16 as i32) as u32;
                p.r[31] = 0x8011067C;
                p.pc = 0x8011CEE8;
                return;
            }
            0x8011067C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x000000BD)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8011075C } else { 0x8011068C };
                if b_taken { return; }
            }
            0x8011068C => {
                p.cycles += 3;
                p.r[4] = (p.r16(p.r[28].wrapping_add(0x00000184)) as i16 as i32) as u32;
                p.r[31] = 0x80110698;
                p.pc = 0x8011CEE8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80110698(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80110698 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x000000BF)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8011075C } else { 0x801106A8 };
            }
            0x801106A8 => {
                p.cycles += 3;
                p.r[4] = (p.r16(p.r[28].wrapping_add(0x00000184)) as i16 as i32) as u32;
                p.r[31] = 0x801106B4;
                p.pc = 0x8011CEE8;
                return;
            }
            0x801106B4 => {
                p.cycles += 5;
                p.r[3] = 0u32 | 0x1;
                p.w8(p.r[2].wrapping_add(0x000000B6), p.r[3] as u8);
                p.r[4] = (p.r16(p.r[28].wrapping_add(0x00000184)) as i16 as i32) as u32;
                p.r[31] = 0x801106C8;
                p.pc = 0x8011CEE8;
                return;
            }
            0x801106C8 => {
                p.cycles += 4;
                p.r[4] = (p.r16(p.r[28].wrapping_add(0x00000184)) as i16 as i32) as u32;
                p.w16(p.r[2].wrapping_add(0x0000016E), 0u32 as u16);
                p.r[31] = 0x801106D8;
                p.pc = 0x8011CEE8;
                return;
            }
            0x801106D8 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000550));
                p.r[5] = 0u32 | 0x1;
                p.r[31] = 0x801106E8;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80111D84;
                return;
            }
            0x801106E8 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000550));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.w32(p.r[16].wrapping_add(0x0000080C), p.r[2]);
                p.r[31] = 0x801106FC;
                p.pc = 0x80112100;
                return;
            }
            0x801106FC => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000550));
                p.r[31] = 0x80110708;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011160C;
                return;
            }
            0x80110708 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x6;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8011071C;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x8011071C => {
                p.cycles += 2;
                p.pc = 0x8011075C;
            }
            0x80110724 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x0000056C));
                                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000118));
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80110740;
                p.r[6] = p.r[6].wrapping_add(0x000000A8);
                p.pc = 0x80150A74;
                return;
            }
            0x80110740 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80110760 } else { 0x80110750 };
            }
            0x80110750 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000056C));
                p.r[31] = 0x8011075C;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x801116E0;
                return;
            }
            0x8011075C => {
                p.cycles += 1;
                p.w16(p.r[28].wrapping_add(0x00000548), 0u32 as u16);
                p.pc = 0x80110760;
            }
            0x80110760 => {
                p.cycles += 11;
                p.r[7] = p.r32(p.r[28].wrapping_add(0x00000550));
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000073C));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000000));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000740));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000744));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x00000008));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x80110790 } else { 0x8011078C };
            }
            0x8011078C => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x80110790;
            }
            0x80110790 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x801107A0 } else { 0x8011079C };
            }
            0x8011079C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x801107A0;
            }
            0x801107A0 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x801107B0 } else { 0x801107AC };
            }
            0x801107AC => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x801107B0;
            }
            0x801107B0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801107EC } else { 0x801107BC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801107bc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801107BC => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000744));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x801107D8 } else { 0x801107D4 };
            }
            0x801107D4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x801107D8;
            }
            0x801107D8 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80110898 } else { 0x801107E4 };
            }
            0x801107E4 => {
                p.cycles += 2;
                p.pc = 0x80110814;
            }
            0x801107EC => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000740));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80110808 } else { 0x80110804 };
            }
            0x80110804 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80110808;
            }
            0x80110808 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80110898 } else { 0x80110814 };
            }
            0x80110814 => {
                p.cycles += 8;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x00000550));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000740));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000744));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80110838 } else { 0x80110834 };
            }
            0x80110834 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80110838;
            }
            0x80110838 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x80110848 } else { 0x80110844 };
            }
            0x80110844 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x80110848;
            }
            0x80110848 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80110864 } else { 0x80110854 };
            }
            0x80110854 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000744));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x80110874;
            }
            0x80110864 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000740));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x80110874;
            }
            0x80110874 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80110880 } else { 0x8011087C };
            }
            0x8011087C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80110880;
            }
            0x80110880 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 500 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801108DC } else { 0x80110890 };
                if b_taken { return; }
            }
            0x80110890 => {
                p.cycles += 2;
                p.pc = 0x801108C8;
                return;
            }
            0x80110898 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000550));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000073C));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x801108B8 } else { 0x801108B4 };
                if b_taken { return; }
            }
            0x801108B4 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x801108B8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801108b8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801108B8 => {
                p.cycles += 4;
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[3] = if (p.r[3] as i32) < 500 { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x801108DC } else { 0x801108C8 };
            }
            0x801108C8 => {
                p.cycles += 5;
                p.r[2] = (p.r16(p.r[28].wrapping_add(0x0000017E)) as i16 as i32) as u32;
                                p.r[2] = if (p.r[2] as i32) < 41 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801108E0 } else { 0x801108DC };
            }
            0x801108DC => {
                p.cycles += 1;
                p.w16(p.r[28].wrapping_add(0x00000548), 0u32 as u16);
                p.pc = 0x801108E0;
            }
            0x801108E0 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[29] = p.r[29].wrapping_add(0x00000070);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801108F8 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000056C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000011C));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011090C => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000056C));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80110918 => {
                p.cycles += 17;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r16(p.r[29].wrapping_add(0x00000044)) as u32;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.r[22] = p.r8(p.r[29].wrapping_add(0x00000048)) as u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.r[31] = 0x8011095C;
                p.r[18] = p.r[7].wrapping_add(0u32);
                p.pc = 0x80110BA8;
                return;
            }
            0x8011095C => {
                p.cycles += 3;
                p.r[3] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[3] != 0u32;
                p.op_mult(p.r[18], p.r[17]);
                p.pc = if b_taken { 0x80110970 } else { 0x80110968 };
            }
            0x80110968 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x80110A14;
            }
            0x80110970 => {
                p.cycles += 19;
                p.r[2] = if (p.r[20] as i32) < 96 { 1 } else { 0 };
                p.w8(p.r[3].wrapping_add(0x00000009), p.r[17] as u8);
                p.r[8] = p.lo;
                p.w8(p.r[3].wrapping_add(0x0000000B), p.r[8] as u8);
                p.w32(p.r[3].wrapping_add(0x00000010), p.r[21]);
                p.w8(p.r[3].wrapping_add(0x0000000A), 0u32 as u8);
                p.w8(p.r[3].wrapping_add(0x00000008), p.r[20] as u8);
                p.w8(p.r[3].wrapping_add(0x00000006), p.r[19] as u8);
                p.w16(p.r[3].wrapping_add(0x0000000C), 0u32 as u16);
                p.w8(p.r[3].wrapping_add(0x00000000), 0u32 as u8);
                p.w8(p.r[3].wrapping_add(0x00000002), 0u32 as u8);
                p.w8(p.r[3].wrapping_add(0x00000003), 0u32 as u8);
                p.w8(p.r[3].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), 0u32 as u8);
                p.w32(p.r[3].wrapping_add(0x00000020), 0u32);
                p.w32(p.r[3].wrapping_add(0x00000024), 0u32);
                p.w32(p.r[3].wrapping_add(0x00000028), 0u32);
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801109E0 } else { 0x801109BC };
            }
            0x801109BC => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.w32(p.r[3].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.w32(p.r[3].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.pc = 0x80110A04;
            }
            0x801109E0 => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.w32(p.r[3].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.w32(p.r[3].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(0x00000078);
                p.pc = 0x80110A04;
            }
            0x80110A04 => {
                p.cycles += 4;
                p.w32(p.r[3].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.w32(p.r[2].wrapping_add(0x0000002C), p.r[16]);
                p.w8(p.r[2].wrapping_add(0x00000001), p.r[22] as u8);
                p.pc = 0x80110A14;
            }
            0x80110A14 => {
                p.cycles += 11;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80110A40 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000188));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x00000188), p.r[2]);
                p.r[31] = 0x80110A5C;
                p.pc = 0x80112E58;
                return;
            }
            0x80110A5C => {
                p.cycles += 2;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80110A64;
            }
            0x80110A64 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00005144);
                p.r[4] = p.r[5].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 24;
                let b_taken = (p.r[2] as i32) < 0;
                p.pc = if b_taken { 0x80110B88 } else { 0x80110A84 };
                if b_taken { return; }
            }
            0x80110A84 => {
                p.cycles += 29;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w8(p.r[4].wrapping_add(0x0000000A), p.r[2] as u8);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000014));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000001C));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r8(p.r[4].wrapping_add(0x0000000B)) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = p.r[3] << 24;
                p.r[3] = ((p.r[3] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80110B88 } else { 0x80110AF8 };
                if b_taken { return; }
            }
            0x80110AF8 => {
                p.cycles += 7;
                p.r[3] = p.r16(p.r[4].wrapping_add(0x0000000C)) as u32;
                                p.r[2] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.r[3] = p.r[3] << 16;
                p.w16(p.r[4].wrapping_add(0x0000000C), p.r[2] as u16);
                let b_taken = (p.r[3] as i32) <= 0;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x80110B20 } else { 0x80110B14 };
                if b_taken { return; }
            }
            0x80110B14 => {
                p.cycles += 3;
                p.w8(p.r[4].wrapping_add(0x0000000A), 0u32 as u8);
                p.pc = 0x80110B24;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80110b20(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80110B20 => {
                p.cycles += 1;
                p.w8(p.r[4].wrapping_add(0x0000000A), p.r[2] as u8);
                p.pc = 0x80110B24;
            }
            0x80110B24 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000000C)) as u32;
                p.r[3] = 0u32 | 0x1;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80110B88 } else { 0x80110B3C };
            }
            0x80110B3C => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00006F64);
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x80110B78 } else { 0x80110B50 };
            }
            0x80110B50 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00006FE4);
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x80110B78 } else { 0x80110B64 };
            }
            0x80110B64 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00007064);
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x80110B88 } else { 0x80110B78 };
            }
            0x80110B78 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000B)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000010);
                p.w8(p.r[4].wrapping_add(0x0000000B), p.r[2] as u8);
                p.pc = 0x80110B88;
            }
            0x80110B88 => {
                p.cycles += 4;
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[2] = if (p.r[6] as i32) < 150 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x00000030);
                p.pc = if b_taken { 0x80110A64 } else { 0x80110B98 };
                if b_taken { return; }
            }
            0x80110B98 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80110BA8 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00005144);
                p.pc = 0x80110BB4;
            }
            0x80110BB4 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[3].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 24;
                let b_taken = (p.r[2] as i32) < 0;
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x80110BDC } else { 0x80110BC8 };
            }
            0x80110BC8 => {
                p.cycles += 4;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 150 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000030);
                p.pc = if b_taken { 0x80110BB4 } else { 0x80110BD8 };
                if p.cycles >= p.next_event { return; }
            }
            0x80110BD8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x80110BDC;
            }
            0x80110BDC => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80110BE4 => {
                p.cycles += 20;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF50);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[5]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.w32(p.r[29].wrapping_add(0x000000AC), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x000000A8), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x000000A4), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x000000A0), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000009C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000098), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000094), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000090), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000008C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000088), p.r[16]);
                p.r[8] = p.r32(p.r[8].wrapping_add(0x00000000));
                p.r[5] = p.r[29].wrapping_add(0x00000030);
                p.r[6] = p.r[29].wrapping_add(0x00000034);
                p.r[31] = 0x80110C34;
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[8]);
                p.pc = 0x80156614;
                return;
            }
            0x80110C34 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[31] = 0x80110C40;
                p.pc = 0x801555FC;
                return;
            }
            0x80110C40 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[31] = 0x80110C4C;
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[2]);
                p.pc = 0x80155634;
                return;
            }
            0x80110C4C => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[31] = 0x80110C5C;
                p.w32(p.r[29].wrapping_add(0x00000078), p.r[2]);
                p.pc = 0x80112F6C;
                return;
            }
            0x80110C5C => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[31] = 0x80110C68;
                p.pc = 0x80156694;
                return;
            }
            0x80110C68 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[31] = 0x80110C74;
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[2]);
                p.pc = 0x801566B0;
                return;
            }
            0x80110C74 => {
                p.cycles += 3;
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000048), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000080), 0u32);
                p.pc = 0x80110C80;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80110c80(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80110C80 => {
                p.cycles += 7;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000080));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[8]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x0000514E)) as i8 as i32) as u32;
                                let b_taken = (p.r[2] as i32) < 0;
                p.pc = if b_taken { 0x801112AC } else { 0x80110C9C };
                if b_taken { return; }
            }
            0x80110C9C => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00005144);
                p.r[16] = p.r[8].wrapping_add(p.r[2]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000040));
                                let b_taken = (p.r[8] as i32) <= 0;
                p.pc = if b_taken { 0x80110CE0 } else { 0x80110CB8 };
            }
            0x80110CB8 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000A)) as u32;
                p.r[3] = 0u32 | 0x1;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80110CE0 } else { 0x80110CD0 };
            }
            0x80110CD0 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801112A8 } else { 0x80110CE0 };
                if b_taken { return; }
            }
            0x80110CE0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80110D1C } else { 0x80110CF0 };
            }
            0x80110CF0 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.w32(p.r[16].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[2]);
                p.pc = 0x80110D1C;
            }
            0x80110D1C => {
                p.cycles += 19;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x00000008));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = p.r[29].wrapping_add(0x00000020);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[31] = 0x80110D68;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x80153FE4;
                return;
            }
            0x80110D68 => {
                p.cycles += 5;
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.r[2] = if (p.r[22] as i32) < -32 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[22] as i32) < 32001 { 1 } else { 0 };
                p.pc = if b_taken { 0x801112A8 } else { 0x80110D7C };
                if b_taken { return; }
            }
            0x80110D7C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[22] as i32) < 8 { 1 } else { 0 };
                p.pc = if b_taken { 0x801112A8 } else { 0x80110D84 };
                if b_taken { return; }
            }
            0x80110D84 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801112A8 } else { 0x80110D8C };
                if b_taken { return; }
            }
            0x80110D8C => {
                p.cycles += 17;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000002)) as u32;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000008)) as u32;
                                p.op_mult(p.r[2], p.r[3]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000070));
                p.r[3] = p.lo;
                                                p.op_mult(p.r[3], p.r[8]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[22]);
                let b_taken = p.r[22] != 0u32;
                p.pc = if b_taken { 0x80110DD4 } else { 0x80110DD0 };
            }
            0x80110DD0 => {
                p.cycles += 1;
                p.on_break(0x80110DD0);
                return;
            }
            0x80110DD4 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[22] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80110DEC } else { 0x80110DE0 };
            }
            0x80110DE0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x80110DEC } else { 0x80110DE8 };
            }
            0x80110DE8 => {
                p.cycles += 1;
                p.on_break(0x80110DE8);
                return;
            }
            0x80110DEC => {
                p.cycles += 6;
                p.r[2] = p.lo;
                                p.r[23] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[23] as i32) < 513 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80110E08 } else { 0x80110E04 };
            }
            0x80110E04 => {
                p.cycles += 1;
                p.r[23] = 0u32 | 0x200;
                p.pc = 0x80110E08;
            }
            0x80110E08 => {
                p.cycles += 2;
                let b_taken = (p.r[23] as i32) > 0;
                p.pc = if b_taken { 0x80110E14 } else { 0x80110E10 };
            }
            0x80110E10 => {
                p.cycles += 1;
                p.r[23] = 0u32 | 0x1;
                p.pc = 0x80110E14;
            }
            0x80110E14 => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000070));
                                p.op_mult(p.r[2], p.r[8]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[22]);
                let b_taken = p.r[22] != 0u32;
                p.pc = if b_taken { 0x80110E40 } else { 0x80110E3C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80110e3c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80110E3C => {
                p.cycles += 1;
                p.on_break(0x80110E3C);
                return;
            }
            0x80110E40 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[22] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80110E58 } else { 0x80110E4C };
            }
            0x80110E4C => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x80110E58 } else { 0x80110E54 };
            }
            0x80110E54 => {
                p.cycles += 1;
                p.on_break(0x80110E54);
                return;
            }
            0x80110E58 => {
                p.cycles += 11;
                p.r[6] = p.lo;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.op_mult(p.r[2], p.r[8]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[22]);
                let b_taken = p.r[22] != 0u32;
                p.pc = if b_taken { 0x80110E88 } else { 0x80110E84 };
            }
            0x80110E84 => {
                p.cycles += 1;
                p.on_break(0x80110E84);
                return;
            }
            0x80110E88 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[22] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80110EA0 } else { 0x80110E94 };
            }
            0x80110E94 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x80110EA0 } else { 0x80110E9C };
            }
            0x80110E9C => {
                p.cycles += 1;
                p.on_break(0x80110E9C);
                return;
            }
            0x80110EA0 => {
                p.cycles += 13;
                p.r[5] = p.lo;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[17] = p.r[22].wrapping_add(0u32);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[3] = p.r[3] << 24;
                p.r[3] = ((p.r[3] as i32) >> 24) as u32;
                p.r[22] = ((p.r[22] as i32) >> 3) as u32;
                p.r[30] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = 0u32 | 0x1;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                let b_taken = p.r[3] != p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[4]);
                p.pc = if b_taken { 0x80110EDC } else { 0x80110ED4 };
            }
            0x80110ED4 => {
                p.cycles += 2;
                p.r[22] = p.r[22].wrapping_add(0xFFFFFFF8);
                p.pc = 0x80110EF8;
            }
            0x80110EDC => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[3] = 0u32 | 0x8;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80110EF8 } else { 0x80110EF4 };
            }
            0x80110EF4 => {
                p.cycles += 1;
                p.r[22] = 0u32 | 0x8;
                p.pc = 0x80110EF8;
            }
            0x80110EF8 => {
                p.cycles += 2;
                let b_taken = (p.r[22] as i32) >= 0;
                p.r[2] = p.r[30].wrapping_add(0x00000063);
                p.pc = if b_taken { 0x80110F04 } else { 0x80110F00 };
            }
            0x80110F00 => {
                p.cycles += 1;
                p.r[22] = 0u32.wrapping_add(0u32);
                p.pc = 0x80110F04;
            }
            0x80110F04 => {
                p.cycles += 3;
                p.r[2] = if p.r[2] < 0x0000044B { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801112A8 } else { 0x80110F10 };
                if b_taken { return; }
            }
            0x80110F10 => {
                p.cycles += 6;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000050));
                                p.r[2] = p.r[8].wrapping_add(0x00000063);
                p.r[2] = if p.r[2] < 0x0000044B { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801112A8 } else { 0x80110F28 };
                if b_taken { return; }
            }
            0x80110F28 => {
                p.cycles += 9;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000038));
                                p.r[21] = p.r32(p.r[8].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[8].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x0000000C));
                p.r[2] = p.r[2].wrapping_add(0x000000A0);
                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801112A8 } else { 0x80110F4C };
                if b_taken { return; }
            }
            0x80110F4C => {
                p.cycles += 20;
                p.r[2] = p.r32(p.r[8].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(0x000000A0);
                p.w32(p.r[8].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0u32 | 0x9;
                p.w8(p.r[21].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x2C;
                p.w8(p.r[21].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = p.r8(p.r[21].wrapping_add(0x00000007)) as u32;
                                p.r[2] = p.r[2] | 0x2;
                p.w8(p.r[21].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = p.r8(p.r[21].wrapping_add(0x00000007)) as u32;
                                p.r[2] = p.r[2] | 0x1;
                p.w8(p.r[21].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80110FD0 } else { 0x80110F9C };
                if b_taken { return; }
            }
            0x80110F9C => {
                p.cycles += 13;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x00000007)) as u32;
                                p.r[2] = p.r[2] & 0xFE;
                p.w8(p.r[21].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000003)) as u32;
                                p.w8(p.r[21].wrapping_add(0x00000004), p.r[2] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000004)) as u32;
                                p.w8(p.r[21].wrapping_add(0x00000005), p.r[2] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000005)) as u32;
                                p.w8(p.r[21].wrapping_add(0x00000006), p.r[2] as u8);
                p.pc = 0x80110FD0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80110fd0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80110FD0 => {
                p.cycles += 8;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = p.r8(p.r[16].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000009)) as u32;
                p.r[4] = p.r[4] << 24;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.op_div(p.r[4], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80110FF4 } else { 0x80110FF0 };
            }
            0x80110FF0 => {
                p.cycles += 1;
                p.on_break(0x80110FF0);
                return;
            }
            0x80110FF4 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8011100C } else { 0x80111000 };
            }
            0x80111000 => {
                p.cycles += 2;
                let b_taken = p.r[4] != p.r[1];
                p.pc = if b_taken { 0x8011100C } else { 0x80111008 };
            }
            0x80111008 => {
                p.cycles += 1;
                p.on_break(0x80111008);
                return;
            }
            0x8011100C => {
                p.cycles += 47;
                p.r[4] = p.lo;
                                p.r[4] = p.r[4] << 3;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                                p.w8(p.r[21].wrapping_add(0x0000000C), p.r[2] as u8);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[21].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = p.r8(p.r[4].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w8(p.r[21].wrapping_add(0x00000014), p.r[2] as u8);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[21].wrapping_add(0x00000015), p.r[2] as u8);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                                p.w8(p.r[21].wrapping_add(0x0000001C), p.r[2] as u8);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000001)) as u32;
                p.r[3] = p.r8(p.r[4].wrapping_add(0x00000003)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w8(p.r[21].wrapping_add(0x0000001D), p.r[2] as u8);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = p.r8(p.r[4].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w8(p.r[21].wrapping_add(0x00000024), p.r[2] as u8);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000001)) as u32;
                p.r[3] = p.r8(p.r[4].wrapping_add(0x00000003)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w8(p.r[21].wrapping_add(0x00000025), p.r[2] as u8);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                                p.w16(p.r[21].wrapping_add(0x00000016), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000006)) as u32;
                                p.w16(p.r[21].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x1;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[30].wrapping_sub(p.r[23]);
                p.pc = if b_taken { 0x80111260 } else { 0x801110C8 };
                if b_taken { return; }
            }
            0x801110C8 => {
                p.cycles += 22;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[7] = p.r32(p.r[8].wrapping_add(0x00000008));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000E)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = p.r[29].wrapping_add(0x00000020);
                p.r[3] = p.r[3].wrapping_add(p.r[7]);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[31] = 0x80111120;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[3]);
                p.pc = 0x80153FE4;
                return;
            }
            0x80111120 => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000078));
                                p.op_mult(p.r[2], p.r[8]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[17]);
                let b_taken = p.r[17] != 0u32;
                p.pc = if b_taken { 0x8011114C } else { 0x80111148 };
            }
            0x80111148 => {
                p.cycles += 1;
                p.on_break(0x80111148);
                return;
            }
            0x8011114C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[17] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80111164 } else { 0x80111158 };
            }
            0x80111158 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x80111164 } else { 0x80111160 };
            }
            0x80111160 => {
                p.cycles += 1;
                p.on_break(0x80111160);
                return;
            }
            0x80111164 => {
                p.cycles += 11;
                p.r[4] = p.lo;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000070));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.op_mult(p.r[2], p.r[8]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[17]);
                let b_taken = p.r[17] != 0u32;
                p.pc = if b_taken { 0x80111194 } else { 0x80111190 };
            }
            0x80111190 => {
                p.cycles += 1;
                p.on_break(0x80111190);
                return;
            }
            0x80111194 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[17] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x801111AC } else { 0x801111A0 };
            }
            0x801111A0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x801111AC } else { 0x801111A8 };
            }
            0x801111A8 => {
                p.cycles += 1;
                p.on_break(0x801111A8);
                return;
            }
            0x801111AC => {
                p.cycles += 9;
                p.r[3] = p.lo;
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r[19].wrapping_add(p.r[4]);
                p.r[4] = p.r[19].wrapping_sub(p.r[8]);
                p.r[18] = p.r[18].wrapping_add(p.r[3]);
                p.r[31] = 0x801111D0;
                p.r[5] = p.r[18].wrapping_sub(p.r[30]);
                p.pc = 0x80140E04;
                return;
            }
            0x801111D0 => {
                p.cycles += 3;
                p.r[17] = p.r[2].wrapping_add(0x00000200);
                p.r[31] = 0x801111DC;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8013F33C;
                return;
            }
            0x801111DC => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x801111E8;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8013F260;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801111e8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801111E8 => {
                p.cycles += 6;
                p.r[16] = p.r[16].wrapping_sub(p.r[2]);
                p.op_mult(p.r[16], p.r[23]);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[3] = p.lo;
                p.r[31] = 0x80111200;
                p.r[20] = ((p.r[3] as i32) >> 12) as u32;
                p.pc = 0x8013F260;
                return;
            }
            0x80111200 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8011120C;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8013F33C;
                return;
            }
            0x8011120C => {
                p.cycles += 21;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.op_mult(p.r[2], p.r[23]);
                p.r[2] = p.r[18].wrapping_sub(p.r[20]);
                p.r[18] = p.r[18].wrapping_add(p.r[20]);
                p.w16(p.r[21].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[3] = p.lo;
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.r[2] = p.r[19].wrapping_sub(p.r[3]);
                p.r[19] = p.r[19].wrapping_add(p.r[3]);
                p.w16(p.r[21].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = p.r[30].wrapping_sub(p.r[20]);
                p.w16(p.r[21].wrapping_add(0x00000010), p.r[18] as u16);
                p.w16(p.r[21].wrapping_add(0x00000012), p.r[19] as u16);
                p.w16(p.r[21].wrapping_add(0x00000018), p.r[2] as u16);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[20] = p.r[30].wrapping_add(p.r[20]);
                p.r[2] = p.r[8].wrapping_sub(p.r[3]);
                p.w16(p.r[21].wrapping_add(0x0000001A), p.r[2] as u16);
                p.w16(p.r[21].wrapping_add(0x00000020), p.r[20] as u16);
                p.r[3] = p.r[8].wrapping_add(p.r[3]);
                p.pc = 0x80111290;
            }
            0x80111260 => {
                p.cycles += 12;
                p.w16(p.r[21].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[4] = p.r[23] << 1;
                p.r[5] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = p.r[8].wrapping_sub(p.r[23]);
                p.w16(p.r[21].wrapping_add(0x0000000A), p.r[3] as u16);
                p.w16(p.r[21].wrapping_add(0x00000010), p.r[5] as u16);
                p.w16(p.r[21].wrapping_add(0x00000012), p.r[3] as u16);
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w16(p.r[21].wrapping_add(0x00000018), p.r[2] as u16);
                p.w16(p.r[21].wrapping_add(0x0000001A), p.r[3] as u16);
                p.w16(p.r[21].wrapping_add(0x00000020), p.r[5] as u16);
                p.pc = 0x80111290;
            }
            0x80111290 => {
                p.cycles += 6;
                p.w16(p.r[21].wrapping_add(0x00000022), p.r[3] as u16);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[4] = p.r[22] << 2;
                p.r[5] = p.r[21].wrapping_add(0u32);
                p.r[31] = 0x801112A8;
                p.r[4] = p.r[8].wrapping_add(p.r[4]);
                p.pc = 0x80144BA0;
                return;
            }
            0x801112A8 => {
                p.cycles += 1;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000080));
                p.pc = 0x801112AC;
            }
            0x801112AC => {
                p.cycles += 9;
                                p.r[8] = p.r[8].wrapping_add(0x00000030);
                p.w32(p.r[29].wrapping_add(0x00000080), p.r[8]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000048));
                                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[2] = if (p.r[8] as i32) < 150 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[8]);
                p.pc = if b_taken { 0x80110C80 } else { 0x801112D0 };
                if b_taken { return; }
            }
            0x801112D0 => {
                p.cycles += 17;
                p.r[3] = p.r8(p.r[28].wrapping_add(0x0000018C)) as u32;
                p.r[2] = 0u32 | 0x1;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w8(p.r[28].wrapping_add(0x0000018C), p.r[2] as u8);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x000000AC));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x000000A8));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x000000A4));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x000000A0));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000009C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000098));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000094));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000090));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000008C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000088));
                p.r[29] = p.r[29].wrapping_add(0x000000B0);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80111314 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00006EE4);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0u32 | 0x5;
                p.r[6] = 0u32 | 0x1;
                p.r[7] = 0u32 | 0x4;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80111348;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x80110918;
                return;
            }
            0x80111348 => {
                p.cycles += 3;
                p.r[3] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x80111374 } else { 0x80111354 };
            }
            0x80111354 => {
                p.cycles += 8;
                p.w32(p.r[3].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x75;
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), 0u32 as u8);
                p.pc = 0x80111374;
            }
            0x80111374 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80111384 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00006EE4);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0u32 | 0x5;
                p.r[6] = 0u32 | 0x1;
                p.r[7] = 0u32 | 0x4;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x801113B8;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x80110918;
                return;
            }
            0x801113B8 => {
                p.cycles += 3;
                p.r[3] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x801113E4 } else { 0x801113C4 };
            }
            0x801113C4 => {
                p.cycles += 8;
                p.w32(p.r[3].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0u32 | 0x14;
                p.w8(p.r[3].wrapping_add(0x00000003), 0u32 as u8);
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.r[2] = 0u32 | 0x64;
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                p.pc = 0x801113E4;
            }
            0x801113E4 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801113F4 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00006EE4);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0u32 | 0x5;
                p.r[6] = 0u32 | 0x1;
                p.r[7] = 0u32 | 0x4;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80111428;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x80110918;
                return;
            }
            0x80111428 => {
                p.cycles += 3;
                p.r[3] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x80111454 } else { 0x80111434 };
            }
            0x80111434 => {
                p.cycles += 8;
                p.w32(p.r[3].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32.wrapping_add(0xFFFFFF96);
                p.w8(p.r[3].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                p.pc = 0x80111454;
            }
            0x80111454 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80111464(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80111464 => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000188));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.r[2] = if (p.r[2] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.pc = if b_taken { 0x801114EC } else { 0x8011148C };
            }
            0x8011148C => {
                p.cycles += 2;
                p.r[31] = 0x80111494;
                p.pc = 0x800D1C18;
                return;
            }
            0x80111494 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x801114C4 } else { 0x8011149C };
            }
            0x8011149C => {
                p.cycles += 2;
                p.r[31] = 0x801114A4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D3550;
                return;
            }
            0x801114A4 => {
                p.cycles += 2;
                p.r[31] = 0x801114AC;
                p.pc = 0x800D3590;
                return;
            }
            0x801114AC => {
                p.cycles += 2;
                p.r[31] = 0x801114B4;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x801114B4 => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0x8;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.pc = 0x801114E0;
            }
            0x801114C4 => {
                p.cycles += 2;
                p.r[31] = 0x801114CC;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x801114CC => {
                p.cycles += 2;
                p.r[31] = 0x801114D4;
                p.pc = 0x800D3590;
                return;
            }
            0x801114D4 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x8;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x801114E0;
            }
            0x801114E0 => {
                p.cycles += 2;
                p.r[31] = 0x801114E8;
                p.r[7] = 0u32 | 0x4B;
                p.pc = 0x800D3334;
                return;
            }
            0x801114E8 => {
                p.cycles += 1;
                p.w32(p.r[28].wrapping_add(0x00000188), 0u32);
                p.pc = 0x801114EC;
            }
            0x801114EC => {
                p.cycles += 12;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x6;
                p.r[6] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x10;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00006DE4);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r[18] & 0xFF;
                p.r[31] = 0x8011151C;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x80110918;
                return;
            }
            0x8011151C => {
                p.cycles += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80111538 => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000188));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.r[2] = if (p.r[2] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.pc = if b_taken { 0x801115C0 } else { 0x80111560 };
                if b_taken { return; }
            }
            0x80111560 => {
                p.cycles += 2;
                p.r[31] = 0x80111568;
                p.pc = 0x800D1C18;
                return;
            }
            0x80111568 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x80111598 } else { 0x80111570 };
                if b_taken { return; }
            }
            0x80111570 => {
                p.cycles += 2;
                p.r[31] = 0x80111578;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D3550;
                return;
            }
            0x80111578 => {
                p.cycles += 2;
                p.r[31] = 0x80111580;
                p.pc = 0x800D3590;
                return;
            }
            0x80111580 => {
                p.cycles += 2;
                p.r[31] = 0x80111588;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80111588(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80111588 => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0x8;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.pc = 0x801115B4;
            }
            0x80111598 => {
                p.cycles += 2;
                p.r[31] = 0x801115A0;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x801115A0 => {
                p.cycles += 2;
                p.r[31] = 0x801115A8;
                p.pc = 0x800D3590;
                return;
            }
            0x801115A8 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x8;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x801115B4;
            }
            0x801115B4 => {
                p.cycles += 2;
                p.r[31] = 0x801115BC;
                p.r[7] = 0u32 | 0x4B;
                p.pc = 0x800D3334;
                return;
            }
            0x801115BC => {
                p.cycles += 1;
                p.w32(p.r[28].wrapping_add(0x00000188), 0u32);
                p.pc = 0x801115C0;
            }
            0x801115C0 => {
                p.cycles += 12;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xC;
                p.r[6] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x10;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00006DE4);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r[18] & 0xFF;
                p.r[31] = 0x801115F0;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x80110918;
                return;
            }
            0x801115F0 => {
                p.cycles += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011160C => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000188));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.r[2] = if (p.r[2] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.pc = if b_taken { 0x80111694 } else { 0x80111634 };
                if b_taken { return; }
            }
            0x80111634 => {
                p.cycles += 2;
                p.r[31] = 0x8011163C;
                p.pc = 0x800D1C18;
                return;
            }
            0x8011163C => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x8011166C } else { 0x80111644 };
            }
            0x80111644 => {
                p.cycles += 2;
                p.r[31] = 0x8011164C;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D3550;
                return;
            }
            0x8011164C => {
                p.cycles += 2;
                p.r[31] = 0x80111654;
                p.pc = 0x800D3590;
                return;
            }
            0x80111654 => {
                p.cycles += 2;
                p.r[31] = 0x8011165C;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x8011165C => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0x8;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80111688;
            }
            0x8011166C => {
                p.cycles += 2;
                p.r[31] = 0x80111674;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x80111674 => {
                p.cycles += 2;
                p.r[31] = 0x8011167C;
                p.pc = 0x800D3590;
                return;
            }
            0x8011167C => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x8;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111688;
            }
            0x80111688 => {
                p.cycles += 2;
                p.r[31] = 0x80111690;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x80111690 => {
                p.cycles += 1;
                p.w32(p.r[28].wrapping_add(0x00000188), 0u32);
                p.pc = 0x80111694;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80111694(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80111694 => {
                p.cycles += 12;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x18;
                p.r[6] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x10;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00006DE4);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r[18] & 0xFF;
                p.r[31] = 0x801116C4;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x80110918;
                return;
            }
            0x801116C4 => {
                p.cycles += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801116E0 => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000188));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.r[2] = if (p.r[2] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.pc = if b_taken { 0x80111768 } else { 0x80111708 };
            }
            0x80111708 => {
                p.cycles += 2;
                p.r[31] = 0x80111710;
                p.pc = 0x800D1C18;
                return;
            }
            0x80111710 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x80111740 } else { 0x80111718 };
            }
            0x80111718 => {
                p.cycles += 2;
                p.r[31] = 0x80111720;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D3550;
                return;
            }
            0x80111720 => {
                p.cycles += 2;
                p.r[31] = 0x80111728;
                p.pc = 0x800D3590;
                return;
            }
            0x80111728 => {
                p.cycles += 2;
                p.r[31] = 0x80111730;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x80111730 => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0x7;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8011175C;
            }
            0x80111740 => {
                p.cycles += 2;
                p.r[31] = 0x80111748;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x80111748 => {
                p.cycles += 2;
                p.r[31] = 0x80111750;
                p.pc = 0x800D3590;
                return;
            }
            0x80111750 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x7;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011175C;
            }
            0x8011175C => {
                p.cycles += 2;
                p.r[31] = 0x80111764;
                p.r[7] = 0u32 | 0x4B;
                p.pc = 0x800D3334;
                return;
            }
            0x80111764 => {
                p.cycles += 1;
                p.w32(p.r[28].wrapping_add(0x00000188), 0u32);
                p.pc = 0x80111768;
            }
            0x80111768 => {
                p.cycles += 12;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x30;
                p.r[6] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x10;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00006DE4);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r[18] & 0xFF;
                p.r[31] = 0x80111798;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x80110918;
                return;
            }
            0x80111798 => {
                p.cycles += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801117B4 => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000188));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.r[2] = if (p.r[2] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.pc = if b_taken { 0x8011183C } else { 0x801117DC };
                if b_taken { return; }
            }
            0x801117DC => {
                p.cycles += 2;
                p.r[31] = 0x801117E4;
                p.pc = 0x800D1C18;
                return;
            }
            0x801117E4 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x80111814 } else { 0x801117EC };
                if b_taken { return; }
            }
            0x801117EC => {
                p.cycles += 2;
                p.r[31] = 0x801117F4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D3550;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801117f4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801117F4 => {
                p.cycles += 2;
                p.r[31] = 0x801117FC;
                p.pc = 0x800D3590;
                return;
            }
            0x801117FC => {
                p.cycles += 2;
                p.r[31] = 0x80111804;
                p.r[16] = p.r[2] >> 1;
                p.pc = 0x800D35A0;
                return;
            }
            0x80111804 => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0x7;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80111830;
            }
            0x80111814 => {
                p.cycles += 2;
                p.r[31] = 0x8011181C;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x8011181C => {
                p.cycles += 2;
                p.r[31] = 0x80111824;
                p.pc = 0x800D3590;
                return;
            }
            0x80111824 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x7;
                p.r[5] = p.r[2] >> 1;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111830;
            }
            0x80111830 => {
                p.cycles += 2;
                p.r[31] = 0x80111838;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x80111838 => {
                p.cycles += 1;
                p.w32(p.r[28].wrapping_add(0x00000188), 0u32);
                p.pc = 0x8011183C;
            }
            0x8011183C => {
                p.cycles += 12;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x60;
                p.r[6] = 0u32 | 0x1;
                p.r[7] = 0u32 | 0x10;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00006DE4);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r[18] & 0xFF;
                p.r[31] = 0x8011186C;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x80110918;
                return;
            }
            0x8011186C => {
                p.cycles += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80111888 => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000188));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.r[2] = if (p.r[2] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.pc = if b_taken { 0x80111910 } else { 0x801118B0 };
                if b_taken { return; }
            }
            0x801118B0 => {
                p.cycles += 2;
                p.r[31] = 0x801118B8;
                p.pc = 0x800D1C18;
                return;
            }
            0x801118B8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x801118E8 } else { 0x801118C0 };
            }
            0x801118C0 => {
                p.cycles += 2;
                p.r[31] = 0x801118C8;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D3550;
                return;
            }
            0x801118C8 => {
                p.cycles += 2;
                p.r[31] = 0x801118D0;
                p.pc = 0x800D3590;
                return;
            }
            0x801118D0 => {
                p.cycles += 2;
                p.r[31] = 0x801118D8;
                p.r[16] = p.r[2] >> 1;
                p.pc = 0x800D35A0;
                return;
            }
            0x801118D8 => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0x7;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80111904;
                return;
            }
            0x801118E8 => {
                p.cycles += 2;
                p.r[31] = 0x801118F0;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x801118F0 => {
                p.cycles += 2;
                p.r[31] = 0x801118F8;
                p.pc = 0x800D3590;
                return;
            }
            0x801118F8 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x7;
                p.r[5] = p.r[2] >> 1;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111904;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

