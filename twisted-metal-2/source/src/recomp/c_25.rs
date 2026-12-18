// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800F42BC {
        if v_pc >= 0x800F3838 && v_pc <= 0x800F3934 { f_800f3838(p); return; }
        if v_pc >= 0x800F393C && v_pc <= 0x800F3B18 { f_800f393c(p); return; }
        if v_pc >= 0x800F3B20 && v_pc <= 0x800F3CC8 { f_800f3b20(p); return; }
        if v_pc >= 0x800F3CD0 && v_pc <= 0x800F3E0C { f_800f3cd0(p); return; }
        if v_pc >= 0x800F3E10 && v_pc <= 0x800F3F3C { f_800f3e10(p); return; }
        if v_pc >= 0x800F3F40 && v_pc <= 0x800F4034 { f_800f3f40(p); return; }
        if v_pc >= 0x800F403C && v_pc <= 0x800F4170 { f_800f403c(p); return; }
        if v_pc >= 0x800F4178 && v_pc <= 0x800F42AC { f_800f4178(p); return; }
    } else {
        if v_pc >= 0x800F42BC && v_pc <= 0x800F43CC { f_800f42bc(p); return; }
        if v_pc >= 0x800F43D4 && v_pc <= 0x800F450C { f_800f43d4(p); return; }
        if v_pc >= 0x800F4524 && v_pc <= 0x800F4614 { f_800f4524(p); return; }
        if v_pc >= 0x800F461C && v_pc <= 0x800F471C { f_800f461c(p); return; }
        if v_pc >= 0x800F4720 && v_pc <= 0x800F482C { f_800f4720(p); return; }
        if v_pc >= 0x800F4838 && v_pc <= 0x800F4978 { f_800f4838(p); return; }
        if v_pc >= 0x800F4980 && v_pc <= 0x800F4A90 { f_800f4980(p); return; }
        if v_pc >= 0x800F4A9C && v_pc <= 0x800F4BE4 { f_800f4a9c(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800f3838(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F3838 => {
                p.cycles += 11;
                p.r[3] = p.r32(p.r[7].wrapping_add(0x0000073C));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000740));
                                p.r[2] = p.r[2].wrapping_sub(p.r[9]);
                p.op_mult(p.r[6], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[5]);
                let b_taken = p.r[5] != 0u32;
                p.pc = if b_taken { 0x800F3868 } else { 0x800F3864 };
            }
            0x800F3864 => {
                p.cycles += 1;
                p.on_break(0x800F3864);
                return;
            }
            0x800F3868 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[5] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800F3880 } else { 0x800F3874 };
            }
            0x800F3874 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800F3880 } else { 0x800F387C };
            }
            0x800F387C => {
                p.cycles += 1;
                p.on_break(0x800F387C);
                return;
            }
            0x800F3880 => {
                p.cycles += 6;
                p.r[2] = p.lo;
                p.r[3] = p.r[3].wrapping_sub(p.r[8]);
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[17].wrapping_add(0x00000000), p.r[3]);
                p.pc = 0x800F389C;
            }
            0x800F3898 => {
                p.cycles += 1;
                p.w32(p.r[17].wrapping_add(0x00000000), 0u32);
                p.pc = 0x800F389C;
            }
            0x800F389C => {
                p.cycles += 2;
                let b_taken = p.r[6] == 0u32;
                p.pc = if b_taken { 0x800F394C } else { 0x800F38A4 };
                if b_taken { return; }
            }
            0x800F38A4 => {
                p.cycles += 11;
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000740));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x0000073C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[8]);
                p.op_mult(p.r[5], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[6]);
                let b_taken = p.r[6] != 0u32;
                p.pc = if b_taken { 0x800F38D4 } else { 0x800F38D0 };
            }
            0x800F38D0 => {
                p.cycles += 1;
                p.on_break(0x800F38D0);
                return;
            }
            0x800F38D4 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[6] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800F38EC } else { 0x800F38E0 };
            }
            0x800F38E0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800F38EC } else { 0x800F38E8 };
            }
            0x800F38E8 => {
                p.cycles += 1;
                p.on_break(0x800F38E8);
                return;
            }
            0x800F38EC => {
                p.cycles += 8;
                p.r[2] = p.lo;
                p.r[3] = p.r[3].wrapping_sub(p.r[9]);
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[17].wrapping_add(0x00000004), p.r[3]);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800F3910 } else { 0x800F390C };
            }
            0x800F390C => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800F3910;
            }
            0x800F3910 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F391C } else { 0x800F3918 };
            }
            0x800F3918 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800F391C;
            }
            0x800F391C => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F394C } else { 0x800F3928 };
                if b_taken { return; }
            }
            0x800F3928 => {
                p.cycles += 3;
                p.w32(p.r[17].wrapping_add(0x00000000), 0u32);
                p.w16(p.r[29].wrapping_add(0x00000010), 0u32 as u16);
                p.pc = 0x800F3970;
                return;
            }
            0x800F3934 => {
                p.cycles += 2;
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800F3958 } else { 0x800F393C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f393c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F393C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x0000073C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[10]);
                p.w32(p.r[17].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x800F394C;
            }
            0x800F394C => {
                p.cycles += 3;
                p.w32(p.r[17].wrapping_add(0x00000004), 0u32);
                p.w16(p.r[29].wrapping_add(0x00000010), 0u32 as u16);
                p.pc = 0x800F3970;
            }
            0x800F3958 => {
                p.cycles += 6;
                p.w32(p.r[17].wrapping_add(0x00000000), 0u32);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000740));
                                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w32(p.r[17].wrapping_add(0x00000004), p.r[2]);
                p.w16(p.r[29].wrapping_add(0x00000010), 0u32 as u16);
                p.pc = 0x800F3970;
            }
            0x800F3970 => {
                p.cycles += 8;
                p.w16(p.r[29].wrapping_add(0x00000012), 0u32 as u16);
                p.r[2] = p.r16(p.r[7].wrapping_add(0x00000488)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[16] = p.r[29].wrapping_add(0x00000028);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[31] = 0x800F3990;
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[2] as u16);
                p.pc = 0x801409D4;
                return;
            }
            0x800F3990 => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000000));
                                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.r[31] = 0x800F39B8;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.pc = 0x80154118;
                return;
            }
            0x800F39B8 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[29] = p.r[29].wrapping_add(0x00000058);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800F39D0 => {
                p.cycles += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.r[20] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[23]);
                p.r[23] = p.r[5].wrapping_add(0u32);
                p.r[2] = p.r[23] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = if b_taken { 0x800F3A20 } else { 0x800F3A0C };
            }
            0x800F3A0C => {
                p.cycles += 5;
                p.r[22] = p.r[20].wrapping_add(0x0000009C);
                p.r[30] = p.r[20].wrapping_add(0x000006DC);
                p.r[18] = p.r[20].wrapping_add(0x000005A4);
                p.r[17] = p.r[20].wrapping_add(0x0000014C);
                p.pc = 0x800F3A30;
            }
            0x800F3A20 => {
                p.cycles += 4;
                p.r[22] = p.r[20].wrapping_add(0x0000006C);
                p.r[30] = p.r[20].wrapping_add(0x0000071C);
                p.r[18] = p.r[20].wrapping_add(0x000005E4);
                p.r[17] = p.r[20].wrapping_add(0x000004FC);
                p.pc = 0x800F3A30;
            }
            0x800F3A30 => {
                p.cycles += 4;
                p.w8(p.r[22].wrapping_add(0x00000014), 0u32 as u8);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000098));
                p.r[31] = 0x800F3A40;
                p.r[21] = 0u32 | 0x7FFF;
                p.pc = 0x8011D15C;
                return;
            }
            0x800F3A40 => {
                p.cycles += 3;
                p.r[16] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[16] == 0u32;
                p.r[19] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800F3E10 } else { 0x800F3A4C };
                if b_taken { return; }
            }
            0x800F3A4C => {
                p.cycles += 14;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000054));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.op_mult(p.r[3], p.r[3]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000AC));
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000058));
                p.r[4] = p.lo;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                                p.op_mult(p.r[3], p.r[3]);
                p.r[3] = p.lo;
                p.r[31] = 0x800F3A84;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.pc = 0x8013FC44;
                return;
            }
            0x800F3A84 => {
                p.cycles += 7;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000030)) as u32;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800F3B20 } else { 0x800F3AA0 };
                if b_taken { return; }
            }
            0x800F3AA0 => {
                p.cycles += 13;
                p.w8(p.r[22].wrapping_add(0x00000014), p.r[2] as u8);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000032)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[5]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000030)) as u32;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F3AD8 } else { 0x800F3AD4 };
            }
            0x800F3AD4 => {
                p.cycles += 1;
                p.on_break(0x800F3AD4);
                return;
            }
            0x800F3AD8 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800F3AF0 } else { 0x800F3AE4 };
            }
            0x800F3AE4 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x800F3AF0 } else { 0x800F3AEC };
            }
            0x800F3AEC => {
                p.cycles += 1;
                p.on_break(0x800F3AEC);
                return;
            }
            0x800F3AF0 => {
                p.cycles += 10;
                p.r[2] = p.lo;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000032)) as u32;
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = if (p.r[5] as i32) < 32767 { 1 } else { 0 };
                p.w16(p.r[18].wrapping_add(0x00000030), p.r[4] as u16);
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F3B24 } else { 0x800F3B18 };
                if b_taken { return; }
            }
            0x800F3B18 => {
                p.cycles += 2;
                p.r[21] = p.r[5].wrapping_add(0u32);
                p.pc = 0x800F3B24;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f3b20(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F3B20 => {
                p.cycles += 1;
                p.w16(p.r[18].wrapping_add(0x00000030), 0u32 as u16);
                p.pc = 0x800F3B24;
            }
            0x800F3B24 => {
                p.cycles += 14;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000009C));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.op_mult(p.r[3], p.r[3]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000AC));
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000A0));
                p.r[4] = p.lo;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                                p.op_mult(p.r[3], p.r[3]);
                p.r[3] = p.lo;
                p.r[31] = 0x800F3B5C;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.pc = 0x8013FC44;
                return;
            }
            0x800F3B5C => {
                p.cycles += 7;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000030)) as u32;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800F3BF8 } else { 0x800F3B78 };
            }
            0x800F3B78 => {
                p.cycles += 13;
                p.w8(p.r[22].wrapping_add(0x00000014), p.r[2] as u8);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000032)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[5]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000030)) as u32;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F3BB0 } else { 0x800F3BAC };
            }
            0x800F3BAC => {
                p.cycles += 1;
                p.on_break(0x800F3BAC);
                return;
            }
            0x800F3BB0 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800F3BC8 } else { 0x800F3BBC };
            }
            0x800F3BBC => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x800F3BC8 } else { 0x800F3BC4 };
            }
            0x800F3BC4 => {
                p.cycles += 1;
                p.on_break(0x800F3BC4);
                return;
            }
            0x800F3BC8 => {
                p.cycles += 10;
                p.r[2] = p.lo;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000032)) as u32;
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = if (p.r[5] as i32) < (p.r[21] as i32) { 1 } else { 0 };
                p.w16(p.r[18].wrapping_add(0x00000078), p.r[4] as u16);
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F3BFC } else { 0x800F3BF0 };
            }
            0x800F3BF0 => {
                p.cycles += 2;
                p.r[21] = p.r[5].wrapping_add(0u32);
                p.pc = 0x800F3BFC;
            }
            0x800F3BF8 => {
                p.cycles += 1;
                p.w16(p.r[18].wrapping_add(0x00000078), 0u32 as u16);
                p.pc = 0x800F3BFC;
            }
            0x800F3BFC => {
                p.cycles += 14;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000E4));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.op_mult(p.r[3], p.r[3]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000AC));
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000E8));
                p.r[4] = p.lo;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                                p.op_mult(p.r[3], p.r[3]);
                p.r[3] = p.lo;
                p.r[31] = 0x800F3C34;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.pc = 0x8013FC44;
                return;
            }
            0x800F3C34 => {
                p.cycles += 7;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000030)) as u32;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800F3CD0 } else { 0x800F3C50 };
                if b_taken { return; }
            }
            0x800F3C50 => {
                p.cycles += 13;
                p.w8(p.r[22].wrapping_add(0x00000014), p.r[2] as u8);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000032)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[5]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000030)) as u32;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F3C88 } else { 0x800F3C84 };
            }
            0x800F3C84 => {
                p.cycles += 1;
                p.on_break(0x800F3C84);
                return;
            }
            0x800F3C88 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800F3CA0 } else { 0x800F3C94 };
            }
            0x800F3C94 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x800F3CA0 } else { 0x800F3C9C };
            }
            0x800F3C9C => {
                p.cycles += 1;
                p.on_break(0x800F3C9C);
                return;
            }
            0x800F3CA0 => {
                p.cycles += 10;
                p.r[2] = p.lo;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000032)) as u32;
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = if (p.r[5] as i32) < (p.r[21] as i32) { 1 } else { 0 };
                p.w16(p.r[18].wrapping_add(0x000000C0), p.r[4] as u16);
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F3CD4 } else { 0x800F3CC8 };
                if b_taken { return; }
            }
            0x800F3CC8 => {
                p.cycles += 2;
                p.r[21] = p.r[5].wrapping_add(0u32);
                p.pc = 0x800F3CD4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f3cd0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F3CD0 => {
                p.cycles += 1;
                p.w16(p.r[18].wrapping_add(0x000000C0), 0u32 as u16);
                p.pc = 0x800F3CD4;
            }
            0x800F3CD4 => {
                p.cycles += 14;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000012C));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.op_mult(p.r[3], p.r[3]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000AC));
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000130));
                p.r[4] = p.lo;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                                p.op_mult(p.r[3], p.r[3]);
                p.r[3] = p.lo;
                p.r[31] = 0x800F3D0C;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.pc = 0x8013FC44;
                return;
            }
            0x800F3D0C => {
                p.cycles += 7;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000030)) as u32;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800F3DA8 } else { 0x800F3D28 };
            }
            0x800F3D28 => {
                p.cycles += 13;
                p.w8(p.r[22].wrapping_add(0x00000014), p.r[2] as u8);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000032)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[5]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000030)) as u32;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F3D60 } else { 0x800F3D5C };
            }
            0x800F3D5C => {
                p.cycles += 1;
                p.on_break(0x800F3D5C);
                return;
            }
            0x800F3D60 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800F3D78 } else { 0x800F3D6C };
            }
            0x800F3D6C => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x800F3D78 } else { 0x800F3D74 };
            }
            0x800F3D74 => {
                p.cycles += 1;
                p.on_break(0x800F3D74);
                return;
            }
            0x800F3D78 => {
                p.cycles += 10;
                p.r[2] = p.lo;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000032)) as u32;
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = if (p.r[5] as i32) < (p.r[21] as i32) { 1 } else { 0 };
                p.w16(p.r[18].wrapping_add(0x00000108), p.r[4] as u16);
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F3DAC } else { 0x800F3DA0 };
            }
            0x800F3DA0 => {
                p.cycles += 2;
                p.r[21] = p.r[5].wrapping_add(0u32);
                p.pc = 0x800F3DAC;
            }
            0x800F3DA8 => {
                p.cycles += 1;
                p.w16(p.r[18].wrapping_add(0x00000108), 0u32 as u16);
                p.pc = 0x800F3DAC;
            }
            0x800F3DAC => {
                p.cycles += 2;
                let b_taken = p.r[16] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F3E0C } else { 0x800F3DB4 };
            }
            0x800F3DB4 => {
                p.cycles += 3;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x800F3DC0;
                p.r[6] = p.r[29].wrapping_add(0x00000014);
                p.pc = 0x8011D1CC;
                return;
            }
            0x800F3DC0 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[19] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800F3E10 } else { 0x800F3DCC };
                if b_taken { return; }
            }
            0x800F3DCC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F3DF4 } else { 0x800F3DDC };
            }
            0x800F3DDC => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[31] = 0x800F3DE8;
                p.pc = 0x8011CEE8;
                return;
            }
            0x800F3DE8 => {
                p.cycles += 3;
                p.r[19] = p.r[2].wrapping_add(0x0000009C);
                p.r[16] = p.r[2].wrapping_add(0x0000014C);
                p.pc = 0x800F3E14;
                return;
            }
            0x800F3DF4 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[31] = 0x800F3E00;
                p.pc = 0x8011D0EC;
                return;
            }
            0x800F3E00 => {
                p.cycles += 3;
                p.r[19] = p.r[2].wrapping_add(0x0000006C);
                p.r[16] = p.r[2].wrapping_add(0x000004FC);
                p.pc = 0x800F3E14;
                return;
            }
            0x800F3E0C => {
                p.cycles += 1;
                p.r[19] = 0u32.wrapping_add(0u32);
                p.pc = 0x800F3E10;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f3e10(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F3E10 => {
                p.cycles += 1;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = 0x800F3E14;
            }
            0x800F3E14 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x00000014)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F3EC0 } else { 0x800F3E24 };
            }
            0x800F3E24 => {
                p.cycles += 10;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000030)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[2] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = p.r[3] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[2] = if (p.r[21] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F3EC0 } else { 0x800F3E4C };
            }
            0x800F3E4C => {
                p.cycles += 2;
                p.r[31] = 0x800F3E54;
                p.r[5] = p.r[23] & 0xFF;
                p.pc = 0x800F3F20;
                return;
            }
            0x800F3E54 => {
                p.cycles += 2;
                p.r[31] = 0x800F3E5C;
                p.pc = 0x80138888;
                return;
            }
            0x800F3E5C => {
                p.cycles += 4;
                p.r[2] = p.r[2] & 0xF;
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = p.r[30].wrapping_add(0x00000020);
                p.pc = if b_taken { 0x800F3E74 } else { 0x800F3E6C };
            }
            0x800F3E6C => {
                p.cycles += 2;
                p.r[31] = 0x800F3E74;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111538;
                return;
            }
            0x800F3E74 => {
                p.cycles += 2;
                let b_taken = p.r[19] == 0u32;
                p.pc = if b_taken { 0x800F3EC0 } else { 0x800F3E7C };
            }
            0x800F3E7C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000A8));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F3EC0 } else { 0x800F3E8C };
            }
            0x800F3E8C => {
                p.cycles += 2;
                p.r[31] = 0x800F3E94;
                p.pc = 0x80155370;
                return;
            }
            0x800F3E94 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F3EC0 } else { 0x800F3EA0 };
            }
            0x800F3EA0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000A4));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800F3EC0 } else { 0x800F3EB0 };
            }
            0x800F3EB0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000A4));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[16].wrapping_add(0x000000A4), p.r[2]);
                p.pc = 0x800F3EC0;
            }
            0x800F3EC0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x00000014)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F3EEC } else { 0x800F3ED0 };
            }
            0x800F3ED0 => {
                p.cycles += 6;
                p.w16(p.r[18].wrapping_add(0x00000030), 0u32 as u16);
                p.w16(p.r[18].wrapping_add(0x00000078), 0u32 as u16);
                p.w16(p.r[18].wrapping_add(0x000000C0), 0u32 as u16);
                p.w16(p.r[18].wrapping_add(0x00000108), 0u32 as u16);
                let b_taken = p.r[19] == 0u32;
                p.pc = if b_taken { 0x800F3EEC } else { 0x800F3EE8 };
            }
            0x800F3EE8 => {
                p.cycles += 1;
                p.w8(p.r[19].wrapping_add(0x00000015), 0u32 as u8);
                p.pc = 0x800F3EEC;
            }
            0x800F3EEC => {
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
            0x800F3F20 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.pc = if b_taken { 0x800F3F3C } else { 0x800F3F34 };
            }
            0x800F3F34 => {
                p.cycles += 2;
                p.r[16] = p.r[4].wrapping_add(0x000006DC);
                p.pc = 0x800F3F40;
                return;
            }
            0x800F3F3C => {
                p.cycles += 1;
                p.r[16] = p.r[4].wrapping_add(0x0000071C);
                p.pc = 0x800F3F40;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f3f40(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F3F40 => {
                p.cycles += 2;
                p.r[31] = 0x800F3F48;
                p.pc = 0x80138888;
                return;
            }
            0x800F3F48 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[2] = p.r[2] & 0x3F;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFE0);
                p.r[31] = 0x800F3F60;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80138888;
                return;
            }
            0x800F3F60 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[2] = p.r[2] & 0x3F;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFE0);
                p.r[31] = 0x800F3F78;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.pc = 0x80138888;
                return;
            }
            0x800F3F78 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = p.r[2] & 0x1F;
                p.r[2] = p.r[2].wrapping_add(0x00000020);
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) > 0;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[3]);
                p.pc = if b_taken { 0x800F3F98 } else { 0x800F3F90 };
            }
            0x800F3F90 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x800F3F98;
            }
            0x800F3F98 => {
                p.cycles += 2;
                p.r[31] = 0x800F3FA0;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x800F3FB4;
                return;
            }
            0x800F3FA0 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800F3FB4 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x800F3FC8;
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.pc = 0x80138888;
                return;
            }
            0x800F3FC8 => {
                p.cycles += 3;
                p.r[4] = p.r[2] & 0x3;
                p.r[31] = 0x800F3FD4;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80112C90;
                return;
            }
            0x800F3FD4 => {
                p.cycles += 2;
                p.r[31] = 0x800F3FDC;
                p.pc = 0x80138888;
                return;
            }
            0x800F3FDC => {
                p.cycles += 4;
                p.r[3] = p.r[2] & 0xF;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 2 { 1 } else { 0 };
                p.pc = if b_taken { 0x800F4028 } else { 0x800F3FEC };
            }
            0x800F3FEC => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F4004 } else { 0x800F3FF4 };
            }
            0x800F3FF4 => {
                p.cycles += 2;
                let b_taken = p.r[3] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F4018 } else { 0x800F3FFC };
            }
            0x800F3FFC => {
                p.cycles += 2;
                p.pc = 0x800F4044;
                return;
            }
            0x800F4004 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F4044 } else { 0x800F4010 };
                if b_taken { return; }
            }
            0x800F4010 => {
                p.cycles += 2;
                p.pc = 0x800F403C;
                return;
            }
            0x800F4018 => {
                p.cycles += 2;
                p.r[31] = 0x800F4020;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80112100;
                return;
            }
            0x800F4020 => {
                p.cycles += 2;
                p.pc = 0x800F4044;
                return;
            }
            0x800F4028 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800F4034;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80112528;
                return;
            }
            0x800F4034 => {
                p.cycles += 2;
                p.pc = 0x800F4044;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f403c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F403C => {
                p.cycles += 2;
                p.r[31] = 0x800F4044;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801124BC;
                return;
            }
            0x800F4044 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800F4058 => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF90);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[20]);
                p.r[20] = p.r[5].wrapping_add(0u32);
                p.r[2] = p.r[20] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[18]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[17]);
                p.pc = if b_taken { 0x800F40A4 } else { 0x800F4088 };
            }
            0x800F4088 => {
                p.cycles += 7;
                p.r[17] = p.r32(p.r[16].wrapping_add(0x00000810));
                p.r[21] = p.r[16].wrapping_add(0x0000014C);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[18] = p.r[16].wrapping_add(0x000006DC);
                p.r[4] = p.r[16].wrapping_add(0x000000D0);
                p.r[3] = p.r[16].wrapping_add(0x0000009C);
                p.pc = 0x800F40BC;
            }
            0x800F40A4 => {
                p.cycles += 6;
                p.r[17] = p.r32(p.r[16].wrapping_add(0x00000850));
                p.r[21] = p.r[16].wrapping_add(0x000004FC);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[18] = p.r[16].wrapping_add(0x0000071C);
                p.r[4] = p.r[16].wrapping_add(0x00000044);
                p.r[3] = p.r[16].wrapping_add(0x0000006C);
                p.pc = 0x800F40BC;
            }
            0x800F40BC => {
                p.cycles += 6;
                p.r[2] = p.r[2] << 16;
                p.r[19] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F4A30 } else { 0x800F40D4 };
                if b_taken { return; }
            }
            0x800F40D4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[3].wrapping_add(0x0000000D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F411C } else { 0x800F40E4 };
            }
            0x800F40E4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F4A30 } else { 0x800F40F4 };
                if b_taken { return; }
            }
            0x800F40F4 => {
                p.cycles += 8;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = p.r[21].wrapping_add(0u32);
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F4114;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x800F59A4;
                return;
            }
            0x800F4114 => {
                p.cycles += 2;
                p.pc = 0x800F4A30;
                return;
            }
            0x800F411C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000003)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[20] & 0xFF;
                p.pc = if b_taken { 0x800F4248 } else { 0x800F412C };
                if b_taken { return; }
            }
            0x800F412C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x39;
                p.pc = if b_taken { 0x800F4140 } else { 0x800F4134 };
            }
            0x800F4134 => {
                p.cycles += 3;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x800F4184;
                return;
            }
            0x800F4140 => {
                p.cycles += 2;
                p.r[31] = 0x800F4148;
                p.pc = 0x800D1C18;
                return;
            }
            0x800F4148 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.pc = if b_taken { 0x800F4160 } else { 0x800F4150 };
            }
            0x800F4150 => {
                p.cycles += 2;
                p.r[31] = 0x800F4158;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.pc = 0x800D3550;
                return;
            }
            0x800F4158 => {
                p.cycles += 2;
                p.pc = 0x800F4168;
            }
            0x800F4160 => {
                p.cycles += 2;
                p.r[31] = 0x800F4168;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x800F4168 => {
                p.cycles += 2;
                p.r[31] = 0x800F4170;
                p.pc = 0x800D3590;
                return;
            }
            0x800F4170 => {
                p.cycles += 2;
                p.r[31] = 0x800F4178;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f4178(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F4178 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x39;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800F4184;
            }
            0x800F4184 => {
                p.cycles += 2;
                p.r[31] = 0x800F418C;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x800F418C => {
                p.cycles += 2;
                p.r[31] = 0x800F4194;
                p.pc = 0x80115224;
                return;
            }
            0x800F4194 => {
                p.cycles += 4;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.r[2] = if (p.r[2] as i32) < -681 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800F4238 } else { 0x800F41A4 };
            }
            0x800F41A4 => {
                p.cycles += 2;
                p.r[31] = 0x800F41AC;
                p.pc = 0x8015531C;
                return;
            }
            0x800F41AC => {
                p.cycles += 11;
                p.r[16] = p.r[29].wrapping_add(0x00000038);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[3] = p.r[2] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.r[5] = p.r[5].wrapping_sub(p.r[3]);
                p.r[31] = 0x800F41D8;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[5]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800F41D8 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000038));
                                p.r[2] = if (p.r[2] as i32) < -682 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFD56);
                p.pc = if b_taken { 0x800F41F0 } else { 0x800F41EC };
            }
            0x800F41EC => {
                p.cycles += 1;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.pc = 0x800F41F0;
            }
            0x800F41F0 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[31] = 0x800F41FC;
                p.pc = 0x8011526C;
                return;
            }
            0x800F41FC => {
                p.cycles += 2;
                p.r[31] = 0x800F4204;
                p.pc = 0x80115218;
                return;
            }
            0x800F4204 => {
                p.cycles += 2;
                p.r[31] = 0x800F420C;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.pc = 0x8015531C;
                return;
            }
            0x800F420C => {
                p.cycles += 9;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[2] = p.r[2] << 16;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[5] = p.r[5].wrapping_sub(p.r[3]);
                p.r[31] = 0x800F4230;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[5]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800F4230 => {
                p.cycles += 2;
                p.pc = 0x800F48C4;
                return;
            }
            0x800F4238 => {
                p.cycles += 4;
                p.w8(p.r[17].wrapping_add(0x00000003), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000005), p.r[2] as u8);
                p.pc = 0x800F4A30;
                return;
            }
            0x800F4248 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F42AC } else { 0x800F4258 };
            }
            0x800F4258 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000001E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800F429C } else { 0x800F4268 };
            }
            0x800F4268 => {
                p.cycles += 2;
                p.r[31] = 0x800F4270;
                p.pc = 0x8015531C;
                return;
            }
            0x800F4270 => {
                p.cycles += 11;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000010)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[17].wrapping_add(0x00000010), p.r[3] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 601 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800F4A30 } else { 0x800F429C };
                if b_taken { return; }
            }
            0x800F429C => {
                p.cycles += 4;
                p.w8(p.r[17].wrapping_add(0x00000005), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000004), p.r[2] as u8);
                p.pc = 0x800F4A30;
                return;
            }
            0x800F42AC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000004)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F48D8 } else { 0x800F42BC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f42bc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F42BC => {
                p.cycles += 2;
                p.r[31] = 0x800F42C4;
                p.pc = 0x80115218;
                return;
            }
            0x800F42C4 => {
                p.cycles += 2;
                p.r[31] = 0x800F42CC;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.pc = 0x8015531C;
                return;
            }
            0x800F42CC => {
                p.cycles += 11;
                p.r[4] = p.r[29].wrapping_add(0x00000038);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[5] = p.r[5].wrapping_add(p.r[3]);
                p.r[31] = 0x800F42F8;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[5]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800F42F8 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000038));
                                p.r[2] = if (p.r[3] as i32) < 911 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[3] as i32) < 569 { 1 } else { 0 };
                p.pc = if b_taken { 0x800F47E4 } else { 0x800F430C };
                if b_taken { return; }
            }
            0x800F430C => {
                p.cycles += 7;
                p.r[2] = 0u32 | 0x38E;
                p.w8(p.r[17].wrapping_add(0x00000004), 0u32 as u8);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[20] & 0xFF;
                p.pc = if b_taken { 0x800F4388 } else { 0x800F4328 };
            }
            0x800F4328 => {
                p.cycles += 6;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = 0u32 | 0x1;
                p.r[6] = 0u32 | 0x1;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F4340;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x800F4A58;
                return;
            }
            0x800F4340 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F4360 } else { 0x800F4350 };
            }
            0x800F4350 => {
                p.cycles += 4;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x6;
                p.pc = 0x800F436C;
            }
            0x800F4360 => {
                p.cycles += 3;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[6] = 0u32 | 0xC;
                p.pc = 0x800F436C;
            }
            0x800F436C => {
                p.cycles += 3;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F4378;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x800F4B74;
                return;
            }
            0x800F4378 => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0xC0;
                p.r[5] = 0u32 | 0x1;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x800F43F4;
                return;
            }
            0x800F4388 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x5;
                p.pc = if b_taken { 0x800F439C } else { 0x800F4390 };
            }
            0x800F4390 => {
                p.cycles += 3;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x800F43E0;
                return;
            }
            0x800F439C => {
                p.cycles += 2;
                p.r[31] = 0x800F43A4;
                p.pc = 0x800D1C18;
                return;
            }
            0x800F43A4 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.pc = if b_taken { 0x800F43BC } else { 0x800F43AC };
            }
            0x800F43AC => {
                p.cycles += 2;
                p.r[31] = 0x800F43B4;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.pc = 0x800D3550;
                return;
            }
            0x800F43B4 => {
                p.cycles += 2;
                p.pc = 0x800F43C4;
            }
            0x800F43BC => {
                p.cycles += 2;
                p.r[31] = 0x800F43C4;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x800F43C4 => {
                p.cycles += 2;
                p.r[31] = 0x800F43CC;
                p.pc = 0x800D3590;
                return;
            }
            0x800F43CC => {
                p.cycles += 2;
                p.r[31] = 0x800F43D4;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f43d4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F43D4 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x5;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800F43E0;
            }
            0x800F43E0 => {
                p.cycles += 2;
                p.r[31] = 0x800F43E8;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x800F43E8 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0xC0;
                p.r[5] = 0u32 | 0x1;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x800F43F4;
            }
            0x800F43F4 => {
                p.cycles += 2;
                p.r[31] = 0x800F43FC;
                p.pc = 0x800F4A58;
                return;
            }
            0x800F43FC => {
                p.cycles += 11;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000004E)) as u32;
                p.r[4] = p.r[18].wrapping_add(0x00000050);
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[6] = p.r[29].wrapping_add(0x00000028);
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000078);
                p.r[31] = 0x800F4428;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.pc = 0x80154118;
                return;
            }
            0x800F4428 => {
                p.cycles += 16;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[31] = 0x800F4468;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.pc = 0x801250CC;
                return;
            }
            0x800F4468 => {
                p.cycles += 2;
                p.r[18] = p.r[2].wrapping_add(0u32);
                p.r[16] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800F4470;
            }
            0x800F4470 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800F4600 } else { 0x800F4484 };
                if b_taken { return; }
            }
            0x800F4484 => {
                p.cycles += 10;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[6] = p.r32(p.r[16].wrapping_add(0x00000010));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x800F44B0 } else { 0x800F44AC };
            }
            0x800F44AC => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x800F44B0;
            }
            0x800F44B0 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F44C0 } else { 0x800F44BC };
            }
            0x800F44BC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800F44C0;
            }
            0x800F44C0 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800F44D0 } else { 0x800F44CC };
            }
            0x800F44CC => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800F44D0;
            }
            0x800F44D0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F450C } else { 0x800F44DC };
            }
            0x800F44DC => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F44F8 } else { 0x800F44F4 };
            }
            0x800F44F4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800F44F8;
            }
            0x800F44F8 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F45B4 } else { 0x800F4504 };
                if b_taken { return; }
            }
            0x800F4504 => {
                p.cycles += 2;
                p.pc = 0x800F4534;
                return;
            }
            0x800F450C => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F4528 } else { 0x800F4524 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f4524(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F4524 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800F4528;
            }
            0x800F4528 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F45B4 } else { 0x800F4534 };
            }
            0x800F4534 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F4554 } else { 0x800F4550 };
            }
            0x800F4550 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800F4554;
            }
            0x800F4554 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800F4564 } else { 0x800F4560 };
            }
            0x800F4560 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800F4564;
            }
            0x800F4564 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F4580 } else { 0x800F4570 };
            }
            0x800F4570 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800F4590;
            }
            0x800F4580 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800F4590;
            }
            0x800F4590 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F459C } else { 0x800F4598 };
            }
            0x800F4598 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800F459C;
            }
            0x800F459C => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 15 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F45E0 } else { 0x800F45AC };
            }
            0x800F45AC => {
                p.cycles += 2;
                p.r[16] = p.r[16].wrapping_add(0x00000014);
                p.pc = 0x800F4604;
            }
            0x800F45B4 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F45D0 } else { 0x800F45CC };
            }
            0x800F45CC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800F45D0;
            }
            0x800F45D0 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 15 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F4600 } else { 0x800F45E0 };
            }
            0x800F45E0 => {
                p.cycles += 8;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[6] = 0u32 | 0x19;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800F4600;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80125118;
                return;
            }
            0x800F4600 => {
                p.cycles += 1;
                p.r[16] = p.r[16].wrapping_add(0x00000014);
                p.pc = 0x800F4604;
            }
            0x800F4604 => {
                p.cycles += 4;
                p.r[2] = p.r[18].wrapping_add(0x000003E8);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F4470 } else { 0x800F4614 };
                if b_taken { return; }
            }
            0x800F4614 => {
                p.cycles += 2;
                p.r[31] = 0x800F461C;
                p.r[18] = 0u32.wrapping_add(0u32);
                p.pc = 0x80126454;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f461c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F461C => {
                p.cycles += 1;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800F4620;
            }
            0x800F4620 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x800F47CC } else { 0x800F4638 };
                if b_taken { return; }
            }
            0x800F4638 => {
                p.cycles += 11;
                p.r[7] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000A8));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x800F4668 } else { 0x800F4664 };
            }
            0x800F4664 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x800F4668;
            }
            0x800F4668 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F4678 } else { 0x800F4674 };
            }
            0x800F4674 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800F4678;
            }
            0x800F4678 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800F4688 } else { 0x800F4684 };
            }
            0x800F4684 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800F4688;
            }
            0x800F4688 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F46C4 } else { 0x800F4694 };
            }
            0x800F4694 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F46B0 } else { 0x800F46AC };
            }
            0x800F46AC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800F46B0;
            }
            0x800F46B0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F4770 } else { 0x800F46BC };
                if b_taken { return; }
            }
            0x800F46BC => {
                p.cycles += 2;
                p.pc = 0x800F46EC;
            }
            0x800F46C4 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F46E0 } else { 0x800F46DC };
            }
            0x800F46DC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800F46E0;
            }
            0x800F46E0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F4770 } else { 0x800F46EC };
                if b_taken { return; }
            }
            0x800F46EC => {
                p.cycles += 8;
                p.r[6] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F4710 } else { 0x800F470C };
            }
            0x800F470C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800F4710;
            }
            0x800F4710 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800F4720 } else { 0x800F471C };
                if b_taken { return; }
            }
            0x800F471C => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800F4720;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f4720(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F4720 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F473C } else { 0x800F472C };
            }
            0x800F472C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800F474C;
            }
            0x800F473C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800F474C;
            }
            0x800F474C => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F4758 } else { 0x800F4754 };
            }
            0x800F4754 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800F4758;
            }
            0x800F4758 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 15 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F47A0 } else { 0x800F4768 };
            }
            0x800F4768 => {
                p.cycles += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x800F47D0;
            }
            0x800F4770 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800F4790 } else { 0x800F478C };
            }
            0x800F478C => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800F4790;
            }
            0x800F4790 => {
                p.cycles += 4;
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[3] = if (p.r[3] as i32) < 15 { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800F47CC } else { 0x800F47A0 };
            }
            0x800F47A0 => {
                p.cycles += 11;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFEBD0);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[4]);
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x800F47CC;
                p.r[5] = p.r[29].wrapping_add(0x00000040);
                p.pc = 0x80127228;
                return;
            }
            0x800F47CC => {
                p.cycles += 1;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x800F47D0;
            }
            0x800F47D0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[18] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x0000003C);
                p.pc = if b_taken { 0x800F4620 } else { 0x800F47DC };
                if b_taken { return; }
            }
            0x800F47DC => {
                p.cycles += 2;
                p.pc = 0x800F489C;
                return;
            }
            0x800F47E4 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F489C } else { 0x800F47EC };
                if b_taken { return; }
            }
            0x800F47EC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F4824 } else { 0x800F47FC };
            }
            0x800F47FC => {
                p.cycles += 8;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = p.r[21].wrapping_add(0u32);
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F481C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x800F59A4;
                return;
            }
            0x800F481C => {
                p.cycles += 2;
                p.pc = 0x800F489C;
                return;
            }
            0x800F4824 => {
                p.cycles += 2;
                p.r[31] = 0x800F482C;
                p.r[5] = p.r[20] & 0xFF;
                p.pc = 0x800F5498;
                return;
            }
            0x800F482C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F489C } else { 0x800F4838 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f4838(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F4838 => {
                p.cycles += 7;
                p.w8(p.r[17].wrapping_add(0x00000004), 0u32 as u8);
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = 0u32 | 0x1;
                p.r[6] = 0u32 | 0x1;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F4854;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x800F4A58;
                return;
            }
            0x800F4854 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F4874 } else { 0x800F4864 };
            }
            0x800F4864 => {
                p.cycles += 4;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[6] = 0u32 | 0xC;
                p.pc = 0x800F4880;
            }
            0x800F4874 => {
                p.cycles += 3;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x19;
                p.pc = 0x800F4880;
            }
            0x800F4880 => {
                p.cycles += 3;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F488C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x800F4B74;
                return;
            }
            0x800F488C => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0xC0;
                p.r[5] = 0u32 | 0x1;
                p.r[31] = 0x800F489C;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x800F4A58;
                return;
            }
            0x800F489C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F48C4 } else { 0x800F48AC };
            }
            0x800F48AC => {
                p.cycles += 6;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F48C4;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x800F4A58;
                return;
            }
            0x800F48C4 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[31] = 0x800F48D0;
                p.pc = 0x80115230;
                return;
            }
            0x800F48D0 => {
                p.cycles += 2;
                p.pc = 0x800F4A30;
                return;
            }
            0x800F48D8 => {
                p.cycles += 2;
                p.r[31] = 0x800F48E0;
                p.pc = 0x80115224;
                return;
            }
            0x800F48E0 => {
                p.cycles += 4;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.r[2] = if (p.r[2] as i32) < 739 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F4924 } else { 0x800F48F0 };
            }
            0x800F48F0 => {
                p.cycles += 2;
                p.r[31] = 0x800F48F8;
                p.pc = 0x8015531C;
                return;
            }
            0x800F48F8 => {
                p.cycles += 11;
                p.r[4] = p.r[29].wrapping_add(0x00000038);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[31] = 0x800F4924;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[5]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800F4924 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[31] = 0x800F4930;
                p.pc = 0x8011526C;
                return;
            }
            0x800F4930 => {
                p.cycles += 2;
                p.r[31] = 0x800F4938;
                p.pc = 0x80115218;
                return;
            }
            0x800F4938 => {
                p.cycles += 4;
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[3] as i32) < -112 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[3]);
                p.pc = if b_taken { 0x800F4980 } else { 0x800F4948 };
                if b_taken { return; }
            }
            0x800F4948 => {
                p.cycles += 2;
                p.r[31] = 0x800F4950;
                p.pc = 0x8015531C;
                return;
            }
            0x800F4950 => {
                p.cycles += 10;
                p.r[4] = p.r[29].wrapping_add(0x00000038);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[3] = p.r[2] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.r[5] = p.r[5].wrapping_sub(p.r[3]);
                p.r[31] = 0x800F4978;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[5]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800F4978 => {
                p.cycles += 2;
                p.pc = 0x800F49D4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f4980(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F4980 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 569 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F4998 } else { 0x800F498C };
            }
            0x800F498C => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                p.pc = 0x800F49B4;
            }
            0x800F4998 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F49D4 } else { 0x800F49A8 };
            }
            0x800F49A8 => {
                p.cycles += 2;
                p.r[31] = 0x800F49B0;
                p.r[5] = p.r[20] & 0xFF;
                p.pc = 0x800F5498;
                return;
            }
            0x800F49B0 => {
                p.cycles += 1;
                p.r[2] = p.r[2] & 0xFF;
                p.pc = 0x800F49B4;
            }
            0x800F49B4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F49D4 } else { 0x800F49BC };
            }
            0x800F49BC => {
                p.cycles += 6;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F49D4;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x800F4A58;
                return;
            }
            0x800F49D4 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[31] = 0x800F49E0;
                p.pc = 0x80115230;
                return;
            }
            0x800F49E0 => {
                p.cycles += 2;
                p.r[31] = 0x800F49E8;
                p.pc = 0x80115224;
                return;
            }
            0x800F49E8 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 739 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F4A30 } else { 0x800F49F4 };
            }
            0x800F49F4 => {
                p.cycles += 2;
                p.r[31] = 0x800F49FC;
                p.pc = 0x80115218;
                return;
            }
            0x800F49FC => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < -112 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x2E3;
                p.pc = if b_taken { 0x800F4A30 } else { 0x800F4A08 };
            }
            0x800F4A08 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x2E3;
                p.r[31] = 0x800F4A14;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.pc = 0x8011526C;
                return;
            }
            0x800F4A14 => {
                p.cycles += 4;
                p.r[4] = 0u32.wrapping_add(0xFFFFFF8F);
                p.r[2] = 0u32.wrapping_add(0xFFFFFF8F);
                p.r[31] = 0x800F4A24;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.pc = 0x80115230;
                return;
            }
            0x800F4A24 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800F4A30;
                p.r[5] = p.r[20] & 0xFF;
                p.pc = 0x800F4C34;
                return;
            }
            0x800F4A30 => {
                p.cycles += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[29] = p.r[29].wrapping_add(0x00000070);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800F4A58 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.r[19] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[31] = 0x800F4A7C;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = 0x8011D15C;
                return;
            }
            0x800F4A7C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F4B54 } else { 0x800F4A84 };
                if b_taken { return; }
            }
            0x800F4A84 => {
                p.cycles += 3;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x800F4A90;
                p.r[6] = p.r[29].wrapping_add(0x00000014);
                p.pc = 0x8011D1CC;
                return;
            }
            0x800F4A90 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F4B54 } else { 0x800F4A9C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f4a9c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F4A9C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F4AC4 } else { 0x800F4AAC };
            }
            0x800F4AAC => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[31] = 0x800F4AB8;
                p.pc = 0x8011CEE8;
                return;
            }
            0x800F4AB8 => {
                p.cycles += 3;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.r[16] = p.r[17].wrapping_add(0x000005A4);
                p.pc = 0x800F4AD8;
            }
            0x800F4AC4 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[31] = 0x800F4AD0;
                p.pc = 0x8011D0EC;
                return;
            }
            0x800F4AD0 => {
                p.cycles += 2;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.r[16] = p.r[2].wrapping_add(0x000005E4);
                p.pc = 0x800F4AD8;
            }
            0x800F4AD8 => {
                p.cycles += 2;
                let b_taken = p.r[18] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F4B40 } else { 0x800F4AE0 };
            }
            0x800F4AE0 => {
                p.cycles += 4;
                p.r[5] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x800F4AF0;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x800E5FFC;
                return;
            }
            0x800F4AF0 => {
                p.cycles += 20;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000002E)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000032)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x0000002E), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000076)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000007A)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x00000076), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000000BE)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x000000C2)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x000000BE), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000106)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000010A)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x00000106), p.r[2] as u16);
                p.pc = 0x800F4B40;
            }
            0x800F4B40 => {
                p.cycles += 2;
                let b_taken = p.r[19] == 0u32;
                p.pc = if b_taken { 0x800F4B54 } else { 0x800F4B48 };
            }
            0x800F4B48 => {
                p.cycles += 3;
                p.r[5] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                p.r[31] = 0x800F4B54;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800F3F20;
                return;
            }
            0x800F4B54 => {
                p.cycles += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800F4B74 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.r[31] = 0x800F4B94;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.pc = 0x8011D15C;
                return;
            }
            0x800F4B94 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F4C18 } else { 0x800F4B9C };
                if b_taken { return; }
            }
            0x800F4B9C => {
                p.cycles += 3;
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[31] = 0x800F4BA8;
                p.r[6] = p.r[29].wrapping_add(0x0000001C);
                p.pc = 0x8011D1CC;
                return;
            }
            0x800F4BA8 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F4C18 } else { 0x800F4BB4 };
                if b_taken { return; }
            }
            0x800F4BB4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F4BD8 } else { 0x800F4BC4 };
            }
            0x800F4BC4 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[31] = 0x800F4BD0;
                p.pc = 0x8011CEE8;
                return;
            }
            0x800F4BD0 => {
                p.cycles += 2;
                p.r[16] = p.r[2].wrapping_add(0x000006DC);
                p.pc = 0x800F4BE8;
                return;
            }
            0x800F4BD8 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[31] = 0x800F4BE4;
                p.pc = 0x8011D0EC;
                return;
            }
            0x800F4BE4 => {
                p.cycles += 1;
                p.r[16] = p.r[2].wrapping_add(0x0000071C);
                p.pc = 0x800F4BE8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

