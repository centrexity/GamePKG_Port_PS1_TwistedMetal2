// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80146F28 {
        if v_pc >= 0x80146008 && v_pc <= 0x80146110 { f_80146008(p); return; }
        if v_pc >= 0x8014611C && v_pc <= 0x80146318 { f_8014611c(p); return; }
        if v_pc >= 0x80146320 && v_pc <= 0x80146514 { f_80146320(p); return; }
        if v_pc >= 0x80146528 && v_pc <= 0x80146744 { f_80146528(p); return; }
        if v_pc >= 0x8014674C && v_pc <= 0x80146908 { f_8014674c(p); return; }
        if v_pc >= 0x8014692C && v_pc <= 0x80146C08 { f_8014692c(p); return; }
        if v_pc >= 0x80146C2C && v_pc <= 0x80146F00 { f_80146c2c(p); return; }
    } else {
        if v_pc >= 0x80146F28 && v_pc <= 0x801471C0 { f_80146f28(p); return; }
        if v_pc >= 0x801471E4 && v_pc <= 0x80147454 { f_801471e4(p); return; }
        if v_pc >= 0x8014746C && v_pc <= 0x801476CC { f_8014746c(p); return; }
        if v_pc >= 0x801476E4 && v_pc <= 0x801478F4 { f_801476e4(p); return; }
        if v_pc >= 0x80147908 && v_pc <= 0x80147B30 { f_80147908(p); return; }
        if v_pc >= 0x80147B44 && v_pc <= 0x80147D04 { f_80147b44(p); return; }
        if v_pc >= 0x80147D1C && v_pc <= 0x80147EA4 { f_80147d1c(p); return; }
        if v_pc >= 0x80147EB0 && v_pc <= 0x80147FFC { f_80147eb0(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_80146008(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80146008 => {
                cyc += 2;
                let b_taken = p.r[5] != p.r[1];
                cur_pc = if b_taken { 0x80146014 } else { 0x80146010 };
            }
            0x80146010 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80146010); return;
            }
            0x80146014 => {
                cyc += 8;
                p.r[5] = p.lo;
                p.r[3] = p.r[8] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 15;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x80146038 } else { 0x80146034 };
            }
            0x80146034 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80146034); return;
            }
            0x80146038 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x80146050 } else { 0x80146044 };
            }
            0x80146044 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x80146050 } else { 0x8014604C };
            }
            0x8014604C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8014604C); return;
            }
            0x80146050 => {
                cyc += 3;
                p.r[2] = p.lo;
                p.w16(p.r[29].wrapping_add(0x00000020), p.r[5] as u16);
                p.w16(p.r[29].wrapping_add(0x00000022), p.r[2] as u16);
                cur_pc = 0x8014605C;
            }
            0x8014605C => {
                cyc += 4;
                p.r[3] = p.r[9] & 0xFF;
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0x00000C00;
                if b_taken { p.cycles = cyc; p.pc = 0x8014611C; return; }
                cur_pc = 0x8014606C;
            }
            0x8014606C => {
                cyc += 6;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r[7] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 128 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[8] << 16;
                cur_pc = if b_taken { 0x80146088 } else { 0x80146084 };
            }
            0x80146084 => {
                cyc += 1;
                p.r[7] = 0x0000007F;
                cur_pc = 0x80146088;
            }
            0x80146088 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 128 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x0000007F;
                cur_pc = if b_taken { 0x8014609C } else { 0x80146098 };
            }
            0x80146098 => {
                cyc += 1;
                p.r[8] = 0x0000007F;
                cur_pc = 0x8014609C;
            }
            0x8014609C => {
                cyc += 7;
                p.r[2] = p.r[7] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[5] = p.r[2] << 15;
                p.r[5] = p.r[5].wrapping_sub(p.r[2]);
                p.op_div(p.r[5], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x801460BC } else { 0x801460B8 };
            }
            0x801460B8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801460B8); return;
            }
            0x801460BC => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x801460D4 } else { 0x801460C8 };
            }
            0x801460C8 => {
                cyc += 2;
                let b_taken = p.r[5] != p.r[1];
                cur_pc = if b_taken { 0x801460D4 } else { 0x801460D0 };
            }
            0x801460D0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801460D0); return;
            }
            0x801460D4 => {
                cyc += 8;
                p.r[5] = p.lo;
                p.r[3] = p.r[8] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 15;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x801460F8 } else { 0x801460F4 };
            }
            0x801460F4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801460F4); return;
            }
            0x801460F8 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x80146110 } else { 0x80146104 };
            }
            0x80146104 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x80146110 } else { 0x8014610C };
            }
            0x8014610C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8014610C); return;
            }
            0x80146110 => {
                cyc += 3;
                p.r[2] = p.lo;
                p.w16(p.r[29].wrapping_add(0x0000002C), p.r[5] as u16);
                p.w16(p.r[29].wrapping_add(0x0000002E), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x8014611C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014611c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014611C => {
                cyc += 2;
                p.r[31] = 0x80146124;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x801482CC; return;
            }
            0x80146124 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80146134 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r[4] & 0xFFFF;
                p.r[2] = if p.r[2] < 0x00000010 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                cur_pc = if b_taken { 0x801461B0 } else { 0x8014614C };
            }
            0x8014614C => {
                cyc += 9;
                p.r[2] = p.r[4] << 16;
                p.r[16] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = 0x801B2D70;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = p.r8(p.r[1]) as u32;
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = p.r[16] << 2;
                cur_pc = if b_taken { 0x801461B0 } else { 0x80146170 };
            }
            0x80146170 => {
                cyc += 6;
                p.r[1] = 0x80200000;
                p.r[1] = 0x801FACB0;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[1]);
                p.r[31] = 0x80146188;
                p.cycles = cyc; p.pc = 0x8014808C; return;
            }
            0x80146188 => {
                cyc += 10;
                p.r[1] = 0x801B0000;
                p.r[1] = 0x801B2D70;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1], 0u32 as u8);
                p.r[2] = 0x80200000;
                p.r[2] = p.ram[0x7EB2A] & 0xFFFF;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[1] = 0x80200000;
                p.w16_ram(0x7EB2A, 0, p.r[2] as u16);
                cur_pc = 0x801461B0;
            }
            0x801461B0 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801461C0 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x801461D0;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x8014621C; return;
            }
            0x801461D0 => {
                cyc += 6;
                p.r[3] = p.r[2];
                p.r[2] = p.r[3] << 16;
                p.r[5] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0xFFFFFFFF;
                let b_taken = p.r[5] == p.r[2];
                cur_pc = if b_taken { 0x80146208 } else { 0x801461E8 };
            }
            0x801461E8 => {
                cyc += 7;
                p.r[2] = p.r[5] << 2;
                p.r[1] = 0x80200000;
                p.r[1] = 0x801FACF4;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[1]);
                p.r[31] = 0x80146204;
                p.cycles = cyc; p.pc = 0x801466E0; return;
            }
            0x80146204 => {
                cyc += 1;
                p.r[3] = p.r[2];
                cur_pc = 0x80146208;
            }
            0x80146208 => {
                cyc += 5;
                p.r[2] = p.r[3] << 16;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014621C => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80146238;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801462AC; return;
            }
            0x80146238 => {
                cyc += 5;
                p.r[2] = p.r[2] << 16;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014624C => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[7] = p.r[6];
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[31] = 0x80146268;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x801462AC; return;
            }
            0x80146268 => {
                cyc += 5;
                p.r[2] = p.r[2] << 16;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014627C => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[7] = p.r[6];
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[31] = 0x80146298;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x801462AC; return;
            }
            0x80146298 => {
                cyc += 5;
                p.r[2] = p.r[2] << 16;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801462AC => {
                cyc += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFBC8);
                p.w32(p.r[29].wrapping_add(0x00000434), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000430), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000042C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000428), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000424), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000420), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000041C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000418), p.r[16]);
                p.r[19] = p.r[4];
                p.r[16] = p.r[5];
                p.r[18] = 0x00000010;
                p.r[22] = p.r[7];
                p.r[31] = 0x801462E8;
                p.r[21] = p.r[6];
                p.cycles = cyc; p.pc = 0x801482BC; return;
            }
            0x801462E8 => {
                cyc += 3;
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] != p.r[3];
                p.r[17] = p.r[16];
                cur_pc = if b_taken { 0x801462FC } else { 0x801462F4 };
            }
            0x801462F4 => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x801466B8; return;
            }
            0x801462FC => {
                cyc += 2;
                p.r[31] = 0x80146304;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80148290; return;
            }
            0x80146304 => {
                cyc += 5;
                p.r[2] = p.r[16] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[3] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0xFFFFFFFF;
                if b_taken { p.cycles = cyc; p.pc = 0x80146328; return; }
                cur_pc = 0x80146318;
            }
            0x80146318 => {
                cyc += 2;
                p.r[31] = 0x80146320;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80148290; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80146320(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80146320 => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x801466B8; return;
            }
            0x80146328 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[2];
                p.r[5] = 0x00000000;
                cur_pc = if b_taken { 0x80146384 } else { 0x80146330 };
            }
            0x80146330 => {
                cyc += 7;
                p.r[1] = 0x801B0000;
                p.r[1] = 0x801B2D70;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = p.r8(p.r[1]) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x80146364 } else { 0x8014634C };
            }
            0x8014634C => {
                cyc += 4;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[18] << 16;
                cur_pc = if b_taken { 0x80146330 } else { 0x8014635C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014635C => {
                cyc += 2;
                cur_pc = 0x801463D0;
            }
            0x80146364 => {
                cyc += 8;
                p.r[1] = 0x801B0000;
                p.r[1] = 0x801B2D70;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w8(p.r[1], p.r[2] as u8);
                p.r[2] = 0x80200000;
                p.r[2] = p.ram[0x7EB2A] & 0xFFFF;
                p.r[18] = p.r[5];
                cur_pc = 0x801463C0;
            }
            0x80146384 => {
                cyc += 7;
                p.r[1] = 0x801B0000;
                p.r[1] = 0x801B2D70;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r8(p.r[1]) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[18] << 16;
                cur_pc = if b_taken { 0x801463D0 } else { 0x801463A0 };
            }
            0x801463A0 => {
                cyc += 8;
                p.r[2] = 0x00000001;
                p.r[1] = 0x801B0000;
                p.r[1] = 0x801B2D70;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1], p.r[2] as u8);
                p.r[2] = 0x80200000;
                p.r[2] = p.ram[0x7EB2A] & 0xFFFF;
                p.r[18] = p.r[17];
                cur_pc = 0x801463C0;
            }
            0x801463C0 => {
                cyc += 4;
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x80200000;
                p.w16_ram(0x7EB2A, 0, p.r[2] as u16);
                p.r[2] = p.r[18] << 16;
                cur_pc = 0x801463D0;
            }
            0x801463D0 => {
                cyc += 4;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[4] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[6] = p.r[19];
                if b_taken { p.cycles = cyc; p.pc = 0x801465CC; return; }
                cur_pc = 0x801463E0;
            }
            0x801463E0 => {
                cyc += 12;
                p.r[2] = p.r[4] << 2;
                p.r[1] = 0x801B0000;
                p.r[1] = 0x801AB88C;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1], p.r[6]);
                p.r[7] = p.r[19];
                p.r[5] = p.r32(p.r[7]);
                p.r[3] = 0x00560000;
                p.r[3] = 0x00564142;
                p.r[2] = p.r[5] >> 8;
                let b_taken = p.r[2] == p.r[3];
                p.r[6] = p.r[6].wrapping_add(0x00000020);
                cur_pc = if b_taken { 0x80146428 } else { 0x80146410 };
            }
            0x80146410 => {
                cyc += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = 0x801B2D70;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1], 0u32 as u8);
                p.cycles = cyc; p.pc = 0x801465CC; return;
            }
            0x80146428 => {
                cyc += 4;
                p.r[3] = p.r[5] & 0xFF;
                p.r[2] = 0x00000070;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0x00000040;
                cur_pc = if b_taken { 0x80146450 } else { 0x80146438 };
            }
            0x80146438 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000004));
                                p.r[2] = if (p.r[2] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000040;
                cur_pc = if b_taken { 0x80146450 } else { 0x8014644C };
            }
            0x8014644C => {
                cyc += 1;
                p.r[2] = 0x00000080;
                cur_pc = 0x80146450;
            }
            0x80146450 => {
                cyc += 9;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6C72D, 0, p.r[2] as u16);
                p.r[2] = p.r16(p.r[7].wrapping_add(0x00000012)) as u32;
                p.r[3] = 0x801B0000;
                p.r[3] = (p.ram[0x6C72D] as i16 as i32) as u32;
                                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[18] << 16;
                if b_taken { p.cycles = cyc; p.pc = 0x801465B8; return; }
                cur_pc = 0x80146474;
            }
            0x80146474 => {
                cyc += 11;
                p.r[2] = ((p.r[2] as i32) >> 14) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = 0x801AB848;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1], p.r[6]);
                p.r[19] = p.r[6];
                p.r[2] = p.r[3] << 4;
                p.r[6] = p.r[19].wrapping_add(p.r[2]);
                p.r[5] = 0x00000000;
                let b_taken = (p.r[3] as i32) <= 0;
                p.r[16] = 0x00000000;
                cur_pc = if b_taken { 0x801464CC } else { 0x801464A0 };
            }
            0x801464A0 => {
                cyc += 2;
                p.r[4] = p.r[3];
                p.r[3] = p.r[19];
                cur_pc = 0x801464A8;
            }
            0x801464A8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[3]) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[3].wrapping_add(0x00000008), p.r[16]);
                cur_pc = if b_taken { 0x801464BC } else { 0x801464B8 };
            }
            0x801464B8 => {
                cyc += 1;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                cur_pc = 0x801464BC;
            }
            0x801464BC => {
                cyc += 4;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x801464A8 } else { 0x801464CC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801464CC => {
                cyc += 15;
                p.r[2] = p.r[18] << 16;
                p.r[2] = ((p.r[2] as i32) >> 14) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = 0x801AB8D4;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1], p.r[6]);
                p.r[16] = 0x00000000;
                p.r[3] = p.r[29].wrapping_add(0x00000010);
                p.r[2] = p.r16(p.r[7].wrapping_add(0x00000012)) as u32;
                p.r[8] = p.r[29].wrapping_add(0x00000410);
                p.r[20] = p.r8(p.r[7].wrapping_add(0x00000016)) as u32;
                p.r[2] = p.r[2] << 9;
                p.r[6] = p.r[6].wrapping_add(p.r[2]);
                p.r[2] = p.r[20] << 2;
                p.r[4] = p.r[2].wrapping_add(p.r[3]);
                cur_pc = 0x80146508;
            }
            0x80146508 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8014653C; return; }
                cur_pc = 0x80146514;
            }
            0x80146514 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000004));
                p.r[5] = p.r16(p.r[6]) as u32;
                p.r[2] = if (p.r[2] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[5] << 2;
                p.cycles = cyc; p.pc = if b_taken { 0x8014652C } else { 0x80146528 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80146528(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80146528 => {
                cyc += 1;
                p.r[2] = p.r[5] << 3;
                cur_pc = 0x8014652C;
            }
            0x8014652C => {
                cyc += 4;
                p.w32(p.r[3], p.r[2]);
                p.r[2] = p.r32(p.r[3]);
                                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                cur_pc = 0x8014653C;
            }
            0x8014653C => {
                cyc += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.r[2] = if (p.r[3] as i32) < (p.r[8] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[6].wrapping_add(0x00000002);
                if b_taken { p.cycles = cyc; p.pc = 0x80146508; return; }
                cur_pc = 0x8014654C;
            }
            0x8014654C => {
                cyc += 10;
                p.r[2] = p.r[18] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[17] << 2;
                p.r[1] = 0x80200000;
                p.r[1] = 0x801FACF4;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1], p.r[6]);
                p.r[2] = p.r[21] << 16;
                let b_taken = p.r[2] != 0u32;
                p.r[7] = p.r[22];
                cur_pc = if b_taken { 0x801465A4 } else { 0x80146574 };
            }
            0x80146574 => {
                cyc += 2;
                p.r[31] = 0x8014657C;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x801467D0; return;
            }
            0x8014657C => {
                cyc += 4;
                p.r[7] = p.r[2];
                p.r[2] = 0xFFFFFFFF;
                let b_taken = p.r[7] != p.r[2];
                p.r[3] = p.r[7].wrapping_add(p.r[16]);
                cur_pc = if b_taken { 0x801465A8 } else { 0x8014658C };
            }
            0x8014658C => {
                cyc += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = 0x801B2D70;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w8(p.r[1], 0u32 as u8);
                cur_pc = 0x801465CC;
            }
            0x801465A4 => {
                cyc += 1;
                p.r[3] = p.r[7].wrapping_add(p.r[16]);
                cur_pc = 0x801465A8;
            }
            0x801465A8 => {
                cyc += 4;
                p.r[2] = 0x00080000;
                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[18] << 16;
                cur_pc = if b_taken { 0x801465F4 } else { 0x801465B8 };
            }
            0x801465B8 => {
                cyc += 5;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = 0x801B2D70;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1], 0u32 as u8);
                cur_pc = 0x801465CC;
            }
            0x801465CC => {
                cyc += 2;
                p.r[31] = 0x801465D4;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80148290; return;
            }
            0x801465D4 => {
                cyc += 8;
                p.r[3] = 0x80200000;
                p.r[3] = p.ram[0x7EB2A] & 0xFFFF;
                                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.r[1] = 0x80200000;
                p.w16_ram(0x7EB2A, 0, p.r[3] as u16);
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x801466B8;
            }
            0x801465F4 => {
                cyc += 10;
                p.r[2] = ((p.r[2] as i32) >> 14) as u32;
                p.r[1] = 0x80200000;
                p.r[1] = 0x801FACB0;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1], p.r[7]);
                p.r[16] = 0x00000000;
                p.r[3] = p.r[20] & 0xFF;
                p.r[2] = if (p.r[3] as i32) < 0 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = 0x00000000;
                cur_pc = if b_taken { 0x80146688 } else { 0x8014661C };
            }
            0x8014661C => {
                cyc += 2;
                p.r[6] = p.r[3];
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                cur_pc = 0x80146624;
            }
            0x80146624 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[4]);
                                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r[5] & 0x1;
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[5] >> 31;
                cur_pc = if b_taken { 0x8014665C } else { 0x8014663C };
            }
            0x8014663C => {
                cyc += 8;
                p.r[3] = p.r[5].wrapping_add(p.r[3]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.r[3] = p.r[3] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[19]);
                p.r[2] = p.r[7].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] >> 3;
                p.w16(p.r[3].wrapping_add(0x0000000C), p.r[2] as u16);
                cur_pc = 0x80146678;
            }
            0x8014665C => {
                cyc += 7;
                p.r[3] = p.r[5].wrapping_add(p.r[3]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.r[3] = p.r[3] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[19]);
                p.r[2] = p.r[7].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] >> 3;
                p.w16(p.r[3].wrapping_add(0x0000000E), p.r[2] as u16);
                cur_pc = 0x80146678;
            }
            0x80146678 => {
                cyc += 4;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[6] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80146624 } else { 0x80146688 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80146688 => {
                cyc += 12;
                p.r[2] = p.r[18] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[1] = 0x80200000;
                p.r[1] = 0x801FAC68;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1], p.r[16]);
                p.r[3] = 0x00000002;
                p.r[1] = 0x801B0000;
                p.r[1] = 0x801B2D70;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1], p.r[3] as u8);
                cur_pc = 0x801466B8;
            }
            0x801466B8 => {
                cyc += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000434));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000430));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000042C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000428));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000424));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000420));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000041C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000418));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000438);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801466E0 => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[2] = p.r[5] & 0xFFFF;
                p.r[2] = if p.r[2] < 0x00000011 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[19] = p.r[4];
                if b_taken { p.cycles = cyc; p.pc = 0x80146780; return; }
                cur_pc = 0x80146708;
            }
            0x80146708 => {
                cyc += 9;
                p.r[2] = p.r[5] << 16;
                p.r[18] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = 0x801B2D70;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[3] = p.r8(p.r[1]) as u32;
                p.r[2] = 0x00000002;
                let b_taken = p.r[3] != p.r[2];
                p.r[17] = p.r[18] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x80146780; return; }
                cur_pc = 0x8014672C;
            }
            0x8014672C => {
                cyc += 6;
                p.r[1] = 0x80200000;
                p.r[1] = 0x801FACB0;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[16] = p.r32(p.r[1]);
                p.r[31] = 0x80146744;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801481A4; return;
            }
            0x80146744 => {
                cyc += 2;
                p.r[31] = 0x8014674C;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80148168; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014674c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014674C => {
                cyc += 6;
                p.r[1] = 0x80200000;
                p.r[1] = 0x801FAC68;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[5] = p.r32(p.r[1]);
                p.r[31] = 0x80146764;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x80148108; return;
            }
            0x80146764 => {
                cyc += 7;
                p.r[2] = 0x00000001;
                p.r[1] = 0x801B0000;
                p.r[1] = 0x801B2D70;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.w8(p.r[1], p.r[2] as u8);
                p.r[2] = p.r[18];
                cur_pc = 0x8014678C;
            }
            0x80146780 => {
                cyc += 2;
                p.r[31] = 0x80146788;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80148290; return;
            }
            0x80146788 => {
                cyc += 1;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x8014678C;
            }
            0x8014678C => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801467A8 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x801467BC;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x801481D8; return;
            }
            0x801467BC => {
                cyc += 5;
                p.r[2] = p.r[2] << 16;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801467D0 => {
                cyc += 12;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F850];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = 0xFFFFFFFF;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                cur_pc = if b_taken { 0x80146808 } else { 0x80146800 };
            }
            0x80146800 => {
                cyc += 2;
                p.r[19] = 0x00000000;
                cur_pc = 0x80146824;
            }
            0x80146808 => {
                cyc += 7;
                p.r[2] = 0x00010000;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F856];
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F840];
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[19] = p.r[2] << (p.r[4] & 31);
                cur_pc = 0x80146824;
            }
            0x80146824 => {
                cyc += 7;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F842];
                                p.r[2] = !p.r[3];
                p.r[2] = p.r[17] & p.r[2];
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x80146844 } else { 0x80146840 };
            }
            0x80146840 => {
                cyc += 1;
                p.r[4] = p.r[17].wrapping_add(p.r[3]);
                cur_pc = 0x80146844;
            }
            0x80146844 => {
                cyc += 11;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F840];
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F968];
                p.r[17] = ((p.r[4] as i32) >> (p.r[2] & 31)) as u32;
                p.r[17] = p.r[17] << (p.r[2] & 31);
                p.r[2] = p.r32(p.r[3]);
                p.r[3] = 0x40000000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80146878 } else { 0x80146870 };
            }
            0x80146870 => {
                cyc += 2;
                p.r[18] = 0x00000000;
                cur_pc = 0x801468FC;
            }
            0x80146878 => {
                cyc += 2;
                p.r[31] = 0x80146880;
                p.cycles = cyc; p.pc = 0x80147D8C; return;
            }
            0x80146880 => {
                cyc += 6;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F966];
                                p.r[2] = if (p.r[16] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16] << 3;
                cur_pc = if b_taken { 0x801468FC } else { 0x80146898 };
            }
            0x80146898 => {
                cyc += 7;
                p.r[7] = 0x40000000;
                p.r[6] = 0x80000000;
                p.r[5] = p.r[3];
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F968];
                                p.r[4] = p.r[2].wrapping_add(p.r[3]);
                cur_pc = 0x801468B4;
            }
            0x801468B4 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[4]);
                                p.r[2] = p.r[3] & p.r[7];
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3] & p.r[6];
                cur_pc = if b_taken { 0x801468E4 } else { 0x801468C8 };
            }
            0x801468C8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801468EC } else { 0x801468D0 };
            }
            0x801468D0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.r[2] = if p.r[2] < p.r[17] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801468EC } else { 0x801468E4 };
            }
            0x801468E4 => {
                cyc += 2;
                p.r[18] = p.r[16];
                cur_pc = 0x801468FC;
            }
            0x801468EC => {
                cyc += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000008);
                cur_pc = if b_taken { 0x801468B4 } else { 0x801468FC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801468FC => {
                cyc += 3;
                p.r[2] = 0xFFFFFFFF;
                let b_taken = p.r[18] == p.r[2];
                p.r[16] = p.r[18] << 3;
                if b_taken { p.cycles = cyc; p.pc = 0x80146A78; return; }
                cur_pc = 0x80146908;
            }
            0x80146908 => {
                cyc += 9;
                p.r[7] = 0x80180000;
                p.r[7] = p.ram[0x5F968];
                                p.r[6] = p.r[16].wrapping_add(p.r[7]);
                p.r[3] = p.r32(p.r[6]);
                p.r[8] = 0x40000000;
                p.r[2] = p.r[3] & p.r[8];
                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x801469CC } else { 0x8014692C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014692c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014692C => {
                cyc += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F966];
                                p.r[2] = if (p.r[18] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x80146A78 } else { 0x80146944 };
            }
            0x80146944 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = if p.r[2] < p.r[17] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x80146A78 } else { 0x8014695C };
            }
            0x8014695C => {
                cyc += 21;
                p.r[5] = 0x0FFF0000;
                p.r[5] = 0x0FFFFFFF;
                p.r[4] = p.r[18].wrapping_add(0x00000001);
                p.r[3] = p.r[4] << 3;
                p.r[2] = p.r32(p.r[6]);
                p.r[3] = p.r[3].wrapping_add(p.r[7]);
                p.r[2] = p.r[2] & p.r[5];
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[2] = p.r[2] | p.r[8];
                p.w32(p.r[3], p.r[2]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[17]);
                p.w32(p.r[3].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[6]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F967, p.r[4]);
                p.w32(p.r[6].wrapping_add(0x00000004), p.r[17]);
                p.r[2] = p.r[2] & p.r[5];
                p.r[31] = 0x801469B0;
                p.w32(p.r[6], p.r[2]);
                p.cycles = cyc; p.pc = 0x80147D8C; return;
            }
            0x801469B0 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F968];
                                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[2]);
                cur_pc = 0x80146A78;
            }
            0x801469CC => {
                cyc += 5;
                p.r[8] = p.r32(p.r[6].wrapping_add(0x00000004));
                                p.r[2] = if p.r[17] < p.r[8] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[16] = p.r[18] << 3;
                cur_pc = if b_taken { 0x80146A38 } else { 0x801469E0 };
            }
            0x801469E0 => {
                cyc += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x5F967];
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F966];
                                p.r[2] = if (p.r[6] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[17].wrapping_add(p.r[3]);
                cur_pc = if b_taken { 0x80146A38 } else { 0x80146A00 };
            }
            0x80146A00 => {
                cyc += 14;
                p.r[2] = p.r[6] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[7]);
                p.r[4] = 0x80000000;
                p.r[3] = p.r[3] | p.r[4];
                p.r[5] = p.r32(p.r[2]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.w32(p.r[2], p.r[3]);
                p.r[3] = p.r[8].wrapping_sub(p.r[17]);
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[3]);
                p.r[3] = p.r[6].wrapping_add(0x00000001);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F967, p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[4]);
                cur_pc = 0x80146A38;
            }
            0x80146A38 => {
                cyc += 11;
                p.r[4] = 0x0FFF0000;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F968];
                                p.r[3] = p.r[16].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[3]);
                p.r[4] = 0x0FFFFFFF;
                p.w32(p.r[3].wrapping_add(0x00000004), p.r[17]);
                p.r[2] = p.r[2] & p.r[4];
                p.r[31] = 0x80146A64;
                p.w32(p.r[3], p.r[2]);
                p.cycles = cyc; p.pc = 0x80147D8C; return;
            }
            0x80146A64 => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F968];
                                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[16]);
                cur_pc = 0x80146A78;
            }
            0x80146A78 => {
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
            0x80146A98 => {
                cyc += 12;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F837];
                                p.r[4] = p.r16(p.r[3].wrapping_add(0x000001AA)) as u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.r[2] = p.r[4] & 0x7FCF;
                p.w16(p.r[3].wrapping_add(0x000001AA), p.r[2] as u16);
                p.r[2] = 0x0000000D;
                p.w32(p.r[29].wrapping_add(0x00000004), p.r[2]);
                p.w32(p.r[29], 0u32);
                cur_pc = 0x80146AF0;
            }
            0x80146AC8 => {
                cyc += 10;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000004));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[29]);
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29], p.r[2]);
                p.r[2] = p.r32(p.r[29]);
                cur_pc = 0x80146AF0;
            }
            0x80146AF0 => {
                cyc += 6;
                                p.r[2] = p.r32(p.r[29]);
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80146AC8 } else { 0x80146B08 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80146B08 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F837];
                p.r[4] = p.r[4] & 0xFFCF;
                p.w16(p.r[2].wrapping_add(0x000001AA), p.r[4] as u16);
                p.r[2] = 0x00000000;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80146B28 => {
                cyc += 29;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4];
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F83B];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[2] = p.r32(p.r[4]);
                p.r[3] = 0x000B0000;
                p.r[2] = p.r[2] | p.r[3];
                p.w32(p.r[4], p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F837];
                                p.w16(p.r[2].wrapping_add(0x00000180), 0u32 as u16);
                p.w16(p.r[2].wrapping_add(0x00000182), 0u32 as u16);
                p.w16(p.r[2].wrapping_add(0x000001AA), 0u32 as u16);
                p.r[2] = 0x0000000D;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F83D, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F83E, 0u32);
                p.r[1] = 0x80180000;
                p.w16_ram(0x5F836, 0, 0u32 as u16);
                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80146BDC } else { 0x80146B9C };
            }
            0x80146B9C => {
                cyc += 16;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80146B9C } else { 0x80146BDC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80146BDC => {
                cyc += 11;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F837];
                                p.w16(p.r[2].wrapping_add(0x00000180), 0u32 as u16);
                p.w16(p.r[2].wrapping_add(0x00000182), 0u32 as u16);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x000001AE)) as u32;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F835, 0u32);
                p.r[2] = p.r[2] & 0x7FF;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80146C6C; return; }
                cur_pc = 0x80146C08;
            }
            0x80146C08 => {
                cyc += 9;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F835];
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F835, p.r[2]);
                p.r[2] = if (p.r[2] as i32) < 5001 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x80146C4C } else { 0x80146C2C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80146c2c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80146C2C => {
                cyc += 6;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0D98;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800D0DA8;
                p.r[31] = 0x80146C44;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x80146C44 => {
                cyc += 2;
                cur_pc = 0x80146C6C;
            }
            0x80146C4C => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F837];
                                p.r[2] = p.r16(p.r[2].wrapping_add(0x000001AE)) as u32;
                                p.r[2] = p.r[2] & 0x7FF;
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80146C08; return; }
                cur_pc = 0x80146C6C;
            }
            0x80146C6C => {
                cyc += 25;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F837];
                p.r[2] = 0x00000002;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F83F, p.r[2]);
                p.r[2] = 0x00000003;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F840, p.r[2]);
                p.r[2] = 0x00000008;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F841, p.r[2]);
                p.r[2] = 0x00000007;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F842, p.r[2]);
                p.r[2] = 0x00000004;
                p.w16(p.r[3].wrapping_add(0x000001AC), p.r[2] as u16);
                p.r[2] = 0x0000FFFF;
                p.w16(p.r[3].wrapping_add(0x00000184), 0u32 as u16);
                p.w16(p.r[3].wrapping_add(0x00000186), 0u32 as u16);
                p.w16(p.r[3].wrapping_add(0x0000018C), p.r[2] as u16);
                p.w16(p.r[3].wrapping_add(0x0000018E), p.r[2] as u16);
                p.w16(p.r[3].wrapping_add(0x00000198), 0u32 as u16);
                p.w16(p.r[3].wrapping_add(0x0000019A), 0u32 as u16);
                let b_taken = p.r[16] != 0u32;
                p.r[2] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x80147030; return; }
                cur_pc = 0x80146CD0;
            }
            0x80146CD0 => {
                cyc += 16;
                p.r[4] = 0x80180000;
                p.r[4] = 0x8017E118;
                p.r[5] = 0x00000010;
                p.r[2] = 0x00000200;
                p.w16(p.r[3].wrapping_add(0x00000190), 0u32 as u16);
                p.w16(p.r[3].wrapping_add(0x00000192), 0u32 as u16);
                p.w16(p.r[3].wrapping_add(0x00000194), 0u32 as u16);
                p.w16(p.r[3].wrapping_add(0x00000196), 0u32 as u16);
                p.w16(p.r[3].wrapping_add(0x000001B0), 0u32 as u16);
                p.w16(p.r[3].wrapping_add(0x000001B2), 0u32 as u16);
                p.w16(p.r[3].wrapping_add(0x000001B4), 0u32 as u16);
                p.w16(p.r[3].wrapping_add(0x000001B6), 0u32 as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x5F836, 0, p.r[2] as u16);
                p.r[31] = 0x80146D10;
                p.cycles = cyc; p.pc = 0x80147070; return;
            }
            0x80146D10 => {
                cyc += 5;
                p.r[4] = 0x00000000;
                p.r[6] = 0x00003FFF;
                p.r[5] = 0x00000200;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F837];
                cur_pc = 0x80146D24;
            }
            0x80146D24 => {
                cyc += 11;
                                p.w16(p.r[3], 0u32 as u16);
                p.w16(p.r[3].wrapping_add(0x00000002), 0u32 as u16);
                p.w16(p.r[3].wrapping_add(0x00000004), p.r[6] as u16);
                p.w16(p.r[3].wrapping_add(0x00000006), p.r[5] as u16);
                p.w16(p.r[3].wrapping_add(0x00000008), 0u32 as u16);
                p.w16(p.r[3].wrapping_add(0x0000000A), 0u32 as u16);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 24 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x80146D24 } else { 0x80146D50 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80146D50 => {
                cyc += 16;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F837];
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000188)) as u32;
                                p.r[2] = 0x0000FFFF;
                p.w16(p.r[3].wrapping_add(0x00000188), p.r[2] as u16);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x0000018A)) as u32;
                                p.r[2] = p.r[2] | 0xFF;
                p.w16(p.r[3].wrapping_add(0x0000018A), p.r[2] as u16);
                p.r[2] = 0x0000000D;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                cur_pc = 0x80146DB8;
            }
            0x80146D90 => {
                cyc += 10;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                cur_pc = 0x80146DB8;
            }
            0x80146DB8 => {
                cyc += 6;
                                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000000D;
                cur_pc = if b_taken { 0x80146D90 } else { 0x80146DD0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80146DD0 => {
                cyc += 4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                cur_pc = 0x80146E08;
            }
            0x80146DE0 => {
                cyc += 10;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                cur_pc = 0x80146E08;
            }
            0x80146E08 => {
                cyc += 6;
                                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000000D;
                cur_pc = if b_taken { 0x80146DE0 } else { 0x80146E20 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80146E20 => {
                cyc += 4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                cur_pc = 0x80146E58;
            }
            0x80146E30 => {
                cyc += 10;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                cur_pc = 0x80146E58;
            }
            0x80146E58 => {
                cyc += 6;
                                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000000D;
                cur_pc = if b_taken { 0x80146E30 } else { 0x80146E70 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80146E70 => {
                cyc += 4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                cur_pc = 0x80146EA8;
            }
            0x80146E80 => {
                cyc += 10;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                cur_pc = 0x80146EA8;
            }
            0x80146EA8 => {
                cyc += 6;
                                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80146E80 } else { 0x80146EC0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80146EC0 => {
                cyc += 16;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F837];
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x0000018C)) as u32;
                                p.r[2] = 0x0000FFFF;
                p.w16(p.r[3].wrapping_add(0x0000018C), p.r[2] as u16);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x0000018E)) as u32;
                                p.r[2] = p.r[2] | 0xFF;
                p.w16(p.r[3].wrapping_add(0x0000018E), p.r[2] as u16);
                p.r[2] = 0x0000000D;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.cycles = cyc; p.pc = 0x80146F28; return;
            }
            0x80146F00 => {
                cyc += 10;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.cycles = cyc; p.pc = 0x80146F28; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80146f28(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80146F28 => {
                cyc += 6;
                                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000000D;
                if b_taken { p.cycles = cyc; p.pc = 0x80146F00; return; }
                cur_pc = 0x80146F40;
            }
            0x80146F40 => {
                cyc += 4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                cur_pc = 0x80146F78;
            }
            0x80146F50 => {
                cyc += 10;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                cur_pc = 0x80146F78;
            }
            0x80146F78 => {
                cyc += 6;
                                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000000D;
                cur_pc = if b_taken { 0x80146F50 } else { 0x80146F90 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80146F90 => {
                cyc += 4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                cur_pc = 0x80146FC8;
            }
            0x80146FA0 => {
                cyc += 10;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                cur_pc = 0x80146FC8;
            }
            0x80146FC8 => {
                cyc += 6;
                                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000000D;
                cur_pc = if b_taken { 0x80146FA0 } else { 0x80146FE0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80146FE0 => {
                cyc += 4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                cur_pc = 0x80147018;
            }
            0x80146FF0 => {
                cyc += 10;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                cur_pc = 0x80147018;
            }
            0x80147018 => {
                cyc += 6;
                                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x80146FF0 } else { 0x80147030 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80147030 => {
                cyc += 16;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F837];
                p.r[3] = 0x00000001;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F843, p.r[3]);
                p.r[3] = 0x0000C000;
                p.w16(p.r[4].wrapping_add(0x000001AA), p.r[3] as u16);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F844, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F845, 0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80147070 => {
                cyc += 23;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F837];
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F836] & 0xFFFF;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[5] = p.r16(p.r[3].wrapping_add(0x000001AE)) as u32;
                p.r[18] = p.r[4];
                p.w16(p.r[3].wrapping_add(0x000001A6), p.r[2] as u16);
                p.r[2] = 0x0000000D;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[20] = p.r[5] & 0x7FF;
                cur_pc = if b_taken { 0x8014710C } else { 0x801470CC };
            }
            0x801470CC => {
                cyc += 16;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801470CC } else { 0x8014710C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014710C => {
                cyc += 2;
                let b_taken = p.r[17] == 0u32;
                p.r[2] = if p.r[17] < 0x00000041 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x801472F4; return; }
                cur_pc = 0x80147114;
            }
            0x80147114 => {
                cyc += 1;
                p.r[19] = 0x0000000D;
                cur_pc = 0x80147118;
            }
            0x80147118 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[17];
                cur_pc = if b_taken { 0x80147124 } else { 0x80147120 };
            }
            0x80147120 => {
                cyc += 1;
                p.r[16] = 0x00000040;
                cur_pc = 0x80147124;
            }
            0x80147124 => {
                cyc += 2;
                let b_taken = (p.r[16] as i32) <= 0;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x80147150 } else { 0x8014712C };
            }
            0x8014712C => {
                cyc += 2;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F837];
                cur_pc = 0x80147134;
            }
            0x80147134 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[18]) as u32;
                p.r[18] = p.r[18].wrapping_add(0x00000002);
                p.r[3] = p.r[3].wrapping_add(0x00000002);
                p.w16(p.r[4].wrapping_add(0x000001A8), p.r[2] as u16);
                p.r[2] = if (p.r[3] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80147134 } else { 0x80147150 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80147150 => {
                cyc += 12;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F837];
                                p.r[4] = p.r16(p.r[3].wrapping_add(0x000001AA)) as u32;
                                p.r[2] = p.r[4] & 0xFFCF;
                p.r[4] = p.r[2] | 0x10;
                p.w16(p.r[3].wrapping_add(0x000001AA), p.r[4] as u16);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                cur_pc = 0x801471A8;
            }
            0x80147180 => {
                cyc += 10;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                cur_pc = 0x801471A8;
            }
            0x801471A8 => {
                cyc += 6;
                                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80147180 } else { 0x801471C0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801471C0 => {
                cyc += 9;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F837];
                                p.r[2] = p.r16(p.r[2].wrapping_add(0x000001AE)) as u32;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F835, 0u32);
                p.r[2] = p.r[2] & 0x400;
                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x80147248 } else { 0x801471E4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801471e4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801471E4 => {
                cyc += 9;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F835];
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F835, p.r[2]);
                p.r[2] = if (p.r[2] as i32) < 5001 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80147228 } else { 0x80147208 };
            }
            0x80147208 => {
                cyc += 6;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0D98;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800D0DB8;
                p.r[31] = 0x80147220;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x80147220 => {
                cyc += 2;
                cur_pc = 0x80147248;
            }
            0x80147228 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F837];
                                p.r[2] = p.r16(p.r[2].wrapping_add(0x000001AE)) as u32;
                                p.r[2] = p.r[2] & 0x400;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801471E4 } else { 0x80147248 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80147248 => {
                cyc += 4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                cur_pc = 0x80147280;
            }
            0x80147258 => {
                cyc += 10;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                cur_pc = 0x80147280;
            }
            0x80147280 => {
                cyc += 6;
                                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80147258 } else { 0x80147298 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80147298 => {
                cyc += 4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                cur_pc = 0x801472D0;
            }
            0x801472A8 => {
                cyc += 10;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                cur_pc = 0x801472D0;
            }
            0x801472D0 => {
                cyc += 6;
                                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801472A8 } else { 0x801472E8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801472E8 => {
                cyc += 3;
                p.r[17] = p.r[17].wrapping_sub(p.r[16]);
                let b_taken = p.r[17] != 0u32;
                p.r[2] = if p.r[17] < 0x00000041 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x80147118; return; }
                cur_pc = 0x801472F4;
            }
            0x801472F4 => {
                cyc += 14;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F837];
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x000001AA)) as u32;
                                p.r[4] = p.r[4] & 0xFFCF;
                p.w16(p.r[2].wrapping_add(0x000001AA), p.r[4] as u16);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x000001AE)) as u32;
                p.r[5] = p.r[20] & 0xFFFF;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F835, 0u32);
                p.r[2] = p.r[2] & 0x7FF;
                let b_taken = p.r[2] == p.r[5];
                cur_pc = if b_taken { 0x80147390 } else { 0x8014732C };
            }
            0x8014732C => {
                cyc += 9;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F835];
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F835, p.r[2]);
                p.r[2] = if (p.r[2] as i32) < 5001 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80147370 } else { 0x80147350 };
            }
            0x80147350 => {
                cyc += 6;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0D98;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800D0DCC;
                p.r[31] = 0x80147368;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x80147368 => {
                cyc += 2;
                cur_pc = 0x80147390;
            }
            0x80147370 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F837];
                                p.r[2] = p.r16(p.r[2].wrapping_add(0x000001AE)) as u32;
                                p.r[2] = p.r[2] & 0x7FF;
                let b_taken = p.r[2] != p.r[5];
                cur_pc = if b_taken { 0x8014732C } else { 0x80147390 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80147390 => {
                cyc += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801473B4 => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F84A];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                if b_taken { p.cycles = cyc; p.pc = 0x801474BC; return; }
                cur_pc = 0x801473C8;
            }
            0x801473C8 => {
                cyc += 5;
                p.r[2] = 0x0000000D;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                cur_pc = 0x80147404;
            }
            0x801473DC => {
                cyc += 10;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                cur_pc = 0x80147404;
            }
            0x80147404 => {
                cyc += 6;
                                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000000D;
                cur_pc = if b_taken { 0x801473DC } else { 0x8014741C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014741C => {
                cyc += 4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                cur_pc = 0x80147454;
            }
            0x8014742C => {
                cyc += 10;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                cur_pc = 0x80147454;
            }
            0x80147454 => {
                cyc += 6;
                                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000000D;
                if !b_taken { p.cycles = cyc; p.pc = 0x8014746C; return; }
                cur_pc = 0x8014742C;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014746c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014746C => {
                cyc += 4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                cur_pc = 0x801474A4;
            }
            0x8014747C => {
                cyc += 10;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                cur_pc = 0x801474A4;
            }
            0x801474A4 => {
                cyc += 6;
                                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8014747C } else { 0x801474BC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801474BC => {
                cyc += 12;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F837];
                                p.r[2] = p.r16(p.r[4].wrapping_add(0x000001AA)) as u32;
                                p.r[2] = p.r[2] & 0xFFCF;
                p.w16(p.r[4].wrapping_add(0x000001AA), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x000001AA)) as u32;
                                p.r[2] = p.r[2] & 0x30;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x80147514 } else { 0x801474EC };
            }
            0x801474EC => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                cur_pc = 0x801474F0;
            }
            0x801474F0 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 3841 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80147514 } else { 0x801474FC };
            }
            0x801474FC => {
                cyc += 5;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x000001AA)) as u32;
                                p.r[2] = p.r[2] & 0x30;
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x801474F0 } else { 0x80147510 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80147510 => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                cur_pc = 0x80147514;
            }
            0x80147514 => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F844];
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0xF0000000;
                cur_pc = if b_taken { 0x80147544 } else { 0x80147528 };
            }
            0x80147528 => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F844];
                                let j_tgt = p.r[2];
                p.r[31] = 0x8014753C;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014753C => {
                cyc += 2;
                cur_pc = 0x80147550;
            }
            0x80147544 => {
                cyc += 3;
                p.r[4] = p.r[4] | 0x9;
                p.r[31] = 0x80147550;
                p.r[5] = 0x00000020;
                p.cycles = cyc; p.pc = 0x80147C10; return;
            }
            0x80147550 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80147560 => {
                cyc += 12;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F837];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.w16(p.r[2].wrapping_add(0x000001A6), p.r[5] as u16);
                p.r[2] = 0x0000000D;
                p.w32(p.r[29].wrapping_add(0x00000004), p.r[2]);
                p.w32(p.r[29], 0u32);
                p.r[2] = p.r32(p.r[29]);
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[7] = p.r[4];
                cur_pc = if b_taken { 0x801475D0 } else { 0x80147590 };
            }
            0x80147590 => {
                cyc += 16;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000004));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[29]);
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29], p.r[2]);
                p.r[2] = p.r32(p.r[29]);
                                p.r[2] = p.r32(p.r[29]);
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80147590 } else { 0x801475D0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801475D0 => {
                cyc += 5;
                p.r[2] = 0x0000000D;
                p.w32(p.r[29].wrapping_add(0x00000004), p.r[2]);
                p.w32(p.r[29], 0u32);
                cur_pc = 0x8014760C;
            }
            0x801475E4 => {
                cyc += 10;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000004));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[29]);
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29], p.r[2]);
                p.r[2] = p.r32(p.r[29]);
                cur_pc = 0x8014760C;
            }
            0x8014760C => {
                cyc += 6;
                                p.r[2] = p.r32(p.r[29]);
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801475E4 } else { 0x80147624 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80147624 => {
                cyc += 12;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F837];
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x000001AA)) as u32;
                                p.r[2] = p.r[2] | 0x30;
                p.w16(p.r[3].wrapping_add(0x000001AA), p.r[2] as u16);
                p.r[2] = 0x0000000D;
                p.w32(p.r[29].wrapping_add(0x00000004), p.r[2]);
                p.w32(p.r[29], 0u32);
                cur_pc = 0x8014767C;
            }
            0x80147654 => {
                cyc += 10;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000004));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[29]);
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29], p.r[2]);
                p.r[2] = p.r32(p.r[29]);
                cur_pc = 0x8014767C;
            }
            0x8014767C => {
                cyc += 6;
                                p.r[2] = p.r32(p.r[29]);
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000000D;
                cur_pc = if b_taken { 0x80147654 } else { 0x80147694 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80147694 => {
                cyc += 4;
                p.w32(p.r[29].wrapping_add(0x00000004), p.r[2]);
                p.w32(p.r[29], 0u32);
                cur_pc = 0x801476CC;
            }
            0x801476A4 => {
                cyc += 10;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000004));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[29]);
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29], p.r[2]);
                p.r[2] = p.r32(p.r[29]);
                cur_pc = 0x801476CC;
            }
            0x801476CC => {
                cyc += 6;
                                p.r[2] = p.r32(p.r[29]);
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0xF0FF0000;
                if !b_taken { p.cycles = cyc; p.pc = 0x801476E4; return; }
                cur_pc = 0x801476A4;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801476e4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801476E4 => {
                cyc += 27;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F83C];
                p.r[3] = p.r[3] | 0xFFFF;
                p.r[2] = p.r32(p.r[4]);
                p.r[5] = 0x01000000;
                p.r[2] = p.r[2] & p.r[3];
                p.r[3] = 0x22000000;
                p.r[2] = p.r[2] | p.r[3];
                p.w32(p.r[4], p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F838];
                p.r[5] = 0x01000200;
                p.w32(p.r[2], p.r[7]);
                p.r[2] = p.r[6] << 16;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F839];
                p.r[2] = p.r[2] | 0x10;
                p.w32(p.r[3], p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F83A];
                p.r[2] = 0x00000001;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F84A, p.r[2]);
                p.w32(p.r[3], p.r[5]);
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80147750 => {
                cyc += 8;
                p.w32(p.r[29].wrapping_add(0x00000008), p.r[6]);
                p.r[6] = p.r[29].wrapping_add(0x00000004);
                p.w32(p.r[29].wrapping_add(0x0000000C), p.r[7]);
                p.r[7] = 0x00000001;
                p.w32(p.r[29], p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000004), p.r[5]);
                let b_taken = p.r[4] == p.r[7];
                p.w32(p.r[29], p.r[4]);
                cur_pc = if b_taken { 0x801477D4 } else { 0x80147770 };
            }
            0x80147770 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8014778C } else { 0x8014777C };
            }
            0x8014777C => {
                cyc += 2;
                let b_taken = p.r[4] == 0u32;
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x80147844 } else { 0x80147784 };
            }
            0x80147784 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x801479F0; return;
            }
            0x8014778C => {
                cyc += 3;
                p.r[2] = 0x00000002;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x00000003;
                cur_pc = if b_taken { 0x801477A8 } else { 0x80147798 };
            }
            0x80147798 => {
                cyc += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x801478B0 } else { 0x801477A0 };
            }
            0x801477A0 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x801479F0; return;
            }
            0x801477A8 => {
                cyc += 11;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000004));
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F840];
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F837];
                p.r[2] = p.r[4] >> (p.r[2] & 31);
                p.r[1] = 0x80180000;
                p.w16_ram(0x5F836, 0, p.r[2] as u16);
                p.w16(p.r[3].wrapping_add(0x000001A6), p.r[2] as u16);
                p.r[2] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801479F0; return;
            }
            0x801477D4 => {
                cyc += 10;
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x5F837];
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F836] & 0xFFFF;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x000001A6)) as u32;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F84A, 0u32);
                p.r[2] = p.r[2] & 0xFFFF;
                let b_taken = p.r[2] == p.r[4];
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x8014781C } else { 0x801477FC };
            }
            0x801477FC => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                cur_pc = 0x80147800;
            }
            0x80147800 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 3841 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFFFFE;
                if b_taken { p.cycles = cyc; p.pc = 0x801479F0; return; }
                cur_pc = 0x8014780C;
            }
            0x8014780C => {
                cyc += 4;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x000001A6)) as u32;
                                let b_taken = p.r[2] != p.r[4];
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x80147800 } else { 0x8014781C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014781C => {
                cyc += 10;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F837];
                                p.r[4] = p.r16(p.r[3].wrapping_add(0x000001AA)) as u32;
                                p.r[2] = p.r[4] & 0xFFCF;
                p.r[4] = p.r[2] | 0x20;
                p.w16(p.r[3].wrapping_add(0x000001AA), p.r[4] as u16);
                p.r[2] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801479F0; return;
            }
            0x80147844 => {
                cyc += 10;
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x5F837];
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F836] & 0xFFFF;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x000001A6)) as u32;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F84A, p.r[7]);
                p.r[2] = p.r[2] & 0xFFFF;
                let b_taken = p.r[2] == p.r[4];
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x8014788C } else { 0x8014786C };
            }
            0x8014786C => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                cur_pc = 0x80147870;
            }
            0x80147870 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 3841 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFFFFE;
                if b_taken { p.cycles = cyc; p.pc = 0x801479F0; return; }
                cur_pc = 0x8014787C;
            }
            0x8014787C => {
                cyc += 4;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x000001A6)) as u32;
                                let b_taken = p.r[2] != p.r[4];
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x80147870 } else { 0x8014788C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014788C => {
                cyc += 9;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F837];
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x000001AA)) as u32;
                                p.r[4] = p.r[4] | 0x30;
                p.w16(p.r[2].wrapping_add(0x000001AA), p.r[4] as u16);
                p.r[2] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801479F0; return;
            }
            0x801478B0 => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F84A];
                                let b_taken = p.r[2] != p.r[7];
                p.r[4] = 0x00000020;
                cur_pc = if b_taken { 0x801478C8 } else { 0x801478C4 };
            }
            0x801478C4 => {
                cyc += 1;
                p.r[4] = 0x00000030;
                cur_pc = 0x801478C8;
            }
            0x801478C8 => {
                cyc += 8;
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x5F837];
                p.r[3] = 0x00000000;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x000001AA)) as u32;
                p.r[4] = p.r[4] & 0xFFFF;
                p.r[2] = p.r[2] & 0x30;
                let b_taken = p.r[2] == p.r[4];
                p.r[3] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x80147908; return; }
                cur_pc = 0x801478E8;
            }
            0x801478E8 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 3841 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFFFFE;
                if b_taken { p.cycles = cyc; p.pc = 0x801479F0; return; }
                cur_pc = 0x801478F4;
            }
            0x801478F4 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x000001AA)) as u32;
                                p.r[2] = p.r[2] & 0x30;
                let b_taken = p.r[2] != p.r[4];
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                if !b_taken { p.cycles = cyc; p.pc = 0x80147908; return; }
                cur_pc = 0x801478E8;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80147908(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80147908 => {
                cyc += 5;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F84A];
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] != p.r[2];
                p.r[3] = 0xF0FF0000;
                cur_pc = if b_taken { 0x8014793C } else { 0x8014791C };
            }
            0x8014791C => {
                cyc += 8;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F83C];
                                p.r[2] = p.r32(p.r[4]);
                p.r[3] = p.r[3] | 0xFFFF;
                p.r[2] = p.r[2] & p.r[3];
                p.r[3] = 0x22000000;
                cur_pc = 0x80147958;
            }
            0x8014793C => {
                cyc += 7;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F83C];
                                p.r[2] = p.r32(p.r[4]);
                p.r[3] = p.r[3] | 0xFFFF;
                p.r[2] = p.r[2] & p.r[3];
                p.r[3] = 0x20000000;
                cur_pc = 0x80147958;
            }
            0x80147958 => {
                cyc += 31;
                p.r[2] = p.r[2] | p.r[3];
                p.w32(p.r[4], p.r[2]);
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                p.r[4] = p.r32(p.r[6].wrapping_add(0xFFFFFFFC));
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x5F838];
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F84B, p.r[4]);
                p.r[4] = p.r32(p.r[6]);
                p.r[6] = 0x01000000;
                p.r[3] = p.r[4] >> 6;
                p.r[2] = p.r[4] & 0x3F;
                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F84B];
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F84C, p.r[3]);
                p.w32(p.r[5], p.r[4]);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F84C];
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F839];
                p.r[2] = p.r[2] << 16;
                p.r[2] = p.r[2] | 0x10;
                p.w32(p.r[3], p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F84A];
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] != p.r[2];
                p.r[6] = 0x01000201;
                cur_pc = if b_taken { 0x801479DC } else { 0x801479D4 };
            }
            0x801479D4 => {
                cyc += 2;
                p.r[6] = 0x01000000;
                p.r[6] = 0x01000200;
                cur_pc = 0x801479DC;
            }
            0x801479DC => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F83A];
                                p.w32(p.r[2], p.r[6]);
                p.r[2] = 0x00000000;
                cur_pc = 0x801479F0;
            }
            0x801479F0 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801479F8 => {
                cyc += 9;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F83D];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5];
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                cur_pc = if b_taken { 0x80147A58 } else { 0x80147A1C };
            }
            0x80147A1C => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F836] & 0xFFFF;
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x5F840];
                p.r[4] = 0x00000002;
                p.r[31] = 0x80147A38;
                p.r[5] = p.r[2] << (p.r[5] & 31);
                p.cycles = cyc; p.pc = 0x80147750; return;
            }
            0x80147A38 => {
                cyc += 2;
                p.r[31] = 0x80147A40;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80147750; return;
            }
            0x80147A40 => {
                cyc += 4;
                p.r[4] = 0x00000003;
                p.r[5] = p.r[17];
                p.r[31] = 0x80147A50;
                p.r[6] = p.r[16];
                p.cycles = cyc; p.pc = 0x80147750; return;
            }
            0x80147A50 => {
                cyc += 2;
                p.r[2] = p.r[16];
                cur_pc = 0x80147A68;
            }
            0x80147A58 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x80147A64;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80147070; return;
            }
            0x80147A64 => {
                cyc += 1;
                p.r[2] = p.r[16];
                cur_pc = 0x80147A68;
            }
            0x80147A68 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80147A80 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5];
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F836] & 0xFFFF;
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x5F840];
                p.r[4] = 0x00000002;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x80147AB4;
                p.r[5] = p.r[2] << (p.r[5] & 31);
                p.cycles = cyc; p.pc = 0x80147750; return;
            }
            0x80147AB4 => {
                cyc += 2;
                p.r[31] = 0x80147ABC;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80147750; return;
            }
            0x80147ABC => {
                cyc += 4;
                p.r[4] = 0x00000003;
                p.r[5] = p.r[17];
                p.r[31] = 0x80147ACC;
                p.r[6] = p.r[16];
                p.cycles = cyc; p.pc = 0x80147750; return;
            }
            0x80147ACC => {
                cyc += 7;
                p.r[2] = p.r[16];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80147AE8 => {
                cyc += 2;
                let b_taken = p.r[6] != 0u32;
                p.r[2] = p.r[4] << 1;
                cur_pc = if b_taken { 0x80147B0C } else { 0x80147AF0 };
            }
            0x80147AF0 => {
                cyc += 7;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F837];
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[2], p.r[5] as u16);
                cur_pc = 0x80147B28;
            }
            0x80147B0C => {
                cyc += 7;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F837];
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F840];
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = p.r[5] >> (p.r[3] & 31);
                p.w16(p.r[2], p.r[3] as u16);
                cur_pc = 0x80147B28;
            }
            0x80147B28 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80147B30 => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F83F];
                                let b_taken = p.r[2] == 0u32;
                p.r[6] = p.r[4];
                p.cycles = cyc; p.pc = if b_taken { 0x80147B84 } else { 0x80147B44 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80147b44(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80147B44 => {
                cyc += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F841];
                                p.op_divu(p.r[5], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x80147B60 } else { 0x80147B5C };
            }
            0x80147B5C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80147B5C); return;
            }
            0x80147B60 => {
                cyc += 4;
                p.r[2] = p.hi;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80147B84 } else { 0x80147B70 };
            }
            0x80147B70 => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F842];
                p.r[5] = p.r[5].wrapping_add(p.r[4]);
                p.r[2] = !p.r[2];
                p.r[5] = p.r[5] & p.r[2];
                cur_pc = 0x80147B84;
            }
            0x80147B84 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F840];
                                p.r[7] = p.r[5] >> (p.r[2] & 31);
                p.r[2] = 0xFFFFFFFE;
                let b_taken = p.r[6] == p.r[2];
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x80147BB0 } else { 0x80147BA0 };
            }
            0x80147BA0 => {
                cyc += 2;
                let b_taken = p.r[6] != p.r[2];
                p.r[2] = p.r[5];
                cur_pc = if b_taken { 0x80147BB8 } else { 0x80147BA8 };
            }
            0x80147BA8 => {
                cyc += 2;
                p.r[2] = p.r[7] & 0xFFFF;
                cur_pc = 0x80147BCC;
            }
            0x80147BB0 => {
                cyc += 2;
                p.r[2] = p.r[5];
                cur_pc = 0x80147BCC;
            }
            0x80147BB8 => {
                cyc += 5;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F837];
                p.r[3] = p.r[6] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w16(p.r[3], p.r[7] as u16);
                cur_pc = 0x80147BCC;
            }
            0x80147BCC => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80147BD4 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F837];
                p.r[4] = p.r[4] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = 0xFFFFFFFF;
                p.r[4] = p.r16(p.r[4]) as u32;
                let b_taken = p.r[5] == p.r[2];
                cur_pc = if b_taken { 0x80147C04 } else { 0x80147BF4 };
            }
            0x80147BF4 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F840];
                p.r[2] = p.r[4] << (p.r[2] & 31);
                cur_pc = 0x80147C08;
            }
            0x80147C04 => {
                cyc += 1;
                p.r[2] = p.r[4];
                cur_pc = 0x80147C08;
            }
            0x80147C08 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80147C10 => {
                cyc += 3;
                p.r[10] = 0x000000B0;
                let j_tgt = p.r[10];
                p.r[9] = 0x00000007;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80147C20 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80147C34;
                p.r[16] = p.r[4];
                p.cycles = cyc; p.pc = 0x801452F0; return;
            }
            0x80147C34 => {
                cyc += 2;
                p.r[31] = 0x80147C3C;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80146B28; return;
            }
            0x80147C3C => {
                cyc += 2;
                p.r[31] = 0x80147C44;
                p.cycles = cyc; p.pc = 0x80147CC4; return;
            }
            0x80147C44 => {
                cyc += 21;
                p.r[4] = 0x000000D1;
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x5F969];
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F84F, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F850, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F852, 0u32);
                p.r[1] = 0x80180000;
                p.w16_ram(0x5F853, 0, 0u32 as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x5F853, 16, 0u32 as u16);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F854, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F855, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F856, p.r[5]);
                p.r[31] = 0x80147C98;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80147AE8; return;
            }
            0x80147C98 => {
                cyc += 11;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F84E, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F83D, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F863, 0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80147CC4 => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F965];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                if b_taken { p.cycles = cyc; p.pc = 0x80147D38; return; }
                cur_pc = 0x80147CD8;
            }
            0x80147CD8 => {
                cyc += 5;
                p.r[2] = 0x00000001;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F965, p.r[2]);
                p.r[31] = 0x80147CEC;
                p.cycles = cyc; p.pc = 0x80145E80; return;
            }
            0x80147CEC => {
                cyc += 6;
                p.r[4] = 0x80140000;
                p.r[4] = 0x801473B4;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F84D, 0u32);
                p.r[31] = 0x80147D04;
                p.cycles = cyc; p.pc = 0x80147D68; return;
            }
            0x80147D04 => {
                cyc += 6;
                p.r[4] = 0xF0000000;
                p.r[4] = 0xF0000009;
                p.r[5] = 0x00000020;
                p.r[6] = 0x00002000;
                p.r[31] = 0x80147D1C;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80147D48; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80147d1c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80147D1C => {
                cyc += 5;
                p.r[4] = p.r[2];
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F864, p.r[4]);
                p.r[31] = 0x80147D30;
                p.cycles = cyc; p.pc = 0x80147D58; return;
            }
            0x80147D30 => {
                cyc += 2;
                p.r[31] = 0x80147D38;
                p.cycles = cyc; p.pc = 0x80145E90; return;
            }
            0x80147D38 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80147D48 => {
                cyc += 3;
                p.r[10] = 0x000000B0;
                let j_tgt = p.r[10];
                p.r[9] = 0x00000008;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80147D58 => {
                cyc += 3;
                p.r[10] = 0x000000B0;
                let j_tgt = p.r[10];
                p.r[9] = 0x0000000C;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80147D68 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = p.r[4];
                p.r[31] = 0x80147D7C;
                p.r[4] = 0x00000004;
                p.cycles = cyc; p.pc = 0x80145350; return;
            }
            0x80147D7C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80147D8C => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F967];
                                let b_taken = (p.r[2] as i32) < 0;
                p.r[9] = 0x00000000;
                cur_pc = if b_taken { 0x80147E6C } else { 0x80147DA0 };
            }
            0x80147DA0 => {
                cyc += 8;
                p.r[12] = 0x80000000;
                p.r[10] = 0x2FFF0000;
                p.r[10] = 0x2FFFFFFF;
                p.r[11] = 0x0FFF0000;
                p.r[8] = 0x80180000;
                p.r[8] = p.ram[0x5F968];
                p.r[11] = 0x0FFFFFFF;
                p.r[7] = p.r[8];
                cur_pc = 0x80147DC0;
            }
            0x80147DC0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[7]);
                                p.r[2] = p.r[2] & p.r[12];
                let b_taken = p.r[2] == 0u32;
                p.r[6] = p.r[9].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x80147E44 } else { 0x80147DD4 };
            }
            0x80147DD4 => {
                cyc += 2;
                p.r[2] = p.r[6] << 3;
                p.r[3] = p.r[2].wrapping_add(p.r[8]);
                cur_pc = 0x80147DDC;
            }
            0x80147DDC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[3]);
                                let b_taken = p.r[2] != p.r[10];
                p.r[3] = p.r[3].wrapping_add(0x00000008);
                cur_pc = if b_taken { 0x80147DF4 } else { 0x80147DEC };
            }
            0x80147DEC => {
                cyc += 2;
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                cur_pc = 0x80147DDC;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80147DF4 => {
                cyc += 7;
                p.r[2] = p.r[6] << 3;
                p.r[5] = p.r[2].wrapping_add(p.r[8]);
                p.r[3] = p.r32(p.r[5]);
                                p.r[2] = p.r[3] & p.r[12];
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] & p.r[11];
                cur_pc = if b_taken { 0x80147E44 } else { 0x80147E10 };
            }
            0x80147E10 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[7]);
                p.r[4] = p.r32(p.r[7].wrapping_add(0x00000004));
                p.r[3] = p.r[3] & p.r[11];
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80147E44 } else { 0x80147E28 };
            }
            0x80147E28 => {
                cyc += 7;
                p.w32(p.r[5], p.r[10]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[2]);
                cur_pc = 0x80147E4C;
            }
            0x80147E44 => {
                cyc += 2;
                p.r[7] = p.r[7].wrapping_add(0x00000008);
                p.r[9] = p.r[9].wrapping_add(0x00000001);
                cur_pc = 0x80147E4C;
            }
            0x80147E4C => {
                cyc += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F967];
                                p.r[2] = if (p.r[2] as i32) < (p.r[9] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80147DC0 } else { 0x80147E64 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80147E64 => {
                cyc += 2;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F967];
                cur_pc = 0x80147E6C;
            }
            0x80147E6C => {
                cyc += 3;
                                let b_taken = (p.r[2] as i32) < 0;
                p.r[9] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x80147EB0; return; }
                cur_pc = 0x80147E78;
            }
            0x80147E78 => {
                cyc += 5;
                p.r[5] = 0x2FFF0000;
                p.r[5] = 0x2FFFFFFF;
                p.r[4] = p.r[2];
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F968];
                cur_pc = 0x80147E8C;
            }
            0x80147E8C => {
                cyc += 5;
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000004));
                                let b_taken = p.r[2] != 0u32;
                p.r[9] = p.r[9].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x80147EA4 } else { 0x80147EA0 };
            }
            0x80147EA0 => {
                cyc += 1;
                p.w32(p.r[3], p.r[5]);
                cur_pc = 0x80147EA4;
            }
            0x80147EA4 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[9] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000008);
                if !b_taken { p.cycles = cyc; p.pc = 0x80147EB0; return; }
                cur_pc = 0x80147E8C;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80147eb0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80147EB0 => {
                cyc += 5;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F967];
                                let b_taken = (p.r[3] as i32) < 0;
                p.r[9] = 0x00000000;
                cur_pc = if b_taken { 0x80147F78 } else { 0x80147EC4 };
            }
            0x80147EC4 => {
                cyc += 6;
                p.r[14] = 0x40000000;
                p.r[12] = 0x0FFF0000;
                p.r[13] = 0x80180000;
                p.r[13] = p.ram[0x5F968];
                p.r[12] = 0x0FFFFFFF;
                p.r[10] = p.r[13];
                cur_pc = 0x80147EDC;
            }
            0x80147EDC => {
                cyc += 5;
                p.r[2] = p.r32(p.r[10]);
                                p.r[2] = p.r[2] & p.r[14];
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80147F78 } else { 0x80147EF0 };
            }
            0x80147EF0 => {
                cyc += 4;
                p.r[6] = p.r[9].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < (p.r[6] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[6] << 3;
                cur_pc = if b_taken { 0x80147F60 } else { 0x80147F00 };
            }
            0x80147F00 => {
                cyc += 4;
                p.r[8] = p.r[10];
                p.r[11] = 0x80180000;
                p.r[11] = p.ram[0x5F967];
                p.r[4] = p.r[2].wrapping_add(p.r[13]);
                cur_pc = 0x80147F10;
            }
            0x80147F10 => {
                cyc += 5;
                p.r[5] = p.r32(p.r[4]);
                                p.r[2] = p.r[5] & p.r[14];
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[5] & p.r[12];
                cur_pc = if b_taken { 0x80147F60 } else { 0x80147F24 };
            }
            0x80147F24 => {
                cyc += 6;
                p.r[7] = p.r32(p.r[8]);
                                p.r[3] = p.r[7] & p.r[12];
                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x80147F54 } else { 0x80147F3C };
            }
            0x80147F3C => {
                cyc += 6;
                p.w32(p.r[8], p.r[5]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x00000004));
                p.w32(p.r[8].wrapping_add(0x00000004), p.r[2]);
                p.w32(p.r[4], p.r[7]);
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[3]);
                cur_pc = 0x80147F54;
            }
            0x80147F54 => {
                cyc += 3;
                p.r[2] = if (p.r[11] as i32) < (p.r[6] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000008);
                cur_pc = if b_taken { 0x80147F10 } else { 0x80147F60 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80147F60 => {
                cyc += 6;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F967];
                p.r[9] = p.r[9].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < (p.r[9] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[10] = p.r[10].wrapping_add(0x00000008);
                cur_pc = if b_taken { 0x80147EDC } else { 0x80147F78 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80147F78 => {
                cyc += 5;
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x5F967];
                                let b_taken = (p.r[5] as i32) < 0;
                p.r[9] = 0x00000000;
                cur_pc = if b_taken { 0x80147FFC } else { 0x80147F8C };
            }
            0x80147F8C => {
                cyc += 6;
                p.r[8] = 0x40000000;
                p.r[7] = 0x2FFF0000;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x5F968];
                p.r[7] = 0x2FFFFFFF;
                p.r[4] = p.r[6];
                cur_pc = 0x80147FA4;
            }
            0x80147FA4 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[4]);
                                p.r[2] = p.r[3] & p.r[8];
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80147FFC } else { 0x80147FB8 };
            }
            0x80147FB8 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[7];
                p.r[2] = p.r[5] << 3;
                cur_pc = if b_taken { 0x80147FE4 } else { 0x80147FC0 };
            }
            0x80147FC0 => {
                cyc += 9;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[3] = p.r32(p.r[2]);
                                p.w32(p.r[4], p.r[3]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F967, p.r[9]);
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[2]);
                cur_pc = 0x80147FFC;
            }
            0x80147FE4 => {
                cyc += 6;
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x5F967];
                p.r[9] = p.r[9].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < (p.r[9] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000008);
                cur_pc = if b_taken { 0x80147FA4 } else { 0x80147FFC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80147FFC => {
                cyc += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F967];
                                p.r[9] = p.r[2].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[9] as i32) < 0;
                p.r[2] = p.r[9] << 3;
                p.cycles = cyc; p.pc = if b_taken { 0x80148084 } else { 0x80148014 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

