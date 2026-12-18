// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc >= 0x800CDC54 && v_pc <= 0x800CDE3C { f_800cdc54(p); return; }
    if v_pc >= 0x800CDE60 && v_pc <= 0x800CDFFC { f_800cde60(p); return; }
    p.on_uncompiled();
}

pub fn f_800cdc54(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800CDC54 => {
                cyc += 22;
                p.r[8] = 0x1F800000;
                p.w32(0x1F800000, p.r[16]);
                p.w32(0x1F800004, p.r[17]);
                p.w32(0x1F800008, p.r[18]);
                p.w32(0x1F80000C, p.r[19]);
                p.w32(0x1F800010, p.r[20]);
                p.w32(0x1F800014, p.r[21]);
                p.w32(0x1F800018, p.r[22]);
                p.w32(0x1F80001C, p.r[23]);
                p.w32(0x1F800020, p.r[24]);
                p.w32(0x1F800024, p.r[25]);
                p.w32(0x1F800028, p.r[31]);
                p.r[16] = 0xFFFFFFFF;
                p.w32(0x1F800030, p.r[16]);
                p.w32(0x1F800038, 0u32);
                p.w32(0x1F800034, p.r[16]);
                p.r[17] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.w32(0x1F80003C, p.r[17]);
                p.w32(0x1F800084, 0u32);
                p.r[18] = 0x1F8000A4;
                p.w32(0x1F8000A0, p.r[18]);
                cur_pc = 0x800CDCAC;
            }
            0x800CDCAC => {
                cyc += 2;
                let b_taken = (p.r[6] as i32) <= 0;
                p.r[6] = p.r[6].wrapping_add(0xFFFFFFFF);
                if b_taken { p.cycles = cyc; p.pc = 0x800CE8D4; return; }
                cur_pc = 0x800CDCB4;
            }
            0x800CDCB4 => {
                cyc += 5;
                p.r[16] = p.r32(p.r[8].wrapping_add(0x00000034));
                p.r[18] = p.r32(p.r[5].wrapping_add(0x00000018));
                p.r[14] = p.r32(p.r[5]);
                let b_taken = p.r[18] == p.r[16];
                p.r[19] = p.r[18] << 5;
                cur_pc = if b_taken { 0x800CDD28 } else { 0x800CDCC8 };
            }
            0x800CDCC8 => {
                cyc += 24;
                p.r[20] = p.r[19].wrapping_add(p.r[7]);
                p.r[21] = p.r32(p.r[20]);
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
                p.r[21] = p.r32(p.r[20]);
                p.r[22] = p.r32(p.r[20].wrapping_add(0x00000004));
                p.r[23] = p.r32(p.r[20].wrapping_add(0x00000008));
                p.r[24] = p.r32(p.r[20].wrapping_add(0x0000000C));
                p.r[25] = p.r32(p.r[20].wrapping_add(0x00000010));
                p.gte.write_ctrl(8, p.r[21]);
                p.gte.write_ctrl(9, p.r[22]);
                p.gte.write_ctrl(10, p.r[23]);
                p.gte.write_ctrl(11, p.r[24]);
                p.gte.write_ctrl(12, p.r[25]);
                cur_pc = 0x800CDD28;
            }
            0x800CDD28 => {
                cyc += 5;
                p.r[16] = p.r32(p.r[8].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[5].wrapping_add(0x0000001C));
                                let b_taken = p.r[19] == p.r[16];
                p.w32(p.r[8].wrapping_add(0x00000030), p.r[19]);
                if b_taken { p.cycles = cyc; p.pc = 0x800CDE60; return; }
                cur_pc = 0x800CDD3C;
            }
            0x800CDD3C => {
                cyc += 5;
                p.r[17] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[22] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[23] = p.r32(p.r[5].wrapping_add(0x0000000C));
                let b_taken = (p.r[17] as i32) >= 0;
                p.r[24] = ((p.r[17] as i32) >> 15) as u32;
                cur_pc = if b_taken { 0x800CDD68 } else { 0x800CDD50 };
            }
            0x800CDD50 => {
                cyc += 6;
                p.r[17] = 0u32.wrapping_sub(p.r[17]);
                p.r[24] = ((p.r[17] as i32) >> 15) as u32;
                p.r[17] = p.r[17] & 0x7FFF;
                p.r[24] = 0u32.wrapping_sub(p.r[24]);
                p.r[17] = 0u32.wrapping_sub(p.r[17]);
                cur_pc = 0x800CDD6C;
            }
            0x800CDD68 => {
                cyc += 1;
                p.r[17] = p.r[17] & 0x7FFF;
                cur_pc = 0x800CDD6C;
            }
            0x800CDD6C => {
                cyc += 2;
                let b_taken = (p.r[22] as i32) >= 0;
                p.r[2] = ((p.r[22] as i32) >> 15) as u32;
                cur_pc = if b_taken { 0x800CDD8C } else { 0x800CDD74 };
            }
            0x800CDD74 => {
                cyc += 6;
                p.r[22] = 0u32.wrapping_sub(p.r[22]);
                p.r[2] = ((p.r[22] as i32) >> 15) as u32;
                p.r[22] = p.r[22] & 0x7FFF;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[22] = 0u32.wrapping_sub(p.r[22]);
                cur_pc = 0x800CDD90;
            }
            0x800CDD8C => {
                cyc += 1;
                p.r[22] = p.r[22] & 0x7FFF;
                cur_pc = 0x800CDD90;
            }
            0x800CDD90 => {
                cyc += 2;
                let b_taken = (p.r[23] as i32) >= 0;
                p.r[3] = ((p.r[23] as i32) >> 15) as u32;
                cur_pc = if b_taken { 0x800CDDB0 } else { 0x800CDD98 };
            }
            0x800CDD98 => {
                cyc += 6;
                p.r[23] = 0u32.wrapping_sub(p.r[23]);
                p.r[3] = ((p.r[23] as i32) >> 15) as u32;
                p.r[23] = p.r[23] & 0x7FFF;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.r[23] = 0u32.wrapping_sub(p.r[23]);
                cur_pc = 0x800CDDB4;
            }
            0x800CDDB0 => {
                cyc += 1;
                p.r[23] = p.r[23] & 0x7FFF;
                cur_pc = 0x800CDDB4;
            }
            0x800CDDB4 => {
                cyc += 15;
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
                cur_pc = if b_taken { 0x800CDE00 } else { 0x800CDDF0 };
            }
            0x800CDDF0 => {
                cyc += 4;
                p.r[24] = 0u32.wrapping_sub(p.r[24]);
                p.r[24] = p.r[24] << 3;
                p.r[24] = 0u32.wrapping_sub(p.r[24]);
                cur_pc = 0x800CDE04;
            }
            0x800CDE00 => {
                cyc += 1;
                p.r[24] = p.r[24] << 3;
                cur_pc = 0x800CDE04;
            }
            0x800CDE04 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800CDE1C } else { 0x800CDE0C };
            }
            0x800CDE0C => {
                cyc += 4;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800CDE20;
            }
            0x800CDE1C => {
                cyc += 1;
                p.r[2] = p.r[2] << 3;
                cur_pc = 0x800CDE20;
            }
            0x800CDE20 => {
                cyc += 2;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800CDE38 } else { 0x800CDE28 };
            }
            0x800CDE28 => {
                cyc += 4;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800CDE3C;
            }
            0x800CDE38 => {
                cyc += 1;
                p.r[3] = p.r[3] << 3;
                cur_pc = 0x800CDE3C;
            }
            0x800CDE3C => {
                cyc += 9;
                p.r[17] = p.gte.read_data(25);
                p.r[22] = p.gte.read_data(26);
                p.r[23] = p.gte.read_data(27);
                p.r[17] = p.r[17].wrapping_add(p.r[24]);
                p.r[22] = p.r[22].wrapping_add(p.r[2]);
                p.r[23] = p.r[23].wrapping_add(p.r[3]);
                p.gte.write_ctrl(5, p.r[17]);
                p.gte.write_ctrl(6, p.r[22]);
                p.gte.write_ctrl(7, p.r[23]);
                p.cycles = cyc; p.pc = 0x800CDE60; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800cde60(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800CDE60 => {
                cyc += 6;
                p.r[17] = p.r32(p.r[5].wrapping_add(0x00000014));
                p.r[19] = p.r32(p.r[8].wrapping_add(0x00000084));
                p.r[18] = p.r32(p.r[17].wrapping_add(0x00000004));
                                let b_taken = p.r[18] == p.r[19];
                p.r[16] = p.r[18].wrapping_add(0x0000000C);
                cur_pc = if b_taken { 0x800CDECC } else { 0x800CDE78 };
            }
            0x800CDE78 => {
                cyc += 21;
                p.r[20] = p.r32(p.r[18]);
                p.r[21] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[22] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[20] = p.r[20] << 4;
                p.r[21] = p.r[21] << 4;
                p.r[22] = p.r[22] << 4;
                p.gte.write_ctrl(13, p.r[20]);
                p.gte.write_ctrl(14, p.r[21]);
                p.gte.write_ctrl(15, p.r[22]);
                                p.r[19] = p.r32(p.r[16]);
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
                cur_pc = 0x800CDECC;
            }
            0x800CDECC => {
                cyc += 15;
                p.r[16] = (p.r16(p.r[14].wrapping_add(0x0000001A)) as i16 as i32) as u32;
                p.r[17] = p.r32(p.r[5].wrapping_add(0x00000014));
                p.r[18] = p.r[16] & 0x2;
                p.r[19] = p.r32(p.r[17]);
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
                cur_pc = 0x800CDF08;
            }
            0x800CDF08 => {
                cyc += 4;
                p.r[16] = p.r32(p.r[8].wrapping_add(0x00000050));
                p.r[17] = p.r32(p.r[8].wrapping_add(0x0000003C));
                let b_taken = p.r[25] == p.r[16];
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                if b_taken { p.cycles = cyc; p.pc = 0x800CE8CC; return; }
                cur_pc = 0x800CDF18;
            }
            0x800CDF18 => {
                cyc += 4;
                p.w32(p.r[8].wrapping_add(0x00000050), p.r[16]);
                p.r[16] = if p.r[17] < p.r[10] { 1 } else { 0 };
                let b_taken = p.r[16] != 0u32;
                p.r[11] = p.r[10].wrapping_add(0x00000008);
                if b_taken { p.cycles = cyc; p.pc = 0x800CE8D4; return; }
                cur_pc = 0x800CDF28;
            }
            0x800CDF28 => {
                cyc += 8;
                p.r[16] = p.r32(p.r[9].wrapping_add(0x0000000C));
                p.r[17] = 0x00000003;
                p.r[18] = p.r[16] >> 22;
                p.r[19] = p.r[16] >> 16;
                p.r[19] = p.r[19] & 0x7;
                p.r[12] = p.r[18] & 0x3;
                let b_taken = p.r[17] != p.r[19];
                p.r[12] = p.r[12] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x800CE084; return; }
                cur_pc = 0x800CDF48;
            }
            0x800CDF48 => {
                cyc += 21;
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
                let v_c2 = p.r32(p.r[20]); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[20].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                let v_c2 = p.r32(p.r[17]); p.gte.write_data(2, v_c2);
                let v_c2 = p.r32(p.r[17].wrapping_add(0x00000004)); p.gte.write_data(3, v_c2);
                let v_c2 = p.r32(p.r[18]); p.gte.write_data(4, v_c2);
                let v_c2 = p.r32(p.r[18].wrapping_add(0x00000004)); p.gte.write_data(5, v_c2);
                p.gte.execute(0x4A280030);
                let b_taken = p.r[21] != 0u32;
                cur_pc = if b_taken { 0x800CDFC8 } else { 0x800CDF9C };
            }
            0x800CDF9C => {
                cyc += 5;
                p.gte.execute(0x4B400006);
                p.r[22] = p.gte.read_data(24);
                p.r[23] = p.r32(p.r[8].wrapping_add(0x00000088));
                let b_taken = (p.r[22] as i32) < 0;
                cur_pc = if b_taken { 0x800CDFC0 } else { 0x800CDFB0 };
            }
            0x800CDFB0 => {
                cyc += 2;
                let b_taken = p.r[23] == 0u32;
                cur_pc = if b_taken { 0x800CDFC8 } else { 0x800CDFB8 };
            }
            0x800CDFB8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800CE8B8; return;
            }
            0x800CDFC0 => {
                cyc += 2;
                let b_taken = p.r[23] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800CE8B8; return; }
                cur_pc = 0x800CDFC8;
            }
            0x800CDFC8 => {
                cyc += 12;
                let v_c2 = p.gte.read_data(12); p.w32(p.r[11], v_c2);
                p.r[22] = p.r[11].wrapping_add(p.r[12]);
                let v_c2 = p.gte.read_data(13); p.w32(p.r[22], v_c2);
                p.r[22] = p.r[22].wrapping_add(p.r[12]);
                let v_c2 = p.gte.read_data(14); p.w32(p.r[22], v_c2);
                p.r[20] = p.gte.read_data(17);
                p.r[21] = p.gte.read_data(18);
                p.r[22] = p.gte.read_data(19);
                p.r[18] = p.r32(p.r[5].wrapping_add(0x00000010));
                p.r[23] = if (p.r[20] as i32) < (p.r[21] as i32) { 1 } else { 0 };
                let b_taken = p.r[23] != 0u32;
                p.r[2] = p.r[21];
                cur_pc = if b_taken { 0x800CDFFC } else { 0x800CDFF8 };
            }
            0x800CDFF8 => {
                cyc += 1;
                p.r[2] = p.r[20];
                cur_pc = 0x800CDFFC;
            }
            0x800CDFFC => {
                cyc += 3;
                p.r[23] = if (p.r[2] as i32) < (p.r[22] as i32) { 1 } else { 0 };
                let b_taken = p.r[23] != 0u32;
                p.r[3] = p.r[22];
                p.cycles = cyc; p.pc = if b_taken { 0x800CE00C } else { 0x800CE008 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

