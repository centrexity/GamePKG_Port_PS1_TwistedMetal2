// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800F0F80 {
        if v_pc < 0x800F0634 {
            if v_pc >= 0x800F001C && v_pc <= 0x800F017C { f_800f001c(p); return; }
            if v_pc >= 0x800F0184 && v_pc <= 0x800F029C { f_800f0184(p); return; }
            if v_pc >= 0x800F02B8 && v_pc <= 0x800F0494 { f_800f02b8(p); return; }
            if v_pc >= 0x800F049C && v_pc <= 0x800F062C { f_800f049c(p); return; }
        } else {
            if v_pc >= 0x800F0634 && v_pc <= 0x800F0760 { f_800f0634(p); return; }
            if v_pc >= 0x800F0768 && v_pc <= 0x800F0888 { f_800f0768(p); return; }
            if v_pc >= 0x800F0898 && v_pc <= 0x800F0B78 { f_800f0898(p); return; }
            if v_pc >= 0x800F0B7C && v_pc <= 0x800F0D50 { f_800f0b7c(p); return; }
            if v_pc >= 0x800F0D68 && v_pc <= 0x800F0F44 { f_800f0d68(p); return; }
        }
    } else {
        if v_pc < 0x800F1634 {
            if v_pc >= 0x800F0F80 && v_pc <= 0x800F113C { f_800f0f80(p); return; }
            if v_pc >= 0x800F1144 && v_pc <= 0x800F1280 { f_800f1144(p); return; }
            if v_pc >= 0x800F1284 && v_pc <= 0x800F1458 { f_800f1284(p); return; }
            if v_pc >= 0x800F146C && v_pc <= 0x800F1608 { f_800f146c(p); return; }
        } else {
            if v_pc >= 0x800F1634 && v_pc <= 0x800F18AC { f_800f1634(p); return; }
            if v_pc >= 0x800F18C0 && v_pc <= 0x800F1A9C { f_800f18c0(p); return; }
            if v_pc >= 0x800F1AA8 && v_pc <= 0x800F1C64 { f_800f1aa8(p); return; }
            if v_pc >= 0x800F1C80 && v_pc <= 0x800F1ED8 { f_800f1c80(p); return; }
            if v_pc >= 0x800F1EE4 && v_pc <= 0x800F1FFC { f_800f1ee4(p); return; }
        }
    }
    p.on_uncompiled();
}

