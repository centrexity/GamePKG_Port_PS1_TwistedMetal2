// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80110E54 {
        if v_pc >= 0x8011000C && v_pc <= 0x80110130 { f_8011000c(p); return; }
        if v_pc >= 0x80110140 && v_pc <= 0x801103F0 { f_80110140(p); return; }
        if v_pc >= 0x801103F8 && v_pc <= 0x8011054C { f_801103f8(p); return; }
        if v_pc >= 0x8011055C && v_pc <= 0x801106FC { f_8011055c(p); return; }
        if v_pc >= 0x80110708 && v_pc <= 0x80110844 { f_80110708(p); return; }
        if v_pc >= 0x80110848 && v_pc <= 0x80110A40 { f_80110848(p); return; }
        if v_pc >= 0x80110A5C && v_pc <= 0x80110C68 { f_80110a5c(p); return; }
        if v_pc >= 0x80110C74 && v_pc <= 0x80110E4C { f_80110c74(p); return; }
    } else {
        if v_pc < 0x80111690 {
            if v_pc >= 0x80110E54 && v_pc <= 0x801110C8 { f_80110e54(p); return; }
            if v_pc >= 0x80111120 && v_pc <= 0x80111354 { f_80111120(p); return; }
            if v_pc >= 0x80111374 && v_pc <= 0x80111538 { f_80111374(p); return; }
            if v_pc >= 0x80111560 && v_pc <= 0x80111688 { f_80111560(p); return; }
        } else {
            if v_pc >= 0x80111690 && v_pc <= 0x80111804 { f_80111690(p); return; }
            if v_pc >= 0x80111814 && v_pc <= 0x801119A0 { f_80111814(p); return; }
            if v_pc >= 0x801119D4 && v_pc <= 0x80111BA8 { f_801119d4(p); return; }
            if v_pc >= 0x80111BD8 && v_pc <= 0x80111D84 { f_80111bd8(p); return; }
            if v_pc >= 0x80111DB8 && v_pc <= 0x80111FF8 { f_80111db8(p); return; }
        }
    }
    p.on_uncompiled();
}

