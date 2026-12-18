// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800EF718 {
        if v_pc >= 0x800EE9E0 && v_pc <= 0x800EEB48 { f_800ee9e0(p); return; }
        if v_pc >= 0x800EEB4C && v_pc <= 0x800EED00 { f_800eeb4c(p); return; }
        if v_pc >= 0x800EED1C && v_pc <= 0x800EEF00 { f_800eed1c(p); return; }
        if v_pc >= 0x800EEF0C && v_pc <= 0x800EF050 { f_800eef0c(p); return; }
        if v_pc >= 0x800EF05C && v_pc <= 0x800EF190 { f_800ef05c(p); return; }
        if v_pc >= 0x800EF194 && v_pc <= 0x800EF31C { f_800ef194(p); return; }
        if v_pc >= 0x800EF324 && v_pc <= 0x800EF4E8 { f_800ef324(p); return; }
        if v_pc >= 0x800EF4EC && v_pc <= 0x800EF684 { f_800ef4ec(p); return; }
    } else {
        if v_pc >= 0x800EF718 && v_pc <= 0x800EF8F8 { f_800ef718(p); return; }
        if v_pc >= 0x800EF9B8 && v_pc <= 0x800EFBA8 { f_800ef9b8(p); return; }
        if v_pc >= 0x800EFBC0 && v_pc <= 0x800EFD34 { f_800efbc0(p); return; }
        if v_pc >= 0x800EFD50 && v_pc <= 0x800EFE74 { f_800efd50(p); return; }
        if v_pc >= 0x800EFE78 && v_pc <= 0x800F0048 { f_800efe78(p); return; }
        if v_pc >= 0x800F0060 && v_pc <= 0x800F0188 { f_800f0060(p); return; }
        if v_pc >= 0x800F0194 && v_pc <= 0x800F0278 { f_800f0194(p); return; }
        if v_pc >= 0x800F0280 && v_pc <= 0x800F043C { f_800f0280(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800ee9e0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EE9E0 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800EE9F8 } else { 0x800EE9EC };
            }
            0x800EE9EC => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800EE9F8 } else { 0x800EE9F4 };
            }
            0x800EE9F4 => {
                p.cycles += 1;
                p.on_break(0x800EE9F4);
                return;
            }
            0x800EE9F8 => {
                p.cycles += 18;
                p.r[4] = p.lo;
                p.r[5] = p.r16(p.r[8].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r16(p.r[8].wrapping_add(0x00000012)) as u32;
                p.r[3] = p.r16(p.r[8].wrapping_add(0x00000010)) as u32;
                p.r[7] = p.r32(p.r[9].wrapping_add(0x00000000));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[2], p.r[7]);
                p.r[2] = p.r16(p.r[8].wrapping_add(0x00000004)) as u32;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EEA44 } else { 0x800EEA40 };
            }
            0x800EEA40 => {
                p.cycles += 1;
                p.on_break(0x800EEA40);
                return;
            }
            0x800EEA44 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800EEA5C } else { 0x800EEA50 };
            }
            0x800EEA50 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x800EEA5C } else { 0x800EEA58 };
            }
            0x800EEA58 => {
                p.cycles += 1;
                p.on_break(0x800EEA58);
                return;
            }
            0x800EEA5C => {
                p.cycles += 17;
                p.r[2] = p.lo;
                p.r[6] = p.r[6] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[3] = p.r32(p.r[9].wrapping_add(0x00000004));
                p.r[6] = p.r[6].wrapping_add(p.r[4]);
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[7] = p.r[5].wrapping_sub(p.r[6]);
                p.op_mult(p.r[7], p.r[3]);
                p.r[2] = p.r16(p.r[8].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EEAA4 } else { 0x800EEAA0 };
            }
            0x800EEAA0 => {
                p.cycles += 1;
                p.on_break(0x800EEAA0);
                return;
            }
            0x800EEAA4 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800EEABC } else { 0x800EEAB0 };
            }
            0x800EEAB0 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x800EEABC } else { 0x800EEAB8 };
            }
            0x800EEAB8 => {
                p.cycles += 1;
                p.on_break(0x800EEAB8);
                return;
            }
            0x800EEABC => {
                p.cycles += 3;
                p.r[2] = p.lo;
                p.r[2] = p.r[6].wrapping_add(p.r[2]);
                p.pc = 0x800EEBB8;
                return;
            }
            0x800EEAC8 => {
                p.cycles += 9;
                p.r[3] = p.r16(p.r[8].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r16(p.r[8].wrapping_add(0x0000000C)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[7] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = p.r[7] != 0u32;
                p.pc = if b_taken { 0x800EEB60 } else { 0x800EEAEC };
                if b_taken { return; }
            }
            0x800EEAEC => {
                p.cycles += 17;
                p.r[3] = p.r16(p.r[8].wrapping_add(0x0000000E)) as u32;
                p.r[2] = p.r16(p.r[8].wrapping_add(0x0000000C)) as u32;
                p.r[4] = p.r16(p.r[8].wrapping_add(0x0000000C)) as u32;
                p.r[5] = p.r32(p.r[9].wrapping_add(0x00000000));
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[7] = p.r[3].wrapping_sub(p.r[2]);
                p.op_mult(p.r[7], p.r[5]);
                p.r[2] = p.r16(p.r[8].wrapping_add(0x00000004)) as u32;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EEB34 } else { 0x800EEB30 };
            }
            0x800EEB30 => {
                p.cycles += 1;
                p.on_break(0x800EEB30);
                return;
            }
            0x800EEB34 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800EEB4C } else { 0x800EEB40 };
                if b_taken { return; }
            }
            0x800EEB40 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x800EEB4C } else { 0x800EEB48 };
                if b_taken { return; }
            }
            0x800EEB48 => {
                p.cycles += 1;
                p.on_break(0x800EEB48);
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800eeb4c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EEB4C => {
                p.cycles += 5;
                p.r[2] = p.lo;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.pc = 0x800EEBB8;
            }
            0x800EEB60 => {
                p.cycles += 11;
                p.r[3] = p.r16(p.r[8].wrapping_add(0x0000000C)) as u32;
                p.r[2] = p.r32(p.r[9].wrapping_add(0x00000004));
                                p.op_mult(p.r[7], p.r[2]);
                p.r[2] = p.r16(p.r[8].wrapping_add(0x00000006)) as u32;
                p.r[4] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[4], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EEB90 } else { 0x800EEB8C };
            }
            0x800EEB8C => {
                p.cycles += 1;
                p.on_break(0x800EEB8C);
                return;
            }
            0x800EEB90 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800EEBA8 } else { 0x800EEB9C };
            }
            0x800EEB9C => {
                p.cycles += 2;
                let b_taken = p.r[4] != p.r[1];
                p.pc = if b_taken { 0x800EEBA8 } else { 0x800EEBA4 };
            }
            0x800EEBA4 => {
                p.cycles += 1;
                p.on_break(0x800EEBA4);
                return;
            }
            0x800EEBA8 => {
                p.cycles += 4;
                p.r[2] = p.lo;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.pc = 0x800EEBB8;
            }
            0x800EEBB8 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800EEBC0 => {
                p.cycles += 29;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[22]);
                p.r[22] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[23]);
                p.r[23] = p.r[6].wrapping_add(0u32);
                p.r[2] = p.r[23] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[23]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r[3].wrapping_add(0x00000418);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.r[20] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[5] = p.r32(p.r[16].wrapping_add(0x0000003C));
                p.r[3] = p.r32(p.r[20].wrapping_add(0x00000014));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000040));
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000018));
                p.r[18] = p.r[5].wrapping_sub(p.r[3]);
                p.r[19] = p.r[4].wrapping_sub(p.r[2]);
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x800EEC34;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80140E04;
                return;
            }
            0x800EEC34 => {
                p.cycles += 7;
                p.r[3] = p.r16(p.r[20].wrapping_add(0x0000000A)) as u32;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < 2049 { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.w8(p.r[29].wrapping_add(0x00000010), 0u32 as u8);
                p.pc = if b_taken { 0x800EEC5C } else { 0x800EEC50 };
            }
            0x800EEC50 => {
                p.cycles += 2;
                let b_taken = (p.r[17] as i32) >= 0;
                p.pc = if b_taken { 0x800EEC5C } else { 0x800EEC58 };
            }
            0x800EEC58 => {
                p.cycles += 1;
                p.r[17] = p.r[17].wrapping_add(0x00001000);
                p.pc = 0x800EEC5C;
            }
            0x800EEC5C => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x00000008)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EEDE8 } else { 0x800EEC78 };
                if b_taken { return; }
            }
            0x800EEC78 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[17] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.op_mult(p.r[18], p.r[18]);
                p.pc = if b_taken { 0x800EEDE8 } else { 0x800EEC94 };
                if b_taken { return; }
            }
            0x800EEC94 => {
                p.cycles += 7;
                p.r[2] = p.lo;
                                                p.op_mult(p.r[19], p.r[19]);
                p.r[3] = p.lo;
                p.r[31] = 0x800EECB0;
                p.r[4] = p.r[2].wrapping_add(p.r[3]);
                p.pc = 0x8013FC44;
                return;
            }
            0x800EECB0 => {
                p.cycles += 7;
                p.r[3] = p.r16(p.r[20].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800EEDE8 } else { 0x800EECCC };
                if b_taken { return; }
            }
            0x800EECCC => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EEDE8 } else { 0x800EECE8 };
                if b_taken { return; }
            }
            0x800EECE8 => {
                p.cycles += 2;
                p.r[31] = 0x800EECF0;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800EEE28;
                return;
            }
            0x800EECF0 => {
                p.cycles += 4;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[3] == 0u32;
                p.r[21] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EED1C } else { 0x800EED00 };
                if b_taken { return; }
            }
            0x800EED00 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000024)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[21] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                p.r[2] = p.r[2] ^ 0x1;
                p.pc = 0x800EED20;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800eed1c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EED1C => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x800EED20;
            }
            0x800EED20 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EEDE8 } else { 0x800EED2C };
            }
            0x800EED2C => {
                p.cycles += 7;
                p.r[30] = p.r32(p.r[22].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000044));
                                p.r[2] = p.r[21].wrapping_sub(p.r[2]);
                p.r[2] = if (p.r[2] as i32) < (p.r[30] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EEDD0 } else { 0x800EED48 };
            }
            0x800EED48 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[22].wrapping_add(0x0000000C));
                p.r[3] = p.r32(p.r[22].wrapping_add(0x00000010));
                p.r[18] = p.r[18].wrapping_sub(p.r[2]);
                p.r[19] = p.r[19].wrapping_sub(p.r[3]);
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x800EED64;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80140E04;
                return;
            }
            0x800EED64 => {
                p.cycles += 9;
                p.op_mult(p.r[18], p.r[18]);
                p.r[3] = p.lo;
                                                p.op_mult(p.r[19], p.r[19]);
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.r[8] = p.lo;
                p.r[31] = 0x800EED88;
                p.r[4] = p.r[3].wrapping_add(p.r[8]);
                p.pc = 0x8013FC44;
                return;
            }
            0x800EED88 => {
                p.cycles += 4;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800EED98;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800EEE28;
                return;
            }
            0x800EED98 => {
                p.cycles += 8;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000044));
                p.r[4] = p.r32(p.r[22].wrapping_add(0x00000014));
                                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[2] as i32) < (p.r[30] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EEDD0 } else { 0x800EEDB8 };
            }
            0x800EEDB8 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[23];
                p.pc = if b_taken { 0x800EEDE8 } else { 0x800EEDD0 };
            }
            0x800EEDD0 => {
                p.cycles += 6;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[29].wrapping_add(0x00000010), p.r[7] as u8);
                p.w8(p.r[16].wrapping_add(0x00000005), p.r[2] as u8);
                p.w16(p.r[16].wrapping_add(0x00000024), p.r[21] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000C), p.r[23] as u16);
                p.w8(p.r[16].wrapping_add(0x00000000), p.r[2] as u8);
                p.pc = 0x800EEDE8;
            }
            0x800EEDE8 => {
                p.cycles += 16;
                p.r[7] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[7].wrapping_add(0u32);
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
            0x800EEE28 => {
                p.cycles += 8;
                p.r[7] = p.r[4].wrapping_add(0u32);
                p.r[2] = p.r16(p.r[7].wrapping_add(0x00000008)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[8] = p.r[6].wrapping_sub(p.r[2]);
                let b_taken = (p.r[8] as i32) >= 0;
                p.r[2] = if (p.r[8] as i32) < 181 { 1 } else { 0 };
                p.pc = if b_taken { 0x800EEE64 } else { 0x800EEE48 };
            }
            0x800EEE48 => {
                p.cycles += 1;
                p.r[8] = p.r[8].wrapping_add(0x00001000);
                p.pc = 0x800EEE4C;
            }
            0x800EEE4C => {
                p.cycles += 2;
                let b_taken = (p.r[8] as i32) < 0;
                p.r[8] = p.r[8].wrapping_add(0x00001000);
                p.pc = if b_taken { 0x800EEE4C } else { 0x800EEE54 };
                if p.cycles >= p.next_event { return; }
            }
            0x800EEE54 => {
                p.cycles += 3;
                p.r[8] = p.r[8].wrapping_add(0xFFFFF000);
                p.r[2] = if (p.r[8] as i32) < 181 { 1 } else { 0 };
                p.pc = 0x800EEE64;
            }
            0x800EEE60 => {
                p.cycles += 1;
                p.r[2] = if (p.r[8] as i32) < 181 { 1 } else { 0 };
                p.pc = 0x800EEE64;
            }
            0x800EEE64 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[8].wrapping_add(0xFFFFF000);
                p.pc = if b_taken { 0x800EEE60 } else { 0x800EEE6C };
                if p.cycles >= p.next_event { return; }
            }
            0x800EEE6C => {
                p.cycles += 21;
                p.r[8] = p.r[8].wrapping_add(0x00001000);
                p.r[3] = p.r16(p.r[7].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r16(p.r[7].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r16(p.r[7].wrapping_add(0x00000004)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[9] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4] << 16;
                p.r[3] = p.r16(p.r[7].wrapping_add(0x00000006)) as u32;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[11] = p.r[5].wrapping_sub(p.r[4]);
                p.r[2] = p.r16(p.r[7].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r8(p.r[7].wrapping_add(0x00000001)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[4] == 0u32;
                p.r[10] = p.r[3].wrapping_sub(p.r[2]);
                p.pc = if b_taken { 0x800EEFD8 } else { 0x800EEEC0 };
                if b_taken { return; }
            }
            0x800EEEC0 => {
                p.cycles += 15;
                p.r[5] = p.r16(p.r[7].wrapping_add(0x0000000C)) as u32;
                p.r[2] = p.r16(p.r[7].wrapping_add(0x0000000E)) as u32;
                p.r[3] = p.r16(p.r[7].wrapping_add(0x0000000C)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[2], p.r[8]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[9]);
                let b_taken = p.r[9] != 0u32;
                p.pc = if b_taken { 0x800EEF00 } else { 0x800EEEFC };
            }
            0x800EEEFC => {
                p.cycles += 1;
                p.on_break(0x800EEEFC);
                return;
            }
            0x800EEF00 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[9] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800EEF18 } else { 0x800EEF0C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800eef0c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EEF0C => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800EEF18 } else { 0x800EEF14 };
            }
            0x800EEF14 => {
                p.cycles += 1;
                p.on_break(0x800EEF14);
                return;
            }
            0x800EEF18 => {
                p.cycles += 16;
                p.r[6] = p.lo;
                p.r[4] = p.r16(p.r[7].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r16(p.r[7].wrapping_add(0x00000012)) as u32;
                p.r[3] = p.r16(p.r[7].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[2], p.r[8]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[9]);
                let b_taken = p.r[9] != 0u32;
                p.pc = if b_taken { 0x800EEF5C } else { 0x800EEF58 };
            }
            0x800EEF58 => {
                p.cycles += 1;
                p.on_break(0x800EEF58);
                return;
            }
            0x800EEF5C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[9] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800EEF74 } else { 0x800EEF68 };
            }
            0x800EEF68 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800EEF74 } else { 0x800EEF70 };
            }
            0x800EEF70 => {
                p.cycles += 1;
                p.on_break(0x800EEF70);
                return;
            }
            0x800EEF74 => {
                p.cycles += 15;
                p.r[2] = p.lo;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5].wrapping_add(p.r[6]);
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r[4].wrapping_sub(p.r[5]);
                p.op_mult(p.r[2], p.r[11]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[10]);
                let b_taken = p.r[10] != 0u32;
                p.pc = if b_taken { 0x800EEFB4 } else { 0x800EEFB0 };
            }
            0x800EEFB0 => {
                p.cycles += 1;
                p.on_break(0x800EEFB0);
                return;
            }
            0x800EEFB4 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[10] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800EEFCC } else { 0x800EEFC0 };
            }
            0x800EEFC0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800EEFCC } else { 0x800EEFC8 };
            }
            0x800EEFC8 => {
                p.cycles += 1;
                p.on_break(0x800EEFC8);
                return;
            }
            0x800EEFCC => {
                p.cycles += 3;
                p.r[2] = p.lo;
                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.pc = 0x800EF0A8;
                return;
            }
            0x800EEFD8 => {
                p.cycles += 9;
                p.r[3] = p.r16(p.r[7].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r16(p.r[7].wrapping_add(0x0000000C)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.op_mult(p.r[2], p.r[11]);
                p.pc = if b_taken { 0x800EF05C } else { 0x800EEFFC };
                if b_taken { return; }
            }
            0x800EEFFC => {
                p.cycles += 14;
                p.r[3] = p.r16(p.r[7].wrapping_add(0x0000000E)) as u32;
                p.r[2] = p.r16(p.r[7].wrapping_add(0x0000000C)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[3].wrapping_sub(p.r[2]);
                p.op_mult(p.r[2], p.r[8]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[9]);
                let b_taken = p.r[9] != 0u32;
                p.pc = if b_taken { 0x800EF038 } else { 0x800EF034 };
            }
            0x800EF034 => {
                p.cycles += 1;
                p.on_break(0x800EF034);
                return;
            }
            0x800EF038 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[9] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800EF050 } else { 0x800EF044 };
            }
            0x800EF044 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800EF050 } else { 0x800EF04C };
            }
            0x800EF04C => {
                p.cycles += 1;
                p.on_break(0x800EF04C);
                return;
            }
            0x800EF050 => {
                p.cycles += 3;
                p.r[3] = p.lo;
                p.pc = 0x800EF094;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ef05c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EF05C => {
                p.cycles += 6;
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[10]);
                let b_taken = p.r[10] != 0u32;
                p.pc = if b_taken { 0x800EF078 } else { 0x800EF074 };
            }
            0x800EF074 => {
                p.cycles += 1;
                p.on_break(0x800EF074);
                return;
            }
            0x800EF078 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[10] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800EF090 } else { 0x800EF084 };
            }
            0x800EF084 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800EF090 } else { 0x800EF08C };
            }
            0x800EF08C => {
                p.cycles += 1;
                p.on_break(0x800EF08C);
                return;
            }
            0x800EF090 => {
                p.cycles += 1;
                p.r[3] = p.lo;
                p.pc = 0x800EF094;
            }
            0x800EF094 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[7].wrapping_add(0x0000000C)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.pc = 0x800EF0A8;
            }
            0x800EF0A8 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800EF0B0 => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EF280 } else { 0x800EF0D8 };
                if b_taken { return; }
            }
            0x800EF0D8 => {
                p.cycles += 2;
                p.r[31] = 0x800EF0E0;
                p.pc = 0x8015531C;
                return;
            }
            0x800EF0E0 => {
                p.cycles += 9;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000014)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[3] = p.lo;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800EF108 } else { 0x800EF104 };
            }
            0x800EF104 => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x0000001F);
                p.pc = 0x800EF108;
            }
            0x800EF108 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000012)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = ((p.r[3] as i32) >> 5) as u32;
                p.pc = if b_taken { 0x800EF174 } else { 0x800EF11C };
            }
            0x800EF11C => {
                p.cycles += 2;
                p.r[31] = 0x800EF124;
                p.pc = 0x8015531C;
                return;
            }
            0x800EF124 => {
                p.cycles += 15;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000012)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 15) as u32;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000012)) as u32;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800EF164 } else { 0x800EF160 };
            }
            0x800EF160 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x0000000F);
                p.pc = 0x800EF164;
            }
            0x800EF164 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 4) as u32;
                p.w16(p.r[16].wrapping_add(0x0000002C), p.r[2] as u16);
                p.r[17] = p.r[17].wrapping_add(0xFFFFFFFF);
                p.pc = 0x800EF178;
            }
            0x800EF174 => {
                p.cycles += 1;
                p.w16(p.r[16].wrapping_add(0x0000002C), 0u32 as u16);
                p.pc = 0x800EF178;
            }
            0x800EF178 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000002C)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800EF194 } else { 0x800EF190 };
                if b_taken { return; }
            }
            0x800EF190 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x0000001F);
                p.pc = 0x800EF194;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ef194(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EF194 => {
                p.cycles += 3;
                p.r[2] = ((p.r[2] as i32) >> 5) as u32;
                p.r[31] = 0x800EF1A0;
                p.r[17] = p.r[17].wrapping_add(p.r[2]);
                p.pc = 0x8015531C;
                return;
            }
            0x800EF1A0 => {
                p.cycles += 6;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 11) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[2] = if (p.r[2] as i32) < (p.r[17] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EF1D0 } else { 0x800EF1B8 };
            }
            0x800EF1B8 => {
                p.cycles += 2;
                p.r[31] = 0x800EF1C0;
                p.pc = 0x8015531C;
                return;
            }
            0x800EF1C0 => {
                p.cycles += 4;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000012)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000012), p.r[3] as u16);
                p.pc = 0x800EF1D0;
            }
            0x800EF1D0 => {
                p.cycles += 13;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000016)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.w16(p.r[16].wrapping_add(0x00000016), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000016)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000024)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EF274 } else { 0x800EF204 };
            }
            0x800EF204 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000012)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 9 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[18] & 0xFF;
                p.pc = if b_taken { 0x800EF248 } else { 0x800EF220 };
            }
            0x800EF220 => {
                p.cycles += 10;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000016)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000024)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x0000000A);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[18] & 0xFF;
                p.pc = if b_taken { 0x800EF274 } else { 0x800EF248 };
            }
            0x800EF248 => {
                p.cycles += 4;
                p.w8(p.r[16].wrapping_add(0x00000001), 0u32 as u8);
                p.w16(p.r[16].wrapping_add(0x00000012), 0u32 as u16);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EF268 } else { 0x800EF258 };
            }
            0x800EF258 => {
                p.cycles += 4;
                p.w8(p.r[16].wrapping_add(0x00000000), 0u32 as u8);
                p.w16(p.r[16].wrapping_add(0x00000016), 0u32 as u16);
                p.pc = 0x800EF274;
            }
            0x800EF268 => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000024)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000016), p.r[2] as u16);
                p.pc = 0x800EF274;
            }
            0x800EF274 => {
                p.cycles += 3;
                p.w16(p.r[16].wrapping_add(0x00000028), 0u32 as u16);
                p.pc = 0x800EF324;
                return;
            }
            0x800EF280 => {
                p.cycles += 2;
                p.r[31] = 0x800EF288;
                p.pc = 0x8015531C;
                return;
            }
            0x800EF288 => {
                p.cycles += 13;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000024)) as u32;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000016)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 5;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EF2C0 } else { 0x800EF2BC };
            }
            0x800EF2BC => {
                p.cycles += 1;
                p.on_break(0x800EF2BC);
                return;
            }
            0x800EF2C0 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800EF2D8 } else { 0x800EF2CC };
            }
            0x800EF2CC => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x800EF2D8 } else { 0x800EF2D4 };
            }
            0x800EF2D4 => {
                p.cycles += 1;
                p.on_break(0x800EF2D4);
                return;
            }
            0x800EF2D8 => {
                p.cycles += 5;
                p.r[3] = p.lo;
                                p.w16(p.r[16].wrapping_add(0x00000014), p.r[3] as u16);
                p.r[31] = 0x800EF2EC;
                p.pc = 0x8015531C;
                return;
            }
            0x800EF2EC => {
                p.cycles += 12;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000028)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000028), p.r[3] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000024)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000016), p.r[2] as u16);
                p.r[2] = p.r[18] & 0xFF;
                p.w8(p.r[16].wrapping_add(0x00000001), 0u32 as u8);
                p.w16(p.r[16].wrapping_add(0x00000012), 0u32 as u16);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EF324 } else { 0x800EF31C };
                if b_taken { return; }
            }
            0x800EF31C => {
                p.cycles += 2;
                p.w8(p.r[16].wrapping_add(0x00000000), 0u32 as u8);
                p.w16(p.r[16].wrapping_add(0x00000016), 0u32 as u16);
                p.pc = 0x800EF324;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ef324(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EF324 => {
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
            0x800EF340 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFE98);
                p.w32(p.r[29].wrapping_add(0x0000015C), p.r[21]);
                p.r[21] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000154), p.r[19]);
                p.r[19] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000160), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000158), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000150), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000014C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000148), p.r[16]);
                p.r[20] = p.r32(p.r[21].wrapping_add(0x00000008));
                p.r[31] = 0x800EF374;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x800F34D4;
                return;
            }
            0x800EF374 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[21].wrapping_add(0x00000000));
                p.r[5] = p.r32(p.r[21].wrapping_add(0x00000004));
                p.r[31] = 0x800EF384;
                p.r[6] = p.r[20].wrapping_add(0u32);
                p.pc = 0x800EFF34;
                return;
            }
            0x800EF384 => {
                p.cycles += 19;
                p.r[3] = 0u32 | 0x78;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r[17] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000001C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), 0u32);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF985C));
                p.r[4] = p.r[29].wrapping_add(0x00000064);
                p.r[5] = p.r[21].wrapping_add(0u32);
                p.r[6] = 0u32 | 0xC;
                p.w8(p.r[29].wrapping_add(0x0000002D), 0u32 as u8);
                p.w16(p.r[29].wrapping_add(0x0000004E), p.r[2] as u16);
                p.r[31] = 0x800EF3D0;
                p.w16(p.r[29].wrapping_add(0x0000004C), p.r[2] as u16);
                p.pc = 0x80138878;
                return;
            }
            0x800EF3D0 => {
                p.cycles += 12;
                p.w8(p.r[29].wrapping_add(0x00000028), 0u32 as u8);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAF92)) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = p.r8(p.r[1].wrapping_add(0xFFFFAFB5)) as u32;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[18] = p.r[3] & 0xFF;
                p.r[2] = if (p.r[18] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x800EF42C } else { 0x800EF400 };
            }
            0x800EF400 => {
                p.cycles += 3;
                p.r[5] = p.r[29].wrapping_add(0x00000028);
                p.r[31] = 0x800EF40C;
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800EE5F0;
                return;
            }
            0x800EF40C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EF41C } else { 0x800EF418 };
            }
            0x800EF418 => {
                p.cycles += 1;
                p.r[19] = 0u32 | 0x1;
                p.pc = 0x800EF41C;
            }
            0x800EF41C => {
                p.cycles += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x800EF400 } else { 0x800EF42C };
                if p.cycles >= p.next_event { return; }
            }
            0x800EF42C => {
                p.cycles += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAA3D)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EF450 } else { 0x800EF444 };
            }
            0x800EF444 => {
                p.cycles += 3;
                p.r[20] = p.r[20].wrapping_add(0xFFFFFFD8);
                let b_taken = (p.r[20] as i32) >= 0;
                p.r[2] = p.r[19] & 0xFF;
                p.pc = if b_taken { 0x800EF458 } else { 0x800EF450 };
            }
            0x800EF450 => {
                p.cycles += 2;
                p.r[19] = 0u32 | 0x1;
                p.r[2] = p.r[19] & 0xFF;
                p.pc = 0x800EF458;
            }
            0x800EF458 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EF374 } else { 0x800EF460 };
                if p.cycles >= p.next_event { return; }
            }
            0x800EF460 => {
                p.cycles += 11;
                p.r[2] = (p.r16(p.r[29].wrapping_add(0x0000004C)) as i16 as i32) as u32;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000160));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000015C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000158));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000154));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000150));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000014C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000148));
                p.r[29] = p.r[29].wrapping_add(0x00000168);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800EF48C => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = if b_taken { 0x800EF4B8 } else { 0x800EF4A4 };
            }
            0x800EF4A4 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x000000C8)) as u32;
                p.r[16] = p.r[4].wrapping_add(0x000006DC);
                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x800EF4EC;
                return;
            }
            0x800EF4B8 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000046A)) as u32;
                p.r[16] = p.r[4].wrapping_add(0x0000071C);
                p.r[2] = p.r[2] << 16;
                p.r[31] = 0x800EF4CC;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x80129AF8;
                return;
            }
            0x800EF4CC => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x8;
                let b_taken = p.r[2] != p.r[3];
                p.r[11] = 0x7FFF0000;
                p.pc = if b_taken { 0x800EF4F0 } else { 0x800EF4D8 };
                if b_taken { return; }
            }
            0x800EF4D8 => {
                p.cycles += 4;
                p.r[2] = p.r[17].wrapping_add(0xFFFFFFFC);
                p.r[2] = if p.r[2] < 0x00000004 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EF4F0 } else { 0x800EF4E8 };
                if b_taken { return; }
            }
            0x800EF4E8 => {
                p.cycles += 1;
                p.r[17] = 0u32 | 0x18;
                p.pc = 0x800EF4EC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ef4ec(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EF4EC => {
                p.cycles += 1;
                p.r[11] = 0x7FFF0000;
                p.pc = 0x800EF4F0;
            }
            0x800EF4F0 => {
                p.cycles += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000AD8));
                p.r[11] = p.r[11] | 0xFFFF;
                p.r[9] = 0u32.wrapping_add(0u32);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[10] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800EF5B4 } else { 0x800EF508 };
            }
            0x800EF508 => {
                p.cycles += 2;
                p.r[12] = p.r[2].wrapping_add(0u32);
                p.r[8] = 0u32.wrapping_add(0u32);
                p.pc = 0x800EF510;
            }
            0x800EF510 => {
                p.cycles += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[8]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00001DFF)) as i8 as i32) as u32;
                                let b_taken = p.r[2] != p.r[17];
                p.pc = if b_taken { 0x800EF5A4 } else { 0x800EF528 };
            }
            0x800EF528 => {
                p.cycles += 17;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[8]);
                p.r[7] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[8]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[8]);
                p.r[6] = (p.r16(p.r[1].wrapping_add(0x00001DF0)) as i16 as i32) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = p.r[2].wrapping_sub(p.r[7]);
                p.r[4] = p.r[4].wrapping_sub(p.r[5]);
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800EF570 } else { 0x800EF56C };
            }
            0x800EF56C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800EF570;
            }
            0x800EF570 => {
                p.cycles += 2;
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x800EF57C } else { 0x800EF578 };
            }
            0x800EF578 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x800EF57C;
            }
            0x800EF57C => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800EF58C } else { 0x800EF588 };
            }
            0x800EF588 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800EF58C;
            }
            0x800EF58C => {
                p.cycles += 4;
                p.r[3] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = if (p.r[3] as i32) < (p.r[11] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EF5A4 } else { 0x800EF59C };
            }
            0x800EF59C => {
                p.cycles += 2;
                p.r[10] = p.r[9].wrapping_add(0u32);
                p.r[11] = p.r[3].wrapping_add(0u32);
                p.pc = 0x800EF5A4;
            }
            0x800EF5A4 => {
                p.cycles += 4;
                p.r[9] = p.r[9].wrapping_add(0x00000001);
                p.r[2] = if (p.r[9] as i32) < (p.r[12] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[8] = p.r[8].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x800EF510 } else { 0x800EF5B4 };
                if p.cycles >= p.next_event { return; }
            }
            0x800EF5B4 => {
                p.cycles += 7;
                p.r[2] = p.r[10].wrapping_add(0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800EF5D0 => {
                p.cycles += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[23]);
                p.r[23] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[30]);
                p.r[30] = p.r[5].wrapping_add(0u32);
                p.r[2] = p.r[30] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.pc = if b_taken { 0x800EF61C } else { 0x800EF60C };
            }
            0x800EF60C => {
                p.cycles += 4;
                p.r[18] = p.r[23].wrapping_add(0x000006DC);
                p.r[19] = p.r[23].wrapping_add(0x0000014C);
                p.r[17] = p.r[23].wrapping_add(0x000005A4);
                p.pc = 0x800EF628;
            }
            0x800EF61C => {
                p.cycles += 3;
                p.r[18] = p.r[23].wrapping_add(0x0000071C);
                p.r[19] = p.r[23].wrapping_add(0x000004FC);
                p.r[17] = p.r[23].wrapping_add(0x000005E4);
                p.pc = 0x800EF628;
            }
            0x800EF628 => {
                p.cycles += 23;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000048)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000004E)) as u32;
                p.r[16] = p.r[18].wrapping_add(0x00000050);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000042)) as u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[6] = p.r[17].wrapping_add(0x00000048);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[31] = 0x800EF684;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.pc = 0x80154118;
                return;
            }
            0x800EF684 => {
                p.cycles += 37;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000048));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000054), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000004C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000058), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000050));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x0000005C), p.r[2]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000048)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[3]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000004E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000042)) as u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[6] = p.r[17].wrapping_add(0x00000090);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[31] = 0x800EF718;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.pc = 0x80154118;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ef718(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EF718 => {
                p.cycles += 38;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000090));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x0000009C), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000094));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x000000A0), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000098));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x000000A4), p.r[2]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000048)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000050)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000042)) as u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[6] = p.r[17].wrapping_add(0x000000D8);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[31] = 0x800EF7B0;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.pc = 0x80154118;
                return;
            }
            0x800EF7B0 => {
                p.cycles += 37;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000D8));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x000000E4), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000DC));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x000000E8), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000E0));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x000000EC), p.r[2]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000048)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[3]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000050)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000042)) as u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[6] = p.r[17].wrapping_add(0x00000120);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[31] = 0x800EF844;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.pc = 0x80154118;
                return;
            }
            0x800EF844 => {
                p.cycles += 21;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000120));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x0000012C), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000124));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000130), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000128));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000134), p.r[2]);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000008)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800EF89C } else { 0x800EF898 };
            }
            0x800EF898 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x0000001F);
                p.pc = 0x800EF89C;
            }
            0x800EF89C => {
                p.cycles += 8;
                p.r[2] = ((p.r[2] as i32) >> 5) as u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800EF8C0 } else { 0x800EF8BC };
            }
            0x800EF8BC => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x0000001F);
                p.pc = 0x800EF8C0;
            }
            0x800EF8C0 => {
                p.cycles += 8;
                p.r[2] = ((p.r[2] as i32) >> 5) as u32;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000C)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = p.r[18].wrapping_add(0x00000090);
                p.pc = if b_taken { 0x800EF8E4 } else { 0x800EF8E0 };
            }
            0x800EF8E0 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x0000001F);
                p.pc = 0x800EF8E4;
            }
            0x800EF8E4 => {
                p.cycles += 5;
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[6] = p.r[17].wrapping_add(0x0000000C);
                p.r[2] = ((p.r[2] as i32) >> 5) as u32;
                p.r[31] = 0x800EF8F8;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.pc = 0x80154118;
                return;
            }
            0x800EF8F8 => {
                p.cycles += 48;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000054));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000054), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000058));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000058), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000005C));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000014));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x0000005C), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000005C));
                                p.w16(p.r[17].wrapping_add(0x00000034), p.r[2] as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000009C));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x0000009C), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000A0));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x000000A0), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000A4));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000014));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x000000A4), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000A4));
                                p.w16(p.r[17].wrapping_add(0x0000007C), p.r[2] as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000E4));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x000000E4), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000E8));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x000000E8), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000EC));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000014));
                p.pc = 0x800EF9B8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ef9b8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EF9B8 => {
                p.cycles += 29;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x000000EC), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000EC));
                                p.w16(p.r[17].wrapping_add(0x000000C4), p.r[2] as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000012C));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x0000012C), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000130));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000130), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000134));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000014));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000134), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000134));
                                p.w16(p.r[17].wrapping_add(0x0000010C), p.r[2] as u16);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000054));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000058));
                p.r[6] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[31] = 0x800EFA2C;
                p.pc = 0x800EFF34;
                return;
            }
            0x800EFA2C => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000009C));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x000000A0));
                p.r[6] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[31] = 0x800EFA40;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800EFF34;
                return;
            }
            0x800EFA40 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x000000E4));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x000000E8));
                p.r[6] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[31] = 0x800EFA54;
                p.r[21] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800EFF34;
                return;
            }
            0x800EFA54 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000012C));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000130));
                p.r[6] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[31] = 0x800EFA68;
                p.r[20] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800EFF34;
                return;
            }
            0x800EFA68 => {
                p.cycles += 8;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000070)) as u32;
                p.r[18] = p.r[2].wrapping_add(0u32);
                p.r[3] = if 0u32 < p.r[3] { 1 } else { 0 };
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let b_taken = p.r[16] == p.r[4];
                p.r[22] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EFAB8 } else { 0x800EFA88 };
            }
            0x800EFA88 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000000B8)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[16] == p.r[2];
                p.r[7] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EFABC } else { 0x800EFAA0 };
            }
            0x800EFAA0 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000100)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[16] != p.r[2];
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800EFABC } else { 0x800EFAB8 };
            }
            0x800EFAB8 => {
                p.cycles += 1;
                p.r[7] = 0u32 | 0x1;
                p.pc = 0x800EFABC;
            }
            0x800EFABC => {
                p.cycles += 7;
                p.r[6] = p.r16(p.r[19].wrapping_add(0x0000003E)) as u32;
                p.r[4] = p.r[17].wrapping_add(0x00000018);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[22]);
                p.r[6] = p.r[6] << 16;
                p.r[31] = 0x800EFAD8;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.pc = 0x800EFCBC;
                return;
            }
            0x800EFAD8 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000028)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[21] == p.r[2];
                p.r[7] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EFB24 } else { 0x800EFAF0 };
            }
            0x800EFAF0 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000000B8)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[21] == p.r[2];
                p.pc = if b_taken { 0x800EFB24 } else { 0x800EFB08 };
            }
            0x800EFB08 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000100)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[21] != p.r[2];
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800EFB24 } else { 0x800EFB20 };
            }
            0x800EFB20 => {
                p.cycles += 1;
                p.r[7] = 0u32 | 0x1;
                p.pc = 0x800EFB24;
            }
            0x800EFB24 => {
                p.cycles += 7;
                p.r[6] = p.r16(p.r[19].wrapping_add(0x0000003E)) as u32;
                p.r[4] = p.r[17].wrapping_add(0x00000060);
                p.r[5] = p.r[21].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[22]);
                p.r[6] = p.r[6] << 16;
                p.r[31] = 0x800EFB40;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.pc = 0x800EFCBC;
                return;
            }
            0x800EFB40 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000028)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[20] == p.r[2];
                p.r[7] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EFB8C } else { 0x800EFB58 };
            }
            0x800EFB58 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000070)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[20] == p.r[2];
                p.pc = if b_taken { 0x800EFB8C } else { 0x800EFB70 };
            }
            0x800EFB70 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000100)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[20] != p.r[2];
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800EFB8C } else { 0x800EFB88 };
            }
            0x800EFB88 => {
                p.cycles += 1;
                p.r[7] = 0u32 | 0x1;
                p.pc = 0x800EFB8C;
            }
            0x800EFB8C => {
                p.cycles += 7;
                p.r[6] = p.r16(p.r[19].wrapping_add(0x0000003E)) as u32;
                p.r[4] = p.r[17].wrapping_add(0x000000A8);
                p.r[5] = p.r[20].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[22]);
                p.r[6] = p.r[6] << 16;
                p.r[31] = 0x800EFBA8;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.pc = 0x800EFCBC;
                return;
            }
            0x800EFBA8 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000028)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[18] == p.r[2];
                p.r[7] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EFBF4 } else { 0x800EFBC0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800efbc0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EFBC0 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000070)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[18] == p.r[2];
                p.pc = if b_taken { 0x800EFBF4 } else { 0x800EFBD8 };
            }
            0x800EFBD8 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000000B8)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[18] != p.r[2];
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800EFBF4 } else { 0x800EFBF0 };
            }
            0x800EFBF0 => {
                p.cycles += 1;
                p.r[7] = 0u32 | 0x1;
                p.pc = 0x800EFBF4;
            }
            0x800EFBF4 => {
                p.cycles += 7;
                p.r[6] = p.r16(p.r[19].wrapping_add(0x0000003E)) as u32;
                p.r[4] = p.r[17].wrapping_add(0x000000F0);
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[22]);
                p.r[6] = p.r[6] << 16;
                p.r[31] = 0x800EFC10;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.pc = 0x800EFCBC;
                return;
            }
            0x800EFC10 => {
                p.cycles += 3;
                p.r[2] = p.r[30] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EFC84 } else { 0x800EFC1C };
            }
            0x800EFC1C => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[21];
                p.pc = if b_taken { 0x800EFC38 } else { 0x800EFC24 };
            }
            0x800EFC24 => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[20];
                p.pc = if b_taken { 0x800EFC38 } else { 0x800EFC2C };
            }
            0x800EFC2C => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[18];
                p.pc = if b_taken { 0x800EFC38 } else { 0x800EFC34 };
            }
            0x800EFC34 => {
                p.cycles += 1;
                p.w16(p.r[23].wrapping_add(0x000000C8), p.r[16] as u16);
                p.pc = 0x800EFC38;
            }
            0x800EFC38 => {
                p.cycles += 7;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAAA6)) as u32;
                p.r[3] = 0u32 | 0x1;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800EFC88 } else { 0x800EFC54 };
            }
            0x800EFC54 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[23].wrapping_add(0x0000010C));
                p.r[2] = 0u32 | 0x3;
                let b_taken = p.r[3] == p.r[2];
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EFC74 } else { 0x800EFC64 };
            }
            0x800EFC64 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[23].wrapping_add(0x0000010C));
                p.r[2] = 0u32 | 0x4;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x800EFC88 } else { 0x800EFC74 };
            }
            0x800EFC74 => {
                p.cycles += 2;
                p.r[31] = 0x800EFC7C;
                p.r[5] = 0u32 | 0x2;
                p.pc = 0x800E7380;
                return;
            }
            0x800EFC7C => {
                p.cycles += 2;
                p.pc = 0x800EFC88;
            }
            0x800EFC84 => {
                p.cycles += 1;
                p.w16(p.r[23].wrapping_add(0x0000046A), p.r[16] as u16);
                p.pc = 0x800EFC88;
            }
            0x800EFC88 => {
                p.cycles += 13;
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
                p.pc = j_tgt;
                return;
            }
            0x800EFCBC => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAA3D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800EFD1C } else { 0x800EFCF4 };
            }
            0x800EFCF4 => {
                p.cycles += 10;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000010)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF985C));
                p.pc = 0x800EFD1C;
            }
            0x800EFD1C => {
                p.cycles += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAA3D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] << 1;
                p.pc = if b_taken { 0x800EFD50 } else { 0x800EFD34 };
                if b_taken { return; }
            }
            0x800EFD34 => {
                p.cycles += 7;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFF985C));
                p.pc = 0x800EFD54;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800efd50(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EFD50 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x800EFD54;
            }
            0x800EFD54 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[5];
                p.pc = if b_taken { 0x800EFF04 } else { 0x800EFD6C };
                if b_taken { return; }
            }
            0x800EFD6C => {
                p.cycles += 10;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAA60)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[4].wrapping_sub(p.r[3]);
                p.pc = if b_taken { 0x800EFDA0 } else { 0x800EFD94 };
            }
            0x800EFD94 => {
                p.cycles += 2;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800EFDA0 } else { 0x800EFD9C };
            }
            0x800EFD9C => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = 0x800EFDA0;
            }
            0x800EFDA0 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000044));
                let b_taken = (p.r[3] as i32) <= 0;
                p.r[8] = p.r[2].wrapping_sub(p.r[4]);
                p.pc = if b_taken { 0x800EFDF0 } else { 0x800EFDAC };
            }
            0x800EFDAC => {
                p.cycles += 4;
                p.r[2] = 0u32.wrapping_sub(p.r[6]);
                p.r[2] = if (p.r[2] as i32) < (p.r[8] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[7] & 0xFF;
                p.pc = if b_taken { 0x800EFDC4 } else { 0x800EFDBC };
            }
            0x800EFDBC => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EFF20 } else { 0x800EFDC4 };
                if b_taken { return; }
            }
            0x800EFDC4 => {
                p.cycles += 6;
                p.w16(p.r[16].wrapping_add(0x00000010), p.r[5] as u16);
                p.w16(p.r[16].wrapping_add(0x00000026), p.r[4] as u16);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EFF20 } else { 0x800EFDDC };
                if b_taken { return; }
            }
            0x800EFDDC => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000044));
                                p.w16(p.r[16].wrapping_add(0x00000016), p.r[2] as u16);
                p.pc = 0x800EFEF0;
                return;
            }
            0x800EFDF0 => {
                p.cycles += 2;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800EFE90 } else { 0x800EFDF8 };
                if b_taken { return; }
            }
            0x800EFDF8 => {
                p.cycles += 6;
                p.w16(p.r[16].wrapping_add(0x00000010), p.r[5] as u16);
                p.w16(p.r[16].wrapping_add(0x00000026), p.r[4] as u16);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EFEA8 } else { 0x800EFE10 };
                if b_taken { return; }
            }
            0x800EFE10 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EFE38 } else { 0x800EFE20 };
            }
            0x800EFE20 => {
                p.cycles += 6;
                p.w8(p.r[16].wrapping_add(0x00000001), p.r[2] as u8);
                p.w16(p.r[16].wrapping_add(0x00000012), 0u32 as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000044));
                                p.w16(p.r[16].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x800EFE38;
            }
            0x800EFE38 => {
                p.cycles += 3;
                p.w8(p.r[16].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[31] = 0x800EFE44;
                p.pc = 0x8015531C;
                return;
            }
            0x800EFE44 => {
                p.cycles += 6;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = 0u32.wrapping_add(0xFFFFFFE0);
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EFE60 } else { 0x800EFE5C };
            }
            0x800EFE5C => {
                p.cycles += 1;
                p.on_break(0x800EFE5C);
                return;
            }
            0x800EFE60 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800EFE78 } else { 0x800EFE6C };
                if b_taken { return; }
            }
            0x800EFE6C => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x800EFE78 } else { 0x800EFE74 };
                if b_taken { return; }
            }
            0x800EFE74 => {
                p.cycles += 1;
                p.on_break(0x800EFE74);
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800efe78(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EFE78 => {
                p.cycles += 6;
                p.r[3] = p.lo;
                                p.w16(p.r[16].wrapping_add(0x00000014), p.r[3] as u16);
                p.w16(p.r[16].wrapping_add(0x00000028), 0u32 as u16);
                p.pc = 0x800EFDDC;
                return;
            }
            0x800EFE90 => {
                p.cycles += 6;
                p.w16(p.r[16].wrapping_add(0x00000010), p.r[5] as u16);
                p.w16(p.r[16].wrapping_add(0x00000026), p.r[4] as u16);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EFF20 } else { 0x800EFEA8 };
            }
            0x800EFEA8 => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[3] = p.r8(p.r[1].wrapping_add(0xFFFFAF92)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EFEF0 } else { 0x800EFECC };
            }
            0x800EFECC => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[3] = p.r8(p.r[1].wrapping_add(0xFFFFAFB5)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800EFF20 } else { 0x800EFEF0 };
            }
            0x800EFEF0 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000026)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000024), p.r[2] as u16);
                p.pc = 0x800EFF20;
            }
            0x800EFF04 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000026)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[4];
                p.pc = if b_taken { 0x800EFF20 } else { 0x800EFF1C };
            }
            0x800EFF1C => {
                p.cycles += 1;
                p.w16(p.r[16].wrapping_add(0x00000026), p.r[4] as u16);
                p.pc = 0x800EFF20;
            }
            0x800EFF20 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800EFF34 => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF0);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFAFD8);
                p.w32(p.r[29].wrapping_add(0x0000000C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000008), p.r[16]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[25] = p.r[4].wrapping_add(0u32);
                p.r[10] = 0u32.wrapping_add(0u32);
                let b_taken = p.r[3] == 0u32;
                p.r[15] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x800F02B8 } else { 0x800EFF5C };
                if b_taken { return; }
            }
            0x800EFF5C => {
                p.cycles += 7;
                p.r[16] = p.r[2].wrapping_add(0xFFFFEAAC);
                p.r[6] = p.r[6].wrapping_add(0x00000050);
                p.r[24] = p.r[3].wrapping_add(0u32);
                p.r[12] = 0u32.wrapping_add(0u32);
                p.r[11] = p.r[2].wrapping_add(0xFFFFEA20);
                p.r[14] = p.r[2].wrapping_add(0xFFFFEB38);
                p.r[13] = p.r[2].wrapping_add(0xFFFFEB7E);
                p.pc = 0x800EFF78;
            }
            0x800EFF78 => {
                p.cycles += 12;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[12]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF9854));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[12]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF9858));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[10]);
                p.r[4] = p.r8(p.r[1].wrapping_add(0xFFFFAA1A)) as u32;
                p.r[8] = p.r[25].wrapping_sub(p.r[2]);
                let b_taken = p.r[4] == 0u32;
                p.r[7] = p.r[5].wrapping_sub(p.r[3]);
                p.pc = if b_taken { 0x800F0024 } else { 0x800EFFA8 };
            }
            0x800EFFA8 => {
                p.cycles += 14;
                p.r[2] = p.r16(p.r[13].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[8], p.r[2]);
                p.r[2] = p.r16(p.r[14].wrapping_add(0x00000000)) as u32;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[7], p.r[2]);
                p.r[9] = p.lo;
                p.r[3] = p.r[3].wrapping_sub(p.r[9]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800EFFE4 } else { 0x800EFFE0 };
            }
            0x800EFFE0 => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                p.pc = 0x800EFFE4;
            }
            0x800EFFE4 => {
                p.cycles += 14;
                p.r[2] = p.r16(p.r[13].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[7], p.r[2]);
                p.r[2] = p.r16(p.r[14].wrapping_add(0x00000000)) as u32;
                p.r[4] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[8], p.r[2]);
                p.r[7] = p.lo;
                p.r[2] = p.r[4].wrapping_add(p.r[7]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[8] = ((p.r[3] as i32) >> 12) as u32;
                p.pc = if b_taken { 0x800F0020 } else { 0x800F001C };
            }
            0x800F001C => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                p.pc = 0x800F0020;
            }
            0x800F0020 => {
                p.cycles += 1;
                p.r[7] = ((p.r[2] as i32) >> 12) as u32;
                p.pc = 0x800F0024;
            }
            0x800F0024 => {
                p.cycles += 2;
                let b_taken = (p.r[8] as i32) < 0;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800F0274 } else { 0x800F002C };
                if b_taken { return; }
            }
            0x800F002C => {
                p.cycles += 2;
                let b_taken = (p.r[7] as i32) < 0;
                p.r[2] = p.r[4] & 0xFF;
                p.pc = if b_taken { 0x800F0278 } else { 0x800F0034 };
                if b_taken { return; }
            }
            0x800F0034 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[11].wrapping_add(0x00000000));
                                p.r[2] = if (p.r[2] as i32) < (p.r[8] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[10] << 2;
                p.pc = if b_taken { 0x800F0274 } else { 0x800F0048 };
                if b_taken { return; }
            }
            0x800F0048 => {
                p.cycles += 6;
                p.r[9] = p.r[3].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[9].wrapping_add(0x00000000));
                                p.r[2] = if (p.r[2] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[4] & 0xFF;
                p.pc = if b_taken { 0x800F0278 } else { 0x800F0060 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f0060(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F0060 => {
                p.cycles += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[10]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAA83)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F00EC } else { 0x800F0078 };
            }
            0x800F0078 => {
                p.cycles += 7;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[10]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAA83)) as u32;
                p.r[3] = 0u32 | 0x2;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800F00F4 } else { 0x800F0094 };
            }
            0x800F0094 => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[9].wrapping_add(0x00000000));
                                p.op_mult(p.r[8], p.r[2]);
                p.r[2] = p.r32(p.r[11].wrapping_add(0x00000000));
                p.r[3] = p.lo;
                                                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F00C0 } else { 0x800F00BC };
            }
            0x800F00BC => {
                p.cycles += 1;
                p.on_break(0x800F00BC);
                return;
            }
            0x800F00C0 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800F00D8 } else { 0x800F00CC };
            }
            0x800F00CC => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x800F00D8 } else { 0x800F00D4 };
            }
            0x800F00D4 => {
                p.cycles += 1;
                p.on_break(0x800F00D4);
                return;
            }
            0x800F00D8 => {
                p.cycles += 5;
                p.r[2] = p.lo;
                                p.r[2] = if (p.r[2] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[4] & 0xFF;
                p.pc = if b_taken { 0x800F0278 } else { 0x800F00EC };
                if b_taken { return; }
            }
            0x800F00EC => {
                p.cycles += 2;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x800F0274;
                return;
            }
            0x800F00F4 => {
                p.cycles += 7;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[10]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAA83)) as u32;
                p.r[3] = 0u32 | 0x1;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800F0274 } else { 0x800F0110 };
                if b_taken { return; }
            }
            0x800F0110 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[11].wrapping_add(0x00000000));
                                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800F0124 } else { 0x800F0120 };
            }
            0x800F0120 => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000003);
                p.pc = 0x800F0124;
            }
            0x800F0124 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[9].wrapping_add(0x00000000));
                p.r[9] = ((p.r[3] as i32) >> 2) as u32;
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = ((p.r[2] as i32) >> 1) as u32;
                p.r[2] = if (p.r[8] as i32) < (p.r[9] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[4] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x800F01DC } else { 0x800F0144 };
                if b_taken { return; }
            }
            0x800F0144 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F0194 } else { 0x800F014C };
                if b_taken { return; }
            }
            0x800F014C => {
                p.cycles += 8;
                p.r[7] = p.r[7].wrapping_sub(p.r[4]);
                p.op_mult(p.r[7], p.r[9]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x800F0170 } else { 0x800F016C };
            }
            0x800F016C => {
                p.cycles += 1;
                p.on_break(0x800F016C);
                return;
            }
            0x800F0170 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800F0188 } else { 0x800F017C };
            }
            0x800F017C => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800F0188 } else { 0x800F0184 };
            }
            0x800F0184 => {
                p.cycles += 1;
                p.on_break(0x800F0184);
                return;
            }
            0x800F0188 => {
                p.cycles += 3;
                p.r[2] = p.lo;
                p.r[2] = if (p.r[2] as i32) < (p.r[8] as i32) { 1 } else { 0 };
                p.pc = 0x800F0270;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f0194(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F0194 => {
                p.cycles += 8;
                p.r[2] = p.r[4].wrapping_sub(p.r[7]);
                p.op_mult(p.r[2], p.r[9]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x800F01B8 } else { 0x800F01B4 };
            }
            0x800F01B4 => {
                p.cycles += 1;
                p.on_break(0x800F01B4);
                return;
            }
            0x800F01B8 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800F01D0 } else { 0x800F01C4 };
            }
            0x800F01C4 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800F01D0 } else { 0x800F01CC };
            }
            0x800F01CC => {
                p.cycles += 1;
                p.on_break(0x800F01CC);
                return;
            }
            0x800F01D0 => {
                p.cycles += 3;
                p.r[2] = p.lo;
                p.r[2] = if (p.r[2] as i32) < (p.r[8] as i32) { 1 } else { 0 };
                p.pc = 0x800F0270;
            }
            0x800F01DC => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[11].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_sub(p.r[9]);
                p.r[2] = if (p.r[8] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F00EC } else { 0x800F01F4 };
                if b_taken { return; }
            }
            0x800F01F4 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[11].wrapping_add(0x00000000));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F0210 } else { 0x800F020C };
            }
            0x800F020C => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000003);
                p.pc = 0x800F0210;
            }
            0x800F0210 => {
                p.cycles += 5;
                p.r[2] = ((p.r[2] as i32) >> 2) as u32;
                p.r[8] = p.r[8].wrapping_sub(p.r[2]);
                p.r[2] = if (p.r[7] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.op_mult(p.r[7], p.r[9]);
                p.pc = if b_taken { 0x800F0230 } else { 0x800F0224 };
            }
            0x800F0224 => {
                p.cycles += 3;
                p.r[7] = p.r[7].wrapping_sub(p.r[4]);
                p.r[2] = p.r[4].wrapping_sub(p.r[7]);
                p.op_mult(p.r[2], p.r[9]);
                p.pc = 0x800F0230;
            }
            0x800F0230 => {
                p.cycles += 6;
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x800F024C } else { 0x800F0248 };
            }
            0x800F0248 => {
                p.cycles += 1;
                p.on_break(0x800F0248);
                return;
            }
            0x800F024C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800F0264 } else { 0x800F0258 };
            }
            0x800F0258 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800F0264 } else { 0x800F0260 };
            }
            0x800F0260 => {
                p.cycles += 1;
                p.on_break(0x800F0260);
                return;
            }
            0x800F0264 => {
                p.cycles += 3;
                p.r[2] = p.lo;
                                p.r[2] = if (p.r[8] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                p.pc = 0x800F0270;
            }
            0x800F0270 => {
                p.cycles += 1;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800F0274;
            }
            0x800F0274 => {
                p.cycles += 1;
                p.r[2] = p.r[4] & 0xFF;
                p.pc = 0x800F0278;
            }
            0x800F0278 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F029C } else { 0x800F0280 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f0280(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F0280 => {
                p.cycles += 7;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[12]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF985C));
                                p.r[2] = if (p.r[2] as i32) < (p.r[6] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[15] = p.r[10].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F02B8 } else { 0x800F029C };
            }
            0x800F029C => {
                p.cycles += 7;
                p.r[12] = p.r[12].wrapping_add(0x0000000C);
                p.r[11] = p.r[11].wrapping_add(0x00000004);
                p.r[14] = p.r[14].wrapping_add(0x00000002);
                p.r[10] = p.r[10].wrapping_add(0x00000001);
                p.r[2] = if (p.r[10] as i32) < (p.r[24] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[13] = p.r[13].wrapping_add(0x00000002);
                p.pc = if b_taken { 0x800EFF78 } else { 0x800F02B8 };
                if b_taken { return; }
            }
            0x800F02B8 => {
                p.cycles += 6;
                p.r[2] = p.r[15].wrapping_add(0u32);
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000000C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000008));
                p.r[29] = p.r[29].wrapping_add(0x00000010);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800F02D0 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x800F02EC;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = 0x80129AF8;
                return;
            }
            0x800F02EC => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x5;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x800F030C } else { 0x800F02F8 };
            }
            0x800F02F8 => {
                p.cycles += 2;
                p.r[31] = 0x800F0300;
                p.pc = 0x80129AF8;
                return;
            }
            0x800F0300 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x6;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F0328 } else { 0x800F030C };
            }
            0x800F030C => {
                p.cycles += 2;
                p.r[31] = 0x800F0314;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800F0340;
                return;
            }
            0x800F0314 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 480 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F0328 } else { 0x800F0320 };
            }
            0x800F0320 => {
                p.cycles += 2;
                p.r[17] = 0u32 | 0x1;
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800F0328;
            }
            0x800F0328 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800F0340 => {
                p.cycles += 21;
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
                p.r[7] = 0u32 | 0x1F40;
                p.r[6] = p.r[6].wrapping_sub(p.r[5]);
                let b_taken = p.r[3] != 0u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.pc = if b_taken { 0x800F0448 } else { 0x800F0394 };
                if b_taken { return; }
            }
            0x800F0394 => {
                p.cycles += 7;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[8]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAA83)) as u32;
                                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F0448 } else { 0x800F03B0 };
                if b_taken { return; }
            }
            0x800F03B0 => {
                p.cycles += 12;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFF99F8);
                p.r[2] = p.r[8] << 2;
                p.r[5] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[2] = if (p.r[6] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = p.r[6].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F03EC } else { 0x800F03E0 };
            }
            0x800F03E0 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                                p.r[7] = p.r[2].wrapping_sub(p.r[6]);
                p.pc = 0x800F03EC;
            }
            0x800F03EC => {
                p.cycles += 12;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFF9A84);
                p.r[2] = p.r[8] << 2;
                p.r[5] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[4] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x800F042C } else { 0x800F041C };
            }
            0x800F041C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F0448 } else { 0x800F0424 };
                if b_taken { return; }
            }
            0x800F0424 => {
                p.cycles += 2;
                p.r[7] = p.r[4].wrapping_add(0u32);
                p.pc = 0x800F0448;
                return;
            }
            0x800F042C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[2] = if (p.r[4] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F0448 } else { 0x800F043C };
                if b_taken { return; }
            }
            0x800F043C => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                                p.r[7] = p.r[2].wrapping_sub(p.r[4]);
                p.pc = 0x800F0448;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

