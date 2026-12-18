// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc >= 0x800CE008 && v_pc <= 0x800CE190 { f_800ce008(p); return; }
    if v_pc >= 0x800CE1A8 && v_pc <= 0x800CE308 { f_800ce1a8(p); return; }
    if v_pc >= 0x800CE314 && v_pc <= 0x800CE4E0 { f_800ce314(p); return; }
    if v_pc >= 0x800CE4EC && v_pc <= 0x800CE65C { f_800ce4ec(p); return; }
    if v_pc >= 0x800CE670 && v_pc <= 0x800CE790 { f_800ce670(p); return; }
    if v_pc >= 0x800CE798 && v_pc <= 0x800CE8D4 { f_800ce798(p); return; }
    p.on_uncompiled();
}

pub fn f_800ce008(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800CE008 => {
                cyc += 1;
                p.r[3] = p.r[2];
                cur_pc = 0x800CE00C;
            }
            0x800CE00C => {
                cyc += 4;
                p.r[15] = ((p.r[3] as i32) >> (p.r[18] & 31)) as u32;
                p.r[21] = if (p.r[15] as i32) < 1024 { 1 } else { 0 };
                let b_taken = p.r[21] != 0u32;
                p.r[21] = if (p.r[15] as i32) < 4096 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800CE058 } else { 0x800CE01C };
            }
            0x800CE01C => {
                cyc += 2;
                let b_taken = p.r[21] == 0u32;
                p.r[21] = p.r[15].wrapping_add(0xFFFFFC00);
                cur_pc = if b_taken { 0x800CE030 } else { 0x800CE024 };
            }
            0x800CE024 => {
                cyc += 3;
                p.r[15] = ((p.r[21] as i32) >> 2) as u32;
                p.r[15] = p.r[15].wrapping_add(0x00000400);
                cur_pc = 0x800CE07C;
            }
            0x800CE030 => {
                cyc += 3;
                p.r[21] = if (p.r[15] as i32) < 16384 { 1 } else { 0 };
                let b_taken = p.r[21] == 0u32;
                p.r[21] = p.r[15].wrapping_add(0xFFFFF000);
                cur_pc = if b_taken { 0x800CE048 } else { 0x800CE03C };
            }
            0x800CE03C => {
                cyc += 3;
                p.r[15] = ((p.r[21] as i32) >> 3) as u32;
                p.r[15] = p.r[15].wrapping_add(0x00000700);
                cur_pc = 0x800CE07C;
            }
            0x800CE048 => {
                cyc += 4;
                p.r[21] = p.r[15].wrapping_add(0xFFFFC000);
                p.r[15] = ((p.r[21] as i32) >> 5) as u32;
                p.r[15] = p.r[15].wrapping_add(0x00000D00);
                cur_pc = 0x800CE07C;
            }
            0x800CE058 => {
                cyc += 2;
                let b_taken = (p.r[15] as i32) <= 0;
                p.r[21] = p.r16(p.r[9].wrapping_add(0x0000000C)) as u32;
                cur_pc = if b_taken { 0x800CE07C } else { 0x800CE060 };
            }
            0x800CE060 => {
                cyc += 6;
                                p.r[21] = p.r[21] << 19;
                p.r[21] = ((p.r[21] as i32) >> 26) as u32;
                p.r[15] = p.r[15].wrapping_add(p.r[21]);
                let b_taken = (p.r[15] as i32) > 0;
                cur_pc = if b_taken { 0x800CE07C } else { 0x800CE078 };
            }
            0x800CE078 => {
                cyc += 1;
                p.r[15] = 0x00000001;
                cur_pc = 0x800CE07C;
            }
            0x800CE07C => {
                cyc += 2;
                p.r[17] = p.r[15].wrapping_add(0xFFFFFFFF);
                p.cycles = cyc; p.pc = 0x800CE5B4; return;
            }
            0x800CE084 => {
                cyc += 3;
                p.r[17] = 0x00000004;
                let b_taken = p.r[17] != p.r[19];
                p.r[17] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800CE210; return; }
                cur_pc = 0x800CE090;
            }
            0x800CE090 => {
                cyc += 26;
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
                let v_c2 = p.r32(p.r[20]); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[20].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                let v_c2 = p.r32(p.r[17]); p.gte.write_data(2, v_c2);
                let v_c2 = p.r32(p.r[17].wrapping_add(0x00000004)); p.gte.write_data(3, v_c2);
                let v_c2 = p.r32(p.r[18]); p.gte.write_data(4, v_c2);
                let v_c2 = p.r32(p.r[18].wrapping_add(0x00000004)); p.gte.write_data(5, v_c2);
                p.gte.execute(0x4A280030);
                let b_taken = p.r[22] != 0u32;
                cur_pc = if b_taken { 0x800CE124 } else { 0x800CE0F8 };
            }
            0x800CE0F8 => {
                cyc += 5;
                p.gte.execute(0x4B400006);
                p.r[23] = p.gte.read_data(24);
                p.r[2] = p.r32(p.r[8].wrapping_add(0x00000088));
                let b_taken = (p.r[23] as i32) < 0;
                cur_pc = if b_taken { 0x800CE11C } else { 0x800CE10C };
            }
            0x800CE10C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800CE124 } else { 0x800CE114 };
            }
            0x800CE114 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800CE8B8; return;
            }
            0x800CE11C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800CE8B8; return; }
                cur_pc = 0x800CE124;
            }
            0x800CE124 => {
                cyc += 18;
                let v_c2 = p.gte.read_data(12); p.w32(p.r[11], v_c2);
                p.r[23] = p.r[11].wrapping_add(p.r[12]);
                let v_c2 = p.gte.read_data(13); p.w32(p.r[23], v_c2);
                p.r[23] = p.r[23].wrapping_add(p.r[12]);
                let v_c2 = p.gte.read_data(14); p.w32(p.r[23], v_c2);
                let v_c2 = p.r32(p.r[21]); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[21].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                                p.gte.execute(0x4A180001);
                p.r[23] = p.r[23].wrapping_add(p.r[12]);
                let v_c2 = p.gte.read_data(14); p.w32(p.r[23], v_c2);
                p.r[20] = p.gte.read_data(16);
                p.r[21] = p.gte.read_data(17);
                p.r[22] = p.gte.read_data(18);
                p.r[23] = p.gte.read_data(19);
                p.r[3] = if (p.r[20] as i32) < (p.r[21] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.r[2] = p.r[21];
                cur_pc = if b_taken { 0x800CE170 } else { 0x800CE16C };
            }
            0x800CE16C => {
                cyc += 1;
                p.r[2] = p.r[20];
                cur_pc = 0x800CE170;
            }
            0x800CE170 => {
                cyc += 3;
                p.r[3] = if (p.r[2] as i32) < (p.r[22] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.r[24] = p.r[22];
                cur_pc = if b_taken { 0x800CE180 } else { 0x800CE17C };
            }
            0x800CE17C => {
                cyc += 1;
                p.r[24] = p.r[2];
                cur_pc = 0x800CE180;
            }
            0x800CE180 => {
                cyc += 3;
                p.r[3] = if (p.r[24] as i32) < (p.r[23] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.r[2] = p.r[23];
                cur_pc = if b_taken { 0x800CE190 } else { 0x800CE18C };
            }
            0x800CE18C => {
                cyc += 1;
                p.r[2] = p.r[24];
                cur_pc = 0x800CE190;
            }
            0x800CE190 => {
                cyc += 6;
                p.r[20] = p.r32(p.r[5].wrapping_add(0x00000010));
                                p.r[15] = ((p.r[2] as i32) >> (p.r[20] & 31)) as u32;
                p.r[21] = if (p.r[15] as i32) < 1024 { 1 } else { 0 };
                let b_taken = p.r[21] != 0u32;
                p.r[21] = if (p.r[15] as i32) < 4096 { 1 } else { 0 };
                p.cycles = cyc; p.pc = if b_taken { 0x800CE1E4 } else { 0x800CE1A8 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ce1a8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800CE1A8 => {
                cyc += 2;
                let b_taken = p.r[21] == 0u32;
                p.r[21] = p.r[15].wrapping_add(0xFFFFFC00);
                cur_pc = if b_taken { 0x800CE1BC } else { 0x800CE1B0 };
            }
            0x800CE1B0 => {
                cyc += 3;
                p.r[15] = ((p.r[21] as i32) >> 2) as u32;
                p.r[15] = p.r[15].wrapping_add(0x00000400);
                cur_pc = 0x800CE208;
            }
            0x800CE1BC => {
                cyc += 3;
                p.r[21] = if (p.r[15] as i32) < 16384 { 1 } else { 0 };
                let b_taken = p.r[21] == 0u32;
                p.r[21] = p.r[15].wrapping_add(0xFFFFF000);
                cur_pc = if b_taken { 0x800CE1D4 } else { 0x800CE1C8 };
            }
            0x800CE1C8 => {
                cyc += 3;
                p.r[15] = ((p.r[21] as i32) >> 3) as u32;
                p.r[15] = p.r[15].wrapping_add(0x00000700);
                cur_pc = 0x800CE208;
            }
            0x800CE1D4 => {
                cyc += 4;
                p.r[21] = p.r[15].wrapping_add(0xFFFFC000);
                p.r[15] = ((p.r[21] as i32) >> 5) as u32;
                p.r[15] = p.r[15].wrapping_add(0x00000D00);
                cur_pc = 0x800CE208;
            }
            0x800CE1E4 => {
                cyc += 2;
                let b_taken = (p.r[15] as i32) <= 0;
                p.r[21] = p.r16(p.r[9].wrapping_add(0x0000000C)) as u32;
                cur_pc = if b_taken { 0x800CE208 } else { 0x800CE1EC };
            }
            0x800CE1EC => {
                cyc += 6;
                                p.r[21] = p.r[21] << 19;
                p.r[21] = ((p.r[21] as i32) >> 26) as u32;
                p.r[15] = p.r[15].wrapping_add(p.r[21]);
                let b_taken = (p.r[15] as i32) > 0;
                cur_pc = if b_taken { 0x800CE208 } else { 0x800CE204 };
            }
            0x800CE204 => {
                cyc += 1;
                p.r[15] = 0x00000001;
                cur_pc = 0x800CE208;
            }
            0x800CE208 => {
                cyc += 2;
                p.r[17] = p.r[15].wrapping_add(0xFFFFFFFF);
                p.cycles = cyc; p.pc = 0x800CE5B4; return;
            }
            0x800CE210 => {
                cyc += 2;
                let b_taken = p.r[17] != p.r[19];
                p.r[17] = (p.r16(p.r[9].wrapping_add(0x00000004)) as i16 as i32) as u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800CE43C; return; }
                cur_pc = 0x800CE218;
            }
            0x800CE218 => {
                cyc += 27;
                p.r[18] = p.gte.read_ctrl(26);
                p.r[17] = p.r[17] << 3;
                p.r[17] = p.r[17].wrapping_add(p.r[13]);
                p.r[19] = (p.r16(p.r[9].wrapping_add(0x00000008)) as i16 as i32) as u32;
                p.r[20] = p.r32(p.r[17]);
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
                p.r[23] = p.r[19];
                cur_pc = if b_taken { 0x800CE288 } else { 0x800CE284 };
            }
            0x800CE284 => {
                cyc += 1;
                p.r[23] = p.r[17];
                cur_pc = 0x800CE288;
            }
            0x800CE288 => {
                cyc += 3;
                p.r[22] = if (p.r[23] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                let b_taken = p.r[22] != 0u32;
                p.r[20] = p.r[19];
                cur_pc = if b_taken { 0x800CE298 } else { 0x800CE294 };
            }
            0x800CE294 => {
                cyc += 1;
                p.r[20] = p.r[23];
                cur_pc = 0x800CE298;
            }
            0x800CE298 => {
                cyc += 4;
                p.r[15] = ((p.r[20] as i32) >> (p.r[2] & 31)) as u32;
                p.r[20] = if (p.r[15] as i32) < 1024 { 1 } else { 0 };
                let b_taken = p.r[20] != 0u32;
                p.r[20] = if (p.r[15] as i32) < 4096 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800CE2E4 } else { 0x800CE2A8 };
            }
            0x800CE2A8 => {
                cyc += 2;
                let b_taken = p.r[20] == 0u32;
                p.r[20] = p.r[15].wrapping_add(0xFFFFFC00);
                cur_pc = if b_taken { 0x800CE2BC } else { 0x800CE2B0 };
            }
            0x800CE2B0 => {
                cyc += 3;
                p.r[15] = ((p.r[20] as i32) >> 2) as u32;
                p.r[15] = p.r[15].wrapping_add(0x00000400);
                cur_pc = 0x800CE308;
            }
            0x800CE2BC => {
                cyc += 3;
                p.r[20] = if (p.r[15] as i32) < 16384 { 1 } else { 0 };
                let b_taken = p.r[20] == 0u32;
                p.r[20] = p.r[15].wrapping_add(0xFFFFF000);
                cur_pc = if b_taken { 0x800CE2D4 } else { 0x800CE2C8 };
            }
            0x800CE2C8 => {
                cyc += 3;
                p.r[15] = ((p.r[20] as i32) >> 3) as u32;
                p.r[15] = p.r[15].wrapping_add(0x00000700);
                cur_pc = 0x800CE308;
            }
            0x800CE2D4 => {
                cyc += 4;
                p.r[20] = p.r[15].wrapping_add(0xFFFFC000);
                p.r[15] = ((p.r[20] as i32) >> 5) as u32;
                p.r[15] = p.r[15].wrapping_add(0x00000D00);
                cur_pc = 0x800CE308;
            }
            0x800CE2E4 => {
                cyc += 2;
                let b_taken = (p.r[15] as i32) <= 0;
                p.r[20] = p.r16(p.r[9].wrapping_add(0x0000000C)) as u32;
                cur_pc = if b_taken { 0x800CE308 } else { 0x800CE2EC };
            }
            0x800CE2EC => {
                cyc += 6;
                                p.r[20] = p.r[20] << 19;
                p.r[20] = ((p.r[20] as i32) >> 26) as u32;
                p.r[15] = p.r[15].wrapping_add(p.r[20]);
                let b_taken = (p.r[15] as i32) > 0;
                cur_pc = if b_taken { 0x800CE308 } else { 0x800CE304 };
            }
            0x800CE304 => {
                cyc += 1;
                p.r[15] = 0x00000001;
                cur_pc = 0x800CE308;
            }
            0x800CE308 => {
                cyc += 3;
                p.r[20] = p.r[15].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[20] as i32) <= 0;
                p.cycles = cyc; p.pc = if b_taken { 0x800CE8B8 } else { 0x800CE314 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ce314(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800CE314 => {
                cyc += 3;
                p.r[20] = if (p.r[20] as i32) < 4095 { 1 } else { 0 };
                let b_taken = p.r[20] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800CE8B8; return; }
                cur_pc = 0x800CE320;
            }
            0x800CE320 => {
                cyc += 14;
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
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x800CE358 => {
                cyc += 7;
                p.r[3] = (p.r16(p.r[9].wrapping_add(0x00000006)) as i16 as i32) as u32;
                p.r[4] = p.r[2];
                p.r[24] = p.r[2];
                p.op_mult(p.r[3], p.r[18]);
                p.r[16] = p.lo;
                p.r[31] = 0x800CE374;
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x800CE374 => {
                cyc += 6;
                p.r[18] = p.r[2];
                p.op_div(p.r[16], p.r[17]);
                p.r[4] = p.r[24];
                p.r[17] = p.lo;
                let b_taken = (p.r[17] as i32) > 0;
                p.r[3] = p.r[3].wrapping_add(p.r[3]);
                cur_pc = if b_taken { 0x800CE390 } else { 0x800CE38C };
            }
            0x800CE38C => {
                cyc += 1;
                p.r[17] = 0x00000001;
                cur_pc = 0x800CE390;
            }
            0x800CE390 => {
                cyc += 3;
                p.r[21] = if (p.r[17] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[21] != 0u32;
                cur_pc = if b_taken { 0x800CE3A0 } else { 0x800CE39C };
            }
            0x800CE39C => {
                cyc += 1;
                p.r[17] = p.r[3];
                cur_pc = 0x800CE3A0;
            }
            0x800CE3A0 => {
                cyc += 2;
                p.r[31] = 0x800CE3A8;
                p.cycles = cyc; p.pc = 0x8013F33C; return;
            }
            0x800CE3A8 => {
                cyc += 4;
                p.op_mult(p.r[17], p.r[18]);
                p.r[21] = p.lo;
                let b_taken = (p.r[21] as i32) >= 0;
                cur_pc = if b_taken { 0x800CE3BC } else { 0x800CE3B8 };
            }
            0x800CE3B8 => {
                cyc += 1;
                p.r[21] = p.r[21].wrapping_add(0x00000FFF);
                cur_pc = 0x800CE3BC;
            }
            0x800CE3BC => {
                cyc += 5;
                p.r[21] = ((p.r[21] as i32) >> 12) as u32;
                p.op_mult(p.r[17], p.r[2]);
                p.r[2] = p.lo;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800CE3D4 } else { 0x800CE3D0 };
            }
            0x800CE3D0 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                cur_pc = 0x800CE3D4;
            }
            0x800CE3D4 => {
                cyc += 26;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.r[17] = p.r[20].wrapping_add(p.r[21]);
                p.w16(p.r[11], p.r[17] as u16);
                p.r[17] = p.r[23].wrapping_sub(p.r[2]);
                p.w16(p.r[11].wrapping_add(0x00000002), p.r[17] as u16);
                p.r[18] = p.r[11].wrapping_add(p.r[12]);
                p.r[17] = p.r[20].wrapping_sub(p.r[21]);
                p.w16(p.r[18], p.r[17] as u16);
                p.r[17] = p.r[23].wrapping_add(p.r[2]);
                p.w16(p.r[18].wrapping_add(0x00000002), p.r[17] as u16);
                p.r[18] = p.r[18].wrapping_add(p.r[12]);
                p.r[17] = p.r[22].wrapping_add(p.r[21]);
                p.w16(p.r[18], p.r[17] as u16);
                p.r[17] = p.r[19].wrapping_sub(p.r[2]);
                p.w16(p.r[18].wrapping_add(0x00000002), p.r[17] as u16);
                p.r[18] = p.r[18].wrapping_add(p.r[12]);
                p.r[17] = p.r[22].wrapping_sub(p.r[21]);
                p.w16(p.r[18], p.r[17] as u16);
                p.r[17] = p.r[19].wrapping_add(p.r[2]);
                p.w16(p.r[18].wrapping_add(0x00000002), p.r[17] as u16);
                p.r[4] = p.r32(p.r[8].wrapping_add(0x0000008C));
                p.r[5] = p.r32(p.r[8].wrapping_add(0x00000090));
                p.r[6] = p.r32(p.r[8].wrapping_add(0x00000094));
                p.r[7] = p.r32(p.r[8].wrapping_add(0x00000098));
                p.r[16] = p.r32(p.r[8].wrapping_add(0x0000009C));
                p.cycles = cyc; p.pc = 0x800CE5C4; return;
            }
            0x800CE43C => {
                cyc += 11;
                p.r[18] = p.gte.read_ctrl(26);
                p.r[17] = p.r[17] << 3;
                p.r[17] = p.r[17].wrapping_add(p.r[13]);
                let v_c2 = p.r32(p.r[17]); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[17].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                                p.gte.execute(0x4A180001);
                p.r[19] = p.gte.read_data(19);
                                let b_taken = p.r[19] == 0u32;
                let v_c2 = p.gte.read_data(14); p.w32(p.r[8].wrapping_add(0x00000054), v_c2);
                if b_taken { p.cycles = cyc; p.pc = 0x800CE8B8; return; }
                cur_pc = 0x800CE468;
            }
            0x800CE468 => {
                cyc += 6;
                p.r[20] = p.r32(p.r[5].wrapping_add(0x00000010));
                                p.r[15] = ((p.r[19] as i32) >> (p.r[20] & 31)) as u32;
                p.r[21] = if (p.r[15] as i32) < 1024 { 1 } else { 0 };
                let b_taken = p.r[21] != 0u32;
                p.r[21] = if (p.r[15] as i32) < 4096 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800CE4BC } else { 0x800CE480 };
            }
            0x800CE480 => {
                cyc += 2;
                let b_taken = p.r[21] == 0u32;
                p.r[21] = p.r[15].wrapping_add(0xFFFFFC00);
                cur_pc = if b_taken { 0x800CE494 } else { 0x800CE488 };
            }
            0x800CE488 => {
                cyc += 3;
                p.r[15] = ((p.r[21] as i32) >> 2) as u32;
                p.r[15] = p.r[15].wrapping_add(0x00000400);
                cur_pc = 0x800CE4E0;
            }
            0x800CE494 => {
                cyc += 3;
                p.r[21] = if (p.r[15] as i32) < 16384 { 1 } else { 0 };
                let b_taken = p.r[21] == 0u32;
                p.r[21] = p.r[15].wrapping_add(0xFFFFF000);
                cur_pc = if b_taken { 0x800CE4AC } else { 0x800CE4A0 };
            }
            0x800CE4A0 => {
                cyc += 3;
                p.r[15] = ((p.r[21] as i32) >> 3) as u32;
                p.r[15] = p.r[15].wrapping_add(0x00000700);
                cur_pc = 0x800CE4E0;
            }
            0x800CE4AC => {
                cyc += 4;
                p.r[21] = p.r[15].wrapping_add(0xFFFFC000);
                p.r[15] = ((p.r[21] as i32) >> 5) as u32;
                p.r[15] = p.r[15].wrapping_add(0x00000D00);
                cur_pc = 0x800CE4E0;
            }
            0x800CE4BC => {
                cyc += 2;
                let b_taken = (p.r[15] as i32) <= 0;
                p.r[21] = p.r16(p.r[9].wrapping_add(0x0000000C)) as u32;
                cur_pc = if b_taken { 0x800CE4E0 } else { 0x800CE4C4 };
            }
            0x800CE4C4 => {
                cyc += 6;
                                p.r[21] = p.r[21] << 19;
                p.r[21] = ((p.r[21] as i32) >> 26) as u32;
                p.r[15] = p.r[15].wrapping_add(p.r[21]);
                let b_taken = (p.r[15] as i32) > 0;
                cur_pc = if b_taken { 0x800CE4E0 } else { 0x800CE4DC };
            }
            0x800CE4DC => {
                cyc += 1;
                p.r[15] = 0x00000001;
                cur_pc = 0x800CE4E0;
            }
            0x800CE4E0 => {
                cyc += 3;
                p.r[20] = p.r[15].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[20] as i32) <= 0;
                p.cycles = cyc; p.pc = if b_taken { 0x800CE8B8 } else { 0x800CE4EC }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ce4ec(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800CE4EC => {
                cyc += 3;
                p.r[20] = if (p.r[20] as i32) < 4095 { 1 } else { 0 };
                let b_taken = p.r[20] == 0u32;
                p.r[20] = (p.r16(p.r[9].wrapping_add(0x00000006)) as i16 as i32) as u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800CE8B8; return; }
                cur_pc = 0x800CE4F8;
            }
            0x800CE4F8 => {
                cyc += 17;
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
                cur_pc = if b_taken { 0x800CE540 } else { 0x800CE53C };
            }
            0x800CE53C => {
                cyc += 1;
                p.r[22] = 0x00000001;
                cur_pc = 0x800CE540;
            }
            0x800CE540 => {
                cyc += 2;
                let b_taken = p.r[20] != 0u32;
                cur_pc = if b_taken { 0x800CE54C } else { 0x800CE548 };
            }
            0x800CE548 => {
                cyc += 1;
                p.r[22] = 0x000001F4;
                cur_pc = 0x800CE54C;
            }
            0x800CE54C => {
                cyc += 2;
                let b_taken = (p.r[23] as i32) > 0;
                p.r[20] = if (p.r[23] as i32) < 501 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800CE558 } else { 0x800CE554 };
            }
            0x800CE554 => {
                cyc += 1;
                p.r[23] = 0x00000001;
                cur_pc = 0x800CE558;
            }
            0x800CE558 => {
                cyc += 2;
                let b_taken = p.r[20] != 0u32;
                cur_pc = if b_taken { 0x800CE564 } else { 0x800CE560 };
            }
            0x800CE560 => {
                cyc += 1;
                p.r[23] = 0x000001F4;
                cur_pc = 0x800CE564;
            }
            0x800CE564 => {
                cyc += 20;
                p.r[17] = p.r16(p.r[8].wrapping_add(0x00000054)) as u32;
                p.r[18] = p.r16(p.r[8].wrapping_add(0x00000056)) as u32;
                p.r[19] = p.r[17].wrapping_sub(p.r[22]);
                p.w16(p.r[11], p.r[19] as u16);
                p.r[20] = p.r[18].wrapping_sub(p.r[23]);
                p.w16(p.r[11].wrapping_add(0x00000002), p.r[20] as u16);
                p.r[22] = p.r[22] << 1;
                p.r[23] = p.r[23] << 1;
                p.r[17] = p.r[19].wrapping_add(p.r[22]);
                p.r[2] = p.r[11].wrapping_add(p.r[12]);
                p.w16(p.r[2], p.r[17] as u16);
                p.w16(p.r[2].wrapping_add(0x00000002), p.r[20] as u16);
                p.r[2] = p.r[2].wrapping_add(p.r[12]);
                p.r[18] = p.r[20].wrapping_add(p.r[23]);
                p.w16(p.r[2], p.r[19] as u16);
                p.w16(p.r[2].wrapping_add(0x00000002), p.r[18] as u16);
                p.r[2] = p.r[2].wrapping_add(p.r[12]);
                p.w16(p.r[2], p.r[17] as u16);
                p.w16(p.r[2].wrapping_add(0x00000002), p.r[18] as u16);
                cur_pc = 0x800CE5C4;
            }
            0x800CE5B4 => {
                cyc += 2;
                let b_taken = (p.r[17] as i32) < 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800CE8B8; return; }
                cur_pc = 0x800CE5BC;
            }
            0x800CE5BC => {
                cyc += 3;
                p.r[17] = if (p.r[17] as i32) < 4095 { 1 } else { 0 };
                let b_taken = p.r[17] == 0u32;
                p.r[17] = p.r8(p.r[9].wrapping_add(0x00000001)) as u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800CE8B8; return; }
                cur_pc = 0x800CE5C8;
            }
            0x800CE5C4 => {
                cyc += 1;
                p.r[17] = p.r8(p.r[9].wrapping_add(0x00000001)) as u32;
                cur_pc = 0x800CE5C8;
            }
            0x800CE5C8 => {
                cyc += 6;
                p.r[18] = p.r[16] >> 19;
                p.r[18] = p.r[18] & 0x7;
                p.r[19] = p.r[9].wrapping_add(0x00000010);
                p.r[20] = p.r[10].wrapping_add(0x00000004);
                let b_taken = p.r[18] == 0u32;
                p.r[2] = p.r[16] >> 24;
                cur_pc = if b_taken { 0x800CE65C } else { 0x800CE5E0 };
            }
            0x800CE5E0 => {
                cyc += 6;
                p.r[2] = p.r[2] & 0xF;
                p.r[2] = p.r[2] << 2;
                p.r[21] = p.r[2].wrapping_add(p.r[19]);
                p.r[22] = 0x00000001;
                let b_taken = p.r[22] != p.r[18];
                p.r[23] = 0x00000001;
                cur_pc = if b_taken { 0x800CE5FC } else { 0x800CE5F8 };
            }
            0x800CE5F8 => {
                cyc += 1;
                p.r[22] = 0x00000000;
                cur_pc = 0x800CE5FC;
            }
            0x800CE5FC => {
                cyc += 2;
                let b_taken = p.r[23] != p.r[17];
                p.r[22] = p.r[22] << 1;
                cur_pc = if b_taken { 0x800CE608 } else { 0x800CE604 };
            }
            0x800CE604 => {
                cyc += 1;
                p.r[23] = 0x00000000;
                cur_pc = 0x800CE608;
            }
            0x800CE608 => {
                cyc += 4;
                p.r[23] = p.r[23] << 2;
                p.r[2] = if (p.r[17] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[18];
                cur_pc = if b_taken { 0x800CE61C } else { 0x800CE618 };
            }
            0x800CE618 => {
                cyc += 1;
                p.r[2] = p.r[17];
                cur_pc = 0x800CE61C;
            }
            0x800CE61C => {
                cyc += 1;
                p.r[3] = p.r32(p.r[8].wrapping_add(0x00000048));
                cur_pc = 0x800CE620;
            }
            0x800CE620 => {
                cyc += 11;
                p.r[24] = (p.r16(p.r[21]) as i16 as i32) as u32;
                                p.r[24] = p.r[24] << 3;
                p.r[24] = p.r[24].wrapping_add(p.r[3]);
                let v_c2 = p.r32(p.r[24]); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[24].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                let v_c2 = p.r32(p.r[19]); p.gte.write_data(6, v_c2);
                p.gte.execute(0x4B08041B);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] == 0u32;
                let v_c2 = p.gte.read_data(22); p.w32(p.r[20], v_c2);
                if b_taken { p.cycles = cyc; p.pc = 0x800CE678; return; }
                cur_pc = 0x800CE64C;
            }
            0x800CE64C => {
                cyc += 4;
                p.r[21] = p.r[21].wrapping_add(p.r[22]);
                p.r[19] = p.r[19].wrapping_add(p.r[23]);
                p.r[20] = p.r[20].wrapping_add(p.r[12]);
                cur_pc = 0x800CE620;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800CE65C => {
                cyc += 5;
                p.r[21] = p.r32(p.r[19]);
                p.r[17] = p.r[17].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[20], p.r[21]);
                let b_taken = p.r[17] == 0u32;
                p.r[20] = p.r[20].wrapping_add(p.r[12]);
                p.cycles = cyc; p.pc = if b_taken { 0x800CE678 } else { 0x800CE670 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ce670(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800CE670 => {
                cyc += 2;
                p.r[19] = p.r[19].wrapping_add(0x00000004);
                p.cycles = cyc; p.pc = 0x800CE65C; return;
            }
            0x800CE678 => {
                cyc += 5;
                p.r[17] = (p.r16(p.r[9]) as i16 as i32) as u32;
                p.r[19] = p.r[19].wrapping_add(0x00000004);
                p.r[17] = p.r[17] & 0x7F;
                let b_taken = p.r[17] == 0u32;
                p.r[18] = p.r[10].wrapping_add(0x0000000C);
                cur_pc = if b_taken { 0x800CE6A8 } else { 0x800CE68C };
            }
            0x800CE68C => {
                cyc += 1;
                p.r[24] = (p.r16(p.r[19].wrapping_add(0x00000006)) as i16 as i32) as u32;
                cur_pc = 0x800CE690;
            }
            0x800CE690 => {
                cyc += 6;
                p.r[21] = p.r32(p.r[19]);
                p.r[17] = p.r[17].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[18], p.r[21]);
                p.r[18] = p.r[18].wrapping_add(p.r[12]);
                let b_taken = p.r[17] != 0u32;
                p.r[19] = p.r[19].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x800CE690 } else { 0x800CE6A8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800CE6A8 => {
                cyc += 5;
                p.r[18] = p.r32(p.r[8].wrapping_add(0x00000040));
                                p.r[17] = if (p.r[15] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[17] == 0u32;
                p.r[18] = (p.r16(p.r[14].wrapping_add(0x0000001A)) as i16 as i32) as u32;
                cur_pc = if b_taken { 0x800CE758 } else { 0x800CE6BC };
            }
            0x800CE6BC => {
                cyc += 4;
                p.r[17] = p.r32(p.r[8].wrapping_add(0x00000038));
                p.r[18] = p.r[18] & 0x4;
                let b_taken = p.r[18] == 0u32;
                p.r[18] = if (p.r[17] as i32) < 200 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800CE758 } else { 0x800CE6CC };
            }
            0x800CE6CC => {
                cyc += 2;
                let b_taken = p.r[18] == 0u32;
                p.r[2] = if (p.r[17] as i32) < 71 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800CE758 } else { 0x800CE6D4 };
            }
            0x800CE6D4 => {
                cyc += 3;
                p.r[18] = p.r32(p.r[8].wrapping_add(0x000000A0));
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800CE6E4 } else { 0x800CE6E0 };
            }
            0x800CE6E0 => {
                cyc += 1;
                p.r[18] = p.r32(p.r[8].wrapping_add(0x0000004C));
                cur_pc = 0x800CE6E4;
            }
            0x800CE6E4 => {
                cyc += 8;
                p.r[21] = p.r32(p.r[8].wrapping_add(0x00000078));
                p.w16(p.r[18].wrapping_add(0x00000008), p.r[24] as u16);
                p.w32(p.r[18], p.r[9]);
                p.w32(p.r[18].wrapping_add(0x00000004), p.r[10]);
                p.r[22] = p.r32(p.r[8].wrapping_add(0x0000007C));
                p.r[20] = p.r32(p.r[8].wrapping_add(0x00000080));
                let b_taken = p.r[22] == 0u32;
                p.r[19] = p.r[15];
                cur_pc = if b_taken { 0x800CE708 } else { 0x800CE704 };
            }
            0x800CE704 => {
                cyc += 1;
                p.r[19] = p.r[22];
                cur_pc = 0x800CE708;
            }
            0x800CE708 => {
                cyc += 2;
                let b_taken = p.r[20] == 0u32;
                cur_pc = if b_taken { 0x800CE714 } else { 0x800CE710 };
            }
            0x800CE710 => {
                cyc += 1;
                p.r[19] = p.r[20];
                cur_pc = 0x800CE714;
            }
            0x800CE714 => {
                cyc += 2;
                let b_taken = p.r[21] == 0u32;
                cur_pc = if b_taken { 0x800CE720 } else { 0x800CE71C };
            }
            0x800CE71C => {
                cyc += 1;
                p.r[19] = 0u32.wrapping_sub(p.r[19]);
                cur_pc = 0x800CE720;
            }
            0x800CE720 => {
                cyc += 5;
                p.w16(p.r[18].wrapping_add(0x0000000A), p.r[19] as u16);
                p.r[18] = p.r[18].wrapping_add(0x0000000C);
                p.w32(p.r[8].wrapping_add(0x000000A0), p.r[18]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800CE738 } else { 0x800CE734 };
            }
            0x800CE734 => {
                cyc += 1;
                p.w32(p.r[8].wrapping_add(0x0000004C), p.r[18]);
                cur_pc = 0x800CE738;
            }
            0x800CE738 => {
                cyc += 8;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.w32(p.r[8].wrapping_add(0x00000038), p.r[17]);
                p.r[17] = p.r8(p.r[9].wrapping_add(0x00000003)) as u32;
                                p.r[17] = p.r[17] << 2;
                p.r[10] = p.r[10].wrapping_add(p.r[17]);
                p.r[10] = p.r[10].wrapping_add(0x00000004);
                p.cycles = cyc; p.pc = 0x800CE8B8; return;
            }
            0x800CE758 => {
                cyc += 4;
                p.r[17] = p.r32(p.r[8].wrapping_add(0x00000080));
                p.r[18] = p.r32(p.r[8].wrapping_add(0x0000007C));
                let b_taken = p.r[17] == 0u32;
                cur_pc = if b_taken { 0x800CE770 } else { 0x800CE768 };
            }
            0x800CE768 => {
                cyc += 2;
                p.r[15] = p.r[17];
                cur_pc = 0x800CE77C;
            }
            0x800CE770 => {
                cyc += 2;
                let b_taken = p.r[18] == 0u32;
                cur_pc = if b_taken { 0x800CE77C } else { 0x800CE778 };
            }
            0x800CE778 => {
                cyc += 1;
                p.r[15] = p.r[18];
                cur_pc = 0x800CE77C;
            }
            0x800CE77C => {
                cyc += 5;
                p.r[18] = p.r32(p.r[9]);
                p.r[17] = p.r32(p.r[8].wrapping_add(0x00000078));
                p.r[18] = p.r[18] & 0x80;
                let b_taken = p.r[17] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800CE798; return; }
                cur_pc = 0x800CE790;
            }
            0x800CE790 => {
                cyc += 2;
                let b_taken = p.r[18] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800CE880 } else { 0x800CE798 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ce798(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800CE798 => {
                cyc += 33;
                p.r[16] = p.r[10];
                p.r[20] = p.r8(p.r[9].wrapping_add(0x00000003)) as u32;
                                p.r[20] = p.r[20] << 2;
                p.r[10] = p.r[10].wrapping_add(p.r[20]);
                p.r[10] = p.r[10].wrapping_add(0x00000004);
                p.r[20] = p.r32(p.r[8].wrapping_add(0x00000060));
                p.r[21] = p.r32(p.r[8].wrapping_add(0x00000064));
                p.r[22] = p.r32(p.r[8].wrapping_add(0x00000068));
                p.w32(p.r[10], p.r[20]);
                p.w32(p.r[10].wrapping_add(0x00000004), p.r[21]);
                p.w32(p.r[10].wrapping_add(0x00000008), p.r[22]);
                p.r[20] = p.r32(p.r[4]);
                p.r[21] = p.r[15];
                p.r[21] = p.r[21] << 2;
                p.r[20] = p.r[20].wrapping_add(p.r[21]);
                p.r[22] = 0x00000002;
                p.r[21] = p.r32(p.r[20]);
                p.r[23] = (p.r8(p.r[20].wrapping_add(0x00000003)) as i8 as i32) as u32;
                p.w32(p.r[10], p.r[21]);
                p.w8(p.r[10].wrapping_add(0x00000003), p.r[22] as u8);
                p.w32(p.r[20], p.r[10]);
                p.w8(p.r[20].wrapping_add(0x00000003), p.r[23] as u8);
                p.r[10] = p.r[10].wrapping_add(0x0000000C);
                p.r[22] = p.r8(p.r[9].wrapping_add(0x00000003)) as u32;
                p.r[21] = p.r32(p.r[20]);
                p.r[23] = (p.r8(p.r[20].wrapping_add(0x00000003)) as i8 as i32) as u32;
                p.w32(p.r[16], p.r[21]);
                p.w8(p.r[16].wrapping_add(0x00000003), p.r[22] as u8);
                p.w32(p.r[20], p.r[16]);
                p.w8(p.r[20].wrapping_add(0x00000003), p.r[23] as u8);
                let b_taken = p.r[17] != 0u32;
                cur_pc = if b_taken { 0x800CE830 } else { 0x800CE81C };
            }
            0x800CE81C => {
                cyc += 5;
                p.r[16] = p.r32(p.r[8].wrapping_add(0x00000060));
                p.r[21] = p.r32(p.r[8].wrapping_add(0x00000064));
                p.r[22] = p.r32(p.r[8].wrapping_add(0x00000068));
                cur_pc = 0x800CE83C;
            }
            0x800CE830 => {
                cyc += 3;
                p.r[16] = p.r32(p.r[8].wrapping_add(0x0000006C));
                p.r[21] = p.r32(p.r[8].wrapping_add(0x00000070));
                p.r[22] = p.r32(p.r[8].wrapping_add(0x00000074));
                cur_pc = 0x800CE83C;
            }
            0x800CE83C => {
                cyc += 5;
                p.w32(p.r[10], p.r[16]);
                p.w32(p.r[10].wrapping_add(0x00000004), p.r[21]);
                p.w32(p.r[10].wrapping_add(0x00000008), p.r[22]);
                let b_taken = p.r[18] == 0u32;
                cur_pc = if b_taken { 0x800CE85C } else { 0x800CE850 };
            }
            0x800CE850 => {
                cyc += 3;
                p.r[23] = p.r32(p.r[19]);
                p.w8(p.r[10].wrapping_add(0x00000004), p.r[24] as u8);
                p.w32(p.r[10].wrapping_add(0x00000008), p.r[23]);
                cur_pc = 0x800CE85C;
            }
            0x800CE85C => {
                cyc += 9;
                p.r[22] = 0x00000002;
                p.r[21] = p.r32(p.r[20]);
                p.r[23] = (p.r8(p.r[20].wrapping_add(0x00000003)) as i8 as i32) as u32;
                p.w32(p.r[10], p.r[21]);
                p.w8(p.r[10].wrapping_add(0x00000003), p.r[22] as u8);
                p.w32(p.r[20], p.r[10]);
                p.w8(p.r[20].wrapping_add(0x00000003), p.r[23] as u8);
                p.r[10] = p.r[10].wrapping_add(0x0000000C);
                cur_pc = 0x800CE8B8;
            }
            0x800CE880 => {
                cyc += 14;
                p.r[17] = p.r8(p.r[9].wrapping_add(0x00000003)) as u32;
                p.r[18] = p.r32(p.r[4]);
                p.r[19] = p.r[15];
                p.r[19] = p.r[19] << 2;
                p.r[18] = p.r[18].wrapping_add(p.r[19]);
                p.r[20] = p.r32(p.r[18]);
                p.r[21] = (p.r8(p.r[18].wrapping_add(0x00000003)) as i8 as i32) as u32;
                p.w32(p.r[10], p.r[20]);
                p.w8(p.r[10].wrapping_add(0x00000003), p.r[17] as u8);
                p.w32(p.r[18], p.r[10]);
                p.w8(p.r[18].wrapping_add(0x00000003), p.r[21] as u8);
                p.r[17] = p.r[17] << 2;
                p.r[10] = p.r[10].wrapping_add(p.r[17]);
                p.r[10] = p.r[10].wrapping_add(0x00000004);
                cur_pc = 0x800CE8B8;
            }
            0x800CE8B8 => {
                cyc += 5;
                p.r[17] = p.r8(p.r[9].wrapping_add(0x00000002)) as u32;
                                p.r[17] = p.r[17] << 2;
                p.r[9] = p.r[9].wrapping_add(p.r[17]);
                p.cycles = cyc; p.pc = 0x800CDF08; return;
            }
            0x800CE8CC => {
                cyc += 2;
                p.r[5] = p.r[5].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x800CDCAC; return;
            }
            0x800CE8D4 => {
                cyc += 15;
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[10]);
                p.r[16] = p.r32(p.r[8]);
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

