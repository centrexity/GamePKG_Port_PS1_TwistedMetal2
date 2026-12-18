// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8014ADF4 {
        if v_pc < 0x8014A708 {
            if v_pc >= 0x8014A040 && v_pc <= 0x8014A2CC { f_8014a040(p); return; }
            if v_pc >= 0x8014A2D4 && v_pc <= 0x8014A4B8 { f_8014a2d4(p); return; }
            if v_pc >= 0x8014A4E4 && v_pc <= 0x8014A604 { f_8014a4e4(p); return; }
            if v_pc >= 0x8014A61C && v_pc <= 0x8014A700 { f_8014a61c(p); return; }
        } else {
            if v_pc >= 0x8014A708 && v_pc <= 0x8014A7CC { f_8014a708(p); return; }
            if v_pc >= 0x8014A7D8 && v_pc <= 0x8014A8DC { f_8014a7d8(p); return; }
            if v_pc >= 0x8014A8E4 && v_pc <= 0x8014A9E8 { f_8014a8e4(p); return; }
            if v_pc >= 0x8014A9F0 && v_pc <= 0x8014AB7C { f_8014a9f0(p); return; }
            if v_pc >= 0x8014AB88 && v_pc <= 0x8014ADEC { f_8014ab88(p); return; }
        }
    } else {
        if v_pc < 0x8014B5B0 {
            if v_pc >= 0x8014ADF4 && v_pc <= 0x8014AFF8 { f_8014adf4(p); return; }
            if v_pc >= 0x8014B00C && v_pc <= 0x8014B1C4 { f_8014b00c(p); return; }
            if v_pc >= 0x8014B1D8 && v_pc <= 0x8014B370 { f_8014b1d8(p); return; }
            if v_pc >= 0x8014B388 && v_pc <= 0x8014B590 { f_8014b388(p); return; }
        } else {
            if v_pc >= 0x8014B5B0 && v_pc <= 0x8014B898 { f_8014b5b0(p); return; }
            if v_pc >= 0x8014B8C0 && v_pc <= 0x8014BB30 { f_8014b8c0(p); return; }
            if v_pc >= 0x8014BB78 && v_pc <= 0x8014BE08 { f_8014bb78(p); return; }
            if v_pc >= 0x8014BE14 && v_pc <= 0x8014BF94 { f_8014be14(p); return; }
            if v_pc >= 0x8014BF98 && v_pc <= 0x8014BFE0 { f_8014bf98(p); return; }
        }
    }
    p.on_uncompiled();
}

