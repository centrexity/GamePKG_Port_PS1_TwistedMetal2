// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x801411D8 {
        if v_pc >= 0x80140004 && v_pc <= 0x801402C8 { f_80140004(p); return; }
        if v_pc >= 0x801402EC && v_pc <= 0x801405C8 { f_801402ec(p); return; }
        if v_pc >= 0x80140604 && v_pc <= 0x801408B8 { f_80140604(p); return; }
        if v_pc >= 0x80140910 && v_pc <= 0x80140B34 { f_80140910(p); return; }
        if v_pc >= 0x80140BF4 && v_pc <= 0x80140E98 { f_80140bf4(p); return; }
        if v_pc >= 0x80140E9C && v_pc <= 0x80140F84 { f_80140e9c(p); return; }
        if v_pc >= 0x80140F8C && v_pc <= 0x801411BC { f_80140f8c(p); return; }
    } else {
        if v_pc >= 0x801411D8 && v_pc <= 0x801413C4 { f_801411d8(p); return; }
        if v_pc >= 0x801413D4 && v_pc <= 0x801415E0 { f_801413d4(p); return; }
        if v_pc >= 0x801415E8 && v_pc <= 0x801418A8 { f_801415e8(p); return; }
        if v_pc >= 0x801418C4 && v_pc <= 0x80141B88 { f_801418c4(p); return; }
        if v_pc >= 0x80141BA0 && v_pc <= 0x80141D48 { f_80141ba0(p); return; }
        if v_pc >= 0x80141D4C && v_pc <= 0x80141EAC { f_80141d4c(p); return; }
        if v_pc >= 0x80141EC0 && v_pc <= 0x80141FE4 { f_80141ec0(p); return; }
        if v_pc >= 0x80141FFC && v_pc <= 0x80141FFC { f_80141ffc(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_80140004(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80140004 => {
                cyc += 48;
                p.r[8] = p.r32(p.r[4]);
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[11] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[12] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.gte.write_ctrl(0, p.r[8]);
                p.gte.write_ctrl(1, p.r[9]);
                p.gte.write_ctrl(2, p.r[10]);
                p.gte.write_ctrl(3, p.r[11]);
                p.gte.write_ctrl(4, p.r[12]);
                p.r[8] = p.r16(p.r[5]) as u32;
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
                cur_pc = 0x801400C4;
            }
            0x801400C4 => {
                cyc += 19;
                p.w32(p.r[4], p.r[14]);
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
                p.r[2] = p.r[4];
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80140110 => {
                cyc += 48;
                p.r[8] = p.r32(p.r[4]);
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[11] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[12] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.gte.write_ctrl(0, p.r[8]);
                p.gte.write_ctrl(1, p.r[9]);
                p.gte.write_ctrl(2, p.r[10]);
                p.gte.write_ctrl(3, p.r[11]);
                p.gte.write_ctrl(4, p.r[12]);
                p.r[8] = p.r16(p.r[5]) as u32;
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
                cur_pc = 0x801401D0;
            }
            0x801401D0 => {
                cyc += 19;
                p.w32(p.r[5], p.r[14]);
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
                p.r[2] = p.r[5];
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014021C => {
                cyc += 20;
                p.r[8] = p.r32(p.r[4]);
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[11] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[12] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.gte.write_ctrl(0, p.r[8]);
                p.gte.write_ctrl(1, p.r[9]);
                p.gte.write_ctrl(2, p.r[10]);
                p.gte.write_ctrl(3, p.r[11]);
                p.gte.write_ctrl(4, p.r[12]);
                let v_c2 = p.r32(p.r[5]); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                                p.gte.execute(0x4A486012);
                let v_c2 = p.gte.read_data(25); p.w32(p.r[6], v_c2);
                let v_c2 = p.gte.read_data(26); p.w32(p.r[6].wrapping_add(0x00000004), v_c2);
                let v_c2 = p.gte.read_data(27); p.w32(p.r[6].wrapping_add(0x00000008), v_c2);
                p.r[2] = p.r[6];
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014026C => {
                cyc += 23;
                p.r[8] = p.r32(p.r[4]);
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[11] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[12] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.gte.write_ctrl(0, p.r[8]);
                p.gte.write_ctrl(1, p.r[9]);
                p.gte.write_ctrl(2, p.r[10]);
                p.gte.write_ctrl(3, p.r[11]);
                p.gte.write_ctrl(4, p.r[12]);
                let v_c2 = p.r32(p.r[5]); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                                p.gte.execute(0x4A486012);
                p.r[8] = p.gte.read_data(9);
                p.r[9] = p.gte.read_data(10);
                p.r[10] = p.gte.read_data(11);
                p.w16(p.r[6], p.r[8] as u16);
                p.w16(p.r[6].wrapping_add(0x00000002), p.r[9] as u16);
                p.w16(p.r[6].wrapping_add(0x00000004), p.r[10] as u16);
                p.r[2] = p.r[6];
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801402C8 => {
                cyc += 9;
                p.r[8] = p.r32(p.r[5]);
                p.r[9] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.w32(p.r[4].wrapping_add(0x00000014), p.r[8]);
                p.w32(p.r[4].wrapping_add(0x00000018), p.r[9]);
                p.w32(p.r[4].wrapping_add(0x0000001C), p.r[10]);
                p.r[2] = p.r[4];
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801402ec(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801402EC => {
                cyc += 48;
                p.r[8] = p.r32(p.r[4]);
                p.r[11] = p.r32(p.r[5]);
                p.r[9] = p.r[8] & 0xFFFF;
                p.r[9] = p.r[9] << 16;
                p.r[9] = ((p.r[9] as i32) >> 16) as u32;
                p.op_multu(p.r[9], p.r[11]);
                p.r[12] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[10] = ((p.r[8] as i32) >> 16) as u32;
                p.r[13] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[8] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[2] = p.r[4];
                p.r[9] = p.lo;
                p.r[9] = ((p.r[9] as i32) >> 12) as u32;
                p.r[9] = p.r[9] & 0xFFFF;
                p.op_multu(p.r[10], p.r[12]);
                p.r[10] = p.lo;
                p.r[10] = ((p.r[10] as i32) >> 12) as u32;
                p.r[10] = p.r[10] << 16;
                p.r[9] = p.r[9] | p.r[10];
                p.w32(p.r[4], p.r[9]);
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
                cur_pc = 0x801403AC;
            }
            0x801403AC => {
                cyc += 25;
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80140410 => {
                cyc += 12;
                p.r[8] = p.r32(p.r[4]);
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80140440 => {
                cyc += 12;
                p.r[8] = p.r32(p.r[4]);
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80140470 => {
                cyc += 12;
                p.r[8] = p.r32(p.r[4]);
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801404A0 => {
                cyc += 8;
                p.r[8] = p.r32(p.r[4].wrapping_add(0x00000014));
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000018));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x0000001C));
                p.gte.write_ctrl(5, p.r[8]);
                p.gte.write_ctrl(6, p.r[9]);
                p.gte.write_ctrl(7, p.r[10]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801404C4 => {
                cyc += 11;
                let v_c2 = p.r32(p.r[4]); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                                p.gte.execute(0x4A180001);
                let v_c2 = p.gte.read_data(14); p.w32(p.r[5], v_c2);
                let v_c2 = p.gte.read_data(8); p.w32(p.r[6], v_c2);
                p.r[3] = p.gte.read_ctrl(31);
                p.r[2] = p.gte.read_data(19);
                p.w32(p.r[7], p.r[3]);
                let j_tgt = p.r[31];
                p.r[2] = ((p.r[2] as i32) >> 2) as u32;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801404F0 => {
                cyc += 21;
                let v_c2 = p.r32(p.r[4]); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                let v_c2 = p.r32(p.r[5]); p.gte.write_data(2, v_c2);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000004)); p.gte.write_data(3, v_c2);
                let v_c2 = p.r32(p.r[6]); p.gte.write_data(4, v_c2);
                let v_c2 = p.r32(p.r[6].wrapping_add(0x00000004)); p.gte.write_data(5, v_c2);
                                p.gte.execute(0x4A280030);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[11] = p.r32(p.r[29].wrapping_add(0x0000001C));
                let v_c2 = p.gte.read_data(12); p.w32(p.r[7], v_c2);
                let v_c2 = p.gte.read_data(13); p.w32(p.r[8], v_c2);
                let v_c2 = p.gte.read_data(14); p.w32(p.r[9], v_c2);
                let v_c2 = p.gte.read_data(8); p.w32(p.r[10], v_c2);
                p.r[3] = p.gte.read_ctrl(31);
                p.r[2] = p.gte.read_data(19);
                p.w32(p.r[11], p.r[3]);
                let j_tgt = p.r[31];
                p.r[2] = ((p.r[2] as i32) >> 2) as u32;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80140544 => {
                cyc += 10;
                let v_c2 = p.r32(p.r[4]); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                                p.gte.execute(0x4A480012);
                let v_c2 = p.gte.read_data(25); p.w32(p.r[5], v_c2);
                let v_c2 = p.gte.read_data(26); p.w32(p.r[5].wrapping_add(0x00000004), v_c2);
                let v_c2 = p.gte.read_data(27); p.w32(p.r[5].wrapping_add(0x00000008), v_c2);
                p.r[2] = p.gte.read_ctrl(31);
                let j_tgt = p.r[31];
                p.w32(p.r[6], p.r[2]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014056C => {
                cyc += 9;
                let v_c2 = p.r32(p.r[4]); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                                p.gte.execute(0x4A4A6412);
                let v_c2 = p.gte.read_data(9); p.w32(p.r[5], v_c2);
                let v_c2 = p.gte.read_data(10); p.w32(p.r[5].wrapping_add(0x00000004), v_c2);
                let v_c2 = p.gte.read_data(11); p.w32(p.r[5].wrapping_add(0x00000008), v_c2);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80140590 => {
                cyc += 7;
                let v_c2 = p.r32(p.r[4]); p.gte.write_data(6, v_c2);
                p.gte.write_data(8, p.r[5]);
                                p.gte.execute(0x4A780010);
                let v_c2 = p.gte.read_data(22); p.w32(p.r[6], v_c2);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801405AC => {
                cyc += 7;
                let v_c2 = p.r32(p.r[4]); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                                p.gte.execute(0x4AC8041E);
                let v_c2 = p.gte.read_data(22); p.w32(p.r[5], v_c2);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801405C8 => {
                cyc += 15;
                let v_c2 = p.r32(p.r[4]); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                let v_c2 = p.r32(p.r[5]); p.gte.write_data(2, v_c2);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000004)); p.gte.write_data(3, v_c2);
                let v_c2 = p.r32(p.r[6]); p.gte.write_data(4, v_c2);
                let v_c2 = p.r32(p.r[6].wrapping_add(0x00000004)); p.gte.write_data(5, v_c2);
                                p.gte.execute(0x4AD80420);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000014));
                let v_c2 = p.gte.read_data(20); p.w32(p.r[7], v_c2);
                let v_c2 = p.gte.read_data(21); p.w32(p.r[8], v_c2);
                let v_c2 = p.gte.read_data(22); p.w32(p.r[9], v_c2);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80140604(p: &mut Psx) {
    match p.pc {
            0x80140604 => {
                p.cycles += 9;
                let v_c2 = p.r32(p.r[4]); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                let v_c2 = p.r32(p.r[5]); p.gte.write_data(6, v_c2);
                p.gte.write_data(8, p.r[6]);
                                p.gte.execute(0x4AE80413);
                let v_c2 = p.gte.read_data(22); p.w32(p.r[7], v_c2);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x80140628 => {
                p.cycles += 18;
                let v_c2 = p.r32(p.r[4]); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                let v_c2 = p.r32(p.r[5]); p.gte.write_data(2, v_c2);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000004)); p.gte.write_data(3, v_c2);
                let v_c2 = p.r32(p.r[6]); p.gte.write_data(4, v_c2);
                let v_c2 = p.r32(p.r[6].wrapping_add(0x00000004)); p.gte.write_data(5, v_c2);
                let v_c2 = p.r32(p.r[7]); p.gte.write_data(6, v_c2);
                let v_c2 = p.r32(p.r[29].wrapping_add(0x00000010)); p.gte.write_data(8, v_c2);
                                p.gte.execute(0x4AF80416);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[10] = p.r32(p.r[29].wrapping_add(0x0000001C));
                let v_c2 = p.gte.read_data(20); p.w32(p.r[8], v_c2);
                let v_c2 = p.gte.read_data(21); p.w32(p.r[9], v_c2);
                let v_c2 = p.gte.read_data(22); p.w32(p.r[10], v_c2);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x80140670 => {
                p.cycles += 8;
                let v_c2 = p.r32(p.r[4]); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                let v_c2 = p.r32(p.r[5]); p.gte.write_data(6, v_c2);
                                p.gte.execute(0x4B08041B);
                let v_c2 = p.gte.read_data(22); p.w32(p.r[6], v_c2);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x80140690 => {
                p.cycles += 17;
                let v_c2 = p.r32(p.r[4]); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                let v_c2 = p.r32(p.r[5]); p.gte.write_data(2, v_c2);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000004)); p.gte.write_data(3, v_c2);
                let v_c2 = p.r32(p.r[6]); p.gte.write_data(4, v_c2);
                let v_c2 = p.r32(p.r[6].wrapping_add(0x00000004)); p.gte.write_data(5, v_c2);
                let v_c2 = p.r32(p.r[7]); p.gte.write_data(6, v_c2);
                                p.gte.execute(0x4B18043F);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000018));
                let v_c2 = p.gte.read_data(20); p.w32(p.r[8], v_c2);
                let v_c2 = p.gte.read_data(21); p.w32(p.r[9], v_c2);
                let v_c2 = p.gte.read_data(22); p.w32(p.r[10], v_c2);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x801406D4 => {
                p.cycles += 10;
                let v_c2 = p.r32(p.r[4]); p.gte.write_data(9, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(10, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000008)); p.gte.write_data(11, v_c2);
                let v_c2 = p.r32(p.r[5]); p.gte.write_data(6, v_c2);
                p.gte.write_data(8, p.r[6]);
                                p.gte.execute(0x4B280414);
                let v_c2 = p.gte.read_data(22); p.w32(p.r[7], v_c2);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x801406FC => {
                p.cycles += 9;
                let v_c2 = p.r32(p.r[4]); p.gte.write_data(9, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(10, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000008)); p.gte.write_data(11, v_c2);
                let v_c2 = p.r32(p.r[5]); p.gte.write_data(6, v_c2);
                                p.gte.execute(0x4B38041C);
                let v_c2 = p.gte.read_data(22); p.w32(p.r[6], v_c2);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x80140720 => {
                p.cycles += 9;
                p.gte.write_data(12, p.r[4]);
                p.gte.write_data(14, p.r[6]);
                p.gte.write_data(13, p.r[5]);
                                                p.gte.execute(0x4B400006);
                p.r[2] = p.gte.read_data(24);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x80140744 => {
                p.cycles += 4;
                p.gte.execute(0x4B400006);
                p.r[2] = p.gte.read_data(24);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x80140754 => {
                p.cycles += 4;
                p.gte.execute(0x4B58002D);
                p.r[2] = p.gte.read_data(7);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x80140764 => {
                p.cycles += 4;
                p.gte.execute(0x4B68002E);
                p.r[2] = p.gte.read_data(7);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x80140774 => {
                p.cycles += 10;
                let v_c2 = p.r32(p.r[4]); p.gte.write_data(9, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(10, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000008)); p.gte.write_data(11, v_c2);
                                p.gte.execute(0x4A4DA412);
                let v_c2 = p.gte.read_data(9); p.w32(p.r[5], v_c2);
                let v_c2 = p.gte.read_data(10); p.w32(p.r[5].wrapping_add(0x00000004), v_c2);
                let v_c2 = p.gte.read_data(11); p.w32(p.r[5].wrapping_add(0x00000008), v_c2);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x8014079C => {
                p.cycles += 10;
                let v_c2 = p.r32(p.r[4]); p.gte.write_data(9, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(10, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000008)); p.gte.write_data(11, v_c2);
                let v_c2 = p.r32(p.r[5]); p.gte.write_data(6, v_c2);
                p.gte.write_data(8, p.r[6]);
                                p.gte.execute(0x4A680029);
                let v_c2 = p.gte.read_data(22); p.w32(p.r[7], v_c2);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x801407C4 => {
                p.cycles += 15;
                let v_c2 = p.r32(p.r[4]); p.gte.write_data(20, v_c2);
                let v_c2 = p.r32(p.r[5]); p.gte.write_data(21, v_c2);
                let v_c2 = p.r32(p.r[6]); p.gte.write_data(22, v_c2);
                let v_c2 = p.r32(p.r[6]); p.gte.write_data(6, v_c2);
                p.gte.write_data(8, p.r[7]);
                                p.gte.execute(0x4AF8002A);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000018));
                let v_c2 = p.gte.read_data(20); p.w32(p.r[8], v_c2);
                let v_c2 = p.gte.read_data(21); p.w32(p.r[9], v_c2);
                let v_c2 = p.gte.read_data(22); p.w32(p.r[10], v_c2);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x80140800 => {
                p.cycles += 9;
                let v_c2 = p.r32(p.r[4]); p.gte.write_data(9, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(10, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000008)); p.gte.write_data(11, v_c2);
                p.gte.write_data(8, p.r[5]);
                                p.gte.execute(0x4A980011);
                let v_c2 = p.gte.read_data(22); p.w32(p.r[6], v_c2);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x80140824 => {
                p.cycles += 10;
                let v_c2 = p.r32(p.r[4]); p.gte.write_data(9, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(10, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000008)); p.gte.write_data(11, v_c2);
                                p.gte.execute(0x4AA80428);
                let v_c2 = p.gte.read_data(25); p.w32(p.r[5], v_c2);
                let v_c2 = p.gte.read_data(26); p.w32(p.r[5].wrapping_add(0x00000004), v_c2);
                let v_c2 = p.gte.read_data(27); p.w32(p.r[5].wrapping_add(0x00000008), v_c2);
                let j_tgt = p.r[31];
                p.r[2] = p.r[5];
                p.pc = j_tgt; return;
            }
            0x8014084C => {
                p.cycles += 10;
                let v_c2 = p.r32(p.r[4]); p.gte.write_data(9, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(10, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000008)); p.gte.write_data(11, v_c2);
                                p.gte.execute(0x4AA00428);
                let v_c2 = p.gte.read_data(25); p.w32(p.r[5], v_c2);
                let v_c2 = p.gte.read_data(26); p.w32(p.r[5].wrapping_add(0x00000004), v_c2);
                let v_c2 = p.gte.read_data(27); p.w32(p.r[5].wrapping_add(0x00000008), v_c2);
                let j_tgt = p.r[31];
                p.r[2] = p.r[5];
                p.pc = j_tgt; return;
            }
            0x80140874 => {
                p.cycles += 8;
                p.gte.write_data(17, p.r[4]);
                p.gte.write_data(18, p.r[5]);
                p.gte.write_data(19, p.r[6]);
                                p.gte.execute(0x4B58002D);
                p.r[2] = p.gte.read_data(7);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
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
                p.pc = j_tgt; return;
            }
            0x801408B8 => {
                p.cycles += 22;
                p.r[13] = p.gte.read_ctrl(0);
                p.r[14] = p.gte.read_ctrl(2);
                p.r[15] = p.gte.read_ctrl(4);
                p.r[8] = p.r32(p.r[4]);
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.gte.write_ctrl(0, p.r[8]);
                p.gte.write_ctrl(2, p.r[9]);
                p.gte.write_ctrl(4, p.r[10]);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000008)); p.gte.write_data(11, v_c2);
                let v_c2 = p.r32(p.r[5]); p.gte.write_data(9, v_c2);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000004)); p.gte.write_data(10, v_c2);
                                p.gte.execute(0x4B78000C);
                let v_c2 = p.gte.read_data(25); p.w32(p.r[6], v_c2);
                let v_c2 = p.gte.read_data(26); p.w32(p.r[6].wrapping_add(0x00000004), v_c2);
                let v_c2 = p.gte.read_data(27); p.w32(p.r[6].wrapping_add(0x00000008), v_c2);
                p.gte.write_ctrl(0, p.r[13]);
                p.gte.write_ctrl(2, p.r[14]);
                p.gte.write_ctrl(4, p.r[15]);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80140910(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80140910 => {
                cyc += 22;
                p.r[13] = p.gte.read_ctrl(0);
                p.r[14] = p.gte.read_ctrl(2);
                p.r[15] = p.gte.read_ctrl(4);
                p.r[8] = p.r32(p.r[4]);
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.gte.write_ctrl(0, p.r[8]);
                p.gte.write_ctrl(2, p.r[9]);
                p.gte.write_ctrl(4, p.r[10]);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000008)); p.gte.write_data(11, v_c2);
                let v_c2 = p.r32(p.r[5]); p.gte.write_data(9, v_c2);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000004)); p.gte.write_data(10, v_c2);
                                p.gte.execute(0x4B70000C);
                let v_c2 = p.gte.read_data(25); p.w32(p.r[6], v_c2);
                let v_c2 = p.gte.read_data(26); p.w32(p.r[6].wrapping_add(0x00000004), v_c2);
                let v_c2 = p.gte.read_data(27); p.w32(p.r[6].wrapping_add(0x00000008), v_c2);
                p.gte.write_ctrl(0, p.r[13]);
                p.gte.write_ctrl(2, p.r[14]);
                p.gte.write_ctrl(4, p.r[15]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80140968 => {
                cyc += 6;
                p.gte.write_data(30, p.r[4]);
                                                p.r[2] = p.gte.read_data(31);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80140984 => {
                cyc += 20;
                p.r[9] = (p.r16(p.r[4]) as i16 as i32) as u32;
                p.r[2] = p.r[5];
                p.w16(p.r[5], p.r[9] as u16);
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801409D4 => {
                cyc += 4;
                p.r[15] = (p.r16(p.r[4]) as i16 as i32) as u32;
                p.r[2] = p.r[5];
                let b_taken = (p.r[15] as i32) >= 0;
                p.r[25] = p.r[15] & 0xFFF;
                cur_pc = if b_taken { 0x80140A18 } else { 0x801409E4 };
            }
            0x801409E4 => {
                cyc += 3;
                p.r[15] = 0u32.wrapping_sub(p.r[15]);
                let b_taken = (p.r[15] as i32) >= 0;
                p.r[15] = p.r[15] & 0xFFF;
                cur_pc = if b_taken { 0x801409F0 } else { 0x801409F0 };
            }
            0x801409F0 => {
                cyc += 10;
                p.r[24] = p.r[15] << 2;
                p.r[25] = 0x80170000;
                p.r[25] = p.r[25].wrapping_add(p.r[24]);
                p.r[25] = p.r32(p.r[25].wrapping_add(0x00007AD0));
                                p.r[14] = p.r[25] << 16;
                p.r[14] = ((p.r[14] as i32) >> 16) as u32;
                p.r[11] = 0u32.wrapping_sub(p.r[14]);
                p.r[8] = ((p.r[25] as i32) >> 16) as u32;
                cur_pc = 0x80140A3C;
            }
            0x80140A18 => {
                cyc += 9;
                p.r[24] = p.r[25] << 2;
                p.r[25] = 0x80170000;
                p.r[25] = p.r[25].wrapping_add(p.r[24]);
                p.r[25] = p.r32(p.r[25].wrapping_add(0x00007AD0));
                                p.r[24] = p.r[25] << 16;
                p.r[11] = ((p.r[24] as i32) >> 16) as u32;
                p.r[14] = 0u32.wrapping_sub(p.r[11]);
                p.r[8] = ((p.r[25] as i32) >> 16) as u32;
                cur_pc = 0x80140A3C;
            }
            0x80140A3C => {
                cyc += 4;
                p.r[15] = (p.r16(p.r[4].wrapping_add(0x00000002)) as i16 as i32) as u32;
                                let b_taken = (p.r[15] as i32) >= 0;
                p.r[25] = p.r[15] & 0xFFF;
                cur_pc = if b_taken { 0x80140A80 } else { 0x80140A4C };
            }
            0x80140A4C => {
                cyc += 3;
                p.r[15] = 0u32.wrapping_sub(p.r[15]);
                let b_taken = (p.r[15] as i32) >= 0;
                p.r[15] = p.r[15] & 0xFFF;
                cur_pc = if b_taken { 0x80140A58 } else { 0x80140A58 };
            }
            0x80140A58 => {
                cyc += 10;
                p.r[24] = p.r[15] << 2;
                p.r[25] = 0x80170000;
                p.r[25] = p.r[25].wrapping_add(p.r[24]);
                p.r[25] = p.r32(p.r[25].wrapping_add(0x00007AD0));
                                p.r[24] = p.r[25] << 16;
                p.r[24] = ((p.r[24] as i32) >> 16) as u32;
                p.r[12] = 0u32.wrapping_sub(p.r[24]);
                p.r[9] = ((p.r[25] as i32) >> 16) as u32;
                cur_pc = 0x80140AA0;
            }
            0x80140A80 => {
                cyc += 8;
                p.r[24] = p.r[25] << 2;
                p.r[25] = 0x80170000;
                p.r[25] = p.r[25].wrapping_add(p.r[24]);
                p.r[25] = p.r32(p.r[25].wrapping_add(0x00007AD0));
                                p.r[24] = p.r[25] << 16;
                p.r[12] = ((p.r[24] as i32) >> 16) as u32;
                p.r[9] = ((p.r[25] as i32) >> 16) as u32;
                cur_pc = 0x80140AA0;
            }
            0x80140AA0 => {
                cyc += 10;
                p.op_multu(p.r[12], p.r[8]);
                p.r[15] = (p.r16(p.r[4].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.w16(p.r[5].wrapping_add(0x0000000A), p.r[14] as u16);
                p.r[24] = p.lo;
                p.r[14] = ((p.r[24] as i32) >> 12) as u32;
                                p.op_multu(p.r[9], p.r[8]);
                p.w16(p.r[5].wrapping_add(0x00000004), p.r[14] as u16);
                let b_taken = (p.r[15] as i32) >= 0;
                p.r[25] = p.r[15] & 0xFFF;
                cur_pc = if b_taken { 0x80140B08 } else { 0x80140AC8 };
            }
            0x80140AC8 => {
                cyc += 6;
                p.r[24] = p.lo;
                p.r[14] = ((p.r[24] as i32) >> 12) as u32;
                p.w16(p.r[5].wrapping_add(0x00000010), p.r[14] as u16);
                p.r[15] = 0u32.wrapping_sub(p.r[15]);
                let b_taken = (p.r[15] as i32) >= 0;
                p.r[15] = p.r[15] & 0xFFF;
                cur_pc = if b_taken { 0x80140AE0 } else { 0x80140AE0 };
            }
            0x80140AE0 => {
                cyc += 10;
                p.r[24] = p.r[15] << 2;
                p.r[25] = 0x80170000;
                p.r[25] = p.r[25].wrapping_add(p.r[24]);
                p.r[25] = p.r32(p.r[25].wrapping_add(0x00007AD0));
                                p.r[24] = p.r[25] << 16;
                p.r[24] = ((p.r[24] as i32) >> 16) as u32;
                p.r[13] = 0u32.wrapping_sub(p.r[24]);
                p.r[10] = ((p.r[25] as i32) >> 16) as u32;
                cur_pc = 0x80140B34;
            }
            0x80140B08 => {
                cyc += 11;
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
                cur_pc = 0x80140B34;
            }
            0x80140B34 => {
                cyc += 48;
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
                p.w16(p.r[5], p.r[15] as u16);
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
                                p.cycles = cyc; p.pc = 0x80140BF4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80140bf4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80140BF4 => {
                cyc += 27;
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80140C64 => {
                cyc += 4;
                p.r[15] = p.r[4];
                p.r[2] = p.r[5];
                let b_taken = (p.r[15] as i32) >= 0;
                p.r[25] = p.r[15] & 0xFFF;
                cur_pc = if b_taken { 0x80140CA8 } else { 0x80140C74 };
            }
            0x80140C74 => {
                cyc += 3;
                p.r[15] = 0u32.wrapping_sub(p.r[15]);
                let b_taken = (p.r[15] as i32) >= 0;
                p.r[15] = p.r[15] & 0xFFF;
                cur_pc = if b_taken { 0x80140C80 } else { 0x80140C80 };
            }
            0x80140C80 => {
                cyc += 10;
                p.r[24] = p.r[15] << 2;
                p.r[25] = 0x80170000;
                p.r[25] = p.r[25].wrapping_add(p.r[24]);
                p.r[25] = p.r32(p.r[25].wrapping_add(0x00007AD0));
                                p.r[14] = p.r[25] << 16;
                p.r[14] = ((p.r[14] as i32) >> 16) as u32;
                p.r[9] = 0u32.wrapping_sub(p.r[14]);
                p.r[8] = ((p.r[25] as i32) >> 16) as u32;
                cur_pc = 0x80140CC8;
            }
            0x80140CA8 => {
                cyc += 8;
                p.r[24] = p.r[25] << 2;
                p.r[25] = 0x80170000;
                p.r[25] = p.r[25].wrapping_add(p.r[24]);
                p.r[25] = p.r32(p.r[25].wrapping_add(0x00007AD0));
                                p.r[24] = p.r[25] << 16;
                p.r[9] = ((p.r[24] as i32) >> 16) as u32;
                p.r[8] = ((p.r[25] as i32) >> 16) as u32;
                cur_pc = 0x80140CC8;
            }
            0x80140CC8 => {
                cyc += 48;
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
                cur_pc = 0x80140D88;
            }
            0x80140D88 => {
                cyc += 29;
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80140E04 => {
                cyc += 3;
                p.r[6] = 0x00000000;
                let b_taken = (p.r[5] as i32) >= 0;
                p.r[7] = 0x00000000;
                cur_pc = if b_taken { 0x80140E18 } else { 0x80140E10 };
            }
            0x80140E10 => {
                cyc += 2;
                p.r[6] = 0x00000001;
                p.r[5] = 0u32.wrapping_sub(p.r[5]);
                cur_pc = 0x80140E18;
            }
            0x80140E18 => {
                cyc += 2;
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x80140E28 } else { 0x80140E20 };
            }
            0x80140E20 => {
                cyc += 2;
                p.r[7] = 0x00000001;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x80140E28;
            }
            0x80140E28 => {
                cyc += 2;
                let b_taken = p.r[5] != 0u32;
                p.r[2] = if (p.r[4] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                cur_pc = if b_taken { 0x80140E40 } else { 0x80140E30 };
            }
            0x80140E30 => {
                cyc += 2;
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x80140E40 } else { 0x80140E38 };
            }
            0x80140E38 => {
                cyc += 2;
                p.r[2] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80140F84; return;
            }
            0x80140E40 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x7FE00000;
                if b_taken { p.cycles = cyc; p.pc = 0x80140ED8; return; }
                cur_pc = 0x80140E48;
            }
            0x80140E48 => {
                cyc += 3;
                p.r[2] = p.r[4] & p.r[2];
                let b_taken = p.r[2] == 0u32;
                p.r[2] = ((p.r[5] as i32) >> 10) as u32;
                cur_pc = if b_taken { 0x80140E88 } else { 0x80140E54 };
            }
            0x80140E54 => {
                cyc += 3;
                p.op_div(p.r[4], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80140E64 } else { 0x80140E60 };
            }
            0x80140E60 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80140E60); return;
            }
            0x80140E64 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x80140E7C } else { 0x80140E70 };
            }
            0x80140E70 => {
                cyc += 2;
                let b_taken = p.r[4] != p.r[1];
                cur_pc = if b_taken { 0x80140E7C } else { 0x80140E78 };
            }
            0x80140E78 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80140E78); return;
            }
            0x80140E7C => {
                cyc += 3;
                p.r[4] = p.lo;
                p.r[2] = p.r[4] << 1;
                p.cycles = cyc; p.pc = 0x80140EC0; return;
            }
            0x80140E88 => {
                cyc += 4;
                p.r[2] = p.r[4] << 10;
                p.op_div(p.r[2], p.r[5]);
                let b_taken = p.r[5] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80140E9C; return; }
                cur_pc = 0x80140E98;
            }
            0x80140E98 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80140E98); return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80140e9c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80140E9C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[5] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x80140EB4 } else { 0x80140EA8 };
            }
            0x80140EA8 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x80140EB4 } else { 0x80140EB0 };
            }
            0x80140EB0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80140EB0); return;
            }
            0x80140EB4 => {
                cyc += 3;
                p.r[4] = p.lo;
                                p.r[2] = p.r[4] << 1;
                cur_pc = 0x80140EC0;
            }
            0x80140EC0 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = 0x8017BAD0;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = (p.r16(p.r[1]) as i16 as i32) as u32;
                cur_pc = 0x80140F68;
            }
            0x80140ED8 => {
                cyc += 3;
                p.r[2] = p.r[5] & p.r[2];
                let b_taken = p.r[2] == 0u32;
                p.r[2] = ((p.r[4] as i32) >> 10) as u32;
                cur_pc = if b_taken { 0x80140F18 } else { 0x80140EE4 };
            }
            0x80140EE4 => {
                cyc += 3;
                p.op_div(p.r[5], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80140EF4 } else { 0x80140EF0 };
            }
            0x80140EF0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80140EF0); return;
            }
            0x80140EF4 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x80140F0C } else { 0x80140F00 };
            }
            0x80140F00 => {
                cyc += 2;
                let b_taken = p.r[5] != p.r[1];
                cur_pc = if b_taken { 0x80140F0C } else { 0x80140F08 };
            }
            0x80140F08 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80140F08); return;
            }
            0x80140F0C => {
                cyc += 3;
                p.r[4] = p.lo;
                p.r[2] = p.r[4] << 1;
                cur_pc = 0x80140F50;
            }
            0x80140F18 => {
                cyc += 4;
                p.r[2] = p.r[5] << 10;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x80140F2C } else { 0x80140F28 };
            }
            0x80140F28 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80140F28); return;
            }
            0x80140F2C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x80140F44 } else { 0x80140F38 };
            }
            0x80140F38 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x80140F44 } else { 0x80140F40 };
            }
            0x80140F40 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80140F40); return;
            }
            0x80140F44 => {
                cyc += 3;
                p.r[4] = p.lo;
                                p.r[2] = p.r[4] << 1;
                cur_pc = 0x80140F50;
            }
            0x80140F50 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = 0x8017BAD0;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = (p.r16(p.r[1]) as i16 as i32) as u32;
                p.r[2] = 0x00000400;
                p.r[3] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x80140F68;
            }
            0x80140F68 => {
                cyc += 2;
                let b_taken = p.r[6] == 0u32;
                p.r[2] = 0x00000800;
                cur_pc = if b_taken { 0x80140F74 } else { 0x80140F70 };
            }
            0x80140F70 => {
                cyc += 1;
                p.r[3] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x80140F74;
            }
            0x80140F74 => {
                cyc += 2;
                let b_taken = p.r[7] == 0u32;
                p.r[2] = p.r[3];
                cur_pc = if b_taken { 0x80140F84 } else { 0x80140F7C };
            }
            0x80140F7C => {
                cyc += 2;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.r[2] = p.r[3];
                cur_pc = 0x80140F84;
            }
            0x80140F84 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80140f8c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80140F8C => {
                cyc += 4;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60430, p.r[31]);
                p.r[31] = 0x80140F9C;
                p.cycles = cyc; p.pc = 0x80145E80; return;
            }
            0x80140F9C => {
                cyc += 3;
                p.r[10] = 0x000000B0;
                let j_tgt = p.r[10];
                p.r[31] = 0x80140FA8;
                p.r[9] = 0x00000056;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80140FA8 => {
                cyc += 5;
                p.r[10] = 0x80140000;
                p.r[9] = 0x80140000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000018));
                p.r[10] = 0x80140FF4;
                p.r[9] = 0x8014102C;
                cur_pc = 0x80140FBC;
            }
            0x80140FBC => {
                cyc += 5;
                p.r[3] = p.r32(p.r[10]);
                p.r[10] = p.r[10].wrapping_add(0x00000004);
                p.r[2] = p.r[2].wrapping_add(0x00000004);
                let b_taken = p.r[10] != p.r[9];
                p.w32(p.r[2].wrapping_add(0xFFFFFFFC), p.r[3]);
                cur_pc = if b_taken { 0x80140FBC } else { 0x80140FD0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80140FD0 => {
                cyc += 2;
                p.r[31] = 0x80140FD8;
                p.cycles = cyc; p.pc = 0x80145E20; return;
            }
            0x80140FD8 => {
                cyc += 2;
                p.r[31] = 0x80140FE0;
                p.cycles = cyc; p.pc = 0x80145E90; return;
            }
            0x80140FE0 => {
                cyc += 5;
                p.r[31] = 0x80180000;
                p.r[31] = p.ram[0x60430];
                                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80140FF4 => {
                cyc += 2;
                                                cur_pc = 0x80140FFC;
            }
            0x80140FFC => {
                cyc += 12;
                p.r[26] = 0x00000100;
                p.r[26] = p.ram[0x42];
                                p.r[26] = p.r32(p.r[26]);
                                p.r[26] = p.r[26].wrapping_add(0x00000008);
                p.w32(p.r[26].wrapping_add(0x00000004), p.r[1]);
                p.w32(p.r[26].wrapping_add(0x00000008), p.r[2]);
                p.w32(p.r[26].wrapping_add(0x0000000C), p.r[3]);
                p.w32(p.r[26].wrapping_add(0x0000007C), p.r[31]);
                p.r[2] = p.cop0_read(13);
                                cur_pc = 0x8014102C;
            }
            0x8014102C => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.r[2] = p.r[17] & 0x7;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                cur_pc = if b_taken { 0x80141120 } else { 0x80141048 };
            }
            0x80141048 => {
                cyc += 8;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D09A0;
                p.r[5] = 0x80180000;
                p.r[5] = 0x8017C2D4;
                p.r[16] = 0x80180000;
                p.r[16] = 0x8017C31C;
                p.r[31] = 0x80141068;
                p.r[6] = 0x8017C31C;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x80141068 => {
                cyc += 4;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000000;
                p.r[31] = 0x80141078;
                p.r[6] = 0x00000080;
                p.cycles = cyc; p.pc = 0x80143C24; return;
            }
            0x80141078 => {
                cyc += 2;
                p.r[31] = 0x80141080;
                p.cycles = cyc; p.pc = 0x801452F0; return;
            }
            0x80141080 => {
                cyc += 6;
                p.r[2] = 0x00FF0000;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F0C5];
                p.r[2] = 0x00FFFFFF;
                p.r[31] = 0x80141098;
                p.r[4] = p.r[4] & p.r[2];
                p.cycles = cyc; p.pc = 0x80145E30; return;
            }
            0x80141098 => {
                cyc += 2;
                p.r[31] = 0x801410A0;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80143720; return;
            }
            0x801410A0 => {
                cyc += 25;
                p.r[4] = p.r[16].wrapping_add(0x00000010);
                p.w8(p.r[16], p.r[2] as u8);
                p.r[2] = p.r8(p.r[16]) as u32;
                p.r[3] = 0x00000001;
                p.r[1] = 0x80180000;
                p.w8_ram(0x5F0C7, 8, p.r[3] as u8);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = 0x8017C39C;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r16(p.r[1]) as u32;
                p.r[2] = p.r8(p.r[16]) as u32;
                p.r[5] = 0xFFFFFFFF;
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80180000;
                p.w16_ram(0x5F0C8, 0, p.r[3] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = 0x8017C3B0;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[1]) as u32;
                                p.r[1] = 0x80180000;
                p.w16_ram(0x5F0C8, 16, p.r[2] as u16);
                p.r[31] = 0x80141104;
                p.r[6] = 0x0000005C;
                p.cycles = cyc; p.pc = 0x80143C24; return;
            }
            0x80141104 => {
                cyc += 4;
                p.r[4] = p.r[16].wrapping_add(0x0000006C);
                p.r[5] = 0xFFFFFFFF;
                p.r[31] = 0x80141114;
                p.r[6] = 0x00000014;
                p.cycles = cyc; p.pc = 0x80143C24; return;
            }
            0x80141114 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[16]) as u32;
                cur_pc = 0x80141170;
            }
            0x80141120 => {
                cyc += 6;
                p.r[2] = 0x80180000;
                p.r[2] = (p.ram[0x5F0C7] >> 16) & 0xFF;
                                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80141154 } else { 0x80141138 };
            }
            0x80141138 => {
                cyc += 7;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D09C0;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0C6];
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141154;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80141154 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0C5];
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000034));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141170;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80141170 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80141188 => {
                cyc += 13;
                p.r[2] = 0x80180000;
                p.r[2] = (p.ram[0x5F0C7] >> 16) & 0xFF;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = 0x8017C31F;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = (p.ram[0x5F0C7] >> 24) & 0xFF;
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[4];
                if b_taken { p.cycles = cyc; p.pc = 0x801411D8; return; }
                cur_pc = 0x801411BC;
            }
            0x801411BC => {
                cyc += 7;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D09D4;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0C6];
                                let j_tgt = p.r[2];
                p.r[31] = 0x801411D8;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801411d8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801411D8 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0C5];
                p.w8(p.r[16], p.r[17] as u8);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000028));
                                let j_tgt = p.r[2];
                p.r[31] = 0x801411F4;
                p.r[4] = 0x00000008;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801411F4 => {
                cyc += 4;
                p.r[3] = p.r8(p.r[16]) as u32;
                                let b_taken = p.r[3] == 0u32;
                p.r[4] = p.r[2];
                cur_pc = if b_taken { 0x80141210 } else { 0x80141204 };
            }
            0x80141204 => {
                cyc += 3;
                p.r[2] = 0x08000000;
                p.r[2] = 0x08000080;
                cur_pc = 0x80141214;
            }
            0x80141210 => {
                cyc += 1;
                p.r[2] = 0x08000000;
                cur_pc = 0x80141214;
            }
            0x80141214 => {
                cyc += 8;
                p.r[4] = p.r[4] | p.r[2];
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0C5];
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000010));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141234;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80141234 => {
                cyc += 5;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0C7] & 0xFF;
                p.r[2] = 0x00000002;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = p.r[18];
                cur_pc = if b_taken { 0x80141280 } else { 0x80141248 };
            }
            0x80141248 => {
                cyc += 7;
                p.r[4] = 0x20000000;
                p.r[2] = 0x80180000;
                p.r[2] = (p.ram[0x5F0C7] >> 24) & 0xFF;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0C5];
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x20000504;
                cur_pc = if b_taken { 0x8014126C } else { 0x80141264 };
            }
            0x80141264 => {
                cyc += 2;
                p.r[4] = 0x20000000;
                p.r[4] = 0x20000501;
                cur_pc = 0x8014126C;
            }
            0x8014126C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000010));
                                let j_tgt = p.r[2];
                p.r[31] = 0x8014127C;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014127C => {
                cyc += 1;
                p.r[2] = p.r[18];
                cur_pc = 0x80141280;
            }
            0x80141280 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014129C => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[3] = 0x80180000;
                p.r[3] = 0x8017C31E;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = (p.ram[0x5F0C7] >> 16) & 0xFF;
                p.w8_ram(0x5F0C7, 16, p.r[4] as u8);
                p.r[4] = p.r[4] & 0xFF;
                let b_taken = p.r[4] == 0u32;
                p.r[2] = p.r[16];
                cur_pc = if b_taken { 0x801412F4 } else { 0x801412C4 };
            }
            0x801412C4 => {
                cyc += 11;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0C6];
                p.r[5] = p.r8(p.r[3]) as u32;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x5F0C7] & 0xFF;
                p.r[7] = 0x80180000;
                p.r[7] = (p.ram[0x5F0C7] >> 24) & 0xFF;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D09EC;
                let j_tgt = p.r[2];
                p.r[31] = 0x801412F0;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801412F0 => {
                cyc += 1;
                p.r[2] = p.r[16];
                cur_pc = 0x801412F4;
            }
            0x801412F4 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80141308 => {
                cyc += 13;
                p.r[2] = 0x80180000;
                p.r[2] = (p.ram[0x5F0C7] >> 16) & 0xFF;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x80180000;
                p.r[17] = 0x8017C31D;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = (p.ram[0x5F0C7] >> 8) & 0xFF;
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[4];
                cur_pc = if b_taken { 0x80141358 } else { 0x8014133C };
            }
            0x8014133C => {
                cyc += 7;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0A18;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0C6];
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141358;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80141358 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17]) as u32;
                                let b_taken = p.r[16] == p.r[2];
                p.r[2] = p.r[18];
                cur_pc = if b_taken { 0x80141398 } else { 0x80141368 };
            }
            0x80141368 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0C5];
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000034));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141384;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80141384 => {
                cyc += 4;
                p.r[4] = 0x00000002;
                p.r[5] = 0x00000000;
                p.r[31] = 0x80141394;
                p.w8(p.r[17], p.r[16] as u8);
                p.cycles = cyc; p.pc = 0x80145350; return;
            }
            0x80141394 => {
                cyc += 1;
                p.r[2] = p.r[18];
                cur_pc = 0x80141398;
            }
            0x80141398 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801413B4 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0C7] & 0xFF;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801413C4 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = (p.ram[0x5F0C7] >> 16) & 0xFF;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801413d4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801413D4 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = (p.ram[0x5F0C7] >> 16) & 0xFF;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                cur_pc = if b_taken { 0x8014140C } else { 0x801413F4 };
            }
            0x801413F4 => {
                cyc += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0C6];
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0A2C;
                let j_tgt = p.r[2];
                p.r[31] = 0x8014140C;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014140C => {
                cyc += 9;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0CA];
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F0CA, p.r[16]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80141430 => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x80180000;
                p.r[17] = 0x8017C31E;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[2] = (p.ram[0x5F0C7] >> 16) & 0xFF;
                                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[4];
                cur_pc = if b_taken { 0x80141478 } else { 0x8014145C };
            }
            0x8014145C => {
                cyc += 7;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0A48;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0C6];
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141478;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80141478 => {
                cyc += 2;
                let b_taken = p.r[16] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0x0000006A);
                cur_pc = if b_taken { 0x8014148C } else { 0x80141480 };
            }
            0x80141480 => {
                cyc += 3;
                p.r[5] = 0xFFFFFFFF;
                p.r[31] = 0x8014148C;
                p.r[6] = 0x00000014;
                p.cycles = cyc; p.pc = 0x80143C24; return;
            }
            0x8014148C => {
                cyc += 5;
                p.r[4] = 0x03000000;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0C5];
                let b_taken = p.r[16] == 0u32;
                p.r[4] = 0x03000001;
                cur_pc = if b_taken { 0x801414A4 } else { 0x801414A0 };
            }
            0x801414A0 => {
                cyc += 1;
                p.r[4] = 0x03000000;
                cur_pc = 0x801414A4;
            }
            0x801414A4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000010));
                                let j_tgt = p.r[2];
                p.r[31] = 0x801414B4;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801414B4 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801414CC => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = (p.ram[0x5F0C7] >> 16) & 0xFF;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                cur_pc = if b_taken { 0x80141508 } else { 0x801414EC };
            }
            0x801414EC => {
                cyc += 7;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0A5C;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0C6];
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141508;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80141508 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0C5];
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000003C));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141524;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80141524 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80141538 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[8] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[5];
                p.r[3] = 0x80180000;
                p.r[3] = (p.ram[0x5F0C7] >> 16) & 0xFF;
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] == p.r[2];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                cur_pc = if b_taken { 0x80141570 } else { 0x8014155C };
            }
            0x8014155C => {
                cyc += 3;
                p.r[2] = 0x00000002;
                let b_taken = p.r[3] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x80141608; return; }
                cur_pc = 0x80141568;
            }
            0x80141568 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8014164C; return;
            }
            0x80141570 => {
                cyc += 7;
                p.r[5] = (p.r16(p.r[16].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[3] = 0x80180000;
                p.r[3] = (p.ram[0x5F0C8] as i16 as i32) as u32;
                                p.r[2] = if (p.r[3] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801415F8; return; }
                cur_pc = 0x8014158C;
            }
            0x8014158C => {
                cyc += 6;
                p.r[7] = (p.r16(p.r[16]) as i16 as i32) as u32;
                                p.r[2] = p.r[5].wrapping_add(p.r[7]);
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801415F8; return; }
                cur_pc = 0x801415A4;
            }
            0x801415A4 => {
                cyc += 7;
                p.r[3] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[4] = 0x80180000;
                p.r[4] = ((p.ram[0x5F0C8] >> 16) as i16 as i32) as u32;
                                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801415F8; return; }
                cur_pc = 0x801415C0;
            }
            0x801415C0 => {
                cyc += 6;
                p.r[6] = (p.r16(p.r[16].wrapping_add(0x00000006)) as i16 as i32) as u32;
                                p.r[2] = p.r[3].wrapping_add(p.r[6]);
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801415F8; return; }
                cur_pc = 0x801415D8;
            }
            0x801415D8 => {
                cyc += 2;
                let b_taken = (p.r[5] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x801415F8; return; }
                cur_pc = 0x801415E0;
            }
            0x801415E0 => {
                cyc += 2;
                let b_taken = (p.r[7] as i32) < 0;
                p.cycles = cyc; p.pc = if b_taken { 0x801415F8 } else { 0x801415E8 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801415e8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801415E8 => {
                cyc += 2;
                let b_taken = (p.r[3] as i32) < 0;
                cur_pc = if b_taken { 0x801415F8 } else { 0x801415F0 };
            }
            0x801415F0 => {
                cyc += 2;
                let b_taken = (p.r[6] as i32) > 0;
                cur_pc = if b_taken { 0x8014164C } else { 0x801415F8 };
            }
            0x801415F8 => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0A70;
                cur_pc = 0x80141610;
            }
            0x80141608 => {
                cyc += 2;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0A90;
                cur_pc = 0x80141610;
            }
            0x80141610 => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0C6];
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141624;
                p.r[5] = p.r[8];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80141624 => {
                cyc += 10;
                p.r[5] = (p.r16(p.r[16]) as i16 as i32) as u32;
                p.r[6] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[7] = (p.r16(p.r[16].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[2] = (p.r16(p.r[16].wrapping_add(0x00000006)) as i16 as i32) as u32;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0C6];
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0A7C;
                let j_tgt = p.r[3];
                p.r[31] = 0x8014164C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014164C => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80141660 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[4];
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0A94;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[5];
                p.r[5] = p.r[19];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80141698;
                p.r[16] = p.r[7];
                p.cycles = cyc; p.pc = 0x80141538; return;
            }
            0x80141698 => {
                cyc += 15;
                p.r[5] = p.r[19];
                p.r[16] = p.r[16] & 0xFF;
                p.r[16] = p.r[16] << 16;
                p.r[17] = p.r[17] & 0xFF;
                p.r[17] = p.r[17] << 8;
                p.r[16] = p.r[16] | p.r[17];
                p.r[18] = p.r[18] & 0xFF;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0C5];
                p.r[6] = 0x00000008;
                p.r[4] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                let j_tgt = p.r[2];
                p.r[31] = 0x801416D4;
                p.r[7] = p.r[16] | p.r[18];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801416D4 => {
                cyc += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801416F4 => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5];
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0AA0;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x8014171C;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80141538; return;
            }
            0x8014171C => {
                cyc += 9;
                p.r[5] = p.r[16];
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0C5];
                p.r[6] = 0x00000008;
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141740;
                p.r[7] = p.r[17];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80141740 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80141758 => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5];
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0AAC;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x80141780;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80141538; return;
            }
            0x80141780 => {
                cyc += 9;
                p.r[5] = p.r[16];
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0C5];
                p.r[6] = 0x00000008;
                p.r[4] = p.r32(p.r[2].wrapping_add(0x0000001C));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                let j_tgt = p.r[2];
                p.r[31] = 0x801417A4;
                p.r[7] = p.r[17];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801417A4 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801417BC => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[6];
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0AB8;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[31] = 0x801417EC;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80141538; return;
            }
            0x801417EC => {
                cyc += 4;
                p.r[2] = (p.r16(p.r[16].wrapping_add(0x00000004)) as i16 as i32) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x80141864 } else { 0x801417FC };
            }
            0x801417FC => {
                cyc += 4;
                p.r[2] = (p.r16(p.r[16].wrapping_add(0x00000006)) as i16 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[17] << 16;
                cur_pc = if b_taken { 0x80141814 } else { 0x8014180C };
            }
            0x8014180C => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x80141864;
            }
            0x80141814 => {
                cyc += 20;
                p.r[3] = p.r[18] & 0xFFFF;
                p.r[2] = p.r[2] | p.r[3];
                p.r[5] = 0x80180000;
                p.r[5] = 0x8017C3CC;
                p.r[4] = p.r32(p.r[16]);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0C5];
                p.r[6] = 0x00000014;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F0F4, p.r[2]);
                p.w32_ram(0x5F0F3, p.r[4]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[7] = 0x00000000;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F0F5, p.r[2]);
                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000018));
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141864;
                p.r[5] = 0x8017C3C4;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80141864 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80141880 => {
                cyc += 10;
                p.r[2] = 0x80180000;
                p.r[2] = (p.ram[0x5F0C7] >> 16) & 0xFF;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5];
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                if b_taken { p.cycles = cyc; p.pc = 0x801418C4; return; }
                cur_pc = 0x801418A8;
            }
            0x801418A8 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0C6];
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0AC4;
                p.r[5] = p.r[16];
                let j_tgt = p.r[2];
                p.r[31] = 0x801418C4;
                p.r[6] = p.r[17];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801418c4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801418C4 => {
                cyc += 3;
                p.r[17] = p.r[17].wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[17] == 0u32;
                p.r[3] = 0x00FF0000;
                cur_pc = if b_taken { 0x80141908 } else { 0x801418D0 };
            }
            0x801418D0 => {
                cyc += 3;
                p.r[5] = 0x00FF0000;
                p.r[5] = 0x00FFFFFF;
                p.r[6] = 0xFF000000;
                cur_pc = 0x801418DC;
            }
            0x801418DC => {
                cyc += 10;
                p.r[17] = p.r[17].wrapping_add(0xFFFFFFFF);
                p.r[4] = p.r[16].wrapping_add(0x00000004);
                p.w8(p.r[16].wrapping_add(0x00000003), 0u32 as u8);
                p.r[2] = p.r32(p.r[16]);
                p.r[3] = p.r[4] & p.r[5];
                p.r[2] = p.r[2] & p.r[6];
                p.r[2] = p.r[2] | p.r[3];
                p.w32(p.r[16], p.r[2]);
                let b_taken = p.r[17] != 0u32;
                p.r[16] = p.r[4];
                cur_pc = if b_taken { 0x801418DC } else { 0x80141904 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80141904 => {
                cyc += 1;
                p.r[3] = 0x00FF0000;
                cur_pc = 0x80141908;
            }
            0x80141908 => {
                cyc += 12;
                p.r[3] = p.r[3] | 0xFFFF;
                p.r[2] = 0x80180000;
                p.r[2] = 0x8017C3D8;
                p.r[2] = p.r[2] & p.r[3];
                p.w32(p.r[16], p.r[2]);
                p.r[2] = p.r[16];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80141938 => {
                cyc += 10;
                p.r[2] = 0x80180000;
                p.r[2] = (p.ram[0x5F0C7] >> 16) & 0xFF;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5];
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                cur_pc = if b_taken { 0x80141980 } else { 0x80141960 };
            }
            0x80141960 => {
                cyc += 8;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0ADC;
                p.r[5] = p.r[16];
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0C6];
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141980;
                p.r[6] = p.r[17];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80141980 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0C5];
                p.r[4] = p.r[16];
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000002C));
                                let j_tgt = p.r[2];
                p.r[31] = 0x8014199C;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014199C => {
                cyc += 13;
                p.r[4] = 0x00FF0000;
                p.r[4] = 0x00FFFFFF;
                p.r[2] = p.r[16];
                p.r[3] = 0x80180000;
                p.r[3] = 0x8017C3D8;
                p.r[3] = 0x0017C3D8;
                p.w32(p.r[2], p.r[3]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801419D0 => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0C5];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000003C));
                p.r[17] = p.r8(p.r[16].wrapping_add(0x00000003)) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x801419FC;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801419FC => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0C5];
                p.r[4] = p.r[16].wrapping_add(0x00000004);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141A18;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80141A18 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80141A30 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = (p.ram[0x5F0C7] >> 16) & 0xFF;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                cur_pc = if b_taken { 0x80141A6C } else { 0x80141A50 };
            }
            0x80141A50 => {
                cyc += 7;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0AF4;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0C6];
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141A6C;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80141A6C => {
                cyc += 9;
                p.r[5] = p.r[16];
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0C5];
                p.r[6] = 0x00000000;
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000018));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141A90;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80141A90 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80141AA4 => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = 0x80180000;
                p.r[18] = 0x8017C31E;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[2] = (p.ram[0x5F0C7] >> 16) & 0xFF;
                                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[4];
                cur_pc = if b_taken { 0x80141AF0 } else { 0x80141AD4 };
            }
            0x80141AD4 => {
                cyc += 7;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0B08;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0C6];
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141AF0;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80141AF0 => {
                cyc += 4;
                p.r[16] = p.r[17].wrapping_add(0x0000001C);
                p.r[4] = p.r[16];
                p.r[31] = 0x80141B00;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x801421B4; return;
            }
            0x80141B00 => {
                cyc += 14;
                p.r[4] = 0x00FF0000;
                p.r[4] = 0x00FFFFFF;
                p.r[5] = p.r[16];
                p.r[6] = 0x00000040;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000001C));
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0C5];
                p.r[2] = p.r[2] | p.r[4];
                p.w32(p.r[17].wrapping_add(0x0000001C), p.r[2]);
                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000018));
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141B38;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80141B38 => {
                cyc += 4;
                p.r[4] = p.r[18].wrapping_add(0x0000000E);
                p.r[5] = p.r[17];
                p.r[31] = 0x80141B48;
                p.r[6] = 0x0000005C;
                p.cycles = cyc; p.pc = 0x80138878; return;
            }
            0x80141B48 => {
                cyc += 8;
                p.r[2] = p.r[17];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80141B68 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.r[5] = 0x80180000;
                p.r[5] = 0x8017C32C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80141B88;
                p.r[6] = 0x0000005C;
                p.cycles = cyc; p.pc = 0x80138878; return;
            }
            0x80141B88 => {
                cyc += 6;
                p.r[2] = p.r[16];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80141ba0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80141BA0 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.r[2] = 0x80180000;
                p.r[2] = 0x8017C31E;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[2] = (p.ram[0x5F0C7] >> 16) & 0xFF;
                                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = 0x08000000;
                cur_pc = if b_taken { 0x80141BF4 } else { 0x80141BD8 };
            }
            0x80141BD8 => {
                cyc += 7;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0B20;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0C6];
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141BF4;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80141BF4 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0C7] & 0xFF;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80141C34 } else { 0x80141C10 };
            }
            0x80141C10 => {
                cyc += 2;
                p.r[31] = 0x80141C18;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80142718; return;
            }
            0x80141C18 => {
                cyc += 7;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[2] = p.r[2] & 0xFFF;
                p.r[3] = p.r[3] & 0xFFF;
                p.r[3] = p.r[3] << 12;
                p.r[3] = p.r[3] | p.r[2];
                p.r[2] = 0x05000000;
                cur_pc = 0x80141C50;
            }
            0x80141C34 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[3] = p.r16(p.r[16]) as u32;
                p.r[2] = p.r[2] & 0x3FF;
                p.r[2] = p.r[2] << 10;
                p.r[3] = p.r[3] & 0x3FF;
                p.r[2] = p.r[2] | p.r[3];
                p.r[3] = 0x05000000;
                cur_pc = 0x80141C50;
            }
            0x80141C50 => {
                cyc += 8;
                p.r[4] = p.r[2] | p.r[3];
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0C5];
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000010));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141C70;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80141C70 => {
                cyc += 6;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0E4];
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x80141CA0 } else { 0x80141C88 };
            }
            0x80141C88 => {
                cyc += 6;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0E5];
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                let b_taken = p.r[3] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x80141E5C; return; }
                cur_pc = 0x80141CA0;
            }
            0x80141CA0 => {
                cyc += 2;
                p.r[31] = 0x80141CA8;
                p.cycles = cyc; p.pc = 0x80145E00; return;
            }
            0x80141CA8 => {
                cyc += 10;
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
                cur_pc = if b_taken { 0x80141CD4 } else { 0x80141CD0 };
            }
            0x80141CD0 => {
                cyc += 1;
                p.r[17] = p.r[4].wrapping_add(0x00000010);
                cur_pc = 0x80141CD4;
            }
            0x80141CD4 => {
                cyc += 4;
                p.r[3] = (p.r16(p.r[16].wrapping_add(0x0000000C)) as i16 as i32) as u32;
                                let b_taken = p.r[3] == 0u32;
                p.r[2] = p.r[3] << 2;
                cur_pc = if b_taken { 0x80141CF4 } else { 0x80141CE4 };
            }
            0x80141CE4 => {
                cyc += 4;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.r[6] = p.r[5].wrapping_add(p.r[2]);
                cur_pc = 0x80141CF8;
            }
            0x80141CF4 => {
                cyc += 1;
                p.r[6] = p.r[5].wrapping_add(0x00000A00);
                cur_pc = 0x80141CF8;
            }
            0x80141CF8 => {
                cyc += 4;
                p.r[2] = (p.r16(p.r[16].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[19] = p.r[17].wrapping_add(p.r[2]);
                cur_pc = if b_taken { 0x80141D0C } else { 0x80141D08 };
            }
            0x80141D08 => {
                cyc += 1;
                p.r[19] = p.r[17].wrapping_add(0x000000F0);
                cur_pc = 0x80141D0C;
            }
            0x80141D0C => {
                cyc += 3;
                p.r[2] = if (p.r[5] as i32) < 500 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x000001F4;
                cur_pc = if b_taken { 0x80141D2C } else { 0x80141D18 };
            }
            0x80141D18 => {
                cyc += 4;
                p.r[4] = p.r[5];
                p.r[2] = if (p.r[4] as i32) < 3291 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[4];
                cur_pc = if b_taken { 0x80141D30 } else { 0x80141D28 };
            }
            0x80141D28 => {
                cyc += 1;
                p.r[4] = 0x00000CDA;
                cur_pc = 0x80141D2C;
            }
            0x80141D2C => {
                cyc += 1;
                p.r[5] = p.r[4];
                cur_pc = 0x80141D30;
            }
            0x80141D30 => {
                cyc += 4;
                p.r[3] = p.r[5].wrapping_add(0x00000050);
                p.r[2] = if (p.r[6] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[6] as i32) < 3291 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x80141D4C; return; }
                cur_pc = 0x80141D40;
            }
            0x80141D40 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[6];
                if b_taken { p.cycles = cyc; p.pc = 0x80141D4C; return; }
                cur_pc = 0x80141D48;
            }
            0x80141D48 => {
                cyc += 1;
                p.r[3] = 0x00000CDA;
                p.cycles = cyc; p.pc = 0x80141D4C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80141d4c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80141D4C => {
                cyc += 2;
                let b_taken = (p.r[17] as i32) < 0;
                p.r[6] = p.r[3];
                cur_pc = if b_taken { 0x80141DA0 } else { 0x80141D54 };
            }
            0x80141D54 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000012)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[17] as i32) < 311 { 1 } else { 0 };
                cur_pc = if b_taken { 0x80141D74 } else { 0x80141D64 };
            }
            0x80141D64 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80141D80 } else { 0x80141D6C };
            }
            0x80141D6C => {
                cyc += 2;
                p.r[4] = p.r[17];
                cur_pc = 0x80141DA4;
            }
            0x80141D74 => {
                cyc += 3;
                p.r[2] = if (p.r[17] as i32) < 255 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80141D98 } else { 0x80141D80 };
            }
            0x80141D80 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000012)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x000000FE;
                cur_pc = if b_taken { 0x80141DA4 } else { 0x80141D90 };
            }
            0x80141D90 => {
                cyc += 2;
                p.r[4] = 0x00000136;
                cur_pc = 0x80141DA4;
            }
            0x80141D98 => {
                cyc += 2;
                p.r[4] = p.r[17];
                cur_pc = 0x80141DA4;
            }
            0x80141DA0 => {
                cyc += 1;
                p.r[4] = 0x00000000;
                cur_pc = 0x80141DA4;
            }
            0x80141DA4 => {
                cyc += 5;
                p.r[17] = p.r[4];
                p.r[3] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[19] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80141E00 } else { 0x80141DB8 };
            }
            0x80141DB8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000012)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[19] as i32) < 313 { 1 } else { 0 };
                cur_pc = if b_taken { 0x80141DD8 } else { 0x80141DC8 };
            }
            0x80141DC8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80141DE4 } else { 0x80141DD0 };
            }
            0x80141DD0 => {
                cyc += 2;
                p.r[3] = p.r[19];
                cur_pc = 0x80141E00;
            }
            0x80141DD8 => {
                cyc += 3;
                p.r[2] = if (p.r[19] as i32) < 257 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80141DFC } else { 0x80141DE4 };
            }
            0x80141DE4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000012)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00000100;
                cur_pc = if b_taken { 0x80141E00 } else { 0x80141DF4 };
            }
            0x80141DF4 => {
                cyc += 2;
                p.r[3] = 0x00000138;
                cur_pc = 0x80141E00;
            }
            0x80141DFC => {
                cyc += 1;
                p.r[3] = p.r[19];
                cur_pc = 0x80141E00;
            }
            0x80141E00 => {
                cyc += 12;
                p.r[19] = p.r[3];
                p.r[2] = p.r[6] & 0xFFF;
                p.r[2] = p.r[2] << 12;
                p.r[4] = p.r[5] & 0xFFF;
                p.r[3] = 0x06000000;
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x5F0C5];
                p.r[4] = p.r[4] | p.r[3];
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000010));
                                let j_tgt = p.r[3];
                p.r[31] = 0x80141E30;
                p.r[4] = p.r[2] | p.r[4];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80141E30 => {
                cyc += 11;
                p.r[2] = p.r[19] & 0x3FF;
                p.r[2] = p.r[2] << 10;
                p.r[4] = p.r[17] & 0x3FF;
                p.r[3] = 0x07000000;
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x5F0C5];
                p.r[4] = p.r[4] | p.r[3];
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000010));
                                let j_tgt = p.r[3];
                p.r[31] = 0x80141E5C;
                p.r[4] = p.r[2] | p.r[4];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80141E5C => {
                cyc += 6;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0E6];
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x80141EA4 } else { 0x80141E74 };
            }
            0x80141E74 => {
                cyc += 6;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0E2];
                p.r[2] = p.r32(p.r[16]);
                                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x80141EA4 } else { 0x80141E8C };
            }
            0x80141E8C => {
                cyc += 6;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0E3];
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                let b_taken = p.r[3] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x80141F8C; return; }
                cur_pc = 0x80141EA4;
            }
            0x80141EA4 => {
                cyc += 2;
                p.r[31] = 0x80141EAC;
                p.cycles = cyc; p.pc = 0x80145E00; return;
            }
            0x80141EAC => {
                cyc += 5;
                p.w8(p.r[16].wrapping_add(0x00000012), p.r[2] as u8);
                p.r[3] = p.r8(p.r[16].wrapping_add(0x00000012)) as u32;
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] != p.r[2];
                p.cycles = cyc; p.pc = if b_taken { 0x80141EC4 } else { 0x80141EC0 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80141ec0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80141EC0 => {
                cyc += 1;
                p.r[18] = p.r[18] | 0x8;
                cur_pc = 0x80141EC4;
            }
            0x80141EC4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000011)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80141ED8 } else { 0x80141ED4 };
            }
            0x80141ED4 => {
                cyc += 1;
                p.r[18] = p.r[18] | 0x10;
                cur_pc = 0x80141ED8;
            }
            0x80141ED8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80141EEC } else { 0x80141EE8 };
            }
            0x80141EE8 => {
                cyc += 1;
                p.r[18] = p.r[18] | 0x20;
                cur_pc = 0x80141EEC;
            }
            0x80141EEC => {
                cyc += 6;
                p.r[2] = 0x80180000;
                p.r[2] = 0x8017C31F;
                p.r[2] = (p.ram[0x5F0C7] >> 24) & 0xFF;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80141F08 } else { 0x80141F04 };
            }
            0x80141F04 => {
                cyc += 1;
                p.r[18] = p.r[18] | 0x80;
                cur_pc = 0x80141F08;
            }
            0x80141F08 => {
                cyc += 5;
                p.r[3] = (p.r16(p.r[16].wrapping_add(0x00000004)) as i16 as i32) as u32;
                                p.r[2] = if (p.r[3] as i32) < 281 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[3] as i32) < 353 { 1 } else { 0 };
                cur_pc = if b_taken { 0x80141F50 } else { 0x80141F1C };
            }
            0x80141F1C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[3] as i32) < 401 { 1 } else { 0 };
                cur_pc = if b_taken { 0x80141F2C } else { 0x80141F24 };
            }
            0x80141F24 => {
                cyc += 2;
                p.r[18] = p.r[18] | 0x1;
                cur_pc = 0x80141F50;
            }
            0x80141F2C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[3] as i32) < 561 { 1 } else { 0 };
                cur_pc = if b_taken { 0x80141F3C } else { 0x80141F34 };
            }
            0x80141F34 => {
                cyc += 2;
                p.r[18] = p.r[18] | 0x40;
                cur_pc = 0x80141F50;
            }
            0x80141F3C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80141F4C } else { 0x80141F44 };
            }
            0x80141F44 => {
                cyc += 2;
                p.r[18] = p.r[18] | 0x2;
                cur_pc = 0x80141F50;
            }
            0x80141F4C => {
                cyc += 1;
                p.r[18] = p.r[18] | 0x3;
                cur_pc = 0x80141F50;
            }
            0x80141F50 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000012)) as u32;
                p.r[3] = (p.r16(p.r[16].wrapping_add(0x00000006)) as i16 as i32) as u32;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[3] as i32) < 289 { 1 } else { 0 };
                cur_pc = if b_taken { 0x80141F64 } else { 0x80141F60 };
            }
            0x80141F60 => {
                cyc += 1;
                p.r[2] = if (p.r[3] as i32) < 257 { 1 } else { 0 };
                cur_pc = 0x80141F64;
            }
            0x80141F64 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80141F70 } else { 0x80141F6C };
            }
            0x80141F6C => {
                cyc += 1;
                p.r[18] = p.r[18] | 0x24;
                cur_pc = 0x80141F70;
            }
            0x80141F70 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0C5];
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000010));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141F8C;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80141F8C => {
                cyc += 5;
                p.r[4] = 0x80180000;
                p.r[4] = 0x8017C388;
                p.r[5] = p.r[16];
                p.r[31] = 0x80141FA0;
                p.r[6] = 0x00000014;
                p.cycles = cyc; p.pc = 0x80138878; return;
            }
            0x80141FA0 => {
                cyc += 9;
                p.r[2] = p.r[16];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80141FC4 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.r[5] = 0x80180000;
                p.r[5] = 0x8017C388;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80141FE4;
                p.r[6] = 0x00000014;
                p.cycles = cyc; p.pc = 0x80138878; return;
            }
            0x80141FE4 => {
                cyc += 6;
                p.r[2] = p.r[16];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80141ffc(p: &mut Psx) {
    match p.pc {
            0x80141FFC => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0C5];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000038));
                                let j_tgt = p.r[2];
                p.r[31] = 0x8014201C;
                p.pc = j_tgt; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

