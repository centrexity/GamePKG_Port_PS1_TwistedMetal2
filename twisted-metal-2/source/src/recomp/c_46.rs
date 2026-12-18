// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80117BD8 {
        if v_pc >= 0x80116F08 && v_pc <= 0x80117048 { f_80116f08(p); return; }
        if v_pc >= 0x8011704C && v_pc <= 0x801171F8 { f_8011704c(p); return; }
        if v_pc >= 0x80117200 && v_pc <= 0x8011734C { f_80117200(p); return; }
        if v_pc >= 0x80117350 && v_pc <= 0x801174EC { f_80117350(p); return; }
        if v_pc >= 0x801174F0 && v_pc <= 0x80117678 { f_801174f0(p); return; }
        if v_pc >= 0x8011768C && v_pc <= 0x80117818 { f_8011768c(p); return; }
        if v_pc >= 0x8011781C && v_pc <= 0x80117978 { f_8011781c(p); return; }
        if v_pc >= 0x8011798C && v_pc <= 0x80117BC8 { f_8011798c(p); return; }
    } else {
        if v_pc >= 0x80117BD8 && v_pc <= 0x80117CF4 { f_80117bd8(p); return; }
        if v_pc >= 0x80117CFC && v_pc <= 0x80117F98 { f_80117cfc(p); return; }
        if v_pc >= 0x80117FA4 && v_pc <= 0x801181CC { f_80117fa4(p); return; }
        if v_pc >= 0x801181D0 && v_pc <= 0x80118408 { f_801181d0(p); return; }
        if v_pc >= 0x80118440 && v_pc <= 0x801186C8 { f_80118440(p); return; }
        if v_pc >= 0x801186F4 && v_pc <= 0x80118930 { f_801186f4(p); return; }
        if v_pc >= 0x8011896C && v_pc <= 0x80118B88 { f_8011896c(p); return; }
        if v_pc >= 0x80118B8C && v_pc <= 0x80118E0C { f_80118b8c(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_80116f08(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80116F08 => {
                p.cycles += 2;
                p.r[31] = 0x80116F10;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x80119088;
                return;
            }
            0x80116F10 => {
                p.cycles += 2;
                p.r[31] = 0x80116F18;
                p.pc = 0x801190F8;
                return;
            }
            0x80116F18 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80116F30 => {
                p.cycles += 9;
                p.r[11] = 0u32.wrapping_add(0u32);
                p.r[10] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00007469);
                p.r[9] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.r[8] = p.r[3].wrapping_add(0xFFFFFFFE);
                p.r[7] = p.r[3].wrapping_add(0xFFFFFFFD);
                p.r[6] = p.r[3].wrapping_add(0xFFFFFFFC);
                p.r[5] = p.r[3].wrapping_add(0xFFFFFFFB);
                p.pc = 0x80116F54;
            }
            0x80116F54 => {
                p.cycles += 4;
                p.r[2] = (p.r8(p.r[5].wrapping_add(0x00000000)) as i8 as i32) as u32;
                                let b_taken = p.r[2] != p.r[4];
                p.pc = if b_taken { 0x80116F68 } else { 0x80116F64 };
            }
            0x80116F64 => {
                p.cycles += 1;
                p.w8(p.r[5].wrapping_add(0x00000000), p.r[10] as u8);
                p.pc = 0x80116F68;
            }
            0x80116F68 => {
                p.cycles += 4;
                p.r[2] = (p.r8(p.r[6].wrapping_add(0x00000000)) as i8 as i32) as u32;
                                let b_taken = p.r[2] != p.r[4];
                p.pc = if b_taken { 0x80116F7C } else { 0x80116F78 };
            }
            0x80116F78 => {
                p.cycles += 1;
                p.w8(p.r[6].wrapping_add(0x00000000), p.r[10] as u8);
                p.pc = 0x80116F7C;
            }
            0x80116F7C => {
                p.cycles += 4;
                p.r[2] = (p.r8(p.r[7].wrapping_add(0x00000000)) as i8 as i32) as u32;
                                let b_taken = p.r[2] != p.r[4];
                p.pc = if b_taken { 0x80116F90 } else { 0x80116F8C };
            }
            0x80116F8C => {
                p.cycles += 1;
                p.w8(p.r[7].wrapping_add(0x00000000), p.r[10] as u8);
                p.pc = 0x80116F90;
            }
            0x80116F90 => {
                p.cycles += 4;
                p.r[2] = (p.r8(p.r[8].wrapping_add(0x00000000)) as i8 as i32) as u32;
                                let b_taken = p.r[2] != p.r[4];
                p.pc = if b_taken { 0x80116FA4 } else { 0x80116FA0 };
            }
            0x80116FA0 => {
                p.cycles += 1;
                p.w8(p.r[8].wrapping_add(0x00000000), p.r[10] as u8);
                p.pc = 0x80116FA4;
            }
            0x80116FA4 => {
                p.cycles += 4;
                p.r[2] = (p.r8(p.r[9].wrapping_add(0x00000000)) as i8 as i32) as u32;
                                let b_taken = p.r[2] != p.r[4];
                p.pc = if b_taken { 0x80116FB8 } else { 0x80116FB4 };
            }
            0x80116FB4 => {
                p.cycles += 1;
                p.w8(p.r[9].wrapping_add(0x00000000), p.r[10] as u8);
                p.pc = 0x80116FB8;
            }
            0x80116FB8 => {
                p.cycles += 4;
                p.r[2] = (p.r8(p.r[3].wrapping_add(0x00000000)) as i8 as i32) as u32;
                                let b_taken = p.r[2] != p.r[4];
                p.pc = if b_taken { 0x80116FCC } else { 0x80116FC8 };
            }
            0x80116FC8 => {
                p.cycles += 1;
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[10] as u8);
                p.pc = 0x80116FCC;
            }
            0x80116FCC => {
                p.cycles += 9;
                p.r[3] = p.r[3].wrapping_add(0x00000024);
                p.r[9] = p.r[9].wrapping_add(0x00000024);
                p.r[8] = p.r[8].wrapping_add(0x00000024);
                p.r[7] = p.r[7].wrapping_add(0x00000024);
                p.r[6] = p.r[6].wrapping_add(0x00000024);
                p.r[11] = p.r[11].wrapping_add(0x00000001);
                p.r[2] = if (p.r[11] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x00000024);
                p.pc = if b_taken { 0x80116F54 } else { 0x80116FF0 };
                if p.cycles >= p.next_event { return; }
            }
            0x80116FF0 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80116FF8 => {
                p.cycles += 20;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFA8);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[22]);
                p.r[22] = p.r[4].wrapping_add(0u32);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFF99F8);
                p.r[6] = p.r[22] << 2;
                p.r[4] = p.r[6].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[16]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8011704C } else { 0x80117048 };
                if b_taken { return; }
            }
            0x80117048 => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000003);
                p.pc = 0x8011704C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011704c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011704C => {
                p.cycles += 14;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[18] = ((p.r[3] as i32) >> 2) as u32;
                p.r[2] = p.r[2].wrapping_add(0x0000008C);
                p.r[2] = p.r[6].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[5] = p.r[4] >> 31;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.r[21] = ((p.r[4] as i32) >> 1) as u32;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000594));
                p.r[2] = p.r[3] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = if (p.r[4] as i32) < 300 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[16] = ((p.r[3] as i32) >> 1) as u32;
                p.pc = if b_taken { 0x801170B0 } else { 0x80117084 };
            }
            0x80117084 => {
                p.cycles += 11;
                p.r[2] = 0x88880000;
                p.r[2] = p.r[2] | 0x8889;
                p.op_mult(p.r[4], p.r[2]);
                p.r[3] = ((p.r[4] as i32) >> 31) as u32;
                p.r[7] = p.hi;
                p.r[2] = p.r[7].wrapping_add(p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.pc = 0x801170B8;
            }
            0x801170B0 => {
                p.cycles += 2;
                p.r[7] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[7]);
                p.pc = 0x801170B8;
            }
            0x801170B8 => {
                p.cycles += 4;
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000020));
                                let b_taken = (p.r[7] as i32) <= 0;
                p.r[23] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8011768C } else { 0x801170C8 };
                if b_taken { return; }
            }
            0x801170C8 => {
                p.cycles += 7;
                p.r[30] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[2] = p.r[22] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[22]);
                p.r[17] = p.r[2] << 2;
                p.r[20] = 0x88880000;
                p.r[20] = p.r[20] | 0x8889;
                p.r[2] = p.r[22] << 3;
                p.pc = 0x801170E4;
            }
            0x801170E4 => {
                p.cycles += 8;
                p.r[2] = p.r[2].wrapping_add(p.r[22]);
                p.r[19] = p.r[2] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00007464)) as i8 as i32) as u32;
                                let b_taken = p.r[2] == p.r[30];
                p.pc = if b_taken { 0x801171BC } else { 0x80117104 };
            }
            0x80117104 => {
                p.cycles += 2;
                p.r[31] = 0x8011710C;
                p.pc = 0x80138888;
                return;
            }
            0x8011710C => {
                p.cycles += 3;
                p.op_div(p.r[2], p.r[21]);
                let b_taken = p.r[21] != 0u32;
                p.pc = if b_taken { 0x8011711C } else { 0x80117118 };
            }
            0x80117118 => {
                p.cycles += 1;
                p.on_break(0x80117118);
                return;
            }
            0x8011711C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[21] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80117134 } else { 0x80117128 };
            }
            0x80117128 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x80117134 } else { 0x80117130 };
            }
            0x80117130 => {
                p.cycles += 1;
                p.on_break(0x80117130);
                return;
            }
            0x80117134 => {
                p.cycles += 20;
                p.r[3] = p.hi;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF9854));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = 0x801B0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFF9A84);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r[22] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF9858));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[31] = 0x80117184;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.pc = 0x80138888;
                return;
            }
            0x80117184 => {
                p.cycles += 14;
                p.op_mult(p.r[2], p.r[20]);
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[7] = p.hi;
                p.r[5] = p.r[7].wrapping_add(p.r[2]);
                p.r[5] = ((p.r[5] as i32) >> 6) as u32;
                p.r[5] = p.r[5].wrapping_sub(p.r[3]);
                p.r[3] = p.r[5] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                p.r[3] = p.r[3] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(0x000012C0);
                p.r[31] = 0x801171BC;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x801176C0;
                return;
            }
            0x801171BC => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00007465)) as i8 as i32) as u32;
                                let b_taken = p.r[2] == p.r[30];
                p.pc = if b_taken { 0x801172C4 } else { 0x801171D4 };
                if b_taken { return; }
            }
            0x801171D4 => {
                p.cycles += 2;
                p.r[31] = 0x801171DC;
                p.pc = 0x80138888;
                return;
            }
            0x801171DC => {
                p.cycles += 3;
                p.op_div(p.r[2], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                p.pc = if b_taken { 0x801171EC } else { 0x801171E8 };
            }
            0x801171E8 => {
                p.cycles += 1;
                p.on_break(0x801171E8);
                return;
            }
            0x801171EC => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80117204 } else { 0x801171F8 };
                if b_taken { return; }
            }
            0x801171F8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x80117204 } else { 0x80117200 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80117200(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80117200 => {
                p.cycles += 1;
                p.on_break(0x80117200);
                return;
            }
            0x80117204 => {
                p.cycles += 10;
                p.r[4] = p.hi;
                                p.r[2] = p.r[16].wrapping_sub(p.r[4]);
                p.op_mult(p.r[2], p.r[18]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                p.pc = if b_taken { 0x80117230 } else { 0x8011722C };
            }
            0x8011722C => {
                p.cycles += 1;
                p.on_break(0x8011722C);
                return;
            }
            0x80117230 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80117248 } else { 0x8011723C };
            }
            0x8011723C => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x80117248 } else { 0x80117244 };
            }
            0x80117244 => {
                p.cycles += 1;
                p.on_break(0x80117244);
                return;
            }
            0x80117248 => {
                p.cycles += 17;
                p.r[3] = p.lo;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF9854));
                                p.r[2] = p.r[2].wrapping_add(p.r[21]);
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF9858));
                                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[31] = 0x8011728C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x80138888;
                return;
            }
            0x8011728C => {
                p.cycles += 14;
                p.op_mult(p.r[2], p.r[20]);
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[7] = p.hi;
                p.r[5] = p.r[7].wrapping_add(p.r[2]);
                p.r[5] = ((p.r[5] as i32) >> 6) as u32;
                p.r[5] = p.r[5].wrapping_sub(p.r[3]);
                p.r[3] = p.r[5] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                p.r[3] = p.r[3] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(0x000012C0);
                p.r[31] = 0x801172C4;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x801176C0;
                return;
            }
            0x801172C4 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00007466)) as i8 as i32) as u32;
                                let b_taken = p.r[2] == p.r[30];
                p.pc = if b_taken { 0x801173C8 } else { 0x801172DC };
                if b_taken { return; }
            }
            0x801172DC => {
                p.cycles += 2;
                p.r[31] = 0x801172E4;
                p.pc = 0x80138888;
                return;
            }
            0x801172E4 => {
                p.cycles += 3;
                p.op_div(p.r[2], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                p.pc = if b_taken { 0x801172F4 } else { 0x801172F0 };
            }
            0x801172F0 => {
                p.cycles += 1;
                p.on_break(0x801172F0);
                return;
            }
            0x801172F4 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8011730C } else { 0x80117300 };
            }
            0x80117300 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x8011730C } else { 0x80117308 };
            }
            0x80117308 => {
                p.cycles += 1;
                p.on_break(0x80117308);
                return;
            }
            0x8011730C => {
                p.cycles += 10;
                p.r[4] = p.hi;
                                                p.op_mult(p.r[4], p.r[18]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                p.pc = if b_taken { 0x80117338 } else { 0x80117334 };
            }
            0x80117334 => {
                p.cycles += 1;
                p.on_break(0x80117334);
                return;
            }
            0x80117338 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80117350 } else { 0x80117344 };
                if b_taken { return; }
            }
            0x80117344 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x80117350 } else { 0x8011734C };
                if b_taken { return; }
            }
            0x8011734C => {
                p.cycles += 1;
                p.on_break(0x8011734C);
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80117350(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80117350 => {
                p.cycles += 16;
                p.r[3] = p.lo;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF9854));
                                p.r[2] = p.r[2].wrapping_add(p.r[21]);
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF9858));
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[31] = 0x80117390;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x80138888;
                return;
            }
            0x80117390 => {
                p.cycles += 14;
                p.op_mult(p.r[2], p.r[20]);
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[7] = p.hi;
                p.r[5] = p.r[7].wrapping_add(p.r[2]);
                p.r[5] = ((p.r[5] as i32) >> 6) as u32;
                p.r[5] = p.r[5].wrapping_sub(p.r[3]);
                p.r[3] = p.r[5] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                p.r[3] = p.r[3] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(0x000012C0);
                p.r[31] = 0x801173C8;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x801176C0;
                return;
            }
            0x801173C8 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00007467)) as i8 as i32) as u32;
                                let b_taken = p.r[2] == p.r[30];
                p.pc = if b_taken { 0x8011747C } else { 0x801173E0 };
            }
            0x801173E0 => {
                p.cycles += 2;
                p.r[31] = 0x801173E8;
                p.pc = 0x80138888;
                return;
            }
            0x801173E8 => {
                p.cycles += 3;
                p.op_div(p.r[2], p.r[21]);
                let b_taken = p.r[21] != 0u32;
                p.pc = if b_taken { 0x801173F8 } else { 0x801173F4 };
            }
            0x801173F4 => {
                p.cycles += 1;
                p.on_break(0x801173F4);
                return;
            }
            0x801173F8 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[21] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80117410 } else { 0x80117404 };
            }
            0x80117404 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x80117410 } else { 0x8011740C };
            }
            0x8011740C => {
                p.cycles += 1;
                p.on_break(0x8011740C);
                return;
            }
            0x80117410 => {
                p.cycles += 13;
                p.r[3] = p.hi;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF9854));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF9858));
                p.r[31] = 0x80117444;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x80138888;
                return;
            }
            0x80117444 => {
                p.cycles += 14;
                p.op_mult(p.r[2], p.r[20]);
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[7] = p.hi;
                p.r[5] = p.r[7].wrapping_add(p.r[2]);
                p.r[5] = ((p.r[5] as i32) >> 6) as u32;
                p.r[5] = p.r[5].wrapping_sub(p.r[3]);
                p.r[3] = p.r[5] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                p.r[3] = p.r[3] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(0x000012C0);
                p.r[31] = 0x8011747C;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x801176C0;
                return;
            }
            0x8011747C => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00007468)) as i8 as i32) as u32;
                                let b_taken = p.r[2] == p.r[30];
                p.pc = if b_taken { 0x80117578 } else { 0x80117494 };
                if b_taken { return; }
            }
            0x80117494 => {
                p.cycles += 2;
                p.r[31] = 0x8011749C;
                p.pc = 0x80138888;
                return;
            }
            0x8011749C => {
                p.cycles += 3;
                p.op_div(p.r[2], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                p.pc = if b_taken { 0x801174AC } else { 0x801174A8 };
            }
            0x801174A8 => {
                p.cycles += 1;
                p.on_break(0x801174A8);
                return;
            }
            0x801174AC => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x801174C4 } else { 0x801174B8 };
            }
            0x801174B8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x801174C4 } else { 0x801174C0 };
            }
            0x801174C0 => {
                p.cycles += 1;
                p.on_break(0x801174C0);
                return;
            }
            0x801174C4 => {
                p.cycles += 10;
                p.r[4] = p.hi;
                                p.r[2] = p.r[16].wrapping_sub(p.r[4]);
                p.op_mult(p.r[2], p.r[18]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                p.pc = if b_taken { 0x801174F0 } else { 0x801174EC };
                if b_taken { return; }
            }
            0x801174EC => {
                p.cycles += 1;
                p.on_break(0x801174EC);
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801174f0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801174F0 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80117508 } else { 0x801174FC };
            }
            0x801174FC => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x80117508 } else { 0x80117504 };
            }
            0x80117504 => {
                p.cycles += 1;
                p.on_break(0x80117504);
                return;
            }
            0x80117508 => {
                p.cycles += 14;
                p.r[3] = p.lo;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF9854));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF9858));
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[31] = 0x80117540;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x80138888;
                return;
            }
            0x80117540 => {
                p.cycles += 14;
                p.op_mult(p.r[2], p.r[20]);
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[7] = p.hi;
                p.r[5] = p.r[7].wrapping_add(p.r[2]);
                p.r[5] = ((p.r[5] as i32) >> 6) as u32;
                p.r[5] = p.r[5].wrapping_sub(p.r[3]);
                p.r[3] = p.r[5] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                p.r[3] = p.r[3] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(0x000012C0);
                p.r[31] = 0x80117578;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x801176C0;
                return;
            }
            0x80117578 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00007469)) as i8 as i32) as u32;
                                let b_taken = p.r[2] == p.r[30];
                p.pc = if b_taken { 0x80117678 } else { 0x80117590 };
            }
            0x80117590 => {
                p.cycles += 2;
                p.r[31] = 0x80117598;
                p.pc = 0x80138888;
                return;
            }
            0x80117598 => {
                p.cycles += 3;
                p.op_div(p.r[2], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                p.pc = if b_taken { 0x801175A8 } else { 0x801175A4 };
            }
            0x801175A4 => {
                p.cycles += 1;
                p.on_break(0x801175A4);
                return;
            }
            0x801175A8 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x801175C0 } else { 0x801175B4 };
            }
            0x801175B4 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x801175C0 } else { 0x801175BC };
            }
            0x801175BC => {
                p.cycles += 1;
                p.on_break(0x801175BC);
                return;
            }
            0x801175C0 => {
                p.cycles += 10;
                p.r[4] = p.hi;
                                                p.op_mult(p.r[4], p.r[18]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                p.pc = if b_taken { 0x801175EC } else { 0x801175E8 };
            }
            0x801175E8 => {
                p.cycles += 1;
                p.on_break(0x801175E8);
                return;
            }
            0x801175EC => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80117604 } else { 0x801175F8 };
            }
            0x801175F8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x80117604 } else { 0x80117600 };
            }
            0x80117600 => {
                p.cycles += 1;
                p.on_break(0x80117600);
                return;
            }
            0x80117604 => {
                p.cycles += 15;
                p.r[3] = p.lo;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF9854));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF9858));
                                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[31] = 0x80117640;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x80138888;
                return;
            }
            0x80117640 => {
                p.cycles += 14;
                p.op_mult(p.r[2], p.r[20]);
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[7] = p.hi;
                p.r[5] = p.r[7].wrapping_add(p.r[2]);
                p.r[5] = ((p.r[5] as i32) >> 6) as u32;
                p.r[5] = p.r[5].wrapping_sub(p.r[3]);
                p.r[3] = p.r[5] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                p.r[3] = p.r[3] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(0x000012C0);
                p.r[31] = 0x80117678;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x801176C0;
                return;
            }
            0x80117678 => {
                p.cycles += 5;
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[23] = p.r[23].wrapping_add(0x00000001);
                p.r[2] = if (p.r[23] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[22] << 3;
                p.pc = if b_taken { 0x801170E4 } else { 0x8011768C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011768c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011768C => {
                p.cycles += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[29] = p.r[29].wrapping_add(0x00000058);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801176C0 => {
                p.cycles += 20;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000594));
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = 0x88880000;
                p.r[18] = p.r[18] | 0x8889;
                p.op_mult(p.r[4], p.r[18]);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000059C));
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_add(p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 4) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.pc = if b_taken { 0x8011778C } else { 0x80117710 };
            }
            0x80117710 => {
                p.cycles += 2;
                p.r[31] = 0x80117718;
                p.pc = 0x80138888;
                return;
            }
            0x80117718 => {
                p.cycles += 4;
                p.r[2] = p.r[2] & 0x7;
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8011778C } else { 0x80117728 };
            }
            0x80117728 => {
                p.cycles += 2;
                p.r[31] = 0x80117730;
                p.pc = 0x80138888;
                return;
            }
            0x80117730 => {
                p.cycles += 16;
                p.op_mult(p.r[2], p.r[18]);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[8] = p.hi;
                p.r[5] = p.r[8].wrapping_add(p.r[2]);
                p.r[5] = ((p.r[5] as i32) >> 6) as u32;
                p.r[5] = p.r[5].wrapping_sub(p.r[3]);
                p.r[3] = p.r[5] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                p.r[3] = p.r[3] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[6] = p.r[6].wrapping_sub(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[6]);
                p.r[31] = 0x80117770;
                p.pc = 0x80119468;
                return;
            }
            0x80117770 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011778C } else { 0x8011777C };
            }
            0x8011777C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000059C));
                p.r[17] = 0u32 | 0x1;
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x0000059C), p.r[2]);
                p.pc = 0x8011778C;
            }
            0x8011778C => {
                p.cycles += 2;
                p.r[31] = 0x80117794;
                p.pc = 0x8011EDAC;
                return;
            }
            0x80117794 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x4;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x801177B4 } else { 0x801177A0 };
            }
            0x801177A0 => {
                p.cycles += 2;
                p.r[31] = 0x801177A8;
                p.pc = 0x8011EDAC;
                return;
            }
            0x801177A8 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x2;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[17] & 0xFF;
                p.pc = if b_taken { 0x801177BC } else { 0x801177B4 };
            }
            0x801177B4 => {
                p.cycles += 2;
                p.r[17] = 0u32 | 0x1;
                p.r[2] = p.r[17] & 0xFF;
                p.pc = 0x801177BC;
            }
            0x801177BC => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80117928 } else { 0x801177C4 };
                if b_taken { return; }
            }
            0x801177C4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000598));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x801177F8 } else { 0x801177D4 };
            }
            0x801177D4 => {
                p.cycles += 2;
                p.r[31] = 0x801177DC;
                p.pc = 0x8015531C;
                return;
            }
            0x801177DC => {
                p.cycles += 7;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000598));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000598), p.r[3]);
                p.pc = 0x80117928;
                return;
            }
            0x801177F8 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000594));
                                p.r[2] = if (p.r[3] as i32) < 120 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x78;
                p.pc = if b_taken { 0x8011781C } else { 0x8011780C };
                if b_taken { return; }
            }
            0x8011780C => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x3C;
                p.pc = if b_taken { 0x8011781C } else { 0x80117818 };
                if b_taken { return; }
            }
            0x80117818 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x14;
                p.pc = 0x8011781C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011781c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011781C => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000598), p.r[2]);
                p.r[31] = 0x80117828;
                p.pc = 0x80138888;
                return;
            }
            0x80117828 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80117890 } else { 0x80117834 };
            }
            0x80117834 => {
                p.cycles += 2;
                p.r[31] = 0x8011783C;
                p.pc = 0x80138888;
                return;
            }
            0x8011783C => {
                p.cycles += 19;
                p.r[3] = 0x88880000;
                p.r[3] = p.r[3] | 0x8889;
                p.op_mult(p.r[2], p.r[3]);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[7] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[8] = p.hi;
                p.r[6] = p.r[8].wrapping_add(p.r[2]);
                p.r[6] = ((p.r[6] as i32) >> 7) as u32;
                p.r[6] = p.r[6].wrapping_sub(p.r[3]);
                p.r[3] = p.r[6] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                p.r[3] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[7] = p.r[7].wrapping_add(p.r[2]);
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[7]);
                p.r[31] = 0x80117888;
                p.pc = 0x80111A6C;
                return;
            }
            0x80117888 => {
                p.cycles += 2;
                p.pc = 0x80117928;
            }
            0x80117890 => {
                p.cycles += 2;
                p.r[31] = 0x80117898;
                p.pc = 0x80138888;
                return;
            }
            0x80117898 => {
                p.cycles += 4;
                p.r[2] = p.r[2] & 0x3;
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x801178B8 } else { 0x801178A8 };
            }
            0x801178A8 => {
                p.cycles += 2;
                p.r[31] = 0x801178B0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801119E4;
                return;
            }
            0x801178B0 => {
                p.cycles += 2;
                p.pc = 0x80117928;
            }
            0x801178B8 => {
                p.cycles += 2;
                p.r[31] = 0x801178C0;
                p.pc = 0x80138888;
                return;
            }
            0x801178C0 => {
                p.cycles += 17;
                p.r[3] = 0x88880000;
                p.r[3] = p.r[3] | 0x8889;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[8] = p.hi;
                p.r[4] = p.r[8].wrapping_add(p.r[2]);
                p.r[4] = ((p.r[4] as i32) >> 6) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r[4] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[5]);
                p.r[31] = 0x80117904;
                p.pc = 0x80138888;
                return;
            }
            0x80117904 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x80117920 } else { 0x80117910 };
            }
            0x80117910 => {
                p.cycles += 2;
                p.r[31] = 0x80117918;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80112594;
                return;
            }
            0x80117918 => {
                p.cycles += 2;
                p.pc = 0x80117928;
            }
            0x80117920 => {
                p.cycles += 2;
                p.r[31] = 0x80117928;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80112528;
                return;
            }
            0x80117928 => {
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
            0x80117944 => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00007448);
                p.w32(p.r[28].wrapping_add(0x000005B0), p.r[2]);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80117958;
            }
            0x80117958 => {
                p.cycles += 6;
                p.w32(p.r[3].wrapping_add(0x00000034), 0u32);
                p.w32(p.r[3].wrapping_add(0x0000000C), 0u32);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000038);
                p.pc = if b_taken { 0x80117958 } else { 0x80117970 };
                if p.cycles >= p.next_event { return; }
            }
            0x80117970 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80117978 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[6] = p.r[4].wrapping_add(0u32);
                let b_taken = p.r[6] == 0u32;
                p.r[4] = p.r[5].wrapping_add(0u32);
                p.pc = if b_taken { 0x801179BC } else { 0x8011798C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011798c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011798C => {
                p.cycles += 12;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005B0));
                p.r[2] = p.r[4] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000034));
                p.w32(p.r[2].wrapping_add(0x00000034), p.r[6]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000034));
                p.r[2] = p.r[4].wrapping_add(0x00000064);
                p.w32(p.r[3].wrapping_add(0x00000118), p.r[2]);
                p.r[31] = 0x801179BC;
                p.pc = 0x801179CC;
                return;
            }
            0x801179BC => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801179CC => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                let b_taken = p.r[4] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.pc = if b_taken { 0x80117A60 } else { 0x801179D8 };
            }
            0x801179D8 => {
                p.cycles += 6;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000034));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFD2C0);
                p.pc = if b_taken { 0x80117AE0 } else { 0x801179F0 };
            }
            0x801179F0 => {
                p.cycles += 23;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000034));
                                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[2]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000034));
                p.r[2] = 0u32.wrapping_add(0xFFFFF380);
                p.w32(p.r[3].wrapping_add(0x000000AC), p.r[2]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000034));
                p.r[2] = 0u32.wrapping_add(0xFFFFFFC0);
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000034));
                                p.w16(p.r[2].wrapping_add(0x000000A0), 0u32 as u16);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000034));
                                p.w16(p.r[2].wrapping_add(0x000000A2), 0u32 as u16);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000034));
                                p.w16(p.r[2].wrapping_add(0x000000A4), 0u32 as u16);
                p.r[4] = p.r32(p.r[5].wrapping_add(0x00000034));
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00000034));
                p.r[4] = p.r[4].wrapping_add(0x000000A0);
                p.r[31] = 0x80117A4C;
                p.r[5] = p.r[5].wrapping_add(0x00000080);
                p.pc = 0x801409D4;
                return;
            }
            0x80117A4C => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.w32(p.r[2].wrapping_add(0x00000000), 0u32);
                p.pc = 0x80117AE0;
            }
            0x80117A60 => {
                p.cycles += 6;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[2] = p.r32(p.r[5].wrapping_add(0x0000006C));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFD200);
                p.pc = if b_taken { 0x80117AE0 } else { 0x80117A78 };
            }
            0x80117A78 => {
                p.cycles += 23;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x0000006C));
                                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[2]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x0000006C));
                p.r[2] = 0u32.wrapping_add(0xFFFFFB50);
                p.w32(p.r[3].wrapping_add(0x000000AC), p.r[2]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x0000006C));
                p.r[2] = 0u32.wrapping_add(0xFFFFFFC0);
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x0000006C));
                                p.w16(p.r[2].wrapping_add(0x000000A0), 0u32 as u16);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x0000006C));
                                p.w16(p.r[2].wrapping_add(0x000000A2), 0u32 as u16);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x0000006C));
                p.r[2] = 0u32 | 0x800;
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[4] = p.r32(p.r[5].wrapping_add(0x0000006C));
                p.r[5] = p.r32(p.r[5].wrapping_add(0x0000006C));
                p.r[4] = p.r[4].wrapping_add(0x000000A0);
                p.r[31] = 0x80117AD4;
                p.r[5] = p.r[5].wrapping_add(0x00000080);
                p.pc = 0x801409D4;
                return;
            }
            0x80117AD4 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.w32(p.r[2].wrapping_add(0x00000038), 0u32);
                p.pc = 0x80117AE0;
            }
            0x80117AE0 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80117AF0 => {
                p.cycles += 12;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005B0));
                p.r[2] = p.r[4] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000034));
                                p.r[2] = p.r16(p.r[2].wrapping_add(0x000000A4)) as u32;
                                p.r[2] = p.r[2] << 16;
                let j_tgt = p.r[31];
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = j_tgt;
                return;
            }
            0x80117B20 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005B0));
                p.r[3] = p.r[4] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000034));
                let j_tgt = p.r[31];
                p.r[2] = p.r[2].wrapping_add(0x000000A8);
                p.pc = j_tgt;
                return;
            }
            0x80117B40 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB8);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[17]);
                p.r[31] = 0x80117B60;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[16]);
                p.pc = 0x80118B20;
                return;
            }
            0x80117B60 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[5] = 0u32 | 0x2;
                p.pc = if b_taken { 0x80117C48 } else { 0x80117B6C };
                if b_taken { return; }
            }
            0x80117B6C => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000005B0));
                p.r[7] = 0u32 | 0x1900;
                p.r[6] = p.r[4].wrapping_add(0x00000070);
                p.pc = 0x80117B78;
            }
            0x80117B78 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000000C));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80117C30 } else { 0x80117B88 };
                if b_taken { return; }
            }
            0x80117B88 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80117C30 } else { 0x80117BA0 };
                if b_taken { return; }
            }
            0x80117BA0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000A8));
                                p.r[2] = if (p.r[2] as i32) < 6401 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80117C2C } else { 0x80117BB4 };
                if b_taken { return; }
            }
            0x80117BB4 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000A8));
                                p.r[2] = if (p.r[2] as i32) < 3201 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80117BE4 } else { 0x80117BC8 };
                if b_taken { return; }
            }
            0x80117BC8 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                let b_taken = p.r[2] != p.r[5];
                p.r[2] = 0u32 | 0xC80;
                p.pc = if b_taken { 0x80117C20 } else { 0x80117BD8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80117bd8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80117BD8 => {
                p.cycles += 3;
                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[7]);
                p.pc = 0x80117C24;
            }
            0x80117BE4 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000A8));
                                p.r[2] = if (p.r[2] as i32) < -6400 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80117C24 } else { 0x80117BF8 };
            }
            0x80117BF8 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000A8));
                                p.r[2] = if (p.r[2] as i32) < -6400 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80117C24 } else { 0x80117C0C };
            }
            0x80117C0C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                let b_taken = p.r[2] != p.r[5];
                p.r[2] = 0u32.wrapping_add(0xFFFFE700);
                p.pc = if b_taken { 0x80117C20 } else { 0x80117C1C };
            }
            0x80117C1C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0xFFFFF380);
                p.pc = 0x80117C20;
            }
            0x80117C20 => {
                p.cycles += 1;
                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[2]);
                p.pc = 0x80117C24;
            }
            0x80117C24 => {
                p.cycles += 2;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x80117C2C;
            }
            0x80117C2C => {
                p.cycles += 1;
                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.pc = 0x80117C30;
            }
            0x80117C30 => {
                p.cycles += 4;
                p.r[4] = p.r[4].wrapping_add(0x00000038);
                p.r[2] = if (p.r[4] as i32) < (p.r[6] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80117D2C } else { 0x80117C40 };
                if b_taken { return; }
            }
            0x80117C40 => {
                p.cycles += 2;
                p.pc = 0x80117B78;
                return;
            }
            0x80117C48 => {
                p.cycles += 2;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = 0x80117C50;
            }
            0x80117C50 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[3] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x0000000C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80117C8C } else { 0x80117C6C };
            }
            0x80117C6C => {
                p.cycles += 2;
                p.r[31] = 0x80117C74;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801179CC;
                return;
            }
            0x80117C74 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.w32(p.r[2].wrapping_add(0x0000000C), 0u32);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = 0x80117D20;
                return;
            }
            0x80117C8C => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80117D1C } else { 0x80117CA4 };
                if b_taken { return; }
            }
            0x80117CA4 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000A8));
                                p.r[2] = if (p.r[2] as i32) < 6401 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80117CF4 } else { 0x80117CB8 };
            }
            0x80117CB8 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000A8));
                                p.r[2] = if (p.r[2] as i32) < 3201 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] & 0xFF;
                p.pc = if b_taken { 0x80117CFC } else { 0x80117CCC };
                if b_taken { return; }
            }
            0x80117CCC => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000A8));
                                p.r[2] = if (p.r[2] as i32) < -3199 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80117CF4 } else { 0x80117CE0 };
            }
            0x80117CE0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000A8));
                                p.r[2] = if (p.r[2] as i32) < -6400 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] & 0xFF;
                p.pc = if b_taken { 0x80117CFC } else { 0x80117CF4 };
                if b_taken { return; }
            }
            0x80117CF4 => {
                p.cycles += 2;
                p.r[4] = 0u32 | 0x1;
                p.r[2] = p.r[4] & 0xFF;
                p.pc = 0x80117CFC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80117cfc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80117CFC => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80117D1C } else { 0x80117D04 };
            }
            0x80117D04 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000034));
                                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.pc = 0x80117D1C;
            }
            0x80117D1C => {
                p.cycles += 1;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = 0x80117D20;
            }
            0x80117D20 => {
                p.cycles += 3;
                p.r[2] = if (p.r[17] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000038);
                p.pc = if b_taken { 0x80117C50 } else { 0x80117D2C };
                if b_taken { return; }
            }
            0x80117D2C => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000034));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801183F4 } else { 0x80117D44 };
                if b_taken { return; }
            }
            0x80117D44 => {
                p.cycles += 14;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000B0));
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.r[31] = 0x80117D7C;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x8015531C;
                return;
            }
            0x80117D7C => {
                p.cycles += 23;
                p.r[4] = 0x51EB0000;
                p.r[4] = p.r[4] | 0x851F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 4;
                p.op_mult(p.r[3], p.r[4]);
                p.r[6] = p.r32(p.r[28].wrapping_add(0x000005B0));
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.w32(p.r[6].wrapping_add(0x00000004), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000028), 0u32);
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000034));
                p.r[5] = p.r[29].wrapping_add(0x00000020);
                p.r[6] = p.r[6].wrapping_add(0x00000028);
                p.r[31] = 0x80117DD8;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.pc = 0x80154118;
                return;
            }
            0x80117DD8 => {
                p.cycles += 24;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[4] = p.r32(p.r[5].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[4] = p.r32(p.r[5].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[5].wrapping_add(0x0000002C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000034));
                                p.r[2] = p.r16(p.r[2].wrapping_add(0x000000A4)) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[2] = p.r[2] << 16;
                p.r[3] = if p.r[3] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[20] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = if b_taken { 0x80118374 } else { 0x80117E38 };
                if b_taken { return; }
            }
            0x80117E38 => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFF270));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x80117E5C => {
                p.cycles += 15;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[2] = 0u32.wrapping_add(0xFFFFD2C0);
                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                                p.w16(p.r[2].wrapping_add(0x000000A4), 0u32 as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                                p.r[2] = if (p.r[2] as i32) < -799 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80118374 } else { 0x80117E98 };
                if b_taken { return; }
            }
            0x80117E98 => {
                p.cycles += 3;
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x80118374;
                return;
            }
            0x80117EA4 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000034));
                                p.r[3] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                p.r[18] = p.r[3].wrapping_add(0x00002120);
                p.r[19] = p.r[2].wrapping_add(0x00000320);
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x80117ED0;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80140E04;
                return;
            }
            0x80117ED0 => {
                p.cycles += 9;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000034));
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[2] = p.r[16].wrapping_add(0x00000400);
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[31] = 0x80117EF4;
                p.pc = 0x8013F260;
                return;
            }
            0x80117EF4 => {
                p.cycles += 7;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[17] = ((p.r[3] as i32) >> 12) as u32;
                p.pc = if b_taken { 0x80117F18 } else { 0x80117F10 };
            }
            0x80117F10 => {
                p.cycles += 2;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                p.r[17] = ((p.r[3] as i32) >> 12) as u32;
                p.pc = 0x80117F18;
            }
            0x80117F18 => {
                p.cycles += 2;
                p.r[31] = 0x80117F20;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8013F33C;
                return;
            }
            0x80117F20 => {
                p.cycles += 7;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[5] = p.r[3] << 5;
                let b_taken = (p.r[5] as i32) >= 0;
                p.pc = if b_taken { 0x80117F40 } else { 0x80117F3C };
            }
            0x80117F3C => {
                p.cycles += 1;
                p.r[5] = p.r[5].wrapping_add(0x00000FFF);
                p.pc = 0x80117F40;
            }
            0x80117F40 => {
                p.cycles += 22;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                p.r[3] = p.r[18].wrapping_sub(p.r[17]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                p.r[3] = ((p.r[5] as i32) >> 12) as u32;
                p.r[3] = p.r[19].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[2] = if (p.r[2] as i32) < -8479 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x80118374 } else { 0x80117F98 };
                if b_taken { return; }
            }
            0x80117F98 => {
                p.cycles += 3;
                p.w32(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x80118374;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80117fa4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80117FA4 => {
                p.cycles += 15;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[2] = 0u32 | 0x900;
                p.w32(p.r[3].wrapping_add(0x000000AC), p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[2] = 0u32 | 0x400;
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[2] = if (p.r[2] as i32) < 8481 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x80118374 } else { 0x80117FE0 };
                if b_taken { return; }
            }
            0x80117FE0 => {
                p.cycles += 3;
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x80118374;
                return;
            }
            0x80117FEC => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000034));
                                p.r[3] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                p.r[18] = p.r[3].wrapping_add(0xFFFFDEE0);
                p.r[19] = p.r[2].wrapping_add(0x00000320);
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x80118018;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80140E04;
                return;
            }
            0x80118018 => {
                p.cycles += 9;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000034));
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[2] = p.r[16].wrapping_add(0x00000400);
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[31] = 0x8011803C;
                p.pc = 0x8013F260;
                return;
            }
            0x8011803C => {
                p.cycles += 7;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[17] = ((p.r[3] as i32) >> 12) as u32;
                p.pc = if b_taken { 0x80118060 } else { 0x80118058 };
            }
            0x80118058 => {
                p.cycles += 2;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                p.r[17] = ((p.r[3] as i32) >> 12) as u32;
                p.pc = 0x80118060;
            }
            0x80118060 => {
                p.cycles += 2;
                p.r[31] = 0x80118068;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8013F33C;
                return;
            }
            0x80118068 => {
                p.cycles += 7;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[5] = p.r[3] << 5;
                let b_taken = (p.r[5] as i32) >= 0;
                p.pc = if b_taken { 0x80118088 } else { 0x80118084 };
            }
            0x80118084 => {
                p.cycles += 1;
                p.r[5] = p.r[5].wrapping_add(0x00000FFF);
                p.pc = 0x80118088;
            }
            0x80118088 => {
                p.cycles += 22;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                p.r[3] = p.r[18].wrapping_sub(p.r[17]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                p.r[3] = ((p.r[5] as i32) >> 12) as u32;
                p.r[3] = p.r[19].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                                p.r[2] = if (p.r[2] as i32) < -800 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x4;
                p.pc = if b_taken { 0x80118374 } else { 0x801180E0 };
                if b_taken { return; }
            }
            0x801180E0 => {
                p.cycles += 3;
                p.w32(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x80118374;
                return;
            }
            0x801180EC => {
                p.cycles += 15;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[2] = 0u32 | 0x2D40;
                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[2] = 0u32 | 0x800;
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                                p.r[2] = if (p.r[2] as i32) < -4000 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x5;
                p.pc = if b_taken { 0x80118374 } else { 0x80118128 };
                if b_taken { return; }
            }
            0x80118128 => {
                p.cycles += 3;
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x80118374;
                return;
            }
            0x80118134 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000034));
                                p.r[3] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                p.r[18] = p.r[3].wrapping_add(0xFFFFDEE0);
                p.r[19] = p.r[2].wrapping_add(0x00000FA0);
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x80118160;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80140E04;
                return;
            }
            0x80118160 => {
                p.cycles += 9;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000034));
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[2] = p.r[16].wrapping_add(0x00000400);
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[31] = 0x80118184;
                p.pc = 0x8013F260;
                return;
            }
            0x80118184 => {
                p.cycles += 7;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[17] = ((p.r[3] as i32) >> 12) as u32;
                p.pc = if b_taken { 0x801181A8 } else { 0x801181A0 };
            }
            0x801181A0 => {
                p.cycles += 2;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                p.r[17] = ((p.r[3] as i32) >> 12) as u32;
                p.pc = 0x801181A8;
            }
            0x801181A8 => {
                p.cycles += 2;
                p.r[31] = 0x801181B0;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8013F33C;
                return;
            }
            0x801181B0 => {
                p.cycles += 7;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[5] = p.r[3] << 5;
                let b_taken = (p.r[5] as i32) >= 0;
                p.pc = if b_taken { 0x801181D0 } else { 0x801181CC };
                if b_taken { return; }
            }
            0x801181CC => {
                p.cycles += 1;
                p.r[5] = p.r[5].wrapping_add(0x00000FFF);
                p.pc = 0x801181D0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801181d0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801181D0 => {
                p.cycles += 22;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                p.r[3] = p.r[18].wrapping_sub(p.r[17]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                p.r[3] = ((p.r[5] as i32) >> 12) as u32;
                p.r[3] = p.r[19].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[2] = if (p.r[2] as i32) < 8480 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x6;
                p.pc = if b_taken { 0x80118374 } else { 0x80118228 };
            }
            0x80118228 => {
                p.cycles += 3;
                p.w32(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x80118374;
            }
            0x80118234 => {
                p.cycles += 15;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[2] = 0u32.wrapping_add(0xFFFFE440);
                p.w32(p.r[3].wrapping_add(0x000000AC), p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[2] = 0u32.wrapping_add(0xFFFFFC00);
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[2] = if (p.r[2] as i32) < -8480 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x7;
                p.pc = if b_taken { 0x80118374 } else { 0x80118270 };
            }
            0x80118270 => {
                p.cycles += 3;
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x80118374;
            }
            0x8011827C => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000034));
                                p.r[3] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                p.r[18] = p.r[3].wrapping_add(0x00002120);
                p.r[19] = p.r[2].wrapping_add(0x00000FA0);
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x801182A8;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80140E04;
                return;
            }
            0x801182A8 => {
                p.cycles += 9;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000034));
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[2] = p.r[16].wrapping_add(0x00000400);
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[31] = 0x801182CC;
                p.pc = 0x8013F260;
                return;
            }
            0x801182CC => {
                p.cycles += 7;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[17] = ((p.r[3] as i32) >> 12) as u32;
                p.pc = if b_taken { 0x801182F0 } else { 0x801182E8 };
            }
            0x801182E8 => {
                p.cycles += 2;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                p.r[17] = ((p.r[3] as i32) >> 12) as u32;
                p.pc = 0x801182F0;
            }
            0x801182F0 => {
                p.cycles += 2;
                p.r[31] = 0x801182F8;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8013F33C;
                return;
            }
            0x801182F8 => {
                p.cycles += 7;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[5] = p.r[3] << 5;
                let b_taken = (p.r[5] as i32) >= 0;
                p.pc = if b_taken { 0x80118318 } else { 0x80118314 };
            }
            0x80118314 => {
                p.cycles += 1;
                p.r[5] = p.r[5].wrapping_add(0x00000FFF);
                p.pc = 0x80118318;
            }
            0x80118318 => {
                p.cycles += 22;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                p.r[3] = p.r[18].wrapping_sub(p.r[17]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                p.r[3] = ((p.r[5] as i32) >> 12) as u32;
                p.r[3] = p.r[19].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                                p.r[2] = if (p.r[2] as i32) < -3999 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80118374 } else { 0x80118370 };
            }
            0x80118370 => {
                p.cycles += 1;
                p.w32(p.r[6].wrapping_add(0x00000000), 0u32);
                p.pc = 0x80118374;
            }
            0x80118374 => {
                p.cycles += 2;
                p.r[31] = 0x8011837C;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80118BBC;
                return;
            }
            0x8011837C => {
                p.cycles += 29;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                                p.r[2] = p.r16(p.r[2].wrapping_add(0x000000A4)) as u32;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[20]);
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[5] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[5] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x00000030), p.r[2]);
                p.r[5] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[4] = 0u32 | 0x1FA;
                p.r[31] = 0x801183F0;
                p.r[5] = p.r[5].wrapping_add(0x000000A8);
                p.pc = 0x80128148;
                return;
            }
            0x801183F0 => {
                p.cycles += 1;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005B0));
                p.pc = 0x801183F4;
            }
            0x801183F4 => {
                p.cycles += 5;
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x0000006C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80118AFC } else { 0x80118408 };
                if b_taken { return; }
            }
            0x80118408 => {
                p.cycles += 14;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000B0));
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.r[31] = 0x80118440;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x8015531C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80118440(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80118440 => {
                p.cycles += 23;
                p.r[4] = 0x51EB0000;
                p.r[4] = p.r[4] | 0x851F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 4;
                p.op_mult(p.r[3], p.r[4]);
                p.r[6] = p.r32(p.r[28].wrapping_add(0x000005B0));
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.w32(p.r[6].wrapping_add(0x0000003C), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000028), 0u32);
                p.r[4] = p.r32(p.r[6].wrapping_add(0x0000006C));
                p.r[5] = p.r[29].wrapping_add(0x00000020);
                p.r[6] = p.r[6].wrapping_add(0x00000060);
                p.r[31] = 0x8011849C;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.pc = 0x80154118;
                return;
            }
            0x8011849C => {
                p.cycles += 24;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[4] = p.r32(p.r[5].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000060));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[4] = p.r32(p.r[5].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000064));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x0000006C));
                                p.r[2] = p.r16(p.r[2].wrapping_add(0x000000A4)) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000038));
                p.r[2] = p.r[2] << 16;
                p.r[3] = if p.r[3] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[20] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = if b_taken { 0x80118A80 } else { 0x801184FC };
                if b_taken { return; }
            }
            0x801184FC => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000038));
                                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFF290));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x80118520 => {
                p.cycles += 15;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[3] = p.r32(p.r[4].wrapping_add(0x0000006C));
                p.r[2] = 0u32.wrapping_add(0xFFFFD200);
                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x0000006C));
                p.r[2] = 0u32 | 0x800;
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                                p.r[2] = if (p.r[2] as i32) < -4000 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80118A80 } else { 0x8011855C };
                if b_taken { return; }
            }
            0x8011855C => {
                p.cycles += 3;
                p.w32(p.r[4].wrapping_add(0x00000038), p.r[2]);
                p.pc = 0x80118A80;
                return;
            }
            0x80118568 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000006C));
                                p.r[3] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                p.r[18] = p.r[3].wrapping_add(0x00002120);
                p.r[19] = p.r[2].wrapping_add(0x00000FA0);
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x80118594;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80140E04;
                return;
            }
            0x80118594 => {
                p.cycles += 9;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[3] = p.r32(p.r[4].wrapping_add(0x0000006C));
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r[16].wrapping_add(0xFFFFFC00);
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[4] = p.r32(p.r[4].wrapping_add(0x0000006C));
                p.r[31] = 0x801185B8;
                p.r[4] = p.r[4].wrapping_add(0x000000A4);
                p.pc = 0x80156B1C;
                return;
            }
            0x801185B8 => {
                p.cycles += 2;
                p.r[31] = 0x801185C0;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8013F260;
                return;
            }
            0x801185C0 => {
                p.cycles += 9;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 5;
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[17] = ((p.r[3] as i32) >> 12) as u32;
                p.pc = if b_taken { 0x801185EC } else { 0x801185E4 };
            }
            0x801185E4 => {
                p.cycles += 2;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                p.r[17] = ((p.r[3] as i32) >> 12) as u32;
                p.pc = 0x801185EC;
            }
            0x801185EC => {
                p.cycles += 2;
                p.r[31] = 0x801185F4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8013F33C;
                return;
            }
            0x801185F4 => {
                p.cycles += 9;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[5] = p.r[3] << 5;
                let b_taken = (p.r[5] as i32) >= 0;
                p.pc = if b_taken { 0x8011861C } else { 0x80118618 };
            }
            0x80118618 => {
                p.cycles += 1;
                p.r[5] = p.r[5].wrapping_add(0x00000FFF);
                p.pc = 0x8011861C;
            }
            0x8011861C => {
                p.cycles += 22;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[4] = p.r32(p.r[6].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                p.r[3] = p.r[18].wrapping_sub(p.r[17]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[4] = p.r32(p.r[6].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                p.r[3] = ((p.r[5] as i32) >> 12) as u32;
                p.r[3] = p.r[19].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[2] = if (p.r[2] as i32) < -8479 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x80118A80 } else { 0x80118674 };
                if b_taken { return; }
            }
            0x80118674 => {
                p.cycles += 3;
                p.w32(p.r[6].wrapping_add(0x00000038), p.r[2]);
                p.pc = 0x80118A80;
                return;
            }
            0x80118680 => {
                p.cycles += 15;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[3] = p.r32(p.r[4].wrapping_add(0x0000006C));
                p.r[2] = 0u32.wrapping_add(0xFFFFE380);
                p.w32(p.r[3].wrapping_add(0x000000AC), p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x0000006C));
                p.r[2] = 0u32 | 0x400;
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[2] = if (p.r[2] as i32) < 8481 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x80118A80 } else { 0x801186BC };
                if b_taken { return; }
            }
            0x801186BC => {
                p.cycles += 3;
                p.w32(p.r[4].wrapping_add(0x00000038), p.r[2]);
                p.pc = 0x80118A80;
                return;
            }
            0x801186C8 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000006C));
                                p.r[3] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                p.r[18] = p.r[3].wrapping_add(0xFFFFDEE0);
                p.r[19] = p.r[2].wrapping_add(0x00000FA0);
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x801186F4;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80140E04;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801186f4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801186F4 => {
                p.cycles += 9;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[3] = p.r32(p.r[3].wrapping_add(0x0000006C));
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[2] = p.r[16].wrapping_add(0xFFFFFC00);
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[31] = 0x80118718;
                p.pc = 0x8013F260;
                return;
            }
            0x80118718 => {
                p.cycles += 9;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 5;
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[17] = ((p.r[3] as i32) >> 12) as u32;
                p.pc = if b_taken { 0x80118744 } else { 0x8011873C };
            }
            0x8011873C => {
                p.cycles += 2;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                p.r[17] = ((p.r[3] as i32) >> 12) as u32;
                p.pc = 0x80118744;
            }
            0x80118744 => {
                p.cycles += 2;
                p.r[31] = 0x8011874C;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8013F33C;
                return;
            }
            0x8011874C => {
                p.cycles += 9;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[5] = p.r[3] << 5;
                let b_taken = (p.r[5] as i32) >= 0;
                p.pc = if b_taken { 0x80118774 } else { 0x80118770 };
            }
            0x80118770 => {
                p.cycles += 1;
                p.r[5] = p.r[5].wrapping_add(0x00000FFF);
                p.pc = 0x80118774;
            }
            0x80118774 => {
                p.cycles += 22;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[4] = p.r32(p.r[6].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                p.r[3] = p.r[18].wrapping_sub(p.r[17]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[4] = p.r32(p.r[6].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                p.r[3] = ((p.r[5] as i32) >> 12) as u32;
                p.r[3] = p.r[19].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                                p.r[2] = if (p.r[2] as i32) < -3999 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x4;
                p.pc = if b_taken { 0x80118A80 } else { 0x801187CC };
                if b_taken { return; }
            }
            0x801187CC => {
                p.cycles += 3;
                p.w32(p.r[6].wrapping_add(0x00000038), p.r[2]);
                p.pc = 0x80118A80;
                return;
            }
            0x801187D8 => {
                p.cycles += 15;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[3] = p.r32(p.r[4].wrapping_add(0x0000006C));
                p.r[2] = 0u32 | 0x2E00;
                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000006C));
                                p.w16(p.r[2].wrapping_add(0x000000A4), 0u32 as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                                p.r[2] = if (p.r[2] as i32) < -799 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x5;
                p.pc = if b_taken { 0x80118A80 } else { 0x80118814 };
                if b_taken { return; }
            }
            0x80118814 => {
                p.cycles += 3;
                p.w32(p.r[4].wrapping_add(0x00000038), p.r[2]);
                p.pc = 0x80118A80;
                return;
            }
            0x80118820 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000006C));
                                p.r[3] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                p.r[18] = p.r[3].wrapping_add(0xFFFFDEE0);
                p.r[19] = p.r[2].wrapping_add(0x00000320);
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x8011884C;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80140E04;
                return;
            }
            0x8011884C => {
                p.cycles += 9;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[3] = p.r32(p.r[3].wrapping_add(0x0000006C));
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[2] = p.r[16].wrapping_add(0xFFFFFC00);
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[31] = 0x80118870;
                p.pc = 0x8013F260;
                return;
            }
            0x80118870 => {
                p.cycles += 9;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 5;
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[17] = ((p.r[3] as i32) >> 12) as u32;
                p.pc = if b_taken { 0x8011889C } else { 0x80118894 };
            }
            0x80118894 => {
                p.cycles += 2;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                p.r[17] = ((p.r[3] as i32) >> 12) as u32;
                p.pc = 0x8011889C;
            }
            0x8011889C => {
                p.cycles += 2;
                p.r[31] = 0x801188A4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8013F33C;
                return;
            }
            0x801188A4 => {
                p.cycles += 9;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[5] = p.r[3] << 5;
                let b_taken = (p.r[5] as i32) >= 0;
                p.pc = if b_taken { 0x801188CC } else { 0x801188C8 };
            }
            0x801188C8 => {
                p.cycles += 1;
                p.r[5] = p.r[5].wrapping_add(0x00000FFF);
                p.pc = 0x801188CC;
            }
            0x801188CC => {
                p.cycles += 22;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[4] = p.r32(p.r[6].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                p.r[3] = p.r[18].wrapping_sub(p.r[17]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[4] = p.r32(p.r[6].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                p.r[3] = ((p.r[5] as i32) >> 12) as u32;
                p.r[3] = p.r[19].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[2] = if (p.r[2] as i32) < 8480 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x6;
                p.pc = if b_taken { 0x80118A80 } else { 0x80118924 };
                if b_taken { return; }
            }
            0x80118924 => {
                p.cycles += 3;
                p.w32(p.r[6].wrapping_add(0x00000038), p.r[2]);
                p.pc = 0x80118A80;
                return;
            }
            0x80118930 => {
                p.cycles += 15;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[3] = p.r32(p.r[4].wrapping_add(0x0000006C));
                p.r[2] = 0u32 | 0x9C0;
                p.w32(p.r[3].wrapping_add(0x000000AC), p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x0000006C));
                p.r[2] = 0u32.wrapping_add(0xFFFFFC00);
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[2] = if (p.r[2] as i32) < -8480 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x7;
                p.pc = if b_taken { 0x80118A80 } else { 0x8011896C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011896c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011896C => {
                p.cycles += 3;
                p.w32(p.r[4].wrapping_add(0x00000038), p.r[2]);
                p.pc = 0x80118A80;
            }
            0x80118978 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000006C));
                                p.r[3] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                p.r[18] = p.r[3].wrapping_add(0x00002120);
                p.r[19] = p.r[2].wrapping_add(0x00000320);
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x801189A4;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80140E04;
                return;
            }
            0x801189A4 => {
                p.cycles += 9;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[3] = p.r32(p.r[3].wrapping_add(0x0000006C));
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[2] = p.r[16].wrapping_add(0xFFFFFC00);
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[31] = 0x801189C8;
                p.pc = 0x8013F260;
                return;
            }
            0x801189C8 => {
                p.cycles += 9;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 5;
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[17] = ((p.r[3] as i32) >> 12) as u32;
                p.pc = if b_taken { 0x801189F4 } else { 0x801189EC };
            }
            0x801189EC => {
                p.cycles += 2;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                p.r[17] = ((p.r[3] as i32) >> 12) as u32;
                p.pc = 0x801189F4;
            }
            0x801189F4 => {
                p.cycles += 2;
                p.r[31] = 0x801189FC;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8013F33C;
                return;
            }
            0x801189FC => {
                p.cycles += 9;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[5] = p.r[3] << 5;
                let b_taken = (p.r[5] as i32) >= 0;
                p.pc = if b_taken { 0x80118A24 } else { 0x80118A20 };
            }
            0x80118A20 => {
                p.cycles += 1;
                p.r[5] = p.r[5].wrapping_add(0x00000FFF);
                p.pc = 0x80118A24;
            }
            0x80118A24 => {
                p.cycles += 22;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[4] = p.r32(p.r[6].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                p.r[3] = p.r[18].wrapping_sub(p.r[17]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[4] = p.r32(p.r[6].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                p.r[3] = ((p.r[5] as i32) >> 12) as u32;
                p.r[3] = p.r[19].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x0000006C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                                p.r[2] = if (p.r[2] as i32) < -800 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80118A80 } else { 0x80118A7C };
            }
            0x80118A7C => {
                p.cycles += 1;
                p.w32(p.r[6].wrapping_add(0x00000038), 0u32);
                p.pc = 0x80118A80;
            }
            0x80118A80 => {
                p.cycles += 2;
                p.r[31] = 0x80118A88;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x80118BBC;
                return;
            }
            0x80118A88 => {
                p.cycles += 29;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000006C));
                                p.r[2] = p.r16(p.r[2].wrapping_add(0x000000A4)) as u32;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x0000006C));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[20]);
                p.w32(p.r[4].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[5] = p.r32(p.r[4].wrapping_add(0x0000006C));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x00000060), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[5] = p.r32(p.r[4].wrapping_add(0x0000006C));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x00000064), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x00000068), p.r[2]);
                p.r[5] = p.r32(p.r[4].wrapping_add(0x0000006C));
                p.r[4] = 0u32 | 0x1FB;
                p.r[31] = 0x80118AFC;
                p.r[5] = p.r[5].wrapping_add(0x000000A8);
                p.pc = 0x80128148;
                return;
            }
            0x80118AFC => {
                p.cycles += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[29] = p.r[29].wrapping_add(0x00000048);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80118B20 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[31] = 0x80118B3C;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = 0x8011CEDC;
                return;
            }
            0x80118B3C => {
                p.cycles += 3;
                p.r[17] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[17] as i32) <= 0;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80118B9C } else { 0x80118B48 };
                if b_taken { return; }
            }
            0x80118B48 => {
                p.cycles += 2;
                p.r[31] = 0x80118B50;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x80118B50 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x000000C8)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[3].wrapping_add(0xFFFFFFFC);
                p.r[2] = if p.r[2] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3].wrapping_add(0xFFFFFFF2);
                p.pc = if b_taken { 0x80118B88 } else { 0x80118B70 };
            }
            0x80118B70 => {
                p.cycles += 3;
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3].wrapping_add(0xFFFFFFEF);
                p.pc = if b_taken { 0x80118B88 } else { 0x80118B7C };
            }
            0x80118B7C => {
                p.cycles += 3;
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80118B8C } else { 0x80118B88 };
                if b_taken { return; }
            }
            0x80118B88 => {
                p.cycles += 1;
                p.r[18] = 0u32 | 0x1;
                p.pc = 0x80118B8C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80118b8c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80118B8C => {
                p.cycles += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[17] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80118B48 } else { 0x80118B9C };
                if b_taken { return; }
            }
            0x80118B9C => {
                p.cycles += 8;
                p.r[2] = p.r[18].wrapping_add(0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80118BBC => {
                p.cycles += 45;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005B0));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF90);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[23]);
                p.r[23] = p.r[4].wrapping_add(0u32);
                p.r[2] = p.r[23] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[20]);
                p.r[20] = p.r[2] << 3;
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[16]);
                p.r[3] = p.r[20].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000034));
                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000034));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.w32(p.r[3].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000034));
                p.w32(p.r[3].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B0));
                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000034));
                p.w32(p.r[3].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000034));
                p.w32(p.r[3].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000034));
                p.w32(p.r[3].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B0));
                                p.w32(p.r[3].wrapping_add(0x00000024), p.r[2]);
                p.r[2] = 0u32 | 0xC0;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000034));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = p.r[29].wrapping_add(0x00000020);
                p.r[31] = 0x80118C70;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.pc = 0x80154118;
                return;
            }
            0x80118C70 => {
                p.cycles += 34;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005B0));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[3] = p.r[20].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w32(p.r[3].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000014));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w32(p.r[3].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000018));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w32(p.r[3].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x0000001C));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w32(p.r[3].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000020));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w32(p.r[3].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000024));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[4] = p.r[3].wrapping_add(0x00000010);
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                p.w32(p.r[3].wrapping_add(0x00000024), p.r[2]);
                p.r[31] = 0x80118CF8;
                p.pc = 0x800EF340;
                return;
            }
            0x80118CF8 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000005B0));
                p.r[18] = p.r[2].wrapping_add(0u32);
                p.r[4] = p.r[4].wrapping_add(p.r[20]);
                p.r[31] = 0x80118D0C;
                p.r[4] = p.r[4].wrapping_add(0x0000001C);
                p.pc = 0x800EF340;
                return;
            }
            0x80118D0C => {
                p.cycles += 21;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000005B0));
                p.r[22] = p.r[2].wrapping_add(0u32);
                p.r[16] = p.r[22].wrapping_sub(p.r[18]);
                p.r[2] = p.r[18].wrapping_add(p.r[22]);
                p.op_mult(p.r[16], p.r[16]);
                p.r[4] = p.r[20].wrapping_add(p.r[4]);
                p.r[5] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w32(p.r[5].wrapping_add(0x000000B0), p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[4] = 0x00020000;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000B0));
                p.r[4] = p.r[4] | 0x4000;
                p.r[8] = p.lo;
                p.r[4] = p.r[4].wrapping_sub(p.r[8]);
                p.r[2] = p.r[2].wrapping_add(0x00000030);
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[31] = 0x80118D60;
                p.pc = 0x8013FC44;
                return;
            }
            0x80118D60 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80118D6C;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80140E04;
                return;
            }
            0x80118D6C => {
                p.cycles += 13;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[3] = p.r[20].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000034));
                                p.w16(p.r[4].wrapping_add(0x000000A0), p.r[2] as u16);
                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000034));
                p.r[5] = p.r32(p.r[3].wrapping_add(0x00000034));
                p.r[19] = 0u32.wrapping_add(0u32);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r[4].wrapping_add(0x000000A0);
                p.r[31] = 0x80118DA0;
                p.r[5] = p.r[5].wrapping_add(0x00000080);
                p.pc = 0x801409D4;
                return;
            }
            0x80118DA0 => {
                p.cycles += 2;
                p.r[31] = 0x80118DA8;
                p.pc = 0x8011CEDC;
                return;
            }
            0x80118DA8 => {
                p.cycles += 3;
                p.r[21] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[21] as i32) <= 0;
                p.pc = if b_taken { 0x80118ECC } else { 0x80118DB4 };
                if b_taken { return; }
            }
            0x80118DB4 => {
                p.cycles += 2;
                p.r[31] = 0x80118DBC;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x80118DBC => {
                p.cycles += 12;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[7] = p.r[20].wrapping_add(p.r[3]);
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000034));
                p.r[6] = p.r32(p.r[2].wrapping_add(0x000006FC));
                p.r[3] = p.r32(p.r[5].wrapping_add(0x000000A8));
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000700));
                p.r[2] = p.r32(p.r[5].wrapping_add(0x000000AC));
                p.r[16] = p.r[6].wrapping_sub(p.r[3]);
                p.r[3] = p.r[4].wrapping_sub(p.r[2]);
                let b_taken = (p.r[16] as i32) >= 0;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x80118DF0 } else { 0x80118DEC };
            }
            0x80118DEC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80118DF0;
            }
            0x80118DF0 => {
                p.cycles += 2;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x80118DFC } else { 0x80118DF8 };
            }
            0x80118DF8 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x80118DFC;
            }
            0x80118DFC => {
                p.cycles += 4;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = if (p.r[2] as i32) < 800 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFF98);
                p.pc = if b_taken { 0x80118EB4 } else { 0x80118E0C };
                if b_taken { return; }
            }
            0x80118E0C => {
                p.cycles += 9;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFFF10);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[4] = p.r32(p.r[7].wrapping_add(0x00000034));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = p.r[29].wrapping_add(0x00000020);
                p.r[31] = 0x80118E30;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.pc = 0x80154118;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

