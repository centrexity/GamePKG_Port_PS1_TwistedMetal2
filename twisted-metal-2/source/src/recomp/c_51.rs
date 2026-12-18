// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8011FD10 {
        if v_pc >= 0x8011ECD4 && v_pc <= 0x8011EDC4 { f_8011ecd4(p); return; }
        if v_pc >= 0x8011EDD0 && v_pc <= 0x8011F04C { f_8011edd0(p); return; }
        if v_pc >= 0x8011F060 && v_pc <= 0x8011F1D0 { f_8011f060(p); return; }
        if v_pc >= 0x8011F1D8 && v_pc <= 0x8011F2B0 { f_8011f1d8(p); return; }
        if v_pc >= 0x8011F2B8 && v_pc <= 0x8011F53C { f_8011f2b8(p); return; }
        if v_pc >= 0x8011F544 && v_pc <= 0x8011F7C0 { f_8011f544(p); return; }
        if v_pc >= 0x8011F7C8 && v_pc <= 0x8011FA2C { f_8011f7c8(p); return; }
        if v_pc >= 0x8011FA8C && v_pc <= 0x8011FD04 { f_8011fa8c(p); return; }
    } else {
        if v_pc >= 0x8011FD10 && v_pc <= 0x8011FF98 { f_8011fd10(p); return; }
        if v_pc >= 0x8011FFB4 && v_pc <= 0x80120214 { f_8011ffb4(p); return; }
        if v_pc >= 0x80120224 && v_pc <= 0x80120490 { f_80120224(p); return; }
        if v_pc >= 0x801204A8 && v_pc <= 0x80120744 { f_801204a8(p); return; }
        if v_pc >= 0x8012075C && v_pc <= 0x801209C0 { f_8012075c(p); return; }
        if v_pc >= 0x801209DC && v_pc <= 0x80120BC0 { f_801209dc(p); return; }
        if v_pc >= 0x80120BD4 && v_pc <= 0x80120D04 { f_80120bd4(p); return; }
        if v_pc >= 0x80120D08 && v_pc <= 0x80120E9C { f_80120d08(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_8011ecd4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011ECD4 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x8;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0u32 | 0x50;
                p.pc = if b_taken { 0x8011ECE4 } else { 0x8011ECE0 };
            }
            0x8011ECE0 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0xFFFFFCE0);
                p.pc = 0x8011ECE4;
            }
            0x8011ECE4 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011ECF4 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x8011ED10;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = 0x80129AF8;
                return;
            }
            0x8011ED10 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x8;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x8011ED34 } else { 0x8011ED1C };
            }
            0x8011ED1C => {
                p.cycles += 2;
                p.r[31] = 0x8011ED24;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011ED4C;
                return;
            }
            0x8011ED24 => {
                p.cycles += 4;
                p.r[2] = p.r[2] & 0xFF;
                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.r[16] = p.r[2] << 1;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8011ED34;
            }
            0x8011ED34 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011ED4C => {
                p.cycles += 4;
                p.r[2] = p.r[4].wrapping_add(0xFFFFFFFC);
                p.r[2] = if p.r[2] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8011ED7C } else { 0x8011ED5C };
            }
            0x8011ED5C => {
                p.cycles += 4;
                p.r[2] = p.r[4].wrapping_add(0xFFFFFFF2);
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8011ED7C } else { 0x8011ED6C };
            }
            0x8011ED6C => {
                p.cycles += 4;
                p.r[2] = p.r[4].wrapping_add(0xFFFFFFEF);
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011ED80 } else { 0x8011ED7C };
            }
            0x8011ED7C => {
                p.cycles += 1;
                p.r[3] = 0u32 | 0x1;
                p.pc = 0x8011ED80;
            }
            0x8011ED80 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x8011ED88 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x000005F0), p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8011EDA0 } else { 0x8011ED94 };
            }
            0x8011ED94 => {
                p.cycles += 3;
                p.w8(p.r[28].wrapping_add(0x000005E8), p.r[2] as u8);
                p.pc = 0x8011EDA4;
            }
            0x8011EDA0 => {
                p.cycles += 1;
                p.w8(p.r[28].wrapping_add(0x000005E8), 0u32 as u8);
                p.pc = 0x8011EDA4;
            }
            0x8011EDA4 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011EDAC => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005F0));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011EDB8 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005C0));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011EDC4 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x000005E8)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011edd0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011EDD0 => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000600));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[28].wrapping_add(0x000005F8), 0u32);
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x5;
                p.pc = if b_taken { 0x8011EEF4 } else { 0x8011EDF4 };
            }
            0x8011EDF4 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005FC));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007C1C), p.r[2]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x8011EFC0 } else { 0x8011EE08 };
            }
            0x8011EE08 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005D8));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x000005D8), p.r[2]);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8011EE28 } else { 0x8011EE24 };
            }
            0x8011EE24 => {
                p.cycles += 1;
                p.w32(p.r[28].wrapping_add(0x000005D8), 0u32);
                p.pc = 0x8011EE28;
            }
            0x8011EE28 => {
                p.cycles += 36;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005D8));
                                p.r[2] = p.r[3] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[18] = p.r32(p.r[1].wrapping_add(0xFFFF9298));
                p.r[3] = 0x80190000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFF820C));
                                p.r[18] = p.r[18].wrapping_sub(p.r[3]);
                p.op_mult(p.r[18], p.r[18]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[17] = p.r32(p.r[1].wrapping_add(0xFFFF929C));
                p.r[3] = 0x80190000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFF8210));
                p.r[4] = p.lo;
                p.r[17] = p.r[17].wrapping_sub(p.r[3]);
                                p.op_mult(p.r[17], p.r[17]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[16] = p.r32(p.r[1].wrapping_add(0xFFFF92A0));
                p.r[2] = 0x80190000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFF8214));
                                p.r[16] = p.r[16].wrapping_sub(p.r[2]);
                p.r[3] = p.lo;
                p.r[31] = 0x8011EEB8;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.pc = 0x8013FC44;
                return;
            }
            0x8011EEB8 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8011EEC4;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80140E04;
                return;
            }
            0x8011EEC4 => {
                p.cycles += 8;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00007B1C), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00007B1E), 0u32 as u16);
                p.r[31] = 0x8011EEE4;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80140E04;
                return;
            }
            0x8011EEE4 => {
                p.cycles += 4;
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00007B20), p.r[2] as u16);
                p.pc = 0x8011EFC0;
            }
            0x8011EEF4 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005D8));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x000005D8), p.r[2]);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8011EF14 } else { 0x8011EF10 };
            }
            0x8011EF10 => {
                p.cycles += 1;
                p.w32(p.r[28].wrapping_add(0x000005D8), 0u32);
                p.pc = 0x8011EF14;
            }
            0x8011EF14 => {
                p.cycles += 43;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005D8));
                                p.r[2] = p.r[3] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF92A4));
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0x00007B1C);
                p.w16(p.r[4].wrapping_add(0x00000000), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF92A8));
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00007B1E), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF92AC));
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00007B20), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF9298));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B24), p.r[3]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF929C));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B28), p.r[3]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF92A0));
                p.r[5] = 0u32 | 0x7;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B2C), p.r[2]);
                p.r[31] = 0x8011EFC0;
                p.r[4] = p.r[4].wrapping_add(0xFFFFFFF4);
                p.pc = 0x800E7380;
                return;
            }
            0x8011EFC0 => {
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
            0x8011EFDC => {
                p.cycles += 12;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005F4));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x000005F4), p.r[2]);
                p.r[2] = if (p.r[2] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8011F024 } else { 0x8011F00C };
            }
            0x8011F00C => {
                p.cycles += 2;
                p.r[31] = 0x8011F014;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800D181C;
                return;
            }
            0x8011F014 => {
                p.cycles += 4;
                p.w32(p.r[28].wrapping_add(0x000005F4), 0u32);
                p.w8(p.r[28].wrapping_add(0x000005E8), 0u32 as u8);
                p.pc = 0x8011F264;
                return;
            }
            0x8011F024 => {
                p.cycles += 2;
                p.r[31] = 0x8011F02C;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = 0x80124B80;
                return;
            }
            0x8011F02C => {
                p.cycles += 2;
                p.r[31] = 0x8011F034;
                p.pc = 0x8014B3E0;
                return;
            }
            0x8011F034 => {
                p.cycles += 2;
                p.r[31] = 0x8011F03C;
                p.pc = 0x801019DC;
                return;
            }
            0x8011F03C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x8011F0CC } else { 0x8011F04C };
                if b_taken { return; }
            }
            0x8011F04C => {
                p.cycles += 5;
                p.r[18] = 0x80190000;
                p.r[18] = p.r[18].wrapping_add(0xFFFF90FC);
                p.r[19] = 0x80190000;
                p.r[19] = p.r[19].wrapping_add(0xFFFF8B38);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011F060;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011f060(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011F060 => {
                p.cycles += 8;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0xFFFF8B8C));
                p.r[4] = 0x80190000;
                p.r[4] = p.r[4].wrapping_add(0xFFFF8B5C);
                p.r[4] = p.r[16].wrapping_add(p.r[4]);
                p.r[31] = 0x8011F080;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x800FFEFC;
                return;
            }
            0x8011F080 => {
                p.cycles += 11;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[19] = p.r[19].wrapping_add(0x00000004);
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0u32 | 0x64;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0xFFFF936E), p.r[2] as u8);
                p.r[31] = 0x8011F0AC;
                p.r[16] = p.r[16].wrapping_add(0x00000854);
                p.pc = 0x80138888;
                return;
            }
            0x8011F0AC => {
                p.cycles += 8;
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[2] = p.r[2] & 0x3F;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[18].wrapping_add(0x00000000), p.r[3]);
                p.r[4] = if (p.r[17] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[4] != 0u32;
                p.r[18] = p.r[18].wrapping_add(0x00000854);
                p.pc = if b_taken { 0x8011F060 } else { 0x8011F0CC };
                if p.cycles >= p.next_event { return; }
            }
            0x8011F0CC => {
                p.cycles += 2;
                p.r[31] = 0x8011F0D4;
                p.pc = 0x80138888;
                return;
            }
            0x8011F0D4 => {
                p.cycles += 3;
                p.r[3] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[16] = ((p.r[2] as i32) >> 2) as u32;
                p.pc = if b_taken { 0x8011F0E8 } else { 0x8011F0E0 };
            }
            0x8011F0E0 => {
                p.cycles += 2;
                p.r[2] = p.r[3].wrapping_add(0x00000003);
                p.r[16] = ((p.r[2] as i32) >> 2) as u32;
                p.pc = 0x8011F0E8;
            }
            0x8011F0E8 => {
                p.cycles += 8;
                p.r[2] = p.r[16] << 2;
                p.r[16] = p.r[3].wrapping_sub(p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000FC0)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8011F150 } else { 0x8011F108 };
            }
            0x8011F108 => {
                p.cycles += 2;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.pc = 0x8011F110;
            }
            0x8011F110 => {
                p.cycles += 3;
                p.r[2] = if (p.r[16] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8011F120 } else { 0x8011F11C };
            }
            0x8011F11C => {
                p.cycles += 1;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011F120;
            }
            0x8011F120 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000FC0)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8011F150 } else { 0x8011F138 };
            }
            0x8011F138 => {
                p.cycles += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8011F110 } else { 0x8011F148 };
                if p.cycles >= p.next_event { return; }
            }
            0x8011F148 => {
                p.cycles += 2;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x8011F150;
            }
            0x8011F150 => {
                p.cycles += 16;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0x00000FC0), p.r[2] as u8);
                p.r[2] = 0u32 | 0x3;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x000079FC), p.r[2]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007A00), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[28].wrapping_add(0x00000600), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007A04), p.r[2]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007A08), p.r[2]);
                p.r[31] = 0x8011F190;
                p.pc = 0x80129AF8;
                return;
            }
            0x8011F190 => {
                p.cycles += 4;
                p.r[3] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[3] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                p.pc = if b_taken { 0x8011F230 } else { 0x8011F1A0 };
                if b_taken { return; }
            }
            0x8011F1A0 => {
                p.cycles += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFF2E0));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x8011F1B8 => {
                p.cycles += 2;
                p.r[31] = 0x8011F1C0;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8011F284;
                return;
            }
            0x8011F1C0 => {
                p.cycles += 2;
                p.pc = 0x8011F230;
                return;
            }
            0x8011F1C8 => {
                p.cycles += 2;
                p.r[31] = 0x8011F1D0;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8011F510;
                return;
            }
            0x8011F1D0 => {
                p.cycles += 2;
                p.pc = 0x8011F230;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011f1d8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011F1D8 => {
                p.cycles += 2;
                p.r[31] = 0x8011F1E0;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8011F794;
                return;
            }
            0x8011F1E0 => {
                p.cycles += 2;
                p.pc = 0x8011F230;
            }
            0x8011F1E8 => {
                p.cycles += 2;
                p.r[31] = 0x8011F1F0;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8011F9F8;
                return;
            }
            0x8011F1F0 => {
                p.cycles += 2;
                p.pc = 0x8011F230;
            }
            0x8011F1F8 => {
                p.cycles += 2;
                p.r[31] = 0x8011F200;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8011FC6C;
                return;
            }
            0x8011F200 => {
                p.cycles += 2;
                p.pc = 0x8011F230;
            }
            0x8011F208 => {
                p.cycles += 2;
                p.r[31] = 0x8011F210;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8011FEF4;
                return;
            }
            0x8011F210 => {
                p.cycles += 2;
                p.pc = 0x8011F230;
            }
            0x8011F218 => {
                p.cycles += 2;
                p.r[31] = 0x8011F220;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80120178;
                return;
            }
            0x8011F220 => {
                p.cycles += 2;
                p.pc = 0x8011F230;
            }
            0x8011F228 => {
                p.cycles += 2;
                p.r[31] = 0x8011F230;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801203EC;
                return;
            }
            0x8011F230 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8011F264 } else { 0x8011F240 };
            }
            0x8011F240 => {
                p.cycles += 2;
                p.r[16] = 0x80190000;
                p.r[16] = p.r[16].wrapping_add(0xFFFF8B5C);
                p.pc = 0x8011F248;
            }
            0x8011F248 => {
                p.cycles += 2;
                p.r[31] = 0x8011F250;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800F6518;
                return;
            }
            0x8011F250 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000854);
                p.pc = if b_taken { 0x8011F248 } else { 0x8011F264 };
                if p.cycles >= p.next_event { return; }
            }
            0x8011F264 => {
                p.cycles += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011F284 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0u32 | 0x1;
                let b_taken = p.r[4] == p.r[16];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.pc = if b_taken { 0x8011F344 } else { 0x8011F298 };
                if b_taken { return; }
            }
            0x8011F298 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0xB;
                p.pc = if b_taken { 0x8011F2B8 } else { 0x8011F2A4 };
                if b_taken { return; }
            }
            0x8011F2A4 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x8011F3D4 } else { 0x8011F2B0 };
                if b_taken { return; }
            }
            0x8011F2B0 => {
                p.cycles += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0xB;
                p.pc = if b_taken { 0x8011F468 } else { 0x8011F2B8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011f2b8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011F2B8 => {
                p.cycles += 24;
                p.r[3] = 0u32 | 0xA;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF912C), p.r[2]);
                p.r[2] = 0u32 | 0xD;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF9980), p.r[2]);
                p.r[2] = 0u32 | 0xC;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF98EC), p.r[2] as u16);
                p.r[2] = 0u32 | 0x9;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFA1D4), p.r[2]);
                p.r[2] = 0u32 | 0x7;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFAA28), p.r[2]);
                p.r[2] = 0u32 | 0x8;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF9098), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA140), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA994), p.r[2] as u16);
                p.r[31] = 0x8011F318;
                p.pc = 0x80138888;
                return;
            }
            0x8011F318 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFDF68);
                p.pc = if b_taken { 0x8011F4FC } else { 0x8011F324 };
            }
            0x8011F324 => {
                p.cycles += 8;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B24), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFFBF8);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B28), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000600), p.r[16]);
                p.r[2] = 0u32 | 0xF0;
                p.pc = 0x8011F4F4;
            }
            0x8011F344 => {
                p.cycles += 25;
                p.r[2] = 0u32 | 0x10;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF912C), p.r[2]);
                p.r[2] = 0u32 | 0x11;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF9098), p.r[2] as u16);
                p.r[2] = 0u32 | 0xF;
                p.r[3] = 0u32 | 0x10;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF9980), p.r[2]);
                p.r[2] = 0u32 | 0x11;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFA1D4), p.r[2]);
                p.r[2] = 0u32 | 0x14;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFAA28), p.r[2]);
                p.r[2] = 0u32 | 0x13;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF98EC), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA140), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA994), p.r[2] as u16);
                p.r[31] = 0x8011F3A8;
                p.pc = 0x80138888;
                return;
            }
            0x8011F3A8 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xC30;
                p.pc = if b_taken { 0x8011F4FC } else { 0x8011F3B4 };
            }
            0x8011F3B4 => {
                p.cycles += 8;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B24), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFE930);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B28), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000600), p.r[16]);
                p.r[2] = 0u32 | 0x190;
                p.pc = 0x8011F4F4;
            }
            0x8011F3D4 => {
                p.cycles += 26;
                p.r[2] = 0u32 | 0x1B;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF912C), p.r[2]);
                p.r[2] = 0u32 | 0x22;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF9098), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1C;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF9980), p.r[2]);
                p.r[2] = 0u32 | 0x1B;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF98EC), p.r[2] as u16);
                p.r[2] = 0u32 | 0x19;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFA1D4), p.r[2]);
                p.r[2] = 0u32 | 0x1A;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA140), p.r[2] as u16);
                p.r[2] = 0u32 | 0x18;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFAA28), p.r[2]);
                p.r[2] = 0u32 | 0x19;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA994), p.r[2] as u16);
                p.r[31] = 0x8011F43C;
                p.pc = 0x80138888;
                return;
            }
            0x8011F43C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1440;
                p.pc = if b_taken { 0x8011F4FC } else { 0x8011F448 };
            }
            0x8011F448 => {
                p.cycles += 8;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B24), p.r[2]);
                p.r[2] = 0u32 | 0x16A8;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B28), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000600), p.r[16]);
                p.r[2] = 0u32 | 0xC8;
                p.pc = 0x8011F4F4;
            }
            0x8011F468 => {
                p.cycles += 26;
                p.r[2] = 0u32 | 0x2F;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF912C), p.r[2]);
                p.r[2] = 0u32 | 0x31;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF9098), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2C;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF9980), p.r[2]);
                p.r[2] = 0u32 | 0x2D;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF98EC), p.r[2] as u16);
                p.r[2] = 0u32 | 0x36;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFA1D4), p.r[2]);
                p.r[2] = 0u32 | 0x35;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA140), p.r[2] as u16);
                p.r[2] = 0u32 | 0x37;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFAA28), p.r[2]);
                p.r[2] = 0u32 | 0x36;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA994), p.r[2] as u16);
                p.r[31] = 0x8011F4D0;
                p.pc = 0x80138888;
                return;
            }
            0x8011F4D0 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFA60);
                p.pc = if b_taken { 0x8011F4FC } else { 0x8011F4DC };
            }
            0x8011F4DC => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B28), p.r[2]);
                p.r[2] = 0u32 | 0x280;
                p.w32(p.r[28].wrapping_add(0x00000600), p.r[16]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B24), 0u32);
                p.pc = 0x8011F4F4;
            }
            0x8011F4F4 => {
                p.cycles += 2;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B2C), p.r[2]);
                p.pc = 0x8011F4FC;
            }
            0x8011F4FC => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011F510 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0u32 | 0x1;
                let b_taken = p.r[4] == p.r[16];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.pc = if b_taken { 0x8011F5CC } else { 0x8011F524 };
                if b_taken { return; }
            }
            0x8011F524 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1B;
                p.pc = if b_taken { 0x8011F544 } else { 0x8011F530 };
                if b_taken { return; }
            }
            0x8011F530 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x8011F65C } else { 0x8011F53C };
                if b_taken { return; }
            }
            0x8011F53C => {
                p.cycles += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x1B;
                p.pc = if b_taken { 0x8011F6E8 } else { 0x8011F544 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011f544(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011F544 => {
                p.cycles += 25;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF912C), p.r[2]);
                p.r[2] = 0u32 | 0x20;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF9098), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1C;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF9980), p.r[2]);
                p.r[2] = 0u32 | 0x1B;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF98EC), p.r[2] as u16);
                p.r[2] = 0u32 | 0x15;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFA1D4), p.r[2]);
                p.r[2] = 0u32 | 0x1E;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA140), p.r[2] as u16);
                p.r[2] = 0u32 | 0x16;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFAA28), p.r[2]);
                p.r[2] = 0u32 | 0x15;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA994), p.r[2] as u16);
                p.r[31] = 0x8011F5A8;
                p.pc = 0x80138888;
                return;
            }
            0x8011F5A8 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFCE0);
                p.pc = if b_taken { 0x8011F780 } else { 0x8011F5B4 };
            }
            0x8011F5B4 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B24), p.r[2]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B28), p.r[2]);
                p.r[2] = 0u32 | 0x320;
                p.pc = 0x8011F774;
            }
            0x8011F5CC => {
                p.cycles += 26;
                p.r[2] = 0u32 | 0xC;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF912C), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF9098), p.r[2] as u16);
                p.r[2] = 0u32 | 0xB;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF9980), p.r[2]);
                p.r[2] = 0u32 | 0x4;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF98EC), p.r[2] as u16);
                p.r[2] = 0u32 | 0x8;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFA1D4), p.r[2]);
                p.r[2] = 0u32 | 0x3;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA140), p.r[2] as u16);
                p.r[2] = 0u32 | 0x7;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFAA28), p.r[2]);
                p.r[2] = 0u32 | 0x2;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA994), p.r[2] as u16);
                p.r[31] = 0x8011F634;
                p.pc = 0x80138888;
                return;
            }
            0x8011F634 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFD70);
                p.pc = if b_taken { 0x8011F780 } else { 0x8011F640 };
            }
            0x8011F640 => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B24), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFFEE8);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B28), p.r[2]);
                p.r[2] = 0u32 | 0xC8;
                p.pc = 0x8011F774;
            }
            0x8011F65C => {
                p.cycles += 25;
                p.r[2] = 0u32 | 0x1C;
                p.r[3] = 0u32 | 0x11;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF912C), p.r[2]);
                p.r[2] = 0u32 | 0x1B;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF9980), p.r[2]);
                p.r[2] = 0u32 | 0x1C;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF98EC), p.r[2] as u16);
                p.r[2] = 0u32 | 0x12;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFA1D4), p.r[2]);
                p.r[2] = 0u32 | 0x13;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFAA28), p.r[2]);
                p.r[2] = 0u32 | 0x12;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF9098), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA140), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA994), p.r[2] as u16);
                p.r[31] = 0x8011F6C0;
                p.pc = 0x80138888;
                return;
            }
            0x8011F6C0 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFEB0);
                p.pc = if b_taken { 0x8011F780 } else { 0x8011F6CC };
            }
            0x8011F6CC => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B24), p.r[2]);
                p.r[2] = 0u32 | 0x438;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B28), p.r[2]);
                p.r[2] = 0u32 | 0x2D0;
                p.pc = 0x8011F774;
            }
            0x8011F6E8 => {
                p.cycles += 26;
                p.r[2] = 0u32 | 0xD;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF912C), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF9098), p.r[2] as u16);
                p.r[2] = 0u32 | 0xF;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF9980), p.r[2]);
                p.r[2] = 0u32 | 0x3;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF98EC), p.r[2] as u16);
                p.r[2] = 0u32 | 0xE;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFA1D4), p.r[2]);
                p.r[2] = 0u32 | 0x2;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA140), p.r[2] as u16);
                p.r[2] = 0u32 | 0x10;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFAA28), p.r[2]);
                p.r[2] = 0u32 | 0x4;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA994), p.r[2] as u16);
                p.r[31] = 0x8011F750;
                p.pc = 0x80138888;
                return;
            }
            0x8011F750 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFD58);
                p.pc = if b_taken { 0x8011F780 } else { 0x8011F75C };
            }
            0x8011F75C => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B24), p.r[2]);
                p.r[2] = 0u32 | 0x2A8;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B28), p.r[2]);
                p.r[2] = 0u32 | 0x1E0;
                p.pc = 0x8011F774;
            }
            0x8011F774 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000600), p.r[16]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B2C), p.r[2]);
                p.pc = 0x8011F780;
            }
            0x8011F780 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011F794 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0u32 | 0x1;
                let b_taken = p.r[4] == p.r[16];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.pc = if b_taken { 0x8011F844 } else { 0x8011F7A8 };
                if b_taken { return; }
            }
            0x8011F7A8 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x7;
                p.pc = if b_taken { 0x8011F7C8 } else { 0x8011F7B4 };
                if b_taken { return; }
            }
            0x8011F7B4 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x8011F8C0 } else { 0x8011F7C0 };
                if b_taken { return; }
            }
            0x8011F7C0 => {
                p.cycles += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x7;
                p.pc = if b_taken { 0x8011F94C } else { 0x8011F7C8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011f7c8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011F7C8 => {
                p.cycles += 24;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF912C), p.r[2]);
                p.r[2] = 0u32 | 0x6;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF9098), p.r[2] as u16);
                p.r[2] = 0u32 | 0x6;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF9980), p.r[2]);
                p.r[2] = 0u32 | 0x5;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF98EC), p.r[2] as u16);
                p.r[2] = 0u32 | 0xB;
                p.r[3] = 0u32 | 0x4;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFA1D4), p.r[2]);
                p.r[2] = 0u32 | 0x2;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA140), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFAA28), p.r[2]);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA994), p.r[3] as u16);
                p.r[31] = 0x8011F828;
                p.pc = 0x80138888;
                return;
            }
            0x8011F828 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x280;
                p.pc = if b_taken { 0x8011F9E4 } else { 0x8011F834 };
            }
            0x8011F834 => {
                p.cycles += 4;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B24), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFEDE0);
                p.pc = 0x8011F9CC;
            }
            0x8011F844 => {
                p.cycles += 24;
                p.r[2] = 0u32 | 0x35;
                p.r[3] = 0u32 | 0x32;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF912C), p.r[2]);
                p.r[2] = 0u32 | 0x36;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF9980), p.r[2]);
                p.r[2] = 0u32 | 0x35;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF98EC), p.r[2] as u16);
                p.r[2] = 0u32 | 0x31;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFA1D4), p.r[2]);
                p.r[2] = 0u32 | 0x33;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF9098), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA140), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFAA28), p.r[2]);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA994), p.r[3] as u16);
                p.r[31] = 0x8011F8A4;
                p.pc = 0x80138888;
                return;
            }
            0x8011F8A4 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFEB0);
                p.pc = if b_taken { 0x8011F9E4 } else { 0x8011F8B0 };
            }
            0x8011F8B0 => {
                p.cycles += 4;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B24), p.r[2]);
                p.r[2] = 0u32 | 0x1A40;
                p.pc = 0x8011F9CC;
            }
            0x8011F8C0 => {
                p.cycles += 25;
                p.r[2] = 0u32 | 0x1F;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF912C), p.r[2]);
                p.r[2] = 0u32 | 0x20;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF9098), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1C;
                p.r[3] = 0u32 | 0x14;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF9980), p.r[2]);
                p.r[2] = 0u32 | 0x21;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFA1D4), p.r[2]);
                p.r[2] = 0u32 | 0xC;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFAA28), p.r[2]);
                p.r[2] = 0u32 | 0x12;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF98EC), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA140), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA994), p.r[2] as u16);
                p.r[31] = 0x8011F924;
                p.pc = 0x80138888;
                return;
            }
            0x8011F924 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFF510);
                p.pc = if b_taken { 0x8011F9E4 } else { 0x8011F930 };
            }
            0x8011F930 => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B24), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFFCE0);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B28), p.r[2]);
                p.r[2] = 0u32 | 0x320;
                p.pc = 0x8011F9D8;
            }
            0x8011F94C => {
                p.cycles += 26;
                p.r[2] = 0u32 | 0x29;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF912C), p.r[2]);
                p.r[2] = 0u32 | 0x45;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF9098), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3F;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF9980), p.r[2]);
                p.r[2] = 0u32 | 0x42;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF98EC), p.r[2] as u16);
                p.r[2] = 0u32 | 0x46;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFA1D4), p.r[2]);
                p.r[2] = 0u32 | 0x44;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA140), p.r[2] as u16);
                p.r[2] = 0u32 | 0x31;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFAA28), p.r[2]);
                p.r[2] = 0u32 | 0x43;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA994), p.r[2] as u16);
                p.r[31] = 0x8011F9B4;
                p.pc = 0x80138888;
                return;
            }
            0x8011F9B4 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFE48);
                p.pc = if b_taken { 0x8011F9E4 } else { 0x8011F9C0 };
            }
            0x8011F9C0 => {
                p.cycles += 3;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B24), p.r[2]);
                p.r[2] = 0u32 | 0xD70;
                p.pc = 0x8011F9CC;
            }
            0x8011F9CC => {
                p.cycles += 3;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B28), p.r[2]);
                p.r[2] = 0u32 | 0x190;
                p.pc = 0x8011F9D8;
            }
            0x8011F9D8 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000600), p.r[16]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B2C), p.r[2]);
                p.pc = 0x8011F9E4;
            }
            0x8011F9E4 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011F9F8 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0u32 | 0x1;
                let b_taken = p.r[4] == p.r[16];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.pc = if b_taken { 0x8011FAB4 } else { 0x8011FA0C };
                if b_taken { return; }
            }
            0x8011FA0C => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x9;
                p.pc = if b_taken { 0x8011FA2C } else { 0x8011FA18 };
            }
            0x8011FA18 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x8011FB44 } else { 0x8011FA24 };
                if b_taken { return; }
            }
            0x8011FA24 => {
                p.cycles += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x9;
                p.pc = if b_taken { 0x8011FBC4 } else { 0x8011FA2C };
                if b_taken { return; }
            }
            0x8011FA2C => {
                p.cycles += 24;
                p.r[3] = 0u32 | 0xA;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF912C), p.r[2]);
                p.r[2] = 0u32 | 0x51;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF9980), p.r[2]);
                p.r[2] = 0u32 | 0x9;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF98EC), p.r[2] as u16);
                p.r[2] = 0u32 | 0xB;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFA1D4), p.r[2]);
                p.r[2] = 0u32 | 0xC;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFAA28), p.r[2]);
                p.r[2] = 0u32 | 0xB;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF9098), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA140), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA994), p.r[2] as u16);
                p.r[31] = 0x8011FA8C;
                p.pc = 0x80138888;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011fa8c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011FA8C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xC50;
                p.pc = if b_taken { 0x8011FC58 } else { 0x8011FA98 };
            }
            0x8011FA98 => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B24), p.r[2]);
                p.r[2] = 0u32 | 0x1630;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B28), p.r[2]);
                p.r[2] = 0u32 | 0x1E0;
                p.pc = 0x8011FC4C;
            }
            0x8011FAB4 => {
                p.cycles += 26;
                p.r[2] = 0u32 | 0x6;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF912C), p.r[2]);
                p.r[2] = 0u32 | 0x5;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF9098), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2A;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF9980), p.r[2]);
                p.r[2] = 0u32 | 0x2B;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF98EC), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFA1D4), p.r[2]);
                p.r[2] = 0u32 | 0x4;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA140), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFAA28), p.r[2]);
                p.r[2] = 0u32 | 0x3;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA994), p.r[2] as u16);
                p.r[31] = 0x8011FB1C;
                p.pc = 0x80138888;
                return;
            }
            0x8011FB1C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFF4C0);
                p.pc = if b_taken { 0x8011FC58 } else { 0x8011FB28 };
            }
            0x8011FB28 => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B24), p.r[2]);
                p.r[2] = 0u32 | 0x3C0;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B28), p.r[2]);
                p.r[2] = 0u32 | 0x320;
                p.pc = 0x8011FC4C;
            }
            0x8011FB44 => {
                p.cycles += 25;
                p.r[2] = 0u32 | 0xF;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF912C), p.r[2]);
                p.r[2] = 0u32 | 0x10;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF9098), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF9980), p.r[2]);
                p.r[2] = 0u32 | 0x2;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF98EC), p.r[2] as u16);
                p.r[2] = 0u32 | 0x17;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFA1D4), p.r[2]);
                p.r[2] = 0u32 | 0x16;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA140), p.r[2] as u16);
                p.r[2] = 0u32 | 0x19;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFAA28), p.r[2]);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA994), 0u32 as u16);
                p.r[31] = 0x8011FBA8;
                p.pc = 0x80138888;
                return;
            }
            0x8011FBA8 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFE70);
                p.pc = if b_taken { 0x8011FC58 } else { 0x8011FBB4 };
            }
            0x8011FBB4 => {
                p.cycles += 4;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B24), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFE5C0);
                p.pc = 0x8011FC40;
            }
            0x8011FBC4 => {
                p.cycles += 25;
                p.r[2] = 0u32 | 0x3B;
                p.r[3] = 0u32 | 0x36;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF912C), p.r[2]);
                p.r[2] = 0u32 | 0x37;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF9980), p.r[2]);
                p.r[2] = 0u32 | 0x3E;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFA1D4), p.r[2]);
                p.r[2] = 0u32 | 0x3C;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA140), p.r[2] as u16);
                p.r[2] = 0u32 | 0x8;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFAA28), p.r[2]);
                p.r[2] = 0u32 | 0x3E;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF9098), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF98EC), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA994), p.r[2] as u16);
                p.r[31] = 0x8011FC28;
                p.pc = 0x80138888;
                return;
            }
            0x8011FC28 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x280;
                p.pc = if b_taken { 0x8011FC58 } else { 0x8011FC34 };
            }
            0x8011FC34 => {
                p.cycles += 3;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B24), p.r[2]);
                p.r[2] = 0u32 | 0x23A0;
                p.pc = 0x8011FC40;
            }
            0x8011FC40 => {
                p.cycles += 3;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B28), p.r[2]);
                p.r[2] = 0u32 | 0x2D0;
                p.pc = 0x8011FC4C;
            }
            0x8011FC4C => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000600), p.r[16]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B2C), p.r[2]);
                p.pc = 0x8011FC58;
            }
            0x8011FC58 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011FC6C => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0u32 | 0x1;
                let b_taken = p.r[4] == p.r[16];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.pc = if b_taken { 0x8011FD30 } else { 0x8011FC80 };
                if b_taken { return; }
            }
            0x8011FC80 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x3E;
                p.pc = if b_taken { 0x8011FCA0 } else { 0x8011FC8C };
            }
            0x8011FC8C => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x8011FDC4 } else { 0x8011FC98 };
                if b_taken { return; }
            }
            0x8011FC98 => {
                p.cycles += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x3E;
                p.pc = if b_taken { 0x8011FE54 } else { 0x8011FCA0 };
                if b_taken { return; }
            }
            0x8011FCA0 => {
                p.cycles += 25;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF912C), p.r[2]);
                p.r[2] = 0u32 | 0x3D;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF9098), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3F;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF9980), p.r[2]);
                p.r[2] = 0u32 | 0x3E;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF98EC), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3A;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFA1D4), p.r[2]);
                p.r[2] = 0u32 | 0x3C;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA140), p.r[2] as u16);
                p.r[2] = 0u32 | 0x38;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFAA28), p.r[2]);
                p.r[2] = 0u32 | 0x39;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA994), p.r[2] as u16);
                p.r[31] = 0x8011FD04;
                p.pc = 0x80138888;
                return;
            }
            0x8011FD04 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1E0;
                p.pc = if b_taken { 0x8011FEE0 } else { 0x8011FD10 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011fd10(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011FD10 => {
                p.cycles += 8;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B24), p.r[2]);
                p.r[2] = 0u32 | 0x258;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B28), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000600), p.r[16]);
                p.r[2] = 0u32 | 0x1FE0;
                p.pc = 0x8011FED8;
            }
            0x8011FD30 => {
                p.cycles += 26;
                p.r[2] = 0u32 | 0x4F;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF912C), p.r[2]);
                p.r[2] = 0u32 | 0x4E;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF9098), p.r[2] as u16);
                p.r[2] = 0u32 | 0x51;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF9980), p.r[2]);
                p.r[2] = 0u32 | 0x50;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF98EC), p.r[2] as u16);
                p.r[2] = 0u32 | 0x4A;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFA1D4), p.r[2]);
                p.r[2] = 0u32 | 0x4C;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA140), p.r[2] as u16);
                p.r[2] = 0u32 | 0x4B;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFAA28), p.r[2]);
                p.r[2] = 0u32 | 0x4D;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA994), p.r[2] as u16);
                p.r[31] = 0x8011FD98;
                p.pc = 0x80138888;
                return;
            }
            0x8011FD98 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x23F0;
                p.pc = if b_taken { 0x8011FEE0 } else { 0x8011FDA4 };
            }
            0x8011FDA4 => {
                p.cycles += 8;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B24), p.r[2]);
                p.r[2] = 0u32 | 0x4B0;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B28), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000600), p.r[16]);
                p.r[2] = 0u32 | 0x1F90;
                p.pc = 0x8011FED8;
            }
            0x8011FDC4 => {
                p.cycles += 25;
                p.r[2] = 0u32 | 0x35;
                p.r[3] = 0u32 | 0x2B;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF912C), p.r[2]);
                p.r[2] = 0u32 | 0x4;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF9980), p.r[2]);
                p.r[2] = 0u32 | 0x36;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF98EC), p.r[2] as u16);
                p.r[2] = 0u32 | 0x32;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFA1D4), p.r[2]);
                p.r[2] = 0u32 | 0x35;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA140), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2A;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF9098), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFAA28), p.r[2]);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA994), p.r[3] as u16);
                p.r[31] = 0x8011FE28;
                p.pc = 0x80138888;
                return;
            }
            0x8011FE28 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFE480);
                p.pc = if b_taken { 0x8011FEE0 } else { 0x8011FE34 };
            }
            0x8011FE34 => {
                p.cycles += 8;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B24), p.r[2]);
                p.r[2] = 0u32 | 0xE10;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B28), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000600), p.r[16]);
                p.r[2] = 0u32 | 0x1F40;
                p.pc = 0x8011FED8;
            }
            0x8011FE54 => {
                p.cycles += 24;
                p.r[3] = 0u32 | 0x1F;
                p.r[2] = 0u32 | 0x5;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF9980), p.r[2]);
                p.r[2] = 0u32 | 0x22;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFA1D4), p.r[2]);
                p.r[2] = 0u32 | 0x20;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA140), p.r[2] as u16);
                p.r[2] = 0u32 | 0x47;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFAA28), p.r[2]);
                p.r[2] = 0u32 | 0x24;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF912C), 0u32);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF9098), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF98EC), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA994), p.r[2] as u16);
                p.r[31] = 0x8011FEB4;
                p.pc = 0x80138888;
                return;
            }
            0x8011FEB4 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFF380);
                p.pc = if b_taken { 0x8011FEE0 } else { 0x8011FEC0 };
            }
            0x8011FEC0 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B24), p.r[2]);
                p.r[2] = 0u32 | 0x1F90;
                p.w32(p.r[28].wrapping_add(0x00000600), p.r[16]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B28), 0u32);
                p.pc = 0x8011FED8;
            }
            0x8011FED8 => {
                p.cycles += 2;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B2C), p.r[2]);
                p.pc = 0x8011FEE0;
            }
            0x8011FEE0 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011FEF4 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0u32 | 0x1;
                let b_taken = p.r[4] == p.r[16];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.pc = if b_taken { 0x8011FFB4 } else { 0x8011FF08 };
                if b_taken { return; }
            }
            0x8011FF08 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x17;
                p.pc = if b_taken { 0x8011FF28 } else { 0x8011FF14 };
            }
            0x8011FF14 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x80120044 } else { 0x8011FF20 };
                if b_taken { return; }
            }
            0x8011FF20 => {
                p.cycles += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x17;
                p.pc = if b_taken { 0x801200CC } else { 0x8011FF28 };
                if b_taken { return; }
            }
            0x8011FF28 => {
                p.cycles += 25;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF912C), p.r[2]);
                p.r[2] = 0u32 | 0x18;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF9098), p.r[2] as u16);
                p.r[2] = 0u32 | 0x16;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF9980), p.r[2]);
                p.r[2] = 0u32 | 0x17;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF98EC), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1B;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFA1D4), p.r[2]);
                p.r[2] = 0u32 | 0x1A;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA140), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1D;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFAA28), p.r[2]);
                p.r[2] = 0u32 | 0x1C;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA994), p.r[2] as u16);
                p.r[31] = 0x8011FF8C;
                p.pc = 0x80138888;
                return;
            }
            0x8011FF8C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFF6F0);
                p.pc = if b_taken { 0x80120164 } else { 0x8011FF98 };
                if b_taken { return; }
            }
            0x8011FF98 => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B24), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFFCE0);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B28), p.r[2]);
                p.r[2] = 0u32 | 0x1450;
                p.pc = 0x80120158;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011ffb4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011FFB4 => {
                p.cycles += 26;
                p.r[2] = 0u32 | 0x21;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF912C), p.r[2]);
                p.r[2] = 0u32 | 0x22;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF9098), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2B;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF9980), p.r[2]);
                p.r[2] = 0u32 | 0x2A;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF98EC), p.r[2] as u16);
                p.r[2] = 0u32 | 0x27;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFA1D4), p.r[2]);
                p.r[2] = 0u32 | 0x28;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA140), p.r[2] as u16);
                p.r[2] = 0u32 | 0x25;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFAA28), p.r[2]);
                p.r[2] = 0u32 | 0x24;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA994), p.r[2] as u16);
                p.r[31] = 0x8012001C;
                p.pc = 0x80138888;
                return;
            }
            0x8012001C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFE4F8);
                p.pc = if b_taken { 0x80120164 } else { 0x80120028 };
            }
            0x80120028 => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B24), p.r[2]);
                p.r[2] = 0u32 | 0xA00;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B28), p.r[2]);
                p.r[2] = 0u32 | 0x14A0;
                p.pc = 0x80120158;
            }
            0x80120044 => {
                p.cycles += 24;
                p.r[2] = 0u32 | 0xC;
                p.r[3] = 0u32 | 0x4;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF912C), p.r[2]);
                p.r[2] = 0u32 | 0x3;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF98EC), p.r[2] as u16);
                p.r[2] = 0u32 | 0x5;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFA1D4), p.r[2]);
                p.r[2] = 0u32 | 0x7;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFAA28), p.r[2]);
                p.r[2] = 0u32 | 0x6;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF9098), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF9980), p.r[16]);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA140), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA994), p.r[2] as u16);
                p.r[31] = 0x801200A4;
                p.pc = 0x80138888;
                return;
            }
            0x801200A4 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xDE0;
                p.pc = if b_taken { 0x80120164 } else { 0x801200B0 };
            }
            0x801200B0 => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B24), p.r[2]);
                p.r[2] = 0u32 | 0x770;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B28), p.r[2]);
                p.r[2] = 0u32 | 0x14F0;
                p.pc = 0x80120158;
            }
            0x801200CC => {
                p.cycles += 26;
                p.r[2] = 0u32 | 0x38;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF912C), p.r[2]);
                p.r[2] = 0u32 | 0x37;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF9098), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3A;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF9980), p.r[2]);
                p.r[2] = 0u32 | 0x39;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF98EC), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3C;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFA1D4), p.r[2]);
                p.r[2] = 0u32 | 0x3D;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA140), p.r[2] as u16);
                p.r[2] = 0u32 | 0x35;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFAA28), p.r[2]);
                p.r[2] = 0u32 | 0x34;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA994), p.r[2] as u16);
                p.r[31] = 0x80120134;
                p.pc = 0x80138888;
                return;
            }
            0x80120134 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x640;
                p.pc = if b_taken { 0x80120164 } else { 0x80120140 };
            }
            0x80120140 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B24), p.r[2]);
                p.r[2] = 0u32 | 0x410;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B28), p.r[2]);
                p.r[2] = 0u32 | 0x1540;
                p.pc = 0x80120158;
            }
            0x80120158 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000600), p.r[16]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B2C), p.r[2]);
                p.pc = 0x80120164;
            }
            0x80120164 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80120178 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0u32 | 0x1;
                let b_taken = p.r[4] == p.r[16];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.pc = if b_taken { 0x80120224 } else { 0x8012018C };
                if b_taken { return; }
            }
            0x8012018C => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x801201A8 } else { 0x80120198 };
            }
            0x80120198 => {
                p.cycles += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x801202B4 } else { 0x801201A0 };
                if b_taken { return; }
            }
            0x801201A0 => {
                p.cycles += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x80120344 } else { 0x801201A8 };
                if b_taken { return; }
            }
            0x801201A8 => {
                p.cycles += 24;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF912C), p.r[2]);
                p.r[2] = 0u32 | 0xE;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF9098), p.r[2] as u16);
                p.r[2] = 0u32 | 0x5;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF98EC), p.r[2] as u16);
                p.r[2] = 0u32 | 0x14;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFA1D4), p.r[2]);
                p.r[2] = 0u32 | 0xD;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA140), p.r[2] as u16);
                p.r[2] = 0u32 | 0x16;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFAA28), p.r[2]);
                p.r[2] = 0u32 | 0x13;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF9980), p.r[16]);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA994), p.r[2] as u16);
                p.r[31] = 0x80120208;
                p.pc = 0x80138888;
                return;
            }
            0x80120208 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x7D0;
                p.pc = if b_taken { 0x801203D8 } else { 0x80120214 };
                if b_taken { return; }
            }
            0x80120214 => {
                p.cycles += 4;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B24), p.r[2]);
                p.r[2] = 0u32 | 0xCD0;
                p.pc = 0x801203C0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80120224(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80120224 => {
                p.cycles += 26;
                p.r[2] = 0u32 | 0x11;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF912C), p.r[2]);
                p.r[2] = 0u32 | 0x18;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF9098), p.r[2] as u16);
                p.r[2] = 0u32 | 0xF;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF9980), p.r[2]);
                p.r[2] = 0u32 | 0x12;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF98EC), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1E;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFA1D4), p.r[2]);
                p.r[2] = 0u32 | 0x1A;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA140), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2D;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFAA28), p.r[2]);
                p.r[2] = 0u32 | 0x1D;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA994), p.r[2] as u16);
                p.r[31] = 0x8012028C;
                p.pc = 0x80138888;
                return;
            }
            0x8012028C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFCE0);
                p.pc = if b_taken { 0x801203D8 } else { 0x80120298 };
            }
            0x80120298 => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B24), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFF5B0);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B28), p.r[2]);
                p.r[2] = 0u32 | 0x1E0;
                p.pc = 0x801203CC;
            }
            0x801202B4 => {
                p.cycles += 26;
                p.r[2] = 0u32 | 0x23;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF912C), p.r[2]);
                p.r[2] = 0u32 | 0x22;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF9098), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2B;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF9980), p.r[2]);
                p.r[2] = 0u32 | 0x24;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF98EC), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1B;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFA1D4), p.r[2]);
                p.r[2] = 0u32 | 0x20;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA140), p.r[2] as u16);
                p.r[2] = 0u32 | 0x27;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFAA28), p.r[2]);
                p.r[2] = 0u32 | 0x26;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA994), p.r[2] as u16);
                p.r[31] = 0x8012031C;
                p.pc = 0x80138888;
                return;
            }
            0x8012031C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xC30;
                p.pc = if b_taken { 0x801203D8 } else { 0x80120328 };
            }
            0x80120328 => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B24), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFF380);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B28), p.r[2]);
                p.r[2] = 0u32 | 0x230;
                p.pc = 0x801203CC;
            }
            0x80120344 => {
                p.cycles += 25;
                p.r[2] = 0u32 | 0xE;
                p.r[3] = 0u32 | 0x13;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF912C), p.r[2]);
                p.r[2] = 0u32 | 0xF;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF9980), p.r[2]);
                p.r[2] = 0u32 | 0x1A;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFA1D4), p.r[2]);
                p.r[2] = 0u32 | 0x17;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA140), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1B;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFAA28), p.r[2]);
                p.r[2] = 0u32 | 0x16;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF9098), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF98EC), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA994), p.r[2] as u16);
                p.r[31] = 0x801203A8;
                p.pc = 0x80138888;
                return;
            }
            0x801203A8 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x780;
                p.pc = if b_taken { 0x801203D8 } else { 0x801203B4 };
            }
            0x801203B4 => {
                p.cycles += 3;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B24), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFFCE0);
                p.pc = 0x801203C0;
            }
            0x801203C0 => {
                p.cycles += 3;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B28), p.r[2]);
                p.r[2] = 0u32 | 0x280;
                p.pc = 0x801203CC;
            }
            0x801203CC => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000600), p.r[16]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B2C), p.r[2]);
                p.pc = 0x801203D8;
            }
            0x801203D8 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801203EC => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0u32 | 0x1;
                let b_taken = p.r[4] == p.r[16];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.pc = if b_taken { 0x801204A8 } else { 0x80120400 };
                if b_taken { return; }
            }
            0x80120400 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x42;
                p.pc = if b_taken { 0x80120420 } else { 0x8012040C };
            }
            0x8012040C => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x80120534 } else { 0x80120418 };
                if b_taken { return; }
            }
            0x80120418 => {
                p.cycles += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x42;
                p.pc = if b_taken { 0x801205B8 } else { 0x80120420 };
                if b_taken { return; }
            }
            0x80120420 => {
                p.cycles += 25;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF912C), p.r[2]);
                p.r[2] = 0u32 | 0x86;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF9098), p.r[2] as u16);
                p.r[2] = 0u32 | 0x48;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF9980), p.r[2]);
                p.r[2] = 0u32 | 0x4A;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF98EC), p.r[2] as u16);
                p.r[2] = 0u32 | 0x46;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFA1D4), p.r[2]);
                p.r[2] = 0u32 | 0x4C;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA140), p.r[2] as u16);
                p.r[2] = 0u32 | 0x44;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFAA28), p.r[2]);
                p.r[2] = 0u32 | 0x4B;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA994), p.r[2] as u16);
                p.r[31] = 0x80120484;
                p.pc = 0x80138888;
                return;
            }
            0x80120484 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFF9C0);
                p.pc = if b_taken { 0x80120650 } else { 0x80120490 };
                if b_taken { return; }
            }
            0x80120490 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B24), p.r[2]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B28), p.r[2]);
                p.r[2] = 0u32 | 0x640;
                p.pc = 0x80120644;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801204a8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801204A8 => {
                p.cycles += 25;
                p.r[2] = 0u32 | 0x32;
                p.r[3] = 0u32 | 0x3A;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF912C), p.r[2]);
                p.r[2] = 0u32 | 0x31;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF9980), p.r[2]);
                p.r[2] = 0u32 | 0x32;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF98EC), p.r[2] as u16);
                p.r[2] = 0u32 | 0x39;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFA1D4), p.r[2]);
                p.r[2] = 0u32 | 0x33;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFAA28), p.r[2]);
                p.r[2] = 0u32 | 0x34;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF9098), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA140), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA994), p.r[2] as u16);
                p.r[31] = 0x8012050C;
                p.pc = 0x80138888;
                return;
            }
            0x8012050C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFF9C0);
                p.pc = if b_taken { 0x80120650 } else { 0x80120518 };
            }
            0x80120518 => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B24), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFD800);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B28), p.r[2]);
                p.r[2] = 0u32 | 0x280;
                p.pc = 0x80120644;
            }
            0x80120534 => {
                p.cycles += 23;
                p.r[2] = 0u32 | 0xB;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF912C), p.r[2]);
                p.r[2] = 0u32 | 0xC;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF9098), p.r[2] as u16);
                p.r[2] = 0u32 | 0x20;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF9980), p.r[2]);
                p.r[2] = 0u32 | 0xB;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF98EC), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFA1D4), p.r[16]);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA140), 0u32 as u16);
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFAA28), p.r[4]);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA994), p.r[2] as u16);
                p.r[31] = 0x80120590;
                p.pc = 0x80138888;
                return;
            }
            0x80120590 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x190;
                p.pc = if b_taken { 0x80120650 } else { 0x8012059C };
            }
            0x8012059C => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B24), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFEE80);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B28), p.r[2]);
                p.r[2] = 0u32 | 0x280;
                p.pc = 0x80120644;
            }
            0x801205B8 => {
                p.cycles += 26;
                p.r[2] = 0u32 | 0x2D;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF912C), p.r[2]);
                p.r[2] = 0u32 | 0x2C;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF9098), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2E;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFF9980), p.r[2]);
                p.r[2] = 0u32 | 0x2D;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFF98EC), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2A;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFA1D4), p.r[2]);
                p.r[2] = 0u32 | 0x2B;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA140), p.r[2] as u16);
                p.r[2] = 0u32 | 0x29;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0xFFFFAA28), p.r[2]);
                p.r[2] = 0u32 | 0x2A;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0xFFFFA994), p.r[2] as u16);
                p.r[31] = 0x80120620;
                p.pc = 0x80138888;
                return;
            }
            0x80120620 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1388;
                p.pc = if b_taken { 0x80120650 } else { 0x8012062C };
            }
            0x8012062C => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B24), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFD850);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B28), p.r[2]);
                p.r[2] = 0u32 | 0x258;
                p.pc = 0x80120644;
            }
            0x80120644 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000600), p.r[16]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007B2C), p.r[2]);
                p.pc = 0x80120650;
            }
            0x80120650 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80120664 => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r[4] << 16;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = ((p.r[4] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x80160000;
                p.r[17] = p.r[17].wrapping_add(0x00002F64);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.pc = 0x80120694;
            }
            0x80120694 => {
                p.cycles += 13;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000BA4)) as u32;
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r8(p.r[1].wrapping_add(0x00002F64)) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000005);
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[5] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x801206C8;
                p.r[17] = p.r[17].wrapping_add(0x00000005);
                p.pc = 0x80150F70;
                return;
            }
            0x801206C8 => {
                p.cycles += 3;
                p.r[2] = if (p.r[18] as i32) < 43 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80120694 } else { 0x801206D4 };
                if p.cycles >= p.next_event { return; }
            }
            0x801206D4 => {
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
            0x801206F4 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = p.r[4] & 0xFF;
                p.r[2] = if p.r[2] < 0x00000004 { 1 } else { 0 };
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = if b_taken { 0x80120730 } else { 0x8012070C };
            }
            0x8012070C => {
                p.cycles += 7;
                p.r[16] = p.r[5] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0x00000BA4), p.r[4] as u8);
                p.r[31] = 0x80120728;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80120664;
                return;
            }
            0x80120728 => {
                p.cycles += 2;
                p.r[31] = 0x80120730;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80150FC0;
                return;
            }
            0x80120730 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80120744 => {
                p.cycles += 6;
                p.r[11] = p.r[4].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[11].wrapping_add(0x0000000C));
                p.r[2] = p.r32(p.r[11].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                let b_taken = p.r[2] == 0u32;
                p.r[10] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x801209DC } else { 0x8012075C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012075c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012075C => {
                p.cycles += 1;
                p.r[12] = 0x01800000;
                p.pc = 0x80120760;
            }
            0x80120760 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[9].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] & 0x7F;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x801209C0 } else { 0x80120774 };
            }
            0x80120774 => {
                p.cycles += 41;
                p.r[2] = p.r8(p.r[9].wrapping_add(0x0000000F)) as u32;
                p.r[3] = p.r[9].wrapping_add(0x00000010);
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000067C));
                p.r[2] = p.r[2] >> 2;
                p.r[2] = p.r[2] & 0x1C;
                p.r[7] = p.r[3].wrapping_add(p.r[2]);
                p.r[5] = p.r[7].wrapping_add(0x00000004);
                p.r[3] = p.r8(p.r[5].wrapping_add(0x00000002)) as u32;
                p.r[2] = p.r[4] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000660));
                p.r[3] = p.r[3] & 0x1F;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[6] = p.r[3].wrapping_add(p.r[4]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000010));
                p.r[8] = p.r[7].wrapping_add(0u32);
                p.r[2] = ((p.r[2] as i32) >> 4) as u32;
                p.r[2] = p.r[2] & 0x3F;
                p.r[3] = p.r[3] & 0x3FF;
                p.r[3] = p.r[3] << 6;
                p.r[2] = p.r[2] | p.r[3];
                p.w16(p.r[8].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[4] = 0xFFE00000;
                p.r[4] = p.r[4] | 0xFFFF;
                p.r[3] = p.r[3] & p.r[4];
                p.r[2] = p.r[2] & 0x1F;
                p.r[2] = p.r[2] << 16;
                p.r[3] = p.r[3] | p.r[2];
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[3]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                                p.r[2] = p.r[2] & p.r[12];
                let b_taken = p.r[2] != 0u32;
                p.r[7] = p.r[5].wrapping_add(0u32);
                p.pc = if b_taken { 0x80120844 } else { 0x80120818 };
            }
            0x80120818 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000004));
                                let b_taken = (p.r[4] as i32) >= 0;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012082C } else { 0x80120828 };
            }
            0x80120828 => {
                p.cycles += 1;
                p.r[2] = p.r[4].wrapping_add(0x0000003F);
                p.pc = 0x8012082C;
            }
            0x8012082C => {
                p.cycles += 6;
                p.r[2] = ((p.r[2] as i32) >> 6) as u32;
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[2] = p.r[2] << 6;
                p.r[2] = p.r[4].wrapping_sub(p.r[2]);
                p.r[6] = p.r[2] << 2;
                p.pc = 0x801208A8;
            }
            0x80120844 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[3] = 0x00800000;
                p.r[2] = p.r[2] & p.r[12];
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80120884 } else { 0x80120858 };
            }
            0x80120858 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000004));
                                let b_taken = (p.r[4] as i32) >= 0;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012086C } else { 0x80120868 };
            }
            0x80120868 => {
                p.cycles += 1;
                p.r[2] = p.r[4].wrapping_add(0x0000003F);
                p.pc = 0x8012086C;
            }
            0x8012086C => {
                p.cycles += 6;
                p.r[2] = ((p.r[2] as i32) >> 6) as u32;
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[2] = p.r[2] << 6;
                p.r[2] = p.r[4].wrapping_sub(p.r[2]);
                p.r[6] = p.r[2] << 1;
                p.pc = 0x801208A8;
            }
            0x80120884 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000004));
                                let b_taken = (p.r[4] as i32) >= 0;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x80120898 } else { 0x80120894 };
            }
            0x80120894 => {
                p.cycles += 1;
                p.r[2] = p.r[4].wrapping_add(0x0000003F);
                p.pc = 0x80120898;
            }
            0x80120898 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[6] = ((p.r[2] as i32) >> 6) as u32;
                p.r[2] = p.r[6] << 6;
                p.r[6] = p.r[4].wrapping_sub(p.r[2]);
                p.pc = 0x801208A8;
            }
            0x801208A8 => {
                p.cycles += 6;
                p.r[4] = p.r[3] & 0xFF;
                p.r[2] = p.r32(p.r[9].wrapping_add(0x00000000));
                                p.r[2] = p.r[2] & 0x80;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80120924 } else { 0x801208C0 };
            }
            0x801208C0 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[9].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] & 0x7F;
                p.r[2] = if (p.r[2] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = p.r[7].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x801208DC } else { 0x801208D8 };
            }
            0x801208D8 => {
                p.cycles += 1;
                p.r[7] = p.r[7].wrapping_add(0x00000004);
                p.pc = 0x801208DC;
            }
            0x801208DC => {
                p.cycles += 18;
                p.r[7] = p.r[7].wrapping_add(0x00000004);
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000000));
                p.r[2] = 0u32.wrapping_add(0xFFFF83FF);
                p.r[3] = p.r[3] & p.r[2];
                p.r[2] = p.r[6] << 7;
                p.r[2] = p.r[2] & 0x7C00;
                p.r[3] = p.r[3] | p.r[2];
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[3]);
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000000));
                p.r[2] = 0xFFF00000;
                p.r[2] = p.r[2] | 0x7FFF;
                p.r[3] = p.r[3] & p.r[2];
                p.r[2] = p.r[4] >> 3;
                p.r[2] = p.r[2] << 15;
                p.r[3] = p.r[3] | p.r[2];
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[3]);
                p.pc = 0x801209C0;
            }
            0x80120924 => {
                p.cycles += 31;
                p.r[2] = p.r8(p.r[8].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.w8(p.r[8].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = p.r8(p.r[8].wrapping_add(0x00000001)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w8(p.r[8].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.w8(p.r[5].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000001)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w8(p.r[5].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[5] = p.r[7].wrapping_add(0x00000004);
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.w8(p.r[5].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000001)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w8(p.r[5].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[2] = p.r8(p.r[9].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] & 0x7F;
                p.r[2] = if (p.r[2] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x801209C0 } else { 0x801209A0 };
            }
            0x801209A0 => {
                p.cycles += 8;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.w8(p.r[5].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000001)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w8(p.r[5].wrapping_add(0x00000001), p.r[2] as u8);
                p.pc = 0x801209C0;
            }
            0x801209C0 => {
                p.cycles += 7;
                p.r[2] = p.r8(p.r[9].wrapping_add(0x00000002)) as u32;
                p.r[3] = p.r32(p.r[11].wrapping_add(0x00000010));
                p.r[10] = p.r[10].wrapping_add(0x00000001);
                p.r[2] = p.r[2] << 2;
                p.r[3] = if p.r[10] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.r[9] = p.r[9].wrapping_add(p.r[2]);
                p.pc = if b_taken { 0x80120760 } else { 0x801209DC };
                if !b_taken { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801209dc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801209DC => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801209E8 => {
                p.cycles += 29;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000670));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF78);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[5]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[6]);
                p.r[3] = p.r[8] << 2;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[19]);
                p.r[19] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000084), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000080), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000007C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000078), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000074), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[16]);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[2] = p.r[8] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[8]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[18] = 0u32.wrapping_add(0u32);
                p.r[21] = 0u32.wrapping_add(0u32);
                p.w32(p.r[28].wrapping_add(0x0000067C), p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[31] = 0x80120A5C;
                p.r[16] = p.r[2].wrapping_add(p.r[8]);
                p.pc = 0x801218CC;
                return;
            }
            0x80120A5C => {
                p.cycles += 3;
                p.r[5] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[5] == 0u32;
                p.r[3] = p.r[16] << 2;
                p.pc = if b_taken { 0x80120AB8 } else { 0x80120A68 };
            }
            0x80120A68 => {
                p.cycles += 20;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000660));
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[3] = p.r[3].wrapping_add(p.r[16]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000008));
                                p.w32(p.r[3].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x0000000C));
                                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000010));
                                p.w32(p.r[3].wrapping_add(0x0000000C), p.r[2]);
                p.r[4] = p.r32(p.r[5].wrapping_add(0x00000014));
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[3].wrapping_add(0x00000010), p.r[4]);
                p.pc = 0x80120D08;
                return;
            }
            0x80120AB8 => {
                p.cycles += 11;
                p.w32(p.r[29].wrapping_add(0x00000038), 0u32);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r[16] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[16]);
                p.r[3] = p.r[3] << 2;
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[3]);
                p.r[2] = p.r[2] & 0xFFFF;
                p.r[30] = p.r[4] & 0xFFFF;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.pc = 0x80120AE4;
            }
            0x80120AE4 => {
                p.cycles += 8;
                p.r[23] = 0u32 | 0x100;
                p.r[2] = if p.r[8] < 0x00000001 { 1 } else { 0 };
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[2] = p.r[2] & 0x3C0;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[8]);
                let b_taken = p.r[18] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.pc = if b_taken { 0x80120CC4 } else { 0x80120B04 };
                if b_taken { return; }
            }
            0x80120B04 => {
                p.cycles += 5;
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000040));
                                p.r[2] = if (p.r[20] as i32) < 1024 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80120CAC } else { 0x80120B18 };
                if b_taken { return; }
            }
            0x80120B18 => {
                p.cycles += 2;
                let b_taken = p.r[18] != 0u32;
                p.pc = if b_taken { 0x80120CAC } else { 0x80120B20 };
                if b_taken { return; }
            }
            0x80120B20 => {
                p.cycles += 6;
                p.r[8] = p.r[23].wrapping_add(0x00000100);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[8]);
                p.r[8] = if (p.r[23] as i32) < (p.r[8] as i32) { 1 } else { 0 };
                p.r[22] = p.r[20].wrapping_add(0x00000100);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[8]);
                p.r[2] = if (p.r[20] as i32) < (p.r[22] as i32) { 1 } else { 0 };
                p.pc = 0x80120B38;
            }
            0x80120B38 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[17] = p.r[20].wrapping_add(0u32);
                p.pc = if b_taken { 0x80120C94 } else { 0x80120B40 };
                if b_taken { return; }
            }
            0x80120B40 => {
                p.cycles += 2;
                let b_taken = p.r[18] != 0u32;
                p.pc = if b_taken { 0x80120C94 } else { 0x80120B48 };
                if b_taken { return; }
            }
            0x80120B48 => {
                p.cycles += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000058));
                                let b_taken = p.r[8] == 0u32;
                p.r[16] = p.r[23].wrapping_add(0u32);
                p.pc = if b_taken { 0x80120C74 } else { 0x80120B58 };
                if b_taken { return; }
            }
            0x80120B58 => {
                p.cycles += 2;
                let b_taken = p.r[18] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x80120C74 } else { 0x80120B60 };
                if b_taken { return; }
            }
            0x80120B60 => {
                p.cycles += 2;
                p.r[31] = 0x80120B68;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801216A8;
                return;
            }
            0x80120B68 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x80120C58 } else { 0x80120B70 };
                if b_taken { return; }
            }
            0x80120B70 => {
                p.cycles += 4;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80120B80;
                p.r[7] = p.r[30].wrapping_add(0u32);
                p.pc = 0x801215F8;
                return;
            }
            0x80120B80 => {
                p.cycles += 8;
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000030)) as u32;
                p.w16(p.r[29].wrapping_add(0x00000018), p.r[17] as u16);
                p.w16(p.r[29].wrapping_add(0x0000001A), p.r[16] as u16);
                p.w16(p.r[29].wrapping_add(0x0000001E), p.r[30] as u16);
                p.w16(p.r[29].wrapping_add(0x0000001C), p.r[8] as u16);
                p.r[5] = p.r32(p.r[19].wrapping_add(0x0000000C));
                p.r[31] = 0x80120BA0;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x801416F4;
                return;
            }
            0x80120BA0 => {
                p.cycles += 2;
                p.r[31] = 0x80120BA8;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x801414CC;
                return;
            }
            0x80120BA8 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000000));
                                p.r[2] = p.r[2] >> 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[21] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80120C24 } else { 0x80120BC0 };
                if b_taken { return; }
            }
            0x80120BC0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000000));
                                p.r[2] = p.r[2] & 0x7;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x10;
                p.pc = if b_taken { 0x80120BF0 } else { 0x80120BD4 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80120bd4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80120BD4 => {
                p.cycles += 7;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.r[6] = p.r32(p.r[19].wrapping_add(0x00000018));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.pc = 0x80120C18;
            }
            0x80120BF0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000000));
                                p.r[2] = p.r[2] & 0x7;
                let b_taken = p.r[2] != p.r[21];
                p.r[4] = 0u32 | 0x100;
                p.pc = if b_taken { 0x80120C24 } else { 0x80120C04 };
            }
            0x80120C04 => {
                p.cycles += 5;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.r[6] = p.r32(p.r[19].wrapping_add(0x00000018));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.pc = 0x80120C18;
            }
            0x80120C18 => {
                p.cycles += 2;
                p.r[31] = 0x80120C20;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80120D3C;
                return;
            }
            0x80120C20 => {
                p.cycles += 1;
                p.r[21] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80120C24;
            }
            0x80120C24 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x80120C38;
                p.r[7] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80144978;
                return;
            }
            0x80120C38 => {
                p.cycles += 8;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000660));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[18] = 0u32 | 0x1;
                p.r[2] = p.r[2] & 0x1F;
                p.r[3] = p.r[8].wrapping_add(p.r[3]);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[3].wrapping_add(0x00000004), p.r[17]);
                p.w32(p.r[3].wrapping_add(0x00000008), p.r[16]);
                p.pc = 0x80120C58;
            }
            0x80120C58 => {
                p.cycles += 5;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[16] = p.r[16].wrapping_add(p.r[30]);
                p.r[2] = if (p.r[16] as i32) < (p.r[8] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80120C74 } else { 0x80120C6C };
            }
            0x80120C6C => {
                p.cycles += 2;
                let b_taken = p.r[18] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x80120B60 } else { 0x80120C74 };
                if b_taken { return; }
            }
            0x80120C74 => {
                p.cycles += 6;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000030));
                                p.r[17] = p.r[17].wrapping_add(p.r[8]);
                p.r[2] = if (p.r[17] as i32) < (p.r[22] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80120C94 } else { 0x80120C8C };
            }
            0x80120C8C => {
                p.cycles += 2;
                let b_taken = p.r[18] == 0u32;
                p.pc = if b_taken { 0x80120B48 } else { 0x80120C94 };
                if b_taken { return; }
            }
            0x80120C94 => {
                p.cycles += 4;
                p.r[20] = p.r[20].wrapping_add(0x00000100);
                p.r[2] = if (p.r[20] as i32) < 1024 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[22] = p.r[22].wrapping_add(0x00000100);
                p.pc = if b_taken { 0x80120CAC } else { 0x80120CA4 };
            }
            0x80120CA4 => {
                p.cycles += 2;
                let b_taken = p.r[18] == 0u32;
                p.r[2] = if (p.r[20] as i32) < (p.r[22] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x80120B38 } else { 0x80120CAC };
                if b_taken { return; }
            }
            0x80120CAC => {
                p.cycles += 4;
                p.r[23] = p.r[23].wrapping_add(0x00000100);
                p.r[2] = if (p.r[23] as i32) < 512 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80120CC4 } else { 0x80120CBC };
            }
            0x80120CBC => {
                p.cycles += 2;
                let b_taken = p.r[18] == 0u32;
                p.pc = if b_taken { 0x80120B04 } else { 0x80120CC4 };
                if b_taken { return; }
            }
            0x80120CC4 => {
                p.cycles += 5;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000038));
                                p.r[2] = if (p.r[8] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80120CE0 } else { 0x80120CD8 };
            }
            0x80120CD8 => {
                p.cycles += 2;
                let b_taken = p.r[21] == 0u32;
                p.pc = if b_taken { 0x80120AE4 } else { 0x80120CE0 };
                if b_taken { return; }
            }
            0x80120CE0 => {
                p.cycles += 2;
                let b_taken = p.r[21] != 0u32;
                p.r[2] = p.r[21].wrapping_add(0u32);
                p.pc = if b_taken { 0x80120D08 } else { 0x80120CE8 };
                if b_taken { return; }
            }
            0x80120CE8 => {
                p.cycles += 7;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0xFFFFF300);
                p.r[31] = 0x80120D04;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[30]);
                p.pc = 0x801388A8;
                return;
            }
            0x80120D04 => {
                p.cycles += 1;
                p.r[2] = p.r[21].wrapping_add(0u32);
                p.pc = 0x80120D08;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80120d08(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80120D08 => {
                p.cycles += 13;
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
                p.pc = j_tgt;
                return;
            }
            0x80120D3C => {
                p.cycles += 26;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF98);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[20]);
                p.r[20] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[22]);
                p.r[22] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[18]);
                p.r[18] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[23]);
                p.r[23] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[6]);
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[7]);
                p.r[2] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.pc = 0x80120DA4;
            }
            0x80120DA4 => {
                p.cycles += 2;
                let b_taken = p.r[18] != 0u32;
                p.r[19] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80120EA4 } else { 0x80120DAC };
                if b_taken { return; }
            }
            0x80120DAC => {
                p.cycles += 3;
                p.r[30] = p.r[23].wrapping_add(0x00000100);
                p.r[8] = if (p.r[23] as i32) < (p.r[30] as i32) { 1 } else { 0 };
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[8]);
                p.pc = 0x80120DB8;
            }
            0x80120DB8 => {
                p.cycles += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000030));
                                let b_taken = p.r[8] == 0u32;
                p.r[17] = p.r[23].wrapping_add(0u32);
                p.pc = if b_taken { 0x80120E8C } else { 0x80120DC8 };
            }
            0x80120DC8 => {
                p.cycles += 2;
                let b_taken = p.r[18] != 0u32;
                p.pc = if b_taken { 0x80120E8C } else { 0x80120DD0 };
            }
            0x80120DD0 => {
                p.cycles += 3;
                p.r[21] = p.r[19].wrapping_add(0x00000100);
                p.r[8] = if (p.r[19] as i32) < (p.r[21] as i32) { 1 } else { 0 };
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[8]);
                p.pc = 0x80120DDC;
            }
            0x80120DDC => {
                p.cycles += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000038));
                                let b_taken = p.r[8] == 0u32;
                p.r[16] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x80120E74 } else { 0x80120DEC };
            }
            0x80120DEC => {
                p.cycles += 2;
                let b_taken = p.r[18] != 0u32;
                p.pc = if b_taken { 0x80120E74 } else { 0x80120DF4 };
            }
            0x80120DF4 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80120E00;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801216A8;
                return;
            }
            0x80120E00 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x80120E5C } else { 0x80120E08 };
            }
            0x80120E08 => {
                p.cycles += 4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[20].wrapping_add(0u32);
                p.r[31] = 0x80120E18;
                p.r[7] = p.r[22].wrapping_add(0u32);
                p.pc = 0x801215F8;
                return;
            }
            0x80120E18 => {
                p.cycles += 15;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000660));
                p.r[8] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[8]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[18] = 0u32 | 0x1;
                p.r[2] = p.r[8].wrapping_add(p.r[2]);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[16]);
                p.w32(p.r[2].wrapping_add(0x00000010), p.r[17]);
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[16] as u16);
                p.w16(p.r[29].wrapping_add(0x00000012), p.r[17] as u16);
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[20] as u16);
                p.r[31] = 0x80120E54;
                p.w16(p.r[29].wrapping_add(0x00000016), p.r[22] as u16);
                p.pc = 0x801416F4;
                return;
            }
            0x80120E54 => {
                p.cycles += 2;
                p.r[31] = 0x80120E5C;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x801414CC;
                return;
            }
            0x80120E5C => {
                p.cycles += 4;
                p.r[16] = p.r[16].wrapping_add(p.r[20]);
                p.r[2] = if (p.r[16] as i32) < (p.r[21] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80120E74 } else { 0x80120E6C };
            }
            0x80120E6C => {
                p.cycles += 2;
                let b_taken = p.r[18] == 0u32;
                p.pc = if b_taken { 0x80120DF4 } else { 0x80120E74 };
                if p.cycles >= p.next_event { return; }
            }
            0x80120E74 => {
                p.cycles += 4;
                p.r[17] = p.r[17].wrapping_add(p.r[22]);
                p.r[2] = if (p.r[17] as i32) < (p.r[30] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80120E8C } else { 0x80120E84 };
            }
            0x80120E84 => {
                p.cycles += 2;
                let b_taken = p.r[18] == 0u32;
                p.pc = if b_taken { 0x80120DDC } else { 0x80120E8C };
                if p.cycles >= p.next_event { return; }
            }
            0x80120E8C => {
                p.cycles += 4;
                p.r[19] = p.r[19].wrapping_add(0x00000100);
                p.r[2] = if (p.r[19] as i32) < 1024 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80120EA4 } else { 0x80120E9C };
                if b_taken { return; }
            }
            0x80120E9C => {
                p.cycles += 2;
                let b_taken = p.r[18] == 0u32;
                p.pc = if b_taken { 0x80120DB8 } else { 0x80120EA4 };
                if !b_taken { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