pub fn f_800f001c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F001C => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                cur_pc = 0x800F0020;
            }
            0x800F0020 => {
                cyc += 1;
                p.r[7] = ((p.r[2] as i32) >> 12) as u32;
                cur_pc = 0x800F0024;
            }
            0x800F0024 => {
                cyc += 2;
                let b_taken = (p.r[8] as i32) < 0;
                p.r[4] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x800F0274; return; }
                cur_pc = 0x800F002C;
            }
            0x800F002C => {
                cyc += 2;
                let b_taken = (p.r[7] as i32) < 0;
                p.r[2] = p.r[4] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x800F0278; return; }
                cur_pc = 0x800F0034;
            }
            0x800F0034 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[11]);
                                p.r[2] = if (p.r[2] as i32) < (p.r[8] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[10] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x800F0274; return; }
                cur_pc = 0x800F0048;
            }
            0x800F0048 => {
                cyc += 6;
                p.r[9] = p.r[3].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[9]);
                                p.r[2] = if (p.r[2] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[4] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x800F0278; return; }
                cur_pc = 0x800F0060;
            }
            0x800F0060 => {
                cyc += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[10]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAA83)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F00EC } else { 0x800F0078 };
            }
            0x800F0078 => {
                cyc += 7;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[10]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAA83)) as u32;
                p.r[3] = 0x00000002;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800F00F4 } else { 0x800F0094 };
            }
            0x800F0094 => {
                cyc += 10;
                p.r[2] = p.r32(p.r[9]);
                                p.op_mult(p.r[8], p.r[2]);
                p.r[2] = p.r32(p.r[11]);
                p.r[3] = p.lo;
                                                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F00C0 } else { 0x800F00BC };
            }
            0x800F00BC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F00BC); return;
            }
            0x800F00C0 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800F00D8 } else { 0x800F00CC };
            }
            0x800F00CC => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x800F00D8 } else { 0x800F00D4 };
            }
            0x800F00D4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F00D4); return;
            }
            0x800F00D8 => {
                cyc += 5;
                p.r[2] = p.lo;
                                p.r[2] = if (p.r[2] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[4] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x800F0278; return; }
                cur_pc = 0x800F00EC;
            }
            0x800F00EC => {
                cyc += 2;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800F0274; return;
            }
            0x800F00F4 => {
                cyc += 7;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[10]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAA83)) as u32;
                p.r[3] = 0x00000001;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x800F0274; return; }
                cur_pc = 0x800F0110;
            }
            0x800F0110 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[11]);
                                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800F0124 } else { 0x800F0120 };
            }
            0x800F0120 => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000003);
                cur_pc = 0x800F0124;
            }
            0x800F0124 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[9]);
                p.r[9] = ((p.r[3] as i32) >> 2) as u32;
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = ((p.r[2] as i32) >> 1) as u32;
                p.r[2] = if (p.r[8] as i32) < (p.r[9] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[4] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800F01DC; return; }
                cur_pc = 0x800F0144;
            }
            0x800F0144 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F0194; return; }
                cur_pc = 0x800F014C;
            }
            0x800F014C => {
                cyc += 8;
                p.r[7] = p.r[7].wrapping_sub(p.r[4]);
                p.op_mult(p.r[7], p.r[9]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x800F0170 } else { 0x800F016C };
            }
            0x800F016C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F016C); return;
            }
            0x800F0170 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                if b_taken { p.cycles = cyc; p.pc = 0x800F0188; return; }
                cur_pc = 0x800F017C;
            }
            0x800F017C => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                p.cycles = cyc; p.pc = if b_taken { 0x800F0188 } else { 0x800F0184 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f0184(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F0184 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F0184); return;
            }
            0x800F0188 => {
                cyc += 3;
                p.r[2] = p.lo;
                p.r[2] = if (p.r[2] as i32) < (p.r[8] as i32) { 1 } else { 0 };
                cur_pc = 0x800F0270;
            }
            0x800F0194 => {
                cyc += 8;
                p.r[2] = p.r[4].wrapping_sub(p.r[7]);
                p.op_mult(p.r[2], p.r[9]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x800F01B8 } else { 0x800F01B4 };
            }
            0x800F01B4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F01B4); return;
            }
            0x800F01B8 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800F01D0 } else { 0x800F01C4 };
            }
            0x800F01C4 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800F01D0 } else { 0x800F01CC };
            }
            0x800F01CC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F01CC); return;
            }
            0x800F01D0 => {
                cyc += 3;
                p.r[2] = p.lo;
                p.r[2] = if (p.r[2] as i32) < (p.r[8] as i32) { 1 } else { 0 };
                cur_pc = 0x800F0270;
            }
            0x800F01DC => {
                cyc += 6;
                p.r[2] = p.r32(p.r[11]);
                                p.r[2] = p.r[2].wrapping_sub(p.r[9]);
                p.r[2] = if (p.r[8] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F00EC; return; }
                cur_pc = 0x800F01F4;
            }
            0x800F01F4 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[11]);
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F0210 } else { 0x800F020C };
            }
            0x800F020C => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000003);
                cur_pc = 0x800F0210;
            }
            0x800F0210 => {
                cyc += 5;
                p.r[2] = ((p.r[2] as i32) >> 2) as u32;
                p.r[8] = p.r[8].wrapping_sub(p.r[2]);
                p.r[2] = if (p.r[7] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.op_mult(p.r[7], p.r[9]);
                cur_pc = if b_taken { 0x800F0230 } else { 0x800F0224 };
            }
            0x800F0224 => {
                cyc += 3;
                p.r[7] = p.r[7].wrapping_sub(p.r[4]);
                p.r[2] = p.r[4].wrapping_sub(p.r[7]);
                p.op_mult(p.r[2], p.r[9]);
                cur_pc = 0x800F0230;
            }
            0x800F0230 => {
                cyc += 6;
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x800F024C } else { 0x800F0248 };
            }
            0x800F0248 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F0248); return;
            }
            0x800F024C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800F0264 } else { 0x800F0258 };
            }
            0x800F0258 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800F0264 } else { 0x800F0260 };
            }
            0x800F0260 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F0260); return;
            }
            0x800F0264 => {
                cyc += 3;
                p.r[2] = p.lo;
                                p.r[2] = if (p.r[8] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                cur_pc = 0x800F0270;
            }
            0x800F0270 => {
                cyc += 1;
                p.r[4] = p.r[2];
                cur_pc = 0x800F0274;
            }
            0x800F0274 => {
                cyc += 1;
                p.r[2] = p.r[4] & 0xFF;
                cur_pc = 0x800F0278;
            }
            0x800F0278 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F029C } else { 0x800F0280 };
            }
            0x800F0280 => {
                cyc += 7;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[12]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF985C));
                                p.r[2] = if (p.r[2] as i32) < (p.r[6] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[15] = p.r[10];
                if b_taken { p.cycles = cyc; p.pc = 0x800F02B8; return; }
                cur_pc = 0x800F029C;
            }
            0x800F029C => {
                cyc += 7;
                p.r[12] = p.r[12].wrapping_add(0x0000000C);
                p.r[11] = p.r[11].wrapping_add(0x00000004);
                p.r[14] = p.r[14].wrapping_add(0x00000002);
                p.r[10] = p.r[10].wrapping_add(0x00000001);
                p.r[2] = if (p.r[10] as i32) < (p.r[24] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[13] = p.r[13].wrapping_add(0x00000002);
                p.cycles = cyc; p.pc = if b_taken { 0x800EFF78 } else { 0x800F02B8 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f02b8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F02B8 => {
                cyc += 6;
                p.r[2] = p.r[15];
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000000C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000008));
                p.r[29] = p.r[29].wrapping_add(0x00000010);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F02D0 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x800F02EC;
                p.r[17] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x800F02EC => {
                cyc += 3;
                p.r[3] = 0x00000005;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x800F030C } else { 0x800F02F8 };
            }
            0x800F02F8 => {
                cyc += 2;
                p.r[31] = 0x800F0300;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x800F0300 => {
                cyc += 3;
                p.r[3] = 0x00000006;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[17];
                cur_pc = if b_taken { 0x800F0328 } else { 0x800F030C };
            }
            0x800F030C => {
                cyc += 2;
                p.r[31] = 0x800F0314;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800F0340; return;
            }
            0x800F0314 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 480 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17];
                cur_pc = if b_taken { 0x800F0328 } else { 0x800F0320 };
            }
            0x800F0320 => {
                cyc += 2;
                p.r[17] = 0x00000001;
                p.r[2] = 0x00000001;
                cur_pc = 0x800F0328;
            }
            0x800F0328 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F0340 => {
                cyc += 21;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000046A)) as u32;
                p.r[6] = p.r32(p.r[4].wrapping_add(0x0000073C));
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000740));
                p.r[2] = p.r[2] << 16;
                p.r[8] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[8] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[8]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0xFFFF9854));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF9858));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[8]);
                p.r[3] = p.r8(p.r[1].wrapping_add(0xFFFFAA1A)) as u32;
                p.r[7] = 0x00001F40;
                p.r[6] = p.r[6].wrapping_sub(p.r[5]);
                let b_taken = p.r[3] != 0u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                cur_pc = if b_taken { 0x800F0448 } else { 0x800F0394 };
            }
            0x800F0394 => {
                cyc += 7;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[8]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAA83)) as u32;
                                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F0448 } else { 0x800F03B0 };
            }
            0x800F03B0 => {
                cyc += 12;
                p.r[3] = 0x801B0000;
                p.r[3] = 0x801A99F8;
                p.r[2] = p.r[8] << 2;
                p.r[5] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[5]);
                                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[2] = if (p.r[6] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = p.r[6];
                cur_pc = if b_taken { 0x800F03EC } else { 0x800F03E0 };
            }
            0x800F03E0 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[5]);
                                p.r[7] = p.r[2].wrapping_sub(p.r[6]);
                cur_pc = 0x800F03EC;
            }
            0x800F03EC => {
                cyc += 12;
                p.r[3] = 0x801B0000;
                p.r[3] = 0x801A9A84;
                p.r[2] = p.r[8] << 2;
                p.r[5] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[5]);
                                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[4] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                cur_pc = if b_taken { 0x800F042C } else { 0x800F041C };
            }
            0x800F041C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F0448 } else { 0x800F0424 };
            }
            0x800F0424 => {
                cyc += 2;
                p.r[7] = p.r[4];
                cur_pc = 0x800F0448;
            }
            0x800F042C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[5]);
                p.r[2] = if (p.r[4] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F0448 } else { 0x800F043C };
            }
            0x800F043C => {
                cyc += 3;
                p.r[2] = p.r32(p.r[5]);
                                p.r[7] = p.r[2].wrapping_sub(p.r[4]);
                cur_pc = 0x800F0448;
            }
            0x800F0448 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[7];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F0450 => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[31] = 0x800F0478;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x800F0478 => {
                cyc += 3;
                p.r[3] = 0x00000003;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[20] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x800F07E0; return; }
                cur_pc = 0x800F0484;
            }
            0x800F0484 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[16] = p.r[17].wrapping_add(0x000005A4);
                cur_pc = if b_taken { 0x800F0494 } else { 0x800F048C };
            }
            0x800F048C => {
                cyc += 2;
                p.r[19] = p.r[17].wrapping_add(0x000006DC);
                p.cycles = cyc; p.pc = 0x800F049C; return;
            }
            0x800F0494 => {
                cyc += 2;
                p.r[16] = p.r[17].wrapping_add(0x000005E4);
                p.r[19] = p.r[17].wrapping_add(0x0000071C);
                p.cycles = cyc; p.pc = 0x800F049C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f049c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F049C => {
                cyc += 8;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000028)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[18] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[18].wrapping_add(0xFFFFFFEF);
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[18] << 1;
                if b_taken { p.cycles = cyc; p.pc = 0x800F06A8; return; }
                cur_pc = 0x800F04BC;
            }
            0x800F04BC => {
                cyc += 13;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.r[17] = p.r[2] << 2;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000020));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFF9854));
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000024));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0xFFFF9858));
                p.r[4] = p.r[3].wrapping_sub(p.r[4]);
                p.r[31] = 0x800F04F0;
                p.r[5] = p.r[2].wrapping_sub(p.r[5]);
                p.cycles = cyc; p.pc = 0x800F0804; return;
            }
            0x800F04F0 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F051C } else { 0x800F04FC };
            }
            0x800F04FC => {
                cyc += 2;
                p.r[31] = 0x800F0504;
                p.r[4] = p.r[16].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x800F08A4; return;
            }
            0x800F0504 => {
                cyc += 2;
                p.r[31] = 0x800F050C;
                p.r[4] = p.r[16].wrapping_add(0x00000060);
                p.cycles = cyc; p.pc = 0x800F08A4; return;
            }
            0x800F050C => {
                cyc += 2;
                p.r[31] = 0x800F0514;
                p.r[4] = p.r[16].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x800F08A4; return;
            }
            0x800F0514 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800F0698; return;
            }
            0x800F051C => {
                cyc += 11;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000054));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFF9854));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000058));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0xFFFF9858));
                p.r[4] = p.r[3].wrapping_sub(p.r[4]);
                p.r[31] = 0x800F0548;
                p.r[5] = p.r[2].wrapping_sub(p.r[5]);
                p.cycles = cyc; p.pc = 0x800F0804; return;
            }
            0x800F0548 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F0564 } else { 0x800F0554 };
            }
            0x800F0554 => {
                cyc += 2;
                p.r[31] = 0x800F055C;
                p.r[4] = p.r[16].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x800F08A4; return;
            }
            0x800F055C => {
                cyc += 2;
                p.r[2] = p.r[18] << 1;
                cur_pc = 0x800F0580;
            }
            0x800F0564 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000021)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[18] << 1;
                cur_pc = if b_taken { 0x800F0580 } else { 0x800F0574 };
            }
            0x800F0574 => {
                cyc += 2;
                p.r[31] = 0x800F057C;
                p.r[4] = p.r[16].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x800F08EC; return;
            }
            0x800F057C => {
                cyc += 1;
                p.r[2] = p.r[18] << 1;
                cur_pc = 0x800F0580;
            }
            0x800F0580 => {
                cyc += 13;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.r[2] = p.r[2] << 2;
                p.r[6] = p.r32(p.r[16].wrapping_add(0x0000009C));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFF9854));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000A0));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0xFFFF9858));
                p.r[4] = p.r[6].wrapping_sub(p.r[4]);
                p.r[31] = 0x800F05B4;
                p.r[5] = p.r[3].wrapping_sub(p.r[5]);
                p.cycles = cyc; p.pc = 0x800F0804; return;
            }
            0x800F05B4 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F05D0 } else { 0x800F05C0 };
            }
            0x800F05C0 => {
                cyc += 2;
                p.r[31] = 0x800F05C8;
                p.r[4] = p.r[16].wrapping_add(0x00000060);
                p.cycles = cyc; p.pc = 0x800F08A4; return;
            }
            0x800F05C8 => {
                cyc += 2;
                p.r[2] = p.r[18] << 1;
                cur_pc = 0x800F05EC;
            }
            0x800F05D0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000069)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[18] << 1;
                cur_pc = if b_taken { 0x800F05EC } else { 0x800F05E0 };
            }
            0x800F05E0 => {
                cyc += 2;
                p.r[31] = 0x800F05E8;
                p.r[4] = p.r[16].wrapping_add(0x00000060);
                p.cycles = cyc; p.pc = 0x800F08EC; return;
            }
            0x800F05E8 => {
                cyc += 1;
                p.r[2] = p.r[18] << 1;
                cur_pc = 0x800F05EC;
            }
            0x800F05EC => {
                cyc += 13;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.r[2] = p.r[2] << 2;
                p.r[6] = p.r32(p.r[16].wrapping_add(0x000000E4));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFF9854));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000E8));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0xFFFF9858));
                p.r[4] = p.r[6].wrapping_sub(p.r[4]);
                p.r[31] = 0x800F0620;
                p.r[5] = p.r[3].wrapping_sub(p.r[5]);
                p.cycles = cyc; p.pc = 0x800F0804; return;
            }
            0x800F0620 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F063C; return; }
                cur_pc = 0x800F062C;
            }
            0x800F062C => {
                cyc += 2;
                p.r[31] = 0x800F0634;
                p.r[4] = p.r[16].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x800F08A4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f0634(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F0634 => {
                cyc += 2;
                p.r[2] = p.r[18] << 1;
                cur_pc = 0x800F0658;
            }
            0x800F063C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000B1)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[18] << 1;
                cur_pc = if b_taken { 0x800F0658 } else { 0x800F064C };
            }
            0x800F064C => {
                cyc += 2;
                p.r[31] = 0x800F0654;
                p.r[4] = p.r[16].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x800F08EC; return;
            }
            0x800F0654 => {
                cyc += 1;
                p.r[2] = p.r[18] << 1;
                cur_pc = 0x800F0658;
            }
            0x800F0658 => {
                cyc += 13;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.r[2] = p.r[2] << 2;
                p.r[6] = p.r32(p.r[16].wrapping_add(0x0000012C));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFF9854));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000130));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0xFFFF9858));
                p.r[4] = p.r[6].wrapping_sub(p.r[4]);
                p.r[31] = 0x800F068C;
                p.r[5] = p.r[3].wrapping_sub(p.r[5]);
                p.cycles = cyc; p.pc = 0x800F0804; return;
            }
            0x800F068C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F06F0 } else { 0x800F0698 };
            }
            0x800F0698 => {
                cyc += 2;
                p.r[31] = 0x800F06A0;
                p.r[4] = p.r[16].wrapping_add(0x000000F0);
                p.cycles = cyc; p.pc = 0x800F08A4; return;
            }
            0x800F06A0 => {
                cyc += 2;
                cur_pc = 0x800F0708;
            }
            0x800F06A8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000021)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F06C0 } else { 0x800F06B8 };
            }
            0x800F06B8 => {
                cyc += 2;
                p.r[31] = 0x800F06C0;
                p.r[4] = p.r[16].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x800F08EC; return;
            }
            0x800F06C0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000069)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F06D8 } else { 0x800F06D0 };
            }
            0x800F06D0 => {
                cyc += 2;
                p.r[31] = 0x800F06D8;
                p.r[4] = p.r[16].wrapping_add(0x00000060);
                p.cycles = cyc; p.pc = 0x800F08EC; return;
            }
            0x800F06D8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000B1)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F06F0 } else { 0x800F06E8 };
            }
            0x800F06E8 => {
                cyc += 2;
                p.r[31] = 0x800F06F0;
                p.r[4] = p.r[16].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x800F08EC; return;
            }
            0x800F06F0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000F9)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F0708 } else { 0x800F0700 };
            }
            0x800F0700 => {
                cyc += 2;
                p.r[31] = 0x800F0708;
                p.r[4] = p.r[16].wrapping_add(0x000000F0);
                p.cycles = cyc; p.pc = 0x800F08EC; return;
            }
            0x800F0708 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000021)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F0748 } else { 0x800F0718 };
            }
            0x800F0718 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000069)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F0748 } else { 0x800F0728 };
            }
            0x800F0728 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000B1)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F0748 } else { 0x800F0738 };
            }
            0x800F0738 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000F9)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F07E0; return; }
                cur_pc = 0x800F0748;
            }
            0x800F0748 => {
                cyc += 2;
                p.r[31] = 0x800F0750;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x800F0750 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[19].wrapping_add(0x00000020);
                if b_taken { p.cycles = cyc; p.pc = 0x800F0768; return; }
                cur_pc = 0x800F0758;
            }
            0x800F0758 => {
                cyc += 2;
                p.r[31] = 0x800F0760;
                p.r[4] = p.r[19].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x800F0760 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800F0770; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f0768(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F0768 => {
                cyc += 2;
                p.r[31] = 0x800F0770;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x800F0770 => {
                cyc += 2;
                p.r[31] = 0x800F0778;
                p.cycles = cyc; p.pc = 0x80155370; return;
            }
            0x800F0778 => {
                cyc += 2;
                p.r[31] = 0x800F0780;
                p.r[4] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D3B34; return;
            }
            0x800F0780 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[20] & 0xFF;
                cur_pc = if b_taken { 0x800F07A0 } else { 0x800F078C };
            }
            0x800F078C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000023;
                cur_pc = if b_taken { 0x800F07A0 } else { 0x800F0794 };
            }
            0x800F0794 => {
                cyc += 3;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                cur_pc = 0x800F07D8;
            }
            0x800F07A0 => {
                cyc += 2;
                p.r[31] = 0x800F07A8;
                p.cycles = cyc; p.pc = 0x80155370; return;
            }
            0x800F07A8 => {
                cyc += 2;
                p.r[31] = 0x800F07B0;
                p.r[4] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D3B34; return;
            }
            0x800F07B0 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F07E0 } else { 0x800F07BC };
            }
            0x800F07BC => {
                cyc += 2;
                p.r[31] = 0x800F07C4;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x800F07C4 => {
                cyc += 2;
                p.r[31] = 0x800F07CC;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x800F07CC => {
                cyc += 3;
                p.r[4] = 0x00000023;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                cur_pc = 0x800F07D8;
            }
            0x800F07D8 => {
                cyc += 2;
                p.r[31] = 0x800F07E0;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x800F07E0 => {
                cyc += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F0804 => {
                cyc += 4;
                p.r[2] = p.r[4].wrapping_add(0xFFFFFF0F);
                p.r[2] = if p.r[2] < 0x0000005F { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x800F0824 } else { 0x800F0814 };
            }
            0x800F0814 => {
                cyc += 4;
                p.r[2] = p.r[5].wrapping_add(0xFFFFFF0F);
                p.r[2] = if p.r[2] < 0x0000005F { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F0898; return; }
                cur_pc = 0x800F0824;
            }
            0x800F0824 => {
                cyc += 4;
                p.r[2] = p.r[4].wrapping_add(0xFFFFFFCF);
                p.r[2] = if p.r[2] < 0x0000005F { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5].wrapping_add(0xFFFFFFCF);
                cur_pc = if b_taken { 0x800F0840 } else { 0x800F0834 };
            }
            0x800F0834 => {
                cyc += 3;
                p.r[2] = if p.r[2] < 0x0000005F { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F0898; return; }
                cur_pc = 0x800F0840;
            }
            0x800F0840 => {
                cyc += 4;
                p.r[2] = p.r[4].wrapping_add(0xFFFFFE4F);
                p.r[2] = if p.r[2] < 0x0000005F { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5].wrapping_add(0xFFFFFFCF);
                cur_pc = if b_taken { 0x800F085C } else { 0x800F0850 };
            }
            0x800F0850 => {
                cyc += 3;
                p.r[2] = if p.r[2] < 0x0000005F { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F0898; return; }
                cur_pc = 0x800F085C;
            }
            0x800F085C => {
                cyc += 4;
                p.r[2] = p.r[4].wrapping_add(0xFFFFFFCF);
                p.r[2] = if p.r[2] < 0x0000005F { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5].wrapping_add(0xFFFFFE4F);
                cur_pc = if b_taken { 0x800F0878 } else { 0x800F086C };
            }
            0x800F086C => {
                cyc += 3;
                p.r[2] = if p.r[2] < 0x0000005F { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F0898; return; }
                cur_pc = 0x800F0878;
            }
            0x800F0878 => {
                cyc += 4;
                p.r[2] = p.r[4].wrapping_add(0xFFFFFE4F);
                p.r[2] = if p.r[2] < 0x0000005F { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F089C; return; }
                cur_pc = 0x800F0888;
            }
            0x800F0888 => {
                cyc += 4;
                p.r[2] = p.r[5].wrapping_add(0xFFFFFE4F);
                p.r[2] = if p.r[2] < 0x0000005F { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800F089C } else { 0x800F0898 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f0898(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F0898 => {
                cyc += 1;
                p.r[3] = 0x00000001;
                cur_pc = 0x800F089C;
            }
            0x800F089C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[3];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F08A4 => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000018)) as u32;
                p.r[5] = 0x00000140;
                p.r[6] = 0x0000005C;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F08CC;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80156C70; return;
            }
            0x800F08CC => {
                cyc += 8;
                p.w16(p.r[16].wrapping_add(0x00000018), p.r[2] as u16);
                p.r[2] = 0x00000001;
                p.w8(p.r[16].wrapping_add(0x00000009), p.r[2] as u8);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F08EC => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x800F0900;
                p.r[16] = p.r[4];
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F0900 => {
                cyc += 10;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000018)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000018), p.r[3] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000018)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F0930 } else { 0x800F0928 };
            }
            0x800F0928 => {
                cyc += 2;
                p.w16(p.r[16].wrapping_add(0x00000018), 0u32 as u16);
                p.w8(p.r[16].wrapping_add(0x00000009), 0u32 as u8);
                cur_pc = 0x800F0930;
            }
            0x800F0930 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F0944 => {
                cyc += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF80);
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[22]);
                p.r[22] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000078), p.r[30]);
                p.r[30] = p.r[5];
                p.r[2] = p.r[30] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x0000007C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000074), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[16]);
                cur_pc = if b_taken { 0x800F099C } else { 0x800F0980 };
            }
            0x800F0980 => {
                cyc += 7;
                p.r[18] = p.r[22].wrapping_add(0x000006DC);
                p.r[19] = p.r[22].wrapping_add(0x0000014C);
                p.r[17] = p.r[22].wrapping_add(0x000005A4);
                p.r[21] = p.r[22].wrapping_add(0x0000009C);
                p.r[2] = p.r32(p.r[22].wrapping_add(0x00000090));
                cur_pc = 0x800F09B4;
            }
            0x800F099C => {
                cyc += 6;
                p.r[18] = p.r[22].wrapping_add(0x0000071C);
                p.r[19] = p.r[22].wrapping_add(0x000004FC);
                p.r[17] = p.r[22].wrapping_add(0x000005E4);
                p.r[21] = p.r[22].wrapping_add(0x0000006C);
                p.r[2] = p.r32(p.r[22].wrapping_add(0x0000002C));
                p.r[2] = p.r32(p.r[22].wrapping_add(0x00000030));
                cur_pc = 0x800F09B4;
            }
            0x800F09B4 => {
                cyc += 20;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000002E)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000032)) as u32;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000003A)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000030)) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x0000005C), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000018)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F0A1C } else { 0x800F0A04 };
            }
            0x800F0A04 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000003E)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000005C));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[17].wrapping_add(0x0000005C), p.r[3]);
                cur_pc = 0x800F0A1C;
            }
            0x800F0A1C => {
                cyc += 20;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000076)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000007A)) as u32;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000082)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000078)) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x000000A4), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000060)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F0A84 } else { 0x800F0A6C };
            }
            0x800F0A6C => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000086)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000A4));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[17].wrapping_add(0x000000A4), p.r[3]);
                cur_pc = 0x800F0A84;
            }
            0x800F0A84 => {
                cyc += 20;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000000BE)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x000000C2)) as u32;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x000000CA)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x000000C0)) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x000000EC), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000A8)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F0AEC } else { 0x800F0AD4 };
            }
            0x800F0AD4 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000000CE)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000EC));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[17].wrapping_add(0x000000EC), p.r[3]);
                cur_pc = 0x800F0AEC;
            }
            0x800F0AEC => {
                cyc += 20;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000106)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000010A)) as u32;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000112)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000108)) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000134), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000F0)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F0B54 } else { 0x800F0B3C };
            }
            0x800F0B3C => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000116)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000134));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[17].wrapping_add(0x00000134), p.r[3]);
                cur_pc = 0x800F0B54;
            }
            0x800F0B54 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000005C));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000A4));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F0B78 } else { 0x800F0B6C };
            }
            0x800F0B6C => {
                cyc += 3;
                p.r[20] = p.r32(p.r[17].wrapping_add(0x000000A4));
                p.cycles = cyc; p.pc = 0x800F0B7C; return;
            }
            0x800F0B78 => {
                cyc += 1;
                p.r[20] = p.r32(p.r[17].wrapping_add(0x0000005C));
                p.cycles = cyc; p.pc = 0x800F0B7C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f0b7c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F0B7C => {
                cyc += 8;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000048)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800F0BA0 } else { 0x800F0B9C };
            }
            0x800F0B9C => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000007);
                cur_pc = 0x800F0BA0;
            }
            0x800F0BA0 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000005C));
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[16] = p.r[20].wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800F0C10 } else { 0x800F0BB8 };
            }
            0x800F0BB8 => {
                cyc += 6;
                p.w32(p.r[17].wrapping_add(0x0000005C), p.r[16]);
                p.w8(p.r[17].wrapping_add(0x0000001F), p.r[2] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000019)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F0C24 } else { 0x800F0BD0 };
            }
            0x800F0BD0 => {
                cyc += 10;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000005C));
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000032)) as u32;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x0000003A)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000030)) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.w16(p.r[17].wrapping_add(0x0000002E), p.r[4] as u16);
                p.r[31] = 0x800F0BF8;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F0BF8 => {
                cyc += 6;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000002A)) as u32;
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[17].wrapping_add(0x0000002A), p.r[3] as u16);
                cur_pc = 0x800F0C24;
            }
            0x800F0C10 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000019)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F0C24 } else { 0x800F0C20 };
            }
            0x800F0C20 => {
                cyc += 1;
                p.w8(p.r[17].wrapping_add(0x0000001F), 0u32 as u8);
                cur_pc = 0x800F0C24;
            }
            0x800F0C24 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000A4));
                                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800F0C90 } else { 0x800F0C38 };
            }
            0x800F0C38 => {
                cyc += 6;
                p.w32(p.r[17].wrapping_add(0x000000A4), p.r[16]);
                p.w8(p.r[17].wrapping_add(0x00000067), p.r[2] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000061)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F0CA4 } else { 0x800F0C50 };
            }
            0x800F0C50 => {
                cyc += 10;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x000000A4));
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000007A)) as u32;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000082)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000078)) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.w16(p.r[17].wrapping_add(0x00000076), p.r[4] as u16);
                p.r[31] = 0x800F0C78;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F0C78 => {
                cyc += 6;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000072)) as u32;
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[17].wrapping_add(0x00000072), p.r[3] as u16);
                cur_pc = 0x800F0CA4;
            }
            0x800F0C90 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000061)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F0CA4 } else { 0x800F0CA0 };
            }
            0x800F0CA0 => {
                cyc += 1;
                p.w8(p.r[17].wrapping_add(0x00000067), 0u32 as u8);
                cur_pc = 0x800F0CA4;
            }
            0x800F0CA4 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000EC));
                                p.r[2] = if (p.r[20] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[20];
                cur_pc = if b_taken { 0x800F0CBC } else { 0x800F0CB8 };
            }
            0x800F0CB8 => {
                cyc += 1;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x000000EC));
                cur_pc = 0x800F0CBC;
            }
            0x800F0CBC => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000134));
                                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[4];
                cur_pc = if b_taken { 0x800F0CD4 } else { 0x800F0CD0 };
            }
            0x800F0CD0 => {
                cyc += 1;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000134));
                cur_pc = 0x800F0CD4;
            }
            0x800F0CD4 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000004A)) as u32;
                p.r[4] = p.r[3];
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800F0CF8 } else { 0x800F0CF4 };
            }
            0x800F0CF4 => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000007);
                cur_pc = 0x800F0CF8;
            }
            0x800F0CF8 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000EC));
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[16] = p.r[4].wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800F0D68; return; }
                cur_pc = 0x800F0D10;
            }
            0x800F0D10 => {
                cyc += 6;
                p.w32(p.r[17].wrapping_add(0x000000EC), p.r[16]);
                p.w8(p.r[17].wrapping_add(0x000000AF), p.r[2] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000A9)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F0D7C; return; }
                cur_pc = 0x800F0D28;
            }
            0x800F0D28 => {
                cyc += 10;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x000000EC));
                p.r[3] = p.r16(p.r[17].wrapping_add(0x000000C2)) as u32;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x000000CA)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000000C0)) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.w16(p.r[17].wrapping_add(0x000000BE), p.r[4] as u16);
                p.r[31] = 0x800F0D50;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F0D50 => {
                cyc += 6;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x000000BA)) as u32;
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[17].wrapping_add(0x000000BA), p.r[3] as u16);
                p.cycles = cyc; p.pc = 0x800F0D7C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f0d68(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F0D68 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000A9)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F0D7C } else { 0x800F0D78 };
            }
            0x800F0D78 => {
                cyc += 1;
                p.w8(p.r[17].wrapping_add(0x000000AF), 0u32 as u8);
                cur_pc = 0x800F0D7C;
            }
            0x800F0D7C => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000134));
                                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800F0DE8 } else { 0x800F0D90 };
            }
            0x800F0D90 => {
                cyc += 6;
                p.w32(p.r[17].wrapping_add(0x00000134), p.r[16]);
                p.w8(p.r[17].wrapping_add(0x000000F7), p.r[2] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000F1)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F0DFC } else { 0x800F0DA8 };
            }
            0x800F0DA8 => {
                cyc += 10;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000134));
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000010A)) as u32;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000112)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000108)) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.w16(p.r[17].wrapping_add(0x00000106), p.r[4] as u16);
                p.r[31] = 0x800F0DD0;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F0DD0 => {
                cyc += 6;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000102)) as u32;
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[17].wrapping_add(0x00000102), p.r[3] as u16);
                cur_pc = 0x800F0DFC;
            }
            0x800F0DE8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000F1)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F0DFC } else { 0x800F0DF8 };
            }
            0x800F0DF8 => {
                cyc += 1;
                p.w8(p.r[17].wrapping_add(0x000000F7), 0u32 as u8);
                cur_pc = 0x800F0DFC;
            }
            0x800F0DFC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x0000000C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F0F80; return; }
                cur_pc = 0x800F0E0C;
            }
            0x800F0E0C => {
                cyc += 7;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000001F)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0xFFFFFFFE;
                cur_pc = if b_taken { 0x800F0E4C } else { 0x800F0E28 };
            }
            0x800F0E28 => {
                cyc += 9;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000EC));
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000005C));
                p.r[3] = p.r16(p.r[19].wrapping_add(0x0000004A)) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0xFFFFFFFE;
                cur_pc = if b_taken { 0x800F0E58 } else { 0x800F0E4C };
            }
            0x800F0E4C => {
                cyc += 3;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0x00000002;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                cur_pc = 0x800F0E58;
            }
            0x800F0E58 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000067)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F0E8C } else { 0x800F0E68 };
            }
            0x800F0E68 => {
                cyc += 9;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000134));
                p.r[4] = p.r32(p.r[17].wrapping_add(0x000000A4));
                p.r[3] = p.r16(p.r[19].wrapping_add(0x0000004A)) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x800F0EA4 } else { 0x800F0E8C };
            }
            0x800F0E8C => {
                cyc += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[2] = p.r[2].wrapping_add(0x00000002);
                p.r[3] = p.r[3].wrapping_add(0x00000002);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[3]);
                cur_pc = 0x800F0EA4;
            }
            0x800F0EA4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000AF)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F0ECC } else { 0x800F0EB4 };
            }
            0x800F0EB4 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFE);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFE);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[3]);
                cur_pc = 0x800F0ECC;
            }
            0x800F0ECC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000F7)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F0EF4 } else { 0x800F0EDC };
            }
            0x800F0EDC => {
                cyc += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[2] = p.r[2].wrapping_add(0x00000002);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFE);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[3]);
                cur_pc = 0x800F0EF4;
            }
            0x800F0EF4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F0F14 } else { 0x800F0F04 };
            }
            0x800F0F04 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000001C));
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F0F80; return; }
                cur_pc = 0x800F0F14;
            }
            0x800F0F14 => {
                cyc += 8;
                p.w16(p.r[29].wrapping_add(0x00000010), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x00000012), 0u32 as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[16] = p.r[29].wrapping_add(0x00000038);
                p.r[5] = p.r[16];
                p.r[31] = 0x800F0F34;
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x800F0F34 => {
                cyc += 4;
                p.r[4] = p.r[16];
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[31] = 0x800F0F44;
                p.r[6] = p.r[29].wrapping_add(0x00000028);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x800F0F44 => {
                cyc += 15;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[18].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000002C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[18].wrapping_add(0x00000024), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000030));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[18].wrapping_add(0x00000028), p.r[2]);
                p.cycles = cyc; p.pc = 0x800F0F80; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f0f80(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F0F80 => {
                cyc += 22;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x000000A4));
                p.r[7] = p.r32(p.r[17].wrapping_add(0x0000005C));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000134));
                p.r[6] = p.r32(p.r[17].wrapping_add(0x000000EC));
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000048)) as u32;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000048)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[4] = p.r[4].wrapping_sub(p.r[7]);
                p.r[5] = p.r[5].wrapping_sub(p.r[6]);
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.r[2] = p.r[4] >> 31;
                p.r[3] = p.lo;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[16] = ((p.r[4] as i32) >> 1) as u32;
                p.op_mult(p.r[16], p.r[16]);
                p.r[7] = p.lo;
                p.r[31] = 0x800F0FD8;
                p.r[4] = p.r[3].wrapping_sub(p.r[7]);
                p.cycles = cyc; p.pc = 0x8013FC44; return;
            }
            0x800F0FD8 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800F0FE4;
                p.r[5] = p.r[2];
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x800F0FE4 => {
                cyc += 7;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[5] = p.r[2];
                p.r[2] = p.r32(p.r[19].wrapping_add(0x000000B8));
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800F1004 } else { 0x800F1000 };
            }
            0x800F1000 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800F1004;
            }
            0x800F1004 => {
                cyc += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x800F101C } else { 0x800F1010 };
            }
            0x800F1010 => {
                cyc += 3;
                p.r[23] = p.r32(p.r[19].wrapping_add(0x000000B8));
                cur_pc = 0x800F1038;
            }
            0x800F101C => {
                cyc += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[23] = p.r[2];
                cur_pc = if b_taken { 0x800F1038 } else { 0x800F1034 };
            }
            0x800F1034 => {
                cyc += 1;
                p.r[23] = 0u32.wrapping_sub(p.r[23]);
                cur_pc = 0x800F1038;
            }
            0x800F1038 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x00000014)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[20] = 0x00000000;
                cur_pc = if b_taken { 0x800F1120 } else { 0x800F1048 };
            }
            0x800F1048 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x00000015)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F1120 } else { 0x800F1058 };
            }
            0x800F1058 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000040)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 15 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F1120 } else { 0x800F1074 };
            }
            0x800F1074 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000088)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 15 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F1120 } else { 0x800F1090 };
            }
            0x800F1090 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000000D0)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 15 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F1120 } else { 0x800F10AC };
            }
            0x800F10AC => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000118)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 15 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F1120 } else { 0x800F10C8 };
            }
            0x800F10C8 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000BC));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F10E4 } else { 0x800F10E0 };
            }
            0x800F10E0 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800F10E4;
            }
            0x800F10E4 => {
                cyc += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800F1120 } else { 0x800F10F0 };
            }
            0x800F10F0 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[18]) as u32;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000070)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F110C } else { 0x800F1108 };
            }
            0x800F1108 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800F110C;
            }
            0x800F110C => {
                cyc += 5;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x800F1124 } else { 0x800F1120 };
            }
            0x800F1120 => {
                cyc += 1;
                p.r[20] = 0x00000001;
                cur_pc = 0x800F1124;
            }
            0x800F1124 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x00000012)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[22];
                if b_taken { p.cycles = cyc; p.pc = 0x800F1144; return; }
                cur_pc = 0x800F1134;
            }
            0x800F1134 => {
                cyc += 2;
                p.r[31] = 0x800F113C;
                p.r[5] = p.r[30] & 0xFF;
                p.cycles = cyc; p.pc = 0x800F2778; return;
            }
            0x800F113C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800F1360; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f1144(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F1144 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x00000020)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F1360; return; }
                cur_pc = 0x800F1154;
            }
            0x800F1154 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[21]) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[20] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x800F1360; return; }
                cur_pc = 0x800F1164;
            }
            0x800F1164 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F1178 } else { 0x800F116C };
            }
            0x800F116C => {
                cyc += 3;
                p.w32(p.r[18].wrapping_add(0x00000030), p.r[5]);
                cur_pc = 0x800F11F0;
            }
            0x800F1178 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000014)) as u32;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000060)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F1194 } else { 0x800F1190 };
            }
            0x800F1190 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800F1194;
            }
            0x800F1194 => {
                cyc += 5;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800F11DC } else { 0x800F11A8 };
            }
            0x800F11A8 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000B4));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F11C4 } else { 0x800F11C0 };
            }
            0x800F11C0 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800F11C4;
            }
            0x800F11C4 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F11DC } else { 0x800F11D0 };
            }
            0x800F11D0 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000030));
                p.r[6] = 0x0000005A;
                cur_pc = 0x800F11E4;
            }
            0x800F11DC => {
                cyc += 2;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000030));
                p.r[6] = 0x00000050;
                cur_pc = 0x800F11E4;
            }
            0x800F11E4 => {
                cyc += 2;
                p.r[31] = 0x800F11EC;
                p.cycles = cyc; p.pc = 0x80156B8C; return;
            }
            0x800F11EC => {
                cyc += 1;
                p.w32(p.r[18].wrapping_add(0x00000030), p.r[2]);
                cur_pc = 0x800F11F0;
            }
            0x800F11F0 => {
                cyc += 6;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800F120C } else { 0x800F1208 };
            }
            0x800F1208 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800F120C;
            }
            0x800F120C => {
                cyc += 10;
                p.r[2] = p.r[3] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.op_div(p.r[3], p.r[23]);
                let b_taken = p.r[23] != 0u32;
                cur_pc = if b_taken { 0x800F1238 } else { 0x800F1234 };
            }
            0x800F1234 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F1234); return;
            }
            0x800F1238 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[23] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800F1250 } else { 0x800F1244 };
            }
            0x800F1244 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x800F1250 } else { 0x800F124C };
            }
            0x800F124C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F124C); return;
            }
            0x800F1250 => {
                cyc += 7;
                p.r[3] = p.lo;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000030));
                p.r[4] = 0x00000355;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F1280 } else { 0x800F126C };
            }
            0x800F126C => {
                cyc += 5;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000030));
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F1284; return; }
                cur_pc = 0x800F1280;
            }
            0x800F1280 => {
                cyc += 1;
                p.w32(p.r[18].wrapping_add(0x00000030), p.r[4]);
                p.cycles = cyc; p.pc = 0x800F1284; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f1284(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F1284 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000D0));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F12A0 } else { 0x800F129C };
            }
            0x800F129C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800F12A0;
            }
            0x800F12A0 => {
                cyc += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x800F1360 } else { 0x800F12AC };
            }
            0x800F12AC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000019)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F1360 } else { 0x800F12BC };
            }
            0x800F12BC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000061)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F1360 } else { 0x800F12CC };
            }
            0x800F12CC => {
                cyc += 9;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000005C));
                p.r[4] = p.r32(p.r[17].wrapping_add(0x000000A4));
                p.r[3] = p.r16(p.r[19].wrapping_add(0x0000003E)) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[4] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = if b_taken { 0x800F1318 } else { 0x800F12F0 };
            }
            0x800F12F0 => {
                cyc += 10;
                p.r[2] = 0x00000001;
                p.w8(p.r[21].wrapping_add(0x00000012), p.r[2] as u8);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000040));
                                p.w16(p.r[18].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[2] = 0xFFFFFFFF;
                p.w16(p.r[18].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000040));
                p.r[2] = p.r[2].wrapping_add(0xFFFFFC00);
                cur_pc = 0x800F1358;
            }
            0x800F1318 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000003E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800F1360 } else { 0x800F1334 };
            }
            0x800F1334 => {
                cyc += 9;
                p.w8(p.r[21].wrapping_add(0x00000012), p.r[2] as u8);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000040));
                                p.w16(p.r[18].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[2] = 0x00000001;
                p.w16(p.r[18].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000040));
                                p.r[2] = p.r[2].wrapping_add(0x00000400);
                cur_pc = 0x800F1358;
            }
            0x800F1358 => {
                cyc += 2;
                p.w16(p.r[18].wrapping_add(0x00000004), p.r[2] as u16);
                p.w16(p.r[19].wrapping_add(0x00000020), 0u32 as u16);
                cur_pc = 0x800F1360;
            }
            0x800F1360 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x00000020)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[22];
                cur_pc = if b_taken { 0x800F1380 } else { 0x800F1370 };
            }
            0x800F1370 => {
                cyc += 2;
                p.r[31] = 0x800F1378;
                p.r[5] = p.r[30] & 0xFF;
                p.cycles = cyc; p.pc = 0x800F2DF4; return;
            }
            0x800F1378 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800F1560; return;
            }
            0x800F1380 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[21]) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F13BC } else { 0x800F1390 };
            }
            0x800F1390 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x0000000A)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F13BC } else { 0x800F13A0 };
            }
            0x800F13A0 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x0000002C));
                p.r[5] = 0x00000000;
                p.r[31] = 0x800F13B0;
                p.r[6] = 0x00000062;
                p.cycles = cyc; p.pc = 0x80156B8C; return;
            }
            0x800F13B0 => {
                cyc += 3;
                p.w32(p.r[18].wrapping_add(0x0000002C), p.r[2]);
                p.cycles = cyc; p.pc = 0x800F1560; return;
            }
            0x800F13BC => {
                cyc += 22;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x000000EC));
                p.r[7] = p.r32(p.r[17].wrapping_add(0x0000005C));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000134));
                p.r[6] = p.r32(p.r[17].wrapping_add(0x000000A4));
                p.r[3] = p.r16(p.r[19].wrapping_add(0x0000004A)) as u32;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000004A)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[4] = p.r[4].wrapping_sub(p.r[7]);
                p.r[5] = p.r[5].wrapping_sub(p.r[6]);
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.r[2] = p.r[4] >> 31;
                p.r[3] = p.lo;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[16] = ((p.r[4] as i32) >> 1) as u32;
                p.op_mult(p.r[16], p.r[16]);
                p.r[7] = p.lo;
                p.r[31] = 0x800F1414;
                p.r[4] = p.r[3].wrapping_sub(p.r[7]);
                p.cycles = cyc; p.pc = 0x8013FC44; return;
            }
            0x800F1414 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800F1420;
                p.r[5] = p.r[2];
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x800F1420 => {
                cyc += 4;
                p.r[5] = p.r[2];
                p.r[2] = p.r[20] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F143C } else { 0x800F1430 };
            }
            0x800F1430 => {
                cyc += 3;
                p.w32(p.r[18].wrapping_add(0x0000002C), p.r[5]);
                p.cycles = cyc; p.pc = 0x800F14B4; return;
            }
            0x800F143C => {
                cyc += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000014)) as u32;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000060)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F1458 } else { 0x800F1454 };
            }
            0x800F1454 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800F1458;
            }
            0x800F1458 => {
                cyc += 5;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800F14A0 } else { 0x800F146C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f146c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F146C => {
                cyc += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000B4));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F1488 } else { 0x800F1484 };
            }
            0x800F1484 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800F1488;
            }
            0x800F1488 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F14A0 } else { 0x800F1494 };
            }
            0x800F1494 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x0000002C));
                p.r[6] = 0x0000005A;
                cur_pc = 0x800F14A8;
            }
            0x800F14A0 => {
                cyc += 2;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x0000002C));
                p.r[6] = 0x00000050;
                cur_pc = 0x800F14A8;
            }
            0x800F14A8 => {
                cyc += 2;
                p.r[31] = 0x800F14B0;
                p.cycles = cyc; p.pc = 0x80156B8C; return;
            }
            0x800F14B0 => {
                cyc += 1;
                p.w32(p.r[18].wrapping_add(0x0000002C), p.r[2]);
                cur_pc = 0x800F14B4;
            }
            0x800F14B4 => {
                cyc += 6;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800F14D0 } else { 0x800F14CC };
            }
            0x800F14CC => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800F14D0;
            }
            0x800F14D0 => {
                cyc += 10;
                p.r[2] = p.r[3] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.op_div(p.r[3], p.r[23]);
                let b_taken = p.r[23] != 0u32;
                cur_pc = if b_taken { 0x800F14FC } else { 0x800F14F8 };
            }
            0x800F14F8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F14F8); return;
            }
            0x800F14FC => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[23] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800F1514 } else { 0x800F1508 };
            }
            0x800F1508 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x800F1514 } else { 0x800F1510 };
            }
            0x800F1510 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F1510); return;
            }
            0x800F1514 => {
                cyc += 10;
                p.r[3] = p.lo;
                p.r[2] = 0x00000355;
                p.r[4] = p.r[2].wrapping_sub(p.r[3]);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x0000002C));
                p.r[2] = p.r[4] >> 31;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[3] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x800F1548 } else { 0x800F153C };
            }
            0x800F153C => {
                cyc += 3;
                p.w32(p.r[18].wrapping_add(0x0000002C), p.r[2]);
                cur_pc = 0x800F1560;
            }
            0x800F1548 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000002C));
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F1560 } else { 0x800F155C };
            }
            0x800F155C => {
                cyc += 1;
                p.w32(p.r[18].wrapping_add(0x0000002C), p.r[4]);
                cur_pc = 0x800F1560;
            }
            0x800F1560 => {
                cyc += 9;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000005C));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000A4));
                p.r[4] = p.r32(p.r[17].wrapping_add(0x000000EC));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000134));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F1588 } else { 0x800F1584 };
            }
            0x800F1584 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000003);
                cur_pc = 0x800F1588;
            }
            0x800F1588 => {
                cyc += 5;
                p.r[2] = ((p.r[2] as i32) >> 2) as u32;
                p.w32(p.r[18].wrapping_add(0x00000028), p.r[2]);
                p.r[4] = p.r[22];
                p.r[31] = 0x800F159C;
                p.r[5] = p.r[30] & 0xFF;
                p.cycles = cyc; p.pc = 0x800F15D0; return;
            }
            0x800F159C => {
                cyc += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000007C));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000074));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000070));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000006C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[29] = p.r[29].wrapping_add(0x00000080);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F15D0 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[22]);
                p.r[22] = p.r[4];
                p.r[2] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                if b_taken { p.cycles = cyc; p.pc = 0x800F1634; return; }
                cur_pc = 0x800F1608;
            }
            0x800F1608 => {
                cyc += 11;
                p.r[21] = p.r[22].wrapping_add(0x000005A4);
                p.r[8] = p.r[22].wrapping_add(0x00000114);
                p.r[30] = p.r[22].wrapping_add(0x0000014C);
                p.r[23] = p.r[22].wrapping_add(0x000006DC);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[8]);
                p.r[8] = p.r[22].wrapping_add(0x0000009C);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[8]);
                p.r[2] = p.r16(p.r[22]) as u32;
                p.r[2] = p.r32(p.r[22].wrapping_add(0x00000090));
                p.r[2] = p.r[5] & 0xFF;
                p.cycles = cyc; p.pc = 0x800F165C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f1634(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F1634 => {
                cyc += 10;
                p.r[21] = p.r[22].wrapping_add(0x000005E4);
                p.r[8] = p.r[22].wrapping_add(0x0000009C);
                p.r[30] = p.r[22].wrapping_add(0x000004FC);
                p.r[23] = p.r[22].wrapping_add(0x0000071C);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[8]);
                p.r[8] = p.r[22].wrapping_add(0x0000006C);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[8]);
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000004)) as u32;
                p.r[2] = p.r32(p.r[22].wrapping_add(0x00000030));
                p.r[2] = p.r[5] & 0xFF;
                cur_pc = 0x800F165C;
            }
            0x800F165C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F16B4 } else { 0x800F1664 };
            }
            0x800F1664 => {
                cyc += 5;
                p.r[5] = p.r16(p.r[30].wrapping_add(0x00000034)) as u32;
                p.r[4] = p.r[21].wrapping_add(0x00000018);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800F1678;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800F1BEC; return;
            }
            0x800F1678 => {
                cyc += 5;
                p.r[5] = p.r16(p.r[30].wrapping_add(0x00000034)) as u32;
                p.r[4] = p.r[21].wrapping_add(0x00000060);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800F168C;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800F1BEC; return;
            }
            0x800F168C => {
                cyc += 5;
                p.r[5] = p.r16(p.r[30].wrapping_add(0x00000034)) as u32;
                p.r[4] = p.r[21].wrapping_add(0x000000A8);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800F16A0;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800F1BEC; return;
            }
            0x800F16A0 => {
                cyc += 5;
                p.r[5] = p.r16(p.r[30].wrapping_add(0x00000034)) as u32;
                p.r[4] = p.r[21].wrapping_add(0x000000F0);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800F16B4;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800F1BEC; return;
            }
            0x800F16B4 => {
                cyc += 30;
                p.r[19] = p.r16(p.r[21].wrapping_add(0x0000003A)) as u32;
                p.r[16] = p.r16(p.r[21].wrapping_add(0x00000082)) as u32;
                p.r[18] = p.r16(p.r[21].wrapping_add(0x000000CA)) as u32;
                p.r[17] = p.r16(p.r[21].wrapping_add(0x00000112)) as u32;
                p.r[3] = p.r16(p.r[30].wrapping_add(0x0000004A)) as u32;
                p.r[2] = p.r16(p.r[30].wrapping_add(0x0000004A)) as u32;
                p.r[19] = p.r[19] << 16;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[19] = ((p.r[19] as i32) >> 16) as u32;
                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.r[18] = p.r[18] << 16;
                p.r[18] = ((p.r[18] as i32) >> 16) as u32;
                p.r[17] = p.r[17] << 16;
                p.r[17] = ((p.r[17] as i32) >> 16) as u32;
                p.r[2] = p.r[18].wrapping_sub(p.r[19]);
                p.r[3] = p.r[17].wrapping_sub(p.r[16]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r[2] >> 31;
                p.r[4] = p.lo;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[20] = ((p.r[2] as i32) >> 1) as u32;
                p.op_mult(p.r[20], p.r[20]);
                p.r[3] = p.lo;
                p.r[31] = 0x800F172C;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.cycles = cyc; p.pc = 0x8013FC44; return;
            }
            0x800F172C => {
                cyc += 3;
                p.r[4] = p.r[20];
                p.r[31] = 0x800F1738;
                p.r[5] = p.r[2];
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x800F1738 => {
                cyc += 21;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.w16(p.r[8].wrapping_add(0x0000001C), p.r[2] as u16);
                p.r[3] = p.r16(p.r[30].wrapping_add(0x00000048)) as u32;
                p.r[2] = p.r16(p.r[30].wrapping_add(0x00000048)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[17] = p.r[17].wrapping_sub(p.r[18]);
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[2] = p.r[16] >> 31;
                p.r[3] = p.lo;
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[20] = ((p.r[16] as i32) >> 1) as u32;
                p.op_mult(p.r[20], p.r[20]);
                p.r[9] = p.lo;
                p.r[31] = 0x800F178C;
                p.r[4] = p.r[3].wrapping_sub(p.r[9]);
                p.cycles = cyc; p.pc = 0x8013FC44; return;
            }
            0x800F178C => {
                cyc += 3;
                p.r[4] = p.r[20];
                p.r[31] = 0x800F1798;
                p.r[5] = p.r[2];
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x800F1798 => {
                cyc += 9;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.w16(p.r[8].wrapping_add(0x0000001E), p.r[2] as u16);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r8(p.r[8].wrapping_add(0x0000001F)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F1850 } else { 0x800F17BC };
            }
            0x800F17BC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x00000021)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F1850 } else { 0x800F17CC };
            }
            0x800F17CC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x00000069)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F1850 } else { 0x800F17DC };
            }
            0x800F17DC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x000000B1)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F1850 } else { 0x800F17EC };
            }
            0x800F17EC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x000000F9)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F1850 } else { 0x800F17FC };
            }
            0x800F17FC => {
                cyc += 5;
                p.r[5] = p.r16(p.r[30].wrapping_add(0x00000034)) as u32;
                p.r[4] = p.r[21].wrapping_add(0x00000018);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800F1810;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800F1FA8; return;
            }
            0x800F1810 => {
                cyc += 5;
                p.r[5] = p.r16(p.r[30].wrapping_add(0x00000034)) as u32;
                p.r[4] = p.r[21].wrapping_add(0x00000060);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800F1824;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800F1FA8; return;
            }
            0x800F1824 => {
                cyc += 5;
                p.r[5] = p.r16(p.r[30].wrapping_add(0x00000034)) as u32;
                p.r[4] = p.r[21].wrapping_add(0x000000A8);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800F1838;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800F1FA8; return;
            }
            0x800F1838 => {
                cyc += 5;
                p.r[5] = p.r16(p.r[30].wrapping_add(0x00000034)) as u32;
                p.r[4] = p.r[21].wrapping_add(0x000000F0);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800F184C;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800F1FA8; return;
            }
            0x800F184C => {
                cyc += 1;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                cur_pc = 0x800F1850;
            }
            0x800F1850 => {
                cyc += 5;
                                p.r[2] = p.r8(p.r[8].wrapping_add(0x0000001B)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F1BB8; return; }
                cur_pc = 0x800F1864;
            }
            0x800F1864 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[8].wrapping_add(0x0000000C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F1BB8; return; }
                cur_pc = 0x800F1874;
            }
            0x800F1874 => {
                cyc += 14;
                p.w8(p.r[8].wrapping_add(0x0000001B), 0u32 as u8);
                p.r[3] = p.r16(p.r[21].wrapping_add(0x00000042)) as u32;
                p.r[4] = p.r32(p.r[21].wrapping_add(0x0000005C));
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000008A)) as u32;
                p.r[5] = p.r32(p.r[21].wrapping_add(0x000000A4));
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[17] = p.r[3].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800F18C0; return; }
                cur_pc = 0x800F18AC;
            }
            0x800F18AC => {
                cyc += 5;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000008A)) as u32;
                p.r[3] = p.r32(p.r[21].wrapping_add(0x000000A4));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[2].wrapping_sub(p.r[3]);
                p.cycles = cyc; p.pc = 0x800F18C0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f18c0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F18C0 => {
                cyc += 9;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x000000D2)) as u32;
                p.r[3] = p.r32(p.r[21].wrapping_add(0x000000EC));
                p.r[17] = p.r[4];
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F18F8 } else { 0x800F18E4 };
            }
            0x800F18E4 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x000000D2)) as u32;
                p.r[3] = p.r32(p.r[21].wrapping_add(0x000000EC));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x800F18F8;
            }
            0x800F18F8 => {
                cyc += 9;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000011A)) as u32;
                p.r[3] = p.r32(p.r[21].wrapping_add(0x00000134));
                p.r[17] = p.r[4];
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[17];
                cur_pc = if b_taken { 0x800F1930 } else { 0x800F191C };
            }
            0x800F191C => {
                cyc += 5;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000011A)) as u32;
                p.r[3] = p.r32(p.r[21].wrapping_add(0x00000134));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x800F1930;
            }
            0x800F1930 => {
                cyc += 14;
                p.r[2] = p.r32(p.r[21].wrapping_add(0x0000005C));
                                p.w16(p.r[21].wrapping_add(0x00000042), p.r[2] as u16);
                p.r[2] = p.r32(p.r[21].wrapping_add(0x000000A4));
                                p.w16(p.r[21].wrapping_add(0x0000008A), p.r[2] as u16);
                p.r[2] = p.r32(p.r[21].wrapping_add(0x000000EC));
                                p.w16(p.r[21].wrapping_add(0x000000D2), p.r[2] as u16);
                p.r[2] = p.r32(p.r[21].wrapping_add(0x00000134));
                p.r[17] = p.r[3];
                p.w16(p.r[21].wrapping_add(0x0000011A), p.r[2] as u16);
                let b_taken = (p.r[17] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800F1B2C; return; }
                cur_pc = 0x800F1968;
            }
            0x800F1968 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[23].wrapping_add(0x00000018)) as u32;
                p.r[2] = p.r16(p.r[23].wrapping_add(0x0000001A)) as u32;
                p.r[2] = p.r16(p.r[23].wrapping_add(0x0000001C)) as u32;
                p.r[31] = 0x800F197C;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x800F197C => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[22].wrapping_add(0x000006FC);
                cur_pc = if b_taken { 0x800F1994 } else { 0x800F1984 };
            }
            0x800F1984 => {
                cyc += 2;
                p.r[31] = 0x800F198C;
                p.r[4] = p.r[22].wrapping_add(0x000006FC);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x800F198C => {
                cyc += 2;
                cur_pc = 0x800F199C;
            }
            0x800F1994 => {
                cyc += 2;
                p.r[31] = 0x800F199C;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x800F199C => {
                cyc += 11;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x00000028)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAAA6)) as u32;
                p.r[3] = 0x00000002;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x800F1B2C; return; }
                cur_pc = 0x800F19C8;
            }
            0x800F19C8 => {
                cyc += 11;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x00000028)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAAA6)) as u32;
                p.r[3] = 0x00000003;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x800F1B2C; return; }
                cur_pc = 0x800F19F4;
            }
            0x800F19F4 => {
                cyc += 6;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r8(p.r[8]) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[17].wrapping_add(0xFFFFFE3E);
                if b_taken { p.cycles = cyc; p.pc = 0x800F1B2C; return; }
                cur_pc = 0x800F1A0C;
            }
            0x800F1A0C => {
                cyc += 3;
                p.r[2] = if p.r[2] < 0x00000226 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[17] as i32) < 1000 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800F1A68 } else { 0x800F1A18 };
            }
            0x800F1A18 => {
                cyc += 2;
                p.r[31] = 0x800F1A20;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x800F1A20 => {
                cyc += 2;
                p.r[31] = 0x800F1A28;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x800F1A28 => {
                cyc += 16;
                p.r[4] = 0x775F0000;
                p.r[4] = 0x775F978D;
                p.r[3] = p.r[17] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[17]);
                p.op_mult(p.r[3], p.r[4]);
                p.r[4] = 0x00000005;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[7] = ((p.r[8] as i32) >> 8) as u32;
                p.r[7] = p.r[7].wrapping_sub(p.r[3]);
                p.r[7] = p.r[7].wrapping_add(0x00000005);
                cur_pc = 0x800F1A90;
            }
            0x800F1A68 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[17].wrapping_add(0xFFFFFFA6);
                cur_pc = if b_taken { 0x800F1A9C } else { 0x800F1A70 };
            }
            0x800F1A70 => {
                cyc += 2;
                p.r[31] = 0x800F1A78;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x800F1A78 => {
                cyc += 2;
                p.r[31] = 0x800F1A80;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x800F1A80 => {
                cyc += 4;
                p.r[4] = 0x00000005;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[7] = 0x00000063;
                cur_pc = 0x800F1A90;
            }
            0x800F1A90 => {
                cyc += 2;
                p.r[31] = 0x800F1A98;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x800F1A98 => {
                cyc += 1;
                p.r[2] = p.r[17].wrapping_add(0xFFFFFFA6);
                cur_pc = 0x800F1A9C;
            }
            0x800F1A9C => {
                cyc += 3;
                p.r[2] = if p.r[2] < 0x00000168 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[17] as i32) < 450 { 1 } else { 0 };
                p.cycles = cyc; p.pc = if b_taken { 0x800F1AFC } else { 0x800F1AA8 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f1aa8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F1AA8 => {
                cyc += 2;
                p.r[31] = 0x800F1AB0;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x800F1AB0 => {
                cyc += 2;
                p.r[31] = 0x800F1AB8;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x800F1AB8 => {
                cyc += 17;
                p.r[4] = 0xB68D0000;
                p.r[4] = 0xB68D3135;
                p.r[3] = p.r[17] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[17]);
                p.op_mult(p.r[3], p.r[4]);
                p.r[4] = 0x00000003;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[8] = p.hi;
                p.r[7] = p.r[8].wrapping_add(p.r[3]);
                p.r[7] = ((p.r[7] as i32) >> 8) as u32;
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[7] = p.r[7].wrapping_sub(p.r[3]);
                p.r[7] = p.r[7].wrapping_add(0x0000002B);
                cur_pc = 0x800F1B24;
            }
            0x800F1AFC => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F1B2C } else { 0x800F1B04 };
            }
            0x800F1B04 => {
                cyc += 2;
                p.r[31] = 0x800F1B0C;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x800F1B0C => {
                cyc += 2;
                p.r[31] = 0x800F1B14;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x800F1B14 => {
                cyc += 4;
                p.r[4] = 0x00000003;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[7] = 0x00000063;
                cur_pc = 0x800F1B24;
            }
            0x800F1B24 => {
                cyc += 2;
                p.r[31] = 0x800F1B2C;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x800F1B2C => {
                cyc += 7;
                p.w16(p.r[21].wrapping_add(0x00000002), 0u32 as u16);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r8(p.r[8].wrapping_add(0x0000001E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800F1BB8 } else { 0x800F1B48 };
            }
            0x800F1B48 => {
                cyc += 10;
                p.w8(p.r[8].wrapping_add(0x00000012), p.r[2] as u8);
                p.r[2] = p.r32(p.r[23].wrapping_add(0x00000040));
                                p.w16(p.r[23].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[2] = p.r32(p.r[23].wrapping_add(0x00000040));
                p.r[3] = p.r32(p.r[23].wrapping_add(0x00000034));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800F1B70;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800F1B70 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800F1B90 } else { 0x800F1B80 };
            }
            0x800F1B80 => {
                cyc += 4;
                p.w16(p.r[23].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r32(p.r[23].wrapping_add(0x00000040));
                p.r[2] = p.r[2].wrapping_add(0x00000400);
                cur_pc = 0x800F1BA4;
            }
            0x800F1B90 => {
                cyc += 5;
                p.r[2] = 0xFFFFFFFF;
                p.w16(p.r[23].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r32(p.r[23].wrapping_add(0x00000040));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFC00);
                cur_pc = 0x800F1BA4;
            }
            0x800F1BA4 => {
                cyc += 5;
                p.w16(p.r[23].wrapping_add(0x00000004), p.r[2] as u16);
                p.w16(p.r[30].wrapping_add(0x00000020), 0u32 as u16);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.w8(p.r[8].wrapping_add(0x0000001E), 0u32 as u8);
                cur_pc = 0x800F1BB8;
            }
            0x800F1BB8 => {
                cyc += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[29] = p.r[29].wrapping_add(0x00000050);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F1BEC => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[31] = 0x800F1C0C;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F1C0C => {
                cyc += 10;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000001C)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000044));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.op_div(p.r[4], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F1C38 } else { 0x800F1C34 };
            }
            0x800F1C34 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F1C34); return;
            }
            0x800F1C38 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800F1C50 } else { 0x800F1C44 };
            }
            0x800F1C44 => {
                cyc += 2;
                let b_taken = p.r[4] != p.r[1];
                cur_pc = if b_taken { 0x800F1C50 } else { 0x800F1C4C };
            }
            0x800F1C4C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F1C4C); return;
            }
            0x800F1C50 => {
                cyc += 4;
                p.r[4] = p.lo;
                p.r[18] = p.r[17];
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[3] = p.r[4];
                cur_pc = if b_taken { 0x800F1C64 } else { 0x800F1C60 };
            }
            0x800F1C60 => {
                cyc += 1;
                p.r[3] = p.r[4].wrapping_add(0x00000007);
                cur_pc = 0x800F1C64;
            }
            0x800F1C64 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                p.r[4] = ((p.r[3] as i32) >> 3) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17] << 16;
                p.cycles = cyc; p.pc = if b_taken { 0x800F1CB4 } else { 0x800F1C80 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f1c80(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F1C80 => {
                cyc += 4;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F1C94 } else { 0x800F1C90 };
            }
            0x800F1C90 => {
                cyc += 1;
                p.r[4] = p.r[3];
                cur_pc = 0x800F1C94;
            }
            0x800F1C94 => {
                cyc += 8;
                p.w16(p.r[16].wrapping_add(0x0000001E), p.r[4] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000020), p.r[2] as u16);
                p.w8(p.r[16].wrapping_add(0x00000006), 0u32 as u8);
                p.cycles = cyc; p.pc = 0x800F1F8C; return;
            }
            0x800F1CB4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F1D88 } else { 0x800F1CC4 };
            }
            0x800F1CC4 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000012)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 61 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F1CEC } else { 0x800F1CE0 };
            }
            0x800F1CE0 => {
                cyc += 3;
                p.w16(p.r[16].wrapping_add(0x0000001E), p.r[18] as u16);
                cur_pc = 0x800F1D2C;
            }
            0x800F1CEC => {
                cyc += 16;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000012)) as u32;
                p.r[3] = p.r[17] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[3] = p.lo;
                p.r[2] = 0x88880000;
                p.r[2] = 0x88888889;
                p.op_mult(p.r[3], p.r[2]);
                p.r[6] = p.hi;
                p.r[2] = p.r[6].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 5) as u32;
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x0000001E), p.r[2] as u16);
                cur_pc = 0x800F1D2C;
            }
            0x800F1D2C => {
                cyc += 10;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000020), p.r[2] as u16);
                p.w8(p.r[16].wrapping_add(0x00000006), 0u32 as u8);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800F1F48; return; }
                cur_pc = 0x800F1D54;
            }
            0x800F1D54 => {
                cyc += 2;
                p.r[31] = 0x800F1D5C;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F1D5C => {
                cyc += 9;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000022), p.r[3] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800F1F88; return; }
                cur_pc = 0x800F1D80;
            }
            0x800F1D80 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800F1F8C; return;
            }
            0x800F1D88 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F1EF0; return; }
                cur_pc = 0x800F1D98;
            }
            0x800F1D98 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F1DB4 } else { 0x800F1DB0 };
            }
            0x800F1DB0 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800F1DB4;
            }
            0x800F1DB4 => {
                cyc += 6;
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = ((p.r[2] as i32) >> 1) as u32;
                p.r[2] = if (p.r[3] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x00000002;
                cur_pc = if b_taken { 0x800F1DD0 } else { 0x800F1DCC };
            }
            0x800F1DCC => {
                cyc += 1;
                p.r[4] = p.r[3];
                cur_pc = 0x800F1DD0;
            }
            0x800F1DD0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[4];
                cur_pc = if b_taken { 0x800F1E68 } else { 0x800F1DE0 };
            }
            0x800F1DE0 => {
                cyc += 13;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x00000022), p.r[2] as u16);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F1F8C; return; }
                cur_pc = 0x800F1E14;
            }
            0x800F1E14 => {
                cyc += 15;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w16(p.r[16].wrapping_add(0x0000001E), p.r[3] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F1E5C } else { 0x800F1E50 };
            }
            0x800F1E50 => {
                cyc += 3;
                p.w8(p.r[16].wrapping_add(0x00000006), 0u32 as u8);
                p.cycles = cyc; p.pc = 0x800F1F8C; return;
            }
            0x800F1E5C => {
                cyc += 3;
                p.w16(p.r[16].wrapping_add(0x0000001E), 0u32 as u16);
                p.cycles = cyc; p.pc = 0x800F1F88; return;
            }
            0x800F1E68 => {
                cyc += 13;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x00000022), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000020)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F1F8C; return; }
                cur_pc = 0x800F1E9C;
            }
            0x800F1E9C => {
                cyc += 15;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000020)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w16(p.r[16].wrapping_add(0x00000020), p.r[3] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000020)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < -2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800F1EE4; return; }
                cur_pc = 0x800F1ED8;
            }
            0x800F1ED8 => {
                cyc += 3;
                p.w8(p.r[16].wrapping_add(0x00000006), p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x800F1F8C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f1ee4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F1EE4 => {
                cyc += 3;
                p.w16(p.r[16].wrapping_add(0x0000001E), 0u32 as u16);
                cur_pc = 0x800F1F88;
            }
            0x800F1EF0 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F1F8C } else { 0x800F1F00 };
            }
            0x800F1F00 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x800F1F48 } else { 0x800F1F14 };
            }
            0x800F1F14 => {
                cyc += 2;
                p.r[31] = 0x800F1F1C;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F1F1C => {
                cyc += 9;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000022), p.r[3] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                cur_pc = if b_taken { 0x800F1F88 } else { 0x800F1F40 };
            }
            0x800F1F40 => {
                cyc += 2;
                cur_pc = 0x800F1F8C;
            }
            0x800F1F48 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F1F8C } else { 0x800F1F5C };
            }
            0x800F1F5C => {
                cyc += 2;
                p.r[31] = 0x800F1F64;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F1F64 => {
                cyc += 9;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000022), p.r[3] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x800F1F8C } else { 0x800F1F88 };
            }
            0x800F1F88 => {
                cyc += 1;
                p.w16(p.r[16].wrapping_add(0x00000022), 0u32 as u16);
                cur_pc = 0x800F1F8C;
            }
            0x800F1F8C => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F1FA8 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[17] = p.r[5];
                cur_pc = if b_taken { 0x800F1FF4 } else { 0x800F1FCC };
            }
            0x800F1FCC => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000012)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 61 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800F20B0; return; }
                cur_pc = 0x800F1FE8;
            }
            0x800F1FE8 => {
                cyc += 3;
                p.w8(p.r[16].wrapping_add(0x00000002), p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x800F20B0; return;
            }
            0x800F1FF4 => {
                cyc += 2;
                p.r[31] = 0x800F1FFC;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F1FFC => {
                cyc += 10;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x0000001C)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000044));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800F2028 } else { 0x800F2024 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

