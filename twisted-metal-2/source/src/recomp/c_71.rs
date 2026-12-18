// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80140F84 {
        if v_pc >= 0x8013FEBC && v_pc <= 0x801400C4 { f_8013febc(p); return; }
        if v_pc >= 0x80140110 && v_pc <= 0x801402EC { f_80140110(p); return; }
        if v_pc >= 0x801403AC && v_pc <= 0x80140628 { f_801403ac(p); return; }
        if v_pc >= 0x80140670 && v_pc <= 0x801408B8 { f_80140670(p); return; }
        if v_pc >= 0x80140910 && v_pc <= 0x80140B08 { f_80140910(p); return; }
        if v_pc >= 0x80140B34 && v_pc <= 0x80140D88 { f_80140b34(p); return; }
        if v_pc >= 0x80140E04 && v_pc <= 0x80140EB0 { f_80140e04(p); return; }
        if v_pc >= 0x80140EB4 && v_pc <= 0x80140F7C { f_80140eb4(p); return; }
    } else {
        if v_pc >= 0x80140F84 && v_pc <= 0x80141120 { f_80140f84(p); return; }
        if v_pc >= 0x80141138 && v_pc <= 0x801412F4 { f_80141138(p); return; }
        if v_pc >= 0x80141308 && v_pc <= 0x801414B4 { f_80141308(p); return; }
        if v_pc >= 0x801414CC && v_pc <= 0x8014164C { f_801414cc(p); return; }
        if v_pc >= 0x80141660 && v_pc <= 0x801418DC { f_80141660(p); return; }
        if v_pc >= 0x80141904 && v_pc <= 0x80141B68 { f_80141904(p); return; }
        if v_pc >= 0x80141B88 && v_pc <= 0x80141D18 { f_80141b88(p); return; }
        if v_pc >= 0x80141D28 && v_pc <= 0x80141DE4 { f_80141d28(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_8013febc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013FEBC => {
                p.cycles += 3;
                p.r[11] = 0u32.wrapping_add(0x00000018);
                p.r[11] = p.r[11].wrapping_sub(p.r[3]);
                p.r[12] = ((p.r[2] as i32) >> (p.r[11] & 31)) as u32;
                p.pc = 0x8013FEC8;
            }
            0x8013FEC8 => {
                p.cycles += 21;
                p.r[12] = p.r[12].wrapping_add(0xFFFFFFC0);
                p.r[12] = p.r[12] << 1;
                p.r[13] = 0x80170000;
                p.r[13] = p.r[13].wrapping_add(p.r[12]);
                p.r[13] = (p.r16(p.r[13].wrapping_add(0x00007944)) as i16 as i32) as u32;
                                p.gte.write_data(8, p.r[13]);
                p.gte.write_data(9, p.r[8]);
                p.gte.write_data(10, p.r[9]);
                p.gte.write_data(11, p.r[10]);
                                                p.gte.execute(0x4B90003D);
                p.r[8] = p.gte.read_data(25);
                p.r[9] = p.gte.read_data(26);
                p.r[10] = p.gte.read_data(27);
                p.r[8] = ((p.r[8] as i32) >> (p.r[14] & 31)) as u32;
                p.r[9] = ((p.r[9] as i32) >> (p.r[14] & 31)) as u32;
                p.r[10] = ((p.r[10] as i32) >> (p.r[14] & 31)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013FF1C => {
                p.cycles += 37;
                p.r[8] = (p.r16(p.r[4].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[9] = (p.r16(p.r[4].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[10] = (p.r16(p.r[4].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[11] = (p.r16(p.r[4].wrapping_add(0x00000006)) as i16 as i32) as u32;
                p.r[12] = (p.r16(p.r[4].wrapping_add(0x00000008)) as i16 as i32) as u32;
                p.r[13] = (p.r16(p.r[4].wrapping_add(0x0000000A)) as i16 as i32) as u32;
                p.r[2] = p.gte.read_ctrl(0);
                p.r[3] = p.gte.read_ctrl(2);
                p.r[6] = p.gte.read_ctrl(4);
                p.gte.write_ctrl(0, p.r[8]);
                p.gte.write_ctrl(2, p.r[9]);
                p.gte.write_ctrl(4, p.r[10]);
                p.gte.write_data(11, p.r[13]);
                p.gte.write_data(9, p.r[11]);
                p.gte.write_data(10, p.r[12]);
                                p.gte.execute(0x4B78000C);
                p.r[15] = p.gte.read_data(25);
                p.r[24] = p.gte.read_data(26);
                p.r[25] = p.gte.read_data(27);
                p.gte.write_ctrl(0, p.r[11]);
                p.gte.write_ctrl(2, p.r[12]);
                p.gte.write_ctrl(4, p.r[13]);
                                p.gte.execute(0x4B78000C);
                p.gte.write_data(0, p.r[11]);
                p.gte.write_data(1, p.r[12]);
                p.gte.write_data(2, p.r[13]);
                p.r[8] = p.gte.read_data(25);
                p.r[9] = p.gte.read_data(26);
                p.r[10] = p.gte.read_data(27);
                p.gte.write_ctrl(0, p.r[2]);
                p.gte.write_ctrl(2, p.r[3]);
                p.gte.write_ctrl(4, p.r[6]);
                p.r[7] = p.r[31].wrapping_add(0u32);
                p.r[31] = 0x8013FFB0;
                p.pc = 0x8013FE60;
                return;
            }
            0x8013FFB0 => {
                p.cycles += 8;
                p.w16(p.r[5].wrapping_add(0x00000000), p.r[8] as u16);
                p.w16(p.r[5].wrapping_add(0x00000002), p.r[9] as u16);
                p.w16(p.r[5].wrapping_add(0x00000004), p.r[10] as u16);
                p.r[8] = p.gte.read_data(0);
                p.r[9] = p.gte.read_data(1);
                p.r[10] = p.gte.read_data(2);
                p.r[31] = 0x8013FFD0;
                p.pc = 0x8013FE60;
                return;
            }
            0x8013FFD0 => {
                p.cycles += 7;
                p.w16(p.r[5].wrapping_add(0x00000006), p.r[8] as u16);
                p.w16(p.r[5].wrapping_add(0x00000008), p.r[9] as u16);
                p.w16(p.r[5].wrapping_add(0x0000000A), p.r[10] as u16);
                p.r[8] = p.r[15].wrapping_add(0u32);
                p.r[9] = p.r[24].wrapping_add(0u32);
                p.r[31] = 0x8013FFEC;
                p.r[10] = p.r[25].wrapping_add(0u32);
                p.pc = 0x8013FE60;
                return;
            }
            0x8013FFEC => {
                p.cycles += 5;
                p.r[31] = p.r[7].wrapping_add(0u32);
                p.w16(p.r[5].wrapping_add(0x0000000C), p.r[8] as u16);
                p.w16(p.r[5].wrapping_add(0x0000000E), p.r[9] as u16);
                let j_tgt = p.r[31];
                p.w16(p.r[5].wrapping_add(0x00000010), p.r[10] as u16);
                p.pc = j_tgt;
                return;
            }
            0x80140004 => {
                p.cycles += 48;
                p.r[8] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[11] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[12] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.gte.write_ctrl(0, p.r[8]);
                p.gte.write_ctrl(1, p.r[9]);
                p.gte.write_ctrl(2, p.r[10]);
                p.gte.write_ctrl(3, p.r[11]);
                p.gte.write_ctrl(4, p.r[12]);
                p.r[8] = p.r16(p.r[5].wrapping_add(0x00000000)) as u32;
                p.r[9] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[5].wrapping_add(0x0000000C));
                p.r[1] = 0xFFFF0000;
                p.r[9] = p.r[9] & p.r[1];
                p.r[8] = p.r[8] | p.r[9];
                p.gte.write_data(0, p.r[8]);
                p.gte.write_data(1, p.r[10]);
                                p.gte.execute(0x4A486012);
                p.r[8] = p.r16(p.r[5].wrapping_add(0x00000002)) as u32;
                p.r[9] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[10] = (p.r16(p.r[5].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                p.r[9] = p.r[9] << 16;
                p.r[8] = p.r[8] | p.r[9];
                p.r[11] = p.gte.read_data(9);
                p.r[12] = p.gte.read_data(10);
                p.r[13] = p.gte.read_data(11);
                p.gte.write_data(0, p.r[8]);
                p.gte.write_data(1, p.r[10]);
                                p.gte.execute(0x4A486012);
                p.r[8] = p.r16(p.r[5].wrapping_add(0x00000004)) as u32;
                p.r[9] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[10] = p.r32(p.r[5].wrapping_add(0x00000010));
                p.r[1] = 0xFFFF0000;
                p.r[9] = p.r[9] & p.r[1];
                p.r[8] = p.r[8] | p.r[9];
                p.r[14] = p.gte.read_data(9);
                p.r[15] = p.gte.read_data(10);
                p.r[24] = p.gte.read_data(11);
                p.gte.write_data(0, p.r[8]);
                p.gte.write_data(1, p.r[10]);
                                p.gte.execute(0x4A486012);
                p.r[11] = p.r[11] & 0xFFFF;
                p.r[14] = p.r[14] << 16;
                p.r[14] = p.r[14] | p.r[11];
                p.pc = 0x801400C4;
            }
            0x801400C4 => {
                p.cycles += 19;
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[14]);
                p.r[13] = p.r[13] & 0xFFFF;
                p.r[24] = p.r[24] << 16;
                p.r[24] = p.r[24] | p.r[13];
                p.w32(p.r[4].wrapping_add(0x0000000C), p.r[24]);
                p.r[8] = p.gte.read_data(9);
                p.r[9] = p.gte.read_data(10);
                p.r[8] = p.r[8] & 0xFFFF;
                p.r[12] = p.r[12] << 16;
                p.r[8] = p.r[8] | p.r[12];
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[8]);
                p.r[15] = p.r[15] & 0xFFFF;
                p.r[9] = p.r[9] << 16;
                p.r[9] = p.r[9] | p.r[15];
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[9]);
                let v_c2 = p.gte.read_data(11); p.w32(p.r[4].wrapping_add(0x00000010), v_c2);
                p.r[2] = p.r[4].wrapping_add(0u32);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80140110(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80140110 => {
                p.cycles += 48;
                p.r[8] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[11] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[12] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.gte.write_ctrl(0, p.r[8]);
                p.gte.write_ctrl(1, p.r[9]);
                p.gte.write_ctrl(2, p.r[10]);
                p.gte.write_ctrl(3, p.r[11]);
                p.gte.write_ctrl(4, p.r[12]);
                p.r[8] = p.r16(p.r[5].wrapping_add(0x00000000)) as u32;
                p.r[9] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[5].wrapping_add(0x0000000C));
                p.r[1] = 0xFFFF0000;
                p.r[9] = p.r[9] & p.r[1];
                p.r[8] = p.r[8] | p.r[9];
                p.gte.write_data(0, p.r[8]);
                p.gte.write_data(1, p.r[10]);
                                p.gte.execute(0x4A486012);
                p.r[8] = p.r16(p.r[5].wrapping_add(0x00000002)) as u32;
                p.r[9] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[10] = (p.r16(p.r[5].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                p.r[9] = p.r[9] << 16;
                p.r[8] = p.r[8] | p.r[9];
                p.r[11] = p.gte.read_data(9);
                p.r[12] = p.gte.read_data(10);
                p.r[13] = p.gte.read_data(11);
                p.gte.write_data(0, p.r[8]);
                p.gte.write_data(1, p.r[10]);
                                p.gte.execute(0x4A486012);
                p.r[8] = p.r16(p.r[5].wrapping_add(0x00000004)) as u32;
                p.r[9] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[10] = p.r32(p.r[5].wrapping_add(0x00000010));
                p.r[1] = 0xFFFF0000;
                p.r[9] = p.r[9] & p.r[1];
                p.r[8] = p.r[8] | p.r[9];
                p.r[14] = p.gte.read_data(9);
                p.r[15] = p.gte.read_data(10);
                p.r[24] = p.gte.read_data(11);
                p.gte.write_data(0, p.r[8]);
                p.gte.write_data(1, p.r[10]);
                                p.gte.execute(0x4A486012);
                p.r[11] = p.r[11] & 0xFFFF;
                p.r[14] = p.r[14] << 16;
                p.r[14] = p.r[14] | p.r[11];
                p.pc = 0x801401D0;
            }
            0x801401D0 => {
                p.cycles += 19;
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[14]);
                p.r[13] = p.r[13] & 0xFFFF;
                p.r[24] = p.r[24] << 16;
                p.r[24] = p.r[24] | p.r[13];
                p.w32(p.r[5].wrapping_add(0x0000000C), p.r[24]);
                p.r[8] = p.gte.read_data(9);
                p.r[9] = p.gte.read_data(10);
                p.r[8] = p.r[8] & 0xFFFF;
                p.r[12] = p.r[12] << 16;
                p.r[8] = p.r[8] | p.r[12];
                p.w32(p.r[5].wrapping_add(0x00000004), p.r[8]);
                p.r[15] = p.r[15] & 0xFFFF;
                p.r[9] = p.r[9] << 16;
                p.r[9] = p.r[9] | p.r[15];
                p.w32(p.r[5].wrapping_add(0x00000008), p.r[9]);
                let v_c2 = p.gte.read_data(11); p.w32(p.r[5].wrapping_add(0x00000010), v_c2);
                p.r[2] = p.r[5].wrapping_add(0u32);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014021C => {
                p.cycles += 20;
                p.r[8] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[11] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[12] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.gte.write_ctrl(0, p.r[8]);
                p.gte.write_ctrl(1, p.r[9]);
                p.gte.write_ctrl(2, p.r[10]);
                p.gte.write_ctrl(3, p.r[11]);
                p.gte.write_ctrl(4, p.r[12]);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000000)); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                                p.gte.execute(0x4A486012);
                let v_c2 = p.gte.read_data(25); p.w32(p.r[6].wrapping_add(0x00000000), v_c2);
                let v_c2 = p.gte.read_data(26); p.w32(p.r[6].wrapping_add(0x00000004), v_c2);
                let v_c2 = p.gte.read_data(27); p.w32(p.r[6].wrapping_add(0x00000008), v_c2);
                p.r[2] = p.r[6].wrapping_add(0u32);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014026C => {
                p.cycles += 23;
                p.r[8] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[11] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[12] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.gte.write_ctrl(0, p.r[8]);
                p.gte.write_ctrl(1, p.r[9]);
                p.gte.write_ctrl(2, p.r[10]);
                p.gte.write_ctrl(3, p.r[11]);
                p.gte.write_ctrl(4, p.r[12]);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000000)); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                                p.gte.execute(0x4A486012);
                p.r[8] = p.gte.read_data(9);
                p.r[9] = p.gte.read_data(10);
                p.r[10] = p.gte.read_data(11);
                p.w16(p.r[6].wrapping_add(0x00000000), p.r[8] as u16);
                p.w16(p.r[6].wrapping_add(0x00000002), p.r[9] as u16);
                p.w16(p.r[6].wrapping_add(0x00000004), p.r[10] as u16);
                p.r[2] = p.r[6].wrapping_add(0u32);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801402C8 => {
                p.cycles += 9;
                p.r[8] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[9] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.w32(p.r[4].wrapping_add(0x00000014), p.r[8]);
                p.w32(p.r[4].wrapping_add(0x00000018), p.r[9]);
                p.w32(p.r[4].wrapping_add(0x0000001C), p.r[10]);
                p.r[2] = p.r[4].wrapping_add(0u32);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801402EC => {
                p.cycles += 48;
                p.r[8] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[11] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[9] = p.r[8] & 0xFFFF;
                p.r[9] = p.r[9] << 16;
                p.r[9] = ((p.r[9] as i32) >> 16) as u32;
                p.op_multu(p.r[9], p.r[11]);
                p.r[12] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[10] = ((p.r[8] as i32) >> 16) as u32;
                p.r[13] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[8] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.r[9] = p.lo;
                p.r[9] = ((p.r[9] as i32) >> 12) as u32;
                p.r[9] = p.r[9] & 0xFFFF;
                p.op_multu(p.r[10], p.r[12]);
                p.r[10] = p.lo;
                p.r[10] = ((p.r[10] as i32) >> 12) as u32;
                p.r[10] = p.r[10] << 16;
                p.r[9] = p.r[9] | p.r[10];
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[9]);
                p.r[9] = p.r[8] & 0xFFFF;
                p.r[9] = p.r[9] << 16;
                p.r[9] = ((p.r[9] as i32) >> 16) as u32;
                p.op_multu(p.r[9], p.r[13]);
                p.r[10] = ((p.r[8] as i32) >> 16) as u32;
                p.r[8] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[9] = p.lo;
                p.r[9] = ((p.r[9] as i32) >> 12) as u32;
                p.r[9] = p.r[9] & 0xFFFF;
                p.op_multu(p.r[10], p.r[11]);
                p.r[10] = p.lo;
                p.r[10] = ((p.r[10] as i32) >> 12) as u32;
                p.r[10] = p.r[10] << 16;
                p.r[9] = p.r[9] | p.r[10];
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[9]);
                p.r[9] = p.r[8] & 0xFFFF;
                p.r[9] = p.r[9] << 16;
                p.r[9] = ((p.r[9] as i32) >> 16) as u32;
                p.op_multu(p.r[9], p.r[12]);
                p.r[10] = ((p.r[8] as i32) >> 16) as u32;
                p.r[8] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[9] = p.lo;
                p.r[9] = ((p.r[9] as i32) >> 12) as u32;
                p.r[9] = p.r[9] & 0xFFFF;
                p.op_multu(p.r[10], p.r[13]);
                p.r[10] = p.lo;
                p.r[10] = ((p.r[10] as i32) >> 12) as u32;
                p.r[10] = p.r[10] << 16;
                p.pc = 0x801403AC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801403ac(p: &mut Psx) {
    match p.pc {
            0x801403AC => {
                p.cycles += 25;
                p.r[9] = p.r[9] | p.r[10];
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[9]);
                p.r[9] = p.r[8] & 0xFFFF;
                p.r[9] = p.r[9] << 16;
                p.r[9] = ((p.r[9] as i32) >> 16) as u32;
                p.op_multu(p.r[9], p.r[11]);
                p.r[10] = ((p.r[8] as i32) >> 16) as u32;
                p.r[8] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.r[9] = p.lo;
                p.r[9] = ((p.r[9] as i32) >> 12) as u32;
                p.r[9] = p.r[9] & 0xFFFF;
                p.op_multu(p.r[10], p.r[12]);
                p.r[10] = p.lo;
                p.r[10] = ((p.r[10] as i32) >> 12) as u32;
                p.r[10] = p.r[10] << 16;
                p.r[9] = p.r[9] | p.r[10];
                p.w32(p.r[4].wrapping_add(0x0000000C), p.r[9]);
                p.r[9] = p.r[8] & 0xFFFF;
                p.r[9] = p.r[9] << 16;
                p.r[9] = ((p.r[9] as i32) >> 16) as u32;
                p.op_multu(p.r[9], p.r[13]);
                p.r[9] = p.lo;
                p.r[9] = ((p.r[9] as i32) >> 12) as u32;
                let j_tgt = p.r[31];
                p.w32(p.r[4].wrapping_add(0x00000010), p.r[9]);
                p.pc = j_tgt;
                return;
            }
            0x80140410 => {
                p.cycles += 12;
                p.r[8] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[11] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[12] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.gte.write_ctrl(0, p.r[8]);
                p.gte.write_ctrl(1, p.r[9]);
                p.gte.write_ctrl(2, p.r[10]);
                p.gte.write_ctrl(3, p.r[11]);
                p.gte.write_ctrl(4, p.r[12]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80140440 => {
                p.cycles += 12;
                p.r[8] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[11] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[12] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.gte.write_ctrl(8, p.r[8]);
                p.gte.write_ctrl(9, p.r[9]);
                p.gte.write_ctrl(10, p.r[10]);
                p.gte.write_ctrl(11, p.r[11]);
                p.gte.write_ctrl(12, p.r[12]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80140470 => {
                p.cycles += 12;
                p.r[8] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[11] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[12] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.gte.write_ctrl(16, p.r[8]);
                p.gte.write_ctrl(17, p.r[9]);
                p.gte.write_ctrl(18, p.r[10]);
                p.gte.write_ctrl(19, p.r[11]);
                p.gte.write_ctrl(20, p.r[12]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801404A0 => {
                p.cycles += 8;
                p.r[8] = p.r32(p.r[4].wrapping_add(0x00000014));
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000018));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x0000001C));
                p.gte.write_ctrl(5, p.r[8]);
                p.gte.write_ctrl(6, p.r[9]);
                p.gte.write_ctrl(7, p.r[10]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801404C4 => {
                p.cycles += 11;
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000000)); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                                p.gte.execute(0x4A180001);
                let v_c2 = p.gte.read_data(14); p.w32(p.r[5].wrapping_add(0x00000000), v_c2);
                let v_c2 = p.gte.read_data(8); p.w32(p.r[6].wrapping_add(0x00000000), v_c2);
                p.r[3] = p.gte.read_ctrl(31);
                p.r[2] = p.gte.read_data(19);
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[3]);
                let j_tgt = p.r[31];
                p.r[2] = ((p.r[2] as i32) >> 2) as u32;
                p.pc = j_tgt;
                return;
            }
            0x801404F0 => {
                p.cycles += 21;
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000000)); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000000)); p.gte.write_data(2, v_c2);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000004)); p.gte.write_data(3, v_c2);
                let v_c2 = p.r32(p.r[6].wrapping_add(0x00000000)); p.gte.write_data(4, v_c2);
                let v_c2 = p.r32(p.r[6].wrapping_add(0x00000004)); p.gte.write_data(5, v_c2);
                                p.gte.execute(0x4A280030);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[11] = p.r32(p.r[29].wrapping_add(0x0000001C));
                let v_c2 = p.gte.read_data(12); p.w32(p.r[7].wrapping_add(0x00000000), v_c2);
                let v_c2 = p.gte.read_data(13); p.w32(p.r[8].wrapping_add(0x00000000), v_c2);
                let v_c2 = p.gte.read_data(14); p.w32(p.r[9].wrapping_add(0x00000000), v_c2);
                let v_c2 = p.gte.read_data(8); p.w32(p.r[10].wrapping_add(0x00000000), v_c2);
                p.r[3] = p.gte.read_ctrl(31);
                p.r[2] = p.gte.read_data(19);
                p.w32(p.r[11].wrapping_add(0x00000000), p.r[3]);
                let j_tgt = p.r[31];
                p.r[2] = ((p.r[2] as i32) >> 2) as u32;
                p.pc = j_tgt;
                return;
            }
            0x80140544 => {
                p.cycles += 10;
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000000)); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                                p.gte.execute(0x4A480012);
                let v_c2 = p.gte.read_data(25); p.w32(p.r[5].wrapping_add(0x00000000), v_c2);
                let v_c2 = p.gte.read_data(26); p.w32(p.r[5].wrapping_add(0x00000004), v_c2);
                let v_c2 = p.gte.read_data(27); p.w32(p.r[5].wrapping_add(0x00000008), v_c2);
                p.r[2] = p.gte.read_ctrl(31);
                let j_tgt = p.r[31];
                p.w32(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.pc = j_tgt;
                return;
            }
            0x8014056C => {
                p.cycles += 9;
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000000)); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                                p.gte.execute(0x4A4A6412);
                let v_c2 = p.gte.read_data(9); p.w32(p.r[5].wrapping_add(0x00000000), v_c2);
                let v_c2 = p.gte.read_data(10); p.w32(p.r[5].wrapping_add(0x00000004), v_c2);
                let v_c2 = p.gte.read_data(11); p.w32(p.r[5].wrapping_add(0x00000008), v_c2);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80140590 => {
                p.cycles += 7;
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000000)); p.gte.write_data(6, v_c2);
                p.gte.write_data(8, p.r[5]);
                                p.gte.execute(0x4A780010);
                let v_c2 = p.gte.read_data(22); p.w32(p.r[6].wrapping_add(0x00000000), v_c2);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801405AC => {
                p.cycles += 7;
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000000)); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                                p.gte.execute(0x4AC8041E);
                let v_c2 = p.gte.read_data(22); p.w32(p.r[5].wrapping_add(0x00000000), v_c2);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801405C8 => {
                p.cycles += 15;
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000000)); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000000)); p.gte.write_data(2, v_c2);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000004)); p.gte.write_data(3, v_c2);
                let v_c2 = p.r32(p.r[6].wrapping_add(0x00000000)); p.gte.write_data(4, v_c2);
                let v_c2 = p.r32(p.r[6].wrapping_add(0x00000004)); p.gte.write_data(5, v_c2);
                                p.gte.execute(0x4AD80420);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000014));
                let v_c2 = p.gte.read_data(20); p.w32(p.r[7].wrapping_add(0x00000000), v_c2);
                let v_c2 = p.gte.read_data(21); p.w32(p.r[8].wrapping_add(0x00000000), v_c2);
                let v_c2 = p.gte.read_data(22); p.w32(p.r[9].wrapping_add(0x00000000), v_c2);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80140604 => {
                p.cycles += 9;
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000000)); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000000)); p.gte.write_data(6, v_c2);
                p.gte.write_data(8, p.r[6]);
                                p.gte.execute(0x4AE80413);
                let v_c2 = p.gte.read_data(22); p.w32(p.r[7].wrapping_add(0x00000000), v_c2);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80140628 => {
                p.cycles += 18;
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000000)); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000000)); p.gte.write_data(2, v_c2);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000004)); p.gte.write_data(3, v_c2);
                let v_c2 = p.r32(p.r[6].wrapping_add(0x00000000)); p.gte.write_data(4, v_c2);
                let v_c2 = p.r32(p.r[6].wrapping_add(0x00000004)); p.gte.write_data(5, v_c2);
                let v_c2 = p.r32(p.r[7].wrapping_add(0x00000000)); p.gte.write_data(6, v_c2);
                let v_c2 = p.r32(p.r[29].wrapping_add(0x00000010)); p.gte.write_data(8, v_c2);
                                p.gte.execute(0x4AF80416);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[10] = p.r32(p.r[29].wrapping_add(0x0000001C));
                let v_c2 = p.gte.read_data(20); p.w32(p.r[8].wrapping_add(0x00000000), v_c2);
                let v_c2 = p.gte.read_data(21); p.w32(p.r[9].wrapping_add(0x00000000), v_c2);
                let v_c2 = p.gte.read_data(22); p.w32(p.r[10].wrapping_add(0x00000000), v_c2);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80140670(p: &mut Psx) {
    match p.pc {
            0x80140670 => {
                p.cycles += 8;
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000000)); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000000)); p.gte.write_data(6, v_c2);
                                p.gte.execute(0x4B08041B);
                let v_c2 = p.gte.read_data(22); p.w32(p.r[6].wrapping_add(0x00000000), v_c2);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80140690 => {
                p.cycles += 17;
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000000)); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000000)); p.gte.write_data(2, v_c2);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000004)); p.gte.write_data(3, v_c2);
                let v_c2 = p.r32(p.r[6].wrapping_add(0x00000000)); p.gte.write_data(4, v_c2);
                let v_c2 = p.r32(p.r[6].wrapping_add(0x00000004)); p.gte.write_data(5, v_c2);
                let v_c2 = p.r32(p.r[7].wrapping_add(0x00000000)); p.gte.write_data(6, v_c2);
                                p.gte.execute(0x4B18043F);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000018));
                let v_c2 = p.gte.read_data(20); p.w32(p.r[8].wrapping_add(0x00000000), v_c2);
                let v_c2 = p.gte.read_data(21); p.w32(p.r[9].wrapping_add(0x00000000), v_c2);
                let v_c2 = p.gte.read_data(22); p.w32(p.r[10].wrapping_add(0x00000000), v_c2);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801406D4 => {
                p.cycles += 10;
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000000)); p.gte.write_data(9, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(10, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000008)); p.gte.write_data(11, v_c2);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000000)); p.gte.write_data(6, v_c2);
                p.gte.write_data(8, p.r[6]);
                                p.gte.execute(0x4B280414);
                let v_c2 = p.gte.read_data(22); p.w32(p.r[7].wrapping_add(0x00000000), v_c2);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801406FC => {
                p.cycles += 9;
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000000)); p.gte.write_data(9, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(10, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000008)); p.gte.write_data(11, v_c2);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000000)); p.gte.write_data(6, v_c2);
                                p.gte.execute(0x4B38041C);
                let v_c2 = p.gte.read_data(22); p.w32(p.r[6].wrapping_add(0x00000000), v_c2);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80140720 => {
                p.cycles += 9;
                p.gte.write_data(12, p.r[4]);
                p.gte.write_data(14, p.r[6]);
                p.gte.write_data(13, p.r[5]);
                                                p.gte.execute(0x4B400006);
                p.r[2] = p.gte.read_data(24);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80140744 => {
                p.cycles += 4;
                p.gte.execute(0x4B400006);
                p.r[2] = p.gte.read_data(24);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80140754 => {
                p.cycles += 4;
                p.gte.execute(0x4B58002D);
                p.r[2] = p.gte.read_data(7);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80140764 => {
                p.cycles += 4;
                p.gte.execute(0x4B68002E);
                p.r[2] = p.gte.read_data(7);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80140774 => {
                p.cycles += 10;
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000000)); p.gte.write_data(9, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(10, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000008)); p.gte.write_data(11, v_c2);
                                p.gte.execute(0x4A4DA412);
                let v_c2 = p.gte.read_data(9); p.w32(p.r[5].wrapping_add(0x00000000), v_c2);
                let v_c2 = p.gte.read_data(10); p.w32(p.r[5].wrapping_add(0x00000004), v_c2);
                let v_c2 = p.gte.read_data(11); p.w32(p.r[5].wrapping_add(0x00000008), v_c2);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014079C => {
                p.cycles += 10;
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000000)); p.gte.write_data(9, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(10, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000008)); p.gte.write_data(11, v_c2);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000000)); p.gte.write_data(6, v_c2);
                p.gte.write_data(8, p.r[6]);
                                p.gte.execute(0x4A680029);
                let v_c2 = p.gte.read_data(22); p.w32(p.r[7].wrapping_add(0x00000000), v_c2);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801407C4 => {
                p.cycles += 15;
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000000)); p.gte.write_data(20, v_c2);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000000)); p.gte.write_data(21, v_c2);
                let v_c2 = p.r32(p.r[6].wrapping_add(0x00000000)); p.gte.write_data(22, v_c2);
                let v_c2 = p.r32(p.r[6].wrapping_add(0x00000000)); p.gte.write_data(6, v_c2);
                p.gte.write_data(8, p.r[7]);
                                p.gte.execute(0x4AF8002A);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000018));
                let v_c2 = p.gte.read_data(20); p.w32(p.r[8].wrapping_add(0x00000000), v_c2);
                let v_c2 = p.gte.read_data(21); p.w32(p.r[9].wrapping_add(0x00000000), v_c2);
                let v_c2 = p.gte.read_data(22); p.w32(p.r[10].wrapping_add(0x00000000), v_c2);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80140800 => {
                p.cycles += 9;
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000000)); p.gte.write_data(9, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(10, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000008)); p.gte.write_data(11, v_c2);
                p.gte.write_data(8, p.r[5]);
                                p.gte.execute(0x4A980011);
                let v_c2 = p.gte.read_data(22); p.w32(p.r[6].wrapping_add(0x00000000), v_c2);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80140824 => {
                p.cycles += 10;
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000000)); p.gte.write_data(9, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(10, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000008)); p.gte.write_data(11, v_c2);
                                p.gte.execute(0x4AA80428);
                let v_c2 = p.gte.read_data(25); p.w32(p.r[5].wrapping_add(0x00000000), v_c2);
                let v_c2 = p.gte.read_data(26); p.w32(p.r[5].wrapping_add(0x00000004), v_c2);
                let v_c2 = p.gte.read_data(27); p.w32(p.r[5].wrapping_add(0x00000008), v_c2);
                let j_tgt = p.r[31];
                p.r[2] = p.r[5].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x8014084C => {
                p.cycles += 10;
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000000)); p.gte.write_data(9, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(10, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000008)); p.gte.write_data(11, v_c2);
                                p.gte.execute(0x4AA00428);
                let v_c2 = p.gte.read_data(25); p.w32(p.r[5].wrapping_add(0x00000000), v_c2);
                let v_c2 = p.gte.read_data(26); p.w32(p.r[5].wrapping_add(0x00000004), v_c2);
                let v_c2 = p.gte.read_data(27); p.w32(p.r[5].wrapping_add(0x00000008), v_c2);
                let j_tgt = p.r[31];
                p.r[2] = p.r[5].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x80140874 => {
                p.cycles += 8;
                p.gte.write_data(17, p.r[4]);
                p.gte.write_data(18, p.r[5]);
                p.gte.write_data(19, p.r[6]);
                                p.gte.execute(0x4B58002D);
                p.r[2] = p.gte.read_data(7);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80140894 => {
                p.cycles += 9;
                p.gte.write_data(16, p.r[4]);
                p.gte.write_data(17, p.r[5]);
                p.gte.write_data(18, p.r[6]);
                p.gte.write_data(19, p.r[7]);
                                p.gte.execute(0x4B68002E);
                p.r[2] = p.gte.read_data(7);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801408B8 => {
                p.cycles += 22;
                p.r[13] = p.gte.read_ctrl(0);
                p.r[14] = p.gte.read_ctrl(2);
                p.r[15] = p.gte.read_ctrl(4);
                p.r[8] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.gte.write_ctrl(0, p.r[8]);
                p.gte.write_ctrl(2, p.r[9]);
                p.gte.write_ctrl(4, p.r[10]);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000008)); p.gte.write_data(11, v_c2);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000000)); p.gte.write_data(9, v_c2);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000004)); p.gte.write_data(10, v_c2);
                                p.gte.execute(0x4B78000C);
                let v_c2 = p.gte.read_data(25); p.w32(p.r[6].wrapping_add(0x00000000), v_c2);
                let v_c2 = p.gte.read_data(26); p.w32(p.r[6].wrapping_add(0x00000004), v_c2);
                let v_c2 = p.gte.read_data(27); p.w32(p.r[6].wrapping_add(0x00000008), v_c2);
                p.gte.write_ctrl(0, p.r[13]);
                p.gte.write_ctrl(2, p.r[14]);
                p.gte.write_ctrl(4, p.r[15]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80140910(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80140910 => {
                p.cycles += 22;
                p.r[13] = p.gte.read_ctrl(0);
                p.r[14] = p.gte.read_ctrl(2);
                p.r[15] = p.gte.read_ctrl(4);
                p.r[8] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.gte.write_ctrl(0, p.r[8]);
                p.gte.write_ctrl(2, p.r[9]);
                p.gte.write_ctrl(4, p.r[10]);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000008)); p.gte.write_data(11, v_c2);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000000)); p.gte.write_data(9, v_c2);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000004)); p.gte.write_data(10, v_c2);
                                p.gte.execute(0x4B70000C);
                let v_c2 = p.gte.read_data(25); p.w32(p.r[6].wrapping_add(0x00000000), v_c2);
                let v_c2 = p.gte.read_data(26); p.w32(p.r[6].wrapping_add(0x00000004), v_c2);
                let v_c2 = p.gte.read_data(27); p.w32(p.r[6].wrapping_add(0x00000008), v_c2);
                p.gte.write_ctrl(0, p.r[13]);
                p.gte.write_ctrl(2, p.r[14]);
                p.gte.write_ctrl(4, p.r[15]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80140968 => {
                p.cycles += 6;
                p.gte.write_data(30, p.r[4]);
                                                p.r[2] = p.gte.read_data(31);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80140984 => {
                p.cycles += 20;
                p.r[9] = (p.r16(p.r[4].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[2] = p.r[5].wrapping_add(0u32);
                p.w16(p.r[5].wrapping_add(0x00000000), p.r[9] as u16);
                p.r[10] = (p.r16(p.r[4].wrapping_add(0x00000006)) as i16 as i32) as u32;
                p.r[9] = (p.r16(p.r[4].wrapping_add(0x0000000C)) as i16 as i32) as u32;
                p.w16(p.r[5].wrapping_add(0x00000002), p.r[10] as u16);
                p.r[11] = (p.r16(p.r[4].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.w16(p.r[5].wrapping_add(0x00000004), p.r[9] as u16);
                p.r[10] = (p.r16(p.r[4].wrapping_add(0x00000008)) as i16 as i32) as u32;
                p.w16(p.r[5].wrapping_add(0x00000006), p.r[11] as u16);
                p.r[9] = (p.r16(p.r[4].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                p.w16(p.r[5].wrapping_add(0x00000008), p.r[10] as u16);
                p.r[11] = (p.r16(p.r[4].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.w16(p.r[5].wrapping_add(0x0000000A), p.r[9] as u16);
                p.r[10] = (p.r16(p.r[4].wrapping_add(0x0000000A)) as i16 as i32) as u32;
                p.w16(p.r[5].wrapping_add(0x0000000C), p.r[11] as u16);
                p.r[9] = (p.r16(p.r[4].wrapping_add(0x00000010)) as i16 as i32) as u32;
                p.w16(p.r[5].wrapping_add(0x0000000E), p.r[10] as u16);
                let j_tgt = p.r[31];
                p.w16(p.r[5].wrapping_add(0x00000010), p.r[9] as u16);
                p.pc = j_tgt;
                return;
            }
            0x801409D4 => {
                p.cycles += 4;
                p.r[15] = (p.r16(p.r[4].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[2] = p.r[5].wrapping_add(0u32);
                let b_taken = (p.r[15] as i32) >= 0;
                p.r[25] = p.r[15] & 0xFFF;
                p.pc = if b_taken { 0x80140A18 } else { 0x801409E4 };
            }
            0x801409E4 => {
                p.cycles += 3;
                p.r[15] = 0u32.wrapping_sub(p.r[15]);
                let b_taken = (p.r[15] as i32) >= 0;
                p.r[15] = p.r[15] & 0xFFF;
                p.pc = if b_taken { 0x801409F0 } else { 0x801409F0 };
            }
            0x801409F0 => {
                p.cycles += 10;
                p.r[24] = p.r[15] << 2;
                p.r[25] = 0x80170000;
                p.r[25] = p.r[25].wrapping_add(p.r[24]);
                p.r[25] = p.r32(p.r[25].wrapping_add(0x00007AD0));
                                p.r[14] = p.r[25] << 16;
                p.r[14] = ((p.r[14] as i32) >> 16) as u32;
                p.r[11] = 0u32.wrapping_sub(p.r[14]);
                p.r[8] = ((p.r[25] as i32) >> 16) as u32;
                p.pc = 0x80140A3C;
            }
            0x80140A18 => {
                p.cycles += 9;
                p.r[24] = p.r[25] << 2;
                p.r[25] = 0x80170000;
                p.r[25] = p.r[25].wrapping_add(p.r[24]);
                p.r[25] = p.r32(p.r[25].wrapping_add(0x00007AD0));
                                p.r[24] = p.r[25] << 16;
                p.r[11] = ((p.r[24] as i32) >> 16) as u32;
                p.r[14] = 0u32.wrapping_sub(p.r[11]);
                p.r[8] = ((p.r[25] as i32) >> 16) as u32;
                p.pc = 0x80140A3C;
            }
            0x80140A3C => {
                p.cycles += 4;
                p.r[15] = (p.r16(p.r[4].wrapping_add(0x00000002)) as i16 as i32) as u32;
                                let b_taken = (p.r[15] as i32) >= 0;
                p.r[25] = p.r[15] & 0xFFF;
                p.pc = if b_taken { 0x80140A80 } else { 0x80140A4C };
            }
            0x80140A4C => {
                p.cycles += 3;
                p.r[15] = 0u32.wrapping_sub(p.r[15]);
                let b_taken = (p.r[15] as i32) >= 0;
                p.r[15] = p.r[15] & 0xFFF;
                p.pc = if b_taken { 0x80140A58 } else { 0x80140A58 };
            }
            0x80140A58 => {
                p.cycles += 10;
                p.r[24] = p.r[15] << 2;
                p.r[25] = 0x80170000;
                p.r[25] = p.r[25].wrapping_add(p.r[24]);
                p.r[25] = p.r32(p.r[25].wrapping_add(0x00007AD0));
                                p.r[24] = p.r[25] << 16;
                p.r[24] = ((p.r[24] as i32) >> 16) as u32;
                p.r[12] = 0u32.wrapping_sub(p.r[24]);
                p.r[9] = ((p.r[25] as i32) >> 16) as u32;
                p.pc = 0x80140AA0;
            }
            0x80140A80 => {
                p.cycles += 8;
                p.r[24] = p.r[25] << 2;
                p.r[25] = 0x80170000;
                p.r[25] = p.r[25].wrapping_add(p.r[24]);
                p.r[25] = p.r32(p.r[25].wrapping_add(0x00007AD0));
                                p.r[24] = p.r[25] << 16;
                p.r[12] = ((p.r[24] as i32) >> 16) as u32;
                p.r[9] = ((p.r[25] as i32) >> 16) as u32;
                p.pc = 0x80140AA0;
            }
            0x80140AA0 => {
                p.cycles += 10;
                p.op_multu(p.r[12], p.r[8]);
                p.r[15] = (p.r16(p.r[4].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.w16(p.r[5].wrapping_add(0x0000000A), p.r[14] as u16);
                p.r[24] = p.lo;
                p.r[14] = ((p.r[24] as i32) >> 12) as u32;
                                p.op_multu(p.r[9], p.r[8]);
                p.w16(p.r[5].wrapping_add(0x00000004), p.r[14] as u16);
                let b_taken = (p.r[15] as i32) >= 0;
                p.r[25] = p.r[15] & 0xFFF;
                p.pc = if b_taken { 0x80140B08 } else { 0x80140AC8 };
            }
            0x80140AC8 => {
                p.cycles += 6;
                p.r[24] = p.lo;
                p.r[14] = ((p.r[24] as i32) >> 12) as u32;
                p.w16(p.r[5].wrapping_add(0x00000010), p.r[14] as u16);
                p.r[15] = 0u32.wrapping_sub(p.r[15]);
                let b_taken = (p.r[15] as i32) >= 0;
                p.r[15] = p.r[15] & 0xFFF;
                p.pc = if b_taken { 0x80140AE0 } else { 0x80140AE0 };
            }
            0x80140AE0 => {
                p.cycles += 10;
                p.r[24] = p.r[15] << 2;
                p.r[25] = 0x80170000;
                p.r[25] = p.r[25].wrapping_add(p.r[24]);
                p.r[25] = p.r32(p.r[25].wrapping_add(0x00007AD0));
                                p.r[24] = p.r[25] << 16;
                p.r[24] = ((p.r[24] as i32) >> 16) as u32;
                p.r[13] = 0u32.wrapping_sub(p.r[24]);
                p.r[10] = ((p.r[25] as i32) >> 16) as u32;
                p.pc = 0x80140B34;
                return;
            }
            0x80140B08 => {
                p.cycles += 11;
                p.r[15] = p.lo;
                p.r[14] = ((p.r[15] as i32) >> 12) as u32;
                p.w16(p.r[5].wrapping_add(0x00000010), p.r[14] as u16);
                p.r[24] = p.r[25] << 2;
                p.r[25] = 0x80170000;
                p.r[25] = p.r[25].wrapping_add(p.r[24]);
                p.r[25] = p.r32(p.r[25].wrapping_add(0x00007AD0));
                                p.r[24] = p.r[25] << 16;
                p.r[13] = ((p.r[24] as i32) >> 16) as u32;
                p.r[10] = ((p.r[25] as i32) >> 16) as u32;
                p.pc = 0x80140B34;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80140b34(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80140B34 => {
                p.cycles += 48;
                p.op_multu(p.r[13], p.r[8]);
                                                p.r[15] = p.lo;
                p.r[14] = ((p.r[15] as i32) >> 12) as u32;
                p.w16(p.r[5].wrapping_add(0x00000006), p.r[14] as u16);
                p.op_multu(p.r[10], p.r[8]);
                                                p.r[15] = p.lo;
                p.r[14] = ((p.r[15] as i32) >> 12) as u32;
                                p.op_multu(p.r[12], p.r[11]);
                p.w16(p.r[5].wrapping_add(0x00000008), p.r[14] as u16);
                                p.r[15] = p.lo;
                p.r[24] = ((p.r[15] as i32) >> 12) as u32;
                                p.op_multu(p.r[24], p.r[13]);
                                                p.r[15] = p.lo;
                p.r[14] = ((p.r[15] as i32) >> 12) as u32;
                                p.op_multu(p.r[9], p.r[10]);
                                                p.r[15] = p.lo;
                p.r[25] = ((p.r[15] as i32) >> 12) as u32;
                p.r[15] = p.r[25].wrapping_add(p.r[14]);
                p.op_multu(p.r[9], p.r[13]);
                p.w16(p.r[5].wrapping_add(0x00000000), p.r[15] as u16);
                                p.r[14] = p.lo;
                p.r[25] = ((p.r[14] as i32) >> 12) as u32;
                p.r[15] = 0u32.wrapping_sub(p.r[25]);
                p.op_multu(p.r[24], p.r[10]);
                                                p.r[14] = p.lo;
                p.r[25] = ((p.r[14] as i32) >> 12) as u32;
                p.r[14] = p.r[15].wrapping_add(p.r[25]);
                p.op_multu(p.r[9], p.r[11]);
                p.w16(p.r[5].wrapping_add(0x00000002), p.r[14] as u16);
                                p.r[15] = p.lo;
                p.r[24] = ((p.r[15] as i32) >> 12) as u32;
                                p.pc = 0x80140BF4;
            }
            0x80140BF4 => {
                p.cycles += 27;
                p.op_multu(p.r[24], p.r[10]);
                                                p.r[15] = p.lo;
                p.r[14] = ((p.r[15] as i32) >> 12) as u32;
                                p.op_multu(p.r[12], p.r[13]);
                                                p.r[15] = p.lo;
                p.r[25] = ((p.r[15] as i32) >> 12) as u32;
                p.r[15] = p.r[25].wrapping_add(p.r[14]);
                p.op_multu(p.r[12], p.r[10]);
                p.w16(p.r[5].wrapping_add(0x0000000E), p.r[15] as u16);
                                p.r[14] = p.lo;
                p.r[25] = ((p.r[14] as i32) >> 12) as u32;
                p.r[15] = 0u32.wrapping_sub(p.r[25]);
                p.op_multu(p.r[24], p.r[13]);
                                                p.r[14] = p.lo;
                p.r[25] = ((p.r[14] as i32) >> 12) as u32;
                p.r[14] = p.r[15].wrapping_add(p.r[25]);
                p.w16(p.r[5].wrapping_add(0x0000000C), p.r[14] as u16);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80140C64 => {
                p.cycles += 4;
                p.r[15] = p.r[4].wrapping_add(0u32);
                p.r[2] = p.r[5].wrapping_add(0u32);
                let b_taken = (p.r[15] as i32) >= 0;
                p.r[25] = p.r[15] & 0xFFF;
                p.pc = if b_taken { 0x80140CA8 } else { 0x80140C74 };
            }
            0x80140C74 => {
                p.cycles += 3;
                p.r[15] = 0u32.wrapping_sub(p.r[15]);
                let b_taken = (p.r[15] as i32) >= 0;
                p.r[15] = p.r[15] & 0xFFF;
                p.pc = if b_taken { 0x80140C80 } else { 0x80140C80 };
            }
            0x80140C80 => {
                p.cycles += 10;
                p.r[24] = p.r[15] << 2;
                p.r[25] = 0x80170000;
                p.r[25] = p.r[25].wrapping_add(p.r[24]);
                p.r[25] = p.r32(p.r[25].wrapping_add(0x00007AD0));
                                p.r[14] = p.r[25] << 16;
                p.r[14] = ((p.r[14] as i32) >> 16) as u32;
                p.r[9] = 0u32.wrapping_sub(p.r[14]);
                p.r[8] = ((p.r[25] as i32) >> 16) as u32;
                p.pc = 0x80140CC8;
            }
            0x80140CA8 => {
                p.cycles += 8;
                p.r[24] = p.r[25] << 2;
                p.r[25] = 0x80170000;
                p.r[25] = p.r[25].wrapping_add(p.r[24]);
                p.r[25] = p.r32(p.r[25].wrapping_add(0x00007AD0));
                                p.r[24] = p.r[25] << 16;
                p.r[9] = ((p.r[24] as i32) >> 16) as u32;
                p.r[8] = ((p.r[25] as i32) >> 16) as u32;
                p.pc = 0x80140CC8;
            }
            0x80140CC8 => {
                p.cycles += 48;
                p.r[10] = (p.r16(p.r[5].wrapping_add(0x00000006)) as i16 as i32) as u32;
                p.r[13] = (p.r16(p.r[5].wrapping_add(0x0000000C)) as i16 as i32) as u32;
                p.op_multu(p.r[8], p.r[10]);
                p.r[11] = (p.r16(p.r[5].wrapping_add(0x00000008)) as i16 as i32) as u32;
                p.r[14] = (p.r16(p.r[5].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                p.r[24] = p.lo;
                p.r[12] = (p.r16(p.r[5].wrapping_add(0x0000000A)) as i16 as i32) as u32;
                p.r[15] = (p.r16(p.r[5].wrapping_add(0x00000010)) as i16 as i32) as u32;
                p.op_multu(p.r[9], p.r[13]);
                                                p.r[25] = p.lo;
                p.r[25] = p.r[24].wrapping_sub(p.r[25]);
                p.r[24] = ((p.r[25] as i32) >> 12) as u32;
                p.op_multu(p.r[8], p.r[11]);
                p.w16(p.r[5].wrapping_add(0x00000006), p.r[24] as u16);
                                p.r[24] = p.lo;
                                                p.op_multu(p.r[9], p.r[14]);
                                                p.r[25] = p.lo;
                p.r[25] = p.r[24].wrapping_sub(p.r[25]);
                p.r[24] = ((p.r[25] as i32) >> 12) as u32;
                p.op_multu(p.r[8], p.r[12]);
                p.w16(p.r[5].wrapping_add(0x00000008), p.r[24] as u16);
                                p.r[24] = p.lo;
                                                p.op_multu(p.r[9], p.r[15]);
                                                p.r[25] = p.lo;
                p.r[25] = p.r[24].wrapping_sub(p.r[25]);
                p.r[24] = ((p.r[25] as i32) >> 12) as u32;
                p.op_multu(p.r[9], p.r[10]);
                p.w16(p.r[5].wrapping_add(0x0000000A), p.r[24] as u16);
                                p.r[24] = p.lo;
                                                p.op_multu(p.r[8], p.r[13]);
                                                p.r[25] = p.lo;
                p.pc = 0x80140D88;
            }
            0x80140D88 => {
                p.cycles += 29;
                p.r[25] = p.r[24].wrapping_add(p.r[25]);
                p.r[24] = ((p.r[25] as i32) >> 12) as u32;
                p.op_multu(p.r[9], p.r[11]);
                p.w16(p.r[5].wrapping_add(0x0000000C), p.r[24] as u16);
                                p.r[24] = p.lo;
                                                p.op_multu(p.r[8], p.r[14]);
                                                p.r[25] = p.lo;
                p.r[25] = p.r[24].wrapping_add(p.r[25]);
                p.r[24] = ((p.r[25] as i32) >> 12) as u32;
                p.op_multu(p.r[9], p.r[12]);
                p.w16(p.r[5].wrapping_add(0x0000000E), p.r[24] as u16);
                                p.r[24] = p.lo;
                                                p.op_multu(p.r[8], p.r[15]);
                                                p.r[25] = p.lo;
                p.r[25] = p.r[24].wrapping_add(p.r[25]);
                p.r[24] = ((p.r[25] as i32) >> 12) as u32;
                p.w16(p.r[5].wrapping_add(0x00000010), p.r[24] as u16);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80140e04(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80140E04 => {
                p.cycles += 3;
                p.r[6] = 0u32.wrapping_add(0u32);
                let b_taken = (p.r[5] as i32) >= 0;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80140E18 } else { 0x80140E10 };
            }
            0x80140E10 => {
                p.cycles += 2;
                p.r[6] = 0u32 | 0x1;
                p.r[5] = 0u32.wrapping_sub(p.r[5]);
                p.pc = 0x80140E18;
            }
            0x80140E18 => {
                p.cycles += 2;
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x80140E28 } else { 0x80140E20 };
            }
            0x80140E20 => {
                p.cycles += 2;
                p.r[7] = 0u32 | 0x1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x80140E28;
            }
            0x80140E28 => {
                p.cycles += 2;
                let b_taken = p.r[5] != 0u32;
                p.r[2] = if (p.r[4] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x80140E40 } else { 0x80140E30 };
            }
            0x80140E30 => {
                p.cycles += 2;
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x80140E40 } else { 0x80140E38 };
            }
            0x80140E38 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x80140F84;
                return;
            }
            0x80140E40 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x7FE00000;
                p.pc = if b_taken { 0x80140ED8 } else { 0x80140E48 };
                if b_taken { return; }
            }
            0x80140E48 => {
                p.cycles += 3;
                p.r[2] = p.r[4] & p.r[2];
                let b_taken = p.r[2] == 0u32;
                p.r[2] = ((p.r[5] as i32) >> 10) as u32;
                p.pc = if b_taken { 0x80140E88 } else { 0x80140E54 };
            }
            0x80140E54 => {
                p.cycles += 3;
                p.op_div(p.r[4], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80140E64 } else { 0x80140E60 };
            }
            0x80140E60 => {
                p.cycles += 1;
                p.on_break(0x80140E60);
                return;
            }
            0x80140E64 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80140E7C } else { 0x80140E70 };
            }
            0x80140E70 => {
                p.cycles += 2;
                let b_taken = p.r[4] != p.r[1];
                p.pc = if b_taken { 0x80140E7C } else { 0x80140E78 };
            }
            0x80140E78 => {
                p.cycles += 1;
                p.on_break(0x80140E78);
                return;
            }
            0x80140E7C => {
                p.cycles += 3;
                p.r[4] = p.lo;
                p.r[2] = p.r[4] << 1;
                p.pc = 0x80140EC0;
                return;
            }
            0x80140E88 => {
                p.cycles += 4;
                p.r[2] = p.r[4] << 10;
                p.op_div(p.r[2], p.r[5]);
                let b_taken = p.r[5] != 0u32;
                p.pc = if b_taken { 0x80140E9C } else { 0x80140E98 };
            }
            0x80140E98 => {
                p.cycles += 1;
                p.on_break(0x80140E98);
                return;
            }
            0x80140E9C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[5] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80140EB4 } else { 0x80140EA8 };
                if b_taken { return; }
            }
            0x80140EA8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x80140EB4 } else { 0x80140EB0 };
                if b_taken { return; }
            }
            0x80140EB0 => {
                p.cycles += 1;
                p.on_break(0x80140EB0);
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80140eb4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80140EB4 => {
                p.cycles += 3;
                p.r[4] = p.lo;
                                p.r[2] = p.r[4] << 1;
                p.pc = 0x80140EC0;
            }
            0x80140EC0 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFBAD0);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.pc = 0x80140F68;
            }
            0x80140ED8 => {
                p.cycles += 3;
                p.r[2] = p.r[5] & p.r[2];
                let b_taken = p.r[2] == 0u32;
                p.r[2] = ((p.r[4] as i32) >> 10) as u32;
                p.pc = if b_taken { 0x80140F18 } else { 0x80140EE4 };
            }
            0x80140EE4 => {
                p.cycles += 3;
                p.op_div(p.r[5], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80140EF4 } else { 0x80140EF0 };
            }
            0x80140EF0 => {
                p.cycles += 1;
                p.on_break(0x80140EF0);
                return;
            }
            0x80140EF4 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80140F0C } else { 0x80140F00 };
            }
            0x80140F00 => {
                p.cycles += 2;
                let b_taken = p.r[5] != p.r[1];
                p.pc = if b_taken { 0x80140F0C } else { 0x80140F08 };
            }
            0x80140F08 => {
                p.cycles += 1;
                p.on_break(0x80140F08);
                return;
            }
            0x80140F0C => {
                p.cycles += 3;
                p.r[4] = p.lo;
                p.r[2] = p.r[4] << 1;
                p.pc = 0x80140F50;
            }
            0x80140F18 => {
                p.cycles += 4;
                p.r[2] = p.r[5] << 10;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x80140F2C } else { 0x80140F28 };
            }
            0x80140F28 => {
                p.cycles += 1;
                p.on_break(0x80140F28);
                return;
            }
            0x80140F2C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80140F44 } else { 0x80140F38 };
            }
            0x80140F38 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x80140F44 } else { 0x80140F40 };
            }
            0x80140F40 => {
                p.cycles += 1;
                p.on_break(0x80140F40);
                return;
            }
            0x80140F44 => {
                p.cycles += 3;
                p.r[4] = p.lo;
                                p.r[2] = p.r[4] << 1;
                p.pc = 0x80140F50;
            }
            0x80140F50 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFBAD0);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[2] = 0u32 | 0x400;
                p.r[3] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x80140F68;
            }
            0x80140F68 => {
                p.cycles += 2;
                let b_taken = p.r[6] == 0u32;
                p.r[2] = 0u32 | 0x800;
                p.pc = if b_taken { 0x80140F74 } else { 0x80140F70 };
            }
            0x80140F70 => {
                p.cycles += 1;
                p.r[3] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x80140F74;
            }
            0x80140F74 => {
                p.cycles += 2;
                let b_taken = p.r[7] == 0u32;
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x80140F84 } else { 0x80140F7C };
                if b_taken { return; }
            }
            0x80140F7C => {
                p.cycles += 2;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = 0x80140F84;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80140f84(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80140F84 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80140F8C => {
                p.cycles += 4;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x000010C0), p.r[31]);
                p.r[31] = 0x80140F9C;
                p.pc = 0x80145E80;
                return;
            }
            0x80140F9C => {
                p.cycles += 3;
                p.r[10] = 0u32.wrapping_add(0x000000B0);
                let j_tgt = p.r[10];
                p.r[31] = 0x80140FA8;
                p.r[9] = 0u32.wrapping_add(0x00000056);
                p.pc = j_tgt;
                return;
            }
            0x80140FA8 => {
                p.cycles += 5;
                p.r[10] = 0x80140000;
                p.r[9] = 0x80140000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000018));
                p.r[10] = p.r[10].wrapping_add(0x00000FF4);
                p.r[9] = p.r[9].wrapping_add(0x0000102C);
                p.pc = 0x80140FBC;
            }
            0x80140FBC => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[10].wrapping_add(0x00000000));
                p.r[10] = p.r[10].wrapping_add(0x00000004);
                p.r[2] = p.r[2].wrapping_add(0x00000004);
                let b_taken = p.r[10] != p.r[9];
                p.w32(p.r[2].wrapping_add(0xFFFFFFFC), p.r[3]);
                p.pc = if b_taken { 0x80140FBC } else { 0x80140FD0 };
                if p.cycles >= p.next_event { return; }
            }
            0x80140FD0 => {
                p.cycles += 2;
                p.r[31] = 0x80140FD8;
                p.pc = 0x80145E20;
                return;
            }
            0x80140FD8 => {
                p.cycles += 2;
                p.r[31] = 0x80140FE0;
                p.pc = 0x80145E90;
                return;
            }
            0x80140FE0 => {
                p.cycles += 5;
                p.r[31] = 0x80180000;
                p.r[31] = p.r32(p.r[31].wrapping_add(0x000010C0));
                                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80140FF4 => {
                p.cycles += 2;
                                                p.pc = 0x80140FFC;
            }
            0x80140FFC => {
                p.cycles += 12;
                p.r[26] = 0u32.wrapping_add(0x00000100);
                p.r[26] = p.r32(p.r[26].wrapping_add(0x00000008));
                                p.r[26] = p.r32(p.r[26].wrapping_add(0x00000000));
                                p.r[26] = p.r[26].wrapping_add(0x00000008);
                p.w32(p.r[26].wrapping_add(0x00000004), p.r[1]);
                p.w32(p.r[26].wrapping_add(0x00000008), p.r[2]);
                p.w32(p.r[26].wrapping_add(0x0000000C), p.r[3]);
                p.w32(p.r[26].wrapping_add(0x0000007C), p.r[31]);
                p.r[2] = p.cop0_read(13);
                                p.pc = 0x8014102C;
            }
            0x8014102C => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.r[2] = p.r[17] & 0x7;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = if b_taken { 0x80141120 } else { 0x80141048 };
            }
            0x80141048 => {
                p.cycles += 8;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x000009A0);
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFC2D4);
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0xFFFFC31C);
                p.r[31] = 0x80141068;
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801388A8;
                return;
            }
            0x80141068 => {
                p.cycles += 4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80141078;
                p.r[6] = 0u32 | 0x80;
                p.pc = 0x80143C24;
                return;
            }
            0x80141078 => {
                p.cycles += 2;
                p.r[31] = 0x80141080;
                p.pc = 0x801452F0;
                return;
            }
            0x80141080 => {
                p.cycles += 6;
                p.r[2] = 0x00FF0000;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFC314));
                p.r[2] = p.r[2] | 0xFFFF;
                p.r[31] = 0x80141098;
                p.r[4] = p.r[4] & p.r[2];
                p.pc = 0x80145E30;
                return;
            }
            0x80141098 => {
                p.cycles += 2;
                p.r[31] = 0x801410A0;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80143720;
                return;
            }
            0x801410A0 => {
                p.cycles += 25;
                p.r[4] = p.r[16].wrapping_add(0x00000010);
                p.w8(p.r[16].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x1;
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0xFFFFC31D), p.r[3] as u8);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFC39C);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0xFFFFC320), p.r[3] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFC3B0);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00000000)) as u32;
                                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0xFFFFC322), p.r[2] as u16);
                p.r[31] = 0x80141104;
                p.r[6] = 0u32 | 0x5C;
                p.pc = 0x80143C24;
                return;
            }
            0x80141104 => {
                p.cycles += 4;
                p.r[4] = p.r[16].wrapping_add(0x0000006C);
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x80141114;
                p.r[6] = 0u32 | 0x14;
                p.pc = 0x80143C24;
                return;
            }
            0x80141114 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                p.pc = 0x80141170;
                return;
            }
            0x80141120 => {
                p.cycles += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0xFFFFC31E)) as u32;
                                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80141154 } else { 0x80141138 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80141138(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80141138 => {
                p.cycles += 7;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x000009C0);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC318));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141154;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x80141154 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC314));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000034));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141170;
                p.r[4] = 0u32 | 0x1;
                p.pc = j_tgt;
                return;
            }
            0x80141170 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80141188 => {
                p.cycles += 13;
                p.r[2] = 0x80180000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0xFFFFC31E)) as u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0xFFFFC31F);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x801411D8 } else { 0x801411BC };
            }
            0x801411BC => {
                p.cycles += 7;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x000009D4);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC318));
                                let j_tgt = p.r[2];
                p.r[31] = 0x801411D8;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x801411D8 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC314));
                p.w8(p.r[16].wrapping_add(0x00000000), p.r[17] as u8);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000028));
                                let j_tgt = p.r[2];
                p.r[31] = 0x801411F4;
                p.r[4] = 0u32 | 0x8;
                p.pc = j_tgt;
                return;
            }
            0x801411F4 => {
                p.cycles += 4;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[3] == 0u32;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x80141210 } else { 0x80141204 };
            }
            0x80141204 => {
                p.cycles += 3;
                p.r[2] = 0x08000000;
                p.r[2] = p.r[2] | 0x80;
                p.pc = 0x80141214;
            }
            0x80141210 => {
                p.cycles += 1;
                p.r[2] = 0x08000000;
                p.pc = 0x80141214;
            }
            0x80141214 => {
                p.cycles += 8;
                p.r[4] = p.r[4] | p.r[2];
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC314));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000010));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141234;
                p.pc = j_tgt;
                return;
            }
            0x80141234 => {
                p.cycles += 5;
                p.r[3] = 0x80180000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0xFFFFC31C)) as u32;
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x80141280 } else { 0x80141248 };
            }
            0x80141248 => {
                p.cycles += 7;
                p.r[4] = 0x20000000;
                p.r[2] = 0x80180000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0xFFFFC31F)) as u32;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC314));
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[4] | 0x504;
                p.pc = if b_taken { 0x8014126C } else { 0x80141264 };
            }
            0x80141264 => {
                p.cycles += 2;
                p.r[4] = 0x20000000;
                p.r[4] = p.r[4] | 0x501;
                p.pc = 0x8014126C;
            }
            0x8014126C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000010));
                                let j_tgt = p.r[2];
                p.r[31] = 0x8014127C;
                p.pc = j_tgt;
                return;
            }
            0x8014127C => {
                p.cycles += 1;
                p.r[2] = p.r[18].wrapping_add(0u32);
                p.pc = 0x80141280;
            }
            0x80141280 => {
                p.cycles += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014129C => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFC31E);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r8(p.r[3].wrapping_add(0x00000000)) as u32;
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[4] as u8);
                p.r[4] = p.r[4] & 0xFF;
                let b_taken = p.r[4] == 0u32;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x801412F4 } else { 0x801412C4 };
            }
            0x801412C4 => {
                p.cycles += 11;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC318));
                p.r[5] = p.r8(p.r[3].wrapping_add(0x00000000)) as u32;
                p.r[6] = 0x80180000;
                p.r[6] = p.r8(p.r[6].wrapping_add(0xFFFFC31C)) as u32;
                p.r[7] = 0x80180000;
                p.r[7] = p.r8(p.r[7].wrapping_add(0xFFFFC31F)) as u32;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x000009EC);
                let j_tgt = p.r[2];
                p.r[31] = 0x801412F0;
                p.pc = j_tgt;
                return;
            }
            0x801412F0 => {
                p.cycles += 1;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801412F4;
            }
            0x801412F4 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80141308(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80141308 => {
                p.cycles += 13;
                p.r[2] = 0x80180000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0xFFFFC31E)) as u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x80180000;
                p.r[17] = p.r[17].wrapping_add(0xFFFFC31D);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r8(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x80141358 } else { 0x8014133C };
            }
            0x8014133C => {
                p.cycles += 7;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000A18);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC318));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141358;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x80141358 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[16] == p.r[2];
                p.r[2] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x80141398 } else { 0x80141368 };
            }
            0x80141368 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC314));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000034));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141384;
                p.r[4] = 0u32 | 0x1;
                p.pc = j_tgt;
                return;
            }
            0x80141384 => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0x2;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80141394;
                p.w8(p.r[17].wrapping_add(0x00000000), p.r[16] as u8);
                p.pc = 0x80145350;
                return;
            }
            0x80141394 => {
                p.cycles += 1;
                p.r[2] = p.r[18].wrapping_add(0u32);
                p.pc = 0x80141398;
            }
            0x80141398 => {
                p.cycles += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801413B4 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0xFFFFC31C)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801413C4 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0xFFFFC31E)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801413D4 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0xFFFFC31E)) as u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.pc = if b_taken { 0x8014140C } else { 0x801413F4 };
            }
            0x801413F4 => {
                p.cycles += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC318));
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000A2C);
                let j_tgt = p.r[2];
                p.r[31] = 0x8014140C;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x8014140C => {
                p.cycles += 9;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC328));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFC328), p.r[16]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80141430 => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x80180000;
                p.r[17] = p.r[17].wrapping_add(0xFFFFC31E);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000000)) as u32;
                                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x80141478 } else { 0x8014145C };
            }
            0x8014145C => {
                p.cycles += 7;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000A48);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC318));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141478;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x80141478 => {
                p.cycles += 2;
                let b_taken = p.r[16] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0x0000006A);
                p.pc = if b_taken { 0x8014148C } else { 0x80141480 };
            }
            0x80141480 => {
                p.cycles += 3;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x8014148C;
                p.r[6] = 0u32 | 0x14;
                p.pc = 0x80143C24;
                return;
            }
            0x8014148C => {
                p.cycles += 5;
                p.r[4] = 0x03000000;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC314));
                let b_taken = p.r[16] == 0u32;
                p.r[4] = p.r[4] | 0x1;
                p.pc = if b_taken { 0x801414A4 } else { 0x801414A0 };
            }
            0x801414A0 => {
                p.cycles += 1;
                p.r[4] = 0x03000000;
                p.pc = 0x801414A4;
            }
            0x801414A4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000010));
                                let j_tgt = p.r[2];
                p.r[31] = 0x801414B4;
                p.pc = j_tgt;
                return;
            }
            0x801414B4 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801414cc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801414CC => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0xFFFFC31E)) as u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.pc = if b_taken { 0x80141508 } else { 0x801414EC };
            }
            0x801414EC => {
                p.cycles += 7;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000A5C);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC318));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141508;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x80141508 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC314));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000003C));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141524;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x80141524 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80141538 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[8] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.r[3] = 0x80180000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0xFFFFC31E)) as u32;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] == p.r[2];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.pc = if b_taken { 0x80141570 } else { 0x8014155C };
            }
            0x8014155C => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x80141608 } else { 0x80141568 };
            }
            0x80141568 => {
                p.cycles += 2;
                p.pc = 0x8014164C;
            }
            0x80141570 => {
                p.cycles += 7;
                p.r[5] = (p.r16(p.r[16].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[3] = 0x80180000;
                p.r[3] = (p.r16(p.r[3].wrapping_add(0xFFFFC320)) as i16 as i32) as u32;
                                p.r[2] = if (p.r[3] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801415F8 } else { 0x8014158C };
            }
            0x8014158C => {
                p.cycles += 6;
                p.r[7] = (p.r16(p.r[16].wrapping_add(0x00000000)) as i16 as i32) as u32;
                                p.r[2] = p.r[5].wrapping_add(p.r[7]);
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801415F8 } else { 0x801415A4 };
            }
            0x801415A4 => {
                p.cycles += 7;
                p.r[3] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[4] = 0x80180000;
                p.r[4] = (p.r16(p.r[4].wrapping_add(0xFFFFC322)) as i16 as i32) as u32;
                                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801415F8 } else { 0x801415C0 };
            }
            0x801415C0 => {
                p.cycles += 6;
                p.r[6] = (p.r16(p.r[16].wrapping_add(0x00000006)) as i16 as i32) as u32;
                                p.r[2] = p.r[3].wrapping_add(p.r[6]);
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801415F8 } else { 0x801415D8 };
            }
            0x801415D8 => {
                p.cycles += 2;
                let b_taken = (p.r[5] as i32) <= 0;
                p.pc = if b_taken { 0x801415F8 } else { 0x801415E0 };
            }
            0x801415E0 => {
                p.cycles += 2;
                let b_taken = (p.r[7] as i32) < 0;
                p.pc = if b_taken { 0x801415F8 } else { 0x801415E8 };
            }
            0x801415E8 => {
                p.cycles += 2;
                let b_taken = (p.r[3] as i32) < 0;
                p.pc = if b_taken { 0x801415F8 } else { 0x801415F0 };
            }
            0x801415F0 => {
                p.cycles += 2;
                let b_taken = (p.r[6] as i32) > 0;
                p.pc = if b_taken { 0x8014164C } else { 0x801415F8 };
            }
            0x801415F8 => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000A70);
                p.pc = 0x80141610;
            }
            0x80141608 => {
                p.cycles += 2;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000A90);
                p.pc = 0x80141610;
            }
            0x80141610 => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC318));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141624;
                p.r[5] = p.r[8].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x80141624 => {
                p.cycles += 10;
                p.r[5] = (p.r16(p.r[16].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[6] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[7] = (p.r16(p.r[16].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[2] = (p.r16(p.r[16].wrapping_add(0x00000006)) as i16 as i32) as u32;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC318));
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000A7C);
                let j_tgt = p.r[3];
                p.r[31] = 0x8014164C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = j_tgt;
                return;
            }
            0x8014164C => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80141660(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80141660 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[4].wrapping_add(0u32);
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000A94);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80141698;
                p.r[16] = p.r[7].wrapping_add(0u32);
                p.pc = 0x80141538;
                return;
            }
            0x80141698 => {
                p.cycles += 15;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[16] = p.r[16] & 0xFF;
                p.r[16] = p.r[16] << 16;
                p.r[17] = p.r[17] & 0xFF;
                p.r[17] = p.r[17] << 8;
                p.r[16] = p.r[16] | p.r[17];
                p.r[18] = p.r[18] & 0xFF;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC314));
                p.r[6] = 0u32 | 0x8;
                p.r[4] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                let j_tgt = p.r[2];
                p.r[31] = 0x801416D4;
                p.r[7] = p.r[16] | p.r[18];
                p.pc = j_tgt;
                return;
            }
            0x801416D4 => {
                p.cycles += 8;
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
            0x801416F4 => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000AA0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x8014171C;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80141538;
                return;
            }
            0x8014171C => {
                p.cycles += 9;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC314));
                p.r[6] = 0u32 | 0x8;
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141740;
                p.r[7] = p.r[17].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x80141740 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80141758 => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000AAC);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x80141780;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80141538;
                return;
            }
            0x80141780 => {
                p.cycles += 9;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC314));
                p.r[6] = 0u32 | 0x8;
                p.r[4] = p.r32(p.r[2].wrapping_add(0x0000001C));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                let j_tgt = p.r[2];
                p.r[31] = 0x801417A4;
                p.r[7] = p.r[17].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x801417A4 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801417BC => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[6].wrapping_add(0u32);
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000AB8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[31] = 0x801417EC;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80141538;
                return;
            }
            0x801417EC => {
                p.cycles += 4;
                p.r[2] = (p.r16(p.r[16].wrapping_add(0x00000004)) as i16 as i32) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x80141864 } else { 0x801417FC };
            }
            0x801417FC => {
                p.cycles += 4;
                p.r[2] = (p.r16(p.r[16].wrapping_add(0x00000006)) as i16 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[17] << 16;
                p.pc = if b_taken { 0x80141814 } else { 0x8014180C };
            }
            0x8014180C => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80141864;
            }
            0x80141814 => {
                p.cycles += 20;
                p.r[3] = p.r[18] & 0xFFFF;
                p.r[2] = p.r[2] | p.r[3];
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFC3CC);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC314));
                p.r[6] = 0u32 | 0x14;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFC3D0), p.r[2]);
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[4]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFC3D4), p.r[2]);
                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000018));
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141864;
                p.r[5] = p.r[5].wrapping_add(0xFFFFFFF8);
                p.pc = j_tgt;
                return;
            }
            0x80141864 => {
                p.cycles += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80141880 => {
                p.cycles += 10;
                p.r[2] = 0x80180000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0xFFFFC31E)) as u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.pc = if b_taken { 0x801418C4 } else { 0x801418A8 };
            }
            0x801418A8 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC318));
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000AC4);
                p.r[5] = p.r[16].wrapping_add(0u32);
                let j_tgt = p.r[2];
                p.r[31] = 0x801418C4;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x801418C4 => {
                p.cycles += 3;
                p.r[17] = p.r[17].wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[17] == 0u32;
                p.r[3] = 0x00FF0000;
                p.pc = if b_taken { 0x80141908 } else { 0x801418D0 };
                if b_taken { return; }
            }
            0x801418D0 => {
                p.cycles += 3;
                p.r[5] = 0x00FF0000;
                p.r[5] = p.r[5] | 0xFFFF;
                p.r[6] = 0xFF000000;
                p.pc = 0x801418DC;
            }
            0x801418DC => {
                p.cycles += 10;
                p.r[17] = p.r[17].wrapping_add(0xFFFFFFFF);
                p.r[4] = p.r[16].wrapping_add(0x00000004);
                p.w8(p.r[16].wrapping_add(0x00000003), 0u32 as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[3] = p.r[4] & p.r[5];
                p.r[2] = p.r[2] & p.r[6];
                p.r[2] = p.r[2] | p.r[3];
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
                let b_taken = p.r[17] != 0u32;
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x801418DC } else { 0x80141904 };
                if !b_taken { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80141904(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80141904 => {
                p.cycles += 1;
                p.r[3] = 0x00FF0000;
                p.pc = 0x80141908;
            }
            0x80141908 => {
                p.cycles += 12;
                p.r[3] = p.r[3] | 0xFFFF;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFC3D8);
                p.r[2] = p.r[2] & p.r[3];
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80141938 => {
                p.cycles += 10;
                p.r[2] = 0x80180000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0xFFFFC31E)) as u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.pc = if b_taken { 0x80141980 } else { 0x80141960 };
            }
            0x80141960 => {
                p.cycles += 8;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000ADC);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC318));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141980;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x80141980 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC314));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000002C));
                                let j_tgt = p.r[2];
                p.r[31] = 0x8014199C;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x8014199C => {
                p.cycles += 13;
                p.r[4] = 0x00FF0000;
                p.r[4] = p.r[4] | 0xFFFF;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFC3D8);
                p.r[3] = p.r[3] & p.r[4];
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[3]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801419D0 => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC314));
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000003C));
                p.r[17] = p.r8(p.r[16].wrapping_add(0x00000003)) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x801419FC;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x801419FC => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC314));
                p.r[4] = p.r[16].wrapping_add(0x00000004);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141A18;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x80141A18 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80141A30 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0xFFFFC31E)) as u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.pc = if b_taken { 0x80141A6C } else { 0x80141A50 };
            }
            0x80141A50 => {
                p.cycles += 7;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000AF4);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC318));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141A6C;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x80141A6C => {
                p.cycles += 9;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC314));
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000018));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141A90;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x80141A90 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80141AA4 => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = 0x80180000;
                p.r[18] = p.r[18].wrapping_add(0xFFFFC31E);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000000)) as u32;
                                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x80141AF0 } else { 0x80141AD4 };
            }
            0x80141AD4 => {
                p.cycles += 7;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000B08);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC318));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141AF0;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x80141AF0 => {
                p.cycles += 4;
                p.r[16] = p.r[17].wrapping_add(0x0000001C);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80141B00;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801421B4;
                return;
            }
            0x80141B00 => {
                p.cycles += 14;
                p.r[4] = 0x00FF0000;
                p.r[4] = p.r[4] | 0xFFFF;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x40;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000001C));
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC314));
                p.r[2] = p.r[2] | p.r[4];
                p.w32(p.r[17].wrapping_add(0x0000001C), p.r[2]);
                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000018));
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141B38;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x80141B38 => {
                p.cycles += 4;
                p.r[4] = p.r[18].wrapping_add(0x0000000E);
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x80141B48;
                p.r[6] = 0u32 | 0x5C;
                p.pc = 0x80138878;
                return;
            }
            0x80141B48 => {
                p.cycles += 8;
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80141B68 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFC32C);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80141B88;
                p.r[6] = 0u32 | 0x5C;
                p.pc = 0x80138878;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80141b88(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80141B88 => {
                p.cycles += 6;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80141BA0 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFC31E);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = 0x08000000;
                p.pc = if b_taken { 0x80141BF4 } else { 0x80141BD8 };
            }
            0x80141BD8 => {
                p.cycles += 7;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000B20);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC318));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141BF4;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x80141BF4 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0xFFFFC31C)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80141C34 } else { 0x80141C10 };
            }
            0x80141C10 => {
                p.cycles += 2;
                p.r[31] = 0x80141C18;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80142718;
                return;
            }
            0x80141C18 => {
                p.cycles += 7;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[2] = p.r[2] & 0xFFF;
                p.r[3] = p.r[3] & 0xFFF;
                p.r[3] = p.r[3] << 12;
                p.r[3] = p.r[3] | p.r[2];
                p.r[2] = 0x05000000;
                p.pc = 0x80141C50;
            }
            0x80141C34 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[2] & 0x3FF;
                p.r[2] = p.r[2] << 10;
                p.r[3] = p.r[3] & 0x3FF;
                p.r[2] = p.r[2] | p.r[3];
                p.r[3] = 0x05000000;
                p.pc = 0x80141C50;
            }
            0x80141C50 => {
                p.cycles += 8;
                p.r[4] = p.r[2] | p.r[3];
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC314));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000010));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141C70;
                p.pc = j_tgt;
                return;
            }
            0x80141C70 => {
                p.cycles += 6;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC390));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x80141CA0 } else { 0x80141C88 };
            }
            0x80141C88 => {
                p.cycles += 6;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC394));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x80141E5C } else { 0x80141CA0 };
                if b_taken { return; }
            }
            0x80141CA0 => {
                p.cycles += 2;
                p.r[31] = 0x80141CA8;
                p.pc = 0x80145E00;
                return;
            }
            0x80141CA8 => {
                p.cycles += 10;
                p.r[3] = (p.r16(p.r[16].wrapping_add(0x00000008)) as i16 as i32) as u32;
                p.w8(p.r[16].wrapping_add(0x00000012), p.r[2] as u8);
                p.r[2] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.r[5] = p.r[2].wrapping_add(0x00000260);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000012)) as u32;
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x0000000A)) as i16 as i32) as u32;
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[4].wrapping_add(0x00000013);
                p.pc = if b_taken { 0x80141CD4 } else { 0x80141CD0 };
            }
            0x80141CD0 => {
                p.cycles += 1;
                p.r[17] = p.r[4].wrapping_add(0x00000010);
                p.pc = 0x80141CD4;
            }
            0x80141CD4 => {
                p.cycles += 4;
                p.r[3] = (p.r16(p.r[16].wrapping_add(0x0000000C)) as i16 as i32) as u32;
                                let b_taken = p.r[3] == 0u32;
                p.r[2] = p.r[3] << 2;
                p.pc = if b_taken { 0x80141CF4 } else { 0x80141CE4 };
            }
            0x80141CE4 => {
                p.cycles += 4;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.r[6] = p.r[5].wrapping_add(p.r[2]);
                p.pc = 0x80141CF8;
            }
            0x80141CF4 => {
                p.cycles += 1;
                p.r[6] = p.r[5].wrapping_add(0x00000A00);
                p.pc = 0x80141CF8;
            }
            0x80141CF8 => {
                p.cycles += 4;
                p.r[2] = (p.r16(p.r[16].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[19] = p.r[17].wrapping_add(p.r[2]);
                p.pc = if b_taken { 0x80141D0C } else { 0x80141D08 };
            }
            0x80141D08 => {
                p.cycles += 1;
                p.r[19] = p.r[17].wrapping_add(0x000000F0);
                p.pc = 0x80141D0C;
            }
            0x80141D0C => {
                p.cycles += 3;
                p.r[2] = if (p.r[5] as i32) < 500 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x1F4;
                p.pc = if b_taken { 0x80141D2C } else { 0x80141D18 };
                if b_taken { return; }
            }
            0x80141D18 => {
                p.cycles += 4;
                p.r[4] = p.r[5].wrapping_add(0u32);
                p.r[2] = if (p.r[4] as i32) < 3291 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x80141D30 } else { 0x80141D28 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80141d28(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80141D28 => {
                p.cycles += 1;
                p.r[4] = 0u32 | 0xCDA;
                p.pc = 0x80141D2C;
            }
            0x80141D2C => {
                p.cycles += 1;
                p.r[5] = p.r[4].wrapping_add(0u32);
                p.pc = 0x80141D30;
            }
            0x80141D30 => {
                p.cycles += 4;
                p.r[3] = p.r[5].wrapping_add(0x00000050);
                p.r[2] = if (p.r[6] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[6] as i32) < 3291 { 1 } else { 0 };
                p.pc = if b_taken { 0x80141D4C } else { 0x80141D40 };
            }
            0x80141D40 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[6].wrapping_add(0u32);
                p.pc = if b_taken { 0x80141D4C } else { 0x80141D48 };
            }
            0x80141D48 => {
                p.cycles += 1;
                p.r[3] = 0u32 | 0xCDA;
                p.pc = 0x80141D4C;
            }
            0x80141D4C => {
                p.cycles += 2;
                let b_taken = (p.r[17] as i32) < 0;
                p.r[6] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x80141DA0 } else { 0x80141D54 };
            }
            0x80141D54 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000012)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[17] as i32) < 311 { 1 } else { 0 };
                p.pc = if b_taken { 0x80141D74 } else { 0x80141D64 };
            }
            0x80141D64 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80141D80 } else { 0x80141D6C };
            }
            0x80141D6C => {
                p.cycles += 2;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80141DA4;
            }
            0x80141D74 => {
                p.cycles += 3;
                p.r[2] = if (p.r[17] as i32) < 255 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80141D98 } else { 0x80141D80 };
            }
            0x80141D80 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000012)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0xFE;
                p.pc = if b_taken { 0x80141DA4 } else { 0x80141D90 };
            }
            0x80141D90 => {
                p.cycles += 2;
                p.r[4] = 0u32 | 0x136;
                p.pc = 0x80141DA4;
            }
            0x80141D98 => {
                p.cycles += 2;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80141DA4;
            }
            0x80141DA0 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80141DA4;
            }
            0x80141DA4 => {
                p.cycles += 5;
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.r[3] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[19] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80141E00 } else { 0x80141DB8 };
                if b_taken { return; }
            }
            0x80141DB8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000012)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[19] as i32) < 313 { 1 } else { 0 };
                p.pc = if b_taken { 0x80141DD8 } else { 0x80141DC8 };
            }
            0x80141DC8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80141DE4 } else { 0x80141DD0 };
            }
            0x80141DD0 => {
                p.cycles += 2;
                p.r[3] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80141E00;
                return;
            }
            0x80141DD8 => {
                p.cycles += 3;
                p.r[2] = if (p.r[19] as i32) < 257 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80141DFC } else { 0x80141DE4 };
                if b_taken { return; }
            }
            0x80141DE4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000012)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32 | 0x100;
                p.pc = if b_taken { 0x80141E00 } else { 0x80141DF4 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

