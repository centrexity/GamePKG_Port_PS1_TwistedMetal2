// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x801464BC {
        if v_pc >= 0x8014597C && v_pc <= 0x80145B0C { f_8014597c(p); return; }
        if v_pc >= 0x80145B14 && v_pc <= 0x80145CA4 { f_80145b14(p); return; }
        if v_pc >= 0x80145CB8 && v_pc <= 0x80145E60 { f_80145cb8(p); return; }
        if v_pc >= 0x80145E70 && v_pc <= 0x80145F54 { f_80145e70(p); return; }
        if v_pc >= 0x80145F60 && v_pc <= 0x80146050 { f_80145f60(p); return; }
        if v_pc >= 0x8014605C && v_pc <= 0x8014614C { f_8014605c(p); return; }
        if v_pc >= 0x80146170 && v_pc <= 0x80146318 { f_80146170(p); return; }
        if v_pc >= 0x80146320 && v_pc <= 0x801464B8 { f_80146320(p); return; }
    } else {
        if v_pc >= 0x801464BC && v_pc <= 0x8014663C { f_801464bc(p); return; }
        if v_pc >= 0x8014665C && v_pc <= 0x80146840 { f_8014665c(p); return; }
        if v_pc >= 0x80146844 && v_pc <= 0x80146A38 { f_80146844(p); return; }
        if v_pc >= 0x80146A64 && v_pc <= 0x80146D10 { f_80146a64(p); return; }
        if v_pc >= 0x80146D24 && v_pc <= 0x80146F90 { f_80146d24(p); return; }
        if v_pc >= 0x80146FA0 && v_pc <= 0x801471E4 { f_80146fa0(p); return; }
        if v_pc >= 0x80147208 && v_pc <= 0x80147404 { f_80147208(p); return; }
        if v_pc >= 0x8014741C && v_pc <= 0x801475E4 { f_8014741c(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_8014597c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014597C => {
                p.cycles += 15;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFE06C));
                p.r[3] = 0x80180000;
                p.r[3] = p.r16(p.r[3].wrapping_add(0xFFFFD00E)) as u32;
                p.r[2] = 0u32 | 0x1;
                p.w16(p.r[16].wrapping_add(0x00000000), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000000), p.r[3] as u16);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE070));
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFD010));
                                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[31] = 0x801459B8;
                p.pc = 0x80145E90;
                return;
            }
            0x801459B8 => {
                p.cycles += 2;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801459C4;
            }
            0x801459C0 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x801459C4;
            }
            0x801459C4 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801459D8 => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                let b_taken = p.r[5] == 0u32;
                p.r[2] = p.r[5].wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x801459F8 } else { 0x801459E4 };
            }
            0x801459E4 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x801459E8;
            }
            0x801459E8 => {
                p.cycles += 4;
                p.w32(p.r[4].wrapping_add(0x00000000), 0u32);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x801459E8 } else { 0x801459F8 };
                if p.cycles >= p.next_event { return; }
            }
            0x801459F8 => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80145A04 => {
                p.cycles += 3;
                p.r[10] = 0u32.wrapping_add(0x000000A0);
                let j_tgt = p.r[10];
                p.r[9] = 0u32.wrapping_add(0x00000013);
                p.pc = j_tgt;
                return;
            }
            0x80145A14 => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0xFFFFE078);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE09C));
                p.r[2] = 0u32 | 0x107;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE098), 0u32);
                p.r[31] = 0x80145A44;
                p.r[5] = 0u32 | 0x8;
                p.pc = 0x80145B14;
                return;
            }
            0x80145A44 => {
                p.cycles += 4;
                p.r[5] = 0x80140000;
                p.r[5] = p.r[5].wrapping_add(0x00005A6C);
                p.r[31] = 0x80145A54;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80145320;
                return;
            }
            0x80145A54 => {
                p.cycles += 6;
                p.r[2] = 0x80140000;
                p.r[2] = p.r[2].wrapping_add(0x00005AE8);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80145A6C => {
                p.cycles += 14;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE098));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0xFFFFE078);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE098), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE098));
                p.pc = 0x80145AA4;
            }
            0x80145AA4 => {
                p.cycles += 5;
                                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80145AC0 } else { 0x80145AB8 };
            }
            0x80145AB8 => {
                p.cycles += 2;
                let j_tgt = p.r[2];
                p.r[31] = 0x80145AC0;
                p.pc = j_tgt;
                return;
            }
            0x80145AC0 => {
                p.cycles += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80145AA4 } else { 0x80145AD0 };
                if p.cycles >= p.next_event { return; }
            }
            0x80145AD0 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80145AE8 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFE078);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                let b_taken = p.r[5] == p.r[2];
                p.pc = if b_taken { 0x80145B0C } else { 0x80145B08 };
            }
            0x80145B08 => {
                p.cycles += 1;
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[5]);
                p.pc = 0x80145B0C;
            }
            0x80145B0C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80145b14(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80145B14 => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                let b_taken = p.r[5] == 0u32;
                p.r[2] = p.r[5].wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x80145B34 } else { 0x80145B20 };
            }
            0x80145B20 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80145B24;
            }
            0x80145B24 => {
                p.cycles += 4;
                p.w32(p.r[4].wrapping_add(0x00000000), 0u32);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80145B24 } else { 0x80145B34 };
                if p.cycles >= p.next_event { return; }
            }
            0x80145B34 => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80145B40 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0xFFFFE0A4);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80145B58;
                p.r[5] = 0u32 | 0x8;
                p.pc = 0x80145DBC;
                return;
            }
            0x80145B58 => {
                p.cycles += 8;
                p.r[4] = 0u32 | 0x3;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0A0));
                p.r[5] = 0x80140000;
                p.r[5] = p.r[5].wrapping_add(0x00005B90);
                p.w32(p.r[2].wrapping_add(0x00000000), 0u32);
                p.r[31] = 0x80145B78;
                p.pc = 0x80145320;
                return;
            }
            0x80145B78 => {
                p.cycles += 6;
                p.r[2] = 0x80140000;
                p.r[2] = p.r[2].wrapping_add(0x00005D14);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80145B90 => {
                p.cycles += 16;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0A0));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                                p.r[2] = p.r[2] >> 24;
                p.r[17] = p.r[2] & 0x7F;
                let b_taken = p.r[17] == 0u32;
                p.pc = if b_taken { 0x80145C6C } else { 0x80145BD0 };
            }
            0x80145BD0 => {
                p.cycles += 5;
                p.r[20] = 0u32 | 0x1;
                p.r[19] = 0x00FF0000;
                p.r[19] = p.r[19] | 0xFFFF;
                p.r[21] = 0x80180000;
                p.r[21] = p.r[21].wrapping_add(0xFFFFE0A4);
                p.pc = 0x80145BE4;
            }
            0x80145BE4 => {
                p.cycles += 2;
                let b_taken = p.r[17] == 0u32;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80145C48 } else { 0x80145BEC };
            }
            0x80145BEC => {
                p.cycles += 1;
                p.r[18] = p.r[21].wrapping_add(0u32);
                p.pc = 0x80145BF0;
            }
            0x80145BF0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[16] as i32) < 7 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17] & 0x1;
                p.pc = if b_taken { 0x80145C48 } else { 0x80145BFC };
            }
            0x80145BFC => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x80145C38 } else { 0x80145C04 };
            }
            0x80145C04 => {
                p.cycles += 11;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFE0A0));
                p.r[2] = p.r[20] << (p.r[2] & 31);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[2] = p.r[2] | p.r[19];
                p.r[2] = p.r[2] & p.r[3];
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80145C38 } else { 0x80145C30 };
            }
            0x80145C30 => {
                p.cycles += 2;
                let j_tgt = p.r[2];
                p.r[31] = 0x80145C38;
                p.pc = j_tgt;
                return;
            }
            0x80145C38 => {
                p.cycles += 4;
                p.r[18] = p.r[18].wrapping_add(0x00000004);
                p.r[17] = p.r[17] >> 1;
                let b_taken = p.r[17] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x80145BF0 } else { 0x80145C48 };
                if p.cycles >= p.next_event { return; }
            }
            0x80145C48 => {
                p.cycles += 9;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0A0));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                                p.r[2] = p.r[2] >> 24;
                p.r[17] = p.r[2] & 0x7F;
                let b_taken = p.r[17] != 0u32;
                p.pc = if b_taken { 0x80145BE4 } else { 0x80145C6C };
                if p.cycles >= p.next_event { return; }
            }
            0x80145C6C => {
                p.cycles += 9;
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFFE0A0));
                                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[3] = 0xFF000000;
                p.r[2] = p.r[2] & p.r[3];
                p.r[3] = 0x80000000;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x80145CA4 } else { 0x80145C90 };
            }
            0x80145C90 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                                p.r[2] = p.r[2] & 0x8000;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80145CEC } else { 0x80145CA4 };
                if b_taken { return; }
            }
            0x80145CA4 => {
                p.cycles += 5;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000D6C);
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[31] = 0x80145CB8;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = 0x801388A8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80145cb8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80145CB8 => {
                p.cycles += 10;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000D88);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0C4));
                p.r[3] = p.r[16] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[6] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[31] = 0x80145CE0;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.pc = 0x801388A8;
                return;
            }
            0x80145CE0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[16] as i32) < 7 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80145CB8 } else { 0x80145CEC };
                if p.cycles >= p.next_event { return; }
            }
            0x80145CEC => {
                p.cycles += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80145D14 => {
                p.cycles += 9;
                p.r[6] = p.r[4].wrapping_add(0u32);
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFE0A4);
                p.r[2] = p.r[6] << 2;
                p.r[3] = p.r[2].wrapping_add(p.r[3]);
                p.r[7] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[4] = p.r[5].wrapping_add(0u32);
                let b_taken = p.r[4] == p.r[7];
                p.pc = if b_taken { 0x80145DB4 } else { 0x80145D38 };
            }
            0x80145D38 => {
                p.cycles += 2;
                let b_taken = p.r[4] == 0u32;
                p.r[2] = 0x00FF0000;
                p.pc = if b_taken { 0x80145D7C } else { 0x80145D40 };
            }
            0x80145D40 => {
                p.cycles += 15;
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFFE0A0));
                p.r[2] = p.r[2] | 0xFFFF;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[4]);
                p.r[4] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[3] = p.r[6].wrapping_add(0x00000010);
                p.r[4] = p.r[4] & p.r[2];
                p.r[2] = 0u32 | 0x1;
                p.r[2] = p.r[2] << (p.r[3] & 31);
                p.r[3] = 0x00800000;
                p.r[2] = p.r[2] | p.r[3];
                p.r[4] = p.r[4] | p.r[2];
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[4]);
                p.pc = 0x80145DB4;
            }
            0x80145D7C => {
                p.cycles += 14;
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFFE0A0));
                p.r[2] = p.r[2] | 0xFFFF;
                p.w32(p.r[3].wrapping_add(0x00000000), 0u32);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[4] = p.r[6].wrapping_add(0x00000010);
                p.r[3] = p.r[3] & p.r[2];
                p.r[2] = 0x00800000;
                p.r[3] = p.r[3] | p.r[2];
                p.r[2] = 0u32 | 0x1;
                p.r[2] = p.r[2] << (p.r[4] & 31);
                p.r[2] = !(0u32 | p.r[2]);
                p.r[3] = p.r[3] & p.r[2];
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[3]);
                p.pc = 0x80145DB4;
            }
            0x80145DB4 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[7].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x80145DBC => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                let b_taken = p.r[5] == 0u32;
                p.r[2] = p.r[5].wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x80145DDC } else { 0x80145DC8 };
            }
            0x80145DC8 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80145DCC;
            }
            0x80145DCC => {
                p.cycles += 4;
                p.w32(p.r[4].wrapping_add(0x00000000), 0u32);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80145DCC } else { 0x80145DDC };
                if p.cycles >= p.next_event { return; }
            }
            0x80145DDC => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80145DE8 => {
                p.cycles += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0C8));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE0C8), p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80145E00 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0C8));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80145E10 => {
                p.cycles += 3;
                p.r[10] = 0u32.wrapping_add(0x000000A0);
                let j_tgt = p.r[10];
                p.r[9] = 0u32.wrapping_add(0x00000039);
                p.pc = j_tgt;
                return;
            }
            0x80145E20 => {
                p.cycles += 3;
                p.r[10] = 0u32.wrapping_add(0x000000A0);
                let j_tgt = p.r[10];
                p.r[9] = 0u32.wrapping_add(0x00000044);
                p.pc = j_tgt;
                return;
            }
            0x80145E30 => {
                p.cycles += 3;
                p.r[10] = 0u32.wrapping_add(0x000000A0);
                let j_tgt = p.r[10];
                p.r[9] = 0u32.wrapping_add(0x00000049);
                p.pc = j_tgt;
                return;
            }
            0x80145E40 => {
                p.cycles += 3;
                p.r[10] = 0u32.wrapping_add(0x000000A0);
                let j_tgt = p.r[10];
                p.r[9] = 0u32.wrapping_add(0x00000072);
                p.pc = j_tgt;
                return;
            }
            0x80145E50 => {
                p.cycles += 3;
                p.r[10] = 0u32.wrapping_add(0x000000B0);
                let j_tgt = p.r[10];
                p.r[9] = 0u32.wrapping_add(0x00000017);
                p.pc = j_tgt;
                return;
            }
            0x80145E60 => {
                p.cycles += 3;
                p.r[10] = 0u32.wrapping_add(0x000000B0);
                let j_tgt = p.r[10];
                p.r[9] = 0u32.wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80145e70(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80145E70 => {
                p.cycles += 3;
                p.r[10] = 0u32.wrapping_add(0x000000B0);
                let j_tgt = p.r[10];
                p.r[9] = 0u32.wrapping_add(0x00000019);
                p.pc = j_tgt;
                return;
            }
            0x80145E80 => {
                p.cycles += 2;
                p.r[4] = 0u32.wrapping_add(0x00000001);
                p.on_syscall(0x80145E84);
                return;
            }
            0x80145E88 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80145E90 => {
                p.cycles += 2;
                p.r[4] = 0u32.wrapping_add(0x00000002);
                p.on_syscall(0x80145E94);
                return;
            }
            0x80145E98 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80145EA0 => {
                p.cycles += 3;
                p.r[10] = 0u32.wrapping_add(0x000000B0);
                let j_tgt = p.r[10];
                p.r[9] = 0u32.wrapping_add(0x0000005B);
                p.pc = j_tgt;
                return;
            }
            0x80145EB0 => {
                p.cycles += 3;
                p.r[10] = 0u32.wrapping_add(0x000000C0);
                let j_tgt = p.r[10];
                p.r[9] = 0u32.wrapping_add(0x0000000A);
                p.pc = j_tgt;
                return;
            }
            0x80145EC0 => {
                p.cycles += 1;
                p.on_break(0x80145EC0);
                return;
            }
            0x80145EC4 => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                let b_taken = p.r[4] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.pc = if b_taken { 0x80145ED8 } else { 0x80145ED0 };
            }
            0x80145ED0 => {
                p.cycles += 2;
                p.r[31] = 0x80145ED8;
                p.pc = 0x80145EE8;
                return;
            }
            0x80145ED8 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80145EE8 => {
                p.cycles += 3;
                p.r[10] = 0u32.wrapping_add(0x000000A0);
                let j_tgt = p.r[10];
                p.r[9] = 0u32.wrapping_add(0x00000034);
                p.pc = j_tgt;
                return;
            }
            0x80145EF8 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.r[2] = p.r[4] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.pc = if b_taken { 0x80145F3C } else { 0x80145F08 };
            }
            0x80145F08 => {
                p.cycles += 3;
                p.r[3] = p.r[5] & 0xFF;
                let b_taken = p.r[3] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80145F28 } else { 0x80145F14 };
            }
            0x80145F14 => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0x200;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r[6] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x80145F28;
            }
            0x80145F28 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0u32 | 0x100;
                p.pc = if b_taken { 0x80145F3C } else { 0x80145F30 };
            }
            0x80145F30 => {
                p.cycles += 3;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r[6] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.pc = 0x80145F3C;
            }
            0x80145F3C => {
                p.cycles += 4;
                p.r[4] = p.r[4] & 0xFF;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[4] != p.r[2];
                p.r[5] = p.r[5] & 0xFF;
                p.pc = if b_taken { 0x80145F74 } else { 0x80145F4C };
                if b_taken { return; }
            }
            0x80145F4C => {
                p.cycles += 2;
                let b_taken = p.r[5] != 0u32;
                p.r[2] = 0u32 | 0x2000;
                p.pc = if b_taken { 0x80145F60 } else { 0x80145F54 };
                if b_taken { return; }
            }
            0x80145F54 => {
                p.cycles += 3;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r[6] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[2]);
                p.pc = 0x80145F60;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80145f60(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80145F60 => {
                p.cycles += 2;
                let b_taken = p.r[5] != p.r[4];
                p.r[2] = 0u32 | 0x1000;
                p.pc = if b_taken { 0x80145F74 } else { 0x80145F68 };
            }
            0x80145F68 => {
                p.cycles += 3;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r[6] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.pc = 0x80145F74;
            }
            0x80145F74 => {
                p.cycles += 2;
                p.r[31] = 0x80145F7C;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x801482CC;
                return;
            }
            0x80145F7C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                p.pc = j_tgt;
                return;
            }
            0x80145F8C => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.r[9] = p.r[4].wrapping_add(0u32);
                p.r[7] = p.r[5].wrapping_add(0u32);
                p.r[2] = p.r[9] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[8] = p.r[6].wrapping_add(0u32);
                p.pc = if b_taken { 0x8014605C } else { 0x80145FA8 };
                if b_taken { return; }
            }
            0x80145FA8 => {
                p.cycles += 7;
                p.r[2] = 0u32 | 0xC0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r[5] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 128 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[6] << 16;
                p.pc = if b_taken { 0x80145FC8 } else { 0x80145FC4 };
            }
            0x80145FC4 => {
                p.cycles += 1;
                p.r[7] = 0u32 | 0x7F;
                p.pc = 0x80145FC8;
            }
            0x80145FC8 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 128 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x7F;
                p.pc = if b_taken { 0x80145FDC } else { 0x80145FD8 };
            }
            0x80145FD8 => {
                p.cycles += 1;
                p.r[8] = 0u32 | 0x7F;
                p.pc = 0x80145FDC;
            }
            0x80145FDC => {
                p.cycles += 7;
                p.r[2] = p.r[7] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[5] = p.r[2] << 15;
                p.r[5] = p.r[5].wrapping_sub(p.r[2]);
                p.op_div(p.r[5], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x80145FFC } else { 0x80145FF8 };
            }
            0x80145FF8 => {
                p.cycles += 1;
                p.on_break(0x80145FF8);
                return;
            }
            0x80145FFC => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80146014 } else { 0x80146008 };
            }
            0x80146008 => {
                p.cycles += 2;
                let b_taken = p.r[5] != p.r[1];
                p.pc = if b_taken { 0x80146014 } else { 0x80146010 };
            }
            0x80146010 => {
                p.cycles += 1;
                p.on_break(0x80146010);
                return;
            }
            0x80146014 => {
                p.cycles += 8;
                p.r[5] = p.lo;
                p.r[3] = p.r[8] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 15;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x80146038 } else { 0x80146034 };
            }
            0x80146034 => {
                p.cycles += 1;
                p.on_break(0x80146034);
                return;
            }
            0x80146038 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80146050 } else { 0x80146044 };
            }
            0x80146044 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x80146050 } else { 0x8014604C };
            }
            0x8014604C => {
                p.cycles += 1;
                p.on_break(0x8014604C);
                return;
            }
            0x80146050 => {
                p.cycles += 3;
                p.r[2] = p.lo;
                p.w16(p.r[29].wrapping_add(0x00000020), p.r[5] as u16);
                p.w16(p.r[29].wrapping_add(0x00000022), p.r[2] as u16);
                p.pc = 0x8014605C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014605c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014605C => {
                p.cycles += 4;
                p.r[3] = p.r[9] & 0xFF;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0u32 | 0xC00;
                p.pc = if b_taken { 0x8014611C } else { 0x8014606C };
            }
            0x8014606C => {
                p.cycles += 6;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r[7] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 128 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[8] << 16;
                p.pc = if b_taken { 0x80146088 } else { 0x80146084 };
            }
            0x80146084 => {
                p.cycles += 1;
                p.r[7] = 0u32 | 0x7F;
                p.pc = 0x80146088;
            }
            0x80146088 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 128 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x7F;
                p.pc = if b_taken { 0x8014609C } else { 0x80146098 };
            }
            0x80146098 => {
                p.cycles += 1;
                p.r[8] = 0u32 | 0x7F;
                p.pc = 0x8014609C;
            }
            0x8014609C => {
                p.cycles += 7;
                p.r[2] = p.r[7] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[5] = p.r[2] << 15;
                p.r[5] = p.r[5].wrapping_sub(p.r[2]);
                p.op_div(p.r[5], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x801460BC } else { 0x801460B8 };
            }
            0x801460B8 => {
                p.cycles += 1;
                p.on_break(0x801460B8);
                return;
            }
            0x801460BC => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x801460D4 } else { 0x801460C8 };
            }
            0x801460C8 => {
                p.cycles += 2;
                let b_taken = p.r[5] != p.r[1];
                p.pc = if b_taken { 0x801460D4 } else { 0x801460D0 };
            }
            0x801460D0 => {
                p.cycles += 1;
                p.on_break(0x801460D0);
                return;
            }
            0x801460D4 => {
                p.cycles += 8;
                p.r[5] = p.lo;
                p.r[3] = p.r[8] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 15;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x801460F8 } else { 0x801460F4 };
            }
            0x801460F4 => {
                p.cycles += 1;
                p.on_break(0x801460F4);
                return;
            }
            0x801460F8 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80146110 } else { 0x80146104 };
            }
            0x80146104 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x80146110 } else { 0x8014610C };
            }
            0x8014610C => {
                p.cycles += 1;
                p.on_break(0x8014610C);
                return;
            }
            0x80146110 => {
                p.cycles += 3;
                p.r[2] = p.lo;
                p.w16(p.r[29].wrapping_add(0x0000002C), p.r[5] as u16);
                p.w16(p.r[29].wrapping_add(0x0000002E), p.r[2] as u16);
                p.pc = 0x8014611C;
            }
            0x8014611C => {
                p.cycles += 2;
                p.r[31] = 0x80146124;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x801482CC;
                return;
            }
            0x80146124 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                p.pc = j_tgt;
                return;
            }
            0x80146134 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r[4] & 0xFFFF;
                p.r[2] = if p.r[2] < 0x00000010 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = if b_taken { 0x801461B0 } else { 0x8014614C };
                if b_taken { return; }
            }
            0x8014614C => {
                p.cycles += 9;
                p.r[2] = p.r[4] << 16;
                p.r[16] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(0x00002D70);
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = p.r8(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = p.r[16] << 2;
                p.pc = if b_taken { 0x801461B0 } else { 0x80146170 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80146170(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80146170 => {
                p.cycles += 6;
                p.r[1] = 0x80200000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFACB0);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.r[31] = 0x80146188;
                p.pc = 0x8014808C;
                return;
            }
            0x80146188 => {
                p.cycles += 10;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(0x00002D70);
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0x00000000), 0u32 as u8);
                p.r[2] = 0x80200000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0xFFFFACA8)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[1] = 0x80200000;
                p.w16(p.r[1].wrapping_add(0xFFFFACA8), p.r[2] as u16);
                p.pc = 0x801461B0;
            }
            0x801461B0 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x801461C0 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x801461D0;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8014621C;
                return;
            }
            0x801461D0 => {
                p.cycles += 6;
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r[3] << 16;
                p.r[5] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[5] == p.r[2];
                p.pc = if b_taken { 0x80146208 } else { 0x801461E8 };
            }
            0x801461E8 => {
                p.cycles += 7;
                p.r[2] = p.r[5] << 2;
                p.r[1] = 0x80200000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFACF4);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.r[31] = 0x80146204;
                p.pc = 0x801466E0;
                return;
            }
            0x80146204 => {
                p.cycles += 1;
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80146208;
            }
            0x80146208 => {
                p.cycles += 5;
                p.r[2] = p.r[3] << 16;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x8014621C => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80146238;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x801462AC;
                return;
            }
            0x80146238 => {
                p.cycles += 5;
                p.r[2] = p.r[2] << 16;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x8014624C => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[7] = p.r[6].wrapping_add(0u32);
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[31] = 0x80146268;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x801462AC;
                return;
            }
            0x80146268 => {
                p.cycles += 5;
                p.r[2] = p.r[2] << 16;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x8014627C => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[7] = p.r[6].wrapping_add(0u32);
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[31] = 0x80146298;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x801462AC;
                return;
            }
            0x80146298 => {
                p.cycles += 5;
                p.r[2] = p.r[2] << 16;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x801462AC => {
                p.cycles += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFBC8);
                p.w32(p.r[29].wrapping_add(0x00000434), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000430), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000042C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000428), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000424), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000420), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000041C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000418), p.r[16]);
                p.r[19] = p.r[4].wrapping_add(0u32);
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.r[18] = 0u32 | 0x10;
                p.r[22] = p.r[7].wrapping_add(0u32);
                p.r[31] = 0x801462E8;
                p.r[21] = p.r[6].wrapping_add(0u32);
                p.pc = 0x801482BC;
                return;
            }
            0x801462E8 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] != p.r[3];
                p.r[17] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x801462FC } else { 0x801462F4 };
            }
            0x801462F4 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x801466B8;
                return;
            }
            0x801462FC => {
                p.cycles += 2;
                p.r[31] = 0x80146304;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x80148290;
                return;
            }
            0x80146304 => {
                p.cycles += 5;
                p.r[2] = p.r[16] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[3] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x80146328 } else { 0x80146318 };
                if b_taken { return; }
            }
            0x80146318 => {
                p.cycles += 2;
                p.r[31] = 0x80146320;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80148290;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80146320(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80146320 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x801466B8;
                return;
            }
            0x80146328 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[2];
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80146384 } else { 0x80146330 };
            }
            0x80146330 => {
                p.cycles += 7;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(0x00002D70);
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80146364 } else { 0x8014634C };
            }
            0x8014634C => {
                p.cycles += 4;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[18] << 16;
                p.pc = if b_taken { 0x80146330 } else { 0x8014635C };
                if p.cycles >= p.next_event { return; }
            }
            0x8014635C => {
                p.cycles += 2;
                p.pc = 0x801463D0;
            }
            0x80146364 => {
                p.cycles += 8;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(0x00002D70);
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w8(p.r[1].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = 0x80200000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0xFFFFACA8)) as u32;
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.pc = 0x801463C0;
            }
            0x80146384 => {
                p.cycles += 7;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(0x00002D70);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[18] << 16;
                p.pc = if b_taken { 0x801463D0 } else { 0x801463A0 };
            }
            0x801463A0 => {
                p.cycles += 8;
                p.r[2] = 0u32 | 0x1;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(0x00002D70);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = 0x80200000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0xFFFFACA8)) as u32;
                p.r[18] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801463C0;
            }
            0x801463C0 => {
                p.cycles += 4;
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x80200000;
                p.w16(p.r[1].wrapping_add(0xFFFFACA8), p.r[2] as u16);
                p.r[2] = p.r[18] << 16;
                p.pc = 0x801463D0;
            }
            0x801463D0 => {
                p.cycles += 4;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[4] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x801465CC } else { 0x801463E0 };
                if b_taken { return; }
            }
            0x801463E0 => {
                p.cycles += 12;
                p.r[2] = p.r[4] << 2;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFB88C);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x00000000), p.r[6]);
                p.r[7] = p.r[19].wrapping_add(0u32);
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000000));
                p.r[3] = 0x00560000;
                p.r[3] = p.r[3] | 0x4142;
                p.r[2] = p.r[5] >> 8;
                let b_taken = p.r[2] == p.r[3];
                p.r[6] = p.r[6].wrapping_add(0x00000020);
                p.pc = if b_taken { 0x80146428 } else { 0x80146410 };
            }
            0x80146410 => {
                p.cycles += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(0x00002D70);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0x00000000), 0u32 as u8);
                p.pc = 0x801465CC;
                return;
            }
            0x80146428 => {
                p.cycles += 4;
                p.r[3] = p.r[5] & 0xFF;
                p.r[2] = 0u32 | 0x70;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0u32 | 0x40;
                p.pc = if b_taken { 0x80146450 } else { 0x80146438 };
            }
            0x80146438 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000004));
                                p.r[2] = if (p.r[2] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x40;
                p.pc = if b_taken { 0x80146450 } else { 0x8014644C };
            }
            0x8014644C => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x80;
                p.pc = 0x80146450;
            }
            0x80146450 => {
                p.cycles += 9;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00001CB4), p.r[2] as u16);
                p.r[2] = p.r16(p.r[7].wrapping_add(0x00000012)) as u32;
                p.r[3] = 0x801B0000;
                p.r[3] = (p.r16(p.r[3].wrapping_add(0x00001CB4)) as i16 as i32) as u32;
                                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[18] << 16;
                p.pc = if b_taken { 0x801465B8 } else { 0x80146474 };
                if b_taken { return; }
            }
            0x80146474 => {
                p.cycles += 11;
                p.r[2] = ((p.r[2] as i32) >> 14) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFB848);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x00000000), p.r[6]);
                p.r[19] = p.r[6].wrapping_add(0u32);
                p.r[2] = p.r[3] << 4;
                p.r[6] = p.r[19].wrapping_add(p.r[2]);
                p.r[5] = 0u32.wrapping_add(0u32);
                let b_taken = (p.r[3] as i32) <= 0;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x801464CC } else { 0x801464A0 };
                if b_taken { return; }
            }
            0x801464A0 => {
                p.cycles += 2;
                p.r[4] = p.r[3].wrapping_add(0u32);
                p.r[3] = p.r[19].wrapping_add(0u32);
                p.pc = 0x801464A8;
            }
            0x801464A8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[3].wrapping_add(0x00000008), p.r[16]);
                p.pc = if b_taken { 0x801464BC } else { 0x801464B8 };
                if b_taken { return; }
            }
            0x801464B8 => {
                p.cycles += 1;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.pc = 0x801464BC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801464bc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801464BC => {
                p.cycles += 4;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x801464A8 } else { 0x801464CC };
                if b_taken { return; }
            }
            0x801464CC => {
                p.cycles += 15;
                p.r[2] = p.r[18] << 16;
                p.r[2] = ((p.r[2] as i32) >> 14) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFB8D4);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x00000000), p.r[6]);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[3] = p.r[29].wrapping_add(0x00000010);
                p.r[2] = p.r16(p.r[7].wrapping_add(0x00000012)) as u32;
                p.r[8] = p.r[29].wrapping_add(0x00000410);
                p.r[20] = p.r8(p.r[7].wrapping_add(0x00000016)) as u32;
                p.r[2] = p.r[2] << 9;
                p.r[6] = p.r[6].wrapping_add(p.r[2]);
                p.r[2] = p.r[20] << 2;
                p.r[4] = p.r[2].wrapping_add(p.r[3]);
                p.pc = 0x80146508;
            }
            0x80146508 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8014653C } else { 0x80146514 };
            }
            0x80146514 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000004));
                p.r[5] = p.r16(p.r[6].wrapping_add(0x00000000)) as u32;
                p.r[2] = if (p.r[2] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[5] << 2;
                p.pc = if b_taken { 0x8014652C } else { 0x80146528 };
            }
            0x80146528 => {
                p.cycles += 1;
                p.r[2] = p.r[5] << 3;
                p.pc = 0x8014652C;
            }
            0x8014652C => {
                p.cycles += 4;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.pc = 0x8014653C;
            }
            0x8014653C => {
                p.cycles += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.r[2] = if (p.r[3] as i32) < (p.r[8] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[6].wrapping_add(0x00000002);
                p.pc = if b_taken { 0x80146508 } else { 0x8014654C };
                if p.cycles >= p.next_event { return; }
            }
            0x8014654C => {
                p.cycles += 10;
                p.r[2] = p.r[18] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[17] << 2;
                p.r[1] = 0x80200000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFACF4);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x00000000), p.r[6]);
                p.r[2] = p.r[21] << 16;
                let b_taken = p.r[2] != 0u32;
                p.r[7] = p.r[22].wrapping_add(0u32);
                p.pc = if b_taken { 0x801465A4 } else { 0x80146574 };
            }
            0x80146574 => {
                p.cycles += 2;
                p.r[31] = 0x8014657C;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801467D0;
                return;
            }
            0x8014657C => {
                p.cycles += 4;
                p.r[7] = p.r[2].wrapping_add(0u32);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[7] != p.r[2];
                p.r[3] = p.r[7].wrapping_add(p.r[16]);
                p.pc = if b_taken { 0x801465A8 } else { 0x8014658C };
            }
            0x8014658C => {
                p.cycles += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(0x00002D70);
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w8(p.r[1].wrapping_add(0x00000000), 0u32 as u8);
                p.pc = 0x801465CC;
            }
            0x801465A4 => {
                p.cycles += 1;
                p.r[3] = p.r[7].wrapping_add(p.r[16]);
                p.pc = 0x801465A8;
            }
            0x801465A8 => {
                p.cycles += 4;
                p.r[2] = 0x00080000;
                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[18] << 16;
                p.pc = if b_taken { 0x801465F4 } else { 0x801465B8 };
            }
            0x801465B8 => {
                p.cycles += 5;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(0x00002D70);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1].wrapping_add(0x00000000), 0u32 as u8);
                p.pc = 0x801465CC;
            }
            0x801465CC => {
                p.cycles += 2;
                p.r[31] = 0x801465D4;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80148290;
                return;
            }
            0x801465D4 => {
                p.cycles += 8;
                p.r[3] = 0x80200000;
                p.r[3] = p.r16(p.r[3].wrapping_add(0xFFFFACA8)) as u32;
                                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.r[1] = 0x80200000;
                p.w16(p.r[1].wrapping_add(0xFFFFACA8), p.r[3] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x801466B8;
                return;
            }
            0x801465F4 => {
                p.cycles += 10;
                p.r[2] = ((p.r[2] as i32) >> 14) as u32;
                p.r[1] = 0x80200000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFACB0);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x00000000), p.r[7]);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[3] = p.r[20] & 0xFF;
                p.r[2] = if (p.r[3] as i32) < 0 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80146688 } else { 0x8014661C };
                if b_taken { return; }
            }
            0x8014661C => {
                p.cycles += 2;
                p.r[6] = p.r[3].wrapping_add(0u32);
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x80146624;
            }
            0x80146624 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r[5] & 0x1;
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[5] >> 31;
                p.pc = if b_taken { 0x8014665C } else { 0x8014663C };
                if b_taken { return; }
            }
            0x8014663C => {
                p.cycles += 8;
                p.r[3] = p.r[5].wrapping_add(p.r[3]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.r[3] = p.r[3] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[19]);
                p.r[2] = p.r[7].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] >> 3;
                p.w16(p.r[3].wrapping_add(0x0000000C), p.r[2] as u16);
                p.pc = 0x80146678;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014665c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014665C => {
                p.cycles += 7;
                p.r[3] = p.r[5].wrapping_add(p.r[3]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.r[3] = p.r[3] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[19]);
                p.r[2] = p.r[7].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] >> 3;
                p.w16(p.r[3].wrapping_add(0x0000000E), p.r[2] as u16);
                p.pc = 0x80146678;
            }
            0x80146678 => {
                p.cycles += 4;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[6] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80146624 } else { 0x80146688 };
                if b_taken { return; }
            }
            0x80146688 => {
                p.cycles += 12;
                p.r[2] = p.r[18] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[1] = 0x80200000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFAC68);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00000000), p.r[16]);
                p.r[3] = 0u32 | 0x2;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(0x00002D70);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1].wrapping_add(0x00000000), p.r[3] as u8);
                p.pc = 0x801466B8;
            }
            0x801466B8 => {
                p.cycles += 10;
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
                p.pc = j_tgt;
                return;
            }
            0x801466E0 => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[2] = p.r[5] & 0xFFFF;
                p.r[2] = if p.r[2] < 0x00000011 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[19] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x80146780 } else { 0x80146708 };
            }
            0x80146708 => {
                p.cycles += 9;
                p.r[2] = p.r[5] << 16;
                p.r[18] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(0x00002D70);
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[3] = p.r8(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[3] != p.r[2];
                p.r[17] = p.r[18] << 2;
                p.pc = if b_taken { 0x80146780 } else { 0x8014672C };
            }
            0x8014672C => {
                p.cycles += 6;
                p.r[1] = 0x80200000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFACB0);
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[16] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.r[31] = 0x80146744;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x801481A4;
                return;
            }
            0x80146744 => {
                p.cycles += 2;
                p.r[31] = 0x8014674C;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80148168;
                return;
            }
            0x8014674C => {
                p.cycles += 6;
                p.r[1] = 0x80200000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFAC68);
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.r[31] = 0x80146764;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80148108;
                return;
            }
            0x80146764 => {
                p.cycles += 7;
                p.r[2] = 0u32 | 0x1;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(0x00002D70);
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.w8(p.r[1].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8014678C;
            }
            0x80146780 => {
                p.cycles += 2;
                p.r[31] = 0x80146788;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80148290;
                return;
            }
            0x80146788 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8014678C;
            }
            0x8014678C => {
                p.cycles += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                p.pc = j_tgt;
                return;
            }
            0x801467A8 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x801467BC;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x801481D8;
                return;
            }
            0x801467BC => {
                p.cycles += 5;
                p.r[2] = p.r[2] << 16;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x801467D0 => {
                p.cycles += 12;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE140));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.pc = if b_taken { 0x80146808 } else { 0x80146800 };
            }
            0x80146800 => {
                p.cycles += 2;
                p.r[19] = 0u32.wrapping_add(0u32);
                p.pc = 0x80146824;
            }
            0x80146808 => {
                p.cycles += 7;
                p.r[2] = 0x00010000;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE158));
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFE100));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[19] = p.r[2] << (p.r[4] & 31);
                p.pc = 0x80146824;
            }
            0x80146824 => {
                p.cycles += 7;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE108));
                                p.r[2] = !(0u32 | p.r[3]);
                p.r[2] = p.r[17] & p.r[2];
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x80146844 } else { 0x80146840 };
                if b_taken { return; }
            }
            0x80146840 => {
                p.cycles += 1;
                p.r[4] = p.r[17].wrapping_add(p.r[3]);
                p.pc = 0x80146844;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80146844(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80146844 => {
                p.cycles += 11;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE100));
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE5A0));
                p.r[17] = ((p.r[4] as i32) >> (p.r[2] & 31)) as u32;
                p.r[17] = p.r[17] << (p.r[2] & 31);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[3] = 0x40000000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80146878 } else { 0x80146870 };
            }
            0x80146870 => {
                p.cycles += 2;
                p.r[18] = 0u32.wrapping_add(0u32);
                p.pc = 0x801468FC;
            }
            0x80146878 => {
                p.cycles += 2;
                p.r[31] = 0x80146880;
                p.pc = 0x80147D8C;
                return;
            }
            0x80146880 => {
                p.cycles += 6;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE598));
                                p.r[2] = if (p.r[16] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16] << 3;
                p.pc = if b_taken { 0x801468FC } else { 0x80146898 };
            }
            0x80146898 => {
                p.cycles += 7;
                p.r[7] = 0x40000000;
                p.r[6] = 0x80000000;
                p.r[5] = p.r[3].wrapping_add(0u32);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE5A0));
                                p.r[4] = p.r[2].wrapping_add(p.r[3]);
                p.pc = 0x801468B4;
            }
            0x801468B4 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r[3] & p.r[7];
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3] & p.r[6];
                p.pc = if b_taken { 0x801468E4 } else { 0x801468C8 };
            }
            0x801468C8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801468EC } else { 0x801468D0 };
            }
            0x801468D0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.r[2] = if p.r[2] < p.r[17] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801468EC } else { 0x801468E4 };
            }
            0x801468E4 => {
                p.cycles += 2;
                p.r[18] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801468FC;
            }
            0x801468EC => {
                p.cycles += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000008);
                p.pc = if b_taken { 0x801468B4 } else { 0x801468FC };
                if p.cycles >= p.next_event { return; }
            }
            0x801468FC => {
                p.cycles += 3;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[18] == p.r[2];
                p.r[16] = p.r[18] << 3;
                p.pc = if b_taken { 0x80146A78 } else { 0x80146908 };
                if b_taken { return; }
            }
            0x80146908 => {
                p.cycles += 9;
                p.r[7] = 0x80180000;
                p.r[7] = p.r32(p.r[7].wrapping_add(0xFFFFE5A0));
                                p.r[6] = p.r[16].wrapping_add(p.r[7]);
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[8] = 0x40000000;
                p.r[2] = p.r[3] & p.r[8];
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801469CC } else { 0x8014692C };
            }
            0x8014692C => {
                p.cycles += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE598));
                                p.r[2] = if (p.r[18] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x80146A78 } else { 0x80146944 };
                if b_taken { return; }
            }
            0x80146944 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = if p.r[2] < p.r[17] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x80146A78 } else { 0x8014695C };
                if b_taken { return; }
            }
            0x8014695C => {
                p.cycles += 21;
                p.r[5] = 0x0FFF0000;
                p.r[5] = p.r[5] | 0xFFFF;
                p.r[4] = p.r[18].wrapping_add(0x00000001);
                p.r[3] = p.r[4] << 3;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[3] = p.r[3].wrapping_add(p.r[7]);
                p.r[2] = p.r[2] & p.r[5];
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[2] = p.r[2] | p.r[8];
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[17]);
                p.w32(p.r[3].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE59C), p.r[4]);
                p.w32(p.r[6].wrapping_add(0x00000004), p.r[17]);
                p.r[2] = p.r[2] & p.r[5];
                p.r[31] = 0x801469B0;
                p.w32(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x80147D8C;
                return;
            }
            0x801469B0 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE5A0));
                                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.pc = 0x80146A78;
                return;
            }
            0x801469CC => {
                p.cycles += 5;
                p.r[8] = p.r32(p.r[6].wrapping_add(0x00000004));
                                p.r[2] = if p.r[17] < p.r[8] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[16] = p.r[18] << 3;
                p.pc = if b_taken { 0x80146A38 } else { 0x801469E0 };
            }
            0x801469E0 => {
                p.cycles += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0xFFFFE59C));
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE598));
                                p.r[2] = if (p.r[6] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[17].wrapping_add(p.r[3]);
                p.pc = if b_taken { 0x80146A38 } else { 0x80146A00 };
            }
            0x80146A00 => {
                p.cycles += 14;
                p.r[2] = p.r[6] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[7]);
                p.r[4] = 0x80000000;
                p.r[3] = p.r[3] | p.r[4];
                p.r[5] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[3]);
                p.r[3] = p.r[8].wrapping_sub(p.r[17]);
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[3]);
                p.r[3] = p.r[6].wrapping_add(0x00000001);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE59C), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[4]);
                p.pc = 0x80146A38;
            }
            0x80146A38 => {
                p.cycles += 11;
                p.r[4] = 0x0FFF0000;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE5A0));
                                p.r[3] = p.r[16].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[4] = p.r[4] | 0xFFFF;
                p.w32(p.r[3].wrapping_add(0x00000004), p.r[17]);
                p.r[2] = p.r[2] & p.r[4];
                p.r[31] = 0x80146A64;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x80147D8C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80146a64(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80146A64 => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE5A0));
                                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.pc = 0x80146A78;
            }
            0x80146A78 => {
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
            0x80146A98 => {
                p.cycles += 12;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE0DC));
                                p.r[4] = p.r16(p.r[3].wrapping_add(0x000001AA)) as u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.r[2] = p.r[4] & 0x7FCF;
                p.w16(p.r[3].wrapping_add(0x000001AA), p.r[2] as u16);
                p.r[2] = 0u32 | 0xD;
                p.w32(p.r[29].wrapping_add(0x00000004), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000000), 0u32);
                p.pc = 0x80146AF0;
            }
            0x80146AC8 => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000004));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000000));
                p.pc = 0x80146AF0;
            }
            0x80146AF0 => {
                p.cycles += 6;
                                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000000));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80146AC8 } else { 0x80146B08 };
                if p.cycles >= p.next_event { return; }
            }
            0x80146B08 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0DC));
                p.r[4] = p.r[4] & 0xFFCF;
                p.w16(p.r[2].wrapping_add(0x000001AA), p.r[4] as u16);
                p.r[2] = 0u32.wrapping_add(0u32);
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80146B28 => {
                p.cycles += 29;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFE0EC));
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[3] = 0x000B0000;
                p.r[2] = p.r[2] | p.r[3];
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0DC));
                                p.w16(p.r[2].wrapping_add(0x00000180), 0u32 as u16);
                p.w16(p.r[2].wrapping_add(0x00000182), 0u32 as u16);
                p.w16(p.r[2].wrapping_add(0x000001AA), 0u32 as u16);
                p.r[2] = 0u32 | 0xD;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE0F4), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE0F8), 0u32);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0xFFFFE0D8), 0u32 as u16);
                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80146BDC } else { 0x80146B9C };
            }
            0x80146B9C => {
                p.cycles += 16;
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
                p.pc = if b_taken { 0x80146B9C } else { 0x80146BDC };
                if p.cycles >= p.next_event { return; }
            }
            0x80146BDC => {
                p.cycles += 11;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0DC));
                                p.w16(p.r[2].wrapping_add(0x00000180), 0u32 as u16);
                p.w16(p.r[2].wrapping_add(0x00000182), 0u32 as u16);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x000001AE)) as u32;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE0D4), 0u32);
                p.r[2] = p.r[2] & 0x7FF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80146C6C } else { 0x80146C08 };
            }
            0x80146C08 => {
                p.cycles += 9;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0D4));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE0D4), p.r[2]);
                p.r[2] = if (p.r[2] as i32) < 5001 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80146C4C } else { 0x80146C2C };
            }
            0x80146C2C => {
                p.cycles += 6;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000D98);
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0x00000DA8);
                p.r[31] = 0x80146C44;
                p.pc = 0x801388A8;
                return;
            }
            0x80146C44 => {
                p.cycles += 2;
                p.pc = 0x80146C6C;
            }
            0x80146C4C => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0DC));
                                p.r[2] = p.r16(p.r[2].wrapping_add(0x000001AE)) as u32;
                                p.r[2] = p.r[2] & 0x7FF;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80146C08 } else { 0x80146C6C };
                if p.cycles >= p.next_event { return; }
            }
            0x80146C6C => {
                p.cycles += 25;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE0DC));
                p.r[2] = 0u32 | 0x2;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE0FC), p.r[2]);
                p.r[2] = 0u32 | 0x3;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE100), p.r[2]);
                p.r[2] = 0u32 | 0x8;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE104), p.r[2]);
                p.r[2] = 0u32 | 0x7;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE108), p.r[2]);
                p.r[2] = 0u32 | 0x4;
                p.w16(p.r[3].wrapping_add(0x000001AC), p.r[2] as u16);
                p.r[2] = 0u32 | 0xFFFF;
                p.w16(p.r[3].wrapping_add(0x00000184), 0u32 as u16);
                p.w16(p.r[3].wrapping_add(0x00000186), 0u32 as u16);
                p.w16(p.r[3].wrapping_add(0x0000018C), p.r[2] as u16);
                p.w16(p.r[3].wrapping_add(0x0000018E), p.r[2] as u16);
                p.w16(p.r[3].wrapping_add(0x00000198), 0u32 as u16);
                p.w16(p.r[3].wrapping_add(0x0000019A), 0u32 as u16);
                let b_taken = p.r[16] != 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80147030 } else { 0x80146CD0 };
                if b_taken { return; }
            }
            0x80146CD0 => {
                p.cycles += 16;
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0xFFFFE118);
                p.r[5] = 0u32 | 0x10;
                p.r[2] = 0u32 | 0x200;
                p.w16(p.r[3].wrapping_add(0x00000190), 0u32 as u16);
                p.w16(p.r[3].wrapping_add(0x00000192), 0u32 as u16);
                p.w16(p.r[3].wrapping_add(0x00000194), 0u32 as u16);
                p.w16(p.r[3].wrapping_add(0x00000196), 0u32 as u16);
                p.w16(p.r[3].wrapping_add(0x000001B0), 0u32 as u16);
                p.w16(p.r[3].wrapping_add(0x000001B2), 0u32 as u16);
                p.w16(p.r[3].wrapping_add(0x000001B4), 0u32 as u16);
                p.w16(p.r[3].wrapping_add(0x000001B6), 0u32 as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0xFFFFE0D8), p.r[2] as u16);
                p.r[31] = 0x80146D10;
                p.pc = 0x80147070;
                return;
            }
            0x80146D10 => {
                p.cycles += 5;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x3FFF;
                p.r[5] = 0u32 | 0x200;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE0DC));
                p.pc = 0x80146D24;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80146d24(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80146D24 => {
                p.cycles += 11;
                                p.w16(p.r[3].wrapping_add(0x00000000), 0u32 as u16);
                p.w16(p.r[3].wrapping_add(0x00000002), 0u32 as u16);
                p.w16(p.r[3].wrapping_add(0x00000004), p.r[6] as u16);
                p.w16(p.r[3].wrapping_add(0x00000006), p.r[5] as u16);
                p.w16(p.r[3].wrapping_add(0x00000008), 0u32 as u16);
                p.w16(p.r[3].wrapping_add(0x0000000A), 0u32 as u16);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 24 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80146D24 } else { 0x80146D50 };
                if p.cycles >= p.next_event { return; }
            }
            0x80146D50 => {
                p.cycles += 16;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE0DC));
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000188)) as u32;
                                p.r[2] = 0u32 | 0xFFFF;
                p.w16(p.r[3].wrapping_add(0x00000188), p.r[2] as u16);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x0000018A)) as u32;
                                p.r[2] = p.r[2] | 0xFF;
                p.w16(p.r[3].wrapping_add(0x0000018A), p.r[2] as u16);
                p.r[2] = 0u32 | 0xD;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80146DB8;
            }
            0x80146D90 => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.pc = 0x80146DB8;
            }
            0x80146DB8 => {
                p.cycles += 6;
                                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0xD;
                p.pc = if b_taken { 0x80146D90 } else { 0x80146DD0 };
                if p.cycles >= p.next_event { return; }
            }
            0x80146DD0 => {
                p.cycles += 4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80146E08;
            }
            0x80146DE0 => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.pc = 0x80146E08;
            }
            0x80146E08 => {
                p.cycles += 6;
                                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0xD;
                p.pc = if b_taken { 0x80146DE0 } else { 0x80146E20 };
                if p.cycles >= p.next_event { return; }
            }
            0x80146E20 => {
                p.cycles += 4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80146E58;
            }
            0x80146E30 => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.pc = 0x80146E58;
            }
            0x80146E58 => {
                p.cycles += 6;
                                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0xD;
                p.pc = if b_taken { 0x80146E30 } else { 0x80146E70 };
                if p.cycles >= p.next_event { return; }
            }
            0x80146E70 => {
                p.cycles += 4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80146EA8;
            }
            0x80146E80 => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.pc = 0x80146EA8;
            }
            0x80146EA8 => {
                p.cycles += 6;
                                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80146E80 } else { 0x80146EC0 };
                if p.cycles >= p.next_event { return; }
            }
            0x80146EC0 => {
                p.cycles += 16;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE0DC));
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x0000018C)) as u32;
                                p.r[2] = 0u32 | 0xFFFF;
                p.w16(p.r[3].wrapping_add(0x0000018C), p.r[2] as u16);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x0000018E)) as u32;
                                p.r[2] = p.r[2] | 0xFF;
                p.w16(p.r[3].wrapping_add(0x0000018E), p.r[2] as u16);
                p.r[2] = 0u32 | 0xD;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80146F28;
            }
            0x80146F00 => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.pc = 0x80146F28;
            }
            0x80146F28 => {
                p.cycles += 6;
                                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0xD;
                p.pc = if b_taken { 0x80146F00 } else { 0x80146F40 };
                if p.cycles >= p.next_event { return; }
            }
            0x80146F40 => {
                p.cycles += 4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80146F78;
            }
            0x80146F50 => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.pc = 0x80146F78;
            }
            0x80146F78 => {
                p.cycles += 6;
                                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0xD;
                p.pc = if b_taken { 0x80146F50 } else { 0x80146F90 };
                if p.cycles >= p.next_event { return; }
            }
            0x80146F90 => {
                p.cycles += 4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80146FC8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80146fa0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80146FA0 => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.pc = 0x80146FC8;
            }
            0x80146FC8 => {
                p.cycles += 6;
                                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0xD;
                p.pc = if b_taken { 0x80146FA0 } else { 0x80146FE0 };
                if p.cycles >= p.next_event { return; }
            }
            0x80146FE0 => {
                p.cycles += 4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80147018;
            }
            0x80146FF0 => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.pc = 0x80147018;
            }
            0x80147018 => {
                p.cycles += 6;
                                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80146FF0 } else { 0x80147030 };
                if p.cycles >= p.next_event { return; }
            }
            0x80147030 => {
                p.cycles += 16;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFE0DC));
                p.r[3] = 0u32 | 0x1;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE10C), p.r[3]);
                p.r[3] = 0u32 | 0xC000;
                p.w16(p.r[4].wrapping_add(0x000001AA), p.r[3] as u16);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE110), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE114), 0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80147070 => {
                p.cycles += 23;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE0DC));
                p.r[2] = 0x80180000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0xFFFFE0D8)) as u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[5] = p.r16(p.r[3].wrapping_add(0x000001AE)) as u32;
                p.r[18] = p.r[4].wrapping_add(0u32);
                p.w16(p.r[3].wrapping_add(0x000001A6), p.r[2] as u16);
                p.r[2] = 0u32 | 0xD;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[20] = p.r[5] & 0x7FF;
                p.pc = if b_taken { 0x8014710C } else { 0x801470CC };
            }
            0x801470CC => {
                p.cycles += 16;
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
                p.pc = if b_taken { 0x801470CC } else { 0x8014710C };
                if p.cycles >= p.next_event { return; }
            }
            0x8014710C => {
                p.cycles += 2;
                let b_taken = p.r[17] == 0u32;
                p.r[2] = if p.r[17] < 0x00000041 { 1 } else { 0 };
                p.pc = if b_taken { 0x801472F4 } else { 0x80147114 };
                if b_taken { return; }
            }
            0x80147114 => {
                p.cycles += 1;
                p.r[19] = 0u32 | 0xD;
                p.pc = 0x80147118;
            }
            0x80147118 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x80147124 } else { 0x80147120 };
            }
            0x80147120 => {
                p.cycles += 1;
                p.r[16] = 0u32 | 0x40;
                p.pc = 0x80147124;
            }
            0x80147124 => {
                p.cycles += 2;
                let b_taken = (p.r[16] as i32) <= 0;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80147150 } else { 0x8014712C };
            }
            0x8014712C => {
                p.cycles += 2;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFE0DC));
                p.pc = 0x80147134;
            }
            0x80147134 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000000)) as u32;
                p.r[18] = p.r[18].wrapping_add(0x00000002);
                p.r[3] = p.r[3].wrapping_add(0x00000002);
                p.w16(p.r[4].wrapping_add(0x000001A8), p.r[2] as u16);
                p.r[2] = if (p.r[3] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80147134 } else { 0x80147150 };
                if p.cycles >= p.next_event { return; }
            }
            0x80147150 => {
                p.cycles += 12;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE0DC));
                                p.r[4] = p.r16(p.r[3].wrapping_add(0x000001AA)) as u32;
                                p.r[2] = p.r[4] & 0xFFCF;
                p.r[4] = p.r[2] | 0x10;
                p.w16(p.r[3].wrapping_add(0x000001AA), p.r[4] as u16);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x801471A8;
            }
            0x80147180 => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.pc = 0x801471A8;
            }
            0x801471A8 => {
                p.cycles += 6;
                                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80147180 } else { 0x801471C0 };
                if p.cycles >= p.next_event { return; }
            }
            0x801471C0 => {
                p.cycles += 9;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0DC));
                                p.r[2] = p.r16(p.r[2].wrapping_add(0x000001AE)) as u32;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE0D4), 0u32);
                p.r[2] = p.r[2] & 0x400;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80147248 } else { 0x801471E4 };
                if b_taken { return; }
            }
            0x801471E4 => {
                p.cycles += 9;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0D4));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE0D4), p.r[2]);
                p.r[2] = if (p.r[2] as i32) < 5001 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80147228 } else { 0x80147208 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80147208(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80147208 => {
                p.cycles += 6;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000D98);
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0x00000DB8);
                p.r[31] = 0x80147220;
                p.pc = 0x801388A8;
                return;
            }
            0x80147220 => {
                p.cycles += 2;
                p.pc = 0x80147248;
            }
            0x80147228 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0DC));
                                p.r[2] = p.r16(p.r[2].wrapping_add(0x000001AE)) as u32;
                                p.r[2] = p.r[2] & 0x400;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801471E4 } else { 0x80147248 };
                if b_taken { return; }
            }
            0x80147248 => {
                p.cycles += 4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80147280;
            }
            0x80147258 => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.pc = 0x80147280;
            }
            0x80147280 => {
                p.cycles += 6;
                                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80147258 } else { 0x80147298 };
                if p.cycles >= p.next_event { return; }
            }
            0x80147298 => {
                p.cycles += 4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x801472D0;
            }
            0x801472A8 => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.pc = 0x801472D0;
            }
            0x801472D0 => {
                p.cycles += 6;
                                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801472A8 } else { 0x801472E8 };
                if p.cycles >= p.next_event { return; }
            }
            0x801472E8 => {
                p.cycles += 3;
                p.r[17] = p.r[17].wrapping_sub(p.r[16]);
                let b_taken = p.r[17] != 0u32;
                p.r[2] = if p.r[17] < 0x00000041 { 1 } else { 0 };
                p.pc = if b_taken { 0x80147118 } else { 0x801472F4 };
                if b_taken { return; }
            }
            0x801472F4 => {
                p.cycles += 14;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0DC));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x000001AA)) as u32;
                                p.r[4] = p.r[4] & 0xFFCF;
                p.w16(p.r[2].wrapping_add(0x000001AA), p.r[4] as u16);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x000001AE)) as u32;
                p.r[5] = p.r[20] & 0xFFFF;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE0D4), 0u32);
                p.r[2] = p.r[2] & 0x7FF;
                let b_taken = p.r[2] == p.r[5];
                p.pc = if b_taken { 0x80147390 } else { 0x8014732C };
            }
            0x8014732C => {
                p.cycles += 9;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0D4));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE0D4), p.r[2]);
                p.r[2] = if (p.r[2] as i32) < 5001 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80147370 } else { 0x80147350 };
            }
            0x80147350 => {
                p.cycles += 6;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000D98);
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0x00000DCC);
                p.r[31] = 0x80147368;
                p.pc = 0x801388A8;
                return;
            }
            0x80147368 => {
                p.cycles += 2;
                p.pc = 0x80147390;
            }
            0x80147370 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0DC));
                                p.r[2] = p.r16(p.r[2].wrapping_add(0x000001AE)) as u32;
                                p.r[2] = p.r[2] & 0x7FF;
                let b_taken = p.r[2] != p.r[5];
                p.pc = if b_taken { 0x8014732C } else { 0x80147390 };
                if p.cycles >= p.next_event { return; }
            }
            0x80147390 => {
                p.cycles += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801473B4 => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE128));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.pc = if b_taken { 0x801474BC } else { 0x801473C8 };
                if b_taken { return; }
            }
            0x801473C8 => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0xD;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80147404;
            }
            0x801473DC => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.pc = 0x80147404;
            }
            0x80147404 => {
                p.cycles += 6;
                                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0xD;
                p.pc = if b_taken { 0x801473DC } else { 0x8014741C };
                if !b_taken { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014741c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014741C => {
                p.cycles += 4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80147454;
            }
            0x8014742C => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.pc = 0x80147454;
            }
            0x80147454 => {
                p.cycles += 6;
                                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0xD;
                p.pc = if b_taken { 0x8014742C } else { 0x8014746C };
                if p.cycles >= p.next_event { return; }
            }
            0x8014746C => {
                p.cycles += 4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x801474A4;
            }
            0x8014747C => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.pc = 0x801474A4;
            }
            0x801474A4 => {
                p.cycles += 6;
                                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8014747C } else { 0x801474BC };
                if p.cycles >= p.next_event { return; }
            }
            0x801474BC => {
                p.cycles += 12;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFE0DC));
                                p.r[2] = p.r16(p.r[4].wrapping_add(0x000001AA)) as u32;
                                p.r[2] = p.r[2] & 0xFFCF;
                p.w16(p.r[4].wrapping_add(0x000001AA), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x000001AA)) as u32;
                                p.r[2] = p.r[2] & 0x30;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80147514 } else { 0x801474EC };
            }
            0x801474EC => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.pc = 0x801474F0;
            }
            0x801474F0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 3841 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80147514 } else { 0x801474FC };
            }
            0x801474FC => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x000001AA)) as u32;
                                p.r[2] = p.r[2] & 0x30;
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x801474F0 } else { 0x80147510 };
                if p.cycles >= p.next_event { return; }
            }
            0x80147510 => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.pc = 0x80147514;
            }
            0x80147514 => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE110));
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0xF0000000;
                p.pc = if b_taken { 0x80147544 } else { 0x80147528 };
            }
            0x80147528 => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE110));
                                let j_tgt = p.r[2];
                p.r[31] = 0x8014753C;
                p.pc = j_tgt;
                return;
            }
            0x8014753C => {
                p.cycles += 2;
                p.pc = 0x80147550;
            }
            0x80147544 => {
                p.cycles += 3;
                p.r[4] = p.r[4] | 0x9;
                p.r[31] = 0x80147550;
                p.r[5] = 0u32 | 0x20;
                p.pc = 0x80147C10;
                return;
            }
            0x80147550 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80147560 => {
                p.cycles += 12;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0DC));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.w16(p.r[2].wrapping_add(0x000001A6), p.r[5] as u16);
                p.r[2] = 0u32 | 0xD;
                p.w32(p.r[29].wrapping_add(0x00000004), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000000), 0u32);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000000));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[7] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x801475D0 } else { 0x80147590 };
            }
            0x80147590 => {
                p.cycles += 16;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000004));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000000));
                                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000000));
                                p.r[2] = if (p.r[2] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80147590 } else { 0x801475D0 };
                if p.cycles >= p.next_event { return; }
            }
            0x801475D0 => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0xD;
                p.w32(p.r[29].wrapping_add(0x00000004), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000000), 0u32);
                p.pc = 0x8014760C;
                return;
            }
            0x801475E4 => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000004));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000000));
                p.pc = 0x8014760C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