pub fn f_8011000c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011000C => {
                cyc += 12;
                p.r[7] = p.r[2];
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
                cur_pc = if b_taken { 0x80110040 } else { 0x8011003C };
            }
            0x8011003C => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x80110040;
            }
            0x80110040 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80110050 } else { 0x8011004C };
            }
            0x8011004C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80110050;
            }
            0x80110050 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x80110060 } else { 0x8011005C };
            }
            0x8011005C => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x80110060;
            }
            0x80110060 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8011009C } else { 0x8011006C };
            }
            0x8011006C => {
                cyc += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000744));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000704));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80110088 } else { 0x80110084 };
            }
            0x80110084 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80110088;
            }
            0x80110088 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80110148; return; }
                cur_pc = 0x80110094;
            }
            0x80110094 => {
                cyc += 2;
                cur_pc = 0x801100C4;
            }
            0x8011009C => {
                cyc += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000740));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000700));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x801100B8 } else { 0x801100B4 };
            }
            0x801100B4 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x801100B8;
            }
            0x801100B8 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80110148; return; }
                cur_pc = 0x801100C4;
            }
            0x801100C4 => {
                cyc += 8;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x00000550));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000740));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000744));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x801100E8 } else { 0x801100E4 };
            }
            0x801100E4 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x801100E8;
            }
            0x801100E8 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x801100F8 } else { 0x801100F4 };
            }
            0x801100F4 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x801100F8;
            }
            0x801100F8 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80110114 } else { 0x80110104 };
            }
            0x80110104 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000744));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x80110124;
            }
            0x80110114 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000740));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x80110124;
            }
            0x80110124 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80110130 } else { 0x8011012C };
            }
            0x8011012C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80110130;
            }
            0x80110130 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 500 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x801101C8 } else { 0x80110140 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80110140(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80110140 => {
                cyc += 2;
                cur_pc = 0x80110178;
            }
            0x80110148 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000550));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000073C));
                p.r[2] = p.r32(p.r[2]);
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x80110168 } else { 0x80110164 };
            }
            0x80110164 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x80110168;
            }
            0x80110168 => {
                cyc += 4;
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[3] = if (p.r[3] as i32) < 500 { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x801101C8 } else { 0x80110178 };
            }
            0x80110178 => {
                cyc += 3;
                p.w16(p.r[28].wrapping_add(0x0000017E), 0u32 as u16);
                p.r[31] = 0x80110184;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80110184 => {
                cyc += 17;
                p.r[3] = 0xC86A0000;
                p.r[3] = 0xC86A7891;
                p.op_mult(p.r[2], p.r[3]);
                p.r[4] = 0x00000042;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[3] = 0x00000001;
                p.w16(p.r[28].wrapping_add(0x00000548), p.r[3] as u16);
                p.r[9] = p.hi;
                p.r[3] = p.r[9].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 8) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3].wrapping_add(0x00000064);
                p.w16(p.r[28].wrapping_add(0x00000544), p.r[3] as u16);
                p.r[31] = 0x801101C8;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x801101C8 => {
                cyc += 4;
                p.r[2] = (p.r16(p.r[28].wrapping_add(0x00000548)) as i16 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0x0000076C);
                cur_pc = if b_taken { 0x8011030C } else { 0x801101D8 };
            }
            0x801101D8 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000054C));
                p.r[5] = p.r[29].wrapping_add(0x00000028);
                p.r[6] = p.r[29].wrapping_add(0x00000038);
                p.w32(p.r[29].wrapping_add(0x00000028), 0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), 0u32);
                p.r[31] = 0x801101F4;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.cycles = cyc; p.pc = 0x80153FE4; return;
            }
            0x801101F4 => {
                cyc += 18;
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
                p.r[6] = 0x00000028;
                p.cycles = cyc; p.pc = 0x80156C70; return;
            }
            0x8011023C => {
                cyc += 7;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000056C));
                                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[2]);
                p.r[4] = p.r32(p.r[3].wrapping_add(0x000000AC));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[31] = 0x80110258;
                p.r[6] = 0x00000028;
                p.cycles = cyc; p.pc = 0x80156C70; return;
            }
            0x80110258 => {
                cyc += 7;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000056C));
                                p.w32(p.r[3].wrapping_add(0x000000AC), p.r[2]);
                p.r[4] = p.r32(p.r[3].wrapping_add(0x000000B0));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[31] = 0x80110274;
                p.r[6] = 0x00000028;
                p.cycles = cyc; p.pc = 0x80156C70; return;
            }
            0x80110274 => {
                cyc += 7;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x0000056C));
                                p.w32(p.r[6].wrapping_add(0x000000B0), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000079)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80110760; return; }
                cur_pc = 0x80110290;
            }
            0x80110290 => {
                cyc += 12;
                p.r[2] = p.r16(p.r[6].wrapping_add(0x000000A2)) as u32;
                p.r[3] = p.r16(p.r[28].wrapping_add(0x00000182)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[6].wrapping_add(0x000000A2), p.r[2] as u16);
                p.r[2] = p.r16(p.r[6].wrapping_add(0x000000A2)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 683 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0xFFFFFF9C;
                cur_pc = if b_taken { 0x801102C4 } else { 0x801102C0 };
            }
            0x801102C0 => {
                cyc += 1;
                p.w16(p.r[28].wrapping_add(0x00000182), p.r[2] as u16);
                cur_pc = 0x801102C4;
            }
            0x801102C4 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[6].wrapping_add(0x000000A2)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < -682 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000064;
                cur_pc = if b_taken { 0x801102E4 } else { 0x801102E0 };
            }
            0x801102E0 => {
                cyc += 1;
                p.w16(p.r[28].wrapping_add(0x00000182), p.r[2] as u16);
                cur_pc = 0x801102E4;
            }
            0x801102E4 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[6].wrapping_add(0x000000A4)) as u32;
                p.r[3] = p.r16(p.r[28].wrapping_add(0x00000180)) as u32;
                p.r[4] = p.r[6].wrapping_add(0x000000A0);
                p.r[5] = p.r[6].wrapping_add(0x00000080);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[6].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[31] = 0x80110304;
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x80110304 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80110760; return;
            }
            0x8011030C => {
                cyc += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000056C));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000550));
                p.r[4] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[5] = p.r32(p.r[3]);
                p.r[31] = 0x80110324;
                p.r[6] = 0x00000046;
                p.cycles = cyc; p.pc = 0x80156C70; return;
            }
            0x80110324 => {
                cyc += 7;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000056C));
                p.r[5] = p.r32(p.r[28].wrapping_add(0x00000550));
                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[2]);
                p.r[4] = p.r32(p.r[3].wrapping_add(0x000000AC));
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[31] = 0x80110340;
                p.r[6] = 0x00000046;
                p.cycles = cyc; p.pc = 0x80156C70; return;
            }
            0x80110340 => {
                cyc += 7;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000056C));
                p.r[5] = p.r32(p.r[28].wrapping_add(0x00000550));
                p.w32(p.r[3].wrapping_add(0x000000AC), p.r[2]);
                p.r[4] = p.r32(p.r[3].wrapping_add(0x000000B0));
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[31] = 0x8011035C;
                p.r[6] = 0x00000046;
                p.cycles = cyc; p.pc = 0x80156C70; return;
            }
            0x8011035C => {
                cyc += 10;
                p.r[3] = (p.r16(p.r[28].wrapping_add(0x0000017E)) as i16 as i32) as u32;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x0000056C));
                p.r[4] = p.r[3] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[4] = p.r[4] << 3;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[4] = p.r[4] << 3;
                p.w32(p.r[5].wrapping_add(0x000000B0), p.r[2]);
                p.r[31] = 0x80110384;
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x80110384 => {
                cyc += 27;
                p.r[4] = 0x80080000;
                p.r[4] = 0x80080081;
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
                p.r[2] = p.r32(p.r[6]);
                                p.r[4] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[4]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                if b_taken { p.cycles = cyc; p.pc = 0x801103F8; return; }
                cur_pc = 0x801103F0;
            }
            0x801103F0 => {
                cyc += 2;
                p.r[2] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.cycles = cyc; p.pc = 0x801103F8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801103f8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801103F8 => {
                cyc += 3;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[31] = 0x80110404;
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x80110404 => {
                cyc += 8;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000056C));
                                p.r[4] = p.r16(p.r[3].wrapping_add(0x000000A4)) as u32;
                p.r[5] = p.r[2];
                p.r[6] = 0x0000003C;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80110424;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80156B8C; return;
            }
            0x80110424 => {
                cyc += 7;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000056C));
                                p.r[4] = p.r[3].wrapping_add(0x000000A0);
                p.r[5] = p.r[3].wrapping_add(0x00000080);
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[31] = 0x80110440;
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x80110440 => {
                cyc += 12;
                p.r[7] = p.r32(p.r[28].wrapping_add(0x0000056C));
                p.r[8] = p.r32(p.r[28].wrapping_add(0x00000550));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[8]);
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[5] = p.r32(p.r[8].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[6] = p.r32(p.r[8].wrapping_add(0x00000008));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x80110474 } else { 0x80110470 };
            }
            0x80110470 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x80110474;
            }
            0x80110474 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80110484 } else { 0x80110480 };
            }
            0x80110480 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80110484;
            }
            0x80110484 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x80110494 } else { 0x80110490 };
            }
            0x80110490 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x80110494;
            }
            0x80110494 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801104D0 } else { 0x801104A0 };
            }
            0x801104A0 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x801104BC } else { 0x801104B8 };
            }
            0x801104B8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x801104BC;
            }
            0x801104BC => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80110580; return; }
                cur_pc = 0x801104C8;
            }
            0x801104C8 => {
                cyc += 2;
                cur_pc = 0x801104F8;
            }
            0x801104D0 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x801104EC } else { 0x801104E8 };
            }
            0x801104E8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x801104EC;
            }
            0x801104EC => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80110580; return; }
                cur_pc = 0x801104F8;
            }
            0x801104F8 => {
                cyc += 9;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x0000056C));
                p.r[7] = p.r32(p.r[28].wrapping_add(0x00000550));
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000008));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80110520 } else { 0x8011051C };
            }
            0x8011051C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80110520;
            }
            0x80110520 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x80110530 } else { 0x8011052C };
            }
            0x8011052C => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x80110530;
            }
            0x80110530 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8011054C } else { 0x8011053C };
            }
            0x8011053C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000008));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.cycles = cyc; p.pc = 0x8011055C; return;
            }
            0x8011054C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.cycles = cyc; p.pc = 0x8011055C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011055c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011055C => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80110568 } else { 0x80110564 };
            }
            0x80110564 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80110568;
            }
            0x80110568 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 20 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80110724; return; }
                cur_pc = 0x80110578;
            }
            0x80110578 => {
                cyc += 2;
                cur_pc = 0x801105B4;
            }
            0x80110580 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000056C));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000550));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[3]);
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x801105A4 } else { 0x801105A0 };
            }
            0x801105A0 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x801105A4;
            }
            0x801105A4 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 20 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80110724; return; }
                cur_pc = 0x801105B4;
            }
            0x801105B4 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000056C));
                p.r[5] = 0x00000000;
                p.r[31] = 0x801105C4;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x801116E0; return;
            }
            0x801105C4 => {
                cyc += 19;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x0000056C));
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x60FD9];
                p.r[2] = p.r32(p.r[5].wrapping_add(0x000000A8));
                p.r[4] = (p.r16(p.r[28].wrapping_add(0x00000184)) as i16 as i32) as u32;
                p.r[16] = 0x80180000;
                p.r[16] = 0x80183F70;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32_ram(0x60FDC, p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x000000AC));
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x60FDA];
                p.r[1] = 0x80180000;
                p.w32_ram(0x60FDE, 0u32);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x60FDD, p.r[2]);
                p.r[31] = 0x80110610;
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            0x80110610 => {
                cyc += 10;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000118));
                p.r[5] = 0x00000007;
                p.r[6] = p.r[16];
                p.r[31] = 0x80110638;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800E5628; return;
            }
            0x80110638 => {
                cyc += 3;
                p.r[4] = (p.r16(p.r[28].wrapping_add(0x00000184)) as i16 as i32) as u32;
                p.r[31] = 0x80110644;
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x80110644 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x000000B6)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8011075C; return; }
                cur_pc = 0x80110654;
            }
            0x80110654 => {
                cyc += 3;
                p.r[4] = (p.r16(p.r[28].wrapping_add(0x00000184)) as i16 as i32) as u32;
                p.r[31] = 0x80110660;
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x80110660 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x000000AA)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8011075C; return; }
                cur_pc = 0x80110670;
            }
            0x80110670 => {
                cyc += 3;
                p.r[4] = (p.r16(p.r[28].wrapping_add(0x00000184)) as i16 as i32) as u32;
                p.r[31] = 0x8011067C;
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x8011067C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x000000BD)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8011075C; return; }
                cur_pc = 0x8011068C;
            }
            0x8011068C => {
                cyc += 3;
                p.r[4] = (p.r16(p.r[28].wrapping_add(0x00000184)) as i16 as i32) as u32;
                p.r[31] = 0x80110698;
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x80110698 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x000000BF)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8011075C; return; }
                cur_pc = 0x801106A8;
            }
            0x801106A8 => {
                cyc += 3;
                p.r[4] = (p.r16(p.r[28].wrapping_add(0x00000184)) as i16 as i32) as u32;
                p.r[31] = 0x801106B4;
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x801106B4 => {
                cyc += 5;
                p.r[3] = 0x00000001;
                p.w8(p.r[2].wrapping_add(0x000000B6), p.r[3] as u8);
                p.r[4] = (p.r16(p.r[28].wrapping_add(0x00000184)) as i16 as i32) as u32;
                p.r[31] = 0x801106C8;
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x801106C8 => {
                cyc += 4;
                p.r[4] = (p.r16(p.r[28].wrapping_add(0x00000184)) as i16 as i32) as u32;
                p.w16(p.r[2].wrapping_add(0x0000016E), 0u32 as u16);
                p.r[31] = 0x801106D8;
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x801106D8 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000550));
                p.r[5] = 0x00000001;
                p.r[31] = 0x801106E8;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x80111D84; return;
            }
            0x801106E8 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000550));
                p.r[5] = 0x00000000;
                p.w32(p.r[16].wrapping_add(0x0000080C), p.r[2]);
                p.r[31] = 0x801106FC;
                p.cycles = cyc; p.pc = 0x80112100; return;
            }
            0x801106FC => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000550));
                p.r[31] = 0x80110708;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011160C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80110708(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80110708 => {
                cyc += 5;
                p.r[4] = 0x00000006;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[31] = 0x8011071C;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x8011071C => {
                cyc += 2;
                cur_pc = 0x8011075C;
            }
            0x80110724 => {
                cyc += 7;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x0000056C));
                                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000118));
                p.r[5] = 0xFFFFFFFF;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80110740;
                p.r[6] = p.r[6].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x80150A74; return;
            }
            0x80110740 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[2]);
                                let b_taken = p.r[2] == 0u32;
                p.r[5] = 0x00000000;
                cur_pc = if b_taken { 0x80110760 } else { 0x80110750 };
            }
            0x80110750 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000056C));
                p.r[31] = 0x8011075C;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x801116E0; return;
            }
            0x8011075C => {
                cyc += 1;
                p.w16(p.r[28].wrapping_add(0x00000548), 0u32 as u16);
                cur_pc = 0x80110760;
            }
            0x80110760 => {
                cyc += 11;
                p.r[7] = p.r32(p.r[28].wrapping_add(0x00000550));
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000073C));
                p.r[2] = p.r32(p.r[7]);
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000740));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000744));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x00000008));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x80110790 } else { 0x8011078C };
            }
            0x8011078C => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x80110790;
            }
            0x80110790 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x801107A0 } else { 0x8011079C };
            }
            0x8011079C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x801107A0;
            }
            0x801107A0 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x801107B0 } else { 0x801107AC };
            }
            0x801107AC => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x801107B0;
            }
            0x801107B0 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801107EC } else { 0x801107BC };
            }
            0x801107BC => {
                cyc += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000744));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x801107D8 } else { 0x801107D4 };
            }
            0x801107D4 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x801107D8;
            }
            0x801107D8 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80110898; return; }
                cur_pc = 0x801107E4;
            }
            0x801107E4 => {
                cyc += 2;
                cur_pc = 0x80110814;
            }
            0x801107EC => {
                cyc += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000740));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80110808 } else { 0x80110804 };
            }
            0x80110804 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80110808;
            }
            0x80110808 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80110898; return; }
                cur_pc = 0x80110814;
            }
            0x80110814 => {
                cyc += 8;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x00000550));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000740));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000744));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80110838 } else { 0x80110834 };
            }
            0x80110834 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80110838;
            }
            0x80110838 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x80110848; return; }
                cur_pc = 0x80110844;
            }
            0x80110844 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.cycles = cyc; p.pc = 0x80110848; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80110848(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80110848 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80110864 } else { 0x80110854 };
            }
            0x80110854 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000744));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x80110874;
            }
            0x80110864 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000740));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x80110874;
            }
            0x80110874 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80110880 } else { 0x8011087C };
            }
            0x8011087C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80110880;
            }
            0x80110880 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 500 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801108DC } else { 0x80110890 };
            }
            0x80110890 => {
                cyc += 2;
                cur_pc = 0x801108C8;
            }
            0x80110898 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000550));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000073C));
                p.r[2] = p.r32(p.r[2]);
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x801108B8 } else { 0x801108B4 };
            }
            0x801108B4 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x801108B8;
            }
            0x801108B8 => {
                cyc += 4;
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[3] = if (p.r[3] as i32) < 500 { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x801108DC } else { 0x801108C8 };
            }
            0x801108C8 => {
                cyc += 5;
                p.r[2] = (p.r16(p.r[28].wrapping_add(0x0000017E)) as i16 as i32) as u32;
                                p.r[2] = if (p.r[2] as i32) < 41 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801108E0 } else { 0x801108DC };
            }
            0x801108DC => {
                cyc += 1;
                p.w16(p.r[28].wrapping_add(0x00000548), 0u32 as u16);
                cur_pc = 0x801108E0;
            }
            0x801108E0 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[29] = p.r[29].wrapping_add(0x00000070);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801108F8 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000056C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000011C));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011090C => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000056C));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80110918 => {
                cyc += 17;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r16(p.r[29].wrapping_add(0x00000044)) as u32;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.r[22] = p.r8(p.r[29].wrapping_add(0x00000048)) as u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.r[31] = 0x8011095C;
                p.r[18] = p.r[7];
                p.cycles = cyc; p.pc = 0x80110BA8; return;
            }
            0x8011095C => {
                cyc += 3;
                p.r[3] = p.r[2];
                let b_taken = p.r[3] != 0u32;
                p.op_mult(p.r[18], p.r[17]);
                cur_pc = if b_taken { 0x80110970 } else { 0x80110968 };
            }
            0x80110968 => {
                cyc += 2;
                p.r[2] = 0x00000000;
                cur_pc = 0x80110A14;
            }
            0x80110970 => {
                cyc += 19;
                p.r[2] = if (p.r[20] as i32) < 96 { 1 } else { 0 };
                p.w8(p.r[3].wrapping_add(0x00000009), p.r[17] as u8);
                p.r[8] = p.lo;
                p.w8(p.r[3].wrapping_add(0x0000000B), p.r[8] as u8);
                p.w32(p.r[3].wrapping_add(0x00000010), p.r[21]);
                p.w8(p.r[3].wrapping_add(0x0000000A), 0u32 as u8);
                p.w8(p.r[3].wrapping_add(0x00000008), p.r[20] as u8);
                p.w8(p.r[3].wrapping_add(0x00000006), p.r[19] as u8);
                p.w16(p.r[3].wrapping_add(0x0000000C), 0u32 as u16);
                p.w8(p.r[3], 0u32 as u8);
                p.w8(p.r[3].wrapping_add(0x00000002), 0u32 as u8);
                p.w8(p.r[3].wrapping_add(0x00000003), 0u32 as u8);
                p.w8(p.r[3].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), 0u32 as u8);
                p.w32(p.r[3].wrapping_add(0x00000020), 0u32);
                p.w32(p.r[3].wrapping_add(0x00000024), 0u32);
                p.w32(p.r[3].wrapping_add(0x00000028), 0u32);
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801109E0 } else { 0x801109BC };
            }
            0x801109BC => {
                cyc += 9;
                p.r[2] = p.r32(p.r[16]);
                                p.w32(p.r[3].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.w32(p.r[3].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                cur_pc = 0x80110A04;
            }
            0x801109E0 => {
                cyc += 9;
                p.r[2] = p.r32(p.r[16]);
                                p.w32(p.r[3].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.w32(p.r[3].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(0x00000078);
                cur_pc = 0x80110A04;
            }
            0x80110A04 => {
                cyc += 4;
                p.w32(p.r[3].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r[3];
                p.w32(p.r[2].wrapping_add(0x0000002C), p.r[16]);
                p.w8(p.r[2].wrapping_add(0x00000001), p.r[22] as u8);
                cur_pc = 0x80110A14;
            }
            0x80110A14 => {
                cyc += 11;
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80110A40 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000188));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x00000188), p.r[2]);
                p.r[31] = 0x80110A5C;
                p.cycles = cyc; p.pc = 0x80112E58; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80110a5c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80110A5C => {
                cyc += 2;
                p.r[6] = 0x00000000;
                p.r[5] = 0x00000000;
                cur_pc = 0x80110A64;
            }
            0x80110A64 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80185144;
                p.r[4] = p.r[5].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 24;
                let b_taken = (p.r[2] as i32) < 0;
                cur_pc = if b_taken { 0x80110B88 } else { 0x80110A84 };
            }
            0x80110A84 => {
                cyc += 29;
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
                cur_pc = if b_taken { 0x80110B88 } else { 0x80110AF8 };
            }
            0x80110AF8 => {
                cyc += 7;
                p.r[3] = p.r16(p.r[4].wrapping_add(0x0000000C)) as u32;
                                p.r[2] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.r[3] = p.r[3] << 16;
                p.w16(p.r[4].wrapping_add(0x0000000C), p.r[2] as u16);
                let b_taken = (p.r[3] as i32) <= 0;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x80110B20 } else { 0x80110B14 };
            }
            0x80110B14 => {
                cyc += 3;
                p.w8(p.r[4].wrapping_add(0x0000000A), 0u32 as u8);
                cur_pc = 0x80110B24;
            }
            0x80110B20 => {
                cyc += 1;
                p.w8(p.r[4].wrapping_add(0x0000000A), p.r[2] as u8);
                cur_pc = 0x80110B24;
            }
            0x80110B24 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000000C)) as u32;
                p.r[3] = 0x00000001;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80110B88 } else { 0x80110B3C };
            }
            0x80110B3C => {
                cyc += 5;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.r[2] = 0x80180000;
                p.r[2] = 0x80186F64;
                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x80110B78 } else { 0x80110B50 };
            }
            0x80110B50 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.r[2] = 0x80180000;
                p.r[2] = 0x80186FE4;
                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x80110B78 } else { 0x80110B64 };
            }
            0x80110B64 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.r[2] = 0x80180000;
                p.r[2] = 0x80187064;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x80110B88 } else { 0x80110B78 };
            }
            0x80110B78 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000B)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000010);
                p.w8(p.r[4].wrapping_add(0x0000000B), p.r[2] as u8);
                cur_pc = 0x80110B88;
            }
            0x80110B88 => {
                cyc += 4;
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[2] = if (p.r[6] as i32) < 150 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x00000030);
                cur_pc = if b_taken { 0x80110A64 } else { 0x80110B98 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80110B98 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80110BA8 => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80185144;
                cur_pc = 0x80110BB4;
            }
            0x80110BB4 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[3].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 24;
                let b_taken = (p.r[2] as i32) < 0;
                p.r[2] = p.r[3];
                cur_pc = if b_taken { 0x80110BDC } else { 0x80110BC8 };
            }
            0x80110BC8 => {
                cyc += 4;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 150 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000030);
                cur_pc = if b_taken { 0x80110BB4 } else { 0x80110BD8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80110BD8 => {
                cyc += 1;
                p.r[2] = 0x00000000;
                cur_pc = 0x80110BDC;
            }
            0x80110BDC => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80110BE4 => {
                cyc += 20;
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
                p.r[8] = p.r32(p.r[8]);
                p.r[5] = p.r[29].wrapping_add(0x00000030);
                p.r[6] = p.r[29].wrapping_add(0x00000034);
                p.r[31] = 0x80110C34;
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[8]);
                p.cycles = cyc; p.pc = 0x80156614; return;
            }
            0x80110C34 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[31] = 0x80110C40;
                p.cycles = cyc; p.pc = 0x801555FC; return;
            }
            0x80110C40 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[31] = 0x80110C4C;
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[2]);
                p.cycles = cyc; p.pc = 0x80155634; return;
            }
            0x80110C4C => {
                cyc += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[31] = 0x80110C5C;
                p.w32(p.r[29].wrapping_add(0x00000078), p.r[2]);
                p.cycles = cyc; p.pc = 0x80112F6C; return;
            }
            0x80110C5C => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[31] = 0x80110C68;
                p.cycles = cyc; p.pc = 0x80156694; return;
            }
            0x80110C68 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[31] = 0x80110C74;
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[2]);
                p.cycles = cyc; p.pc = 0x801566B0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80110c74(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80110C74 => {
                cyc += 3;
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000048), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000080), 0u32);
                cur_pc = 0x80110C80;
            }
            0x80110C80 => {
                cyc += 7;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000080));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[8]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x0000514E)) as i8 as i32) as u32;
                                let b_taken = (p.r[2] as i32) < 0;
                if b_taken { p.cycles = cyc; p.pc = 0x801112AC; return; }
                cur_pc = 0x80110C9C;
            }
            0x80110C9C => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80185144;
                p.r[16] = p.r[8].wrapping_add(p.r[2]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000040));
                                let b_taken = (p.r[8] as i32) <= 0;
                cur_pc = if b_taken { 0x80110CE0 } else { 0x80110CB8 };
            }
            0x80110CB8 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000A)) as u32;
                p.r[3] = 0x00000001;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80110CE0 } else { 0x80110CD0 };
            }
            0x80110CD0 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801112A8; return; }
                cur_pc = 0x80110CE0;
            }
            0x80110CE0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80110D1C } else { 0x80110CF0 };
            }
            0x80110CF0 => {
                cyc += 11;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.r[2] = p.r32(p.r[2]);
                                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.w32(p.r[16].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[2]);
                cur_pc = 0x80110D1C;
            }
            0x80110D1C => {
                cyc += 19;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[3] = p.r32(p.r[8]);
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
                p.cycles = cyc; p.pc = 0x80153FE4; return;
            }
            0x80110D68 => {
                cyc += 5;
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.r[2] = if (p.r[22] as i32) < -32 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[22] as i32) < 32001 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x801112A8; return; }
                cur_pc = 0x80110D7C;
            }
            0x80110D7C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[22] as i32) < 8 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x801112A8; return; }
                cur_pc = 0x80110D84;
            }
            0x80110D84 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801112A8; return; }
                cur_pc = 0x80110D8C;
            }
            0x80110D8C => {
                cyc += 17;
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
                cur_pc = if b_taken { 0x80110DD4 } else { 0x80110DD0 };
            }
            0x80110DD0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80110DD0); return;
            }
            0x80110DD4 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[22] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x80110DEC } else { 0x80110DE0 };
            }
            0x80110DE0 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x80110DEC } else { 0x80110DE8 };
            }
            0x80110DE8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80110DE8); return;
            }
            0x80110DEC => {
                cyc += 6;
                p.r[2] = p.lo;
                                p.r[23] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[23] as i32) < 513 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80110E08 } else { 0x80110E04 };
            }
            0x80110E04 => {
                cyc += 1;
                p.r[23] = 0x00000200;
                cur_pc = 0x80110E08;
            }
            0x80110E08 => {
                cyc += 2;
                let b_taken = (p.r[23] as i32) > 0;
                cur_pc = if b_taken { 0x80110E14 } else { 0x80110E10 };
            }
            0x80110E10 => {
                cyc += 1;
                p.r[23] = 0x00000001;
                cur_pc = 0x80110E14;
            }
            0x80110E14 => {
                cyc += 10;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000070));
                                p.op_mult(p.r[2], p.r[8]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[22]);
                let b_taken = p.r[22] != 0u32;
                cur_pc = if b_taken { 0x80110E40 } else { 0x80110E3C };
            }
            0x80110E3C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80110E3C); return;
            }
            0x80110E40 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[22] != p.r[1];
                p.r[1] = 0x80000000;
                if b_taken { p.cycles = cyc; p.pc = 0x80110E58; return; }
                cur_pc = 0x80110E4C;
            }
            0x80110E4C => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                p.cycles = cyc; p.pc = if b_taken { 0x80110E58 } else { 0x80110E54 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80110e54(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80110E54 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80110E54); return;
            }
            0x80110E58 => {
                cyc += 11;
                p.r[6] = p.lo;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.op_mult(p.r[2], p.r[8]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[22]);
                let b_taken = p.r[22] != 0u32;
                cur_pc = if b_taken { 0x80110E88 } else { 0x80110E84 };
            }
            0x80110E84 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80110E84); return;
            }
            0x80110E88 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[22] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x80110EA0 } else { 0x80110E94 };
            }
            0x80110E94 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x80110EA0 } else { 0x80110E9C };
            }
            0x80110E9C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80110E9C); return;
            }
            0x80110EA0 => {
                cyc += 13;
                p.r[5] = p.lo;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[17] = p.r[22];
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[3] = p.r[3] << 24;
                p.r[3] = ((p.r[3] as i32) >> 24) as u32;
                p.r[22] = ((p.r[22] as i32) >> 3) as u32;
                p.r[30] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = 0x00000001;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                let b_taken = p.r[3] != p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[4]);
                cur_pc = if b_taken { 0x80110EDC } else { 0x80110ED4 };
            }
            0x80110ED4 => {
                cyc += 2;
                p.r[22] = p.r[22].wrapping_add(0xFFFFFFF8);
                cur_pc = 0x80110EF8;
            }
            0x80110EDC => {
                cyc += 6;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[3] = 0x00000008;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80110EF8 } else { 0x80110EF4 };
            }
            0x80110EF4 => {
                cyc += 1;
                p.r[22] = 0x00000008;
                cur_pc = 0x80110EF8;
            }
            0x80110EF8 => {
                cyc += 2;
                let b_taken = (p.r[22] as i32) >= 0;
                p.r[2] = p.r[30].wrapping_add(0x00000063);
                cur_pc = if b_taken { 0x80110F04 } else { 0x80110F00 };
            }
            0x80110F00 => {
                cyc += 1;
                p.r[22] = 0x00000000;
                cur_pc = 0x80110F04;
            }
            0x80110F04 => {
                cyc += 3;
                p.r[2] = if p.r[2] < 0x0000044B { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801112A8; return; }
                cur_pc = 0x80110F10;
            }
            0x80110F10 => {
                cyc += 6;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000050));
                                p.r[2] = p.r[8].wrapping_add(0x00000063);
                p.r[2] = if p.r[2] < 0x0000044B { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801112A8; return; }
                cur_pc = 0x80110F28;
            }
            0x80110F28 => {
                cyc += 9;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000038));
                                p.r[21] = p.r32(p.r[8].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[8].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x0000000C));
                p.r[2] = p.r[2].wrapping_add(0x000000A0);
                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801112A8; return; }
                cur_pc = 0x80110F4C;
            }
            0x80110F4C => {
                cyc += 20;
                p.r[2] = p.r32(p.r[8].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(0x000000A0);
                p.w32(p.r[8].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0x00000009;
                p.w8(p.r[21].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x0000002C;
                p.w8(p.r[21].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = p.r8(p.r[21].wrapping_add(0x00000007)) as u32;
                                p.r[2] = p.r[2] | 0x2;
                p.w8(p.r[21].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = p.r8(p.r[21].wrapping_add(0x00000007)) as u32;
                                p.r[2] = p.r[2] | 0x1;
                p.w8(p.r[21].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80110FD0 } else { 0x80110F9C };
            }
            0x80110F9C => {
                cyc += 13;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x00000007)) as u32;
                                p.r[2] = p.r[2] & 0xFE;
                p.w8(p.r[21].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000003)) as u32;
                                p.w8(p.r[21].wrapping_add(0x00000004), p.r[2] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000004)) as u32;
                                p.w8(p.r[21].wrapping_add(0x00000005), p.r[2] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000005)) as u32;
                                p.w8(p.r[21].wrapping_add(0x00000006), p.r[2] as u8);
                cur_pc = 0x80110FD0;
            }
            0x80110FD0 => {
                cyc += 8;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = p.r8(p.r[16].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000009)) as u32;
                p.r[4] = p.r[4] << 24;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.op_div(p.r[4], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80110FF4 } else { 0x80110FF0 };
            }
            0x80110FF0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80110FF0); return;
            }
            0x80110FF4 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x8011100C } else { 0x80111000 };
            }
            0x80111000 => {
                cyc += 2;
                let b_taken = p.r[4] != p.r[1];
                cur_pc = if b_taken { 0x8011100C } else { 0x80111008 };
            }
            0x80111008 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80111008); return;
            }
            0x8011100C => {
                cyc += 47;
                p.r[4] = p.lo;
                                p.r[4] = p.r[4] << 3;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[2] = p.r8(p.r[4]) as u32;
                                p.w8(p.r[21].wrapping_add(0x0000000C), p.r[2] as u8);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[21].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = p.r8(p.r[4].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w8(p.r[21].wrapping_add(0x00000014), p.r[2] as u8);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[21].wrapping_add(0x00000015), p.r[2] as u8);
                p.r[2] = p.r8(p.r[4]) as u32;
                                p.w8(p.r[21].wrapping_add(0x0000001C), p.r[2] as u8);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000001)) as u32;
                p.r[3] = p.r8(p.r[4].wrapping_add(0x00000003)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w8(p.r[21].wrapping_add(0x0000001D), p.r[2] as u8);
                p.r[2] = p.r8(p.r[4]) as u32;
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
                p.r[2] = p.r8(p.r[16]) as u32;
                p.r[3] = 0x00000001;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[30].wrapping_sub(p.r[23]);
                if b_taken { p.cycles = cyc; p.pc = 0x80111260; return; }
                cur_pc = 0x801110C8;
            }
            0x801110C8 => {
                cyc += 22;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[3] = p.r32(p.r[8]);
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
                p.cycles = cyc; p.pc = 0x80153FE4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80111120(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80111120 => {
                cyc += 10;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000078));
                                p.op_mult(p.r[2], p.r[8]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[17]);
                let b_taken = p.r[17] != 0u32;
                cur_pc = if b_taken { 0x8011114C } else { 0x80111148 };
            }
            0x80111148 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80111148); return;
            }
            0x8011114C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[17] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x80111164 } else { 0x80111158 };
            }
            0x80111158 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x80111164 } else { 0x80111160 };
            }
            0x80111160 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80111160); return;
            }
            0x80111164 => {
                cyc += 11;
                p.r[4] = p.lo;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000070));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.op_mult(p.r[2], p.r[8]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[17]);
                let b_taken = p.r[17] != 0u32;
                cur_pc = if b_taken { 0x80111194 } else { 0x80111190 };
            }
            0x80111190 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80111190); return;
            }
            0x80111194 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[17] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x801111AC } else { 0x801111A0 };
            }
            0x801111A0 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x801111AC } else { 0x801111A8 };
            }
            0x801111A8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801111A8); return;
            }
            0x801111AC => {
                cyc += 9;
                p.r[3] = p.lo;
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r[19].wrapping_add(p.r[4]);
                p.r[4] = p.r[19].wrapping_sub(p.r[8]);
                p.r[18] = p.r[18].wrapping_add(p.r[3]);
                p.r[31] = 0x801111D0;
                p.r[5] = p.r[18].wrapping_sub(p.r[30]);
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x801111D0 => {
                cyc += 3;
                p.r[17] = p.r[2].wrapping_add(0x00000200);
                p.r[31] = 0x801111DC;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8013F33C; return;
            }
            0x801111DC => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x801111E8;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x801111E8 => {
                cyc += 6;
                p.r[16] = p.r[16].wrapping_sub(p.r[2]);
                p.op_mult(p.r[16], p.r[23]);
                p.r[4] = p.r[17];
                p.r[3] = p.lo;
                p.r[31] = 0x80111200;
                p.r[20] = ((p.r[3] as i32) >> 12) as u32;
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x80111200 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x8011120C;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8013F33C; return;
            }
            0x8011120C => {
                cyc += 21;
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
                cur_pc = 0x80111290;
            }
            0x80111260 => {
                cyc += 12;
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
                cur_pc = 0x80111290;
            }
            0x80111290 => {
                cyc += 6;
                p.w16(p.r[21].wrapping_add(0x00000022), p.r[3] as u16);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[4] = p.r[22] << 2;
                p.r[5] = p.r[21];
                p.r[31] = 0x801112A8;
                p.r[4] = p.r[8].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x801112A8 => {
                cyc += 1;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000080));
                cur_pc = 0x801112AC;
            }
            0x801112AC => {
                cyc += 9;
                                p.r[8] = p.r[8].wrapping_add(0x00000030);
                p.w32(p.r[29].wrapping_add(0x00000080), p.r[8]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000048));
                                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[2] = if (p.r[8] as i32) < 150 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[8]);
                if b_taken { p.cycles = cyc; p.pc = 0x80110C80; return; }
                cur_pc = 0x801112D0;
            }
            0x801112D0 => {
                cyc += 17;
                p.r[3] = p.r8(p.r[28].wrapping_add(0x0000018C)) as u32;
                p.r[2] = 0x00000001;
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80111314 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80186EE4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x00000001;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0x00000005;
                p.r[6] = 0x00000001;
                p.r[7] = 0x00000004;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80111348;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            0x80111348 => {
                cyc += 3;
                p.r[3] = p.r[2];
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x00000003;
                if b_taken { p.cycles = cyc; p.pc = 0x80111374; return; }
                cur_pc = 0x80111354;
            }
            0x80111354 => {
                cyc += 8;
                p.w32(p.r[3].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0x00000001;
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0xFFFFFFFF;
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x00000075;
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), 0u32 as u8);
                p.cycles = cyc; p.pc = 0x80111374; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80111374(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80111374 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80111384 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80186EE4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x00000001;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0x00000005;
                p.r[6] = 0x00000001;
                p.r[7] = 0x00000004;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x801113B8;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            0x801113B8 => {
                cyc += 3;
                p.r[3] = p.r[2];
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x00000003;
                cur_pc = if b_taken { 0x801113E4 } else { 0x801113C4 };
            }
            0x801113C4 => {
                cyc += 8;
                p.w32(p.r[3].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0x00000001;
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0x00000014;
                p.w8(p.r[3].wrapping_add(0x00000003), 0u32 as u8);
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.r[2] = 0x00000064;
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                cur_pc = 0x801113E4;
            }
            0x801113E4 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801113F4 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80186EE4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x00000001;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0x00000005;
                p.r[6] = 0x00000001;
                p.r[7] = 0x00000004;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80111428;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            0x80111428 => {
                cyc += 3;
                p.r[3] = p.r[2];
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x00000003;
                cur_pc = if b_taken { 0x80111454 } else { 0x80111434 };
            }
            0x80111434 => {
                cyc += 8;
                p.w32(p.r[3].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0x00000001;
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0xFFFFFFFF;
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0xFFFFFF96;
                p.w8(p.r[3].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                cur_pc = 0x80111454;
            }
            0x80111454 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80111464 => {
                cyc += 10;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000188));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.r[2] = if (p.r[2] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                cur_pc = if b_taken { 0x801114EC } else { 0x8011148C };
            }
            0x8011148C => {
                cyc += 2;
                p.r[31] = 0x80111494;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x80111494 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x801114C4 } else { 0x8011149C };
            }
            0x8011149C => {
                cyc += 2;
                p.r[31] = 0x801114A4;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x801114A4 => {
                cyc += 2;
                p.r[31] = 0x801114AC;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x801114AC => {
                cyc += 2;
                p.r[31] = 0x801114B4;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x801114B4 => {
                cyc += 4;
                p.r[4] = 0x00000008;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                cur_pc = 0x801114E0;
            }
            0x801114C4 => {
                cyc += 2;
                p.r[31] = 0x801114CC;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x801114CC => {
                cyc += 2;
                p.r[31] = 0x801114D4;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x801114D4 => {
                cyc += 3;
                p.r[4] = 0x00000008;
                p.r[5] = p.r[2];
                p.r[6] = 0x00000000;
                cur_pc = 0x801114E0;
            }
            0x801114E0 => {
                cyc += 2;
                p.r[31] = 0x801114E8;
                p.r[7] = 0x0000004B;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x801114E8 => {
                cyc += 1;
                p.w32(p.r[28].wrapping_add(0x00000188), 0u32);
                cur_pc = 0x801114EC;
            }
            0x801114EC => {
                cyc += 12;
                p.r[4] = p.r[17];
                p.r[5] = 0x00000006;
                p.r[6] = 0x00000002;
                p.r[7] = 0x00000010;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80186DE4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r[18] & 0xFF;
                p.r[31] = 0x8011151C;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            0x8011151C => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80111538 => {
                cyc += 10;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000188));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.r[2] = if (p.r[2] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.cycles = cyc; p.pc = if b_taken { 0x801115C0 } else { 0x80111560 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80111560(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80111560 => {
                cyc += 2;
                p.r[31] = 0x80111568;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x80111568 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x80111598 } else { 0x80111570 };
            }
            0x80111570 => {
                cyc += 2;
                p.r[31] = 0x80111578;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x80111578 => {
                cyc += 2;
                p.r[31] = 0x80111580;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x80111580 => {
                cyc += 2;
                p.r[31] = 0x80111588;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x80111588 => {
                cyc += 4;
                p.r[4] = 0x00000008;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                cur_pc = 0x801115B4;
            }
            0x80111598 => {
                cyc += 2;
                p.r[31] = 0x801115A0;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x801115A0 => {
                cyc += 2;
                p.r[31] = 0x801115A8;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x801115A8 => {
                cyc += 3;
                p.r[4] = 0x00000008;
                p.r[5] = p.r[2];
                p.r[6] = 0x00000000;
                cur_pc = 0x801115B4;
            }
            0x801115B4 => {
                cyc += 2;
                p.r[31] = 0x801115BC;
                p.r[7] = 0x0000004B;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x801115BC => {
                cyc += 1;
                p.w32(p.r[28].wrapping_add(0x00000188), 0u32);
                cur_pc = 0x801115C0;
            }
            0x801115C0 => {
                cyc += 12;
                p.r[4] = p.r[17];
                p.r[5] = 0x0000000C;
                p.r[6] = 0x00000002;
                p.r[7] = 0x00000010;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80186DE4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r[18] & 0xFF;
                p.r[31] = 0x801115F0;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            0x801115F0 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011160C => {
                cyc += 10;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000188));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.r[2] = if (p.r[2] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                if b_taken { p.cycles = cyc; p.pc = 0x80111694; return; }
                cur_pc = 0x80111634;
            }
            0x80111634 => {
                cyc += 2;
                p.r[31] = 0x8011163C;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x8011163C => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x8011166C } else { 0x80111644 };
            }
            0x80111644 => {
                cyc += 2;
                p.r[31] = 0x8011164C;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x8011164C => {
                cyc += 2;
                p.r[31] = 0x80111654;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x80111654 => {
                cyc += 2;
                p.r[31] = 0x8011165C;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x8011165C => {
                cyc += 4;
                p.r[4] = 0x00000008;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                cur_pc = 0x80111688;
            }
            0x8011166C => {
                cyc += 2;
                p.r[31] = 0x80111674;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x80111674 => {
                cyc += 2;
                p.r[31] = 0x8011167C;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x8011167C => {
                cyc += 3;
                p.r[4] = 0x00000008;
                p.r[5] = p.r[2];
                p.r[6] = 0x00000000;
                cur_pc = 0x80111688;
            }
            0x80111688 => {
                cyc += 2;
                p.r[31] = 0x80111690;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80111690(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80111690 => {
                cyc += 1;
                p.w32(p.r[28].wrapping_add(0x00000188), 0u32);
                cur_pc = 0x80111694;
            }
            0x80111694 => {
                cyc += 12;
                p.r[4] = p.r[17];
                p.r[5] = 0x00000018;
                p.r[6] = 0x00000002;
                p.r[7] = 0x00000010;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80186DE4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r[18] & 0xFF;
                p.r[31] = 0x801116C4;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            0x801116C4 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801116E0 => {
                cyc += 10;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000188));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.r[2] = if (p.r[2] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                cur_pc = if b_taken { 0x80111768 } else { 0x80111708 };
            }
            0x80111708 => {
                cyc += 2;
                p.r[31] = 0x80111710;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x80111710 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x80111740 } else { 0x80111718 };
            }
            0x80111718 => {
                cyc += 2;
                p.r[31] = 0x80111720;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x80111720 => {
                cyc += 2;
                p.r[31] = 0x80111728;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x80111728 => {
                cyc += 2;
                p.r[31] = 0x80111730;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x80111730 => {
                cyc += 4;
                p.r[4] = 0x00000007;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                cur_pc = 0x8011175C;
            }
            0x80111740 => {
                cyc += 2;
                p.r[31] = 0x80111748;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x80111748 => {
                cyc += 2;
                p.r[31] = 0x80111750;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x80111750 => {
                cyc += 3;
                p.r[4] = 0x00000007;
                p.r[5] = p.r[2];
                p.r[6] = 0x00000000;
                cur_pc = 0x8011175C;
            }
            0x8011175C => {
                cyc += 2;
                p.r[31] = 0x80111764;
                p.r[7] = 0x0000004B;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x80111764 => {
                cyc += 1;
                p.w32(p.r[28].wrapping_add(0x00000188), 0u32);
                cur_pc = 0x80111768;
            }
            0x80111768 => {
                cyc += 12;
                p.r[4] = p.r[17];
                p.r[5] = 0x00000030;
                p.r[6] = 0x00000002;
                p.r[7] = 0x00000010;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80186DE4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r[18] & 0xFF;
                p.r[31] = 0x80111798;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            0x80111798 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801117B4 => {
                cyc += 10;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000188));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.r[2] = if (p.r[2] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                if b_taken { p.cycles = cyc; p.pc = 0x8011183C; return; }
                cur_pc = 0x801117DC;
            }
            0x801117DC => {
                cyc += 2;
                p.r[31] = 0x801117E4;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x801117E4 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x80111814; return; }
                cur_pc = 0x801117EC;
            }
            0x801117EC => {
                cyc += 2;
                p.r[31] = 0x801117F4;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x801117F4 => {
                cyc += 2;
                p.r[31] = 0x801117FC;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x801117FC => {
                cyc += 2;
                p.r[31] = 0x80111804;
                p.r[16] = p.r[2] >> 1;
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x80111804 => {
                cyc += 4;
                p.r[4] = 0x00000007;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.cycles = cyc; p.pc = 0x80111830; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80111814(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80111814 => {
                cyc += 2;
                p.r[31] = 0x8011181C;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x8011181C => {
                cyc += 2;
                p.r[31] = 0x80111824;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x80111824 => {
                cyc += 3;
                p.r[4] = 0x00000007;
                p.r[5] = p.r[2] >> 1;
                p.r[6] = 0x00000000;
                cur_pc = 0x80111830;
            }
            0x80111830 => {
                cyc += 2;
                p.r[31] = 0x80111838;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x80111838 => {
                cyc += 1;
                p.w32(p.r[28].wrapping_add(0x00000188), 0u32);
                cur_pc = 0x8011183C;
            }
            0x8011183C => {
                cyc += 12;
                p.r[4] = p.r[17];
                p.r[5] = 0x00000060;
                p.r[6] = 0x00000001;
                p.r[7] = 0x00000010;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80186DE4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r[18] & 0xFF;
                p.r[31] = 0x8011186C;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            0x8011186C => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80111888 => {
                cyc += 10;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000188));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.r[2] = if (p.r[2] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                cur_pc = if b_taken { 0x80111910 } else { 0x801118B0 };
            }
            0x801118B0 => {
                cyc += 2;
                p.r[31] = 0x801118B8;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x801118B8 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x801118E8 } else { 0x801118C0 };
            }
            0x801118C0 => {
                cyc += 2;
                p.r[31] = 0x801118C8;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x801118C8 => {
                cyc += 2;
                p.r[31] = 0x801118D0;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x801118D0 => {
                cyc += 2;
                p.r[31] = 0x801118D8;
                p.r[16] = p.r[2] >> 1;
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x801118D8 => {
                cyc += 4;
                p.r[4] = 0x00000007;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                cur_pc = 0x80111904;
            }
            0x801118E8 => {
                cyc += 2;
                p.r[31] = 0x801118F0;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x801118F0 => {
                cyc += 2;
                p.r[31] = 0x801118F8;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x801118F8 => {
                cyc += 3;
                p.r[4] = 0x00000007;
                p.r[5] = p.r[2] >> 1;
                p.r[6] = 0x00000000;
                cur_pc = 0x80111904;
            }
            0x80111904 => {
                cyc += 2;
                p.r[31] = 0x8011190C;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x8011190C => {
                cyc += 1;
                p.w32(p.r[28].wrapping_add(0x00000188), 0u32);
                cur_pc = 0x80111910;
            }
            0x80111910 => {
                cyc += 12;
                p.r[4] = p.r[17];
                p.r[5] = 0x000000C0;
                p.r[6] = 0x00000001;
                p.r[7] = 0x00000010;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80186DE4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x00000008;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r[18] & 0xFF;
                p.r[31] = 0x80111940;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            0x80111940 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011195C => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80186E64;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x00000001;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0x0000000C;
                p.r[6] = 0x00000002;
                p.r[7] = 0x00000010;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80111990;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            0x80111990 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801119A0 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80186E64;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x00000001;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0x00000018;
                p.r[6] = 0x00000002;
                p.r[7] = 0x00000010;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x801119D4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801119d4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801119D4 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801119E4 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80186E64;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x00000001;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0x00000030;
                p.r[6] = 0x00000002;
                p.r[7] = 0x00000010;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80111A18;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            0x80111A18 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80111A28 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80186E64;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x00000001;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0x00000060;
                p.r[6] = 0x00000002;
                p.r[7] = 0x00000010;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80111A5C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            0x80111A5C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80111A6C => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80186E64;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x00000001;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0x00000060;
                p.r[6] = 0x00000001;
                p.r[7] = 0x00000010;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80111AA0;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            0x80111AA0 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80111AB0 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80187064;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x00000001;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0x00000010;
                p.r[6] = 0x00000002;
                p.r[7] = 0x00000010;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80111AE4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            0x80111AE4 => {
                cyc += 3;
                p.r[3] = p.r[2];
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x80111B10 } else { 0x80111AF0 };
            }
            0x80111AF0 => {
                cyc += 8;
                p.r[2] = 0x00000006;
                p.w32(p.r[3].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0x00000001;
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0x00000064;
                p.w8(p.r[3].wrapping_add(0x00000003), 0u32 as u8);
                p.w8(p.r[3].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                cur_pc = 0x80111B10;
            }
            0x80111B10 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r[3];
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80111B20 => {
                cyc += 10;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000188));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.r[2] = if (p.r[2] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                cur_pc = if b_taken { 0x80111BA8 } else { 0x80111B48 };
            }
            0x80111B48 => {
                cyc += 2;
                p.r[31] = 0x80111B50;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x80111B50 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x80111B80 } else { 0x80111B58 };
            }
            0x80111B58 => {
                cyc += 2;
                p.r[31] = 0x80111B60;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x80111B60 => {
                cyc += 2;
                p.r[31] = 0x80111B68;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x80111B68 => {
                cyc += 2;
                p.r[31] = 0x80111B70;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x80111B70 => {
                cyc += 4;
                p.r[4] = 0x00000008;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                cur_pc = 0x80111B9C;
            }
            0x80111B80 => {
                cyc += 2;
                p.r[31] = 0x80111B88;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x80111B88 => {
                cyc += 2;
                p.r[31] = 0x80111B90;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x80111B90 => {
                cyc += 3;
                p.r[4] = 0x00000008;
                p.r[5] = p.r[2];
                p.r[6] = 0x00000000;
                cur_pc = 0x80111B9C;
            }
            0x80111B9C => {
                cyc += 2;
                p.r[31] = 0x80111BA4;
                p.r[7] = 0x0000004B;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x80111BA4 => {
                cyc += 1;
                p.w32(p.r[28].wrapping_add(0x00000188), 0u32);
                cur_pc = 0x80111BA8;
            }
            0x80111BA8 => {
                cyc += 12;
                p.r[4] = p.r[17];
                p.r[5] = 0x00000010;
                p.r[6] = 0x00000002;
                p.r[7] = 0x00000010;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80187064;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r[18] & 0xFF;
                p.r[31] = 0x80111BD8;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80111bd8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80111BD8 => {
                cyc += 3;
                p.r[3] = p.r[2];
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x00000006;
                cur_pc = if b_taken { 0x80111C04 } else { 0x80111BE4 };
            }
            0x80111BE4 => {
                cyc += 8;
                p.w32(p.r[3].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0x00000001;
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0xFFFFFFFF;
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0xFFFFFF96;
                p.w8(p.r[3].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                cur_pc = 0x80111C04;
            }
            0x80111C04 => {
                cyc += 8;
                p.r[2] = p.r[3];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80111C24 => {
                cyc += 10;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000188));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.r[2] = if (p.r[2] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                cur_pc = if b_taken { 0x80111CAC } else { 0x80111C4C };
            }
            0x80111C4C => {
                cyc += 2;
                p.r[31] = 0x80111C54;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x80111C54 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x80111C84 } else { 0x80111C5C };
            }
            0x80111C5C => {
                cyc += 2;
                p.r[31] = 0x80111C64;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x80111C64 => {
                cyc += 2;
                p.r[31] = 0x80111C6C;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x80111C6C => {
                cyc += 2;
                p.r[31] = 0x80111C74;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x80111C74 => {
                cyc += 4;
                p.r[4] = 0x00000008;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                cur_pc = 0x80111CA0;
            }
            0x80111C84 => {
                cyc += 2;
                p.r[31] = 0x80111C8C;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x80111C8C => {
                cyc += 2;
                p.r[31] = 0x80111C94;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x80111C94 => {
                cyc += 3;
                p.r[4] = 0x00000008;
                p.r[5] = p.r[2];
                p.r[6] = 0x00000000;
                cur_pc = 0x80111CA0;
            }
            0x80111CA0 => {
                cyc += 2;
                p.r[31] = 0x80111CA8;
                p.r[7] = 0x0000004B;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x80111CA8 => {
                cyc += 1;
                p.w32(p.r[28].wrapping_add(0x00000188), 0u32);
                cur_pc = 0x80111CAC;
            }
            0x80111CAC => {
                cyc += 12;
                p.r[4] = p.r[17];
                p.r[5] = 0x00000006;
                p.r[6] = 0x00000001;
                p.r[7] = 0x00000010;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80187064;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r[18] & 0xFF;
                p.r[31] = 0x80111CDC;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            0x80111CDC => {
                cyc += 3;
                p.r[3] = p.r[2];
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x80111D00 } else { 0x80111CE8 };
            }
            0x80111CE8 => {
                cyc += 6;
                p.w32(p.r[3].wrapping_add(0x00000028), 0u32);
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0x00000032;
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), 0u32 as u8);
                cur_pc = 0x80111D00;
            }
            0x80111D00 => {
                cyc += 8;
                p.r[2] = p.r[3];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80111D20 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80187144;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x00000001;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0x00000003;
                p.r[6] = 0x00000001;
                p.r[7] = 0x00000008;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80111D54;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            0x80111D54 => {
                cyc += 3;
                p.r[3] = p.r[2];
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x00000032;
                cur_pc = if b_taken { 0x80111D74 } else { 0x80111D60 };
            }
            0x80111D60 => {
                cyc += 5;
                p.w16(p.r[3].wrapping_add(0x0000000C), p.r[2] as u16);
                p.r[2] = 0x00000001;
                p.w8(p.r[3], p.r[2] as u8);
                p.r[2] = 0x0000003C;
                p.w16(p.r[3].wrapping_add(0x0000000E), p.r[2] as u16);
                cur_pc = 0x80111D74;
            }
            0x80111D74 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80111D84 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80187144;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x00000001;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0x00000005;
                p.r[6] = 0x00000001;
                p.r[7] = 0x00000008;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80111DB8;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80111db8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80111DB8 => {
                cyc += 3;
                p.r[3] = p.r[2];
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x80111DDC } else { 0x80111DC4 };
            }
            0x80111DC4 => {
                cyc += 6;
                p.r[2] = 0x00000032;
                p.w16(p.r[3].wrapping_add(0x0000000C), p.r[2] as u16);
                p.r[2] = 0x00000001;
                p.w8(p.r[3], p.r[2] as u8);
                p.r[2] = 0x00000064;
                p.w16(p.r[3].wrapping_add(0x0000000E), p.r[2] as u16);
                cur_pc = 0x80111DDC;
            }
            0x80111DDC => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r[3];
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80111DEC => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80187144;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x00000001;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0x0000000A;
                p.r[6] = 0x00000001;
                p.r[7] = 0x00000008;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80111E20;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            0x80111E20 => {
                cyc += 3;
                p.r[3] = p.r[2];
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x80111E44 } else { 0x80111E2C };
            }
            0x80111E2C => {
                cyc += 6;
                p.r[2] = 0x00000032;
                p.w16(p.r[3].wrapping_add(0x0000000C), p.r[2] as u16);
                p.r[2] = 0x00000001;
                p.w8(p.r[3], p.r[2] as u8);
                p.r[2] = 0x000000C8;
                p.w16(p.r[3].wrapping_add(0x0000000E), p.r[2] as u16);
                cur_pc = 0x80111E44;
            }
            0x80111E44 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r[3];
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80111E54 => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[5];
                p.r[5] = 0x00000199;
                p.r[6] = 0x00000199;
                p.r[7] = 0x00000555;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.r[31] = 0x80111E84;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x80111E84 => {
                cyc += 12;
                p.r[4] = p.r[2];
                p.r[5] = 0x0000000A;
                p.r[6] = 0x00000001;
                p.r[7] = 0x00000008;
                p.r[19] = 0x80180000;
                p.r[19] = 0x80187144;
                p.r[18] = 0x00000001;
                p.r[16] = p.r[16] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[18]);
                p.r[31] = 0x80111EB4;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            0x80111EB4 => {
                cyc += 3;
                p.r[3] = p.r[2];
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x00000032;
                cur_pc = if b_taken { 0x80111ED4 } else { 0x80111EC0 };
            }
            0x80111EC0 => {
                cyc += 5;
                p.w16(p.r[3].wrapping_add(0x0000000C), p.r[2] as u16);
                p.r[2] = 0x00000001;
                p.w8(p.r[3], p.r[2] as u8);
                p.r[2] = 0x0000012C;
                p.w16(p.r[3].wrapping_add(0x0000000E), p.r[2] as u16);
                cur_pc = 0x80111ED4;
            }
            0x80111ED4 => {
                cyc += 5;
                p.r[4] = p.r[17];
                p.r[5] = 0x00000199;
                p.r[6] = 0x00000199;
                p.r[31] = 0x80111EE8;
                p.r[7] = 0x00000555;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x80111EE8 => {
                cyc += 8;
                p.r[4] = p.r[2];
                p.r[5] = 0x0000000A;
                p.r[6] = 0x00000001;
                p.r[7] = 0x00000008;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[18]);
                p.r[31] = 0x80111F08;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            0x80111F08 => {
                cyc += 3;
                p.r[3] = p.r[2];
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x00000032;
                cur_pc = if b_taken { 0x80111F28 } else { 0x80111F14 };
            }
            0x80111F14 => {
                cyc += 5;
                p.w16(p.r[3].wrapping_add(0x0000000C), p.r[2] as u16);
                p.r[2] = 0x00000001;
                p.w8(p.r[3], p.r[2] as u8);
                p.r[2] = 0x0000012C;
                p.w16(p.r[3].wrapping_add(0x0000000E), p.r[2] as u16);
                cur_pc = 0x80111F28;
            }
            0x80111F28 => {
                cyc += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80111F48 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80187144;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x00000001;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0x0000000A;
                p.r[6] = 0x00000001;
                p.r[7] = 0x00000008;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80111F7C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            0x80111F7C => {
                cyc += 3;
                p.r[3] = p.r[2];
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x80111FA0 } else { 0x80111F88 };
            }
            0x80111F88 => {
                cyc += 6;
                p.r[2] = 0x00000032;
                p.w16(p.r[3].wrapping_add(0x0000000C), p.r[2] as u16);
                p.r[2] = 0x00000001;
                p.w8(p.r[3], p.r[2] as u8);
                p.r[2] = 0x0000012C;
                p.w16(p.r[3].wrapping_add(0x0000000E), p.r[2] as u16);
                cur_pc = 0x80111FA0;
            }
            0x80111FA0 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r[3];
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80111FB0 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.r[31] = 0x80111FC4;
                p.r[16] = p.r[4];
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80111FC4 => {
                cyc += 13;
                p.r[2] = p.r[2] & 0x3;
                p.r[2] = p.r[2] << 3;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80186DEC;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r[16];
                p.r[5] = 0x00000009;
                p.r[6] = 0x00000001;
                p.r[7] = 0x00000002;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.r[31] = 0x80111FF8;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            0x80111FF8 => {
                cyc += 3;
                p.r[16] = p.r[2];
                let b_taken = p.r[16] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x80112080 } else { 0x80112004 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

