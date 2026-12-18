// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800CE830 {
        if v_pc >= 0x800CDC54 && v_pc <= 0x800CDE1C { f_800cdc54(p); return; }
        if v_pc >= 0x800CDE20 && v_pc <= 0x800CE00C { f_800cde20(p); return; }
        if v_pc >= 0x800CE01C && v_pc <= 0x800CE180 { f_800ce01c(p); return; }
        if v_pc >= 0x800CE18C && v_pc <= 0x800CE2BC { f_800ce18c(p); return; }
        if v_pc >= 0x800CE2C8 && v_pc <= 0x800CE43C { f_800ce2c8(p); return; }
        if v_pc >= 0x800CE468 && v_pc <= 0x800CE564 { f_800ce468(p); return; }
        if v_pc >= 0x800CE5B4 && v_pc <= 0x800CE6BC { f_800ce5b4(p); return; }
        if v_pc >= 0x800CE6CC && v_pc <= 0x800CE81C { f_800ce6cc(p); return; }
    } else {
        if v_pc >= 0x800CE830 && v_pc <= 0x800D13A8 { f_800ce830(p); return; }
        if v_pc >= 0x800D13AC && v_pc <= 0x800D146C { f_800d13ac(p); return; }
        if v_pc >= 0x800D1474 && v_pc <= 0x800D1530 { f_800d1474(p); return; }
        if v_pc >= 0x800D1544 && v_pc <= 0x800D1630 { f_800d1544(p); return; }
        if v_pc >= 0x800D1638 && v_pc <= 0x800D1710 { f_800d1638(p); return; }
        if v_pc >= 0x800D1718 && v_pc <= 0x800D1850 { f_800d1718(p); return; }
        if v_pc >= 0x800D1858 && v_pc <= 0x800D19D4 { f_800d1858(p); return; }
        if v_pc >= 0x800D19E0 && v_pc <= 0x800D1BC8 { f_800d19e0(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800cdc54(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800CDC54 => {
                p.cycles += 22;
                p.r[8] = 0x1F800000;
                p.w32(p.r[8].wrapping_add(0x00000000), p.r[16]);
                p.w32(p.r[8].wrapping_add(0x00000004), p.r[17]);
                p.w32(p.r[8].wrapping_add(0x00000008), p.r[18]);
                p.w32(p.r[8].wrapping_add(0x0000000C), p.r[19]);
                p.w32(p.r[8].wrapping_add(0x00000010), p.r[20]);
                p.w32(p.r[8].wrapping_add(0x00000014), p.r[21]);
                p.w32(p.r[8].wrapping_add(0x00000018), p.r[22]);
                p.w32(p.r[8].wrapping_add(0x0000001C), p.r[23]);
                p.w32(p.r[8].wrapping_add(0x00000020), p.r[24]);
                p.w32(p.r[8].wrapping_add(0x00000024), p.r[25]);
                p.w32(p.r[8].wrapping_add(0x00000028), p.r[31]);
                p.r[16] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[8].wrapping_add(0x00000030), p.r[16]);
                p.w32(p.r[8].wrapping_add(0x00000038), 0u32);
                p.w32(p.r[8].wrapping_add(0x00000034), p.r[16]);
                p.r[17] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.w32(p.r[8].wrapping_add(0x0000003C), p.r[17]);
                p.w32(p.r[8].wrapping_add(0x00000084), 0u32);
                p.r[18] = p.r[8].wrapping_add(0x000000A4);
                p.w32(p.r[8].wrapping_add(0x000000A0), p.r[18]);
                p.pc = 0x800CDCAC;
            }
            0x800CDCAC => {
                p.cycles += 2;
                let b_taken = (p.r[6] as i32) <= 0;
                p.r[6] = p.r[6].wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x800CE8D4 } else { 0x800CDCB4 };
                if b_taken { return; }
            }
            0x800CDCB4 => {
                p.cycles += 5;
                p.r[16] = p.r32(p.r[8].wrapping_add(0x00000034));
                p.r[18] = p.r32(p.r[5].wrapping_add(0x00000018));
                p.r[14] = p.r32(p.r[5].wrapping_add(0x00000000));
                let b_taken = p.r[18] == p.r[16];
                p.r[19] = p.r[18] << 5;
                p.pc = if b_taken { 0x800CDD28 } else { 0x800CDCC8 };
            }
            0x800CDCC8 => {
                p.cycles += 24;
                p.r[20] = p.r[19].wrapping_add(p.r[7]);
                p.r[21] = p.r32(p.r[20].wrapping_add(0x00000000));
                p.r[22] = p.r32(p.r[20].wrapping_add(0x00000004));
                p.r[23] = p.r32(p.r[20].wrapping_add(0x00000008));
                p.r[24] = p.r32(p.r[20].wrapping_add(0x0000000C));
                p.r[25] = p.r32(p.r[20].wrapping_add(0x00000010));
                p.gte.write_ctrl(0, p.r[21]);
                p.gte.write_ctrl(1, p.r[22]);
                p.gte.write_ctrl(2, p.r[23]);
                p.gte.write_ctrl(3, p.r[24]);
                p.gte.write_ctrl(4, p.r[25]);
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.w32(p.r[8].wrapping_add(0x00000034), p.r[18]);
                p.r[20] = p.r[20].wrapping_add(p.r[19]);
                p.r[21] = p.r32(p.r[20].wrapping_add(0x00000000));
                p.r[22] = p.r32(p.r[20].wrapping_add(0x00000004));
                p.r[23] = p.r32(p.r[20].wrapping_add(0x00000008));
                p.r[24] = p.r32(p.r[20].wrapping_add(0x0000000C));
                p.r[25] = p.r32(p.r[20].wrapping_add(0x00000010));
                p.gte.write_ctrl(8, p.r[21]);
                p.gte.write_ctrl(9, p.r[22]);
                p.gte.write_ctrl(10, p.r[23]);
                p.gte.write_ctrl(11, p.r[24]);
                p.gte.write_ctrl(12, p.r[25]);
                p.pc = 0x800CDD28;
            }
            0x800CDD28 => {
                p.cycles += 5;
                p.r[16] = p.r32(p.r[8].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[5].wrapping_add(0x0000001C));
                                let b_taken = p.r[19] == p.r[16];
                p.w32(p.r[8].wrapping_add(0x00000030), p.r[19]);
                p.pc = if b_taken { 0x800CDE60 } else { 0x800CDD3C };
                if b_taken { return; }
            }
            0x800CDD3C => {
                p.cycles += 5;
                p.r[17] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[22] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[23] = p.r32(p.r[5].wrapping_add(0x0000000C));
                let b_taken = (p.r[17] as i32) >= 0;
                p.r[24] = ((p.r[17] as i32) >> 15) as u32;
                p.pc = if b_taken { 0x800CDD68 } else { 0x800CDD50 };
            }
            0x800CDD50 => {
                p.cycles += 6;
                p.r[17] = 0u32.wrapping_sub(p.r[17]);
                p.r[24] = ((p.r[17] as i32) >> 15) as u32;
                p.r[17] = p.r[17] & 0x7FFF;
                p.r[24] = 0u32.wrapping_sub(p.r[24]);
                p.r[17] = 0u32.wrapping_sub(p.r[17]);
                p.pc = 0x800CDD6C;
            }
            0x800CDD68 => {
                p.cycles += 1;
                p.r[17] = p.r[17] & 0x7FFF;
                p.pc = 0x800CDD6C;
            }
            0x800CDD6C => {
                p.cycles += 2;
                let b_taken = (p.r[22] as i32) >= 0;
                p.r[2] = ((p.r[22] as i32) >> 15) as u32;
                p.pc = if b_taken { 0x800CDD8C } else { 0x800CDD74 };
            }
            0x800CDD74 => {
                p.cycles += 6;
                p.r[22] = 0u32.wrapping_sub(p.r[22]);
                p.r[2] = ((p.r[22] as i32) >> 15) as u32;
                p.r[22] = p.r[22] & 0x7FFF;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[22] = 0u32.wrapping_sub(p.r[22]);
                p.pc = 0x800CDD90;
            }
            0x800CDD8C => {
                p.cycles += 1;
                p.r[22] = p.r[22] & 0x7FFF;
                p.pc = 0x800CDD90;
            }
            0x800CDD90 => {
                p.cycles += 2;
                let b_taken = (p.r[23] as i32) >= 0;
                p.r[3] = ((p.r[23] as i32) >> 15) as u32;
                p.pc = if b_taken { 0x800CDDB0 } else { 0x800CDD98 };
            }
            0x800CDD98 => {
                p.cycles += 6;
                p.r[23] = 0u32.wrapping_sub(p.r[23]);
                p.r[3] = ((p.r[23] as i32) >> 15) as u32;
                p.r[23] = p.r[23] & 0x7FFF;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.r[23] = 0u32.wrapping_sub(p.r[23]);
                p.pc = 0x800CDDB4;
            }
            0x800CDDB0 => {
                p.cycles += 1;
                p.r[23] = p.r[23] & 0x7FFF;
                p.pc = 0x800CDDB4;
            }
            0x800CDDB4 => {
                p.cycles += 15;
                p.gte.write_data(9, p.r[24]);
                p.gte.write_data(10, p.r[2]);
                p.gte.write_data(11, p.r[3]);
                                p.gte.execute(0x4A41E012);
                p.r[24] = p.gte.read_data(25);
                p.r[2] = p.gte.read_data(26);
                p.r[3] = p.gte.read_data(27);
                p.gte.write_data(9, p.r[17]);
                p.gte.write_data(10, p.r[22]);
                p.gte.write_data(11, p.r[23]);
                                p.gte.execute(0x4A49E012);
                let b_taken = (p.r[24] as i32) >= 0;
                p.pc = if b_taken { 0x800CDE00 } else { 0x800CDDF0 };
            }
            0x800CDDF0 => {
                p.cycles += 4;
                p.r[24] = 0u32.wrapping_sub(p.r[24]);
                p.r[24] = p.r[24] << 3;
                p.r[24] = 0u32.wrapping_sub(p.r[24]);
                p.pc = 0x800CDE04;
            }
            0x800CDE00 => {
                p.cycles += 1;
                p.r[24] = p.r[24] << 3;
                p.pc = 0x800CDE04;
            }
            0x800CDE04 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800CDE1C } else { 0x800CDE0C };
            }
            0x800CDE0C => {
                p.cycles += 4;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800CDE20;
                return;
            }
            0x800CDE1C => {
                p.cycles += 1;
                p.r[2] = p.r[2] << 3;
                p.pc = 0x800CDE20;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800cde20(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800CDE20 => {
                p.cycles += 2;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800CDE38 } else { 0x800CDE28 };
            }
            0x800CDE28 => {
                p.cycles += 4;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800CDE3C;
            }
            0x800CDE38 => {
                p.cycles += 1;
                p.r[3] = p.r[3] << 3;
                p.pc = 0x800CDE3C;
            }
            0x800CDE3C => {
                p.cycles += 9;
                p.r[17] = p.gte.read_data(25);
                p.r[22] = p.gte.read_data(26);
                p.r[23] = p.gte.read_data(27);
                p.r[17] = p.r[17].wrapping_add(p.r[24]);
                p.r[22] = p.r[22].wrapping_add(p.r[2]);
                p.r[23] = p.r[23].wrapping_add(p.r[3]);
                p.gte.write_ctrl(5, p.r[17]);
                p.gte.write_ctrl(6, p.r[22]);
                p.gte.write_ctrl(7, p.r[23]);
                p.pc = 0x800CDE60;
            }
            0x800CDE60 => {
                p.cycles += 6;
                p.r[17] = p.r32(p.r[5].wrapping_add(0x00000014));
                p.r[19] = p.r32(p.r[8].wrapping_add(0x00000084));
                p.r[18] = p.r32(p.r[17].wrapping_add(0x00000004));
                                let b_taken = p.r[18] == p.r[19];
                p.r[16] = p.r[18].wrapping_add(0x0000000C);
                p.pc = if b_taken { 0x800CDECC } else { 0x800CDE78 };
            }
            0x800CDE78 => {
                p.cycles += 21;
                p.r[20] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[21] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[22] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[20] = p.r[20] << 4;
                p.r[21] = p.r[21] << 4;
                p.r[22] = p.r[22] << 4;
                p.gte.write_ctrl(13, p.r[20]);
                p.gte.write_ctrl(14, p.r[21]);
                p.gte.write_ctrl(15, p.r[22]);
                                p.r[19] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[20] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[21] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[22] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[23] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.gte.write_ctrl(16, p.r[19]);
                p.gte.write_ctrl(17, p.r[20]);
                p.gte.write_ctrl(18, p.r[21]);
                p.gte.write_ctrl(19, p.r[22]);
                p.gte.write_ctrl(20, p.r[23]);
                p.w32(p.r[8].wrapping_add(0x00000084), p.r[18]);
                p.pc = 0x800CDECC;
            }
            0x800CDECC => {
                p.cycles += 15;
                p.r[16] = (p.r16(p.r[14].wrapping_add(0x0000001A)) as i16 as i32) as u32;
                p.r[17] = p.r32(p.r[5].wrapping_add(0x00000014));
                p.r[18] = p.r[16] & 0x2;
                p.r[19] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.w32(p.r[8].wrapping_add(0x00000078), p.r[18]);
                p.r[18] = p.r[16] >> 3;
                p.w32(p.r[8].wrapping_add(0x00000080), p.r[19]);
                p.r[18] = p.r[18] & 0xFFF;
                p.w32(p.r[8].wrapping_add(0x0000007C), p.r[18]);
                p.r[13] = p.r32(p.r[14].wrapping_add(0x00000004));
                p.r[16] = p.r32(p.r[14].wrapping_add(0x00000008));
                p.r[9] = p.r32(p.r[14].wrapping_add(0x0000000C));
                p.w32(p.r[8].wrapping_add(0x00000048), p.r[16]);
                p.r[25] = p.r32(p.r[14].wrapping_add(0x00000010));
                p.w32(p.r[8].wrapping_add(0x00000050), 0u32);
                p.pc = 0x800CDF08;
            }
            0x800CDF08 => {
                p.cycles += 4;
                p.r[16] = p.r32(p.r[8].wrapping_add(0x00000050));
                p.r[17] = p.r32(p.r[8].wrapping_add(0x0000003C));
                let b_taken = p.r[25] == p.r[16];
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x800CE8CC } else { 0x800CDF18 };
                if b_taken { return; }
            }
            0x800CDF18 => {
                p.cycles += 4;
                p.w32(p.r[8].wrapping_add(0x00000050), p.r[16]);
                p.r[16] = if p.r[17] < p.r[10] { 1 } else { 0 };
                let b_taken = p.r[16] != 0u32;
                p.r[11] = p.r[10].wrapping_add(0x00000008);
                p.pc = if b_taken { 0x800CE8D4 } else { 0x800CDF28 };
                if b_taken { return; }
            }
            0x800CDF28 => {
                p.cycles += 8;
                p.r[16] = p.r32(p.r[9].wrapping_add(0x0000000C));
                p.r[17] = 0u32 | 0x3;
                p.r[18] = p.r[16] >> 22;
                p.r[19] = p.r[16] >> 16;
                p.r[19] = p.r[19] & 0x7;
                p.r[12] = p.r[18] & 0x3;
                let b_taken = p.r[17] != p.r[19];
                p.r[12] = p.r[12] << 2;
                p.pc = if b_taken { 0x800CE084 } else { 0x800CDF48 };
                if b_taken { return; }
            }
            0x800CDF48 => {
                p.cycles += 21;
                p.r[20] = p.r32(p.r[9].wrapping_add(0x00000004));
                p.r[18] = (p.r16(p.r[9].wrapping_add(0x00000008)) as i16 as i32) as u32;
                p.r[17] = ((p.r[20] as i32) >> 16) as u32;
                p.r[20] = p.r[20] << 16;
                p.r[20] = ((p.r[20] as i32) >> 16) as u32;
                p.r[20] = p.r[20] << 3;
                p.r[20] = p.r[20].wrapping_add(p.r[13]);
                p.r[17] = p.r[17] << 3;
                p.r[17] = p.r[17].wrapping_add(p.r[13]);
                p.r[18] = p.r[18] << 3;
                p.r[18] = p.r[18].wrapping_add(p.r[13]);
                p.r[21] = if (p.r[16] as i32) < (0u32 as i32) { 1 } else { 0 };
                let v_c2 = p.r32(p.r[20].wrapping_add(0x00000000)); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[20].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                let v_c2 = p.r32(p.r[17].wrapping_add(0x00000000)); p.gte.write_data(2, v_c2);
                let v_c2 = p.r32(p.r[17].wrapping_add(0x00000004)); p.gte.write_data(3, v_c2);
                let v_c2 = p.r32(p.r[18].wrapping_add(0x00000000)); p.gte.write_data(4, v_c2);
                let v_c2 = p.r32(p.r[18].wrapping_add(0x00000004)); p.gte.write_data(5, v_c2);
                p.gte.execute(0x4A280030);
                let b_taken = p.r[21] != 0u32;
                p.pc = if b_taken { 0x800CDFC8 } else { 0x800CDF9C };
            }
            0x800CDF9C => {
                p.cycles += 5;
                p.gte.execute(0x4B400006);
                p.r[22] = p.gte.read_data(24);
                p.r[23] = p.r32(p.r[8].wrapping_add(0x00000088));
                let b_taken = (p.r[22] as i32) < 0;
                p.pc = if b_taken { 0x800CDFC0 } else { 0x800CDFB0 };
            }
            0x800CDFB0 => {
                p.cycles += 2;
                let b_taken = p.r[23] == 0u32;
                p.pc = if b_taken { 0x800CDFC8 } else { 0x800CDFB8 };
            }
            0x800CDFB8 => {
                p.cycles += 2;
                p.pc = 0x800CE8B8;
                return;
            }
            0x800CDFC0 => {
                p.cycles += 2;
                let b_taken = p.r[23] == 0u32;
                p.pc = if b_taken { 0x800CE8B8 } else { 0x800CDFC8 };
                if b_taken { return; }
            }
            0x800CDFC8 => {
                p.cycles += 12;
                let v_c2 = p.gte.read_data(12); p.w32(p.r[11].wrapping_add(0x00000000), v_c2);
                p.r[22] = p.r[11].wrapping_add(p.r[12]);
                let v_c2 = p.gte.read_data(13); p.w32(p.r[22].wrapping_add(0x00000000), v_c2);
                p.r[22] = p.r[22].wrapping_add(p.r[12]);
                let v_c2 = p.gte.read_data(14); p.w32(p.r[22].wrapping_add(0x00000000), v_c2);
                p.r[20] = p.gte.read_data(17);
                p.r[21] = p.gte.read_data(18);
                p.r[22] = p.gte.read_data(19);
                p.r[18] = p.r32(p.r[5].wrapping_add(0x00000010));
                p.r[23] = if (p.r[20] as i32) < (p.r[21] as i32) { 1 } else { 0 };
                let b_taken = p.r[23] != 0u32;
                p.r[2] = p.r[21].wrapping_add(0u32);
                p.pc = if b_taken { 0x800CDFFC } else { 0x800CDFF8 };
            }
            0x800CDFF8 => {
                p.cycles += 1;
                p.r[2] = p.r[20].wrapping_add(0u32);
                p.pc = 0x800CDFFC;
            }
            0x800CDFFC => {
                p.cycles += 3;
                p.r[23] = if (p.r[2] as i32) < (p.r[22] as i32) { 1 } else { 0 };
                let b_taken = p.r[23] != 0u32;
                p.r[3] = p.r[22].wrapping_add(0u32);
                p.pc = if b_taken { 0x800CE00C } else { 0x800CE008 };
            }
            0x800CE008 => {
                p.cycles += 1;
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800CE00C;
            }
            0x800CE00C => {
                p.cycles += 4;
                p.r[15] = ((p.r[3] as i32) >> (p.r[18] & 31)) as u32;
                p.r[21] = if (p.r[15] as i32) < 1024 { 1 } else { 0 };
                let b_taken = p.r[21] != 0u32;
                p.r[21] = if (p.r[15] as i32) < 4096 { 1 } else { 0 };
                p.pc = if b_taken { 0x800CE058 } else { 0x800CE01C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ce01c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800CE01C => {
                p.cycles += 2;
                let b_taken = p.r[21] == 0u32;
                p.r[21] = p.r[15].wrapping_add(0xFFFFFC00);
                p.pc = if b_taken { 0x800CE030 } else { 0x800CE024 };
            }
            0x800CE024 => {
                p.cycles += 3;
                p.r[15] = ((p.r[21] as i32) >> 2) as u32;
                p.r[15] = p.r[15].wrapping_add(0x00000400);
                p.pc = 0x800CE07C;
            }
            0x800CE030 => {
                p.cycles += 3;
                p.r[21] = if (p.r[15] as i32) < 16384 { 1 } else { 0 };
                let b_taken = p.r[21] == 0u32;
                p.r[21] = p.r[15].wrapping_add(0xFFFFF000);
                p.pc = if b_taken { 0x800CE048 } else { 0x800CE03C };
            }
            0x800CE03C => {
                p.cycles += 3;
                p.r[15] = ((p.r[21] as i32) >> 3) as u32;
                p.r[15] = p.r[15].wrapping_add(0x00000700);
                p.pc = 0x800CE07C;
            }
            0x800CE048 => {
                p.cycles += 4;
                p.r[21] = p.r[15].wrapping_add(0xFFFFC000);
                p.r[15] = ((p.r[21] as i32) >> 5) as u32;
                p.r[15] = p.r[15].wrapping_add(0x00000D00);
                p.pc = 0x800CE07C;
            }
            0x800CE058 => {
                p.cycles += 2;
                let b_taken = (p.r[15] as i32) <= 0;
                p.r[21] = p.r16(p.r[9].wrapping_add(0x0000000C)) as u32;
                p.pc = if b_taken { 0x800CE07C } else { 0x800CE060 };
            }
            0x800CE060 => {
                p.cycles += 6;
                                p.r[21] = p.r[21] << 19;
                p.r[21] = ((p.r[21] as i32) >> 26) as u32;
                p.r[15] = p.r[15].wrapping_add(p.r[21]);
                let b_taken = (p.r[15] as i32) > 0;
                p.pc = if b_taken { 0x800CE07C } else { 0x800CE078 };
            }
            0x800CE078 => {
                p.cycles += 1;
                p.r[15] = 0u32 | 0x1;
                p.pc = 0x800CE07C;
            }
            0x800CE07C => {
                p.cycles += 2;
                p.r[17] = p.r[15].wrapping_add(0xFFFFFFFF);
                p.pc = 0x800CE5B4;
                return;
            }
            0x800CE084 => {
                p.cycles += 3;
                p.r[17] = 0u32 | 0x4;
                let b_taken = p.r[17] != p.r[19];
                p.r[17] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800CE210 } else { 0x800CE090 };
                if b_taken { return; }
            }
            0x800CE090 => {
                p.cycles += 26;
                p.r[20] = p.r32(p.r[9].wrapping_add(0x00000004));
                p.r[18] = p.r32(p.r[9].wrapping_add(0x00000008));
                p.r[17] = ((p.r[20] as i32) >> 16) as u32;
                p.r[21] = ((p.r[18] as i32) >> 16) as u32;
                p.r[20] = p.r[20] << 16;
                p.r[20] = ((p.r[20] as i32) >> 16) as u32;
                p.r[18] = p.r[18] << 16;
                p.r[18] = ((p.r[18] as i32) >> 16) as u32;
                p.r[20] = p.r[20] << 3;
                p.r[20] = p.r[20].wrapping_add(p.r[13]);
                p.r[17] = p.r[17] << 3;
                p.r[17] = p.r[17].wrapping_add(p.r[13]);
                p.r[18] = p.r[18] << 3;
                p.r[18] = p.r[18].wrapping_add(p.r[13]);
                p.r[21] = p.r[21] << 3;
                p.r[21] = p.r[21].wrapping_add(p.r[13]);
                p.r[22] = if (p.r[16] as i32) < (0u32 as i32) { 1 } else { 0 };
                let v_c2 = p.r32(p.r[20].wrapping_add(0x00000000)); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[20].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                let v_c2 = p.r32(p.r[17].wrapping_add(0x00000000)); p.gte.write_data(2, v_c2);
                let v_c2 = p.r32(p.r[17].wrapping_add(0x00000004)); p.gte.write_data(3, v_c2);
                let v_c2 = p.r32(p.r[18].wrapping_add(0x00000000)); p.gte.write_data(4, v_c2);
                let v_c2 = p.r32(p.r[18].wrapping_add(0x00000004)); p.gte.write_data(5, v_c2);
                p.gte.execute(0x4A280030);
                let b_taken = p.r[22] != 0u32;
                p.pc = if b_taken { 0x800CE124 } else { 0x800CE0F8 };
            }
            0x800CE0F8 => {
                p.cycles += 5;
                p.gte.execute(0x4B400006);
                p.r[23] = p.gte.read_data(24);
                p.r[2] = p.r32(p.r[8].wrapping_add(0x00000088));
                let b_taken = (p.r[23] as i32) < 0;
                p.pc = if b_taken { 0x800CE11C } else { 0x800CE10C };
            }
            0x800CE10C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800CE124 } else { 0x800CE114 };
            }
            0x800CE114 => {
                p.cycles += 2;
                p.pc = 0x800CE8B8;
                return;
            }
            0x800CE11C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800CE8B8 } else { 0x800CE124 };
                if b_taken { return; }
            }
            0x800CE124 => {
                p.cycles += 18;
                let v_c2 = p.gte.read_data(12); p.w32(p.r[11].wrapping_add(0x00000000), v_c2);
                p.r[23] = p.r[11].wrapping_add(p.r[12]);
                let v_c2 = p.gte.read_data(13); p.w32(p.r[23].wrapping_add(0x00000000), v_c2);
                p.r[23] = p.r[23].wrapping_add(p.r[12]);
                let v_c2 = p.gte.read_data(14); p.w32(p.r[23].wrapping_add(0x00000000), v_c2);
                let v_c2 = p.r32(p.r[21].wrapping_add(0x00000000)); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[21].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                                p.gte.execute(0x4A180001);
                p.r[23] = p.r[23].wrapping_add(p.r[12]);
                let v_c2 = p.gte.read_data(14); p.w32(p.r[23].wrapping_add(0x00000000), v_c2);
                p.r[20] = p.gte.read_data(16);
                p.r[21] = p.gte.read_data(17);
                p.r[22] = p.gte.read_data(18);
                p.r[23] = p.gte.read_data(19);
                p.r[3] = if (p.r[20] as i32) < (p.r[21] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.r[2] = p.r[21].wrapping_add(0u32);
                p.pc = if b_taken { 0x800CE170 } else { 0x800CE16C };
            }
            0x800CE16C => {
                p.cycles += 1;
                p.r[2] = p.r[20].wrapping_add(0u32);
                p.pc = 0x800CE170;
            }
            0x800CE170 => {
                p.cycles += 3;
                p.r[3] = if (p.r[2] as i32) < (p.r[22] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.r[24] = p.r[22].wrapping_add(0u32);
                p.pc = if b_taken { 0x800CE180 } else { 0x800CE17C };
            }
            0x800CE17C => {
                p.cycles += 1;
                p.r[24] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800CE180;
            }
            0x800CE180 => {
                p.cycles += 3;
                p.r[3] = if (p.r[24] as i32) < (p.r[23] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.r[2] = p.r[23].wrapping_add(0u32);
                p.pc = if b_taken { 0x800CE190 } else { 0x800CE18C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ce18c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800CE18C => {
                p.cycles += 1;
                p.r[2] = p.r[24].wrapping_add(0u32);
                p.pc = 0x800CE190;
            }
            0x800CE190 => {
                p.cycles += 6;
                p.r[20] = p.r32(p.r[5].wrapping_add(0x00000010));
                                p.r[15] = ((p.r[2] as i32) >> (p.r[20] & 31)) as u32;
                p.r[21] = if (p.r[15] as i32) < 1024 { 1 } else { 0 };
                let b_taken = p.r[21] != 0u32;
                p.r[21] = if (p.r[15] as i32) < 4096 { 1 } else { 0 };
                p.pc = if b_taken { 0x800CE1E4 } else { 0x800CE1A8 };
            }
            0x800CE1A8 => {
                p.cycles += 2;
                let b_taken = p.r[21] == 0u32;
                p.r[21] = p.r[15].wrapping_add(0xFFFFFC00);
                p.pc = if b_taken { 0x800CE1BC } else { 0x800CE1B0 };
            }
            0x800CE1B0 => {
                p.cycles += 3;
                p.r[15] = ((p.r[21] as i32) >> 2) as u32;
                p.r[15] = p.r[15].wrapping_add(0x00000400);
                p.pc = 0x800CE208;
            }
            0x800CE1BC => {
                p.cycles += 3;
                p.r[21] = if (p.r[15] as i32) < 16384 { 1 } else { 0 };
                let b_taken = p.r[21] == 0u32;
                p.r[21] = p.r[15].wrapping_add(0xFFFFF000);
                p.pc = if b_taken { 0x800CE1D4 } else { 0x800CE1C8 };
            }
            0x800CE1C8 => {
                p.cycles += 3;
                p.r[15] = ((p.r[21] as i32) >> 3) as u32;
                p.r[15] = p.r[15].wrapping_add(0x00000700);
                p.pc = 0x800CE208;
            }
            0x800CE1D4 => {
                p.cycles += 4;
                p.r[21] = p.r[15].wrapping_add(0xFFFFC000);
                p.r[15] = ((p.r[21] as i32) >> 5) as u32;
                p.r[15] = p.r[15].wrapping_add(0x00000D00);
                p.pc = 0x800CE208;
            }
            0x800CE1E4 => {
                p.cycles += 2;
                let b_taken = (p.r[15] as i32) <= 0;
                p.r[21] = p.r16(p.r[9].wrapping_add(0x0000000C)) as u32;
                p.pc = if b_taken { 0x800CE208 } else { 0x800CE1EC };
            }
            0x800CE1EC => {
                p.cycles += 6;
                                p.r[21] = p.r[21] << 19;
                p.r[21] = ((p.r[21] as i32) >> 26) as u32;
                p.r[15] = p.r[15].wrapping_add(p.r[21]);
                let b_taken = (p.r[15] as i32) > 0;
                p.pc = if b_taken { 0x800CE208 } else { 0x800CE204 };
            }
            0x800CE204 => {
                p.cycles += 1;
                p.r[15] = 0u32 | 0x1;
                p.pc = 0x800CE208;
            }
            0x800CE208 => {
                p.cycles += 2;
                p.r[17] = p.r[15].wrapping_add(0xFFFFFFFF);
                p.pc = 0x800CE5B4;
                return;
            }
            0x800CE210 => {
                p.cycles += 2;
                let b_taken = p.r[17] != p.r[19];
                p.r[17] = (p.r16(p.r[9].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.pc = if b_taken { 0x800CE43C } else { 0x800CE218 };
                if b_taken { return; }
            }
            0x800CE218 => {
                p.cycles += 27;
                p.r[18] = p.gte.read_ctrl(26);
                p.r[17] = p.r[17] << 3;
                p.r[17] = p.r[17].wrapping_add(p.r[13]);
                p.r[19] = (p.r16(p.r[9].wrapping_add(0x00000008)) as i16 as i32) as u32;
                p.r[20] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[21] = p.r32(p.r[17].wrapping_add(0x00000004));
                                p.r[23] = p.r[21].wrapping_add(p.r[19]);
                p.r[22] = p.r[21].wrapping_sub(p.r[19]);
                p.gte.write_data(0, p.r[20]);
                p.gte.write_data(1, p.r[23]);
                p.gte.write_data(2, p.r[20]);
                p.gte.write_data(3, p.r[22]);
                p.gte.write_data(4, p.r[20]);
                p.gte.write_data(5, p.r[22]);
                                p.gte.execute(0x4A280030);
                                p.r[21] = p.gte.read_data(12);
                p.r[24] = p.gte.read_data(13);
                p.r[17] = p.gte.read_data(17);
                p.r[19] = p.gte.read_data(18);
                p.r[20] = p.gte.read_data(19);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000010));
                p.r[22] = if (p.r[17] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                let b_taken = p.r[22] != 0u32;
                p.r[23] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x800CE288 } else { 0x800CE284 };
            }
            0x800CE284 => {
                p.cycles += 1;
                p.r[23] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800CE288;
            }
            0x800CE288 => {
                p.cycles += 3;
                p.r[22] = if (p.r[23] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                let b_taken = p.r[22] != 0u32;
                p.r[20] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x800CE298 } else { 0x800CE294 };
            }
            0x800CE294 => {
                p.cycles += 1;
                p.r[20] = p.r[23].wrapping_add(0u32);
                p.pc = 0x800CE298;
            }
            0x800CE298 => {
                p.cycles += 4;
                p.r[15] = ((p.r[20] as i32) >> (p.r[2] & 31)) as u32;
                p.r[20] = if (p.r[15] as i32) < 1024 { 1 } else { 0 };
                let b_taken = p.r[20] != 0u32;
                p.r[20] = if (p.r[15] as i32) < 4096 { 1 } else { 0 };
                p.pc = if b_taken { 0x800CE2E4 } else { 0x800CE2A8 };
                if b_taken { return; }
            }
            0x800CE2A8 => {
                p.cycles += 2;
                let b_taken = p.r[20] == 0u32;
                p.r[20] = p.r[15].wrapping_add(0xFFFFFC00);
                p.pc = if b_taken { 0x800CE2BC } else { 0x800CE2B0 };
            }
            0x800CE2B0 => {
                p.cycles += 3;
                p.r[15] = ((p.r[20] as i32) >> 2) as u32;
                p.r[15] = p.r[15].wrapping_add(0x00000400);
                p.pc = 0x800CE308;
                return;
            }
            0x800CE2BC => {
                p.cycles += 3;
                p.r[20] = if (p.r[15] as i32) < 16384 { 1 } else { 0 };
                let b_taken = p.r[20] == 0u32;
                p.r[20] = p.r[15].wrapping_add(0xFFFFF000);
                p.pc = if b_taken { 0x800CE2D4 } else { 0x800CE2C8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ce2c8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800CE2C8 => {
                p.cycles += 3;
                p.r[15] = ((p.r[20] as i32) >> 3) as u32;
                p.r[15] = p.r[15].wrapping_add(0x00000700);
                p.pc = 0x800CE308;
            }
            0x800CE2D4 => {
                p.cycles += 4;
                p.r[20] = p.r[15].wrapping_add(0xFFFFC000);
                p.r[15] = ((p.r[20] as i32) >> 5) as u32;
                p.r[15] = p.r[15].wrapping_add(0x00000D00);
                p.pc = 0x800CE308;
            }
            0x800CE2E4 => {
                p.cycles += 2;
                let b_taken = (p.r[15] as i32) <= 0;
                p.r[20] = p.r16(p.r[9].wrapping_add(0x0000000C)) as u32;
                p.pc = if b_taken { 0x800CE308 } else { 0x800CE2EC };
            }
            0x800CE2EC => {
                p.cycles += 6;
                                p.r[20] = p.r[20] << 19;
                p.r[20] = ((p.r[20] as i32) >> 26) as u32;
                p.r[15] = p.r[15].wrapping_add(p.r[20]);
                let b_taken = (p.r[15] as i32) > 0;
                p.pc = if b_taken { 0x800CE308 } else { 0x800CE304 };
            }
            0x800CE304 => {
                p.cycles += 1;
                p.r[15] = 0u32 | 0x1;
                p.pc = 0x800CE308;
            }
            0x800CE308 => {
                p.cycles += 3;
                p.r[20] = p.r[15].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[20] as i32) <= 0;
                p.pc = if b_taken { 0x800CE8B8 } else { 0x800CE314 };
                if b_taken { return; }
            }
            0x800CE314 => {
                p.cycles += 3;
                p.r[20] = if (p.r[20] as i32) < 4095 { 1 } else { 0 };
                let b_taken = p.r[20] == 0u32;
                p.pc = if b_taken { 0x800CE8B8 } else { 0x800CE320 };
                if b_taken { return; }
            }
            0x800CE320 => {
                p.cycles += 14;
                p.w32(p.r[8].wrapping_add(0x0000008C), p.r[4]);
                p.w32(p.r[8].wrapping_add(0x00000090), p.r[5]);
                p.w32(p.r[8].wrapping_add(0x00000094), p.r[6]);
                p.w32(p.r[8].wrapping_add(0x00000098), p.r[7]);
                p.w32(p.r[8].wrapping_add(0x0000009C), p.r[16]);
                p.r[23] = ((p.r[21] as i32) >> 16) as u32;
                p.r[19] = ((p.r[24] as i32) >> 16) as u32;
                p.r[20] = p.r[21] << 16;
                p.r[20] = ((p.r[20] as i32) >> 16) as u32;
                p.r[22] = p.r[24] << 16;
                p.r[22] = ((p.r[22] as i32) >> 16) as u32;
                p.r[4] = p.r[23].wrapping_sub(p.r[19]);
                p.r[31] = 0x800CE358;
                p.r[5] = p.r[20].wrapping_sub(p.r[22]);
                p.pc = 0x80140E04;
                return;
            }
            0x800CE358 => {
                p.cycles += 7;
                p.r[3] = (p.r16(p.r[9].wrapping_add(0x00000006)) as i16 as i32) as u32;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[24] = p.r[2].wrapping_add(0u32);
                p.op_mult(p.r[3], p.r[18]);
                p.r[16] = p.lo;
                p.r[31] = 0x800CE374;
                p.pc = 0x8013F260;
                return;
            }
            0x800CE374 => {
                p.cycles += 6;
                p.r[18] = p.r[2].wrapping_add(0u32);
                p.op_div(p.r[16], p.r[17]);
                p.r[4] = p.r[24].wrapping_add(0u32);
                p.r[17] = p.lo;
                let b_taken = (p.r[17] as i32) > 0;
                p.r[3] = p.r[3].wrapping_add(p.r[3]);
                p.pc = if b_taken { 0x800CE390 } else { 0x800CE38C };
            }
            0x800CE38C => {
                p.cycles += 1;
                p.r[17] = 0u32 | 0x1;
                p.pc = 0x800CE390;
            }
            0x800CE390 => {
                p.cycles += 3;
                p.r[21] = if (p.r[17] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[21] != 0u32;
                p.pc = if b_taken { 0x800CE3A0 } else { 0x800CE39C };
            }
            0x800CE39C => {
                p.cycles += 1;
                p.r[17] = 0u32 | p.r[3];
                p.pc = 0x800CE3A0;
            }
            0x800CE3A0 => {
                p.cycles += 2;
                p.r[31] = 0x800CE3A8;
                p.pc = 0x8013F33C;
                return;
            }
            0x800CE3A8 => {
                p.cycles += 4;
                p.op_mult(p.r[17], p.r[18]);
                p.r[21] = p.lo;
                let b_taken = (p.r[21] as i32) >= 0;
                p.pc = if b_taken { 0x800CE3BC } else { 0x800CE3B8 };
            }
            0x800CE3B8 => {
                p.cycles += 1;
                p.r[21] = p.r[21].wrapping_add(0x00000FFF);
                p.pc = 0x800CE3BC;
            }
            0x800CE3BC => {
                p.cycles += 5;
                p.r[21] = ((p.r[21] as i32) >> 12) as u32;
                p.op_mult(p.r[17], p.r[2]);
                p.r[2] = p.lo;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800CE3D4 } else { 0x800CE3D0 };
            }
            0x800CE3D0 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                p.pc = 0x800CE3D4;
            }
            0x800CE3D4 => {
                p.cycles += 26;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.r[17] = p.r[20].wrapping_add(p.r[21]);
                p.w16(p.r[11].wrapping_add(0x00000000), p.r[17] as u16);
                p.r[17] = p.r[23].wrapping_sub(p.r[2]);
                p.w16(p.r[11].wrapping_add(0x00000002), p.r[17] as u16);
                p.r[18] = p.r[11].wrapping_add(p.r[12]);
                p.r[17] = p.r[20].wrapping_sub(p.r[21]);
                p.w16(p.r[18].wrapping_add(0x00000000), p.r[17] as u16);
                p.r[17] = p.r[23].wrapping_add(p.r[2]);
                p.w16(p.r[18].wrapping_add(0x00000002), p.r[17] as u16);
                p.r[18] = p.r[18].wrapping_add(p.r[12]);
                p.r[17] = p.r[22].wrapping_add(p.r[21]);
                p.w16(p.r[18].wrapping_add(0x00000000), p.r[17] as u16);
                p.r[17] = p.r[19].wrapping_sub(p.r[2]);
                p.w16(p.r[18].wrapping_add(0x00000002), p.r[17] as u16);
                p.r[18] = p.r[18].wrapping_add(p.r[12]);
                p.r[17] = p.r[22].wrapping_sub(p.r[21]);
                p.w16(p.r[18].wrapping_add(0x00000000), p.r[17] as u16);
                p.r[17] = p.r[19].wrapping_add(p.r[2]);
                p.w16(p.r[18].wrapping_add(0x00000002), p.r[17] as u16);
                p.r[4] = p.r32(p.r[8].wrapping_add(0x0000008C));
                p.r[5] = p.r32(p.r[8].wrapping_add(0x00000090));
                p.r[6] = p.r32(p.r[8].wrapping_add(0x00000094));
                p.r[7] = p.r32(p.r[8].wrapping_add(0x00000098));
                p.r[16] = p.r32(p.r[8].wrapping_add(0x0000009C));
                p.pc = 0x800CE5C4;
                return;
            }
            0x800CE43C => {
                p.cycles += 11;
                p.r[18] = p.gte.read_ctrl(26);
                p.r[17] = p.r[17] << 3;
                p.r[17] = p.r[17].wrapping_add(p.r[13]);
                let v_c2 = p.r32(p.r[17].wrapping_add(0x00000000)); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[17].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                                p.gte.execute(0x4A180001);
                p.r[19] = p.gte.read_data(19);
                                let b_taken = p.r[19] == 0u32;
                let v_c2 = p.gte.read_data(14); p.w32(p.r[8].wrapping_add(0x00000054), v_c2);
                p.pc = if b_taken { 0x800CE8B8 } else { 0x800CE468 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ce468(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800CE468 => {
                p.cycles += 6;
                p.r[20] = p.r32(p.r[5].wrapping_add(0x00000010));
                                p.r[15] = ((p.r[19] as i32) >> (p.r[20] & 31)) as u32;
                p.r[21] = if (p.r[15] as i32) < 1024 { 1 } else { 0 };
                let b_taken = p.r[21] != 0u32;
                p.r[21] = if (p.r[15] as i32) < 4096 { 1 } else { 0 };
                p.pc = if b_taken { 0x800CE4BC } else { 0x800CE480 };
            }
            0x800CE480 => {
                p.cycles += 2;
                let b_taken = p.r[21] == 0u32;
                p.r[21] = p.r[15].wrapping_add(0xFFFFFC00);
                p.pc = if b_taken { 0x800CE494 } else { 0x800CE488 };
            }
            0x800CE488 => {
                p.cycles += 3;
                p.r[15] = ((p.r[21] as i32) >> 2) as u32;
                p.r[15] = p.r[15].wrapping_add(0x00000400);
                p.pc = 0x800CE4E0;
            }
            0x800CE494 => {
                p.cycles += 3;
                p.r[21] = if (p.r[15] as i32) < 16384 { 1 } else { 0 };
                let b_taken = p.r[21] == 0u32;
                p.r[21] = p.r[15].wrapping_add(0xFFFFF000);
                p.pc = if b_taken { 0x800CE4AC } else { 0x800CE4A0 };
            }
            0x800CE4A0 => {
                p.cycles += 3;
                p.r[15] = ((p.r[21] as i32) >> 3) as u32;
                p.r[15] = p.r[15].wrapping_add(0x00000700);
                p.pc = 0x800CE4E0;
            }
            0x800CE4AC => {
                p.cycles += 4;
                p.r[21] = p.r[15].wrapping_add(0xFFFFC000);
                p.r[15] = ((p.r[21] as i32) >> 5) as u32;
                p.r[15] = p.r[15].wrapping_add(0x00000D00);
                p.pc = 0x800CE4E0;
            }
            0x800CE4BC => {
                p.cycles += 2;
                let b_taken = (p.r[15] as i32) <= 0;
                p.r[21] = p.r16(p.r[9].wrapping_add(0x0000000C)) as u32;
                p.pc = if b_taken { 0x800CE4E0 } else { 0x800CE4C4 };
            }
            0x800CE4C4 => {
                p.cycles += 6;
                                p.r[21] = p.r[21] << 19;
                p.r[21] = ((p.r[21] as i32) >> 26) as u32;
                p.r[15] = p.r[15].wrapping_add(p.r[21]);
                let b_taken = (p.r[15] as i32) > 0;
                p.pc = if b_taken { 0x800CE4E0 } else { 0x800CE4DC };
            }
            0x800CE4DC => {
                p.cycles += 1;
                p.r[15] = 0u32 | 0x1;
                p.pc = 0x800CE4E0;
            }
            0x800CE4E0 => {
                p.cycles += 3;
                p.r[20] = p.r[15].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[20] as i32) <= 0;
                p.pc = if b_taken { 0x800CE8B8 } else { 0x800CE4EC };
                if b_taken { return; }
            }
            0x800CE4EC => {
                p.cycles += 3;
                p.r[20] = if (p.r[20] as i32) < 4095 { 1 } else { 0 };
                let b_taken = p.r[20] == 0u32;
                p.r[20] = (p.r16(p.r[9].wrapping_add(0x00000006)) as i16 as i32) as u32;
                p.pc = if b_taken { 0x800CE8B8 } else { 0x800CE4F8 };
                if b_taken { return; }
            }
            0x800CE4F8 => {
                p.cycles += 17;
                                p.op_mult(p.r[20], p.r[18]);
                p.r[22] = p.lo;
                p.r[21] = (p.r16(p.r[9].wrapping_add(0x00000008)) as i16 as i32) as u32;
                                p.op_div(p.r[22], p.r[19]);
                p.r[22] = p.lo;
                                                p.op_mult(p.r[21], p.r[18]);
                p.r[23] = p.lo;
                                                p.op_div(p.r[23], p.r[19]);
                p.r[23] = p.lo;
                let b_taken = (p.r[22] as i32) > 0;
                p.r[20] = if (p.r[22] as i32) < 501 { 1 } else { 0 };
                p.pc = if b_taken { 0x800CE540 } else { 0x800CE53C };
            }
            0x800CE53C => {
                p.cycles += 1;
                p.r[22] = 0u32 | 0x1;
                p.pc = 0x800CE540;
            }
            0x800CE540 => {
                p.cycles += 2;
                let b_taken = p.r[20] != 0u32;
                p.pc = if b_taken { 0x800CE54C } else { 0x800CE548 };
            }
            0x800CE548 => {
                p.cycles += 1;
                p.r[22] = 0u32 | 0x1F4;
                p.pc = 0x800CE54C;
            }
            0x800CE54C => {
                p.cycles += 2;
                let b_taken = (p.r[23] as i32) > 0;
                p.r[20] = if (p.r[23] as i32) < 501 { 1 } else { 0 };
                p.pc = if b_taken { 0x800CE558 } else { 0x800CE554 };
            }
            0x800CE554 => {
                p.cycles += 1;
                p.r[23] = 0u32 | 0x1;
                p.pc = 0x800CE558;
            }
            0x800CE558 => {
                p.cycles += 2;
                let b_taken = p.r[20] != 0u32;
                p.pc = if b_taken { 0x800CE564 } else { 0x800CE560 };
            }
            0x800CE560 => {
                p.cycles += 1;
                p.r[23] = 0u32 | 0x1F4;
                p.pc = 0x800CE564;
            }
            0x800CE564 => {
                p.cycles += 20;
                p.r[17] = p.r16(p.r[8].wrapping_add(0x00000054)) as u32;
                p.r[18] = p.r16(p.r[8].wrapping_add(0x00000056)) as u32;
                p.r[19] = p.r[17].wrapping_sub(p.r[22]);
                p.w16(p.r[11].wrapping_add(0x00000000), p.r[19] as u16);
                p.r[20] = p.r[18].wrapping_sub(p.r[23]);
                p.w16(p.r[11].wrapping_add(0x00000002), p.r[20] as u16);
                p.r[22] = p.r[22] << 1;
                p.r[23] = p.r[23] << 1;
                p.r[17] = p.r[19].wrapping_add(p.r[22]);
                p.r[2] = p.r[11].wrapping_add(p.r[12]);
                p.w16(p.r[2].wrapping_add(0x00000000), p.r[17] as u16);
                p.w16(p.r[2].wrapping_add(0x00000002), p.r[20] as u16);
                p.r[2] = p.r[2].wrapping_add(p.r[12]);
                p.r[18] = p.r[20].wrapping_add(p.r[23]);
                p.w16(p.r[2].wrapping_add(0x00000000), p.r[19] as u16);
                p.w16(p.r[2].wrapping_add(0x00000002), p.r[18] as u16);
                p.r[2] = p.r[2].wrapping_add(p.r[12]);
                p.w16(p.r[2].wrapping_add(0x00000000), p.r[17] as u16);
                p.w16(p.r[2].wrapping_add(0x00000002), p.r[18] as u16);
                p.pc = 0x800CE5C4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ce5b4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800CE5B4 => {
                p.cycles += 2;
                let b_taken = (p.r[17] as i32) < 0;
                p.pc = if b_taken { 0x800CE8B8 } else { 0x800CE5BC };
                if b_taken { return; }
            }
            0x800CE5BC => {
                p.cycles += 3;
                p.r[17] = if (p.r[17] as i32) < 4095 { 1 } else { 0 };
                let b_taken = p.r[17] == 0u32;
                p.r[17] = p.r8(p.r[9].wrapping_add(0x00000001)) as u32;
                p.pc = if b_taken { 0x800CE8B8 } else { 0x800CE5C8 };
                if b_taken { return; }
            }
            0x800CE5C4 => {
                p.cycles += 1;
                p.r[17] = p.r8(p.r[9].wrapping_add(0x00000001)) as u32;
                p.pc = 0x800CE5C8;
            }
            0x800CE5C8 => {
                p.cycles += 6;
                p.r[18] = p.r[16] >> 19;
                p.r[18] = p.r[18] & 0x7;
                p.r[19] = p.r[9].wrapping_add(0x00000010);
                p.r[20] = p.r[10].wrapping_add(0x00000004);
                let b_taken = p.r[18] == 0u32;
                p.r[2] = p.r[16] >> 24;
                p.pc = if b_taken { 0x800CE65C } else { 0x800CE5E0 };
            }
            0x800CE5E0 => {
                p.cycles += 6;
                p.r[2] = p.r[2] & 0xF;
                p.r[2] = p.r[2] << 2;
                p.r[21] = p.r[2].wrapping_add(p.r[19]);
                p.r[22] = 0u32 | 0x1;
                let b_taken = p.r[22] != p.r[18];
                p.r[23] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800CE5FC } else { 0x800CE5F8 };
            }
            0x800CE5F8 => {
                p.cycles += 1;
                p.r[22] = 0u32.wrapping_add(0u32);
                p.pc = 0x800CE5FC;
            }
            0x800CE5FC => {
                p.cycles += 2;
                let b_taken = p.r[23] != p.r[17];
                p.r[22] = p.r[22] << 1;
                p.pc = if b_taken { 0x800CE608 } else { 0x800CE604 };
            }
            0x800CE604 => {
                p.cycles += 1;
                p.r[23] = 0u32.wrapping_add(0u32);
                p.pc = 0x800CE608;
            }
            0x800CE608 => {
                p.cycles += 4;
                p.r[23] = p.r[23] << 2;
                p.r[2] = if (p.r[17] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x800CE61C } else { 0x800CE618 };
            }
            0x800CE618 => {
                p.cycles += 1;
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800CE61C;
            }
            0x800CE61C => {
                p.cycles += 1;
                p.r[3] = p.r32(p.r[8].wrapping_add(0x00000048));
                p.pc = 0x800CE620;
            }
            0x800CE620 => {
                p.cycles += 11;
                p.r[24] = (p.r16(p.r[21].wrapping_add(0x00000000)) as i16 as i32) as u32;
                                p.r[24] = p.r[24] << 3;
                p.r[24] = p.r[24].wrapping_add(p.r[3]);
                let v_c2 = p.r32(p.r[24].wrapping_add(0x00000000)); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[24].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                let v_c2 = p.r32(p.r[19].wrapping_add(0x00000000)); p.gte.write_data(6, v_c2);
                p.gte.execute(0x4B08041B);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] == 0u32;
                let v_c2 = p.gte.read_data(22); p.w32(p.r[20].wrapping_add(0x00000000), v_c2);
                p.pc = if b_taken { 0x800CE678 } else { 0x800CE64C };
            }
            0x800CE64C => {
                p.cycles += 4;
                p.r[21] = p.r[21].wrapping_add(p.r[22]);
                p.r[19] = p.r[19].wrapping_add(p.r[23]);
                p.r[20] = p.r[20].wrapping_add(p.r[12]);
                p.pc = 0x800CE620;
                if p.cycles >= p.next_event { return; }
            }
            0x800CE65C => {
                p.cycles += 5;
                p.r[21] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[17] = p.r[17].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[20].wrapping_add(0x00000000), p.r[21]);
                let b_taken = p.r[17] == 0u32;
                p.r[20] = p.r[20].wrapping_add(p.r[12]);
                p.pc = if b_taken { 0x800CE678 } else { 0x800CE670 };
            }
            0x800CE670 => {
                p.cycles += 2;
                p.r[19] = p.r[19].wrapping_add(0x00000004);
                p.pc = 0x800CE65C;
                if p.cycles >= p.next_event { return; }
            }
            0x800CE678 => {
                p.cycles += 5;
                p.r[17] = (p.r16(p.r[9].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[19] = p.r[19].wrapping_add(0x00000004);
                p.r[17] = p.r[17] & 0x7F;
                let b_taken = p.r[17] == 0u32;
                p.r[18] = p.r[10].wrapping_add(0x0000000C);
                p.pc = if b_taken { 0x800CE6A8 } else { 0x800CE68C };
            }
            0x800CE68C => {
                p.cycles += 1;
                p.r[24] = (p.r16(p.r[19].wrapping_add(0x00000006)) as i16 as i32) as u32;
                p.pc = 0x800CE690;
            }
            0x800CE690 => {
                p.cycles += 6;
                p.r[21] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[17] = p.r[17].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[18].wrapping_add(0x00000000), p.r[21]);
                p.r[18] = p.r[18].wrapping_add(p.r[12]);
                let b_taken = p.r[17] != 0u32;
                p.r[19] = p.r[19].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x800CE690 } else { 0x800CE6A8 };
                if p.cycles >= p.next_event { return; }
            }
            0x800CE6A8 => {
                p.cycles += 5;
                p.r[18] = p.r32(p.r[8].wrapping_add(0x00000040));
                                p.r[17] = if (p.r[15] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[17] == 0u32;
                p.r[18] = (p.r16(p.r[14].wrapping_add(0x0000001A)) as i16 as i32) as u32;
                p.pc = if b_taken { 0x800CE758 } else { 0x800CE6BC };
                if b_taken { return; }
            }
            0x800CE6BC => {
                p.cycles += 4;
                p.r[17] = p.r32(p.r[8].wrapping_add(0x00000038));
                p.r[18] = p.r[18] & 0x4;
                let b_taken = p.r[18] == 0u32;
                p.r[18] = if (p.r[17] as i32) < 200 { 1 } else { 0 };
                p.pc = if b_taken { 0x800CE758 } else { 0x800CE6CC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ce6cc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800CE6CC => {
                p.cycles += 2;
                let b_taken = p.r[18] == 0u32;
                p.r[2] = if (p.r[17] as i32) < 71 { 1 } else { 0 };
                p.pc = if b_taken { 0x800CE758 } else { 0x800CE6D4 };
            }
            0x800CE6D4 => {
                p.cycles += 3;
                p.r[18] = p.r32(p.r[8].wrapping_add(0x000000A0));
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800CE6E4 } else { 0x800CE6E0 };
            }
            0x800CE6E0 => {
                p.cycles += 1;
                p.r[18] = p.r32(p.r[8].wrapping_add(0x0000004C));
                p.pc = 0x800CE6E4;
            }
            0x800CE6E4 => {
                p.cycles += 8;
                p.r[21] = p.r32(p.r[8].wrapping_add(0x00000078));
                p.w16(p.r[18].wrapping_add(0x00000008), p.r[24] as u16);
                p.w32(p.r[18].wrapping_add(0x00000000), p.r[9]);
                p.w32(p.r[18].wrapping_add(0x00000004), p.r[10]);
                p.r[22] = p.r32(p.r[8].wrapping_add(0x0000007C));
                p.r[20] = p.r32(p.r[8].wrapping_add(0x00000080));
                let b_taken = p.r[22] == 0u32;
                p.r[19] = p.r[15].wrapping_add(0u32);
                p.pc = if b_taken { 0x800CE708 } else { 0x800CE704 };
            }
            0x800CE704 => {
                p.cycles += 1;
                p.r[19] = p.r[22].wrapping_add(0u32);
                p.pc = 0x800CE708;
            }
            0x800CE708 => {
                p.cycles += 2;
                let b_taken = p.r[20] == 0u32;
                p.pc = if b_taken { 0x800CE714 } else { 0x800CE710 };
            }
            0x800CE710 => {
                p.cycles += 1;
                p.r[19] = p.r[20].wrapping_add(0u32);
                p.pc = 0x800CE714;
            }
            0x800CE714 => {
                p.cycles += 2;
                let b_taken = p.r[21] == 0u32;
                p.pc = if b_taken { 0x800CE720 } else { 0x800CE71C };
            }
            0x800CE71C => {
                p.cycles += 1;
                p.r[19] = 0u32.wrapping_sub(p.r[19]);
                p.pc = 0x800CE720;
            }
            0x800CE720 => {
                p.cycles += 5;
                p.w16(p.r[18].wrapping_add(0x0000000A), p.r[19] as u16);
                p.r[18] = p.r[18].wrapping_add(0x0000000C);
                p.w32(p.r[8].wrapping_add(0x000000A0), p.r[18]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800CE738 } else { 0x800CE734 };
            }
            0x800CE734 => {
                p.cycles += 1;
                p.w32(p.r[8].wrapping_add(0x0000004C), p.r[18]);
                p.pc = 0x800CE738;
            }
            0x800CE738 => {
                p.cycles += 8;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.w32(p.r[8].wrapping_add(0x00000038), p.r[17]);
                p.r[17] = p.r8(p.r[9].wrapping_add(0x00000003)) as u32;
                                p.r[17] = p.r[17] << 2;
                p.r[10] = p.r[10].wrapping_add(p.r[17]);
                p.r[10] = p.r[10].wrapping_add(0x00000004);
                p.pc = 0x800CE8B8;
                return;
            }
            0x800CE758 => {
                p.cycles += 4;
                p.r[17] = p.r32(p.r[8].wrapping_add(0x00000080));
                p.r[18] = p.r32(p.r[8].wrapping_add(0x0000007C));
                let b_taken = p.r[17] == 0u32;
                p.pc = if b_taken { 0x800CE770 } else { 0x800CE768 };
            }
            0x800CE768 => {
                p.cycles += 2;
                p.r[15] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800CE77C;
            }
            0x800CE770 => {
                p.cycles += 2;
                let b_taken = p.r[18] == 0u32;
                p.pc = if b_taken { 0x800CE77C } else { 0x800CE778 };
            }
            0x800CE778 => {
                p.cycles += 1;
                p.r[15] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800CE77C;
            }
            0x800CE77C => {
                p.cycles += 5;
                p.r[18] = p.r32(p.r[9].wrapping_add(0x00000000));
                p.r[17] = p.r32(p.r[8].wrapping_add(0x00000078));
                p.r[18] = p.r[18] & 0x80;
                let b_taken = p.r[17] != 0u32;
                p.pc = if b_taken { 0x800CE798 } else { 0x800CE790 };
            }
            0x800CE790 => {
                p.cycles += 2;
                let b_taken = p.r[18] == 0u32;
                p.pc = if b_taken { 0x800CE880 } else { 0x800CE798 };
                if b_taken { return; }
            }
            0x800CE798 => {
                p.cycles += 33;
                p.r[16] = p.r[10].wrapping_add(0u32);
                p.r[20] = p.r8(p.r[9].wrapping_add(0x00000003)) as u32;
                                p.r[20] = p.r[20] << 2;
                p.r[10] = p.r[10].wrapping_add(p.r[20]);
                p.r[10] = p.r[10].wrapping_add(0x00000004);
                p.r[20] = p.r32(p.r[8].wrapping_add(0x00000060));
                p.r[21] = p.r32(p.r[8].wrapping_add(0x00000064));
                p.r[22] = p.r32(p.r[8].wrapping_add(0x00000068));
                p.w32(p.r[10].wrapping_add(0x00000000), p.r[20]);
                p.w32(p.r[10].wrapping_add(0x00000004), p.r[21]);
                p.w32(p.r[10].wrapping_add(0x00000008), p.r[22]);
                p.r[20] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[21] = p.r[15].wrapping_add(0u32);
                p.r[21] = p.r[21] << 2;
                p.r[20] = p.r[20].wrapping_add(p.r[21]);
                p.r[22] = 0u32 | 0x2;
                p.r[21] = p.r32(p.r[20].wrapping_add(0x00000000));
                p.r[23] = (p.r8(p.r[20].wrapping_add(0x00000003)) as i8 as i32) as u32;
                p.w32(p.r[10].wrapping_add(0x00000000), p.r[21]);
                p.w8(p.r[10].wrapping_add(0x00000003), p.r[22] as u8);
                p.w32(p.r[20].wrapping_add(0x00000000), p.r[10]);
                p.w8(p.r[20].wrapping_add(0x00000003), p.r[23] as u8);
                p.r[10] = p.r[10].wrapping_add(0x0000000C);
                p.r[22] = p.r8(p.r[9].wrapping_add(0x00000003)) as u32;
                p.r[21] = p.r32(p.r[20].wrapping_add(0x00000000));
                p.r[23] = (p.r8(p.r[20].wrapping_add(0x00000003)) as i8 as i32) as u32;
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[21]);
                p.w8(p.r[16].wrapping_add(0x00000003), p.r[22] as u8);
                p.w32(p.r[20].wrapping_add(0x00000000), p.r[16]);
                p.w8(p.r[20].wrapping_add(0x00000003), p.r[23] as u8);
                let b_taken = p.r[17] != 0u32;
                p.pc = if b_taken { 0x800CE830 } else { 0x800CE81C };
                if b_taken { return; }
            }
            0x800CE81C => {
                p.cycles += 5;
                p.r[16] = p.r32(p.r[8].wrapping_add(0x00000060));
                p.r[21] = p.r32(p.r[8].wrapping_add(0x00000064));
                p.r[22] = p.r32(p.r[8].wrapping_add(0x00000068));
                p.pc = 0x800CE83C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ce830(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800CE830 => {
                p.cycles += 3;
                p.r[16] = p.r32(p.r[8].wrapping_add(0x0000006C));
                p.r[21] = p.r32(p.r[8].wrapping_add(0x00000070));
                p.r[22] = p.r32(p.r[8].wrapping_add(0x00000074));
                p.pc = 0x800CE83C;
            }
            0x800CE83C => {
                p.cycles += 5;
                p.w32(p.r[10].wrapping_add(0x00000000), p.r[16]);
                p.w32(p.r[10].wrapping_add(0x00000004), p.r[21]);
                p.w32(p.r[10].wrapping_add(0x00000008), p.r[22]);
                let b_taken = p.r[18] == 0u32;
                p.pc = if b_taken { 0x800CE85C } else { 0x800CE850 };
            }
            0x800CE850 => {
                p.cycles += 3;
                p.r[23] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.w8(p.r[10].wrapping_add(0x00000004), p.r[24] as u8);
                p.w32(p.r[10].wrapping_add(0x00000008), p.r[23]);
                p.pc = 0x800CE85C;
            }
            0x800CE85C => {
                p.cycles += 9;
                p.r[22] = 0u32 | 0x2;
                p.r[21] = p.r32(p.r[20].wrapping_add(0x00000000));
                p.r[23] = (p.r8(p.r[20].wrapping_add(0x00000003)) as i8 as i32) as u32;
                p.w32(p.r[10].wrapping_add(0x00000000), p.r[21]);
                p.w8(p.r[10].wrapping_add(0x00000003), p.r[22] as u8);
                p.w32(p.r[20].wrapping_add(0x00000000), p.r[10]);
                p.w8(p.r[20].wrapping_add(0x00000003), p.r[23] as u8);
                p.r[10] = p.r[10].wrapping_add(0x0000000C);
                p.pc = 0x800CE8B8;
            }
            0x800CE880 => {
                p.cycles += 14;
                p.r[17] = p.r8(p.r[9].wrapping_add(0x00000003)) as u32;
                p.r[18] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[19] = p.r[15].wrapping_add(0u32);
                p.r[19] = p.r[19] << 2;
                p.r[18] = p.r[18].wrapping_add(p.r[19]);
                p.r[20] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[21] = (p.r8(p.r[18].wrapping_add(0x00000003)) as i8 as i32) as u32;
                p.w32(p.r[10].wrapping_add(0x00000000), p.r[20]);
                p.w8(p.r[10].wrapping_add(0x00000003), p.r[17] as u8);
                p.w32(p.r[18].wrapping_add(0x00000000), p.r[10]);
                p.w8(p.r[18].wrapping_add(0x00000003), p.r[21] as u8);
                p.r[17] = p.r[17] << 2;
                p.r[10] = p.r[10].wrapping_add(p.r[17]);
                p.r[10] = p.r[10].wrapping_add(0x00000004);
                p.pc = 0x800CE8B8;
            }
            0x800CE8B8 => {
                p.cycles += 5;
                p.r[17] = p.r8(p.r[9].wrapping_add(0x00000002)) as u32;
                                p.r[17] = p.r[17] << 2;
                p.r[9] = p.r[9].wrapping_add(p.r[17]);
                p.pc = 0x800CDF08;
                return;
            }
            0x800CE8CC => {
                p.cycles += 2;
                p.r[5] = p.r[5].wrapping_add(0x00000020);
                p.pc = 0x800CDCAC;
                return;
            }
            0x800CE8D4 => {
                p.cycles += 15;
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[10]);
                p.r[16] = p.r32(p.r[8].wrapping_add(0x00000000));
                p.r[17] = p.r32(p.r[8].wrapping_add(0x00000004));
                p.r[18] = p.r32(p.r[8].wrapping_add(0x00000008));
                p.r[19] = p.r32(p.r[8].wrapping_add(0x0000000C));
                p.r[20] = p.r32(p.r[8].wrapping_add(0x00000010));
                p.r[21] = p.r32(p.r[8].wrapping_add(0x00000014));
                p.r[22] = p.r32(p.r[8].wrapping_add(0x00000018));
                p.r[23] = p.r32(p.r[8].wrapping_add(0x0000001C));
                p.r[24] = p.r32(p.r[8].wrapping_add(0x00000020));
                p.r[25] = p.r32(p.r[8].wrapping_add(0x00000024));
                p.r[31] = p.r32(p.r[8].wrapping_add(0x00000028));
                                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D1318 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[4] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[31] = 0x800D1330;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80150C50;
                return;
            }
            0x800D1330 => {
                p.cycles += 2;
                p.r[31] = 0x800D1338;
                p.pc = 0x800D1C30;
                return;
            }
            0x800D1338 => {
                p.cycles += 2;
                p.r[31] = 0x800D1340;
                p.pc = 0x801551E8;
                return;
            }
            0x800D1340 => {
                p.cycles += 7;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000010));
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x0000118C);
                p.w32(p.r[28].wrapping_add(0x00000510), p.r[2]);
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800D1368 } else { 0x800D135C };
            }
            0x800D135C => {
                p.cycles += 3;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x0000128C);
                p.w32(p.r[28].wrapping_add(0x00000514), p.r[2]);
                p.pc = 0x800D1368;
            }
            0x800D1368 => {
                p.cycles += 2;
                p.r[31] = 0x800D1370;
                p.pc = 0x8011A700;
                return;
            }
            0x800D1370 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000008));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D138C } else { 0x800D1380 };
            }
            0x800D1380 => {
                p.cycles += 3;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x0000138C);
                p.w32(p.r[28].wrapping_add(0x00000518), p.r[2]);
                p.pc = 0x800D138C;
            }
            0x800D138C => {
                p.cycles += 2;
                p.r[31] = 0x800D1394;
                p.pc = 0x801518D8;
                return;
            }
            0x800D1394 => {
                p.cycles += 2;
                p.r[31] = 0x800D139C;
                p.pc = 0x8011EDAC;
                return;
            }
            0x800D139C => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x2;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0u32 | 0x14;
                p.pc = if b_taken { 0x800D13AC } else { 0x800D13A8 };
                if b_taken { return; }
            }
            0x800D13A8 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0xF;
                p.pc = 0x800D13AC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d13ac(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D13AC => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000014), p.r[2]);
                p.r[17] = 0x80180000;
                p.r[17] = p.r[17].wrapping_add(0x0000118C);
                p.pc = 0x800D13B8;
            }
            0x800D13B8 => {
                p.cycles += 2;
                p.r[31] = 0x800D13C0;
                p.pc = 0x800D18A0;
                return;
            }
            0x800D13C0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D17F0 } else { 0x800D13C8 };
                if b_taken { return; }
            }
            0x800D13C8 => {
                p.cycles += 2;
                p.r[31] = 0x800D13D0;
                p.pc = 0x801551E8;
                return;
            }
            0x800D13D0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000510));
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x0000118C);
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800D13E8 } else { 0x800D13E4 };
            }
            0x800D13E4 => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000080);
                p.pc = 0x800D13E8;
            }
            0x800D13E8 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000004));
                                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.w32(p.r[28].wrapping_add(0x00000510), p.r[3]);
                p.r[31] = 0x800D1404;
                p.r[5] = 0u32 | 0x1000;
                p.pc = 0x80141938;
                return;
            }
            0x800D1404 => {
                p.cycles += 2;
                p.r[31] = 0x800D140C;
                p.pc = 0x80150E00;
                return;
            }
            0x800D140C => {
                p.cycles += 2;
                p.r[31] = 0x800D1414;
                p.pc = 0x80126464;
                return;
            }
            0x800D1414 => {
                p.cycles += 2;
                p.r[31] = 0x800D141C;
                p.pc = 0x800DC348;
                return;
            }
            0x800D141C => {
                p.cycles += 2;
                p.r[31] = 0x800D1424;
                p.pc = 0x8014B45C;
                return;
            }
            0x800D1424 => {
                p.cycles += 2;
                p.r[31] = 0x800D142C;
                p.pc = 0x80114B48;
                return;
            }
            0x800D142C => {
                p.cycles += 2;
                p.r[31] = 0x800D1434;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80155E80;
                return;
            }
            0x800D1434 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000510));
                p.r[31] = 0x800D1440;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800D8230;
                return;
            }
            0x800D1440 => {
                p.cycles += 2;
                p.r[31] = 0x800D1448;
                p.pc = 0x800D87B4;
                return;
            }
            0x800D1448 => {
                p.cycles += 2;
                p.r[31] = 0x800D1450;
                p.pc = 0x80129AF8;
                return;
            }
            0x800D1450 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x2;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800D146C } else { 0x800D145C };
            }
            0x800D145C => {
                p.cycles += 2;
                p.r[31] = 0x800D1464;
                p.pc = 0x800D4D58;
                return;
            }
            0x800D1464 => {
                p.cycles += 2;
                p.r[31] = 0x800D146C;
                p.pc = 0x800D6188;
                return;
            }
            0x800D146C => {
                p.cycles += 2;
                p.r[31] = 0x800D1474;
                p.pc = 0x80129AF8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d1474(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D1474 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800D1490 } else { 0x800D1480 };
            }
            0x800D1480 => {
                p.cycles += 2;
                p.r[31] = 0x800D1488;
                p.pc = 0x800D5AF0;
                return;
            }
            0x800D1488 => {
                p.cycles += 2;
                p.r[31] = 0x800D1490;
                p.pc = 0x801274C0;
                return;
            }
            0x800D1490 => {
                p.cycles += 2;
                p.r[31] = 0x800D1498;
                p.pc = 0x80129AF8;
                return;
            }
            0x800D1498 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x3;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800D14AC } else { 0x800D14A4 };
            }
            0x800D14A4 => {
                p.cycles += 2;
                p.r[31] = 0x800D14AC;
                p.pc = 0x800D6800;
                return;
            }
            0x800D14AC => {
                p.cycles += 2;
                p.r[31] = 0x800D14B4;
                p.pc = 0x80129AF8;
                return;
            }
            0x800D14B4 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x5;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800D14C8 } else { 0x800D14C0 };
            }
            0x800D14C0 => {
                p.cycles += 2;
                p.r[31] = 0x800D14C8;
                p.pc = 0x801277A8;
                return;
            }
            0x800D14C8 => {
                p.cycles += 2;
                p.r[31] = 0x800D14D0;
                p.pc = 0x80129AF8;
                return;
            }
            0x800D14D0 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x7;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800D14E4 } else { 0x800D14DC };
            }
            0x800D14DC => {
                p.cycles += 2;
                p.r[31] = 0x800D14E4;
                p.pc = 0x80127CE0;
                return;
            }
            0x800D14E4 => {
                p.cycles += 2;
                p.r[31] = 0x800D14EC;
                p.pc = 0x80110A40;
                return;
            }
            0x800D14EC => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000510));
                p.r[31] = 0x800D14F8;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80110BE4;
                return;
            }
            0x800D14F8 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000510));
                p.r[31] = 0x800D1504;
                p.pc = 0x8014B484;
                return;
            }
            0x800D1504 => {
                p.cycles += 2;
                p.r[31] = 0x800D150C;
                p.pc = 0x80152194;
                return;
            }
            0x800D150C => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000510));
                p.r[31] = 0x800D1518;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80152284;
                return;
            }
            0x800D1518 => {
                p.cycles += 2;
                p.r[31] = 0x800D1520;
                p.pc = 0x8011A700;
                return;
            }
            0x800D1520 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000010));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D15A0 } else { 0x800D1530 };
                if b_taken { return; }
            }
            0x800D1530 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000514));
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x0000128C);
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800D1548 } else { 0x800D1544 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d1544(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D1544 => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000080);
                p.pc = 0x800D1548;
            }
            0x800D1548 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.w32(p.r[28].wrapping_add(0x00000514), p.r[3]);
                p.r[31] = 0x800D1558;
                p.r[5] = 0u32 | 0x1000;
                p.pc = 0x80141938;
                return;
            }
            0x800D1558 => {
                p.cycles += 2;
                p.r[31] = 0x800D1560;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x80155E80;
                return;
            }
            0x800D1560 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000510));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000514));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[5] = 0u32 | 0x1;
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = 0x800D157C;
                p.pc = 0x800D8230;
                return;
            }
            0x800D157C => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000514));
                p.r[31] = 0x800D1588;
                p.pc = 0x8014B484;
                return;
            }
            0x800D1588 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000514));
                p.r[31] = 0x800D1594;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80110BE4;
                return;
            }
            0x800D1594 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000514));
                p.pc = 0x800D1618;
            }
            0x800D15A0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000008));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D1620 } else { 0x800D15B0 };
            }
            0x800D15B0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000518));
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x0000138C);
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800D15C8 } else { 0x800D15C4 };
            }
            0x800D15C4 => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000080);
                p.pc = 0x800D15C8;
            }
            0x800D15C8 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.w32(p.r[28].wrapping_add(0x00000518), p.r[3]);
                p.r[31] = 0x800D15D8;
                p.r[5] = 0u32 | 0x1000;
                p.pc = 0x80141938;
                return;
            }
            0x800D15D8 => {
                p.cycles += 2;
                p.r[31] = 0x800D15E0;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x80155E80;
                return;
            }
            0x800D15E0 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000510));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000518));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[5] = 0u32 | 0x1;
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = 0x800D15FC;
                p.pc = 0x800D8230;
                return;
            }
            0x800D15FC => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000518));
                p.r[31] = 0x800D1608;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80110BE4;
                return;
            }
            0x800D1608 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000518));
                p.r[31] = 0x800D1614;
                p.pc = 0x8014B484;
                return;
            }
            0x800D1614 => {
                p.cycles += 1;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000518));
                p.pc = 0x800D1618;
            }
            0x800D1618 => {
                p.cycles += 2;
                p.r[31] = 0x800D1620;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80152284;
                return;
            }
            0x800D1620 => {
                p.cycles += 2;
                p.r[31] = 0x800D1628;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x801414CC;
                return;
            }
            0x800D1628 => {
                p.cycles += 2;
                p.r[31] = 0x800D1630;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014510C;
                return;
            }
            0x800D1630 => {
                p.cycles += 2;
                p.r[31] = 0x800D1638;
                p.pc = 0x801551E8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d1638(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D1638 => {
                p.cycles += 2;
                p.r[31] = 0x800D1640;
                p.r[4] = p.r[2].wrapping_sub(p.r[16]);
                p.pc = 0x801553C8;
                return;
            }
            0x800D1640 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000014));
                                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800D1628 } else { 0x800D1654 };
                if b_taken { return; }
            }
            0x800D1654 => {
                p.cycles += 2;
                p.r[31] = 0x800D165C;
                p.pc = 0x8015531C;
                return;
            }
            0x800D165C => {
                p.cycles += 3;
                p.r[2] = p.r[2] << 16;
                p.r[31] = 0x800D1668;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x800D19B0;
                return;
            }
            0x800D1668 => {
                p.cycles += 2;
                p.r[31] = 0x800D1670;
                p.pc = 0x80155214;
                return;
            }
            0x800D1670 => {
                p.cycles += 2;
                p.r[31] = 0x800D1678;
                p.pc = 0x801551E8;
                return;
            }
            0x800D1678 => {
                p.cycles += 2;
                p.r[31] = 0x800D1680;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80148B1C;
                return;
            }
            0x800D1680 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000510));
                p.r[31] = 0x800D168C;
                p.r[4] = p.r[4].wrapping_add(0x00000010);
                p.pc = 0x80141AA4;
                return;
            }
            0x800D168C => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000510));
                p.r[31] = 0x800D1698;
                p.r[4] = p.r[4].wrapping_add(0x0000006C);
                p.pc = 0x80141BA0;
                return;
            }
            0x800D1698 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000510));
                                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[31] = 0x800D16AC;
                p.r[4] = p.r[4].wrapping_add(0x00003FFC);
                p.pc = 0x80141A30;
                return;
            }
            0x800D16AC => {
                p.cycles += 2;
                p.r[31] = 0x800D16B4;
                p.pc = 0x8011EDC4;
                return;
            }
            0x800D16B4 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800D17B0 } else { 0x800D16C0 };
                if b_taken { return; }
            }
            0x800D16C0 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000010));
                                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 2 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D1718 } else { 0x800D16D0 };
                if b_taken { return; }
            }
            0x800D16D0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D16E8 } else { 0x800D16D8 };
            }
            0x800D16D8 => {
                p.cycles += 2;
                let b_taken = p.r[3] == 0u32;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800D16FC } else { 0x800D16E0 };
            }
            0x800D16E0 => {
                p.cycles += 2;
                p.pc = 0x800D17B0;
                return;
            }
            0x800D16E8 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[3] == p.r[2];
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800D1768 } else { 0x800D16F4 };
                if b_taken { return; }
            }
            0x800D16F4 => {
                p.cycles += 2;
                p.pc = 0x800D17B0;
                return;
            }
            0x800D16FC => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x00000510));
                                p.r[5] = p.r[5] ^ p.r[17];
                p.r[31] = 0x800D1710;
                p.r[5] = if p.r[5] < 0x00000001 { 1 } else { 0 };
                p.pc = 0x800F8370;
                return;
            }
            0x800D1710 => {
                p.cycles += 2;
                p.pc = 0x800D17B0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d1718(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D1718 => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x00000510));
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = p.r[5] ^ p.r[17];
                p.r[31] = 0x800D172C;
                p.r[5] = if p.r[5] < 0x00000001 { 1 } else { 0 };
                p.pc = 0x800F9084;
                return;
            }
            0x800D172C => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000514));
                p.r[31] = 0x800D1738;
                p.r[4] = p.r[4].wrapping_add(0x00000010);
                p.pc = 0x80141AA4;
                return;
            }
            0x800D1738 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000514));
                                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[31] = 0x800D174C;
                p.r[4] = p.r[4].wrapping_add(0x00003FFC);
                p.pc = 0x80141A30;
                return;
            }
            0x800D174C => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x00000510));
                p.r[4] = 0u32 | 0x1;
                p.r[5] = p.r[5] ^ p.r[17];
                p.r[31] = 0x800D1760;
                p.r[5] = if p.r[5] < 0x00000001 { 1 } else { 0 };
                p.pc = 0x800F9084;
                return;
            }
            0x800D1760 => {
                p.cycles += 2;
                p.pc = 0x800D17B0;
            }
            0x800D1768 => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x00000510));
                                p.r[5] = p.r[5] ^ p.r[17];
                p.r[31] = 0x800D177C;
                p.r[5] = if p.r[5] < 0x00000001 { 1 } else { 0 };
                p.pc = 0x800F9D48;
                return;
            }
            0x800D177C => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000514));
                p.r[31] = 0x800D1788;
                p.r[4] = p.r[4].wrapping_add(0x00000010);
                p.pc = 0x80141AA4;
                return;
            }
            0x800D1788 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000514));
                                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[31] = 0x800D179C;
                p.r[4] = p.r[4].wrapping_add(0x00003FFC);
                p.pc = 0x80141A30;
                return;
            }
            0x800D179C => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x00000510));
                p.r[4] = 0u32 | 0x1;
                p.r[5] = p.r[5] ^ p.r[17];
                p.r[31] = 0x800D17B0;
                p.r[5] = if p.r[5] < 0x00000001 { 1 } else { 0 };
                p.pc = 0x800F9D48;
                return;
            }
            0x800D17B0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000008));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D17E0 } else { 0x800D17C0 };
            }
            0x800D17C0 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000518));
                p.r[31] = 0x800D17CC;
                p.r[4] = p.r[4].wrapping_add(0x00000010);
                p.pc = 0x80141AA4;
                return;
            }
            0x800D17CC => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000518));
                                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[31] = 0x800D17E0;
                p.r[4] = p.r[4].wrapping_add(0x00003FFC);
                p.pc = 0x80141A30;
                return;
            }
            0x800D17E0 => {
                p.cycles += 2;
                p.r[31] = 0x800D17E8;
                p.pc = 0x80129528;
                return;
            }
            0x800D17E8 => {
                p.cycles += 2;
                p.pc = 0x800D13B8;
                return;
            }
            0x800D17F0 => {
                p.cycles += 2;
                p.r[31] = 0x800D17F8;
                p.pc = 0x801518CC;
                return;
            }
            0x800D17F8 => {
                p.cycles += 2;
                p.r[31] = 0x800D1800;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80150C50;
                return;
            }
            0x800D1800 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000004));
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D181C => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000000));
                                p.r[2] = if (p.r[3] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 3;
                p.pc = if b_taken { 0x800D1850 } else { 0x800D1830 };
            }
            0x800D1830 => {
                p.cycles += 8;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x00001170), p.r[4]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x0000116C), p.r[5]);
                p.r[2] = p.r[3].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x800D1850;
            }
            0x800D1850 => {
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

pub fn f_800d1858(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D1858 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000000));
                p.r[3] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[4] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.pc = 0x800D186C;
            }
            0x800D186C => {
                p.cycles += 9;
                p.r[2] = if (p.r[3] as i32) < 4 { 1 } else { 0 };
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w32(p.r[1].wrapping_add(0x00001170), 0u32);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w32(p.r[1].wrapping_add(0x0000116C), p.r[5]);
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x800D186C } else { 0x800D1890 };
                if p.cycles >= p.next_event { return; }
            }
            0x800D1890 => {
                p.cycles += 4;
                p.w32(p.r[28].wrapping_add(0x00000000), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000004), 0u32);
                let j_tgt = p.r[31];
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.pc = j_tgt;
                return;
            }
            0x800D18A0 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000000));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = if b_taken { 0x800D1914 } else { 0x800D18BC };
            }
            0x800D18BC => {
                p.cycles += 3;
                p.r[18] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800D1908 } else { 0x800D18C8 };
            }
            0x800D18C8 => {
                p.cycles += 2;
                p.r[17] = 0x80180000;
                p.r[17] = p.r[17].wrapping_add(0x0000116C);
                p.pc = 0x800D18D0;
            }
            0x800D18D0 => {
                p.cycles += 2;
                p.r[31] = 0x800D18D8;
                p.pc = 0x8015531C;
                return;
            }
            0x800D18D8 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.w32(p.r[17].wrapping_add(0x00000000), p.r[3]);
                p.pc = if b_taken { 0x800D18F4 } else { 0x800D18F0 };
            }
            0x800D18F0 => {
                p.cycles += 1;
                p.r[18] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800D18F4;
            }
            0x800D18F4 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000000));
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000008);
                p.pc = if b_taken { 0x800D18D0 } else { 0x800D1908 };
                if p.cycles >= p.next_event { return; }
            }
            0x800D1908 => {
                p.cycles += 3;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[18] != p.r[2];
                p.r[2] = p.r[18] << 3;
                p.pc = if b_taken { 0x800D191C } else { 0x800D1914 };
            }
            0x800D1914 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x800D1994;
            }
            0x800D191C => {
                p.cycles += 9;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001170));
                p.r[5] = p.r32(p.r[28].wrapping_add(0x00000000));
                p.r[16] = p.r[18].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = if (p.r[16] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D1984 } else { 0x800D1940 };
            }
            0x800D1940 => {
                p.cycles += 1;
                p.r[4] = p.r[16] << 3;
                p.pc = 0x800D1944;
            }
            0x800D1944 => {
                p.cycles += 16;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001170));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x0000116C));
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w32(p.r[1].wrapping_add(0x00001168), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w32(p.r[1].wrapping_add(0x00001164), p.r[3]);
                p.r[2] = if (p.r[16] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000008);
                p.pc = if b_taken { 0x800D1944 } else { 0x800D1984 };
                if p.cycles >= p.next_event { return; }
            }
            0x800D1984 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000000));
                p.r[2] = 0u32 | 0x1;
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[28].wrapping_add(0x00000000), p.r[3]);
                p.pc = 0x800D1994;
            }
            0x800D1994 => {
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
            0x800D19B0 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000018));
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w32(p.r[28].wrapping_add(0x00000018), p.r[2]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D19C8 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000018), 0u32);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D19D4 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000018));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d19e0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D19E0 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x0000118C);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D19F0 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000510));
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x0000118C);
                p.r[2] = p.r[2] ^ p.r[3];
                let j_tgt = p.r[31];
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.pc = j_tgt;
                return;
            }
            0x800D1A08 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000510));
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x0000118C);
                p.r[2] = p.r[2] ^ p.r[3];
                let j_tgt = p.r[31];
                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.pc = j_tgt;
                return;
            }
            0x800D1A20 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000510));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D1A2C => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x0000118C);
                p.w32(p.r[28].wrapping_add(0x00000510), p.r[2]);
                let b_taken = p.r[4] == 0u32;
                p.r[2] = p.r[2].wrapping_add(0x00000080);
                p.pc = if b_taken { 0x800D1A44 } else { 0x800D1A40 };
            }
            0x800D1A40 => {
                p.cycles += 1;
                p.w32(p.r[28].wrapping_add(0x00000510), p.r[2]);
                p.pc = 0x800D1A44;
            }
            0x800D1A44 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D1A4C => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000510));
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x0000118C);
                p.r[2] = p.r[2] ^ p.r[3];
                let j_tgt = p.r[31];
                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.pc = j_tgt;
                return;
            }
            0x800D1A64 => {
                p.cycles += 4;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r[2].wrapping_add(0x0000600C);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D1A74 => {
                p.cycles += 4;
                p.r[2] = 0x801E0000;
                p.r[2] = p.r[2].wrapping_add(0x00005A8C);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D1A84 => {
                p.cycles += 48;
                p.r[4] = 0x00010000;
                p.r[4] = p.r[4] | 0x7CF0;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00001190);
                p.r[6] = 0x801B0000;
                p.r[6] = p.r[6].wrapping_add(0x0000600C);
                p.r[5] = 0x801D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFDD4C);
                p.r[2] = 0x801E0000;
                p.r[2] = p.r[2].wrapping_add(0x00005A8C);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[6]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00001210), p.r[5]);
                p.w32(p.r[3].wrapping_add(0xFFFFFFFC), p.r[2]);
                p.r[2] = 0x801F0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFF9A8C);
                p.r[7] = p.r[6].wrapping_add(p.r[4]);
                p.r[4] = p.r[5].wrapping_add(p.r[4]);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFC);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x0000120C), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x0000128C);
                p.r[8] = 0x801F0000;
                p.r[8] = p.r[8].wrapping_add(0xFFFFDA8C);
                p.w32(p.r[28].wrapping_add(0x00000510), p.r[3]);
                p.r[3] = 0x801F0000;
                p.r[3] = p.r[3].wrapping_add(0x00001A8C);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00001198), p.r[7]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00001218), p.r[4]);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[8]);
                p.w32(p.r[28].wrapping_add(0x00000514), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00001390);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x0000130C), p.r[3]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00001290), p.r[6]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00001310), p.r[5]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00001298), p.r[7]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00001318), p.r[4]);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[6]);
                p.r[1] = 0x80180000;
                p.pc = 0x800D1B44;
            }
            0x800D1B44 => {
                p.cycles += 12;
                p.w32(p.r[1].wrapping_add(0x00001410), p.r[5]);
                p.w32(p.r[2].wrapping_add(0xFFFFFFFC), p.r[8]);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFC);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x0000140C), p.r[3]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00001398), p.r[7]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00001418), p.r[4]);
                p.w32(p.r[28].wrapping_add(0x00000518), p.r[2]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D1B74 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x0000128C);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D1B84 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x0000138C);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D1B94 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[4] != p.r[2];
                p.pc = if b_taken { 0x800D1BAC } else { 0x800D1BA0 };
            }
            0x800D1BA0 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x0000000C), p.r[4]);
                p.pc = 0x800D1BB0;
            }
            0x800D1BAC => {
                p.cycles += 1;
                p.w32(p.r[28].wrapping_add(0x0000000C), 0u32);
                p.pc = 0x800D1BB0;
            }
            0x800D1BB0 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D1BB8 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000000C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D1BF8 } else { 0x800D1BC8 };
                if b_taken { return; }
            }
            0x800D1BC8 => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000510));
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0x0000138C);
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.w32(p.r[28].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x0000118C);
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x800D1BF4 } else { 0x800D1BF0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