pub fn f_8014a040(p: &mut Psx) {
    match p.pc {
            0x8014A040 => {
                p.cycles += 18;
                p.r[8] = p.gte.read_ctrl(0);
                p.r[9] = p.gte.read_ctrl(1);
                p.r[10] = p.gte.read_ctrl(2);
                p.r[11] = p.gte.read_ctrl(3);
                p.r[12] = p.gte.read_ctrl(4);
                p.w32(p.r[4], p.r[8]);
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[9]);
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[10]);
                p.w32(p.r[4].wrapping_add(0x0000000C), p.r[11]);
                p.w32(p.r[4].wrapping_add(0x00000010), p.r[12]);
                p.r[8] = p.gte.read_ctrl(5);
                p.r[9] = p.gte.read_ctrl(6);
                p.r[10] = p.gte.read_ctrl(7);
                p.w32(p.r[4].wrapping_add(0x00000014), p.r[8]);
                p.w32(p.r[4].wrapping_add(0x00000018), p.r[9]);
                p.w32(p.r[4].wrapping_add(0x0000001C), p.r[10]);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x8014A088 => {
                p.cycles += 18;
                p.r[8] = p.gte.read_ctrl(8);
                p.r[9] = p.gte.read_ctrl(9);
                p.r[10] = p.gte.read_ctrl(10);
                p.r[11] = p.gte.read_ctrl(11);
                p.r[12] = p.gte.read_ctrl(12);
                p.w32(p.r[4], p.r[8]);
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[9]);
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[10]);
                p.w32(p.r[4].wrapping_add(0x0000000C), p.r[11]);
                p.w32(p.r[4].wrapping_add(0x00000010), p.r[12]);
                p.r[8] = p.gte.read_ctrl(13);
                p.r[9] = p.gte.read_ctrl(14);
                p.r[10] = p.gte.read_ctrl(15);
                p.w32(p.r[4].wrapping_add(0x00000014), p.r[8]);
                p.w32(p.r[4].wrapping_add(0x00000018), p.r[9]);
                p.w32(p.r[4].wrapping_add(0x0000001C), p.r[10]);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x8014A0D0 => {
                p.cycles += 18;
                p.r[8] = p.gte.read_ctrl(16);
                p.r[9] = p.gte.read_ctrl(17);
                p.r[10] = p.gte.read_ctrl(18);
                p.r[11] = p.gte.read_ctrl(19);
                p.r[12] = p.gte.read_ctrl(20);
                p.w32(p.r[4], p.r[8]);
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[9]);
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[10]);
                p.w32(p.r[4].wrapping_add(0x0000000C), p.r[11]);
                p.w32(p.r[4].wrapping_add(0x00000010), p.r[12]);
                p.r[8] = p.gte.read_ctrl(21);
                p.r[9] = p.gte.read_ctrl(22);
                p.r[10] = p.gte.read_ctrl(23);
                p.w32(p.r[4].wrapping_add(0x00000014), p.r[8]);
                p.w32(p.r[4].wrapping_add(0x00000018), p.r[9]);
                p.w32(p.r[4].wrapping_add(0x0000001C), p.r[10]);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x8014A124 => {
                p.cycles += 4;
                let v_c2 = p.r32(p.r[4]); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x8014A134 => {
                p.cycles += 4;
                let v_c2 = p.r32(p.r[4]); p.gte.write_data(2, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(3, v_c2);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x8014A144 => {
                p.cycles += 4;
                let v_c2 = p.r32(p.r[4]); p.gte.write_data(4, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(5, v_c2);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x8014A154 => {
                p.cycles += 8;
                let v_c2 = p.r32(p.r[4]); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                let v_c2 = p.r32(p.r[5]); p.gte.write_data(2, v_c2);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000004)); p.gte.write_data(3, v_c2);
                let v_c2 = p.r32(p.r[6]); p.gte.write_data(4, v_c2);
                let v_c2 = p.r32(p.r[6].wrapping_add(0x00000004)); p.gte.write_data(5, v_c2);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x8014A174 => {
                p.cycles += 5;
                let v_c2 = p.r32(p.r[4]); p.gte.write_data(20, v_c2);
                let v_c2 = p.r32(p.r[5]); p.gte.write_data(21, v_c2);
                let v_c2 = p.r32(p.r[6]); p.gte.write_data(22, v_c2);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x8014A188 => {
                p.cycles += 5;
                p.gte.write_data(9, p.r[4]);
                p.gte.write_data(10, p.r[5]);
                p.gte.write_data(11, p.r[6]);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x8014A19C => {
                p.cycles += 3;
                p.gte.write_data(8, p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x8014A1A8 => {
                p.cycles += 8;
                p.r[4] = p.r[4] << 4;
                p.r[5] = p.r[5] << 4;
                p.r[6] = p.r[6] << 4;
                p.gte.write_ctrl(13, p.r[4]);
                p.gte.write_ctrl(14, p.r[5]);
                p.gte.write_ctrl(15, p.r[6]);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x8014A1C8 => {
                p.cycles += 8;
                p.r[4] = p.r[4] << 4;
                p.r[5] = p.r[5] << 4;
                p.r[6] = p.r[6] << 4;
                p.gte.write_ctrl(21, p.r[4]);
                p.gte.write_ctrl(22, p.r[5]);
                p.gte.write_ctrl(23, p.r[6]);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x8014A1E8 => {
                p.cycles += 5;
                p.gte.write_data(17, p.r[4]);
                p.gte.write_data(18, p.r[5]);
                p.gte.write_data(19, p.r[6]);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x8014A1FC => {
                p.cycles += 6;
                p.gte.write_data(16, p.r[4]);
                p.gte.write_data(17, p.r[5]);
                p.gte.write_data(18, p.r[6]);
                p.gte.write_data(19, p.r[7]);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x8014A214 => {
                p.cycles += 5;
                p.gte.write_data(12, p.r[4]);
                p.gte.write_data(13, p.r[5]);
                p.gte.write_data(14, p.r[6]);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x8014A228 => {
                p.cycles += 5;
                p.gte.write_ctrl(0, p.r[4]);
                p.gte.write_ctrl(2, p.r[5]);
                p.gte.write_ctrl(4, p.r[6]);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x8014A23C => {
                p.cycles += 5;
                p.gte.write_data(25, p.r[4]);
                p.gte.write_data(26, p.r[5]);
                p.gte.write_data(27, p.r[6]);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x8014A250 => {
                p.cycles += 3;
                p.gte.write_data(30, p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x8014A25C => {
                p.cycles += 6;
                p.r[4] = p.r[4] << 16;
                p.r[5] = p.r[5] << 16;
                p.gte.write_ctrl(24, p.r[4]);
                p.gte.write_ctrl(25, p.r[5]);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x8014A274 => {
                p.cycles += 3;
                p.gte.write_ctrl(26, p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x8014A280 => {
                p.cycles += 3;
                p.gte.write_ctrl(27, p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x8014A28C => {
                p.cycles += 3;
                p.gte.write_ctrl(28, p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x8014A2A4 => {
                p.cycles += 10;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x00000368));
                p.r[7] = p.r32(p.r[28].wrapping_add(0x0000036C));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[4] = 0x801B0000;
                p.r[4] = 0x801B2D80;
                p.r[6] = 0x801B0000;
                p.r[6] = 0x801B2DA4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8014A2CC;
                p.pc = 0x8014AA70; return;
            }
            0x8014A2CC => {
                p.cycles += 2;
                p.r[31] = 0x8014A2D4;
                p.pc = 0x8014AA80; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_8014a2d4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014A2D4 => {
                cyc += 2;
                p.r[31] = 0x8014A2DC;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80145EA0; return;
            }
            0x8014A2DC => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014A2EC => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8014A2FC;
                p.cycles = cyc; p.pc = 0x8014AA90; return;
            }
            0x8014A2FC => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014A30C => {
                cyc += 4;
                p.w32(p.r[28].wrapping_add(0x00000360), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000364), 0u32);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014A31C => {
                cyc += 12;
                p.r[2] = 0x801B0000;
                p.r[2] = (p.ram[0x6CB60] >> 24) & 0xFF;
                p.r[3] = 0x801B0000;
                p.r[3] = (p.ram[0x6CB60] >> 8) & 0xFF;
                p.r[4] = 0x801B0000;
                p.r[4] = (p.ram[0x6CB69] >> 24) & 0xFF;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.r[3] = p.r[3] >> 4;
                p.w32(p.r[29], p.r[2]);
                p.r[2] = 0x00000004;
                let b_taken = p.r[3] == p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000004), p.r[4]);
                cur_pc = if b_taken { 0x8014A358 } else { 0x8014A34C };
            }
            0x8014A34C => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000364), 0u32);
                cur_pc = 0x8014A37C;
            }
            0x8014A358 => {
                cyc += 9;
                p.r[2] = 0x801B0000;
                p.r[2] = (p.ram[0x6CB60] >> 16) & 0xFF;
                                p.w8(p.r[29].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[2] = p.r32(p.r[29]);
                                p.r[2] = p.r[2] ^ 0xFFFF;
                p.w32(p.r[29], p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000364), p.r[2]);
                cur_pc = 0x8014A37C;
            }
            0x8014A37C => {
                cyc += 6;
                p.r[2] = 0x801B0000;
                p.r[2] = (p.ram[0x6CB69] >> 8) & 0xFF;
                p.r[3] = 0x00000004;
                p.r[2] = p.r[2] >> 4;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x8014A3C0 } else { 0x8014A394 };
            }
            0x8014A394 => {
                cyc += 11;
                p.r[2] = 0x801B0000;
                p.r[2] = (p.ram[0x6CB69] >> 16) & 0xFF;
                                p.w8(p.r[29].wrapping_add(0x00000005), p.r[2] as u8);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[29]);
                p.r[2] = p.r[2] ^ 0xFFFF;
                p.w32(p.r[29].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r[2] << 16;
                p.r[3] = p.r[3] | p.r[2];
                p.w32(p.r[28].wrapping_add(0x00000364), p.r[3]);
                cur_pc = 0x8014A3C0;
            }
            0x8014A3C0 => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014A3CC => {
                cyc += 5;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = 0x00000001;
                let b_taken = p.r[4] != p.r[2];
                cur_pc = if b_taken { 0x8014A400 } else { 0x8014A3E0 };
            }
            0x8014A3E0 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000364));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000360));
                p.r[4] = 0xFFFF0000;
                p.r[2] = p.r[2] & p.r[4];
                p.r[3] = p.r[3] | p.r[2];
                p.w32(p.r[28].wrapping_add(0x00000360), p.r[3]);
                cur_pc = 0x8014A424;
            }
            0x8014A400 => {
                cyc += 2;
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x8014A418 } else { 0x8014A408 };
            }
            0x8014A408 => {
                cyc += 4;
                p.r[3] = p.r16(p.r[28].wrapping_add(0x00000364)) as u32;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000360));
                p.r[2] = p.r[2] | p.r[3];
                cur_pc = 0x8014A41C;
            }
            0x8014A418 => {
                cyc += 1;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000364));
                cur_pc = 0x8014A41C;
            }
            0x8014A41C => {
                cyc += 2;
                                p.w32(p.r[28].wrapping_add(0x00000360), p.r[2]);
                cur_pc = 0x8014A424;
            }
            0x8014A424 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014A42C => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000364));
                                p.w32(p.r[28].wrapping_add(0x00000360), p.r[2]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014A440 => {
                cyc += 12;
                p.r[2] = 0x801B0000;
                p.r[2] = (p.ram[0x6CB60] >> 24) & 0xFF;
                p.r[3] = 0x801B0000;
                p.r[3] = (p.ram[0x6CB60] >> 8) & 0xFF;
                p.r[4] = 0x801B0000;
                p.r[4] = (p.ram[0x6CB69] >> 24) & 0xFF;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.r[3] = p.r[3] >> 4;
                p.w32(p.r[29], p.r[2]);
                p.r[2] = 0x00000004;
                let b_taken = p.r[3] == p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000004), p.r[4]);
                cur_pc = if b_taken { 0x8014A47C } else { 0x8014A470 };
            }
            0x8014A470 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000364), 0u32);
                cur_pc = 0x8014A4A0;
            }
            0x8014A47C => {
                cyc += 9;
                p.r[2] = 0x801B0000;
                p.r[2] = (p.ram[0x6CB60] >> 16) & 0xFF;
                                p.w8(p.r[29].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[2] = p.r32(p.r[29]);
                                p.r[2] = p.r[2] ^ 0xFFFF;
                p.w32(p.r[29], p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000364), p.r[2]);
                cur_pc = 0x8014A4A0;
            }
            0x8014A4A0 => {
                cyc += 6;
                p.r[2] = 0x801B0000;
                p.r[2] = (p.ram[0x6CB69] >> 8) & 0xFF;
                p.r[3] = 0x00000004;
                p.r[2] = p.r[2] >> 4;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x8014A4E4; return; }
                cur_pc = 0x8014A4B8;
            }
            0x8014A4B8 => {
                cyc += 11;
                p.r[2] = 0x801B0000;
                p.r[2] = (p.ram[0x6CB69] >> 16) & 0xFF;
                                p.w8(p.r[29].wrapping_add(0x00000005), p.r[2] as u8);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[29]);
                p.r[2] = p.r[2] ^ 0xFFFF;
                p.w32(p.r[29].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r[2] << 16;
                p.r[3] = p.r[3] | p.r[2];
                p.w32(p.r[28].wrapping_add(0x00000364), p.r[3]);
                p.cycles = cyc; p.pc = 0x8014A4E4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014a4e4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014A4E4 => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014A4F0 => {
                cyc += 5;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = 0x00000001;
                let b_taken = p.r[4] != p.r[2];
                p.r[2] = 0xFFFF0000;
                cur_pc = if b_taken { 0x8014A510 } else { 0x8014A504 };
            }
            0x8014A504 => {
                cyc += 3;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000360));
                p.r[2] = p.r[3] & p.r[2];
                cur_pc = 0x8014A528;
            }
            0x8014A510 => {
                cyc += 2;
                let b_taken = p.r[4] == 0u32;
                cur_pc = if b_taken { 0x8014A524 } else { 0x8014A518 };
            }
            0x8014A518 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000360));
                cur_pc = 0x8014A528;
            }
            0x8014A524 => {
                cyc += 1;
                p.r[2] = p.r16(p.r[28].wrapping_add(0x00000360)) as u32;
                cur_pc = 0x8014A528;
            }
            0x8014A528 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014A530 => {
                cyc += 5;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = 0x00000001;
                let b_taken = p.r[4] != p.r[2];
                p.r[3] = 0xFFFF0000;
                cur_pc = if b_taken { 0x8014A550 } else { 0x8014A544 };
            }
            0x8014A544 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000360));
                p.r[2] = p.r[2] & p.r[3];
                cur_pc = 0x8014A55C;
            }
            0x8014A550 => {
                cyc += 2;
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x8014A570 } else { 0x8014A558 };
            }
            0x8014A558 => {
                cyc += 1;
                p.r[2] = p.r16(p.r[28].wrapping_add(0x00000360)) as u32;
                cur_pc = 0x8014A55C;
            }
            0x8014A55C => {
                cyc += 5;
                                p.r[2] = p.r[5] | p.r[2];
                p.w32(p.r[28].wrapping_add(0x00000360), p.r[2]);
                cur_pc = 0x8014A574;
            }
            0x8014A570 => {
                cyc += 1;
                p.w32(p.r[28].wrapping_add(0x00000360), p.r[5]);
                cur_pc = 0x8014A574;
            }
            0x8014A574 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014A57C => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x00000000;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[2] = 0x00000002;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                let b_taken = p.r[5] != p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                cur_pc = if b_taken { 0x8014A5DC } else { 0x8014A5A0 };
            }
            0x8014A5A0 => {
                cyc += 5;
                p.r[2] = p.r[4] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[17];
                p.r[31] = 0x8014A5B4;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8014A57C; return;
            }
            0x8014A5B4 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x8014A5D4 } else { 0x8014A5C0 };
            }
            0x8014A5C0 => {
                cyc += 2;
                p.r[31] = 0x8014A5C8;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8014A57C; return;
            }
            0x8014A5C8 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16];
                if b_taken { p.cycles = cyc; p.pc = 0x8014A690; return; }
                cur_pc = 0x8014A5D4;
            }
            0x8014A5D4 => {
                cyc += 2;
                p.r[16] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8014A68C; return;
            }
            0x8014A5DC => {
                cyc += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000360));
                p.r[2] = 0x00000001;
                let b_taken = p.r[5] != p.r[2];
                p.r[2] = p.r[4].wrapping_add(0xFFFFFFFF);
                cur_pc = if b_taken { 0x8014A5F0 } else { 0x8014A5EC };
            }
            0x8014A5EC => {
                cyc += 1;
                p.r[3] = p.r[3] >> 16;
                cur_pc = 0x8014A5F0;
            }
            0x8014A5F0 => {
                cyc += 5;
                p.r[2] = p.r[2] << 16;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if p.r[4] < 0x0000000E { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x8014A68C; return; }
                cur_pc = 0x8014A604;
            }
            0x8014A604 => {
                cyc += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00000E80));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014a61c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014A61C => {
                cyc += 2;
                p.r[2] = p.r[3] >> 11;
                cur_pc = 0x8014A688;
            }
            0x8014A624 => {
                cyc += 2;
                p.r[2] = p.r[3] >> 8;
                cur_pc = 0x8014A688;
            }
            0x8014A62C => {
                cyc += 2;
                p.r[2] = p.r[3] >> 2;
                cur_pc = 0x8014A688;
            }
            0x8014A634 => {
                cyc += 2;
                p.r[16] = p.r[3] & 0x1;
                cur_pc = 0x8014A68C;
            }
            0x8014A63C => {
                cyc += 2;
                p.r[2] = p.r[3] >> 12;
                cur_pc = 0x8014A688;
            }
            0x8014A644 => {
                cyc += 2;
                p.r[2] = p.r[3] >> 14;
                cur_pc = 0x8014A688;
            }
            0x8014A64C => {
                cyc += 2;
                p.r[2] = p.r[3] >> 15;
                cur_pc = 0x8014A688;
            }
            0x8014A654 => {
                cyc += 2;
                p.r[2] = p.r[3] >> 13;
                cur_pc = 0x8014A688;
            }
            0x8014A65C => {
                cyc += 2;
                p.r[2] = p.r[3] >> 3;
                cur_pc = 0x8014A688;
            }
            0x8014A664 => {
                cyc += 2;
                p.r[2] = p.r[3] >> 1;
                cur_pc = 0x8014A688;
            }
            0x8014A66C => {
                cyc += 2;
                p.r[2] = p.r[3] >> 4;
                cur_pc = 0x8014A688;
            }
            0x8014A674 => {
                cyc += 2;
                p.r[2] = p.r[3] >> 6;
                cur_pc = 0x8014A688;
            }
            0x8014A67C => {
                cyc += 2;
                p.r[2] = p.r[3] >> 7;
                cur_pc = 0x8014A688;
            }
            0x8014A684 => {
                cyc += 1;
                p.r[2] = p.r[3] >> 5;
                cur_pc = 0x8014A688;
            }
            0x8014A688 => {
                cyc += 1;
                p.r[16] = p.r[2] & 0x1;
                cur_pc = 0x8014A68C;
            }
            0x8014A68C => {
                cyc += 1;
                p.r[2] = p.r[16];
                cur_pc = 0x8014A690;
            }
            0x8014A690 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014A6A8 => {
                cyc += 3;
                p.r[5] = p.r[5] << 16;
                let b_taken = p.r[5] != 0u32;
                p.r[6] = 0x00000000;
                cur_pc = if b_taken { 0x8014A6C0 } else { 0x8014A6B4 };
            }
            0x8014A6B4 => {
                cyc += 3;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000360));
                p.r[2] = p.r[4].wrapping_add(0xFFFFFFFF);
                cur_pc = 0x8014A6C8;
            }
            0x8014A6C0 => {
                cyc += 2;
                p.r[3] = p.r16(p.r[28].wrapping_add(0x00000362)) as u32;
                p.r[2] = p.r[4].wrapping_add(0xFFFFFFFF);
                cur_pc = 0x8014A6C8;
            }
            0x8014A6C8 => {
                cyc += 5;
                p.r[2] = p.r[2] << 16;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if p.r[4] < 0x00000009 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8014A748; return; }
                cur_pc = 0x8014A6DC;
            }
            0x8014A6DC => {
                cyc += 7;
                p.r[2] = p.r[4] << 2;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00000EB8));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014A6F8 => {
                cyc += 2;
                p.r[2] = 0x0000180B;
                p.cycles = cyc; p.pc = 0x8014A73C; return;
            }
            0x8014A700 => {
                cyc += 2;
                p.r[2] = 0x000030C9;
                p.cycles = cyc; p.pc = 0x8014A73C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014a708(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014A708 => {
                cyc += 2;
                p.r[2] = 0x0000C036;
                cur_pc = 0x8014A73C;
            }
            0x8014A710 => {
                cyc += 2;
                p.r[2] = 0x0000C035;
                cur_pc = 0x8014A73C;
            }
            0x8014A718 => {
                cyc += 2;
                p.r[2] = 0x000030CA;
                cur_pc = 0x8014A73C;
            }
            0x8014A720 => {
                cyc += 2;
                p.r[2] = 0x00003000;
                cur_pc = 0x8014A73C;
            }
            0x8014A728 => {
                cyc += 2;
                p.r[2] = 0x000000C0;
                cur_pc = 0x8014A73C;
            }
            0x8014A730 => {
                cyc += 2;
                p.r[2] = 0x000030C0;
                cur_pc = 0x8014A73C;
            }
            0x8014A738 => {
                cyc += 1;
                p.r[2] = 0x0000C030;
                cur_pc = 0x8014A73C;
            }
            0x8014A73C => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x8014A748 } else { 0x8014A744 };
            }
            0x8014A744 => {
                cyc += 1;
                p.r[6] = 0x00000001;
                cur_pc = 0x8014A748;
            }
            0x8014A748 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[6];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014A750 => {
                cyc += 2;
                let b_taken = p.r[4] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8014A764 } else { 0x8014A758 };
            }
            0x8014A758 => {
                cyc += 3;
                p.r[2] = p.r16(p.r[28].wrapping_add(0x00000360)) as u32;
                cur_pc = 0x8014A77C;
            }
            0x8014A764 => {
                cyc += 2;
                let b_taken = p.r[4] != p.r[2];
                cur_pc = if b_taken { 0x8014A778 } else { 0x8014A76C };
            }
            0x8014A76C => {
                cyc += 3;
                p.r[2] = p.r16(p.r[28].wrapping_add(0x00000362)) as u32;
                cur_pc = 0x8014A77C;
            }
            0x8014A778 => {
                cyc += 1;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000360));
                cur_pc = 0x8014A77C;
            }
            0x8014A77C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014A784 => {
                cyc += 2;
                let b_taken = p.r[4] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8014A798 } else { 0x8014A78C };
            }
            0x8014A78C => {
                cyc += 3;
                p.r[2] = p.r16(p.r[28].wrapping_add(0x00000364)) as u32;
                cur_pc = 0x8014A7B0;
            }
            0x8014A798 => {
                cyc += 2;
                let b_taken = p.r[4] != p.r[2];
                cur_pc = if b_taken { 0x8014A7AC } else { 0x8014A7A0 };
            }
            0x8014A7A0 => {
                cyc += 3;
                p.r[2] = p.r16(p.r[28].wrapping_add(0x00000366)) as u32;
                cur_pc = 0x8014A7B0;
            }
            0x8014A7AC => {
                cyc += 1;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000364));
                cur_pc = 0x8014A7B0;
            }
            0x8014A7B0 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014A7B8 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x00000002;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                let b_taken = p.r[4] != p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                if b_taken { p.cycles = cyc; p.pc = 0x8014A800; return; }
                cur_pc = 0x8014A7CC;
            }
            0x8014A7CC => {
                cyc += 3;
                p.r[16] = 0x00000000;
                p.r[31] = 0x8014A7D8;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8014A7B8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014a7d8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014A7D8 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8014A7F8 } else { 0x8014A7E4 };
            }
            0x8014A7E4 => {
                cyc += 2;
                p.r[31] = 0x8014A7EC;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8014A7B8; return;
            }
            0x8014A7EC => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16] & 0xFF;
                cur_pc = if b_taken { 0x8014A820 } else { 0x8014A7F8 };
            }
            0x8014A7F8 => {
                cyc += 2;
                p.r[16] = 0x00000001;
                cur_pc = 0x8014A81C;
            }
            0x8014A800 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000360));
                p.r[2] = 0x00000001;
                let b_taken = p.r[4] != p.r[2];
                p.r[16] = p.r[3] >> 12;
                cur_pc = if b_taken { 0x8014A818 } else { 0x8014A810 };
            }
            0x8014A810 => {
                cyc += 2;
                p.r[3] = p.r[3] >> 16;
                p.r[16] = p.r[3] >> 12;
                cur_pc = 0x8014A818;
            }
            0x8014A818 => {
                cyc += 1;
                p.r[16] = p.r[16] & 0x1;
                cur_pc = 0x8014A81C;
            }
            0x8014A81C => {
                cyc += 1;
                p.r[2] = p.r[16] & 0xFF;
                cur_pc = 0x8014A820;
            }
            0x8014A820 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014A834 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x00000002;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                let b_taken = p.r[4] != p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                cur_pc = if b_taken { 0x8014A87C } else { 0x8014A848 };
            }
            0x8014A848 => {
                cyc += 3;
                p.r[16] = 0x00000000;
                p.r[31] = 0x8014A854;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8014A834; return;
            }
            0x8014A854 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8014A874 } else { 0x8014A860 };
            }
            0x8014A860 => {
                cyc += 2;
                p.r[31] = 0x8014A868;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8014A834; return;
            }
            0x8014A868 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16] & 0xFF;
                cur_pc = if b_taken { 0x8014A89C } else { 0x8014A874 };
            }
            0x8014A874 => {
                cyc += 2;
                p.r[16] = 0x00000001;
                cur_pc = 0x8014A898;
            }
            0x8014A87C => {
                cyc += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000360));
                p.r[2] = 0x00000001;
                let b_taken = p.r[4] != p.r[2];
                p.r[16] = p.r[3] >> 14;
                cur_pc = if b_taken { 0x8014A894 } else { 0x8014A88C };
            }
            0x8014A88C => {
                cyc += 2;
                p.r[3] = p.r[3] >> 16;
                p.r[16] = p.r[3] >> 14;
                cur_pc = 0x8014A894;
            }
            0x8014A894 => {
                cyc += 1;
                p.r[16] = p.r[16] & 0x1;
                cur_pc = 0x8014A898;
            }
            0x8014A898 => {
                cyc += 1;
                p.r[2] = p.r[16] & 0xFF;
                cur_pc = 0x8014A89C;
            }
            0x8014A89C => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014A8B0 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x00000002;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                let b_taken = p.r[4] != p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                if b_taken { p.cycles = cyc; p.pc = 0x8014A8F8; return; }
                cur_pc = 0x8014A8C4;
            }
            0x8014A8C4 => {
                cyc += 3;
                p.r[16] = 0x00000000;
                p.r[31] = 0x8014A8D0;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8014A8B0; return;
            }
            0x8014A8D0 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8014A8F0; return; }
                cur_pc = 0x8014A8DC;
            }
            0x8014A8DC => {
                cyc += 2;
                p.r[31] = 0x8014A8E4;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8014A8B0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014a8e4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014A8E4 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16] & 0xFF;
                cur_pc = if b_taken { 0x8014A918 } else { 0x8014A8F0 };
            }
            0x8014A8F0 => {
                cyc += 2;
                p.r[16] = 0x00000001;
                cur_pc = 0x8014A914;
            }
            0x8014A8F8 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000360));
                p.r[2] = 0x00000001;
                let b_taken = p.r[4] != p.r[2];
                p.r[16] = p.r[3] >> 15;
                cur_pc = if b_taken { 0x8014A910 } else { 0x8014A908 };
            }
            0x8014A908 => {
                cyc += 2;
                p.r[3] = p.r[3] >> 16;
                p.r[16] = p.r[3] >> 15;
                cur_pc = 0x8014A910;
            }
            0x8014A910 => {
                cyc += 1;
                p.r[16] = p.r[16] & 0x1;
                cur_pc = 0x8014A914;
            }
            0x8014A914 => {
                cyc += 1;
                p.r[2] = p.r[16] & 0xFF;
                cur_pc = 0x8014A918;
            }
            0x8014A918 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014A92C => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x00000002;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                let b_taken = p.r[4] != p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                cur_pc = if b_taken { 0x8014A974 } else { 0x8014A940 };
            }
            0x8014A940 => {
                cyc += 3;
                p.r[16] = 0x00000000;
                p.r[31] = 0x8014A94C;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8014A92C; return;
            }
            0x8014A94C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8014A96C } else { 0x8014A958 };
            }
            0x8014A958 => {
                cyc += 2;
                p.r[31] = 0x8014A960;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8014A92C; return;
            }
            0x8014A960 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16] & 0xFF;
                cur_pc = if b_taken { 0x8014A994 } else { 0x8014A96C };
            }
            0x8014A96C => {
                cyc += 2;
                p.r[16] = 0x00000001;
                cur_pc = 0x8014A990;
            }
            0x8014A974 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000360));
                p.r[2] = 0x00000001;
                let b_taken = p.r[4] != p.r[2];
                p.r[16] = p.r[3] >> 13;
                cur_pc = if b_taken { 0x8014A98C } else { 0x8014A984 };
            }
            0x8014A984 => {
                cyc += 2;
                p.r[3] = p.r[3] >> 16;
                p.r[16] = p.r[3] >> 13;
                cur_pc = 0x8014A98C;
            }
            0x8014A98C => {
                cyc += 1;
                p.r[16] = p.r[16] & 0x1;
                cur_pc = 0x8014A990;
            }
            0x8014A990 => {
                cyc += 1;
                p.r[2] = p.r[16] & 0xFF;
                cur_pc = 0x8014A994;
            }
            0x8014A994 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014A9A8 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x00000002;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                let b_taken = p.r[4] != p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                if b_taken { p.cycles = cyc; p.pc = 0x8014A9F0; return; }
                cur_pc = 0x8014A9BC;
            }
            0x8014A9BC => {
                cyc += 3;
                p.r[16] = 0x00000000;
                p.r[31] = 0x8014A9C8;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8014A9A8; return;
            }
            0x8014A9C8 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8014A9E8 } else { 0x8014A9D4 };
            }
            0x8014A9D4 => {
                cyc += 2;
                p.r[31] = 0x8014A9DC;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8014A9A8; return;
            }
            0x8014A9DC => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16] & 0x41;
                if b_taken { p.cycles = cyc; p.pc = 0x8014AA10; return; }
                cur_pc = 0x8014A9E8;
            }
            0x8014A9E8 => {
                cyc += 2;
                p.r[16] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8014AA0C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014a9f0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014A9F0 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000360));
                p.r[2] = 0x00000001;
                let b_taken = p.r[4] != p.r[2];
                p.r[16] = p.r[3] & 0x940;
                cur_pc = if b_taken { 0x8014AA08 } else { 0x8014AA00 };
            }
            0x8014AA00 => {
                cyc += 2;
                p.r[3] = p.r[3] >> 16;
                p.r[16] = p.r[3] & 0x940;
                cur_pc = 0x8014AA08;
            }
            0x8014AA08 => {
                cyc += 1;
                p.r[16] = if 0u32 < p.r[16] { 1 } else { 0 };
                cur_pc = 0x8014AA0C;
            }
            0x8014AA0C => {
                cyc += 1;
                p.r[2] = p.r[16] & 0x41;
                cur_pc = 0x8014AA10;
            }
            0x8014AA10 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014AA24 => {
                cyc += 5;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = 0x0000000F;
                let b_taken = p.r[4] != p.r[2];
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x8014AA48 } else { 0x8014AA38 };
            }
            0x8014AA38 => {
                cyc += 4;
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6CB61] & 0xFF;
                                p.r[3] = p.r[3].wrapping_add(0xFFFFFF80);
                cur_pc = 0x8014AA48;
            }
            0x8014AA48 => {
                cyc += 3;
                p.r[2] = 0x00000010;
                let b_taken = p.r[4] != p.r[2];
                cur_pc = if b_taken { 0x8014AA64 } else { 0x8014AA54 };
            }
            0x8014AA54 => {
                cyc += 4;
                p.r[3] = 0x801B0000;
                p.r[3] = (p.ram[0x6CB61] >> 8) & 0xFF;
                                p.r[3] = p.r[3].wrapping_add(0xFFFFFF80);
                cur_pc = 0x8014AA64;
            }
            0x8014AA64 => {
                cyc += 3;
                p.r[2] = p.r[3] << 24;
                let j_tgt = p.r[31];
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014AA70 => {
                cyc += 3;
                p.r[10] = 0x000000B0;
                let j_tgt = p.r[10];
                p.r[9] = 0x00000012;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014AA80 => {
                cyc += 3;
                p.r[10] = 0x000000B0;
                let j_tgt = p.r[10];
                p.r[9] = 0x00000013;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014AA90 => {
                cyc += 3;
                p.r[10] = 0x000000B0;
                let j_tgt = p.r[10];
                p.r[9] = 0x00000014;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014AAA0 => {
                cyc += 4;
                p.w32(p.r[28].wrapping_add(0x00000710), p.r[4]);
                p.w32(p.r[28].wrapping_add(0x00000374), p.r[5]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014AAB0 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[8] = p.r32(p.r[28].wrapping_add(0x0000070C));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[2] = if p.r[8] < 0x00000023 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                cur_pc = if b_taken { 0x8014AAD4 } else { 0x8014AAC8 };
            }
            0x8014AAC8 => {
                cyc += 3;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000370));
                p.r[2] = p.r[8] << 3;
                cur_pc = 0x8014AADC;
            }
            0x8014AAD4 => {
                cyc += 2;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000374));
                p.r[2] = p.r[8] << 3;
                cur_pc = 0x8014AADC;
            }
            0x8014AADC => {
                cyc += 21;
                p.r[2] = p.r[2].wrapping_sub(p.r[8]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2], p.r[4]);
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[5]);
                p.r[3] = p.r32(p.r[6]);
                                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[3]);
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000008));
                                p.w32(p.r[2].wrapping_add(0x00000010), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000014), p.r[7]);
                p.w32(p.r[2].wrapping_add(0x00000018), p.r[9]);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000070C));
                                p.r[2] = if (p.r[3] as i32) < 320 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8014AB3C } else { 0x8014AB30 };
            }
            0x8014AB30 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x0000070C), p.r[2]);
                cur_pc = 0x8014AB4C;
            }
            0x8014AB3C => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0EDC;
                p.r[31] = 0x8014AB4C;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x8014AB4C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014AB5C => {
                cyc += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000070C));
                                p.r[5] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[28].wrapping_add(0x0000070C), p.r[5]);
                let b_taken = (p.r[5] as i32) < 0;
                p.r[2] = if p.r[5] < 0x00000023 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x8014ABEC; return; }
                cur_pc = 0x8014AB74;
            }
            0x8014AB74 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] << 3;
                if b_taken { p.cycles = cyc; p.pc = 0x8014AB88; return; }
                cur_pc = 0x8014AB7C;
            }
            0x8014AB7C => {
                cyc += 3;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000370));
                p.cycles = cyc; p.pc = 0x8014AB8C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014ab88(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014AB88 => {
                cyc += 1;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000374));
                cur_pc = 0x8014AB8C;
            }
            0x8014AB8C => {
                cyc += 24;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[2]);
                                p.w32(p.r[4], p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000004));
                                p.w32(p.r[4].wrapping_add(0x00000004), p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000008));
                                p.w32(p.r[4].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x0000000C));
                                p.w32(p.r[4].wrapping_add(0x0000000C), p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000010));
                                p.w32(p.r[4].wrapping_add(0x00000010), p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000014));
                                p.w32(p.r[4].wrapping_add(0x00000014), p.r[3]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000018));
                                p.w32(p.r[4].wrapping_add(0x00000018), p.r[2]);
                cur_pc = 0x8014ABEC;
            }
            0x8014ABEC => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000070C));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014ABF8 => {
                cyc += 42;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFEF0);
                p.r[8] = p.r[4];
                p.r[7] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000108), p.r[22]);
                p.r[22] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x0000010C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000104), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000100), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x000000FC), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x000000F8), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x000000F4), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x000000F0), p.r[16]);
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800D0F0C;
                p.r[2] = p.ram[0x343C3];
                p.r[3] = p.ram[0x343C4];
                p.r[4] = p.ram[0x343C5];
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[4]);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000374));
                p.r[6] = 0x800D0000;
                p.r[6] = 0x800D0F18;
                p.r[3] = p.ram[0x343C6];
                p.r[4] = p.ram[0x343C7];
                p.r[5] = p.ram[0x343C8];
                p.w32(p.r[29].wrapping_add(0x00000078), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000007C), p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000080), p.r[5]);
                p.r[3] = p.ram[0x343C9];
                p.r[4] = p.ram[0x343CA];
                p.r[5] = p.ram[0x343CB];
                p.w32(p.r[29].wrapping_add(0x00000084), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000088), p.r[4]);
                p.w32(p.r[29].wrapping_add(0x0000008C), p.r[5]);
                p.r[3] = p.ram[0x343CC];
                p.r[4] = p.ram[0x343CD];
                p.w32(p.r[29].wrapping_add(0x00000090), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000094), p.r[4]);
                p.r[6] = p.r[29].wrapping_add(0x00000068);
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[29].wrapping_add(0x00000078);
                cur_pc = if b_taken { 0x8014ACB8 } else { 0x8014ACA0 };
            }
            0x8014ACA0 => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0F38;
                p.r[31] = 0x8014ACB0;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x8014ACB0 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8014B2FC; return;
            }
            0x8014ACB8 => {
                cyc += 6;
                p.r[4] = p.r[8];
                p.r[5] = 0x00000000;
                p.r[20] = p.r[7];
                p.w32(p.r[28].wrapping_add(0x0000070C), 0u32);
                p.r[31] = 0x8014ACD0;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.cycles = cyc; p.pc = 0x8014AAB0; return;
            }
            0x8014ACD0 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000710));
                p.r[5] = p.r[16];
                p.r[6] = 0x00000020;
                p.r[31] = 0x8014ACE4;
                p.r[21] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80138878; return;
            }
            0x8014ACE4 => {
                cyc += 2;
                p.r[31] = 0x8014ACEC;
                p.r[4] = p.r[29].wrapping_add(0x00000048);
                p.cycles = cyc; p.pc = 0x8014AB5C; return;
            }
            0x8014ACEC => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) < 0;
                if b_taken { p.cycles = cyc; p.pc = 0x8014B2FC; return; }
                cur_pc = 0x8014ACF4;
            }
            0x8014ACF4 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000048));
                                p.r[2] = p.r8(p.r[2]) as u32;
                                p.r[3] = p.r[2] & 0xFF;
                p.r[2] = if p.r[3] < 0x0000000E { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x8014B18C; return; }
                cur_pc = 0x8014AD14;
            }
            0x8014AD14 => {
                cyc += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00000F8C));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014AD2C => {
                cyc += 3;
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[31] = 0x8014AD38;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8014D4CC; return;
            }
            0x8014AD38 => {
                cyc += 3;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[19] = p.r[2] & 0xFFFF;
                p.cycles = cyc; p.pc = 0x8014B1A8; return;
            }
            0x8014AD44 => {
                cyc += 7;
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000048));
                                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000002)) as u32;
                p.r[3] = p.r8(p.r[18].wrapping_add(0x00000014)) as u32;
                p.r[17] = 0x00000000;
                let b_taken = (p.r[3] as i32) <= 0;
                p.r[19] = p.r[2] & 0xFFFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8014B1A8; return; }
                cur_pc = 0x8014AD60;
            }
            0x8014AD60 => {
                cyc += 1;
                p.r[16] = p.r[18];
                cur_pc = 0x8014AD64;
            }
            0x8014AD64 => {
                cyc += 6;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[18]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000018));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[31] = 0x8014AD7C;
                p.r[6] = p.r[29].wrapping_add(0x00000050);
                p.cycles = cyc; p.pc = 0x8014AAB0; return;
            }
            0x8014AD7C => {
                cyc += 5;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000014)) as u32;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8014AD64 } else { 0x8014AD90 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014AD90 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8014B1A8; return;
            }
            0x8014AD98 => {
                cyc += 7;
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000048));
                                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000002)) as u32;
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000010));
                p.r[17] = 0x00000000;
                let b_taken = (p.r[3] as i32) <= 0;
                p.r[19] = p.r[2] & 0xFFFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8014B1A8; return; }
                cur_pc = 0x8014ADB4;
            }
            0x8014ADB4 => {
                cyc += 1;
                p.r[16] = p.r[18];
                cur_pc = 0x8014ADB8;
            }
            0x8014ADB8 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[31] = 0x8014ADD8;
                p.r[6] = p.r[29].wrapping_add(0x00000050);
                p.cycles = cyc; p.pc = 0x8014AAB0; return;
            }
            0x8014ADD8 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000010));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8014ADB8 } else { 0x8014ADEC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014ADEC => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8014B1A8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014adf4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014ADF4 => {
                cyc += 7;
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000048));
                                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x0000000A)) as u32;
                                let b_taken = p.r[3] != p.r[21];
                p.r[19] = p.r[2] & 0xFFFF;
                cur_pc = if b_taken { 0x8014AE14 } else { 0x8014AE10 };
            }
            0x8014AE10 => {
                cyc += 1;
                p.w8(p.r[16].wrapping_add(0x0000000D), p.r[21] as u8);
                cur_pc = 0x8014AE14;
            }
            0x8014AE14 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000012)) as u32;
                                let b_taken = p.r[2] != p.r[21];
                cur_pc = if b_taken { 0x8014AE2C } else { 0x8014AE24 };
            }
            0x8014AE24 => {
                cyc += 2;
                p.r[31] = 0x8014AE2C;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80151830; return;
            }
            0x8014AE2C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000B)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8014B1A8; return; }
                cur_pc = 0x8014AE3C;
            }
            0x8014AE3C => {
                cyc += 1;
                p.r[18] = p.r[16];
                cur_pc = 0x8014AE40;
            }
            0x8014AE40 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000060));
                                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[31] = 0x8014AE60;
                p.r[6] = p.r[29].wrapping_add(0x00000050);
                p.cycles = cyc; p.pc = 0x8014AAB0; return;
            }
            0x8014AE60 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000B)) as u32;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = p.r[18].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8014AE40 } else { 0x8014AE74 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014AE74 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8014B1A8; return;
            }
            0x8014AE7C => {
                cyc += 21;
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[4] = p.r16(p.r[18].wrapping_add(0x00000002)) as u32;
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[2]);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000012)) as u32;
                p.r[17] = 0x00000000;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[19] = p.r[4] & 0xFFFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8014B1A8; return; }
                cur_pc = 0x8014AED0;
            }
            0x8014AED0 => {
                cyc += 1;
                p.r[16] = p.r[18];
                cur_pc = 0x8014AED4;
            }
            0x8014AED4 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000060));
                                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[31] = 0x8014AEF4;
                p.r[6] = p.r[29].wrapping_add(0x00000050);
                p.cycles = cyc; p.pc = 0x8014AAB0; return;
            }
            0x8014AEF4 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000012)) as u32;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8014AED4 } else { 0x8014AF08 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014AF08 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8014B1A8; return;
            }
            0x8014AF10 => {
                cyc += 24;
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[9] = p.r16(p.r[18].wrapping_add(0x00000002)) as u32;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[7] = p.r[7].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[7]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000001C));
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[5] = p.r[29].wrapping_add(0x00000038);
                p.r[6] = p.r[29].wrapping_add(0x00000050);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[3]);
                p.r[8] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[16] = p.r[18].wrapping_add(0x00000004);
                p.r[4] = p.r[16];
                p.r[19] = p.r[9] & 0xFFFF;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[7]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[3]);
                p.r[2] = p.r[2].wrapping_add(p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[2]);
                p.r[31] = 0x8014AF70;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.cycles = cyc; p.pc = 0x80153FE4; return;
            }
            0x8014AF70 => {
                cyc += 4;
                p.r[4] = p.r[16];
                p.r[16] = p.r[29].wrapping_add(0x00000098);
                p.r[31] = 0x8014AF80;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80140984; return;
            }
            0x8014AF80 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000710));
                p.r[4] = p.r[4] << 5;
                p.r[31] = 0x8014AF94;
                p.r[4] = p.r[2].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = 0x80140410; return;
            }
            0x8014AF94 => {
                cyc += 6;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x0000070C));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000710));
                p.r[4] = p.r[16];
                p.r[5] = p.r[5] << 5;
                p.r[31] = 0x8014AFAC;
                p.r[5] = p.r[2].wrapping_add(p.r[5]);
                p.cycles = cyc; p.pc = 0x80149970; return;
            }
            0x8014AFAC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000026)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[16] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8014B1A8; return; }
                cur_pc = 0x8014AFBC;
            }
            0x8014AFBC => {
                cyc += 1;
                p.r[17] = p.r[18];
                cur_pc = 0x8014AFC0;
            }
            0x8014AFC0 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[5] = p.r32(p.r[28].wrapping_add(0x0000070C));
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[31] = 0x8014AFDC;
                p.r[6] = p.r[29].wrapping_add(0x00000050);
                p.cycles = cyc; p.pc = 0x8014AAB0; return;
            }
            0x8014AFDC => {
                cyc += 5;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000026)) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8014AFC0 } else { 0x8014AFF0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014AFF0 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8014B1A8; return;
            }
            0x8014AFF8 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000048));
                                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000002)) as u32;
                p.r[19] = p.r[2] & 0xFFFF;
                p.cycles = cyc; p.pc = 0x8014B1A8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014b00c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014B00C => {
                cyc += 7;
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000048));
                                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000002)) as u32;
                p.r[3] = p.r8(p.r[18].wrapping_add(0x00000006)) as u32;
                p.r[17] = 0x00000000;
                let b_taken = (p.r[3] as i32) <= 0;
                p.r[19] = p.r[2] & 0xFFFF;
                cur_pc = if b_taken { 0x8014B1A8 } else { 0x8014B028 };
            }
            0x8014B028 => {
                cyc += 1;
                p.r[16] = p.r[18];
                cur_pc = 0x8014B02C;
            }
            0x8014B02C => {
                cyc += 8;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000060));
                                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[31] = 0x8014B04C;
                p.r[6] = p.r[29].wrapping_add(0x00000050);
                p.cycles = cyc; p.pc = 0x8014AAB0; return;
            }
            0x8014B04C => {
                cyc += 5;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000006)) as u32;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8014B02C } else { 0x8014B060 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014B060 => {
                cyc += 2;
                cur_pc = 0x8014B1A8;
            }
            0x8014B068 => {
                cyc += 11;
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[17] = p.r[29].wrapping_add(0x00000050);
                p.r[6] = p.r[17];
                p.r[31] = 0x8014B094;
                p.r[19] = p.r[3] & 0xFFFF;
                p.cycles = cyc; p.pc = 0x8014AAB0; return;
            }
            0x8014B094 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000060));
                                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[31] = 0x8014B0B4;
                p.r[6] = p.r[17];
                p.cycles = cyc; p.pc = 0x8014AAB0; return;
            }
            0x8014B0B4 => {
                cyc += 2;
                cur_pc = 0x8014B1A8;
            }
            0x8014B0BC => {
                cyc += 7;
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                                p.r[6] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[6] as i32) >= 0;
                p.r[19] = 0x00000000;
                cur_pc = if b_taken { 0x8014B10C } else { 0x8014B0D8 };
            }
            0x8014B0D8 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000058));
                let b_taken = (p.r[6] as i32) >= 0;
                p.r[3] = p.r[6];
                cur_pc = if b_taken { 0x8014B0F0 } else { 0x8014B0EC };
            }
            0x8014B0EC => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8014B0F0;
            }
            0x8014B0F0 => {
                cyc += 7;
                p.r[2] = p.r[2] << (p.r[3] & 31);
                p.r[4] = p.r[4] << (p.r[3] & 31);
                p.r[5] = p.r[5] << (p.r[3] & 31);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[5]);
                cur_pc = 0x8014B138;
            }
            0x8014B10C => {
                cyc += 2;
                let b_taken = (p.r[6] as i32) <= 0;
                cur_pc = if b_taken { 0x8014B138 } else { 0x8014B114 };
            }
            0x8014B114 => {
                cyc += 9;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[2] = ((p.r[2] as i32) >> (p.r[6] & 31)) as u32;
                p.r[3] = ((p.r[3] as i32) >> (p.r[6] & 31)) as u32;
                p.r[4] = ((p.r[4] as i32) >> (p.r[6] & 31)) as u32;
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[4]);
                cur_pc = 0x8014B138;
            }
            0x8014B138 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000006)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[16] = 0x00000000;
                cur_pc = if b_taken { 0x8014B1A8 } else { 0x8014B148 };
            }
            0x8014B148 => {
                cyc += 1;
                p.r[17] = p.r[18];
                cur_pc = 0x8014B14C;
            }
            0x8014B14C => {
                cyc += 7;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[7] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[31] = 0x8014B168;
                p.r[6] = p.r[29].wrapping_add(0x00000050);
                p.cycles = cyc; p.pc = 0x8014AAB0; return;
            }
            0x8014B168 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000006)) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8014B14C } else { 0x8014B17C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014B17C => {
                cyc += 2;
                cur_pc = 0x8014B1A8;
            }
            0x8014B184 => {
                cyc += 2;
                p.r[19] = 0x00000000;
                cur_pc = 0x8014B1A8;
            }
            0x8014B18C => {
                cyc += 7;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000048));
                                p.r[5] = p.r8(p.r[2]) as u32;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0F6C;
                p.r[31] = 0x8014B1A8;
                p.r[19] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x8014B1A8 => {
                cyc += 2;
                let b_taken = p.r[19] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8014ACE4; return; }
                cur_pc = 0x8014B1B0;
            }
            0x8014B1B0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000005C));
                                p.r[6] = p.r[2].wrapping_sub(p.r[20]);
                let b_taken = (p.r[6] as i32) >= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x8014B1F8; return; }
                cur_pc = 0x8014B1C4;
            }
            0x8014B1C4 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000058));
                let b_taken = (p.r[6] as i32) >= 0;
                p.r[3] = p.r[6];
                p.cycles = cyc; p.pc = if b_taken { 0x8014B1DC } else { 0x8014B1D8 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014b1d8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014B1D8 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8014B1DC;
            }
            0x8014B1DC => {
                cyc += 7;
                p.r[2] = p.r[2] << (p.r[3] & 31);
                p.r[4] = p.r[4] << (p.r[3] & 31);
                p.r[5] = p.r[5] << (p.r[3] & 31);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[5]);
                cur_pc = 0x8014B234;
            }
            0x8014B1F8 => {
                cyc += 2;
                let b_taken = (p.r[6] as i32) <= 0;
                cur_pc = if b_taken { 0x8014B21C } else { 0x8014B200 };
            }
            0x8014B200 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[2] = ((p.r[2] as i32) >> (p.r[6] & 31)) as u32;
                p.r[3] = ((p.r[3] as i32) >> (p.r[6] & 31)) as u32;
                p.r[4] = ((p.r[4] as i32) >> (p.r[6] & 31)) as u32;
                cur_pc = 0x8014B228;
            }
            0x8014B21C => {
                cyc += 3;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000058));
                cur_pc = 0x8014B228;
            }
            0x8014B228 => {
                cyc += 3;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[4]);
                cur_pc = 0x8014B234;
            }
            0x8014B234 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000048));
                                p.r[2] = p.r8(p.r[2]) as u32;
                p.r[3] = 0x00000005;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                cur_pc = if b_taken { 0x8014B2C8 } else { 0x8014B250 };
            }
            0x8014B250 => {
                cyc += 2;
                let b_taken = (p.r[6] as i32) >= 0;
                cur_pc = if b_taken { 0x8014B28C } else { 0x8014B258 };
            }
            0x8014B258 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000040));
                let b_taken = (p.r[6] as i32) >= 0;
                p.r[3] = p.r[6];
                cur_pc = if b_taken { 0x8014B270 } else { 0x8014B26C };
            }
            0x8014B26C => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8014B270;
            }
            0x8014B270 => {
                cyc += 7;
                p.r[2] = p.r[2] << (p.r[3] & 31);
                p.r[4] = p.r[4] << (p.r[3] & 31);
                p.r[5] = p.r[5] << (p.r[3] & 31);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[5]);
                cur_pc = 0x8014B2B8;
            }
            0x8014B28C => {
                cyc += 2;
                let b_taken = (p.r[6] as i32) <= 0;
                cur_pc = if b_taken { 0x8014B2B8 } else { 0x8014B294 };
            }
            0x8014B294 => {
                cyc += 9;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[2] = ((p.r[2] as i32) >> (p.r[6] & 31)) as u32;
                p.r[3] = ((p.r[3] as i32) >> (p.r[6] & 31)) as u32;
                p.r[4] = ((p.r[4] as i32) >> (p.r[6] & 31)) as u32;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[4]);
                cur_pc = 0x8014B2B8;
            }
            0x8014B2B8 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000710));
                p.r[5] = p.r[29].wrapping_add(0x00000038);
                cur_pc = 0x8014B2D0;
            }
            0x8014B2C8 => {
                cyc += 2;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000710));
                cur_pc = 0x8014B2D0;
            }
            0x8014B2D0 => {
                cyc += 4;
                p.r[6] = p.r[29].wrapping_add(0x00000028);
                p.r[4] = p.r[4] << 5;
                p.r[31] = 0x8014B2E0;
                p.r[4] = p.r[2].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = 0x80153FE4; return;
            }
            0x8014B2E0 => {
                cyc += 5;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[4] = p.r[19];
                let j_tgt = p.r[22];
                p.r[31] = 0x8014B2F4;
                p.r[6] = p.r[29].wrapping_add(0x00000028);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014B2F4 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8014ACE4; return;
            }
            0x8014B2FC => {
                cyc += 11;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000010C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000108));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000104));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000100));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x000000FC));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x000000F8));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x000000F4));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x000000F0));
                p.r[29] = p.r[29].wrapping_add(0x00000110);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014B328 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x801A0000;
                p.r[16] = 0x801A3D64;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                cur_pc = 0x8014B34C;
            }
            0x8014B34C => {
                cyc += 2;
                p.r[31] = 0x8014B354;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x8014952C; return;
            }
            0x8014B354 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x8014B360;
                p.w32(p.r[16], p.r[4]);
                p.cycles = cyc; p.pc = 0x80149444; return;
            }
            0x8014B360 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[16]);
                p.r[16] = p.r[16].wrapping_add(0x00000024);
                p.r[31] = 0x8014B370;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80149604; return;
            }
            0x8014B370 => {
                cyc += 6;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w32(p.r[1].wrapping_add(0x00003D68), 0u32);
                p.r[2] = if (p.r[18] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000024);
                if !b_taken { p.cycles = cyc; p.pc = 0x8014B388; return; }
                cur_pc = 0x8014B34C;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014b388(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014B388 => {
                cyc += 1;
                p.r[2] = 0x00000678;
                cur_pc = 0x8014B38C;
            }
            0x8014B38C => {
                cyc += 6;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x00003E70), 0u32);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFDD8);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8014B38C } else { 0x8014B3A4 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014B3A4 => {
                cyc += 2;
                p.r[31] = 0x8014B3AC;
                p.cycles = cyc; p.pc = 0x8014952C; return;
            }
            0x8014B3AC => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000714), p.r[2]);
                p.r[31] = 0x8014B3B8;
                p.cycles = cyc; p.pc = 0x8014952C; return;
            }
            0x8014B3B8 => {
                cyc += 10;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000714));
                p.w32(p.r[28].wrapping_add(0x00000718), p.r[2]);
                p.w32(p.r[2].wrapping_add(0x00000010), p.r[3]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014B3E0 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                cur_pc = 0x8014B3F8;
            }
            0x8014B3F8 => {
                cyc += 10;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00003D64));
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0x00003D68), 0u32);
                p.r[16] = p.r[16].wrapping_add(0x00000024);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[31] = 0x8014B420;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80149604; return;
            }
            0x8014B420 => {
                cyc += 3;
                p.r[2] = if (p.r[17] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000678;
                cur_pc = if b_taken { 0x8014B3F8 } else { 0x8014B42C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014B42C => {
                cyc += 6;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x00003E70), 0u32);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFDD8);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8014B42C } else { 0x8014B444 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014B444 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014B45C => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8014B46C;
                p.cycles = cyc; p.pc = 0x8014B940; return;
            }
            0x8014B46C => {
                cyc += 2;
                p.r[31] = 0x8014B474;
                p.cycles = cyc; p.pc = 0x8014BF3C; return;
            }
            0x8014B474 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014B484 => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x801A0000;
                p.r[17] = 0x801A3E70;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                cur_pc = 0x8014B4B0;
            }
            0x8014B4B0 => {
                cyc += 6;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003E70));
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[19];
                cur_pc = if b_taken { 0x8014B4D0 } else { 0x8014B4C8 };
            }
            0x8014B4C8 => {
                cyc += 2;
                p.r[31] = 0x8014B4D0;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x8014C19C; return;
            }
            0x8014B4D0 => {
                cyc += 5;
                p.r[17] = p.r[17].wrapping_add(0x00000228);
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000228);
                cur_pc = if b_taken { 0x8014B4B0 } else { 0x8014B4E4 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014B4E4 => {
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
            0x8014B504 => {
                cyc += 18;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF78);
                p.w32(p.r[29].wrapping_add(0x00000074), p.r[21]);
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000098));
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[18]);
                p.r[18] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000078), p.r[22]);
                p.r[22] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000007C), p.r[23]);
                p.r[23] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000080), p.r[30]);
                p.r[30] = p.r[7];
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[19]);
                p.r[19] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000084), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[17]);
                let b_taken = p.r[22] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[16]);
                if b_taken { p.cycles = cyc; p.pc = 0x8014B7A0; return; }
                cur_pc = 0x8014B54C;
            }
            0x8014B54C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x00000014)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[20] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8014B7A0; return; }
                cur_pc = 0x8014B55C;
            }
            0x8014B55C => {
                cyc += 2;
                p.r[31] = 0x8014B564;
                p.cycles = cyc; p.pc = 0x8014B8F8; return;
            }
            0x8014B564 => {
                cyc += 3;
                p.r[16] = p.r[2];
                let b_taken = p.r[16] == 0u32;
                p.r[2] = p.r[20] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x8014B78C; return; }
                cur_pc = 0x8014B570;
            }
            0x8014B570 => {
                cyc += 8;
                p.r[2] = p.r[2].wrapping_add(p.r[22]);
                p.r[17] = p.r32(p.r[2].wrapping_add(0x00000018));
                                p.r[2] = p.r8(p.r[17]) as u32;
                p.r[3] = 0x00000004;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x8014B78C; return; }
                cur_pc = 0x8014B590;
            }
            0x8014B590 => {
                cyc += 8;
                p.w32(p.r[16].wrapping_add(0x00000018), p.r[2]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x0000009C));
                                p.w32(p.r[16].wrapping_add(0x00000020), p.r[8]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000014));
                p.r[31] = 0x8014B5B0;
                p.cycles = cyc; p.pc = 0x801495A8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014b5b0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014B5B0 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[31] = 0x8014B5BC;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80149604; return;
            }
            0x8014B5BC => {
                cyc += 4;
                p.r[4] = p.r[18].wrapping_add(0x00000080);
                p.r[5] = p.r[17].wrapping_add(0x00000004);
                p.r[31] = 0x8014B5CC;
                p.r[6] = p.r[29].wrapping_add(0x00000040);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x8014B5CC => {
                cyc += 26;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000B0), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.w16(p.r[2].wrapping_add(0x000000A0), 0u32 as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.w16(p.r[2].wrapping_add(0x000000A2), 0u32 as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.w16(p.r[2].wrapping_add(0x000000A4), 0u32 as u16);
                p.r[31] = 0x8014B634;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8014B634 => {
                cyc += 3;
                p.r[17] = p.r[2] & 0x3F;
                let b_taken = (p.r[17] as i32) > 0;
                cur_pc = if b_taken { 0x8014B698 } else { 0x8014B640 };
            }
            0x8014B640 => {
                cyc += 22;
                p.r[2] = p.r16(p.r[30]) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.op_mult(p.r[21], p.r[2]);
                p.r[8] = p.lo;
                p.r[2] = ((p.r[8] as i32) >> 12) as u32;
                p.w32(p.r[16], p.r[2]);
                p.r[2] = p.r16(p.r[30].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.op_mult(p.r[21], p.r[2]);
                p.r[8] = p.lo;
                p.r[2] = ((p.r[8] as i32) >> 12) as u32;
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r[21].wrapping_add(0x00000005);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r[17].wrapping_add(0x0000000F);
                cur_pc = 0x8014B75C;
            }
            0x8014B698 => {
                cyc += 20;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r32(p.r[23]);
                p.r[3] = p.r32(p.r[3].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r32(p.r[23].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[3].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r32(p.r[23].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[3].wrapping_add(0x000000B0));
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.r[5] = p.r[29].wrapping_add(0x00000030);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x8014B6E8;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.cycles = cyc; p.pc = 0x8013FE04; return;
            }
            0x8014B6E8 => {
                cyc += 29;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000030));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.op_mult(p.r[21], p.r[2]);
                p.r[8] = p.lo;
                p.r[2] = ((p.r[8] as i32) >> 12) as u32;
                p.w32(p.r[16], p.r[2]);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000034));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.op_mult(p.r[21], p.r[2]);
                p.r[8] = p.lo;
                p.r[2] = ((p.r[8] as i32) >> 12) as u32;
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r[19].wrapping_add(0x00000005);
                p.r[2] = p.r[21].wrapping_add(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[16]);
                                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.w32(p.r[16], p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.r[19] = p.r[19].wrapping_add(0x00000003);
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r[17].wrapping_add(0x0000000F);
                cur_pc = 0x8014B75C;
            }
            0x8014B75C => {
                cyc += 3;
                p.w16(p.r[16].wrapping_add(0x0000000C), p.r[2] as u16);
                p.r[31] = 0x8014B768;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8014B768 => {
                cyc += 5;
                p.r[2] = p.r[2] & 0x3F;
                p.r[2] = p.r[2].wrapping_add(0x0000000A);
                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[31] = 0x8014B77C;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8014B77C => {
                cyc += 4;
                p.r[2] = p.r[2] & 0x3F;
                p.r[2] = p.r[2].wrapping_add(0x0000000A);
                p.w16(p.r[16].wrapping_add(0x00000010), p.r[2] as u16);
                p.w32(p.r[16].wrapping_add(0x0000001C), 0u32);
                cur_pc = 0x8014B78C;
            }
            0x8014B78C => {
                cyc += 5;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x00000014)) as u32;
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.r[2] = if (p.r[20] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8014B55C; return; }
                cur_pc = 0x8014B7A0;
            }
            0x8014B7A0 => {
                cyc += 17;
                p.r[16] = p.r32(p.r[18].wrapping_add(0x00000010));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000714));
                p.r[4] = p.r[18];
                p.r[5] = p.r[30];
                p.w32(p.r[18].wrapping_add(0x00000010), p.r[2]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x0000009C));
                p.r[6] = p.r[29].wrapping_add(0x00000050);
                p.r[7] = 0x00000000;
                p.r[2] = 0x00000001;
                p.w16(p.r[29].wrapping_add(0x00000050), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x00000052), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x00000054), 0u32 as u16);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000001C), 0u32);
                p.r[31] = 0x8014B7E4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[8]);
                p.cycles = cyc; p.pc = 0x8014BAD4; return;
            }
            0x8014B7E4 => {
                cyc += 15;
                p.w32(p.r[18].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[18].wrapping_add(0x00000008), 0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000084));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000080));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000007C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000074));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000070));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000006C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[29] = p.r[29].wrapping_add(0x00000088);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014B820 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[8] = p.r[4];
                let b_taken = p.r[8] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                if b_taken { p.cycles = cyc; p.pc = 0x8014B8E8; return; }
                cur_pc = 0x8014B840;
            }
            0x8014B840 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[8]) as u32;
                p.r[3] = 0x00000004;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x8014B898 } else { 0x8014B854 };
            }
            0x8014B854 => {
                cyc += 17;
                p.r[2] = p.r32(p.r[5]);
                p.r[3] = p.r32(p.r[8].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000718));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000B0), p.r[2]);
                p.cycles = cyc; p.pc = 0x8014B8C0; return;
            }
            0x8014B898 => {
                cyc += 10;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000718));
                p.r[2] = p.r32(p.r[5]);
                                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000004));
                                p.w32(p.r[3].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000008));
                                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.cycles = cyc; p.pc = 0x8014B8C0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014b8c0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014B8C0 => {
                cyc += 10;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000718));
                p.r[5] = p.r[6];
                p.r[6] = p.r[7];
                p.w32(p.r[4].wrapping_add(0x0000011C), p.r[8]);
                p.r[7] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[10]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[11]);
                p.r[31] = 0x8014B8E8;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[12]);
                p.cycles = cyc; p.pc = 0x8014BAD4; return;
            }
            0x8014B8E8 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014B8F8 => {
                cyc += 4;
                p.r[4] = 0x00000000;
                p.r[5] = 0x801A0000;
                p.r[5] = 0x801A3D50;
                p.r[3] = 0x00000000;
                cur_pc = 0x8014B908;
            }
            0x8014B908 => {
                cyc += 6;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003D68));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5];
                cur_pc = if b_taken { 0x8014B938 } else { 0x8014B920 };
            }
            0x8014B920 => {
                cyc += 5;
                p.r[5] = p.r[5].wrapping_add(0x00000024);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000024);
                cur_pc = if b_taken { 0x8014B908 } else { 0x8014B934 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014B934 => {
                cyc += 1;
                p.r[2] = 0x00000000;
                cur_pc = 0x8014B938;
            }
            0x8014B938 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014B940 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                cur_pc = 0x8014B95C;
            }
            0x8014B95C => {
                cyc += 7;
                p.r[2] = 0x801A0000;
                p.r[2] = 0x801A3D50;
                p.r[16] = p.r[17].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000018));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8014BAA8 } else { 0x8014B978 };
            }
            0x8014B978 => {
                cyc += 31;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0x00003D5C)) as u32;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x000000A0)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[4].wrapping_add(0x000000A0), p.r[2] as u16);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0x00003D5E)) as u32;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x000000A2)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[4].wrapping_add(0x000000A2), p.r[2] as u16);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0x00003D60)) as u32;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x000000A4)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[4].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00003D64));
                p.r[4] = p.r[4].wrapping_add(0x000000A0);
                p.r[31] = 0x8014B9F4;
                p.r[5] = p.r[5].wrapping_add(0x00000080);
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x8014B9F4 => {
                cyc += 26;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[16]);
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000B0), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = if (p.r[2] as i32) < 11 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8014BA6C } else { 0x8014BA5C };
            }
            0x8014BA5C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                cur_pc = 0x8014BA6C;
            }
            0x8014BA6C => {
                cyc += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8014BA94 } else { 0x8014BA84 };
            }
            0x8014BA84 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[31] = 0x8014BA90;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80149604; return;
            }
            0x8014BA90 => {
                cyc += 1;
                p.w32(p.r[16].wrapping_add(0x00000018), 0u32);
                cur_pc = 0x8014BA94;
            }
            0x8014BA94 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                cur_pc = 0x8014BAA8;
            }
            0x8014BAA8 => {
                cyc += 4;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000024);
                cur_pc = if b_taken { 0x8014B95C } else { 0x8014BAB8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014BAB8 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014BAD4 => {
                cyc += 20;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[23]);
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[30]);
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.r[22] = p.r[7];
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.r[31] = 0x8014BB24;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x8014BEF4; return;
            }
            0x8014BB24 => {
                cyc += 3;
                p.r[16] = p.r[2];
                let b_taken = p.r[16] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8014BEC0; return; }
                cur_pc = 0x8014BB30;
            }
            0x8014BB30 => {
                cyc += 18;
                p.r[2] = p.r16(p.r[17]) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[18], p.r[2]);
                p.r[8] = p.lo;
                p.r[2] = ((p.r[8] as i32) >> 12) as u32;
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[18], p.r[2]);
                p.r[8] = p.lo;
                p.r[2] = ((p.r[8] as i32) >> 12) as u32;
                p.w32(p.r[16].wrapping_add(0x00000018), p.r[2]);
                p.r[31] = 0x8014BB78;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014bb78(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014BB78 => {
                cyc += 21;
                p.r[2] = p.r[2] & 0x1F;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r16(p.r[17]) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[18], p.r[2]);
                p.r[8] = p.lo;
                p.r[2] = ((p.r[8] as i32) >> 12) as u32;
                p.w32(p.r[16].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[18], p.r[2]);
                p.r[8] = p.lo;
                p.r[2] = ((p.r[8] as i32) >> 12) as u32;
                p.w32(p.r[16].wrapping_add(0x00000024), p.r[2]);
                p.r[31] = 0x8014BBCC;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8014BBCC => {
                cyc += 21;
                p.r[2] = p.r[2] & 0x1F;
                p.r[2] = p.r[2].wrapping_add(0x00000005);
                p.w32(p.r[16].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r16(p.r[17]) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[18], p.r[2]);
                p.r[8] = p.lo;
                p.r[2] = ((p.r[8] as i32) >> 12) as u32;
                p.w32(p.r[16].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[18], p.r[2]);
                p.r[8] = p.lo;
                p.r[2] = ((p.r[8] as i32) >> 12) as u32;
                p.w32(p.r[16].wrapping_add(0x00000030), p.r[2]);
                p.r[31] = 0x8014BC20;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8014BC20 => {
                cyc += 21;
                p.r[2] = p.r[2] & 0xF;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[16].wrapping_add(0x00000034), p.r[2]);
                p.r[2] = p.r16(p.r[17]) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[18], p.r[2]);
                p.r[8] = p.lo;
                p.r[2] = ((p.r[8] as i32) >> 12) as u32;
                p.w32(p.r[16].wrapping_add(0x00000038), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[18], p.r[2]);
                p.r[8] = p.lo;
                p.r[2] = ((p.r[8] as i32) >> 12) as u32;
                p.w32(p.r[16].wrapping_add(0x0000003C), p.r[2]);
                p.r[31] = 0x8014BC74;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8014BC74 => {
                cyc += 5;
                p.r[2] = p.r[2] & 0x1F;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[16].wrapping_add(0x00000040), p.r[2]);
                p.r[31] = 0x8014BC88;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8014BC88 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r[2] & 0x1F;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[3]);
                p.r[31] = 0x8014BCA0;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8014BCA0 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000018));
                p.r[2] = p.r[2] & 0x1F;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000018), p.r[3]);
                p.r[31] = 0x8014BCB8;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8014BCB8 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[2] = p.r[2] & 0x1F;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000020), p.r[3]);
                p.r[31] = 0x8014BCD0;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8014BCD0 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[2] = p.r[2] & 0x1F;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000024), p.r[3]);
                p.r[31] = 0x8014BCE8;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8014BCE8 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.r[2] = p.r[2] & 0x1F;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x0000002C), p.r[3]);
                p.r[31] = 0x8014BD00;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8014BD00 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[2] = p.r[2] & 0x1F;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000030), p.r[3]);
                p.r[31] = 0x8014BD18;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8014BD18 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[2] = p.r[2] & 0x1F;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000038), p.r[3]);
                p.r[31] = 0x8014BD30;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8014BD30 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000003C));
                p.r[5] = 0x00000000;
                p.r[4] = p.r[16];
                p.r[2] = p.r[2] & 0x1F;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x0000003C), p.r[3]);
                cur_pc = 0x8014BD48;
            }
            0x8014BD48 => {
                cyc += 7;
                p.w32(p.r[4].wrapping_add(0x00000044), 0u32);
                p.w32(p.r[4].wrapping_add(0x00000048), 0u32);
                p.w32(p.r[4].wrapping_add(0x0000004C), 0u32);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x0000000C);
                cur_pc = if b_taken { 0x8014BD48 } else { 0x8014BD64 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014BD64 => {
                cyc += 2;
                let b_taken = p.r[21] == 0u32;
                p.r[4] = p.r[21];
                cur_pc = if b_taken { 0x8014BD8C } else { 0x8014BD6C };
            }
            0x8014BD6C => {
                cyc += 6;
                p.w32(p.r[16].wrapping_add(0x00000008), 0u32);
                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[23]);
                p.w32(p.r[28].wrapping_add(0x0000071C), p.r[16]);
                p.w32(p.r[16].wrapping_add(0x00000004), 0u32);
                p.r[31] = 0x8014BD84;
                p.cycles = cyc; p.pc = 0x801514B8; return;
            }
            0x8014BD84 => {
                cyc += 2;
                p.r[2] = 0x00000001;
                p.w32(p.r[16], p.r[2]);
                cur_pc = 0x8014BD8C;
            }
            0x8014BD8C => {
                cyc += 8;
                p.w16(p.r[16].wrapping_add(0x000000B8), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x000000BA), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x000000BC), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x000000B0), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x000000B2), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x000000B4), 0u32 as u16);
                let b_taken = p.r[20] == 0u32;
                cur_pc = if b_taken { 0x8014BDD8 } else { 0x8014BDAC };
            }
            0x8014BDAC => {
                cyc += 11;
                p.r[2] = p.r32(p.r[20]);
                                p.w32(p.r[16].wrapping_add(0x000000A4), p.r[2]);
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000004));
                                p.w32(p.r[16].wrapping_add(0x000000A8), p.r[2]);
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000008));
                                p.w32(p.r[16].wrapping_add(0x000000AC), p.r[2]);
                cur_pc = 0x8014BDE4;
            }
            0x8014BDD8 => {
                cyc += 3;
                p.w32(p.r[16].wrapping_add(0x000000A4), 0u32);
                p.w32(p.r[16].wrapping_add(0x000000A8), 0u32);
                p.w32(p.r[16].wrapping_add(0x000000AC), 0u32);
                cur_pc = 0x8014BDE4;
            }
            0x8014BDE4 => {
                cyc += 2;
                let b_taken = p.r[30] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8014BE7C; return; }
                cur_pc = 0x8014BDEC;
            }
            0x8014BDEC => {
                cyc += 2;
                p.r[31] = 0x8014BDF4;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8014BDF4 => {
                cyc += 3;
                p.r[3] = p.r[2] & 0x3;
                let b_taken = p.r[3] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8014BE14; return; }
                cur_pc = 0x8014BE00;
            }
            0x8014BE00 => {
                cyc += 2;
                p.r[31] = 0x8014BE08;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8014BE08 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1F;
                p.r[2] = p.r[2].wrapping_add(0x0000001E);
                p.cycles = cyc; p.pc = 0x8014BE78; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014be14(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014BE14 => {
                cyc += 3;
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0x00000002;
                cur_pc = if b_taken { 0x8014BE3C } else { 0x8014BE20 };
            }
            0x8014BE20 => {
                cyc += 2;
                p.r[31] = 0x8014BE28;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8014BE28 => {
                cyc += 5;
                p.r[2] = p.r[2] & 0x1F;
                p.r[2] = p.r[2].wrapping_add(0x0000001E);
                p.w16(p.r[16].wrapping_add(0x000000B0), p.r[2] as u16);
                cur_pc = 0x8014BE7C;
            }
            0x8014BE3C => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0x00000003;
                cur_pc = if b_taken { 0x8014BE60 } else { 0x8014BE44 };
            }
            0x8014BE44 => {
                cyc += 2;
                p.r[31] = 0x8014BE4C;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8014BE4C => {
                cyc += 5;
                p.r[2] = p.r[2] & 0x1F;
                p.r[2] = p.r[2].wrapping_add(0x0000001E);
                p.w16(p.r[16].wrapping_add(0x000000B4), p.r[2] as u16);
                cur_pc = 0x8014BE7C;
            }
            0x8014BE60 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x8014BE7C } else { 0x8014BE68 };
            }
            0x8014BE68 => {
                cyc += 2;
                p.r[31] = 0x8014BE70;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8014BE70 => {
                cyc += 2;
                p.r[2] = p.r[2] & 0x3F;
                p.r[2] = p.r[2].wrapping_add(0x00000002);
                cur_pc = 0x8014BE78;
            }
            0x8014BE78 => {
                cyc += 1;
                p.w16(p.r[16].wrapping_add(0x000000B2), p.r[2] as u16);
                cur_pc = 0x8014BE7C;
            }
            0x8014BE7C => {
                cyc += 2;
                let b_taken = p.r[19] == 0u32;
                cur_pc = if b_taken { 0x8014BEB0 } else { 0x8014BE84 };
            }
            0x8014BE84 => {
                cyc += 11;
                p.r[2] = p.r16(p.r[19]) as u32;
                                p.w16(p.r[16].wrapping_add(0x000000C0), p.r[2] as u16);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000002)) as u32;
                                p.w16(p.r[16].wrapping_add(0x000000C2), p.r[2] as u16);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000004)) as u32;
                                p.w16(p.r[16].wrapping_add(0x000000C4), p.r[2] as u16);
                cur_pc = 0x8014BEBC;
            }
            0x8014BEB0 => {
                cyc += 3;
                p.w16(p.r[16].wrapping_add(0x000000C0), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x000000C2), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x000000C4), 0u32 as u16);
                cur_pc = 0x8014BEBC;
            }
            0x8014BEBC => {
                cyc += 1;
                p.w32(p.r[16].wrapping_add(0x00000010), p.r[22]);
                cur_pc = 0x8014BEC0;
            }
            0x8014BEC0 => {
                cyc += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014BEF4 => {
                cyc += 4;
                p.r[4] = 0x00000000;
                p.r[5] = 0x801A0000;
                p.r[5] = 0x801A3E70;
                p.r[3] = 0x00000000;
                cur_pc = 0x8014BF04;
            }
            0x8014BF04 => {
                cyc += 6;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003E70));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5];
                cur_pc = if b_taken { 0x8014BF34 } else { 0x8014BF1C };
            }
            0x8014BF1C => {
                cyc += 5;
                p.r[5] = p.r[5].wrapping_add(0x00000228);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000228);
                cur_pc = if b_taken { 0x8014BF04 } else { 0x8014BF30 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014BF30 => {
                cyc += 1;
                p.r[2] = 0x00000000;
                cur_pc = 0x8014BF34;
            }
            0x8014BF34 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014BF3C => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                cur_pc = 0x8014BF60;
            }
            0x8014BF60 => {
                cyc += 7;
                p.r[2] = 0x801A0000;
                p.r[2] = 0x801A3E70;
                p.r[17] = p.r[19].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[17]);
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8014C168; return; }
                cur_pc = 0x8014BF7C;
            }
            0x8014BF7C => {
                cyc += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[18] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8014C030; return; }
                cur_pc = 0x8014BF94;
            }
            0x8014BF94 => {
                cyc += 1;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8014BF98; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014bf98(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014BF98 => {
                cyc += 18;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000044));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000A4));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x00000044), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000048));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000004C));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000AC));
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x0000004C), p.r[2]);
                p.r[2] = if (p.r[18] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x0000000C);
                cur_pc = if b_taken { 0x8014BF98 } else { 0x8014BFE0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014BFE0 => {
                cyc += 18;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000000B8)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x000000C0)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[17].wrapping_add(0x000000B8), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000000BA)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x000000C2)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[17].wrapping_add(0x000000BA), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000000BC)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x000000C4)) as u32;
                p.r[4] = p.r[17].wrapping_add(0x000000B8);
                p.r[5] = p.r[17].wrapping_add(0x000000C8);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[17].wrapping_add(0x000000BC), p.r[2] as u16);
                p.r[31] = 0x8014C028;
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

