// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8012F4C4 {
        if v_pc >= 0x8012E804 && v_pc <= 0x8012E9E8 { f_8012e804(p); return; }
        if v_pc >= 0x8012EA04 && v_pc <= 0x8012EB2C { f_8012ea04(p); return; }
        if v_pc >= 0x8012EB40 && v_pc <= 0x8012ED20 { f_8012eb40(p); return; }
        if v_pc >= 0x8012ED40 && v_pc <= 0x8012EEDC { f_8012ed40(p); return; }
        if v_pc >= 0x8012EEF4 && v_pc <= 0x8012F0F4 { f_8012eef4(p); return; }
        if v_pc >= 0x8012F110 && v_pc <= 0x8012F2F4 { f_8012f110(p); return; }
        if v_pc >= 0x8012F2FC && v_pc <= 0x8012F3C4 { f_8012f2fc(p); return; }
        if v_pc >= 0x8012F3CC && v_pc <= 0x8012F4BC { f_8012f3cc(p); return; }
    } else {
        if v_pc >= 0x8012F4C4 && v_pc <= 0x8012F58C { f_8012f4c4(p); return; }
        if v_pc >= 0x8012F5A4 && v_pc <= 0x8012F750 { f_8012f5a4(p); return; }
        if v_pc >= 0x8012F768 && v_pc <= 0x8012F954 { f_8012f768(p); return; }
        if v_pc >= 0x8012F96C && v_pc <= 0x8012FB54 { f_8012f96c(p); return; }
        if v_pc >= 0x8012FB70 && v_pc <= 0x8012FC88 { f_8012fb70(p); return; }
        if v_pc >= 0x8012FC90 && v_pc <= 0x8012FE24 { f_8012fc90(p); return; }
        if v_pc >= 0x8012FE44 && v_pc <= 0x8012FFF4 { f_8012fe44(p); return; }
        if v_pc >= 0x80130018 && v_pc <= 0x8013023C { f_80130018(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_8012e804(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012E804 => {
                p.cycles += 2;
                p.r[31] = 0x8012E80C;
                p.pc = 0x800D34E8;
                return;
            }
            0x8012E80C => {
                p.cycles += 6;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000E24));
                                p.r[2] = if (p.r[3] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012E828 } else { 0x8012E824 };
            }
            0x8012E824 => {
                p.cycles += 1;
                p.r[4] = p.r[3].wrapping_add(0u32);
                p.pc = 0x8012E828;
            }
            0x8012E828 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000E28));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E18), p.r[4]);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[16] as i32) < (p.r[6] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8012E84C } else { 0x8012E848 };
            }
            0x8012E848 => {
                p.cycles += 1;
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8012E84C;
            }
            0x8012E84C => {
                p.cycles += 9;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000BCC));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000018)) as u32;
                p.r[5] = 0u32 | 0xB;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E18), p.r[6]);
                p.pc = 0x8012E870;
            }
            0x8012E870 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000001C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012E884;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x8012E884 => {
                p.cycles += 11;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000E28));
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000E24));
                                p.r[4] = ((p.r[3] as i32) >> 31) as u32;
                p.r[3] = p.r[3] & p.r[4];
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E0C), p.r[3]);
                let b_taken = (p.r[2] as i32) > 0;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012E8B4 } else { 0x8012E8B0 };
            }
            0x8012E8B0 => {
                p.cycles += 1;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8012E8B4;
            }
            0x8012E8B4 => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E0C), p.r[5]);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[31] = 0x8012E8D0;
                p.r[6] = p.r[5].wrapping_add(0u32);
                p.pc = 0x80145F8C;
                return;
            }
            0x8012E8D0 => {
                p.cycles += 14;
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000037C));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000378));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000374));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000370));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000036C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000368));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000364));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000360));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000035C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000358));
                p.r[29] = p.r[29].wrapping_add(0x00000380);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012E908 => {
                p.cycles += 21;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFA78);
                p.w32(p.r[29].wrapping_add(0x00000580), p.r[30]);
                p.r[30] = 0x80160000;
                p.r[30] = p.r[30].wrapping_add(0x0000303C);
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0x80130000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFDF84);
                p.r[6] = p.r[5].wrapping_add(0u32);
                p.r[7] = 0x80130000;
                p.r[7] = p.r[7].wrapping_add(0xFFFFDE3C);
                p.w32(p.r[29].wrapping_add(0x00000584), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000057C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000578), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000574), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000570), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000056C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000568), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000564), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000560), p.r[16]);
                p.r[31] = 0x8012E95C;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x801222F0;
                return;
            }
            0x8012E95C => {
                p.cycles += 8;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0xFFFFFB50);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.r[31] = 0x8012E97C;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.pc = 0x80137F34;
                return;
            }
            0x8012E97C => {
                p.cycles += 6;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFFDEC);
                p.r[6] = 0x80040000;
                p.r[31] = 0x8012E994;
                p.r[6] = p.r[6] | 0x8270;
                p.pc = 0x80121FA8;
                return;
            }
            0x8012E994 => {
                p.cycles += 7;
                p.r[21] = p.r[29].wrapping_add(0x00000050);
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2329;
                p.r[7] = 0x80130000;
                p.r[7] = p.r[7].wrapping_add(0x000007EC);
                p.r[31] = 0x8012E9B0;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80137F60;
                return;
            }
            0x8012E9B0 => {
                p.cycles += 5;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0xFFFFF908);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012E9C4;
                p.r[7] = 0u32 | 0x168;
                p.pc = 0x80123E1C;
                return;
            }
            0x8012E9C4 => {
                p.cycles += 3;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[31] = 0x8012E9D0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E74;
                return;
            }
            0x8012E9D0 => {
                p.cycles += 3;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[31] = 0x8012E9DC;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E5C;
                return;
            }
            0x8012E9DC => {
                p.cycles += 3;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[31] = 0x8012E9E8;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E3C;
                return;
            }
            0x8012E9E8 => {
                p.cycles += 7;
                p.r[22] = p.r[29].wrapping_add(0x00000088);
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x232A;
                p.r[7] = 0x80130000;
                p.r[7] = p.r[7].wrapping_add(0xFFFFFD30);
                p.r[31] = 0x8012EA04;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80137F60;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012ea04(p: &mut Psx) {
    match p.pc {
            0x8012EA04 => {
                p.cycles += 5;
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0xFFFFFDB8);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012EA18;
                p.r[7] = 0u32 | 0xB0;
                p.pc = 0x80123E1C;
                return;
            }
            0x8012EA18 => {
                p.cycles += 3;
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.r[31] = 0x8012EA24;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E74;
                return;
            }
            0x8012EA24 => {
                p.cycles += 3;
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.r[31] = 0x8012EA30;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E5C;
                return;
            }
            0x8012EA30 => {
                p.cycles += 3;
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.r[31] = 0x8012EA3C;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E3C;
                return;
            }
            0x8012EA3C => {
                p.cycles += 7;
                p.r[23] = p.r[29].wrapping_add(0x000000C0);
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x232B;
                p.r[7] = 0x80130000;
                p.r[7] = p.r[7].wrapping_add(0x000034C0);
                p.r[31] = 0x8012EA58;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80137F60;
                return;
            }
            0x8012EA58 => {
                p.cycles += 5;
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0xFFFFF908);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012EA6C;
                p.r[7] = 0u32.wrapping_add(0xFFFFFFF8);
                p.pc = 0x80123E1C;
                return;
            }
            0x8012EA6C => {
                p.cycles += 3;
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.r[31] = 0x8012EA78;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E74;
                return;
            }
            0x8012EA78 => {
                p.cycles += 3;
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.r[31] = 0x8012EA84;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E5C;
                return;
            }
            0x8012EA84 => {
                p.cycles += 3;
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.r[31] = 0x8012EA90;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E3C;
                return;
            }
            0x8012EA90 => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x000000F8);
                p.w32(p.r[29].wrapping_add(0x000004D0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000004D0));
                p.r[5] = 0u32 | 0x233C;
                p.r[31] = 0x8012EAA8;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x8012D080;
                return;
            }
            0x8012EAA8 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000004D0));
                p.r[5] = 0u32.wrapping_add(0xFFFFFF60);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012EABC;
                p.r[7] = 0u32.wrapping_add(0xFFFFFFF8);
                p.pc = 0x80123E1C;
                return;
            }
            0x8012EABC => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000004D0));
                p.r[31] = 0x8012EAC8;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E74;
                return;
            }
            0x8012EAC8 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000004D0));
                p.r[31] = 0x8012EAD4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E5C;
                return;
            }
            0x8012EAD4 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000004D0));
                p.r[31] = 0x8012EAE0;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E3C;
                return;
            }
            0x8012EAE0 => {
                p.cycles += 5;
                p.r[17] = p.r[29].wrapping_add(0x00000228);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2334;
                p.r[31] = 0x8012EAF4;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E98;
                return;
            }
            0x8012EAF4 => {
                p.cycles += 5;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0xFFFFFF60);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012EB08;
                p.r[7] = 0u32.wrapping_add(0xFFFFFFF8);
                p.pc = 0x80123E1C;
                return;
            }
            0x8012EB08 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8012EB14;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E74;
                return;
            }
            0x8012EB14 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8012EB20;
                p.r[5] = 0u32 | 0xA;
                p.pc = 0x80123E5C;
                return;
            }
            0x8012EB20 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8012EB2C;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E3C;
                return;
            }
            0x8012EB2C => {
                p.cycles += 5;
                p.r[18] = p.r[29].wrapping_add(0x00000260);
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2335;
                p.r[31] = 0x8012EB40;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80123E98;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_8012eb40(p: &mut Psx) {
    match p.pc {
            0x8012EB40 => {
                p.cycles += 5;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0xFFFFFF60);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012EB54;
                p.r[7] = 0u32.wrapping_add(0xFFFFFFF8);
                p.pc = 0x80123E1C;
                return;
            }
            0x8012EB54 => {
                p.cycles += 3;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x8012EB60;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E74;
                return;
            }
            0x8012EB60 => {
                p.cycles += 3;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x8012EB6C;
                p.r[5] = 0u32 | 0x14;
                p.pc = 0x80123E5C;
                return;
            }
            0x8012EB6C => {
                p.cycles += 3;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x8012EB78;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E3C;
                return;
            }
            0x8012EB78 => {
                p.cycles += 5;
                p.r[8] = p.r[29].wrapping_add(0x00000298);
                p.w32(p.r[29].wrapping_add(0x000004D8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000004D8));
                p.r[31] = 0x8012EB8C;
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80137B8C;
                return;
            }
            0x8012EB8C => {
                p.cycles += 5;
                p.r[8] = p.r[29].wrapping_add(0x000002A8);
                p.w32(p.r[29].wrapping_add(0x000004E0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000004E0));
                p.r[31] = 0x8012EBA0;
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80137B34;
                return;
            }
            0x8012EBA0 => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x000002B8);
                p.w32(p.r[29].wrapping_add(0x000004E8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000004E8));
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x8012EBB8;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80137AD8;
                return;
            }
            0x8012EBB8 => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x000002D0);
                p.w32(p.r[29].wrapping_add(0x000004F0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000004F0));
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x8012EBD0;
                p.r[6] = 0u32 | 0x2;
                p.pc = 0x80137AD8;
                return;
            }
            0x8012EBD0 => {
                p.cycles += 6;
                p.r[20] = p.r[29].wrapping_add(0x000002E8);
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012EBE8;
                p.r[7] = 0u32 | 0x7D0;
                p.pc = 0x80123828;
                return;
            }
            0x8012EBE8 => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x00000300);
                p.w32(p.r[29].wrapping_add(0x000004F8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000004F8));
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x8012EC00;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123870;
                return;
            }
            0x8012EC00 => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x00000318);
                p.w32(p.r[29].wrapping_add(0x00000500), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000500));
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x8012EC18;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80123870;
                return;
            }
            0x8012EC18 => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x00000330);
                p.w32(p.r[29].wrapping_add(0x00000508), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000508));
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x8012EC30;
                p.r[6] = 0u32 | 0x2;
                p.pc = 0x80123870;
                return;
            }
            0x8012EC30 => {
                p.cycles += 10;
                p.r[8] = p.r[29].wrapping_add(0x00000348);
                p.w32(p.r[29].wrapping_add(0x00000510), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000510));
                p.r[5] = p.r[21].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x28;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[16] = 0u32 | 0xF;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x8012EC58;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A20;
                return;
            }
            0x8012EC58 => {
                p.cycles += 9;
                p.r[8] = p.r[29].wrapping_add(0x00000368);
                p.w32(p.r[29].wrapping_add(0x00000518), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000518));
                p.r[5] = p.r[22].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0xFFFFFFD8);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x8012EC7C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A20;
                return;
            }
            0x8012EC7C => {
                p.cycles += 9;
                p.r[8] = p.r[29].wrapping_add(0x00000388);
                p.w32(p.r[29].wrapping_add(0x00000520), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000520));
                p.r[5] = p.r[23].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x28;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x8012ECA0;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A20;
                return;
            }
            0x8012ECA0 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x000003A8);
                p.w32(p.r[29].wrapping_add(0x00000528), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000528));
                p.r[5] = p.r[21].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x8012ECC0;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x8012ECC0 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x000003C8);
                p.w32(p.r[29].wrapping_add(0x00000530), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000530));
                p.r[5] = p.r[21].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x8012ECE0;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x8012ECE0 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x000003E8);
                p.w32(p.r[29].wrapping_add(0x00000538), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000538));
                p.r[5] = p.r[22].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x8012ED00;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x8012ED00 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000408);
                p.w32(p.r[29].wrapping_add(0x00000540), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000540));
                p.r[5] = p.r[22].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x8012ED20;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x8012ED20 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000428);
                p.w32(p.r[29].wrapping_add(0x00000548), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000548));
                p.r[5] = p.r[23].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x8012ED40;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_8012ed40(p: &mut Psx) {
    match p.pc {
            0x8012ED40 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000448);
                p.w32(p.r[29].wrapping_add(0x00000550), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000550));
                p.r[5] = p.r[23].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x8012ED60;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x8012ED60 => {
                p.cycles += 8;
                p.r[19] = p.r[29].wrapping_add(0x00000468);
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00000BC8));
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1C;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012ED80;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80137DE8;
                return;
            }
            0x8012ED80 => {
                p.cycles += 8;
                p.r[16] = p.r[29].wrapping_add(0x00000488);
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00000BC8));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1D;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012EDA0;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80137DE8;
                return;
            }
            0x8012EDA0 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x000004A8);
                p.w32(p.r[29].wrapping_add(0x00000558), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000558));
                p.r[6] = p.r32(p.r[29].wrapping_add(0x000004D0));
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.r[7] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8012EDC0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[19]);
                p.pc = 0x8012D37C;
                return;
            }
            0x8012EDC0 => {
                p.cycles += 3;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x8012EDCC;
                p.r[5] = p.r[29].wrapping_add(0x00000020);
                p.pc = 0x80137E50;
                return;
            }
            0x8012EDCC => {
                p.cycles += 3;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x8012EDD8;
                p.r[5] = p.r[21].wrapping_add(0u32);
                p.pc = 0x80122534;
                return;
            }
            0x8012EDD8 => {
                p.cycles += 3;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x8012EDE4;
                p.r[5] = p.r[22].wrapping_add(0u32);
                p.pc = 0x80122534;
                return;
            }
            0x8012EDE4 => {
                p.cycles += 3;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x8012EDF0;
                p.r[5] = p.r[23].wrapping_add(0u32);
                p.pc = 0x80122534;
                return;
            }
            0x8012EDF0 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x000004D0));
                p.r[31] = 0x8012EDFC;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = 0x801224F4;
                return;
            }
            0x8012EDFC => {
                p.cycles += 3;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x8012EE08;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801224F4;
                return;
            }
            0x8012EE08 => {
                p.cycles += 3;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x8012EE14;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = 0x801224F4;
                return;
            }
            0x8012EE14 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x7;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012EE2C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[19]);
                p.pc = 0x80122574;
                return;
            }
            0x8012EE2C => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x8;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012EE44;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[19]);
                p.pc = 0x80122574;
                return;
            }
            0x8012EE44 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x3;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012EE5C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574;
                return;
            }
            0x8012EE5C => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x3;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x8012EE74;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[20]);
                p.pc = 0x80122574;
                return;
            }
            0x8012EE74 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000004F8));
                p.r[5] = 0u32 | 0x3;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012EE90;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x8012EE90 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xE;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012EEA8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574;
                return;
            }
            0x8012EEA8 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xE;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x8012EEC0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[20]);
                p.pc = 0x80122574;
                return;
            }
            0x8012EEC0 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000004F8));
                p.r[5] = 0u32 | 0xE;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012EEDC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x8012EEDC => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xF;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012EEF4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_8012eef4(p: &mut Psx) {
    match p.pc {
            0x8012EEF4 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xF;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x8012EF0C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[20]);
                p.pc = 0x80122574;
                return;
            }
            0x8012EF0C => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000500));
                p.r[5] = 0u32 | 0xF;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012EF28;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x8012EF28 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x10;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012EF40;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574;
                return;
            }
            0x8012EF40 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x10;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x8012EF58;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[20]);
                p.pc = 0x80122574;
                return;
            }
            0x8012EF58 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000508));
                p.r[5] = 0u32 | 0x10;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012EF74;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x8012EF74 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000510));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012EF90;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x8012EF90 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000518));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012EFAC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x8012EFAC => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000520));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012EFC8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x8012EFC8 => {
                p.cycles += 6;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000510));
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012EFE0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[19]);
                p.pc = 0x80122574;
                return;
            }
            0x8012EFE0 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000510));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000528));
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012EFFC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x8012EFFC => {
                p.cycles += 6;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000510));
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012F014;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[20]);
                p.pc = 0x80122574;
                return;
            }
            0x8012F014 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000004F0));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[21].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012F030;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x8012F030 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000530));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[21].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012F04C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x8012F04C => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000548));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[21].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012F068;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x8012F068 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000004D8));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[21].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012F084;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x8012F084 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000530));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[21].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012F0A0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x8012F0A0 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000538));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[21].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012F0BC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x8012F0BC => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000004E0));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[22].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012F0D8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x8012F0D8 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000540));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[22].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012F0F4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x8012F0F4 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000528));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[22].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012F110;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_8012f110(p: &mut Psx) {
    match p.pc {
            0x8012F110 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000004D8));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[22].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012F12C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x8012F12C => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000540));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[22].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012F148;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x8012F148 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000548));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[22].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012F164;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x8012F164 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000004E0));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[23].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012F180;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x8012F180 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000550));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[23].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012F19C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x8012F19C => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000538));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[23].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012F1B8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x8012F1B8 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000004E8));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[23].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012F1D4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x8012F1D4 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000550));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[23].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012F1F0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x8012F1F0 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000528));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[23].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012F20C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x8012F20C => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xA;
                p.r[6] = p.r[23].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012F224;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[19]);
                p.pc = 0x80122574;
                return;
            }
            0x8012F224 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000550));
                p.r[5] = 0u32 | 0xA;
                p.r[6] = p.r[23].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012F240;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x8012F240 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xA;
                p.r[6] = p.r[23].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x8012F258;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[20]);
                p.pc = 0x80122574;
                return;
            }
            0x8012F258 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000558));
                p.r[5] = 0u32 | 0xA;
                p.r[6] = p.r[23].wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012F274;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x8012F274 => {
                p.cycles += 6;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000558));
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012F28C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[19]);
                p.pc = 0x80122574;
                return;
            }
            0x8012F28C => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000558));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000548));
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012F2A8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x8012F2A8 => {
                p.cycles += 6;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000558));
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012F2C0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[20]);
                p.pc = 0x80122574;
                return;
            }
            0x8012F2C0 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000500));
                p.r[5] = 0u32 | 0x2;
                p.r[6] = p.r[20].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012F2DC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x8012F2DC => {
                p.cycles += 4;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFFE00);
                p.r[31] = 0x8012F2EC;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80122750;
                return;
            }
            0x8012F2EC => {
                p.cycles += 2;
                p.r[31] = 0x8012F2F4;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.pc = 0x80121FE8;
                return;
            }
            0x8012F2F4 => {
                p.cycles += 2;
                p.r[31] = 0x8012F2FC;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80122B34;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_8012f2fc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012F2FC => {
                p.cycles += 3;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x8012F308;
                p.r[18] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80137F1C;
                return;
            }
            0x8012F308 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012F5C4 } else { 0x8012F310 };
                if b_taken { return; }
            }
            0x8012F310 => {
                p.cycles += 5;
                p.r[17] = 0x80160000;
                p.r[17] = p.r[17].wrapping_add(0x0000475C);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8012F324;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80137930;
                return;
            }
            0x8012F324 => {
                p.cycles += 2;
                p.r[31] = 0x8012F32C;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801378B4;
                return;
            }
            0x8012F32C => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8012F338;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80137900;
                return;
            }
            0x8012F338 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8012F344;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801378E8;
                return;
            }
            0x8012F344 => {
                p.cycles += 2;
                p.r[31] = 0x8012F34C;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80137864;
                return;
            }
            0x8012F34C => {
                p.cycles += 2;
                p.r[31] = 0x8012F354;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80137E5C;
                return;
            }
            0x8012F354 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[21];
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012F3B4 } else { 0x8012F35C };
            }
            0x8012F35C => {
                p.cycles += 2;
                p.r[31] = 0x8012F364;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80137948;
                return;
            }
            0x8012F364 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8012F370;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80137814;
                return;
            }
            0x8012F370 => {
                p.cycles += 2;
                p.r[31] = 0x8012F378;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80137808;
                return;
            }
            0x8012F378 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8012F384;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8012AFE8;
                return;
            }
            0x8012F384 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8012F390;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80137924;
                return;
            }
            0x8012F390 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8012F39C;
                p.r[5] = p.r[16].wrapping_sub(p.r[2]);
                p.pc = 0x80137918;
                return;
            }
            0x8012F39C => {
                p.cycles += 4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012F3AC;
                p.r[6] = 0u32 | 0x3;
                p.pc = 0x80137820;
                return;
            }
            0x8012F3AC => {
                p.cycles += 2;
                p.r[2] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8012F5C4;
                return;
            }
            0x8012F3B4 => {
                p.cycles += 2;
                p.r[31] = 0x8012F3BC;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80137E5C;
                return;
            }
            0x8012F3BC => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[22];
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012F3E4 } else { 0x8012F3C4 };
                if b_taken { return; }
            }
            0x8012F3C4 => {
                p.cycles += 2;
                p.r[31] = 0x8012F3CC;
                p.r[5] = 0u32 | 0x3;
                p.pc = 0x80137948;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012f3cc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012F3CC => {
                p.cycles += 4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012F3DC;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80137820;
                return;
            }
            0x8012F3DC => {
                p.cycles += 2;
                p.r[2] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8012F5C4;
                return;
            }
            0x8012F3E4 => {
                p.cycles += 2;
                p.r[31] = 0x8012F3EC;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80137E5C;
                return;
            }
            0x8012F3EC => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[23];
                p.r[2] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012F5C4 } else { 0x8012F3F4 };
                if b_taken { return; }
            }
            0x8012F3F4 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000004D0));
                p.r[31] = 0x8012F400;
                p.pc = 0x80137690;
                return;
            }
            0x8012F400 => {
                p.cycles += 4;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x5;
                p.r[31] = 0x8012F410;
                p.r[6] = 0u32 | 0xA;
                p.pc = 0x8012CF94;
                return;
            }
            0x8012F410 => {
                p.cycles += 7;
                p.r[3] = p.r[29].wrapping_add(0x000004CD);
                p.r[4] = p.r[2] & 0xFFFF;
                p.r[5] = p.r[29].wrapping_add(0x000004C8);
                p.r[6] = p.r[29].wrapping_add(0x000004CA);
                p.r[7] = p.r[29].wrapping_add(0x000004CC);
                p.r[31] = 0x8012F42C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x8012CE7C;
                return;
            }
            0x8012F42C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[16] = 0u32 | 0x8;
                p.pc = if b_taken { 0x8012F568 } else { 0x8012F434 };
                if b_taken { return; }
            }
            0x8012F434 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[29].wrapping_add(0x000004C8)) as u32;
                                let b_taken = p.r[2] != p.r[16];
                p.pc = if b_taken { 0x8012F450 } else { 0x8012F444 };
            }
            0x8012F444 => {
                p.cycles += 3;
                p.r[5] = p.r8(p.r[29].wrapping_add(0x000004CC)) as u32;
                p.r[31] = 0x8012F450;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801377FC;
                return;
            }
            0x8012F450 => {
                p.cycles += 3;
                p.r[5] = p.r16(p.r[29].wrapping_add(0x000004C8)) as u32;
                p.r[31] = 0x8012F45C;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80137814;
                return;
            }
            0x8012F45C => {
                p.cycles += 4;
                p.r[6] = p.r16(p.r[29].wrapping_add(0x000004CA)) as u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8012F46C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801378A4;
                return;
            }
            0x8012F46C => {
                p.cycles += 2;
                p.r[31] = 0x8012F474;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80137808;
                return;
            }
            0x8012F474 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[16];
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8012F494 } else { 0x8012F47C };
            }
            0x8012F47C => {
                p.cycles += 4;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x000004CC)) as u32;
                                let b_taken = p.r[3] != p.r[2];
                p.r[5] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8012F494 } else { 0x8012F48C };
            }
            0x8012F48C => {
                p.cycles += 2;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8012F4C4;
                return;
            }
            0x8012F494 => {
                p.cycles += 4;
                p.r[16] = 0x80160000;
                p.r[16] = p.r[16].wrapping_add(0x0000475C);
                p.r[31] = 0x8012F4A4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80137808;
                return;
            }
            0x8012F4A4 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8012F4B0;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8012AFE8;
                return;
            }
            0x8012F4B0 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8012F4BC;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80137924;
                return;
            }
            0x8012F4BC => {
                p.cycles += 2;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[17].wrapping_sub(p.r[2]);
                p.pc = 0x8012F4C4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012f4c4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012F4C4 => {
                p.cycles += 2;
                p.r[31] = 0x8012F4CC;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = 0x80137918;
                return;
            }
            0x8012F4CC => {
                p.cycles += 6;
                p.r[17] = 0x80160000;
                p.r[17] = p.r[17].wrapping_add(0x0000475C);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012F4E4;
                p.r[6] = 0u32 | 0x3;
                p.pc = 0x80137820;
                return;
            }
            0x8012F4E4 => {
                p.cycles += 2;
                p.r[31] = 0x8012F4EC;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80137808;
                return;
            }
            0x8012F4EC => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8012F508 } else { 0x8012F4F8 };
            }
            0x8012F4F8 => {
                p.cycles += 2;
                p.r[31] = 0x8012F500;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801377D8;
                return;
            }
            0x8012F500 => {
                p.cycles += 2;
                p.r[2] = p.r[2] & 0xFF;
                p.r[16] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.pc = 0x8012F508;
            }
            0x8012F508 => {
                p.cycles += 2;
                let b_taken = p.r[16] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012F558 } else { 0x8012F510 };
            }
            0x8012F510 => {
                p.cycles += 2;
                p.r[31] = 0x8012F518;
                p.pc = 0x80121BAC;
                return;
            }
            0x8012F518 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012F524;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80121D38;
                return;
            }
            0x8012F524 => {
                p.cycles += 6;
                p.r[4] = 0u32 | 0x2;
                p.r[5] = 0u32 | 0x9F;
                p.r[7] = 0x800D0000;
                p.r[7] = p.r[7].wrapping_add(0xFFFFFE10);
                p.r[31] = 0x8012F53C;
                p.r[6] = 0u32 | 0x95;
                p.pc = 0x801136B8;
                return;
            }
            0x8012F53C => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x1E;
                p.r[31] = 0x8012F548;
                p.r[5] = 0u32 | 0x78;
                p.pc = 0x801290CC;
                return;
            }
            0x8012F548 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8012F554;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x801377E4;
                return;
            }
            0x8012F554 => {
                p.cycles += 1;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8012F558;
            }
            0x8012F558 => {
                p.cycles += 2;
                p.r[31] = 0x8012F560;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80137948;
                return;
            }
            0x8012F560 => {
                p.cycles += 2;
                p.r[2] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8012F5C4;
                return;
            }
            0x8012F568 => {
                p.cycles += 2;
                p.r[31] = 0x8012F570;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x801414CC;
                return;
            }
            0x8012F570 => {
                p.cycles += 2;
                p.r[31] = 0x8012F578;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014510C;
                return;
            }
            0x8012F578 => {
                p.cycles += 2;
                p.r[31] = 0x8012F580;
                p.pc = 0x80121BAC;
                return;
            }
            0x8012F580 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012F58C;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80121D38;
                return;
            }
            0x8012F58C => {
                p.cycles += 6;
                p.r[4] = 0u32 | 0x2;
                p.r[5] = 0u32 | 0x9F;
                p.r[7] = 0x800D0000;
                p.r[7] = p.r[7].wrapping_add(0xFFFFFE38);
                p.r[31] = 0x8012F5A4;
                p.r[6] = 0u32 | 0x95;
                p.pc = 0x801136B8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012f5a4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012F5A4 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x1E;
                p.r[31] = 0x8012F5B0;
                p.r[5] = 0u32 | 0x78;
                p.pc = 0x801290CC;
                return;
            }
            0x8012F5B0 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8012F5BC;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80137814;
                return;
            }
            0x8012F5BC => {
                p.cycles += 2;
                p.r[2] = 0x80130000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFE908);
                p.pc = 0x8012F5C4;
            }
            0x8012F5C4 => {
                p.cycles += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000584));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000580));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000057C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000578));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000574));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000570));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000056C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000568));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000564));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000560));
                p.r[29] = p.r[29].wrapping_add(0x00000588);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012F5F8 => {
                p.cycles += 21;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFD58);
                p.w32(p.r[29].wrapping_add(0x000002A0), p.r[30]);
                p.r[30] = 0x80160000;
                p.r[30] = p.r[30].wrapping_add(0x0000303C);
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0x80130000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFDF84);
                p.r[6] = p.r[5].wrapping_add(0u32);
                p.r[7] = 0x80130000;
                p.r[7] = p.r[7].wrapping_add(0xFFFFDE3C);
                p.w32(p.r[29].wrapping_add(0x000002A4), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000029C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000298), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000294), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000290), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000028C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000288), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000284), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000280), p.r[16]);
                p.r[31] = 0x8012F64C;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x801222F0;
                return;
            }
            0x8012F64C => {
                p.cycles += 8;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0xFFFFFB50);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.r[31] = 0x8012F66C;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.pc = 0x80137F34;
                return;
            }
            0x8012F66C => {
                p.cycles += 6;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFFE4C);
                p.r[6] = 0x80040000;
                p.r[31] = 0x8012F684;
                p.r[6] = p.r[6] | 0x8270;
                p.pc = 0x80121FA8;
                return;
            }
            0x8012F684 => {
                p.cycles += 7;
                p.r[23] = p.r[29].wrapping_add(0x00000050);
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2329;
                p.r[7] = 0x80130000;
                p.r[7] = p.r[7].wrapping_add(0xFFFFFD30);
                p.r[31] = 0x8012F6A0;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80137F60;
                return;
            }
            0x8012F6A0 => {
                p.cycles += 5;
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0xFFFFF908);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012F6B4;
                p.r[7] = 0u32 | 0x168;
                p.pc = 0x80123E1C;
                return;
            }
            0x8012F6B4 => {
                p.cycles += 3;
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.r[31] = 0x8012F6C0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E74;
                return;
            }
            0x8012F6C0 => {
                p.cycles += 3;
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.r[31] = 0x8012F6CC;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E5C;
                return;
            }
            0x8012F6CC => {
                p.cycles += 3;
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.r[31] = 0x8012F6D8;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E3C;
                return;
            }
            0x8012F6D8 => {
                p.cycles += 7;
                p.r[17] = p.r[29].wrapping_add(0x00000088);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x232A;
                p.r[7] = 0x80130000;
                p.r[7] = p.r[7].wrapping_add(0x000007EC);
                p.r[31] = 0x8012F6F4;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80137F60;
                return;
            }
            0x8012F6F4 => {
                p.cycles += 5;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0xFFFFFDB8);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012F708;
                p.r[7] = 0u32 | 0xB0;
                p.pc = 0x80123E1C;
                return;
            }
            0x8012F708 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8012F714;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E74;
                return;
            }
            0x8012F714 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8012F720;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E5C;
                return;
            }
            0x8012F720 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8012F72C;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E3C;
                return;
            }
            0x8012F72C => {
                p.cycles += 5;
                p.r[3] = p.r[29].wrapping_add(0x000000C0);
                p.w32(p.r[29].wrapping_add(0x00000240), p.r[3]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000240));
                p.r[31] = 0x8012F740;
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80137B8C;
                return;
            }
            0x8012F740 => {
                p.cycles += 4;
                p.r[22] = p.r[29].wrapping_add(0x000000D0);
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.r[31] = 0x8012F750;
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80137B34;
                return;
            }
            0x8012F750 => {
                p.cycles += 6;
                p.r[18] = p.r[29].wrapping_add(0x000000E0);
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012F768;
                p.r[7] = 0u32 | 0x7D0;
                p.pc = 0x80123828;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012f768(p: &mut Psx) {
    match p.pc {
            0x8012F768 => {
                p.cycles += 5;
                p.r[21] = p.r[29].wrapping_add(0x000000F8);
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x8012F77C;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123870;
                return;
            }
            0x8012F77C => {
                p.cycles += 6;
                p.r[3] = p.r[29].wrapping_add(0x00000110);
                p.w32(p.r[29].wrapping_add(0x00000248), p.r[3]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000248));
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x8012F794;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80123870;
                return;
            }
            0x8012F794 => {
                p.cycles += 6;
                p.r[3] = p.r[29].wrapping_add(0x00000128);
                p.w32(p.r[29].wrapping_add(0x00000250), p.r[3]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000250));
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x8012F7AC;
                p.r[6] = 0u32 | 0x2;
                p.pc = 0x80123870;
                return;
            }
            0x8012F7AC => {
                p.cycles += 10;
                p.r[3] = p.r[29].wrapping_add(0x00000140);
                p.w32(p.r[29].wrapping_add(0x00000258), p.r[3]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000258));
                p.r[5] = p.r[23].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x28;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[16] = 0u32 | 0xF;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x8012F7D4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A20;
                return;
            }
            0x8012F7D4 => {
                p.cycles += 8;
                p.r[20] = p.r[29].wrapping_add(0x00000160);
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0xFFFFFFD8);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x8012F7F4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A20;
                return;
            }
            0x8012F7F4 => {
                p.cycles += 8;
                p.r[3] = p.r[29].wrapping_add(0x00000180);
                p.w32(p.r[29].wrapping_add(0x00000260), p.r[3]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000260));
                p.r[5] = p.r[23].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x8012F814;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x8012F814 => {
                p.cycles += 8;
                p.r[3] = p.r[29].wrapping_add(0x000001A0);
                p.w32(p.r[29].wrapping_add(0x00000268), p.r[3]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000268));
                p.r[5] = p.r[23].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x8012F834;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x8012F834 => {
                p.cycles += 8;
                p.r[3] = p.r[29].wrapping_add(0x000001C0);
                p.w32(p.r[29].wrapping_add(0x00000270), p.r[3]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000270));
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x8012F854;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x8012F854 => {
                p.cycles += 8;
                p.r[3] = p.r[29].wrapping_add(0x000001E0);
                p.w32(p.r[29].wrapping_add(0x00000278), p.r[3]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000278));
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x8012F874;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x8012F874 => {
                p.cycles += 8;
                p.r[19] = p.r[29].wrapping_add(0x00000200);
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00000BC8));
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1C;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012F894;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80137DE8;
                return;
            }
            0x8012F894 => {
                p.cycles += 8;
                p.r[16] = p.r[29].wrapping_add(0x00000220);
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00000BC8));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1D;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012F8B4;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80137DE8;
                return;
            }
            0x8012F8B4 => {
                p.cycles += 3;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x8012F8C0;
                p.r[5] = p.r[29].wrapping_add(0x00000020);
                p.pc = 0x80137E50;
                return;
            }
            0x8012F8C0 => {
                p.cycles += 3;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x8012F8CC;
                p.r[5] = p.r[23].wrapping_add(0u32);
                p.pc = 0x80122534;
                return;
            }
            0x8012F8CC => {
                p.cycles += 3;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x8012F8D8;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80122534;
                return;
            }
            0x8012F8D8 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x7;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012F8F0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[19]);
                p.pc = 0x80122574;
                return;
            }
            0x8012F8F0 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x7;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012F908;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[22]);
                p.pc = 0x80122574;
                return;
            }
            0x8012F908 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x8;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012F920;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[19]);
                p.pc = 0x80122574;
                return;
            }
            0x8012F920 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000240));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012F93C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574;
                return;
            }
            0x8012F93C => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x3;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012F954;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574;
                return;
            }
            0x8012F954 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x3;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x8012F96C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[18]);
                p.pc = 0x80122574;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_8012f96c(p: &mut Psx) {
    match p.pc {
            0x8012F96C => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x3;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012F984;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.pc = 0x80122574;
                return;
            }
            0x8012F984 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xE;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012F99C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574;
                return;
            }
            0x8012F99C => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xE;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x8012F9B4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[18]);
                p.pc = 0x80122574;
                return;
            }
            0x8012F9B4 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xE;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012F9CC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.pc = 0x80122574;
                return;
            }
            0x8012F9CC => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xF;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012F9E4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574;
                return;
            }
            0x8012F9E4 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xF;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x8012F9FC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[18]);
                p.pc = 0x80122574;
                return;
            }
            0x8012F9FC => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000248));
                p.r[5] = 0u32 | 0xF;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012FA18;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574;
                return;
            }
            0x8012FA18 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x10;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012FA30;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574;
                return;
            }
            0x8012FA30 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x10;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x8012FA48;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[18]);
                p.pc = 0x80122574;
                return;
            }
            0x8012FA48 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000250));
                p.r[5] = 0u32 | 0x10;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012FA64;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574;
                return;
            }
            0x8012FA64 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000258));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012FA80;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574;
                return;
            }
            0x8012FA80 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012FA98;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[20]);
                p.pc = 0x80122574;
                return;
            }
            0x8012FA98 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[6] = p.r[20].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012FAB0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[19]);
                p.pc = 0x80122574;
                return;
            }
            0x8012FAB0 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000260));
                p.r[5] = 0u32 | 0x2;
                p.r[6] = p.r[20].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012FACC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574;
                return;
            }
            0x8012FACC => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[6] = p.r[20].wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012FAE4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[18]);
                p.pc = 0x80122574;
                return;
            }
            0x8012FAE4 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000268));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[23].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012FB00;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574;
                return;
            }
            0x8012FB00 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000270));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[23].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012FB1C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574;
                return;
            }
            0x8012FB1C => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000268));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[23].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012FB38;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574;
                return;
            }
            0x8012FB38 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000270));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[23].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012FB54;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574;
                return;
            }
            0x8012FB54 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000278));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012FB70;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_8012fb70(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012FB70 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000260));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012FB8C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574;
                return;
            }
            0x8012FB8C => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000278));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012FBA8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574;
                return;
            }
            0x8012FBA8 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000260));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012FBC4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574;
                return;
            }
            0x8012FBC4 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000248));
                p.r[5] = 0u32 | 0x2;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012FBE0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574;
                return;
            }
            0x8012FBE0 => {
                p.cycles += 4;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFFE60);
                p.r[31] = 0x8012FBF0;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80122750;
                return;
            }
            0x8012FBF0 => {
                p.cycles += 2;
                p.r[31] = 0x8012FBF8;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.pc = 0x80121FE8;
                return;
            }
            0x8012FBF8 => {
                p.cycles += 2;
                p.r[31] = 0x8012FC00;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80122B34;
                return;
            }
            0x8012FC00 => {
                p.cycles += 3;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x8012FC0C;
                p.r[18] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80137F1C;
                return;
            }
            0x8012FC0C => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012FCFC } else { 0x8012FC14 };
                if b_taken { return; }
            }
            0x8012FC14 => {
                p.cycles += 5;
                p.r[17] = 0x80160000;
                p.r[17] = p.r[17].wrapping_add(0x0000475C);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8012FC28;
                p.r[5] = 0u32 | 0x2;
                p.pc = 0x80137930;
                return;
            }
            0x8012FC28 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8012FC34;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80137900;
                return;
            }
            0x8012FC34 => {
                p.cycles += 2;
                p.r[31] = 0x8012FC3C;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801378B4;
                return;
            }
            0x8012FC3C => {
                p.cycles += 2;
                p.r[31] = 0x8012FC44;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80137864;
                return;
            }
            0x8012FC44 => {
                p.cycles += 2;
                p.r[31] = 0x8012FC4C;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80137E5C;
                return;
            }
            0x8012FC4C => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[23];
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012FC88 } else { 0x8012FC54 };
            }
            0x8012FC54 => {
                p.cycles += 2;
                p.r[31] = 0x8012FC5C;
                p.r[5] = 0u32 | 0x4;
                p.pc = 0x80137948;
                return;
            }
            0x8012FC5C => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8012FC68;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80137918;
                return;
            }
            0x8012FC68 => {
                p.cycles += 4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012FC78;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80137820;
                return;
            }
            0x8012FC78 => {
                p.cycles += 4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x1;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x8012FCF0;
                return;
            }
            0x8012FC88 => {
                p.cycles += 2;
                p.r[31] = 0x8012FC90;
                p.r[5] = 0u32 | 0x2;
                p.pc = 0x80137948;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012fc90(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012FC90 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8012FC9C;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80137814;
                return;
            }
            0x8012FC9C => {
                p.cycles += 2;
                p.r[31] = 0x8012FCA4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80137808;
                return;
            }
            0x8012FCA4 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8012FCB0;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8012AFE8;
                return;
            }
            0x8012FCB0 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8012FCBC;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80137924;
                return;
            }
            0x8012FCBC => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8012FCC8;
                p.r[5] = p.r[16].wrapping_sub(p.r[2]);
                p.pc = 0x80137918;
                return;
            }
            0x8012FCC8 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8012FCD4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801378E8;
                return;
            }
            0x8012FCD4 => {
                p.cycles += 4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012FCE4;
                p.r[6] = 0u32 | 0x6;
                p.pc = 0x80137820;
                return;
            }
            0x8012FCE4 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x1;
                p.r[6] = 0u32 | 0x6;
                p.pc = 0x8012FCF0;
            }
            0x8012FCF0 => {
                p.cycles += 2;
                p.r[31] = 0x8012FCF8;
                p.pc = 0x80137820;
                return;
            }
            0x8012FCF8 => {
                p.cycles += 1;
                p.r[2] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8012FCFC;
            }
            0x8012FCFC => {
                p.cycles += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x000002A4));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x000002A0));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000029C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000298));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000294));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000290));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000028C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000288));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000284));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000280));
                p.r[29] = p.r[29].wrapping_add(0x000002A8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012FD30 => {
                p.cycles += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFAF0);
                p.r[7] = p.r[29].wrapping_add(0x00000020);
                p.r[6] = 0x800D0000;
                p.r[6] = p.r[6].wrapping_add(0xFFFFFE70);
                p.r[8] = p.r[6].wrapping_add(0x00000030);
                p.w32(p.r[29].wrapping_add(0x0000050C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000508), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000504), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000500), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x000004FC), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x000004F8), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x000004F4), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x000004F0), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x000004EC), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x000004E8), p.r[16]);
                p.pc = 0x8012FD6C;
            }
            0x8012FD6C => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x8012FD6C } else { 0x8012FD98 };
                if p.cycles >= p.next_event { return; }
            }
            0x8012FD98 => {
                p.cycles += 4;
                p.r[7] = p.r[29].wrapping_add(0x00000050);
                p.r[6] = 0x800D0000;
                p.r[6] = p.r[6].wrapping_add(0xFFFFFEA0);
                p.r[8] = p.r[6].wrapping_add(0x00000030);
                p.pc = 0x8012FDA8;
            }
            0x8012FDA8 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x8012FDA8 } else { 0x8012FDD4 };
                if p.cycles >= p.next_event { return; }
            }
            0x8012FDD4 => {
                p.cycles += 4;
                p.r[17] = 0x80160000;
                p.r[17] = p.r[17].wrapping_add(0x0000475C);
                p.r[31] = 0x8012FDE4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8013793C;
                return;
            }
            0x8012FDE4 => {
                p.cycles += 5;
                p.r[6] = 0x80130000;
                p.r[6] = p.r[6].wrapping_add(0xFFFFF5F8);
                p.r[3] = 0u32 | 0x3;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8012FE00 } else { 0x8012FDF8 };
            }
            0x8012FDF8 => {
                p.cycles += 2;
                p.r[6] = 0x80130000;
                p.r[6] = p.r[6].wrapping_add(0xFFFFE908);
                p.pc = 0x8012FE00;
            }
            0x8012FE00 => {
                p.cycles += 9;
                p.r[16] = 0x80160000;
                p.r[16] = p.r[16].wrapping_add(0x0000303C);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0x80130000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFDF84);
                p.r[7] = 0x80130000;
                p.r[7] = p.r[7].wrapping_add(0xFFFFDE3C);
                p.r[31] = 0x8012FE24;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x801222F0;
                return;
            }
            0x8012FE24 => {
                p.cycles += 8;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0xFFFFF510);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.r[31] = 0x8012FE44;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.pc = 0x80137F34;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012fe44(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012FE44 => {
                p.cycles += 6;
                p.r[4] = p.r[29].wrapping_add(0x00000080);
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFFED0);
                p.r[6] = 0x80040000;
                p.r[31] = 0x8012FE5C;
                p.r[6] = p.r[6] | 0x8270;
                p.pc = 0x80121FA8;
                return;
            }
            0x8012FE5C => {
                p.cycles += 6;
                p.r[4] = p.r[29].wrapping_add(0x000000B0);
                p.r[5] = 0u32 | 0x2328;
                p.r[7] = 0x80130000;
                p.r[7] = p.r[7].wrapping_add(0x000007EC);
                p.r[31] = 0x8012FE74;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80137F60;
                return;
            }
            0x8012FE74 => {
                p.cycles += 4;
                p.r[4] = p.r[29].wrapping_add(0x000000E8);
                p.r[5] = 0u32 | 0x2329;
                p.r[31] = 0x8012FE84;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80123E98;
                return;
            }
            0x8012FE84 => {
                p.cycles += 5;
                p.r[16] = p.r[29].wrapping_add(0x00000120);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x232C;
                p.r[31] = 0x8012FE98;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80123E98;
                return;
            }
            0x8012FE98 => {
                p.cycles += 5;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0xFFFFFEE8);
                p.r[6] = 0u32.wrapping_add(0xFFFFF740);
                p.r[31] = 0x8012FEAC;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E1C;
                return;
            }
            0x8012FEAC => {
                p.cycles += 5;
                p.r[16] = p.r[29].wrapping_add(0x00000158);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x232C;
                p.r[31] = 0x8012FEC0;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80123E98;
                return;
            }
            0x8012FEC0 => {
                p.cycles += 5;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x118;
                p.r[6] = 0u32.wrapping_add(0xFFFFF740);
                p.r[31] = 0x8012FED4;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E1C;
                return;
            }
            0x8012FED4 => {
                p.cycles += 5;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012FEE8;
                p.r[7] = 0u32 | 0x800;
                p.pc = 0x80123E08;
                return;
            }
            0x8012FEE8 => {
                p.cycles += 12;
                p.r[4] = p.r[29].wrapping_add(0x00000190);
                p.r[5] = 0u32 | 0x2;
                p.r[6] = 0x80180000;
                p.r[6] = p.r[6].wrapping_add(0x00000D10);
                p.r[7] = 0u32 | 0x1;
                p.r[2] = 0u32 | 0xA0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0xCD;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.r[31] = 0x8012FF18;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x801373EC;
                return;
            }
            0x8012FF18 => {
                p.cycles += 2;
                p.r[31] = 0x8012FF20;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8013793C;
                return;
            }
            0x8012FF20 => {
                p.cycles += 5;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[2] = p.r[2] ^ 0x3;
                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.r[31] = 0x8012FF34;
                p.r[16] = p.r[2] << 1;
                p.pc = 0x8013793C;
                return;
            }
            0x8012FF34 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x4;
                let b_taken = p.r[2] != p.r[3];
                p.r[7] = p.r[29].wrapping_add(0x00000050);
                p.pc = if b_taken { 0x8012FF44 } else { 0x8012FF40 };
            }
            0x8012FF40 => {
                p.cycles += 1;
                p.r[7] = p.r[29].wrapping_add(0x00000020);
                p.pc = 0x8012FF44;
            }
            0x8012FF44 => {
                p.cycles += 9;
                p.r[23] = p.r[29].wrapping_add(0x000001D8);
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.r[30] = 0x80160000;
                p.r[30] = p.r[30].wrapping_add(0x0000303C);
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x7D0;
                p.r[31] = 0x8012FF68;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x8012DB10;
                return;
            }
            0x8012FF68 => {
                p.cycles += 6;
                p.r[9] = p.r[29].wrapping_add(0x00000218);
                p.w32(p.r[29].wrapping_add(0x00000458), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000458));
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x8012FF80;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123870;
                return;
            }
            0x8012FF80 => {
                p.cycles += 6;
                p.r[9] = p.r[29].wrapping_add(0x00000230);
                p.w32(p.r[29].wrapping_add(0x00000460), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000460));
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x8012FF98;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80123870;
                return;
            }
            0x8012FF98 => {
                p.cycles += 6;
                p.r[9] = p.r[29].wrapping_add(0x00000248);
                p.w32(p.r[29].wrapping_add(0x00000468), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000468));
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x8012FFB0;
                p.r[6] = 0u32 | 0x2;
                p.pc = 0x80123870;
                return;
            }
            0x8012FFB0 => {
                p.cycles += 6;
                p.r[9] = p.r[29].wrapping_add(0x00000260);
                p.w32(p.r[29].wrapping_add(0x00000470), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000470));
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x8012FFC8;
                p.r[6] = 0u32 | 0x4;
                p.pc = 0x80123870;
                return;
            }
            0x8012FFC8 => {
                p.cycles += 11;
                p.r[9] = p.r[29].wrapping_add(0x00000278);
                p.w32(p.r[29].wrapping_add(0x00000478), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000478));
                p.r[17] = p.r[29].wrapping_add(0x000000B0);
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x100;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[16] = 0u32 | 0x8;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x8012FFF4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x801239CC;
                return;
            }
            0x8012FFF4 => {
                p.cycles += 9;
                p.r[9] = p.r[29].wrapping_add(0x00000298);
                p.w32(p.r[29].wrapping_add(0x00000480), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000480));
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x100;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x80130018;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x801239CC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80130018(p: &mut Psx) {
    match p.pc {
            0x80130018 => {
                p.cycles += 9;
                p.r[9] = p.r[29].wrapping_add(0x000002B8);
                p.w32(p.r[29].wrapping_add(0x00000488), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000488));
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0xFFFFFF00);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x8013003C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x801239CC;
                return;
            }
            0x8013003C => {
                p.cycles += 9;
                p.r[9] = p.r[29].wrapping_add(0x000002D8);
                p.w32(p.r[29].wrapping_add(0x00000490), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000490));
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0xFFFFFF00);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x80130060;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x801239CC;
                return;
            }
            0x80130060 => {
                p.cycles += 9;
                p.r[20] = p.r[29].wrapping_add(0x000002F8);
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[22] = p.r[29].wrapping_add(0x000000E8);
                p.r[5] = p.r[22].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x100;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x80130084;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x801239CC;
                return;
            }
            0x80130084 => {
                p.cycles += 9;
                p.r[9] = p.r[29].wrapping_add(0x00000318);
                p.w32(p.r[29].wrapping_add(0x00000498), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000498));
                p.r[5] = p.r[22].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x100;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x801300A8;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x801239CC;
                return;
            }
            0x801300A8 => {
                p.cycles += 9;
                p.r[9] = p.r[29].wrapping_add(0x00000338);
                p.w32(p.r[29].wrapping_add(0x000004A0), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000004A0));
                p.r[5] = p.r[22].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0xFFFFFF00);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x801300CC;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x801239CC;
                return;
            }
            0x801300CC => {
                p.cycles += 9;
                p.r[9] = p.r[29].wrapping_add(0x00000358);
                p.w32(p.r[29].wrapping_add(0x000004A8), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000004A8));
                p.r[5] = p.r[22].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0xFFFFFF00);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x801300F0;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x801239CC;
                return;
            }
            0x801300F0 => {
                p.cycles += 11;
                p.r[9] = p.r[29].wrapping_add(0x00000378);
                p.w32(p.r[29].wrapping_add(0x000004B0), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000004B0));
                p.r[21] = p.r[29].wrapping_add(0x00000120);
                p.r[5] = p.r[21].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x100;
                p.r[16] = 0u32 | 0x10;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x8013011C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x801239CC;
                return;
            }
            0x8013011C => {
                p.cycles += 10;
                p.r[9] = p.r[29].wrapping_add(0x00000398);
                p.w32(p.r[29].wrapping_add(0x000004B8), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000004B8));
                p.r[19] = p.r[29].wrapping_add(0x00000158);
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x100;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x80130144;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x801239CC;
                return;
            }
            0x80130144 => {
                p.cycles += 8;
                p.r[9] = p.r[29].wrapping_add(0x000003B8);
                p.w32(p.r[29].wrapping_add(0x000004C0), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000004C0));
                p.r[5] = p.r[22].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80130164;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x80130164 => {
                p.cycles += 8;
                p.r[9] = p.r[29].wrapping_add(0x000003D8);
                p.w32(p.r[29].wrapping_add(0x000004C8), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000004C8));
                p.r[5] = p.r[22].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x80130184;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x80130184 => {
                p.cycles += 9;
                p.r[9] = p.r[29].wrapping_add(0x000003F8);
                p.w32(p.r[29].wrapping_add(0x000004D0), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000004D0));
                p.r[18] = p.r[29].wrapping_add(0x00000190);
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0x80130000;
                p.r[7] = p.r[7].wrapping_add(0xFFFFDD48);
                p.r[31] = 0x801301A8;
                p.r[6] = p.r[22].wrapping_add(0u32);
                p.pc = 0x80136FB8;
                return;
            }
            0x801301A8 => {
                p.cycles += 9;
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00000BC8));
                p.r[9] = p.r[29].wrapping_add(0x00000418);
                p.w32(p.r[29].wrapping_add(0x000004D8), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000004D8));
                p.r[6] = 0u32 | 0x1C;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801301CC;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80137DE8;
                return;
            }
            0x801301CC => {
                p.cycles += 8;
                p.r[16] = p.r[29].wrapping_add(0x00000438);
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00000BC8));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1D;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801301EC;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80137DE8;
                return;
            }
            0x801301EC => {
                p.cycles += 5;
                p.r[9] = p.r[29].wrapping_add(0x00000080);
                p.w32(p.r[29].wrapping_add(0x000004E0), p.r[9]);
                p.r[5] = p.r32(p.r[29].wrapping_add(0x000004E0));
                p.r[31] = 0x80130200;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80137E50;
                return;
            }
            0x80130200 => {
                p.cycles += 3;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x8013020C;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80122534;
                return;
            }
            0x8013020C => {
                p.cycles += 3;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x80130218;
                p.r[5] = p.r[22].wrapping_add(0u32);
                p.pc = 0x801224F4;
                return;
            }
            0x80130218 => {
                p.cycles += 3;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x80130224;
                p.r[5] = p.r[21].wrapping_add(0u32);
                p.pc = 0x801224F4;
                return;
            }
            0x80130224 => {
                p.cycles += 3;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x80130230;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x801224F4;
                return;
            }
            0x80130230 => {
                p.cycles += 3;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x8013023C;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = 0x801224F4;
                return;
            }
            0x8013023C => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x3;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80130254;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

