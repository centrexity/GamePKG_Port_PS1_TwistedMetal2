// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80158260 {
        if v_pc >= 0x801572C8 && v_pc <= 0x80157410 { f_801572c8(p); return; }
        if v_pc >= 0x80157418 && v_pc <= 0x80157590 { f_80157418(p); return; }
        if v_pc >= 0x801575A0 && v_pc <= 0x801577D0 { f_801575a0(p); return; }
        if v_pc >= 0x801577E0 && v_pc <= 0x80157A00 { f_801577e0(p); return; }
        if v_pc >= 0x80157A10 && v_pc <= 0x80157BB4 { f_80157a10(p); return; }
        if v_pc >= 0x80157C04 && v_pc <= 0x80157EA8 { f_80157c04(p); return; }
        if v_pc >= 0x80157EB8 && v_pc <= 0x80157FAC { f_80157eb8(p); return; }
        if v_pc >= 0x80157FBC && v_pc <= 0x80158258 { f_80157fbc(p); return; }
    } else {
        if v_pc >= 0x80158260 && v_pc <= 0x801583E8 { f_80158260(p); return; }
        if v_pc >= 0x801583F8 && v_pc <= 0x801585CC { f_801583f8(p); return; }
        if v_pc >= 0x801585D4 && v_pc <= 0x8015880C { f_801585d4(p); return; }
        if v_pc >= 0x80158824 && v_pc <= 0x8015894C { f_80158824(p); return; }
        if v_pc >= 0x80158950 && v_pc <= 0x80158BB8 { f_80158950(p); return; }
        if v_pc >= 0x80158BC8 && v_pc <= 0x80158E0C { f_80158bc8(p); return; }
        if v_pc >= 0x80158E40 && v_pc <= 0x801590D4 { f_80158e40(p); return; }
        if v_pc >= 0x801590EC && v_pc <= 0x80159268 { f_801590ec(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_801572c8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801572C8 => {
                p.cycles += 2;
                p.r[31] = 0x801572D0;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8015558C;
                return;
            }
            0x801572D0 => {
                p.cycles += 4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = p.r[16] & 0xFFFF;
                p.r[31] = 0x801572E0;
                p.r[6] = 0u32 | 0x1000;
                p.pc = 0x80155444;
                return;
            }
            0x801572E0 => {
                p.cycles += 5;
                p.r[4] = 0x80180000;
                p.r[4] = p.r8(p.r[4].wrapping_add(0xFFFFF046)) as u32;
                                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x80157328 } else { 0x801572F4 };
            }
            0x801572F4 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80157300;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80145320;
                return;
            }
            0x80157300 => {
                p.cycles += 8;
                p.r[4] = 0x80180000;
                p.r[4] = p.r8(p.r[4].wrapping_add(0xFFFFF046)) as u32;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFF040), p.r[2]);
                p.r[5] = 0x80150000;
                p.r[5] = p.r[5].wrapping_add(0x0000706C);
                p.r[31] = 0x80157320;
                p.pc = 0x80145320;
                return;
            }
            0x80157320 => {
                p.cycles += 2;
                p.pc = 0x80157364;
            }
            0x80157328 => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0xFFFFF045)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80157354 } else { 0x8015733C };
            }
            0x8015733C => {
                p.cycles += 4;
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFFF03C));
                p.r[31] = 0x8015734C;
                p.pc = 0x80145320;
                return;
            }
            0x8015734C => {
                p.cycles += 2;
                p.pc = 0x80157364;
            }
            0x80157354 => {
                p.cycles += 4;
                p.r[5] = 0x80150000;
                p.r[5] = p.r[5].wrapping_add(0x000070AC);
                p.r[31] = 0x80157364;
                p.pc = 0x80145320;
                return;
            }
            0x80157364 => {
                p.cycles += 2;
                p.r[31] = 0x8015736C;
                p.pc = 0x80145E90;
                return;
            }
            0x8015736C => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                p.pc = j_tgt;
                return;
            }
            0x80157380 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80157390;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x801570FC;
                return;
            }
            0x80157390 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x801573A0 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x801573B0;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x801570FC;
                return;
            }
            0x801573B0 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x801573C0 => {
                p.cycles += 11;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFEB10));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] == p.r[3];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.pc = if b_taken { 0x801575D8 } else { 0x801573EC };
                if b_taken { return; }
            }
            0x801573EC => {
                p.cycles += 4;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFEB10), p.r[3]);
                p.r[31] = 0x801573FC;
                p.r[18] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015AD64;
                return;
            }
            0x801573FC => {
                p.cycles += 5;
                p.r[2] = 0x80200000;
                p.r[2] = (p.r16(p.r[2].wrapping_add(0xFFFFAC44)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x801575D0 } else { 0x80157410 };
                if b_taken { return; }
            }
            0x80157410 => {
                p.cycles += 2;
                p.r[20] = 0x80200000;
                p.r[20] = p.r[20].wrapping_add(0xFFFFA3C4);
                p.pc = 0x80157418;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80157418(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80157418 => {
                p.cycles += 7;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00002D48));
                p.r[2] = 0u32 | 0x1;
                p.r[2] = p.r[2] << (p.r[18] & 31);
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801575B8 } else { 0x80157434 };
                if b_taken { return; }
            }
            0x80157434 => {
                p.cycles += 5;
                p.r[2] = 0x80200000;
                p.r[2] = (p.r16(p.r[2].wrapping_add(0xFFFFAC4C)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x801575B8 } else { 0x80157448 };
                if b_taken { return; }
            }
            0x80157448 => {
                p.cycles += 2;
                p.r[19] = p.r[20].wrapping_add(0u32);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = 0x80157450;
            }
            0x80157450 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000000));
                                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000090));
                                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x80157518 } else { 0x80157470 };
            }
            0x80157470 => {
                p.cycles += 2;
                p.r[31] = 0x80157478;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80157D40;
                return;
            }
            0x80157478 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000000));
                                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000090));
                                p.r[2] = p.r[2] & 0x10;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x801574A0 } else { 0x80157498 };
            }
            0x80157498 => {
                p.cycles += 2;
                p.r[31] = 0x801574A0;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801575F8;
                return;
            }
            0x801574A0 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000000));
                                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000090));
                                p.r[2] = p.r[2] & 0x20;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x801574C8 } else { 0x801574C0 };
            }
            0x801574C0 => {
                p.cycles += 2;
                p.r[31] = 0x801574C8;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80157960;
                return;
            }
            0x801574C8 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000000));
                                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000090));
                                p.r[2] = p.r[2] & 0x40;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x801574F0 } else { 0x801574E8 };
            }
            0x801574E8 => {
                p.cycles += 2;
                p.r[31] = 0x801574F0;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801581BC;
                return;
            }
            0x801574F0 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000000));
                                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000090));
                                p.r[2] = p.r[2] & 0x80;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x80157518 } else { 0x80157510 };
            }
            0x80157510 => {
                p.cycles += 2;
                p.r[31] = 0x80157518;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801581BC;
                return;
            }
            0x80157518 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000000));
                                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000090));
                                p.r[2] = p.r[2] & 0x2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x80157540 } else { 0x80157538 };
            }
            0x80157538 => {
                p.cycles += 2;
                p.r[31] = 0x80157540;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80157C40;
                return;
            }
            0x80157540 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000000));
                                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000090));
                                p.r[2] = p.r[2] & 0x8;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x80157568 } else { 0x80157560 };
            }
            0x80157560 => {
                p.cycles += 2;
                p.r[31] = 0x80157568;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80157D6C;
                return;
            }
            0x80157568 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000000));
                                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000090));
                                p.r[2] = p.r[2] & 0x4;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x801575A0 } else { 0x80157588 };
                if b_taken { return; }
            }
            0x80157588 => {
                p.cycles += 2;
                p.r[31] = 0x80157590;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80157FF8;
                return;
            }
            0x80157590 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000000));
                                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.w32(p.r[2].wrapping_add(0x00000090), 0u32);
                p.pc = 0x801575A0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801575a0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801575A0 => {
                p.cycles += 6;
                p.r[2] = 0x80200000;
                p.r[2] = (p.r16(p.r[2].wrapping_add(0xFFFFAC4C)) as i16 as i32) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x000000AC);
                p.pc = if b_taken { 0x80157450 } else { 0x801575B8 };
                if b_taken { return; }
            }
            0x801575B8 => {
                p.cycles += 6;
                p.r[2] = 0x80200000;
                p.r[2] = (p.r16(p.r[2].wrapping_add(0xFFFFAC44)) as i16 as i32) as u32;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[20] = p.r[20].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80157418 } else { 0x801575D0 };
                if b_taken { return; }
            }
            0x801575D0 => {
                p.cycles += 2;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFEB10), 0u32);
                p.pc = 0x801575D8;
            }
            0x801575D8 => {
                p.cycles += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                p.pc = j_tgt;
                return;
            }
            0x801575F8 => {
                p.cycles += 33;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[2] = p.r[5] << 16;
                p.r[7] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[7] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[7]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[7]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[4] << 16;
                p.r[8] = ((p.r[3] as i32) >> 16) as u32;
                p.r[6] = 0x80200000;
                p.r[6] = p.r[6].wrapping_add(0xFFFFA3C4);
                p.r[3] = p.r[8] << 2;
                p.r[19] = p.r[3].wrapping_add(p.r[6]);
                p.r[2] = p.r[2].wrapping_sub(p.r[7]);
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[17] = p.r[2] << 2;
                p.r[21] = p.r[4].wrapping_add(0u32);
                p.r[18] = p.r[17].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000098));
                p.r[6] = (p.r16(p.r[18].wrapping_add(0x00000042)) as i16 as i32) as u32;
                p.r[20] = p.r[5].wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[18].wrapping_add(0x00000098), p.r[2]);
                let b_taken = (p.r[6] as i32) <= 0;
                p.r[3] = p.r[6].wrapping_add(0u32);
                p.pc = if b_taken { 0x801577A0 } else { 0x8015767C };
            }
            0x8015767C => {
                p.cycles += 3;
                p.op_divu(p.r[2], p.r[6]);
                let b_taken = p.r[6] != 0u32;
                p.pc = if b_taken { 0x8015768C } else { 0x80157688 };
            }
            0x80157688 => {
                p.cycles += 1;
                p.on_break(0x80157688);
                return;
            }
            0x8015768C => {
                p.cycles += 4;
                p.r[2] = p.hi;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[20] << 16;
                p.pc = if b_taken { 0x80157920 } else { 0x8015769C };
                if b_taken { return; }
            }
            0x8015769C => {
                p.cycles += 4;
                p.r[2] = (p.r16(p.r[18].wrapping_add(0x0000003E)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x801578B0 } else { 0x801576AC };
                if b_taken { return; }
            }
            0x801576AC => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000040)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[18].wrapping_add(0x00000040), p.r[2] as u16);
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                p.r[2] = p.r[7] << 8;
                p.pc = if b_taken { 0x80157768 } else { 0x801576C8 };
            }
            0x801576C8 => {
                p.cycles += 5;
                p.r[16] = p.r[2] | p.r[8];
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x801576DC;
                p.r[6] = p.r[29].wrapping_add(0x00000012);
                p.pc = 0x8015B9EC;
                return;
            }
            0x801576DC => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000010)) as u32;
                                p.r[5] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 128 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[17] = p.r[21] << 16;
                p.pc = if b_taken { 0x8015770C } else { 0x801576F4 };
            }
            0x801576F4 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000012)) as u32;
                                p.r[6] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = if (p.r[6] as i32) < 128 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x80157814 } else { 0x8015770C };
                if b_taken { return; }
            }
            0x8015770C => {
                p.cycles += 9;
                p.r[16] = p.r[20] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.r[4] = p.r[16] << 8;
                p.r[17] = ((p.r[17] as i32) >> 16) as u32;
                p.r[4] = p.r[4] | p.r[17];
                p.r[5] = 0u32 | 0x7F;
                p.r[6] = 0u32 | 0x7F;
                p.r[31] = 0x80157730;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015B86C;
                return;
            }
            0x80157730 => {
                p.cycles += 14;
                p.r[2] = p.r[16] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[17] = p.r[17] << 2;
                p.r[1] = 0x80200000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFA3C4);
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.pc = 0x801578A0;
                return;
            }
            0x80157768 => {
                p.cycles += 6;
                p.r[4] = p.r[7] << 8;
                p.r[4] = p.r[4] | p.r[8];
                p.r[5] = 0u32 | 0x7F;
                p.r[6] = 0u32 | 0x7F;
                p.r[31] = 0x80157780;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015B86C;
                return;
            }
            0x80157780 => {
                p.cycles += 8;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000000));
                                p.r[3] = p.r[17].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000090));
                p.r[4] = 0u32.wrapping_add(0xFFFFFFEF);
                p.r[2] = p.r[2] & p.r[4];
                p.w32(p.r[3].wrapping_add(0x00000090), p.r[2]);
                p.pc = 0x801578B0;
                return;
            }
            0x801577A0 => {
                p.cycles += 4;
                p.r[2] = (p.r16(p.r[18].wrapping_add(0x0000003E)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = p.r[7] << 8;
                p.pc = if b_taken { 0x801578B0 } else { 0x801577B0 };
                if b_taken { return; }
            }
            0x801577B0 => {
                p.cycles += 8;
                p.r[16] = p.r[2] | p.r[8];
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000040)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = p.r[29].wrapping_add(0x00000012);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[31] = 0x801577D0;
                p.w16(p.r[18].wrapping_add(0x00000040), p.r[2] as u16);
                p.pc = 0x8015B9EC;
                return;
            }
            0x801577D0 => {
                p.cycles += 4;
                p.r[2] = (p.r16(p.r[18].wrapping_add(0x00000040)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) < 0;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x80157884 } else { 0x801577E0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801577e0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801577E0 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000010)) as u32;
                p.r[6] = (p.r16(p.r[18].wrapping_add(0x00000042)) as i16 as i32) as u32;
                                p.r[5] = p.r[2].wrapping_sub(p.r[6]);
                p.r[2] = if (p.r[5] as i32) < 128 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80157824 } else { 0x801577FC };
            }
            0x801577FC => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000012)) as u32;
                                p.r[6] = p.r[2].wrapping_sub(p.r[6]);
                p.r[2] = if (p.r[6] as i32) < 128 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[16] = p.r[20] << 16;
                p.pc = if b_taken { 0x80157828 } else { 0x80157814 };
            }
            0x80157814 => {
                p.cycles += 2;
                p.r[31] = 0x8015781C;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015B86C;
                return;
            }
            0x8015781C => {
                p.cycles += 2;
                p.pc = 0x801578B0;
            }
            0x80157824 => {
                p.cycles += 1;
                p.r[16] = p.r[20] << 16;
                p.pc = 0x80157828;
            }
            0x80157828 => {
                p.cycles += 9;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.r[4] = p.r[16] << 8;
                p.r[17] = p.r[21] << 16;
                p.r[17] = ((p.r[17] as i32) >> 16) as u32;
                p.r[4] = p.r[4] | p.r[17];
                p.r[5] = 0u32 | 0x7F;
                p.r[6] = 0u32 | 0x7F;
                p.r[31] = 0x8015784C;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015B86C;
                return;
            }
            0x8015784C => {
                p.cycles += 14;
                p.r[2] = p.r[16] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[17] = p.r[17] << 2;
                p.r[1] = 0x80200000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFA3C4);
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.pc = 0x801578A0;
            }
            0x80157884 => {
                p.cycles += 4;
                p.r[5] = 0u32 | 0x7F;
                p.r[6] = 0u32 | 0x7F;
                p.r[31] = 0x80157894;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015B86C;
                return;
            }
            0x80157894 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000000));
                                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.pc = 0x801578A0;
            }
            0x801578A0 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000090));
                p.r[4] = 0u32.wrapping_add(0xFFFFFFEF);
                p.r[3] = p.r[3] & p.r[4];
                p.w32(p.r[2].wrapping_add(0x00000090), p.r[3]);
                p.pc = 0x801578B0;
            }
            0x801578B0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000098));
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[20] << 16;
                p.pc = if b_taken { 0x801578D0 } else { 0x801578C0 };
            }
            0x801578C0 => {
                p.cycles += 4;
                p.r[2] = (p.r16(p.r[18].wrapping_add(0x00000040)) as i16 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[20] << 16;
                p.pc = if b_taken { 0x80157920 } else { 0x801578D0 };
            }
            0x801578D0 => {
                p.cycles += 20;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[21] << 16;
                p.r[3] = ((p.r[3] as i32) >> 14) as u32;
                p.r[1] = 0x80200000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFA3C4);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000090));
                p.r[4] = 0u32.wrapping_add(0xFFFFFFEF);
                p.r[3] = p.r[3] & p.r[4];
                p.w32(p.r[2].wrapping_add(0x00000090), p.r[3]);
                p.r[2] = p.r[20] << 16;
                p.pc = 0x80157920;
            }
            0x80157920 => {
                p.cycles += 7;
                p.r[2] = ((p.r[2] as i32) >> 8) as u32;
                p.r[4] = p.r[21] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[4] = p.r[2] | p.r[4];
                p.r[5] = p.r[18].wrapping_add(0x00000078);
                p.r[31] = 0x8015793C;
                p.r[6] = p.r[18].wrapping_add(0x0000007A);
                p.pc = 0x8015B9EC;
                return;
            }
            0x8015793C => {
                p.cycles += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                p.pc = j_tgt;
                return;
            }
            0x80157960 => {
                p.cycles += 32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[2] = p.r[5] << 16;
                p.r[7] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[7] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[7]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[7]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[4] << 16;
                p.r[8] = ((p.r[3] as i32) >> 16) as u32;
                p.r[6] = 0x80200000;
                p.r[6] = p.r[6].wrapping_add(0xFFFFA3C4);
                p.r[3] = p.r[8] << 2;
                p.r[17] = p.r[3].wrapping_add(p.r[6]);
                p.r[2] = p.r[2].wrapping_sub(p.r[7]);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[16] = p.r[2] << 2;
                p.r[20] = p.r[4].wrapping_add(0u32);
                p.r[18] = p.r[16].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000098));
                p.r[6] = (p.r16(p.r[18].wrapping_add(0x00000042)) as i16 as i32) as u32;
                p.r[19] = p.r[5].wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[18].wrapping_add(0x00000098), p.r[2]);
                let b_taken = (p.r[6] as i32) <= 0;
                p.r[3] = p.r[6].wrapping_add(0u32);
                p.pc = if b_taken { 0x80157A6C } else { 0x801579E0 };
                if b_taken { return; }
            }
            0x801579E0 => {
                p.cycles += 3;
                p.op_divu(p.r[2], p.r[6]);
                let b_taken = p.r[6] != 0u32;
                p.pc = if b_taken { 0x801579F0 } else { 0x801579EC };
            }
            0x801579EC => {
                p.cycles += 1;
                p.on_break(0x801579EC);
                return;
            }
            0x801579F0 => {
                p.cycles += 4;
                p.r[2] = p.hi;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[19] << 16;
                p.pc = if b_taken { 0x80157C04 } else { 0x80157A00 };
                if b_taken { return; }
            }
            0x80157A00 => {
                p.cycles += 4;
                p.r[2] = (p.r16(p.r[18].wrapping_add(0x0000003E)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x80157B94 } else { 0x80157A10 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80157a10(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80157A10 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000040)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[18].wrapping_add(0x00000040), p.r[2] as u16);
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                p.r[2] = p.r[7] << 8;
                p.pc = if b_taken { 0x80157B60 } else { 0x80157A2C };
            }
            0x80157A2C => {
                p.cycles += 5;
                p.r[16] = p.r[2] | p.r[8];
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x80157A40;
                p.r[6] = p.r[29].wrapping_add(0x00000012);
                p.pc = 0x8015B9EC;
                return;
            }
            0x80157A40 => {
                p.cycles += 4;
                p.r[5] = p.r16(p.r[29].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[5] == 0u32;
                p.pc = if b_taken { 0x80157AF0 } else { 0x80157A50 };
            }
            0x80157A50 => {
                p.cycles += 4;
                p.r[6] = p.r16(p.r[29].wrapping_add(0x00000012)) as u32;
                                let b_taken = p.r[6] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x80157AF0 } else { 0x80157A60 };
            }
            0x80157A60 => {
                p.cycles += 3;
                p.r[5] = p.r[5].wrapping_add(0xFFFFFFFF);
                p.r[6] = p.r[6].wrapping_add(0xFFFFFFFF);
                p.pc = 0x80157AE0;
            }
            0x80157A6C => {
                p.cycles += 4;
                p.r[2] = (p.r16(p.r[18].wrapping_add(0x0000003E)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x80157B94 } else { 0x80157A7C };
            }
            0x80157A7C => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000040)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[18].wrapping_add(0x00000040), p.r[2] as u16);
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                p.r[2] = p.r[7] << 8;
                p.pc = if b_taken { 0x80157B60 } else { 0x80157A98 };
            }
            0x80157A98 => {
                p.cycles += 5;
                p.r[16] = p.r[2] | p.r[8];
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x80157AAC;
                p.r[6] = p.r[29].wrapping_add(0x00000012);
                p.pc = 0x8015B9EC;
                return;
            }
            0x80157AAC => {
                p.cycles += 6;
                p.r[3] = (p.r16(p.r[18].wrapping_add(0x00000042)) as i16 as i32) as u32;
                p.r[5] = p.r16(p.r[29].wrapping_add(0x00000010)) as u32;
                p.r[4] = 0u32.wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[5] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80157AF0 } else { 0x80157AC4 };
            }
            0x80157AC4 => {
                p.cycles += 5;
                p.r[6] = p.r16(p.r[29].wrapping_add(0x00000012)) as u32;
                                p.r[2] = if (p.r[6] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x80157AF0 } else { 0x80157AD8 };
            }
            0x80157AD8 => {
                p.cycles += 2;
                p.r[5] = p.r[5].wrapping_add(p.r[3]);
                p.r[6] = p.r[6].wrapping_add(p.r[3]);
                p.pc = 0x80157AE0;
            }
            0x80157AE0 => {
                p.cycles += 2;
                p.r[31] = 0x80157AE8;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015B86C;
                return;
            }
            0x80157AE8 => {
                p.cycles += 2;
                p.pc = 0x80157B94;
            }
            0x80157AF0 => {
                p.cycles += 10;
                p.r[16] = p.r[19] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.r[4] = p.r[16] << 8;
                p.r[17] = p.r[20] << 16;
                p.r[17] = ((p.r[17] as i32) >> 16) as u32;
                p.r[4] = p.r[4] | p.r[17];
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80157B18;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015B86C;
                return;
            }
            0x80157B18 => {
                p.cycles += 18;
                p.r[2] = p.r[16] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[17] = p.r[17] << 2;
                p.r[1] = 0x80200000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFA3C4);
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000090));
                p.r[4] = 0u32.wrapping_add(0xFFFFFFDF);
                p.r[3] = p.r[3] & p.r[4];
                p.w32(p.r[2].wrapping_add(0x00000090), p.r[3]);
                p.pc = 0x80157B94;
            }
            0x80157B60 => {
                p.cycles += 6;
                p.r[4] = p.r[7] << 8;
                p.r[4] = p.r[4] | p.r[8];
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80157B78;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015B86C;
                return;
            }
            0x80157B78 => {
                p.cycles += 7;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000000));
                                p.r[3] = p.r[16].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000090));
                p.r[4] = 0u32.wrapping_add(0xFFFFFFDF);
                p.r[2] = p.r[2] & p.r[4];
                p.w32(p.r[3].wrapping_add(0x00000090), p.r[2]);
                p.pc = 0x80157B94;
            }
            0x80157B94 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000098));
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[19] << 16;
                p.pc = if b_taken { 0x80157BB4 } else { 0x80157BA4 };
            }
            0x80157BA4 => {
                p.cycles += 4;
                p.r[2] = (p.r16(p.r[18].wrapping_add(0x00000040)) as i16 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[19] << 16;
                p.pc = if b_taken { 0x80157C04 } else { 0x80157BB4 };
                if b_taken { return; }
            }
            0x80157BB4 => {
                p.cycles += 20;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[20] << 16;
                p.r[3] = ((p.r[3] as i32) >> 14) as u32;
                p.r[1] = 0x80200000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFA3C4);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000090));
                p.r[4] = 0u32.wrapping_add(0xFFFFFFDF);
                p.r[3] = p.r[3] & p.r[4];
                p.w32(p.r[2].wrapping_add(0x00000090), p.r[3]);
                p.r[2] = p.r[19] << 16;
                p.pc = 0x80157C04;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80157c04(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80157C04 => {
                p.cycles += 7;
                p.r[2] = ((p.r[2] as i32) >> 8) as u32;
                p.r[4] = p.r[20] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[4] = p.r[2] | p.r[4];
                p.r[5] = p.r[18].wrapping_add(0x00000078);
                p.r[31] = 0x80157C20;
                p.r[6] = p.r[18].wrapping_add(0x0000007A);
                p.pc = 0x8015B9EC;
                return;
            }
            0x80157C20 => {
                p.cycles += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                p.pc = j_tgt;
                return;
            }
            0x80157C40 => {
                p.cycles += 25;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[16] = p.r[5] << 1;
                p.r[16] = p.r[16].wrapping_add(p.r[5]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_sub(p.r[5]);
                p.r[16] = p.r[16] << 2;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = 0x80200000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFA3C4);
                p.r[18] = p.r[4] << 2;
                p.r[18] = p.r[18].wrapping_add(p.r[2]);
                p.r[16] = p.r[16].wrapping_sub(p.r[5]);
                p.r[16] = p.r[16] << 2;
                p.r[17] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[5] = p.r[5] << 8;
                p.r[4] = p.r[5] | p.r[4];
                p.r[31] = 0x80157CA4;
                p.r[17] = p.r[16].wrapping_add(p.r[17]);
                p.pc = 0x8015BB04;
                return;
            }
            0x80157CA4 => {
                p.cycles += 14;
                p.w8(p.r[17].wrapping_add(0x0000002B), 0u32 as u8);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000090));
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFD);
                p.r[2] = p.r[2] & p.r[3];
                p.w32(p.r[16].wrapping_add(0x00000090), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                p.pc = j_tgt;
                return;
            }
            0x80157CDC => {
                p.cycles += 25;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[4] = p.r[4] << 16;
                p.r[3] = 0x80200000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFA3C4);
                p.r[4] = ((p.r[4] as i32) >> 14) as u32;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[2].wrapping_add(p.r[3]);
                p.w8(p.r[3].wrapping_add(0x0000002B), 0u32 as u8);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000090));
                p.r[4] = 0u32.wrapping_add(0xFFFFFEFF);
                p.r[3] = p.r[3] & p.r[4];
                let j_tgt = p.r[31];
                p.w32(p.r[2].wrapping_add(0x00000090), p.r[3]);
                p.pc = j_tgt;
                return;
            }
            0x80157D40 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80157D5C;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x8015DAF8;
                return;
            }
            0x80157D5C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x80157D6C => {
                p.cycles += 26;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[4] = p.r[4] << 16;
                p.r[3] = 0x80200000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFA3C4);
                p.r[4] = ((p.r[4] as i32) >> 14) as u32;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                p.r[6] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0u32 | 0x1;
                p.r[6] = p.r[2].wrapping_add(p.r[6]);
                p.w8(p.r[6].wrapping_add(0x0000002B), p.r[3] as u8);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000090));
                p.r[4] = 0u32.wrapping_add(0xFFFFFFF7);
                p.r[3] = p.r[3] & p.r[4];
                let j_tgt = p.r[31];
                p.w32(p.r[2].wrapping_add(0x00000090), p.r[3]);
                p.pc = j_tgt;
                return;
            }
            0x80157DD4 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[31] = 0x80157DE8;
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.pc = 0x80145E00;
                return;
            }
            0x80157DE8 => {
                p.cycles += 4;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r[16] & 0x1000;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80157E14 } else { 0x80157DF8 };
            }
            0x80157DF8 => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFF038), p.r[2]);
                p.r[2] = p.r[16] & 0xFFF;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFF034), p.r[2]);
                p.pc = 0x80157E24;
            }
            0x80157E14 => {
                p.cycles += 4;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFF038), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFF034), p.r[16]);
                p.pc = 0x80157E24;
            }
            0x80157E24 => {
                p.cycles += 6;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFF034));
                                p.r[2] = if (p.r[3] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x5;
                p.pc = if b_taken { 0x80157F30 } else { 0x80157E3C };
                if b_taken { return; }
            }
            0x80157E3C => {
                p.cycles += 3;
                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x3C;
                p.pc = if b_taken { 0x80157F20 } else { 0x80157E48 };
                if b_taken { return; }
            }
            0x80157E48 => {
                p.cycles += 8;
                p.r[2] = p.r[3] << 2;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(0x0000110C);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00000000));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x80157E68 => {
                p.cycles += 6;
                p.r[3] = 0u32 | 0x32;
                p.r[1] = 0x80200000;
                p.w32(p.r[1].wrapping_add(0xFFFF8AA0), p.r[3]);
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x5;
                p.pc = if b_taken { 0x80157EA8 } else { 0x80157E80 };
            }
            0x80157E80 => {
                p.cycles += 4;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFF034), p.r[3]);
                p.pc = 0x80157F38;
                return;
            }
            0x80157E90 => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0x3C;
                p.r[1] = 0x80200000;
                p.w32(p.r[1].wrapping_add(0xFFFF8AA0), p.r[2]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x80157EA8 } else { 0x80157EA4 };
            }
            0x80157EA4 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x5;
                p.pc = 0x80157EA8;
            }
            0x80157EA8 => {
                p.cycles += 4;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFF034), p.r[2]);
                p.pc = 0x80157F38;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80157eb8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80157EB8 => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0x78;
                p.r[1] = 0x80200000;
                p.w32(p.r[1].wrapping_add(0xFFFF8AA0), p.r[2]);
                p.pc = 0x80157F38;
            }
            0x80157ECC => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0xF0;
                p.r[1] = 0x80200000;
                p.w32(p.r[1].wrapping_add(0xFFFF8AA0), p.r[2]);
                p.pc = 0x80157F38;
            }
            0x80157EE0 => {
                p.cycles += 2;
                let b_taken = p.r[4] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80157F1C } else { 0x80157EE8 };
            }
            0x80157EE8 => {
                p.cycles += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x32;
                p.pc = if b_taken { 0x80157F0C } else { 0x80157EF0 };
            }
            0x80157EF0 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x3C;
                p.pc = 0x80157F20;
            }
            0x80157EF8 => {
                p.cycles += 2;
                let b_taken = p.r[4] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80157F1C } else { 0x80157F00 };
            }
            0x80157F00 => {
                p.cycles += 2;
                let b_taken = p.r[4] != p.r[2];
                p.r[2] = 0u32 | 0x3C;
                p.pc = if b_taken { 0x80157F20 } else { 0x80157F08 };
            }
            0x80157F08 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x32;
                p.pc = 0x80157F0C;
            }
            0x80157F0C => {
                p.cycles += 4;
                p.r[1] = 0x80200000;
                p.w32(p.r[1].wrapping_add(0xFFFF8AA0), p.r[2]);
                p.pc = 0x80157F38;
            }
            0x80157F1C => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x3C;
                p.pc = 0x80157F20;
            }
            0x80157F20 => {
                p.cycles += 4;
                p.r[1] = 0x80200000;
                p.w32(p.r[1].wrapping_add(0xFFFF8AA0), p.r[2]);
                p.pc = 0x80157F38;
            }
            0x80157F30 => {
                p.cycles += 2;
                p.r[1] = 0x80200000;
                p.w32(p.r[1].wrapping_add(0xFFFF8AA0), p.r[3]);
                p.pc = 0x80157F38;
            }
            0x80157F38 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x80157F48 => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFF038));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.pc = if b_taken { 0x80157FE8 } else { 0x80157F5C };
                if b_taken { return; }
            }
            0x80157F5C => {
                p.cycles += 4;
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0xFFFFF045), 0u32 as u8);
                p.r[31] = 0x80157F6C;
                p.pc = 0x80145E80;
                return;
            }
            0x80157F6C => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0xFFFFF044)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80157F98 } else { 0x80157F80 };
            }
            0x80157F80 => {
                p.cycles += 2;
                p.r[31] = 0x80157F88;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80145380;
                return;
            }
            0x80157F88 => {
                p.cycles += 4;
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0xFFFFF044), 0u32 as u8);
                p.pc = 0x80157FD4;
                return;
            }
            0x80157F98 => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0xFFFFF046)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x6;
                p.pc = if b_taken { 0x80157FCC } else { 0x80157FAC };
                if b_taken { return; }
            }
            0x80157FAC => {
                p.cycles += 4;
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFFF040));
                p.r[31] = 0x80157FBC;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80145320;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80157fbc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80157FBC => {
                p.cycles += 4;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFF040), 0u32);
                p.pc = 0x80157FD4;
            }
            0x80157FCC => {
                p.cycles += 2;
                p.r[31] = 0x80157FD4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80145320;
                return;
            }
            0x80157FD4 => {
                p.cycles += 2;
                p.r[31] = 0x80157FDC;
                p.pc = 0x80145E90;
                return;
            }
            0x80157FDC => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xFF;
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0xFFFFF046), p.r[2] as u8);
                p.pc = 0x80157FE8;
            }
            0x80157FE8 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x80157FF8 => {
                p.cycles += 47;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[3] = p.r[5] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = 0x80200000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFA3C4);
                p.r[8] = p.r[4] << 2;
                p.r[8] = p.r[8].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[8].wrapping_add(0x00000000));
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                p.r[3] = p.r[3] << 2;
                p.r[16] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000090));
                p.r[6] = 0u32.wrapping_add(0xFFFFFFFE);
                p.r[2] = p.r[2] & p.r[6];
                p.w32(p.r[16].wrapping_add(0x00000090), p.r[2]);
                p.r[6] = p.r32(p.r[8].wrapping_add(0x00000000));
                                p.r[6] = p.r[3].wrapping_add(p.r[6]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000090));
                p.r[7] = 0u32.wrapping_add(0xFFFFFFFD);
                p.r[2] = p.r[2] & p.r[7];
                p.w32(p.r[6].wrapping_add(0x00000090), p.r[2]);
                p.r[6] = p.r32(p.r[8].wrapping_add(0x00000000));
                                p.r[6] = p.r[3].wrapping_add(p.r[6]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000090));
                p.r[7] = 0u32.wrapping_add(0xFFFFFFF7);
                p.r[2] = p.r[2] & p.r[7];
                p.w32(p.r[6].wrapping_add(0x00000090), p.r[2]);
                p.r[2] = p.r32(p.r[8].wrapping_add(0x00000000));
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000090));
                p.r[5] = p.r[5] << 8;
                p.r[4] = p.r[5] | p.r[4];
                p.r[2] = p.r[2] | 0x4;
                p.r[31] = 0x801580B4;
                p.w32(p.r[3].wrapping_add(0x00000090), p.r[2]);
                p.pc = 0x8015BB04;
                return;
            }
            0x801580B4 => {
                p.cycles += 30;
                p.w8(p.r[16].wrapping_add(0x0000002B), 0u32 as u8);
                p.w32(p.r[16].wrapping_add(0x00000080), 0u32);
                p.w8(p.r[16].wrapping_add(0x00000027), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000013), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000014), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000029), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000015), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000016), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x0000002A), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000012), 0u32 as u8);
                p.w16(p.r[16].wrapping_add(0x00000048), 0u32 as u16);
                p.w8(p.r[16].wrapping_add(0x00000027), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000028), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000010), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000011), 0u32 as u8);
                p.r[8] = 0u32.wrapping_add(0u32);
                p.r[11] = 0u32 | 0x40;
                p.r[10] = 0u32 | 0x7F;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000007C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000084));
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000072)) as u32;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[9] = p.r[16].wrapping_add(0u32);
                p.r[7] = p.r[16].wrapping_add(0u32);
                p.w32(p.r[16].wrapping_add(0x00000088), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x0000008C), p.r[3]);
                p.w16(p.r[16].wrapping_add(0x00000070), p.r[4] as u16);
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[5]);
                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[6]);
                p.pc = 0x8015812C;
            }
            0x8015812C => {
                p.cycles += 8;
                p.w8(p.r[7].wrapping_add(0x0000002C), p.r[8] as u8);
                p.w8(p.r[7].wrapping_add(0x00000017), p.r[11] as u8);
                p.w16(p.r[9].wrapping_add(0x0000004E), p.r[10] as u16);
                p.r[9] = p.r[9].wrapping_add(0x00000002);
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[2] = if (p.r[8] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = p.r[7].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8015812C } else { 0x8015814C };
                if p.cycles >= p.next_event { return; }
            }
            0x8015814C => {
                p.cycles += 7;
                p.r[2] = 0u32 | 0x7F;
                p.w16(p.r[16].wrapping_add(0x00000078), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x0000007A), p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x80158168 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[31] = 0x80158180;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80157FF8;
                return;
            }
            0x80158180 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x80158190 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x801581AC;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80157FF8;
                return;
            }
            0x801581AC => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x801581BC => {
                p.cycles += 22;
                p.r[6] = p.r[5] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.r[2] = p.r[6] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[4] << 16;
                p.r[3] = ((p.r[3] as i32) >> 14) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.r[1] = 0x80200000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFA3C4);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.r[2] = p.r[2] << 2;
                p.r[6] = p.r[4].wrapping_add(0u32);
                p.r[7] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000A0));
                p.r[8] = (p.r16(p.r[7].wrapping_add(0x00000044)) as i16 as i32) as u32;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[8] as i32) <= 0;
                p.w32(p.r[7].wrapping_add(0x000000A0), p.r[2]);
                p.pc = if b_taken { 0x80158260 } else { 0x80158214 };
                if b_taken { return; }
            }
            0x80158214 => {
                p.cycles += 3;
                p.op_divu(p.r[2], p.r[8]);
                let b_taken = p.r[8] != 0u32;
                p.pc = if b_taken { 0x80158224 } else { 0x80158220 };
            }
            0x80158220 => {
                p.cycles += 1;
                p.on_break(0x80158220);
                return;
            }
            0x80158224 => {
                p.cycles += 4;
                p.r[2] = p.hi;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8015839C } else { 0x80158234 };
                if b_taken { return; }
            }
            0x80158234 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[7].wrapping_add(0x0000008C));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x000000A4));
                                p.r[2] = if p.r[4] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x80158258 } else { 0x8015824C };
            }
            0x8015824C => {
                p.cycles += 3;
                p.r[2] = if p.r[3] < p.r[4] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x801582A8 } else { 0x80158258 };
                if b_taken { return; }
            }
            0x80158258 => {
                p.cycles += 2;
                p.w32(p.r[7].wrapping_add(0x0000008C), p.r[2]);
                p.pc = 0x801582A8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80158260(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80158260 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[7].wrapping_add(0x0000008C));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x000000A4));
                                p.r[2] = if p.r[4] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[8].wrapping_add(p.r[3]);
                p.pc = if b_taken { 0x80158284 } else { 0x80158278 };
            }
            0x80158278 => {
                p.cycles += 3;
                p.w32(p.r[7].wrapping_add(0x0000008C), p.r[2]);
                p.r[2] = if p.r[2] < p.r[4] { 1 } else { 0 };
                p.pc = 0x8015829C;
            }
            0x80158284 => {
                p.cycles += 3;
                p.r[2] = if p.r[3] < p.r[4] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3].wrapping_sub(p.r[8]);
                p.pc = if b_taken { 0x801582A8 } else { 0x80158290 };
            }
            0x80158290 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[7].wrapping_add(0x000000A4));
                p.w32(p.r[7].wrapping_add(0x0000008C), p.r[2]);
                p.r[2] = if p.r[4] < p.r[2] { 1 } else { 0 };
                p.pc = 0x8015829C;
            }
            0x8015829C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801582A8 } else { 0x801582A4 };
            }
            0x801582A4 => {
                p.cycles += 1;
                p.w32(p.r[7].wrapping_add(0x0000008C), p.r[4]);
                p.pc = 0x801582A8;
            }
            0x801582A8 => {
                p.cycles += 18;
                p.r[3] = (p.r16(p.r[7].wrapping_add(0x0000004A)) as i16 as i32) as u32;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x0000008C));
                                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = 0x80200000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFF8AA0));
                                p.r[3] = p.r[2] << 4;
                p.r[4] = p.lo;
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[2] = p.r[4] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 1;
                p.op_divu(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x801582F4 } else { 0x801582F0 };
            }
            0x801582F0 => {
                p.cycles += 1;
                p.on_break(0x801582F0);
                return;
            }
            0x801582F4 => {
                p.cycles += 6;
                p.r[2] = p.lo;
                                p.w16(p.r[7].wrapping_add(0x00000070), p.r[2] as u16);
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80158310 } else { 0x8015830C };
            }
            0x8015830C => {
                p.cycles += 1;
                p.w16(p.r[7].wrapping_add(0x00000070), p.r[2] as u16);
                p.pc = 0x80158310;
            }
            0x80158310 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000A0));
                                let b_taken = p.r[2] == 0u32;
                p.r[6] = p.r[6] << 16;
                p.pc = if b_taken { 0x80158334 } else { 0x80158320 };
            }
            0x80158320 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[7].wrapping_add(0x0000008C));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000A4));
                                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x8015839C } else { 0x80158334 };
            }
            0x80158334 => {
                p.cycles += 26;
                p.r[3] = p.r[5] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[4] = 0x80200000;
                p.r[4] = p.r[4].wrapping_add(0xFFFFA3C4);
                p.r[6] = ((p.r[6] as i32) >> 14) as u32;
                p.r[6] = p.r[6].wrapping_add(p.r[4]);
                p.r[5] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[5] = p.r[2].wrapping_add(p.r[5]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000090));
                p.r[4] = 0u32.wrapping_add(0xFFFFFFBF);
                p.r[3] = p.r[3] & p.r[4];
                p.w32(p.r[5].wrapping_add(0x00000090), p.r[3]);
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000090));
                p.r[4] = 0u32.wrapping_add(0xFFFFFF7F);
                p.r[3] = p.r[3] & p.r[4];
                p.w32(p.r[2].wrapping_add(0x00000090), p.r[3]);
                p.pc = 0x8015839C;
            }
            0x8015839C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801583A4 => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0x1;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0xFFFFB93C), p.r[2] as u16);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801583B8 => {
                p.cycles += 4;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0xFFFFB93C), 0u32 as u16);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801583C8 => {
                p.cycles += 4;
                p.r[3] = p.r[4] & 0xFF;
                p.r[2] = if p.r[3] < 0x00000019 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801583E0 } else { 0x801583D8 };
            }
            0x801583D8 => {
                p.cycles += 2;
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x801583E8 } else { 0x801583E0 };
            }
            0x801583E0 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0xFF;
                p.pc = 0x801583F8;
                return;
            }
            0x801583E8 => {
                p.cycles += 4;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002D10), p.r[4] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002D10)) as u32;
                p.pc = 0x801583F8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801583f8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801583F8 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80158400 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = 0u32 | 0x63;
                p.r[11] = 0u32 | 0xFFFF;
                p.r[10] = 0u32.wrapping_add(0u32);
                p.r[8] = 0u32.wrapping_add(0u32);
                p.r[12] = 0x801B0000;
                p.r[12] = p.r8(p.r[12].wrapping_add(0x00002D5F)) as u32;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002D10)) as u32;
                p.r[9] = 0u32 | 0x63;
                let b_taken = p.r[2] == 0u32;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80158594 } else { 0x80158438 };
            }
            0x80158438 => {
                p.cycles += 1;
                p.r[2] = p.r[7] & 0xFF;
                p.pc = 0x8015843C;
            }
            0x8015843C => {
                p.cycles += 12;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053B3);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[7] & 0xFF;
                p.pc = if b_taken { 0x80158490 } else { 0x8015846C };
            }
            0x8015846C => {
                p.cycles += 7;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x0000539E);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[7] & 0xFF;
                p.pc = if b_taken { 0x80158490 } else { 0x80158488 };
            }
            0x80158488 => {
                p.cycles += 2;
                p.r[16] = p.r[7].wrapping_add(0u32);
                p.pc = 0x80158594;
            }
            0x80158490 => {
                p.cycles += 13;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053B0);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[6] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[4] = p.r[12] & 0xFFFF;
                p.r[2] = if (p.r[6] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[6].wrapping_add(0u32);
                p.pc = if b_taken { 0x801584F4 } else { 0x801584C4 };
            }
            0x801584C4 => {
                p.cycles += 12;
                p.r[12] = p.r[5].wrapping_add(0u32);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x0000539E);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[11] = p.r16(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x0000539A);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[8] = p.r16(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[9] = p.r[7].wrapping_add(0u32);
                p.r[10] = 0u32 | 0x1;
                p.pc = 0x80158578;
            }
            0x801584F4 => {
                p.cycles += 2;
                let b_taken = p.r[6] != p.r[4];
                p.r[4] = p.r[11] & 0xFFFF;
                p.pc = if b_taken { 0x80158578 } else { 0x801584FC };
            }
            0x801584FC => {
                p.cycles += 8;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x0000539E);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[5] = p.r16(p.r[1].wrapping_add(0x00000000)) as u32;
                                p.r[2] = if p.r[5] < p.r[4] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[10] = p.r[10].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x80158544 } else { 0x8015851C };
            }
            0x8015851C => {
                p.cycles += 10;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x0000539E);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[11] = p.r16(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x0000539A);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[8] = p.r16(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[9] = p.r[7].wrapping_add(0u32);
                p.pc = 0x80158578;
            }
            0x80158544 => {
                p.cycles += 2;
                let b_taken = p.r[5] != p.r[4];
                p.pc = if b_taken { 0x80158578 } else { 0x8015854C };
            }
            0x8015854C => {
                p.cycles += 9;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x0000539A);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00000000)) as i16 as i32) as u32;
                                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[8] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80158578 } else { 0x80158570 };
            }
            0x80158570 => {
                p.cycles += 2;
                p.r[8] = p.r[3].wrapping_add(0u32);
                p.r[9] = p.r[7].wrapping_add(0u32);
                p.pc = 0x80158578;
            }
            0x80158578 => {
                p.cycles += 7;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00002D10)) as u32;
                p.r[7] = p.r[7].wrapping_add(0x00000001);
                p.r[2] = p.r[7] & 0xFF;
                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[7] & 0xFF;
                p.pc = if b_taken { 0x8015843C } else { 0x80158594 };
                if p.cycles >= p.next_event { return; }
            }
            0x80158594 => {
                p.cycles += 4;
                p.r[3] = p.r[16] & 0xFF;
                p.r[2] = 0u32 | 0x63;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = p.r[10] & 0xFF;
                p.pc = if b_taken { 0x801585B4 } else { 0x801585A4 };
            }
            0x801585A4 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[9].wrapping_add(0u32);
                p.pc = if b_taken { 0x801585B4 } else { 0x801585AC };
            }
            0x801585AC => {
                p.cycles += 2;
                p.r[16] = 0x801B0000;
                p.r[16] = p.r8(p.r[16].wrapping_add(0x00002D10)) as u32;
                p.pc = 0x801585B4;
            }
            0x801585B4 => {
                p.cycles += 6;
                p.r[4] = 0x801B0000;
                p.r[4] = p.r8(p.r[4].wrapping_add(0x00002D10)) as u32;
                p.r[2] = p.r[16] & 0xFF;
                p.r[2] = if p.r[2] < p.r[4] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80158690 } else { 0x801585CC };
                if b_taken { return; }
            }
            0x801585CC => {
                p.cycles += 2;
                let b_taken = p.r[4] == 0u32;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80158624 } else { 0x801585D4 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801585d4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801585D4 => {
                p.cycles += 3;
                p.r[5] = 0x801A0000;
                p.r[5] = p.r[5].wrapping_add(0x00005398);
                p.r[3] = p.r[7] & 0xFF;
                p.pc = 0x801585E0;
            }
            0x801585E0 => {
                p.cycles += 17;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x0000539A);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[7] = p.r[7].wrapping_add(0x00000001);
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.w16(p.r[2].wrapping_add(0x00000002), p.r[3] as u16);
                p.r[2] = p.r[7] & 0xFF;
                p.r[2] = if p.r[2] < p.r[4] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[7] & 0xFF;
                p.pc = if b_taken { 0x801585E0 } else { 0x80158624 };
                if p.cycles >= p.next_event { return; }
            }
            0x80158624 => {
                p.cycles += 23;
                p.r[3] = p.r[16] & 0xFF;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x0000539A);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), 0u32 as u16);
                p.r[3] = 0x801B0000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00002D5F)) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053B3);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = p.r8(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053B0);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[3] as u16);
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[4] != p.r[2];
                p.r[2] = p.r[16] & 0xFF;
                p.pc = if b_taken { 0x80158694 } else { 0x80158680 };
            }
            0x80158680 => {
                p.cycles += 4;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0x00FF0000;
                p.r[31] = 0x80158690;
                p.r[5] = p.r[5] | 0xFFFF;
                p.pc = 0x8015D518;
                return;
            }
            0x80158690 => {
                p.cycles += 1;
                p.r[2] = p.r[16] & 0xFF;
                p.pc = 0x80158694;
            }
            0x80158694 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                p.pc = j_tgt;
                return;
            }
            0x801586A4 => {
                p.cycles += 15;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002B10));
                                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000018)) as u32;
                p.r[4] = 0x801B0000;
                p.r[4] = p.r8(p.r[4].wrapping_add(0x00002D54)) as u32;
                p.r[2] = p.r[3] << 14;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[4], p.r[2]);
                p.r[2] = p.lo;
                                p.r[3] = 0u32 | 0x3F01;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x801586E4 } else { 0x801586E0 };
            }
            0x801586E0 => {
                p.cycles += 1;
                p.on_break(0x801586E0);
                return;
            }
            0x801586E4 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x801586FC } else { 0x801586F0 };
            }
            0x801586F0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x801586FC } else { 0x801586F8 };
            }
            0x801586F8 => {
                p.cycles += 1;
                p.on_break(0x801586F8);
                return;
            }
            0x801586FC => {
                p.cycles += 17;
                p.r[7] = p.lo;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002D5A)) as u32;
                                p.op_mult(p.r[7], p.r[2]);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002D5D)) as u32;
                p.r[4] = p.lo;
                                                p.op_mult(p.r[4], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_divu(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x80158744 } else { 0x80158740 };
            }
            0x80158740 => {
                p.cycles += 1;
                p.on_break(0x80158740);
                return;
            }
            0x80158744 => {
                p.cycles += 28;
                p.r[6] = p.lo;
                p.r[4] = 0x801B0000;
                p.r[4] = p.r16(p.r[4].wrapping_add(0x00002D66)) as u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF0);
                p.r[8] = p.r[5].wrapping_add(0u32);
                p.r[5] = p.r[4] << 16;
                p.r[4] = p.r[4] & 0xFF;
                p.r[2] = 0x801B0000;
                p.r[2] = (p.r16(p.r[2].wrapping_add(0x00002D6A)) as i16 as i32) as u32;
                p.r[4] = p.r[4] << 2;
                p.r[3] = p.r[5] >> 24;
                p.r[9] = p.r[2] << 3;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[1] = 0x80200000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFA3C4);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 2;
                p.r[4] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = 0u32 | 0x21;
                let b_taken = p.r[5] == p.r[2];
                p.r[7] = p.r[6].wrapping_add(0u32);
                p.pc = if b_taken { 0x8015880C } else { 0x801587B4 };
            }
            0x801587B4 => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000074)) as u32;
                                p.op_mult(p.r[6], p.r[2]);
                p.r[2] = p.lo;
                                p.r[3] = 0u32 | 0x7F;
                p.op_divu(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x801587DC } else { 0x801587D8 };
            }
            0x801587D8 => {
                p.cycles += 1;
                p.on_break(0x801587D8);
                return;
            }
            0x801587DC => {
                p.cycles += 10;
                p.r[7] = p.lo;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000076)) as u32;
                                p.op_mult(p.r[6], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_divu(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x80158808 } else { 0x80158804 };
            }
            0x80158804 => {
                p.cycles += 1;
                p.on_break(0x80158804);
                return;
            }
            0x80158808 => {
                p.cycles += 1;
                p.r[6] = p.lo;
                p.pc = 0x8015880C;
            }
            0x8015880C => {
                p.cycles += 6;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00002D5E)) as u32;
                                p.r[2] = if p.r[3] < 0x00000040 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.op_mult(p.r[6], p.r[3]);
                p.pc = if b_taken { 0x8015884C } else { 0x80158824 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80158824(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80158824 => {
                p.cycles += 6;
                p.r[2] = p.lo;
                                p.r[3] = 0u32 | 0x3F;
                p.op_divu(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x80158840 } else { 0x8015883C };
            }
            0x8015883C => {
                p.cycles += 1;
                p.on_break(0x8015883C);
                return;
            }
            0x80158840 => {
                p.cycles += 3;
                p.r[6] = p.lo;
                p.r[5] = p.r[7].wrapping_add(0u32);
                p.pc = 0x80158878;
            }
            0x8015884C => {
                p.cycles += 9;
                p.r[2] = 0u32 | 0x7F;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[7], p.r[2]);
                p.r[3] = p.lo;
                                p.r[2] = 0u32 | 0x3F;
                p.op_divu(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80158874 } else { 0x80158870 };
            }
            0x80158870 => {
                p.cycles += 1;
                p.on_break(0x80158870);
                return;
            }
            0x80158874 => {
                p.cycles += 1;
                p.r[5] = p.lo;
                p.pc = 0x80158878;
            }
            0x80158878 => {
                p.cycles += 6;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00002D5B)) as u32;
                                p.r[2] = if p.r[3] < 0x00000040 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.op_mult(p.r[6], p.r[3]);
                p.pc = if b_taken { 0x801588B8 } else { 0x80158890 };
            }
            0x80158890 => {
                p.cycles += 6;
                p.r[2] = p.lo;
                                p.r[3] = 0u32 | 0x3F;
                p.op_divu(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x801588AC } else { 0x801588A8 };
            }
            0x801588A8 => {
                p.cycles += 1;
                p.on_break(0x801588A8);
                return;
            }
            0x801588AC => {
                p.cycles += 3;
                p.r[6] = p.lo;
                p.pc = 0x801588E4;
            }
            0x801588B8 => {
                p.cycles += 9;
                p.r[2] = 0u32 | 0x7F;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[5], p.r[2]);
                p.r[3] = p.lo;
                                p.r[2] = 0u32 | 0x3F;
                p.op_divu(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801588E0 } else { 0x801588DC };
            }
            0x801588DC => {
                p.cycles += 1;
                p.on_break(0x801588DC);
                return;
            }
            0x801588E0 => {
                p.cycles += 1;
                p.r[5] = p.lo;
                p.pc = 0x801588E4;
            }
            0x801588E4 => {
                p.cycles += 6;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00002D55)) as u32;
                                p.r[2] = if p.r[3] < 0x00000040 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.op_mult(p.r[6], p.r[3]);
                p.pc = if b_taken { 0x80158924 } else { 0x801588FC };
            }
            0x801588FC => {
                p.cycles += 6;
                p.r[2] = p.lo;
                                p.r[3] = 0u32 | 0x3F;
                p.op_divu(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x80158918 } else { 0x80158914 };
            }
            0x80158914 => {
                p.cycles += 1;
                p.on_break(0x80158914);
                return;
            }
            0x80158918 => {
                p.cycles += 3;
                p.r[6] = p.lo;
                p.pc = 0x80158950;
                return;
            }
            0x80158924 => {
                p.cycles += 9;
                p.r[2] = 0u32 | 0x7F;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[5], p.r[2]);
                p.r[3] = p.lo;
                                p.r[2] = 0u32 | 0x3F;
                p.op_divu(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8015894C } else { 0x80158948 };
            }
            0x80158948 => {
                p.cycles += 1;
                p.on_break(0x80158948);
                return;
            }
            0x8015894C => {
                p.cycles += 1;
                p.r[5] = p.lo;
                p.pc = 0x80158950;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80158950(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80158950 => {
                p.cycles += 5;
                p.r[3] = 0x801B0000;
                p.r[3] = (p.r16(p.r[3].wrapping_add(0xFFFFB93C)) as i16 as i32) as u32;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] != p.r[2];
                p.op_mult(p.r[5], p.r[5]);
                p.pc = if b_taken { 0x80158980 } else { 0x80158964 };
            }
            0x80158964 => {
                p.cycles += 3;
                p.r[2] = if p.r[5] < p.r[6] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80158978 } else { 0x80158970 };
            }
            0x80158970 => {
                p.cycles += 2;
                p.r[5] = p.r[6].wrapping_add(0u32);
                p.pc = 0x8015897C;
            }
            0x80158978 => {
                p.cycles += 1;
                p.r[6] = p.r[5].wrapping_add(0u32);
                p.pc = 0x8015897C;
            }
            0x8015897C => {
                p.cycles += 1;
                p.op_mult(p.r[5], p.r[5]);
                p.pc = 0x80158980;
            }
            0x80158980 => {
                p.cycles += 6;
                p.r[2] = p.lo;
                                p.r[3] = 0u32 | 0x3FFF;
                p.op_divu(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x8015899C } else { 0x80158998 };
            }
            0x80158998 => {
                p.cycles += 1;
                p.on_break(0x80158998);
                return;
            }
            0x8015899C => {
                p.cycles += 8;
                p.r[5] = p.lo;
                p.op_mult(p.r[6], p.r[6]);
                p.r[2] = p.lo;
                                                p.op_divu(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x801589C0 } else { 0x801589BC };
            }
            0x801589BC => {
                p.cycles += 1;
                p.on_break(0x801589BC);
                return;
            }
            0x801589C0 => {
                p.cycles += 48;
                p.r[6] = p.lo;
                p.r[4] = 0x801A0000;
                p.r[4] = p.r[4].wrapping_add(0x00005204);
                p.r[3] = p.r[9] & 0xFFFF;
                p.r[3] = p.r[3] << 1;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005204);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[8] as u16);
                p.r[2] = p.r[4].wrapping_add(0xFFFFFFFC);
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(0xFFFFFFFE);
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[4] = 0x801B0000;
                p.r[4] = p.r[4].wrapping_add(0x00002D6A);
                p.w16(p.r[2].wrapping_add(0x00000000), p.r[5] as u16);
                p.w16(p.r[3].wrapping_add(0x00000000), p.r[6] as u16);
                p.r[3] = (p.r16(p.r[4].wrapping_add(0x00000000)) as i16 as i32) as u32;
                                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005380);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] | 0x7;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005380);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[3] = (p.r16(p.r[4].wrapping_add(0x00000000)) as i16 as i32) as u32;
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x0000539C);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[8] as u16);
                p.r[3] = (p.r16(p.r[4].wrapping_add(0x00000000)) as i16 as i32) as u32;
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0u32 | 0x1;
                p.pc = 0x80158A80;
            }
            0x80158A80 => {
                p.cycles += 9;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053B3);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1].wrapping_add(0x00000000), p.r[3] as u8);
                p.r[3] = (p.r16(p.r[4].wrapping_add(0x00000000)) as i16 as i32) as u32;
                                p.r[2] = if (p.r[3] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80158AB0 } else { 0x80158AA4 };
            }
            0x80158AA4 => {
                p.cycles += 3;
                p.r[7] = p.r[2] << (p.r[3] & 31);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80158ABC;
            }
            0x80158AB0 => {
                p.cycles += 3;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFF0);
                p.r[6] = p.r[2] << (p.r[3] & 31);
                p.pc = 0x80158ABC;
            }
            0x80158ABC => {
                p.cycles += 6;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002D64)) as u32;
                                p.r[2] = p.r[2] & 0x4;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = !(0u32 | p.r[7]);
                p.pc = if b_taken { 0x80158B04 } else { 0x80158AD4 };
            }
            0x80158AD4 => {
                p.cycles += 12;
                p.r[2] = 0x801A0000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00005AF4)) as u32;
                p.r[3] = 0x801A0000;
                p.r[3] = p.r16(p.r[3].wrapping_add(0x00005AFC)) as u32;
                p.r[2] = p.r[7] | p.r[2];
                p.r[1] = 0x801A0000;
                p.w16(p.r[1].wrapping_add(0x00005AF4), p.r[2] as u16);
                p.r[3] = p.r[6] | p.r[3];
                p.r[1] = 0x801A0000;
                p.w16(p.r[1].wrapping_add(0x00005AFC), p.r[3] as u16);
                p.pc = 0x80158B30;
            }
            0x80158B04 => {
                p.cycles += 11;
                p.r[2] = 0x801A0000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00005AF4)) as u32;
                p.r[4] = 0x801A0000;
                p.r[4] = p.r16(p.r[4].wrapping_add(0x00005AFC)) as u32;
                p.r[2] = p.r[2] & p.r[3];
                p.r[1] = 0x801A0000;
                p.w16(p.r[1].wrapping_add(0x00005AF4), p.r[2] as u16);
                p.r[2] = !(0u32 | p.r[6]);
                p.r[4] = p.r[4] & p.r[2];
                p.r[1] = 0x801A0000;
                p.w16(p.r[1].wrapping_add(0x00005AFC), p.r[4] as u16);
                p.pc = 0x80158B30;
            }
            0x80158B30 => {
                p.cycles += 24;
                p.r[3] = 0x801A0000;
                p.r[3] = p.r16(p.r[3].wrapping_add(0x00005AE4)) as u32;
                p.r[5] = 0x801A0000;
                p.r[5] = p.r16(p.r[5].wrapping_add(0x00005AEC)) as u32;
                p.r[2] = 0x80200000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0xFFFFAD38)) as u32;
                p.r[4] = 0x80200000;
                p.r[4] = p.r16(p.r[4].wrapping_add(0xFFFFAD40)) as u32;
                p.r[3] = p.r[7] | p.r[3];
                p.r[1] = 0x801A0000;
                p.w16(p.r[1].wrapping_add(0x00005AE4), p.r[3] as u16);
                p.r[5] = p.r[6] | p.r[5];
                p.r[1] = 0x801A0000;
                p.w16(p.r[1].wrapping_add(0x00005AEC), p.r[5] as u16);
                p.r[3] = !(0u32 | p.r[3]);
                p.r[2] = p.r[2] & p.r[3];
                p.r[1] = 0x80200000;
                p.w16(p.r[1].wrapping_add(0xFFFFAD38), p.r[2] as u16);
                p.r[5] = !(0u32 | p.r[5]);
                p.r[4] = p.r[4] & p.r[5];
                p.r[1] = 0x80200000;
                p.w16(p.r[1].wrapping_add(0xFFFFAD40), p.r[4] as u16);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000010);
                p.pc = j_tgt;
                return;
            }
            0x80158B90 => {
                p.cycles += 7;
                p.r[4] = 0x801B0000;
                p.r[4] = p.r16(p.r[4].wrapping_add(0x00002D6A)) as u32;
                                p.r[3] = p.r[4] & 0xFFFF;
                p.r[2] = if p.r[3] < 0x00000010 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80158BB8 } else { 0x80158BAC };
            }
            0x80158BAC => {
                p.cycles += 3;
                p.r[7] = p.r[2] << (p.r[3] & 31);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80158BC8;
                return;
            }
            0x80158BB8 => {
                p.cycles += 4;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFF0);
                p.r[6] = p.r[2] << (p.r[3] & 31);
                p.r[3] = p.r[4] & 0xFFFF;
                p.pc = 0x80158BC8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80158bc8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80158BC8 => {
                p.cycles += 41;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x000053B3);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1].wrapping_add(0x00000000), 0u32 as u8);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x0000539C);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), 0u32 as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005398);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), 0u32 as u16);
                p.r[4] = 0x80200000;
                p.r[4] = p.r16(p.r[4].wrapping_add(0xFFFFAD38)) as u32;
                p.r[5] = 0x80200000;
                p.r[5] = p.r16(p.r[5].wrapping_add(0xFFFFAD40)) as u32;
                p.r[2] = 0x801A0000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00005AE4)) as u32;
                p.r[3] = 0x801A0000;
                p.r[3] = p.r16(p.r[3].wrapping_add(0x00005AEC)) as u32;
                p.r[4] = p.r[7] | p.r[4];
                p.r[1] = 0x80200000;
                p.w16(p.r[1].wrapping_add(0xFFFFAD38), p.r[4] as u16);
                p.r[5] = p.r[6] | p.r[5];
                p.r[1] = 0x80200000;
                p.w16(p.r[1].wrapping_add(0xFFFFAD40), p.r[5] as u16);
                p.r[4] = !(0u32 | p.r[4]);
                p.r[2] = p.r[2] & p.r[4];
                p.r[1] = 0x801A0000;
                p.w16(p.r[1].wrapping_add(0x00005AE4), p.r[2] as u16);
                p.r[5] = !(0u32 | p.r[5]);
                p.r[3] = p.r[3] & p.r[5];
                p.r[1] = 0x801A0000;
                p.w16(p.r[1].wrapping_add(0x00005AEC), p.r[3] as u16);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80158C6C => {
                p.cycles += 7;
                p.r[9] = p.r[4].wrapping_add(0u32);
                p.r[3] = 0x801B0000;
                p.r[3] = p.r[3].wrapping_add(0x00002D50);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000000)) as u32;
                p.r[7] = 0u32.wrapping_add(0u32);
                let b_taken = p.r[2] == 0u32;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80158D14 } else { 0x80158C88 };
            }
            0x80158C88 => {
                p.cycles += 2;
                p.r[8] = p.r[3].wrapping_add(0x00000007);
                p.r[10] = p.r[3].wrapping_add(0u32);
                p.pc = 0x80158C90;
            }
            0x80158C90 => {
                p.cycles += 14;
                p.r[2] = p.r8(p.r[8].wrapping_add(0x00000000)) as u32;
                p.r[3] = p.r[6] & 0xFF;
                p.r[4] = 0x801B0000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00002B1C));
                p.r[2] = p.r[2] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[4] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r8(p.r[8].wrapping_add(0xFFFFFFFB)) as u32;
                                p.r[2] = if p.r[3] < p.r[2] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80158CFC } else { 0x80158CC8 };
            }
            0x80158CC8 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000007)) as u32;
                                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[7] & 0xFF;
                p.pc = if b_taken { 0x80158CFC } else { 0x80158CDC };
            }
            0x80158CDC => {
                p.cycles += 8;
                p.r[3] = p.r[7].wrapping_add(0u32);
                p.r[7] = p.r[7].wrapping_add(0x00000001);
                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[4] = p.r8(p.r[4].wrapping_add(0x00000016)) as u32;
                p.r[3] = p.r[3] & 0xFF;
                p.r[3] = p.r[9].wrapping_add(p.r[3]);
                p.w8(p.r[2].wrapping_add(0x00000000), p.r[4] as u8);
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[6] as u8);
                p.pc = 0x80158CFC;
            }
            0x80158CFC => {
                p.cycles += 6;
                p.r[3] = p.r8(p.r[10].wrapping_add(0x00000000)) as u32;
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[2] = p.r[6] & 0xFF;
                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80158C90 } else { 0x80158D14 };
                if p.cycles >= p.next_event { return; }
            }
            0x80158D14 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[7] & 0xFF;
                p.pc = j_tgt;
                return;
            }
            0x80158D1C => {
                p.cycles += 30;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.r[8] = 0u32.wrapping_add(0u32);
                p.r[6] = 0x801B0000;
                p.r[6] = p.r[6].wrapping_add(0x00002D6C);
                p.r[10] = p.r[6].wrapping_add(0xFFFFFFFE);
                p.r[9] = 0u32 | 0x1;
                p.r[5] = 0x801B0000;
                p.r[5] = (p.r16(p.r[5].wrapping_add(0x00002D6A)) as i16 as i32) as u32;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00002D57)) as u32;
                p.r[4] = 0x801B0000;
                p.r[4] = p.r8(p.r[4].wrapping_add(0x00002D5C)) as u32;
                p.r[7] = 0x801A0000;
                p.r[7] = p.r[7].wrapping_add(0x00005880);
                p.r[2] = p.r[5] << 3;
                p.w16(p.r[6].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[3] = p.r[3] << 4;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002D6E), p.r[4] as u16);
                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0u32 | 0x7FFF;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x0000539E);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[3] as u16);
                p.pc = 0x80158D94;
            }
            0x80158D94 => {
                p.cycles += 10;
                p.r[2] = (p.r16(p.r[10].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000000));
                p.r[2] = p.r[9] << (p.r[2] & 31);
                p.r[2] = !(0u32 | p.r[2]);
                p.r[2] = p.r[2] & p.r[3];
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = if (p.r[8] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = p.r[7].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80158D94 } else { 0x80158DBC };
                if p.cycles >= p.next_event { return; }
            }
            0x80158DBC => {
                p.cycles += 6;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r16(p.r[3].wrapping_add(0x00002D68)) as u32;
                                p.r[2] = p.r[3] & 0x1;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = p.r[3] << 16;
                p.pc = if b_taken { 0x80158E0C } else { 0x80158DD4 };
            }
            0x80158DD4 => {
                p.cycles += 14;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = 0x801B0000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00001DE0));
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[2] = p.r[2] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = 0x801B0000;
                p.r[3] = (p.r16(p.r[3].wrapping_add(0x00002D6C)) as i16 as i32) as u32;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000000C)) as u32;
                p.r[3] = p.r[3] << 1;
                p.pc = 0x80158E40;
                return;
            }
            0x80158E0C => {
                p.cycles += 13;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = 0x801B0000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00001DE0));
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[2] = p.r[2] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = 0x801B0000;
                p.r[3] = (p.r16(p.r[3].wrapping_add(0x00002D6C)) as i16 as i32) as u32;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000000E)) as u32;
                p.r[3] = p.r[3] << 1;
                p.pc = 0x80158E40;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80158e40(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80158E40 => {
                p.cycles += 48;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005206);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[3] = 0x801B0000;
                p.r[3] = (p.r16(p.r[3].wrapping_add(0x00002D6A)) as i16 as i32) as u32;
                                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005380);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] | 0x8;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005380);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[5] = 0x801B0000;
                p.r[5] = p.r[5].wrapping_add(0x00002D6C);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002D57)) as u32;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00002D5C)) as u32;
                p.r[4] = 0x801B0000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00002B1C));
                p.r[2] = p.r[2] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = (p.r16(p.r[5].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[3] = p.r[3] << 1;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005208);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002D57)) as u32;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00002D5C)) as u32;
                p.r[2] = p.r[2] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = (p.r16(p.r[5].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000012)) as u32;
                p.r[4] = 0x801B0000;
                p.r[4] = p.r16(p.r[4].wrapping_add(0xFFFFB8CC)) as u32;
                p.pc = 0x80158F00;
            }
            0x80158F00 => {
                p.cycles += 21;
                p.r[3] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x0000520A);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[3] = 0x801B0000;
                p.r[3] = (p.r16(p.r[3].wrapping_add(0x00002D6A)) as i16 as i32) as u32;
                                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005380);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] | 0x30;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005380);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00000000), p.r[2] as u8);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                p.pc = j_tgt;
                return;
            }
            0x80158F54 => {
                p.cycles += 30;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00002D66)) as u32;
                p.r[8] = p.r[4].wrapping_add(0u32);
                p.r[4] = p.r[2] >> 8;
                p.r[3] = p.r[4] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[2] = p.r[2] & 0xFF;
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80200000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFA3C4);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[4] = p.r16(p.r[3].wrapping_add(0x00000074)) as u32;
                p.r[5] = 0x801B0000;
                p.r[5] = p.r8(p.r[5].wrapping_add(0x00002D5A)) as u32;
                p.r[2] = p.r[4] << 7;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.op_mult(p.r[2], p.r[5]);
                p.r[4] = p.lo;
                                p.r[6] = 0u32 | 0x7F;
                p.op_divu(p.r[4], p.r[6]);
                let b_taken = p.r[6] != 0u32;
                p.pc = if b_taken { 0x80158FD0 } else { 0x80158FCC };
            }
            0x80158FCC => {
                p.cycles += 1;
                p.on_break(0x80158FCC);
                return;
            }
            0x80158FD0 => {
                p.cycles += 12;
                p.r[4] = p.lo;
                p.r[3] = p.r16(p.r[3].wrapping_add(0x00000076)) as u32;
                                p.r[2] = p.r[3] << 7;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.op_mult(p.r[2], p.r[5]);
                p.r[3] = p.lo;
                                                p.op_divu(p.r[3], p.r[6]);
                let b_taken = p.r[6] != 0u32;
                p.pc = if b_taken { 0x80159004 } else { 0x80159000 };
            }
            0x80159000 => {
                p.cycles += 1;
                p.on_break(0x80159000);
                return;
            }
            0x80159004 => {
                p.cycles += 11;
                p.r[3] = p.lo;
                p.r[5] = 0x801B0000;
                p.r[5] = p.r8(p.r[5].wrapping_add(0x00002D5D)) as u32;
                                p.op_mult(p.r[4], p.r[5]);
                p.r[2] = p.lo;
                                                p.op_divu(p.r[2], p.r[6]);
                let b_taken = p.r[6] != 0u32;
                p.pc = if b_taken { 0x80159034 } else { 0x80159030 };
            }
            0x80159030 => {
                p.cycles += 1;
                p.on_break(0x80159030);
                return;
            }
            0x80159034 => {
                p.cycles += 8;
                p.r[7] = p.lo;
                p.op_mult(p.r[3], p.r[5]);
                p.r[2] = p.lo;
                                                p.op_divu(p.r[2], p.r[6]);
                let b_taken = p.r[6] != 0u32;
                p.pc = if b_taken { 0x80159058 } else { 0x80159054 };
            }
            0x80159054 => {
                p.cycles += 1;
                p.on_break(0x80159054);
                return;
            }
            0x80159058 => {
                p.cycles += 9;
                p.r[5] = p.lo;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFF04C));
                p.r[3] = 0x801B0000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00002D5E)) as u32;
                p.r[4] = p.r16(p.r[2].wrapping_add(0x000001AA)) as u32;
                p.r[2] = if p.r[3] < 0x00000040 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.pc = if b_taken { 0x801590A8 } else { 0x8015907C };
            }
            0x8015907C => {
                p.cycles += 7;
                p.op_mult(p.r[5], p.r[3]);
                p.r[2] = p.lo;
                                p.r[3] = 0u32 | 0x3F;
                p.op_divu(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x8015909C } else { 0x80159098 };
            }
            0x80159098 => {
                p.cycles += 1;
                p.on_break(0x80159098);
                return;
            }
            0x8015909C => {
                p.cycles += 3;
                p.r[6] = p.lo;
                p.r[5] = p.r[7].wrapping_add(0u32);
                p.pc = 0x801590D4;
            }
            0x801590A8 => {
                p.cycles += 9;
                p.r[2] = p.r[6].wrapping_sub(p.r[3]);
                p.op_mult(p.r[7], p.r[2]);
                p.r[3] = p.lo;
                                p.r[6] = p.r[5].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x3F;
                p.op_divu(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801590D0 } else { 0x801590CC };
            }
            0x801590CC => {
                p.cycles += 1;
                p.on_break(0x801590CC);
                return;
            }
            0x801590D0 => {
                p.cycles += 1;
                p.r[5] = p.lo;
                p.pc = 0x801590D4;
            }
            0x801590D4 => {
                p.cycles += 6;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00002D5B)) as u32;
                                p.r[2] = if p.r[3] < 0x00000040 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.op_mult(p.r[6], p.r[3]);
                p.pc = if b_taken { 0x80159114 } else { 0x801590EC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801590ec(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801590EC => {
                p.cycles += 6;
                p.r[2] = p.lo;
                                p.r[3] = 0u32 | 0x3F;
                p.op_divu(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x80159108 } else { 0x80159104 };
            }
            0x80159104 => {
                p.cycles += 1;
                p.on_break(0x80159104);
                return;
            }
            0x80159108 => {
                p.cycles += 3;
                p.r[6] = p.lo;
                p.pc = 0x80159140;
            }
            0x80159114 => {
                p.cycles += 9;
                p.r[2] = 0u32 | 0x7F;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[5], p.r[2]);
                p.r[3] = p.lo;
                                p.r[2] = 0u32 | 0x3F;
                p.op_divu(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8015913C } else { 0x80159138 };
            }
            0x80159138 => {
                p.cycles += 1;
                p.on_break(0x80159138);
                return;
            }
            0x8015913C => {
                p.cycles += 1;
                p.r[5] = p.lo;
                p.pc = 0x80159140;
            }
            0x80159140 => {
                p.cycles += 6;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00002D55)) as u32;
                                p.r[2] = if p.r[3] < 0x00000040 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.op_mult(p.r[3], p.r[6]);
                p.pc = if b_taken { 0x80159180 } else { 0x80159158 };
            }
            0x80159158 => {
                p.cycles += 6;
                p.r[2] = p.lo;
                                p.r[3] = 0u32 | 0x3F;
                p.op_divu(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x80159174 } else { 0x80159170 };
            }
            0x80159170 => {
                p.cycles += 1;
                p.on_break(0x80159170);
                return;
            }
            0x80159174 => {
                p.cycles += 3;
                p.r[6] = p.lo;
                p.pc = 0x801591AC;
            }
            0x80159180 => {
                p.cycles += 9;
                p.r[2] = 0u32 | 0x7F;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[5], p.r[2]);
                p.r[3] = p.lo;
                                p.r[2] = 0u32 | 0x3F;
                p.op_divu(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801591A8 } else { 0x801591A4 };
            }
            0x801591A4 => {
                p.cycles += 1;
                p.on_break(0x801591A4);
                return;
            }
            0x801591A8 => {
                p.cycles += 1;
                p.r[5] = p.lo;
                p.pc = 0x801591AC;
            }
            0x801591AC => {
                p.cycles += 5;
                p.r[3] = 0x801B0000;
                p.r[3] = (p.r16(p.r[3].wrapping_add(0xFFFFB93C)) as i16 as i32) as u32;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = if p.r[5] < p.r[6] { 1 } else { 0 };
                p.pc = if b_taken { 0x801591D4 } else { 0x801591C0 };
            }
            0x801591C0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801591D0 } else { 0x801591C8 };
            }
            0x801591C8 => {
                p.cycles += 2;
                p.r[5] = p.r[6].wrapping_add(0u32);
                p.pc = 0x801591D4;
            }
            0x801591D0 => {
                p.cycles += 1;
                p.r[6] = p.r[5].wrapping_add(0u32);
                p.pc = 0x801591D4;
            }
            0x801591D4 => {
                p.cycles += 34;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002D52)) as u32;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00002D60)) as u32;
                p.r[4] = p.r[4] & 0xC0FF;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] & 0x3F;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFF04C));
                p.r[2] = p.r[2] << 8;
                p.r[4] = p.r[4] | p.r[2];
                p.w16(p.r[3].wrapping_add(0x000001AA), p.r[4] as u16);
                p.r[4] = p.r[8] & 0xFF;
                p.r[3] = p.r[4] << 4;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005202);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[6] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005380);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005200);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[5] as u16);
                p.r[2] = p.r[2] | 0x3;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(0x00005380);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = if p.r[4] < 0x00000010 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80159268 } else { 0x8015925C };
            }
            0x8015925C => {
                p.cycles += 3;
                p.r[7] = p.r[2] << (p.r[4] & 31);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80159274;
                return;
            }
            0x80159268 => {
                p.cycles += 3;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[3] = p.r[4].wrapping_add(0xFFFFFFF0);
                p.r[6] = p.r[2] << (p.r[3] & 31);
                p.pc = 0x80159274;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

