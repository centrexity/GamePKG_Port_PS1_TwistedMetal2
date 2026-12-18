// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80116280 {
        if v_pc >= 0x801151E0 && v_pc <= 0x80115318 { f_801151e0(p); return; }
        if v_pc >= 0x8011534C && v_pc <= 0x80115590 { f_8011534c(p); return; }
        if v_pc >= 0x80115600 && v_pc <= 0x801157AC { f_80115600(p); return; }
        if v_pc >= 0x801157C0 && v_pc <= 0x801159D8 { f_801157c0(p); return; }
        if v_pc >= 0x801159DC && v_pc <= 0x80115B50 { f_801159dc(p); return; }
        if v_pc >= 0x80115B5C && v_pc <= 0x80115C84 { f_80115b5c(p); return; }
        if v_pc >= 0x80115CD8 && v_pc <= 0x80115D20 { f_80115cd8(p); return; }
        if v_pc >= 0x80115DE0 && v_pc <= 0x80115DE0 { f_80115de0(p); return; }
    } else {
        if v_pc >= 0x80116280 && v_pc <= 0x801163B8 { f_80116280(p); return; }
        if v_pc >= 0x801163EC && v_pc <= 0x80116508 { f_801163ec(p); return; }
        if v_pc >= 0x80116510 && v_pc <= 0x801166B0 { f_80116510(p); return; }
        if v_pc >= 0x801166B8 && v_pc <= 0x80116824 { f_801166b8(p); return; }
        if v_pc >= 0x80116848 && v_pc <= 0x801169AC { f_80116848(p); return; }
        if v_pc >= 0x801169D0 && v_pc <= 0x80116AC0 { f_801169d0(p); return; }
        if v_pc >= 0x80116AC8 && v_pc <= 0x80116D04 { f_80116ac8(p); return; }
        if v_pc >= 0x80116D84 && v_pc <= 0x80116F00 { f_80116d84(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_801151e0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801151E0 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x5;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0u32 | 0x2E3;
                p.pc = if b_taken { 0x80115208 } else { 0x801151F4 };
            }
            0x801151F4 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x2E3;
                p.w32(p.r[28].wrapping_add(0x000005A4), p.r[5]);
                p.w32(p.r[28].wrapping_add(0x000005AC), p.r[2]);
                p.r[31] = 0x80115208;
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.pc = 0x80140C64;
                return;
            }
            0x80115208 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80115218 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005A8));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80115224 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005AC));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80115230 => {
                p.cycles += 4;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x000005A0));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.pc = if b_taken { 0x8011525C } else { 0x80115240 };
            }
            0x80115240 => {
                p.cycles += 7;
                p.w32(p.r[28].wrapping_add(0x000005A8), p.r[4]);
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[4] as u16);
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.w16(p.r[29].wrapping_add(0x00000012), 0u32 as u16);
                p.r[31] = 0x8011525C;
                p.w16(p.r[29].wrapping_add(0x00000014), 0u32 as u16);
                p.pc = 0x801409D4;
                return;
            }
            0x8011525C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011526C => {
                p.cycles += 4;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x000005A4));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.pc = if b_taken { 0x80115298 } else { 0x8011527C };
            }
            0x8011527C => {
                p.cycles += 7;
                p.w32(p.r[28].wrapping_add(0x000005AC), p.r[4]);
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[4] as u16);
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.w16(p.r[29].wrapping_add(0x00000012), 0u32 as u16);
                p.r[31] = 0x80115298;
                p.w16(p.r[29].wrapping_add(0x00000014), 0u32 as u16);
                p.pc = 0x801409D4;
                return;
            }
            0x80115298 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801152A8 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x1;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = ((p.r[4] as i32) >> 4) as u32;
                p.pc = if b_taken { 0x801152D8 } else { 0x801152BC };
            }
            0x801152BC => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < 15 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 2;
                p.pc = if b_taken { 0x801152D8 } else { 0x801152C8 };
            }
            0x801152C8 => {
                p.cycles += 4;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x0000740C);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[5]);
                p.pc = 0x801152D8;
            }
            0x801152D8 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801152E0 => {
                p.cycles += 9;
                p.r[4] = ((p.r[4] as i32) >> 4) as u32;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x0000740C);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80115308 } else { 0x80115304 };
            }
            0x80115304 => {
                p.cycles += 1;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.pc = 0x80115308;
            }
            0x80115308 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80115310 => {
                p.cycles += 2;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = 0x80115318;
            }
            0x80115318 => {
                p.cycles += 13;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00007934), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00007938), 0u32 as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00007954), 0u32);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000028);
                p.pc = if b_taken { 0x80115318 } else { 0x8011534C };
                if !b_taken { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011534c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011534C => {
                p.cycles += 7;
                p.r[8] = 0x80180000;
                p.r[8] = p.r[8].wrapping_add(0x00007934);
                p.r[9] = p.r[8].wrapping_add(0x00000028);
                p.r[4] = p.r[4].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[4] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[7] = p.r[8].wrapping_add(0x00000050);
                p.pc = if b_taken { 0x80115664 } else { 0x80115368 };
                if b_taken { return; }
            }
            0x80115368 => {
                p.cycles += 7;
                p.r[2] = p.r[4] << 2;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFF230));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x80115384 => {
                p.cycles += 22;
                p.r[7] = 0u32 | 0x3F8;
                p.r[6] = 0u32 | 0x108;
                p.r[5] = 0u32 | 0xC48;
                p.r[4] = 0u32 | 0x1110;
                p.r[3] = 0u32 | 0x168;
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[8].wrapping_add(0x00000008), 0u32);
                p.w32(p.r[8].wrapping_add(0x0000000C), p.r[7]);
                p.w32(p.r[8].wrapping_add(0x00000010), p.r[6]);
                p.w32(p.r[8].wrapping_add(0x00000014), p.r[5]);
                p.w32(p.r[8].wrapping_add(0x00000018), p.r[4]);
                p.w32(p.r[8].wrapping_add(0x0000001C), p.r[3]);
                p.w8(p.r[8].wrapping_add(0x00000002), p.r[2] as u8);
                p.w32(p.r[9].wrapping_add(0x00000008), p.r[5]);
                p.w32(p.r[9].wrapping_add(0x0000000C), p.r[4]);
                p.w32(p.r[9].wrapping_add(0x00000010), p.r[3]);
                p.w32(p.r[9].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[9].wrapping_add(0x00000018), p.r[7]);
                p.w32(p.r[9].wrapping_add(0x0000001C), p.r[6]);
                p.w8(p.r[9].wrapping_add(0x00000002), 0u32 as u8);
                p.pc = 0x80115664;
                return;
            }
            0x801153DC => {
                p.cycles += 25;
                p.r[2] = 0u32 | 0x130;
                p.r[4] = 0u32 | 0x3778;
                p.w32(p.r[8].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0u32 | 0xD0;
                p.r[3] = 0u32.wrapping_add(0xFFFFE4C8);
                p.w32(p.r[8].wrapping_add(0x0000000C), p.r[4]);
                p.w32(p.r[8].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x2478;
                p.w32(p.r[8].wrapping_add(0x00000014), p.r[3]);
                p.w32(p.r[8].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0u32 | 0x88;
                p.w32(p.r[8].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[8].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0u32 | 0x2260;
                p.w32(p.r[9].wrapping_add(0x00000008), p.r[3]);
                p.w32(p.r[9].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = 0u32 | 0xA8;
                p.w32(p.r[9].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFFF88);
                p.w32(p.r[9].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0u32 | 0xD8;
                p.w32(p.r[9].wrapping_add(0x00000018), p.r[4]);
                p.pc = 0x801154A0;
            }
            0x80115440 => {
                p.cycles += 24;
                p.r[2] = 0u32 | 0x320;
                p.w32(p.r[8].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0u32 | 0xAE0;
                p.w32(p.r[8].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = 0u32 | 0x12F0;
                p.w32(p.r[8].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x3AE0;
                p.w32(p.r[8].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFF290);
                p.r[3] = 0u32 | 0xFB0;
                p.w32(p.r[8].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[8].wrapping_add(0x0000001C), p.r[3]);
                p.w8(p.r[8].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0u32 | 0x3B98;
                p.w32(p.r[9].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFF550);
                p.w32(p.r[9].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = 0u32 | 0x700;
                p.w32(p.r[9].wrapping_add(0x00000010), p.r[3]);
                p.w32(p.r[9].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0u32 | 0xC0;
                p.w32(p.r[9].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0u32 | 0x12D0;
                p.pc = 0x801154A0;
            }
            0x801154A0 => {
                p.cycles += 4;
                p.w32(p.r[9].wrapping_add(0x0000001C), p.r[2]);
                p.w8(p.r[9].wrapping_add(0x00000002), 0u32 as u8);
                p.pc = 0x80115664;
                return;
            }
            0x801154B0 => {
                p.cycles += 25;
                p.r[2] = 0u32.wrapping_add(0xFFFFFE80);
                p.w32(p.r[8].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0u32 | 0x1EF0;
                p.w32(p.r[8].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = 0u32 | 0xC0;
                p.w32(p.r[8].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x1DA0;
                p.w32(p.r[8].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[8].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0u32 | 0x340;
                p.r[4] = 0u32 | 0x2;
                p.r[3] = 0u32.wrapping_add(0xFFFFE800);
                p.w32(p.r[8].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = 0u32 | 0xE8;
                p.w8(p.r[8].wrapping_add(0x00000002), p.r[4] as u8);
                p.w32(p.r[9].wrapping_add(0x00000008), 0u32);
                p.w32(p.r[9].wrapping_add(0x0000000C), p.r[3]);
                p.w32(p.r[9].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x540;
                p.w32(p.r[9].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[9].wrapping_add(0x00000018), p.r[3]);
                p.w32(p.r[9].wrapping_add(0x0000001C), p.r[2]);
                p.w8(p.r[9].wrapping_add(0x00000002), p.r[4] as u8);
                p.pc = 0x80115664;
                return;
            }
            0x80115514 => {
                p.cycles += 31;
                p.r[2] = 0u32 | 0x4C0;
                p.w32(p.r[8].wrapping_add(0x00000008), 0u32);
                p.w32(p.r[8].wrapping_add(0x0000000C), 0u32);
                p.w32(p.r[8].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x6F0;
                p.r[4] = 0u32 | 0x2;
                p.r[6] = 0u32.wrapping_add(0xFFFFF598);
                p.r[5] = 0u32 | 0x420;
                p.r[3] = 0u32.wrapping_add(0xFFFFED40);
                p.w32(p.r[8].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[8].wrapping_add(0x00000018), 0u32);
                p.w32(p.r[8].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = 0u32 | 0x190;
                p.w8(p.r[8].wrapping_add(0x00000002), p.r[4] as u8);
                p.w32(p.r[9].wrapping_add(0x00000008), 0u32);
                p.w32(p.r[9].wrapping_add(0x0000000C), p.r[6]);
                p.w32(p.r[9].wrapping_add(0x00000010), p.r[5]);
                p.w32(p.r[9].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[9].wrapping_add(0x00000018), p.r[3]);
                p.w32(p.r[9].wrapping_add(0x0000001C), p.r[2]);
                p.w8(p.r[9].wrapping_add(0x00000002), p.r[4] as u8);
                p.w32(p.r[7].wrapping_add(0x00000008), 0u32);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[7].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[7].wrapping_add(0x00000018), p.r[6]);
                p.w32(p.r[7].wrapping_add(0x0000001C), p.r[5]);
                p.w8(p.r[7].wrapping_add(0x00000002), p.r[2] as u8);
                p.pc = 0x80115664;
                return;
            }
            0x80115590 => {
                p.cycles += 28;
                p.r[2] = 0u32.wrapping_add(0xFFFFECE0);
                p.w32(p.r[8].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFF898);
                p.w32(p.r[8].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = 0u32 | 0x1918;
                p.w32(p.r[8].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFEA88);
                p.w32(p.r[8].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFF578);
                p.w32(p.r[8].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0u32 | 0x2048;
                p.r[3] = 0u32 | 0x2;
                p.w32(p.r[8].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = 0u32 | 0x1518;
                p.w8(p.r[8].wrapping_add(0x00000002), p.r[3] as u8);
                p.w32(p.r[9].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0u32 | 0x898;
                p.w32(p.r[9].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = 0u32 | 0x1900;
                p.w32(p.r[9].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x578;
                p.w32(p.r[9].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0u32 | 0xD48;
                p.w32(p.r[9].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0u32 | 0x1DC0;
                p.w32(p.r[9].wrapping_add(0x0000001C), p.r[2]);
                p.pc = 0x80115660;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80115600(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80115600 => {
                p.cycles += 24;
                p.r[2] = 0u32 | 0x12C0;
                p.w32(p.r[8].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0u32 | 0x11F8;
                p.r[5] = 0u32 | 0x18;
                p.w32(p.r[8].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = 0u32 | 0xFE8;
                p.w32(p.r[8].wrapping_add(0x00000010), p.r[5]);
                p.w32(p.r[8].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0u32 | 0xF78;
                p.r[4] = 0u32 | 0x208;
                p.r[3] = 0u32 | 0x2;
                p.w32(p.r[8].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0u32 | 0x1290;
                p.w32(p.r[8].wrapping_add(0x0000001C), p.r[4]);
                p.w8(p.r[8].wrapping_add(0x00000002), p.r[3] as u8);
                p.w32(p.r[9].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFECA0);
                p.w32(p.r[9].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = 0u32 | 0x1010;
                p.w32(p.r[9].wrapping_add(0x00000010), p.r[5]);
                p.w32(p.r[9].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFEFC0);
                p.w32(p.r[9].wrapping_add(0x00000018), p.r[2]);
                p.w32(p.r[9].wrapping_add(0x0000001C), p.r[4]);
                p.pc = 0x80115660;
            }
            0x80115660 => {
                p.cycles += 1;
                p.w8(p.r[9].wrapping_add(0x00000002), p.r[3] as u8);
                p.pc = 0x80115664;
            }
            0x80115664 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011566C => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = p.r[6] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = if b_taken { 0x8011568C } else { 0x80115680 };
            }
            0x80115680 => {
                p.cycles += 3;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000090));
                p.r[2] = 0u32 | 0xF0;
                p.pc = 0x80115694;
            }
            0x8011568C => {
                p.cycles += 2;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000030));
                p.r[2] = 0u32 | 0xF0;
                p.pc = 0x80115694;
            }
            0x80115694 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x801156A4 } else { 0x8011569C };
            }
            0x8011569C => {
                p.cycles += 2;
                let b_taken = p.r[4] == 0u32;
                p.pc = if b_taken { 0x801157C0 } else { 0x801156A4 };
                if b_taken { return; }
            }
            0x801156A4 => {
                p.cycles += 10;
                p.r[2] = p.r[4] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00007934);
                p.r[16] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801157C0 } else { 0x801156CC };
                if b_taken { return; }
            }
            0x801156CC => {
                p.cycles += 13;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00007934)) as i8 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x801157C0 } else { 0x80115700 };
                if b_taken { return; }
            }
            0x80115700 => {
                p.cycles += 22;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.w8(p.r[16].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = 0u32 | 0x1;
                p.w16(p.r[16].wrapping_add(0x00000004), 0u32 as u16);
                p.w8(p.r[16].wrapping_add(0x00000001), p.r[6] as u8);
                p.w32(p.r[16].wrapping_add(0x00000020), p.r[5]);
                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.w32(p.r[3].wrapping_add(0x000000AC), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[2] = p.r[6] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80115768 } else { 0x80115758 };
            }
            0x80115758 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000034)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801157C0 } else { 0x80115768 };
                if b_taken { return; }
            }
            0x80115768 => {
                p.cycles += 2;
                p.r[31] = 0x80115770;
                p.pc = 0x800D1C18;
                return;
            }
            0x80115770 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8011578C } else { 0x80115778 };
            }
            0x80115778 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[31] = 0x80115784;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x800D3550;
                return;
            }
            0x80115784 => {
                p.cycles += 2;
                p.pc = 0x8011579C;
            }
            0x8011578C => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x8011579C;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x800D3570;
                return;
            }
            0x8011579C => {
                p.cycles += 2;
                p.r[31] = 0x801157A4;
                p.pc = 0x800D3590;
                return;
            }
            0x801157A4 => {
                p.cycles += 2;
                p.r[31] = 0x801157AC;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x801157AC => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x17;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x801157C0;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801157c0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801157C0 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801157D4 => {
                p.cycles += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.r[22] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[23]);
                p.r[23] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[30]);
                p.r[30] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80115810;
            }
            0x80115810 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00007934);
                p.r[16] = p.r[30].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80115A04 } else { 0x8011582C };
                if b_taken { return; }
            }
            0x8011582C => {
                p.cycles += 5;
                p.r[18] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[17] = p.r[18].wrapping_add(0x000006DC);
                p.pc = if b_taken { 0x80115858 } else { 0x80115840 };
            }
            0x80115840 => {
                p.cycles += 6;
                p.r[19] = p.r[18].wrapping_add(0x000005A4);
                p.r[20] = p.r[18].wrapping_add(0x0000014C);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000090));
                p.r[22] = p.r[18].wrapping_add(0x00000014);
                p.r[21] = p.r[18].wrapping_add(0x0000000C);
                p.pc = 0x80115868;
            }
            0x80115858 => {
                p.cycles += 4;
                p.r[17] = p.r[18].wrapping_add(0x0000071C);
                p.r[19] = p.r[18].wrapping_add(0x000005E4);
                p.r[20] = p.r[18].wrapping_add(0x000004FC);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000030));
                p.pc = 0x80115868;
            }
            0x80115868 => {
                p.cycles += 12;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[16].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801158A4 } else { 0x80115898 };
            }
            0x80115898 => {
                p.cycles += 3;
                p.w16(p.r[17].wrapping_add(0x00000008), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x0000000A), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x0000000C), 0u32 as u16);
                p.pc = 0x801158A4;
            }
            0x801158A4 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0u32 | 0xA;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x801159C0 } else { 0x801158BC };
            }
            0x801158BC => {
                p.cycles += 12;
                p.w32(p.r[20].wrapping_add(0x000000A0), 0u32);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.w32(p.r[17].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000018));
                                p.w32(p.r[17].wrapping_add(0x00000024), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.w32(p.r[17].wrapping_add(0x00000028), p.r[2]);
                p.r[31] = 0x801158EC;
                p.pc = 0x800F34D4;
                return;
            }
            0x801158EC => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000018));
                p.r[6] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[31] = 0x80115900;
                p.pc = 0x800EFF34;
                return;
            }
            0x80115900 => {
                p.cycles += 3;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x8011590C;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800F3628;
                return;
            }
            0x8011590C => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[31] = 0x80115918;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x800F3670;
                return;
            }
            0x80115918 => {
                p.cycles += 3;
                p.r[5] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                p.r[31] = 0x80115924;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800F0944;
                return;
            }
            0x80115924 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x80115984 } else { 0x80115934 };
            }
            0x80115934 => {
                p.cycles += 20;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000020));
                                p.w32(p.r[22].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000024));
                                p.w32(p.r[22].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000028));
                                p.w32(p.r[22].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000002C));
                                p.w16(p.r[21].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                                p.w16(p.r[21].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.w16(p.r[21].wrapping_add(0x00000004), p.r[2] as u16);
                p.pc = 0x80115990;
            }
            0x80115984 => {
                p.cycles += 3;
                p.r[5] = p.r[23] << 16;
                p.r[31] = 0x80115990;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80115A48;
                return;
            }
            0x80115990 => {
                p.cycles += 12;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000018));
                                p.w32(p.r[3].wrapping_add(0x000000AC), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.pc = 0x801159C0;
            }
            0x801159C0 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0u32 | 0xB;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x801159DC } else { 0x801159D8 };
                if b_taken { return; }
            }
            0x801159D8 => {
                p.cycles += 1;
                p.w32(p.r[20].wrapping_add(0x000000A0), p.r[2]);
                p.pc = 0x801159DC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801159dc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801159DC => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0u32 | 0x28;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80115A04 } else { 0x801159F4 };
            }
            0x801159F4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.w8(p.r[16].wrapping_add(0x00000000), 0u32 as u8);
                p.pc = 0x80115A04;
            }
            0x80115A04 => {
                p.cycles += 4;
                p.r[23] = p.r[23].wrapping_add(0x00000001);
                p.r[2] = if (p.r[23] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[30] = p.r[30].wrapping_add(0x00000028);
                p.pc = if b_taken { 0x80115810 } else { 0x80115A14 };
                if b_taken { return; }
            }
            0x80115A14 => {
                p.cycles += 13;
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
                p.pc = j_tgt;
                return;
            }
            0x80115A48 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[31] = 0x80115A6C;
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.pc = 0x80129AF8;
                return;
            }
            0x80115A6C => {
                p.cycles += 4;
                p.r[3] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[3] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                p.pc = if b_taken { 0x80115BD8 } else { 0x80115A7C };
                if b_taken { return; }
            }
            0x80115A7C => {
                p.cycles += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFF250));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x80115A94 => {
                p.cycles += 7;
                p.r[17] = 0u32 | 0x1;
                p.r[2] = 0u32 | 0x4A;
                p.w32(p.r[16].wrapping_add(0x000005D0), p.r[2]);
                p.r[2] = 0u32 | 0x35;
                p.w16(p.r[16].wrapping_add(0x0000053C), p.r[2] as u16);
                p.r[2] = p.r[17] & 0xFF;
                p.pc = 0x80115BDC;
                return;
            }
            0x80115AB0 => {
                p.cycles += 3;
                p.r[2] = p.r[18] << 16;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80115ACC } else { 0x80115ABC };
            }
            0x80115ABC => {
                p.cycles += 4;
                p.r[2] = 0u32 | 0x43;
                p.w32(p.r[16].wrapping_add(0x000005D0), p.r[2]);
                p.r[2] = 0u32 | 0x45;
                p.pc = 0x80115BD0;
                return;
            }
            0x80115ACC => {
                p.cycles += 4;
                p.r[2] = 0u32 | 0x34;
                p.w32(p.r[16].wrapping_add(0x000005D0), p.r[2]);
                p.r[2] = 0u32 | 0x33;
                p.pc = 0x80115BD0;
                return;
            }
            0x80115ADC => {
                p.cycles += 3;
                p.r[2] = p.r[18] << 16;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80115AF8 } else { 0x80115AE8 };
            }
            0x80115AE8 => {
                p.cycles += 4;
                p.r[2] = 0u32 | 0x52;
                p.w32(p.r[16].wrapping_add(0x000005D0), p.r[2]);
                p.r[2] = 0u32 | 0x37;
                p.pc = 0x80115BD0;
                return;
            }
            0x80115AF8 => {
                p.cycles += 4;
                p.r[2] = 0u32 | 0x3D;
                p.w32(p.r[16].wrapping_add(0x000005D0), p.r[2]);
                p.r[2] = 0u32 | 0x3B;
                p.pc = 0x80115BD0;
                return;
            }
            0x80115B08 => {
                p.cycles += 3;
                p.r[2] = p.r[18] << 16;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80115B24 } else { 0x80115B14 };
            }
            0x80115B14 => {
                p.cycles += 4;
                p.r[2] = 0u32 | 0x56;
                p.w32(p.r[16].wrapping_add(0x000005D0), p.r[2]);
                p.r[2] = 0u32 | 0x31;
                p.pc = 0x80115BD0;
                return;
            }
            0x80115B24 => {
                p.cycles += 4;
                p.r[2] = 0u32 | 0x57;
                p.w32(p.r[16].wrapping_add(0x000005D0), p.r[2]);
                p.r[2] = 0u32 | 0x58;
                p.pc = 0x80115BD0;
                return;
            }
            0x80115B34 => {
                p.cycles += 3;
                p.r[2] = p.r[18] << 16;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x3B;
                p.pc = if b_taken { 0x80115B50 } else { 0x80115B40 };
            }
            0x80115B40 => {
                p.cycles += 4;
                p.r[2] = 0u32 | 0x2;
                p.w32(p.r[16].wrapping_add(0x000005D0), 0u32);
                p.pc = 0x80115BD0;
                return;
            }
            0x80115B50 => {
                p.cycles += 3;
                p.w32(p.r[16].wrapping_add(0x000005D0), p.r[2]);
                p.r[2] = 0u32 | 0x3C;
                p.pc = 0x80115BD0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80115b5c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80115B5C => {
                p.cycles += 4;
                p.r[2] = p.r[18] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != 0u32;
                p.r[2] = 0u32 | 0x4F;
                p.pc = if b_taken { 0x80115B78 } else { 0x80115B6C };
            }
            0x80115B6C => {
                p.cycles += 3;
                p.w32(p.r[16].wrapping_add(0x000005D0), p.r[2]);
                p.r[2] = 0u32 | 0x51;
                p.pc = 0x80115BD0;
            }
            0x80115B78 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x80115B94 } else { 0x80115B84 };
            }
            0x80115B84 => {
                p.cycles += 4;
                p.r[2] = 0u32 | 0xB;
                p.w32(p.r[16].wrapping_add(0x000005D0), 0u32);
                p.pc = 0x80115BD0;
            }
            0x80115B94 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[2];
                p.r[17] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80115BD8 } else { 0x80115B9C };
            }
            0x80115B9C => {
                p.cycles += 4;
                p.r[2] = 0u32 | 0x42;
                p.w32(p.r[16].wrapping_add(0x000005D0), p.r[2]);
                p.r[2] = 0u32 | 0x86;
                p.pc = 0x80115BD0;
            }
            0x80115BAC => {
                p.cycles += 3;
                p.r[2] = p.r[18] << 16;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x2E;
                p.pc = if b_taken { 0x80115BC4 } else { 0x80115BB8 };
            }
            0x80115BB8 => {
                p.cycles += 3;
                p.w32(p.r[16].wrapping_add(0x000005D0), p.r[2]);
                p.r[2] = 0u32 | 0x9;
                p.pc = 0x80115BD0;
            }
            0x80115BC4 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x2F;
                p.w32(p.r[16].wrapping_add(0x000005D0), p.r[2]);
                p.r[2] = 0u32 | 0x26;
                p.pc = 0x80115BD0;
            }
            0x80115BD0 => {
                p.cycles += 2;
                p.w16(p.r[16].wrapping_add(0x0000053C), p.r[2] as u16);
                p.r[17] = 0u32 | 0x1;
                p.pc = 0x80115BD8;
            }
            0x80115BD8 => {
                p.cycles += 1;
                p.r[2] = p.r[17] & 0xFF;
                p.pc = 0x80115BDC;
            }
            0x80115BDC => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80115BEC } else { 0x80115BE4 };
            }
            0x80115BE4 => {
                p.cycles += 2;
                p.r[31] = 0x80115BEC;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800F6518;
                return;
            }
            0x80115BEC => {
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
            0x80115C08 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x00007958);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.pc = 0x80115C2C;
            }
            0x80115C2C => {
                p.cycles += 2;
                p.r[31] = 0x80115C34;
                p.pc = 0x8014952C;
                return;
            }
            0x80115C34 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x80115C40;
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x80149444;
                return;
            }
            0x80115C40 => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.w32(p.r[2].wrapping_add(0x0000011C), p.r[18]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[16] = p.r[16].wrapping_add(0x00000028);
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.r[2] = if (p.r[17] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80115C2C } else { 0x80115C68 };
                if p.cycles >= p.next_event { return; }
            }
            0x80115C68 => {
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
            0x80115C84 => {
                p.cycles += 21;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1;
                p.r[4] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00007448);
                p.r[2] = 0u32.wrapping_add(0xFFFFFD30);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000000C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000008), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000004), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000000), p.r[16]);
                p.w32(p.r[28].wrapping_add(0x0000058C), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000590), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000594), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000598), 0u32);
                p.w32(p.r[28].wrapping_add(0x0000059C), 0u32);
                p.w8(p.r[28].wrapping_add(0x00000584), 0u32 as u8);
                p.pc = 0x80115CD8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80115cd8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80115CD8 => {
                p.cycles += 18;
                p.w8(p.r[3].wrapping_add(0x00000018), 0u32 as u8);
                p.w8(p.r[3].wrapping_add(0x0000001A), 0u32 as u8);
                p.w8(p.r[3].wrapping_add(0x00000019), 0u32 as u8);
                p.w32(p.r[3].wrapping_add(0x00000004), 0u32);
                p.w32(p.r[3].wrapping_add(0x00000008), 0u32);
                p.w32(p.r[3].wrapping_add(0x00000010), p.r[6]);
                p.w32(p.r[3].wrapping_add(0x0000000C), 0u32);
                p.w32(p.r[3].wrapping_add(0x00000000), 0u32);
                p.w8(p.r[3].wrapping_add(0x0000001C), p.r[4] as u8);
                p.w8(p.r[3].wrapping_add(0x0000001D), p.r[4] as u8);
                p.w8(p.r[3].wrapping_add(0x0000001E), p.r[4] as u8);
                p.w8(p.r[3].wrapping_add(0x0000001F), p.r[4] as u8);
                p.w8(p.r[3].wrapping_add(0x00000020), p.r[4] as u8);
                p.w8(p.r[3].wrapping_add(0x00000021), p.r[4] as u8);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000024);
                p.pc = if b_taken { 0x80115CD8 } else { 0x80115D20 };
                if p.cycles >= p.next_event { return; }
            }
            0x80115D20 => {
                p.cycles += 48;
                p.r[2] = 0u32 | 0x3;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007530), p.r[2]);
                p.r[2] = 0u32 | 0x2;
                p.r[3] = 0u32 | 0x1;
                p.r[12] = 0u32 | 0xB;
                p.r[15] = 0u32 | 0xA;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x0000762C), p.r[2]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007704), p.r[2]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007770), p.r[2]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007800), p.r[2]);
                p.r[2] = 0u32 | 0x28;
                p.r[5] = 0u32 | 0x2;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x0000745C), p.r[2]);
                p.r[2] = 0u32 | 0x2B;
                p.r[19] = 0u32 | 0xC;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007480), p.r[2]);
                p.r[2] = 0u32 | 0x2A;
                p.r[6] = 0u32 | 0x4;
                p.r[17] = 0u32 | 0x10;
                p.r[16] = 0u32 | 0x18;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x000074A4), p.r[2]);
                p.r[2] = 0u32 | 0x4;
                p.r[20] = 0u32 | 0x3;
                p.r[21] = 0u32 | 0x11;
                p.r[14] = 0u32 | 0x19;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x000074C8), p.r[2]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x000074EC), p.r[2]);
                p.r[2] = 0u32 | 0x7;
                p.r[13] = 0u32 | 0x13;
                p.r[18] = 0u32 | 0x12;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007510), p.r[2]);
                p.r[2] = 0u32 | 0x12;
                p.r[4] = 0u32 | 0x15;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007534), p.r[2]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007558), p.r[2]);
                p.pc = 0x80115DE0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80115de0(p: &mut Psx) {
    match p.pc {
            0x80115DE0 => {
                p.cycles += 296;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x0000757C), p.r[2]);
                p.r[2] = 0u32 | 0x24;
                p.r[8] = 0u32 | 0x9;
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00007464), p.r[3] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00007465), p.r[12] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00007466), p.r[15] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00007489), p.r[5] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x0000748A), p.r[12] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x0000748B), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000074AE), p.r[19] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000074AF), p.r[12] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000074B0), p.r[3] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000074D2), p.r[6] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000074D3), p.r[17] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000074D4), p.r[16] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000074F9), p.r[20] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000074F8), p.r[17] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00007518), p.r[21] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x0000751D), p.r[14] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x0000753C), p.r[13] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x0000753D), p.r[18] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000075A8), p.r[4] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000075A9), p.r[13] as u8);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x000075A0), p.r[2]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x000075C4), p.r[2]);
                p.r[2] = 0u32 | 0x23;
                p.r[9] = 0u32 | 0x16;
                p.r[11] = 0u32 | 0xF;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x000075E8), p.r[2]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x0000760C), p.r[2]);
                p.r[2] = 0u32 | 0x1E;
                p.r[10] = 0u32 | 0x1C;
                p.r[22] = 0u32 | 0xD;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007630), p.r[2]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007654), p.r[2]);
                p.r[2] = 0u32 | 0x10;
                p.r[7] = 0u32 | 0x1E;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007678), p.r[2]);
                p.r[2] = 0u32 | 0xC;
                p.r[23] = 0u32 | 0x5;
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000075AA), p.r[13] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000075AD), p.r[15] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000075CC), p.r[12] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000075CD), p.r[4] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000075CE), p.r[8] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000075D1), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000075F0), p.r[5] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000075F1), p.r[19] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000075F2), p.r[4] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000075F3), p.r[15] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000075F4), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000075F5), p.r[3] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00007615), p.r[9] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00007616), p.r[9] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00007617), p.r[4] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00007618), p.r[12] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00007619), p.r[5] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x0000763A), p.r[11] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x0000763B), p.r[9] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00007682), p.r[16] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00007683), p.r[10] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00007684), p.r[9] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00007685), p.r[22] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000076A4), p.r[20] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000076A5), p.r[6] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000076A7), p.r[21] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000076A8), p.r[7] as u8);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x0000769C), p.r[2]);
                p.r[2] = 0u32 | 0x38;
                p.r[6] = 0u32 | 0x1D;
                p.r[3] = 0u32 | 0x6;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x000076C0), p.r[2]);
                p.r[2] = 0u32 | 0xB;
                p.r[5] = 0u32 | 0x1A;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x000076E4), p.r[2]);
                p.r[2] = 0u32 | 0x19;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007708), p.r[2]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x0000772C), p.r[2]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007750), p.r[2]);
                p.r[2] = 0u32 | 0x1B;
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000076A9), p.r[16] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000076C8), p.r[17] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000076CB), p.r[23] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000076CC), p.r[14] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000076CD), p.r[7] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000076EC), p.r[6] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000076ED), p.r[14] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000076F0), p.r[3] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000076F1), p.r[13] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00007710), p.r[5] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00007711), p.r[6] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00007712), p.r[18] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00007713), p.r[3] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00007714), p.r[8] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00007715), p.r[8] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00007758), p.r[19] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00007759), p.r[5] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x0000775A), p.r[5] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x0000775B), p.r[8] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x0000775C), p.r[15] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x0000775D), p.r[12] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x0000777C), p.r[22] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x0000777D), p.r[11] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x0000777E), p.r[10] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x0000777F), p.r[5] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00007780), p.r[4] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00007781), p.r[4] as u8);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007774), p.r[2]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007798), p.r[2]);
                p.r[2] = 0u32 | 0x3C;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x000077BC), p.r[2]);
                p.r[2] = 0u32 | 0x37;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x000077E0), p.r[2]);
                p.r[2] = 0u32 | 0x3E;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007804), p.r[2]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007828), p.r[2]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x0000784C), p.r[2]);
                p.r[2] = 0u32 | 0x3F;
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000077C5), p.r[20] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000077C6), p.r[17] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000077C7), p.r[7] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000077C8), p.r[10] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000077C9), p.r[11] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000077E8), p.r[7] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000077E9), p.r[21] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000077EA), p.r[23] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000077EC), p.r[18] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000077ED), p.r[6] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x0000780C), p.r[9] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x0000780D), p.r[10] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x0000780E), p.r[6] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x0000780F), p.r[13] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00007810), p.r[4] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00007811), p.r[4] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00007854), p.r[11] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00007855), p.r[16] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00007856), p.r[7] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00007857), p.r[6] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00007858), p.r[5] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00007859), p.r[9] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00007878), p.r[10] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00007879), p.r[7] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x0000787A), p.r[14] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x0000787B), p.r[18] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x0000787C), p.r[13] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x0000787D), p.r[5] as u8);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007870), p.r[2]);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x0000789C), p.r[16] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x0000789D), p.r[17] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x0000789E), p.r[21] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x0000789F), p.r[14] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000078A0), p.r[6] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x000078A1), p.r[10] as u8);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007894), p.r[2]);
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000000C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000008));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000004));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000000));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80116280(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80116280 => {
                p.cycles += 6;
                p.r[5] = p.r[4].wrapping_add(0u32);
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x4;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x801162A4 } else { 0x80116298 };
            }
            0x80116298 => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x00000010)) as u32;
                p.r[3] = p.r[2] & 0xFFFF;
                p.pc = 0x801162C4;
            }
            0x801162A4 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x5;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x801162C4 } else { 0x801162B8 };
            }
            0x801162B8 => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x00000024)) as u32;
                                p.r[3] = p.r[2] & 0xFFFF;
                p.pc = 0x801162C4;
            }
            0x801162C4 => {
                p.cycles += 2;
                let b_taken = (p.r[3] as i32) < 0;
                p.r[2] = p.r[3] << 3;
                p.pc = if b_taken { 0x80116308 } else { 0x801162CC };
            }
            0x801162CC => {
                p.cycles += 15;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0u32 | 0x1;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1].wrapping_add(0x00007460), p.r[3] as u8);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000058C));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00007458));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x00007448), p.r[5]);
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w32(p.r[28].wrapping_add(0x0000058C), p.r[3]);
                p.pc = 0x80116308;
            }
            0x80116308 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80116310 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[31] = 0x80116324;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = 0x8011EDAC;
                return;
            }
            0x80116324 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x4;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x80116344 } else { 0x80116330 };
            }
            0x80116330 => {
                p.cycles += 2;
                p.r[31] = 0x80116338;
                p.pc = 0x8011EDAC;
                return;
            }
            0x80116338 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x2;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8011635C } else { 0x80116344 };
            }
            0x80116344 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000590));
                                p.r[2] = if (p.r[2] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x6;
                p.pc = if b_taken { 0x8011635C } else { 0x80116358 };
            }
            0x80116358 => {
                p.cycles += 1;
                p.w32(p.r[28].wrapping_add(0x00000590), p.r[2]);
                p.pc = 0x8011635C;
            }
            0x8011635C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000590));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x801163A0 } else { 0x8011636C };
            }
            0x8011636C => {
                p.cycles += 1;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = 0x80116370;
            }
            0x80116370 => {
                p.cycles += 2;
                p.r[31] = 0x80116378;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80116F30;
                return;
            }
            0x80116378 => {
                p.cycles += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w8(p.r[1].wrapping_add(0x00007460), 0u32 as u8);
                p.r[31] = 0x8011638C;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800F20C8;
                return;
            }
            0x8011638C => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000590));
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000024);
                p.pc = if b_taken { 0x80116370 } else { 0x801163A0 };
                if p.cycles >= p.next_event { return; }
            }
            0x801163A0 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801163B8 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF98);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[19]);
                p.r[19] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[17]);
                p.r[31] = 0x801163EC;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                p.pc = 0x8015531C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801163ec(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801163EC => {
                p.cycles += 8;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000594));
                p.r[4] = p.r8(p.r[28].wrapping_add(0x00000584)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000594), p.r[2]);
                let b_taken = p.r[4] == 0u32;
                p.r[2] = if (p.r[2] as i32) < 361 { 1 } else { 0 };
                p.pc = if b_taken { 0x80116418 } else { 0x8011640C };
            }
            0x8011640C => {
                p.cycles += 3;
                p.r[19] = p.r32(p.r[28].wrapping_add(0x00000588));
                p.pc = 0x80116704;
                return;
            }
            0x80116418 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80116704 } else { 0x80116420 };
                if b_taken { return; }
            }
            0x80116420 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000590));
                                p.r[2] = if (p.r[3] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8011643C } else { 0x80116434 };
            }
            0x80116434 => {
                p.cycles += 2;
                p.r[23] = 0u32 | 0x6;
                p.pc = 0x80116480;
            }
            0x8011643C => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 18 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x6;
                p.pc = if b_taken { 0x80116450 } else { 0x80116448 };
            }
            0x80116448 => {
                p.cycles += 2;
                p.r[23] = 0u32 | 0x12;
                p.pc = 0x80116480;
            }
            0x80116450 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 25 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x12;
                p.pc = if b_taken { 0x80116464 } else { 0x8011645C };
            }
            0x8011645C => {
                p.cycles += 2;
                p.r[23] = 0u32 | 0x19;
                p.pc = 0x80116480;
            }
            0x80116464 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 29 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x19;
                p.pc = if b_taken { 0x80116478 } else { 0x80116470 };
            }
            0x80116470 => {
                p.cycles += 2;
                p.r[23] = 0u32 | 0x1D;
                p.pc = 0x80116480;
            }
            0x80116478 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.r[23] = 0u32.wrapping_add(0u32);
                p.pc = 0x80116480;
            }
            0x80116480 => {
                p.cycles += 4;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[17] as i32) < (p.r[23] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[20] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80116704 } else { 0x80116490 };
                if b_taken { return; }
            }
            0x80116490 => {
                p.cycles += 13;
                p.r[2] = p.r[17] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[21] = p.r[2] << 2;
                p.r[8] = 0x801B0000;
                p.r[8] = p.r[8].wrapping_add(0xFFFF99F8);
                p.r[3] = p.r[8].wrapping_add(0x0000008C);
                p.r[2] = p.r[17] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = p.r[17] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.pc = 0x801164C4;
            }
            0x801164C4 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[21]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00007460)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801166D0 } else { 0x801164DC };
                if b_taken { return; }
            }
            0x801164DC => {
                p.cycles += 2;
                p.r[31] = 0x801164E4;
                p.r[18] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011CEDC;
                return;
            }
            0x801164E4 => {
                p.cycles += 3;
                p.r[30] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[30] as i32) <= 0;
                p.r[2] = p.r[20] & 0xFF;
                p.pc = if b_taken { 0x801166D0 } else { 0x801164F0 };
                if b_taken { return; }
            }
            0x801164F0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[9] = p.r[17] << 2;
                p.pc = if b_taken { 0x801166D0 } else { 0x801164F8 };
                if b_taken { return; }
            }
            0x801164F8 => {
                p.cycles += 4;
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[9]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[8]);
                p.pc = 0x80116508;
            }
            0x80116508 => {
                p.cycles += 2;
                p.r[31] = 0x80116510;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80116510(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80116510 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000594));
                                p.r[3] = if (p.r[3] as i32) < 781 { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x801165F4 } else { 0x80116524 };
            }
            0x80116524 => {
                p.cycles += 26;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[8] = 0x801B0000;
                p.r[8] = p.r[8].wrapping_add(0xFFFF99F8);
                p.r[2] = p.r[9].wrapping_add(p.r[8]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[22]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFF9854));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x000006FC));
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[9].wrapping_add(0x00000000));
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4].wrapping_sub(p.r[5]);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[22]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0xFFFF9858));
                p.r[6] = p.r32(p.r[16].wrapping_add(0x00000700));
                p.r[2] = p.r[3] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.r[5] = p.r[5].wrapping_add(p.r[3]);
                p.r[31] = 0x8011658C;
                p.r[5] = p.r[5].wrapping_sub(p.r[6]);
                p.pc = 0x80140E04;
                return;
            }
            0x8011658C => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000710));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x801165A0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x80156ABC;
                return;
            }
            0x801165A0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x801165B4 } else { 0x801165B0 };
            }
            0x801165B0 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x801165B4;
            }
            0x801165B4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 227 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80116654 } else { 0x801165C0 };
            }
            0x801165C0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000594));
                                p.r[2] = if (p.r[2] as i32) < 1081 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80116658 } else { 0x801165D4 };
            }
            0x801165D4 => {
                p.cycles += 2;
                p.r[31] = 0x801165DC;
                p.pc = 0x80138888;
                return;
            }
            0x801165DC => {
                p.cycles += 4;
                p.r[2] = p.r[2] & 0x3;
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] != p.r[3];
                p.r[16] = p.r[20] & 0xFF;
                p.pc = if b_taken { 0x8011665C } else { 0x801165EC };
            }
            0x801165EC => {
                p.cycles += 2;
                p.r[20] = 0u32 | 0x1;
                p.pc = 0x80116658;
            }
            0x801165F4 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000005CC)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[17];
                p.pc = if b_taken { 0x80116658 } else { 0x8011660C };
            }
            0x8011660C => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000614)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[17];
                p.pc = if b_taken { 0x80116658 } else { 0x80116624 };
            }
            0x80116624 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000065C)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[17];
                p.pc = if b_taken { 0x80116658 } else { 0x8011663C };
            }
            0x8011663C => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000006A4)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[17];
                p.r[16] = p.r[20] & 0xFF;
                p.pc = if b_taken { 0x8011665C } else { 0x80116654 };
            }
            0x80116654 => {
                p.cycles += 1;
                p.r[20] = 0u32 | 0x1;
                p.pc = 0x80116658;
            }
            0x80116658 => {
                p.cycles += 1;
                p.r[16] = p.r[20] & 0xFF;
                p.pc = 0x8011665C;
            }
            0x8011665C => {
                p.cycles += 2;
                let b_taken = p.r[16] == 0u32;
                p.r[3] = 0u32 | 0x1;
                p.pc = if b_taken { 0x801166B8 } else { 0x80116664 };
                if b_taken { return; }
            }
            0x80116664 => {
                p.cycles += 14;
                p.r[19] = p.r[17].wrapping_add(0u32);
                p.r[2] = 0u32.wrapping_add(0xFFFFFE20);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[21]);
                p.w8(p.r[1].wrapping_add(0x00007462), p.r[3] as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[21]);
                p.w32(p.r[1].wrapping_add(0x00007450), p.r[2]);
                p.w8(p.r[28].wrapping_add(0x00000584), p.r[3] as u8);
                p.w32(p.r[28].wrapping_add(0x00000588), p.r[17]);
                p.w32(p.r[28].wrapping_add(0x00000594), 0u32);
                p.w32(p.r[28].wrapping_add(0x0000059C), 0u32);
                p.r[31] = 0x8011669C;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x800F2288;
                return;
            }
            0x8011669C => {
                p.cycles += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[21]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x0000745C));
                p.r[31] = 0x801166B0;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x800F2420;
                return;
            }
            0x801166B0 => {
                p.cycles += 2;
                p.r[31] = 0x801166B8;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80116F30;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801166b8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801166B8 => {
                p.cycles += 4;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < (p.r[30] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801166D0 } else { 0x801166C8 };
            }
            0x801166C8 => {
                p.cycles += 2;
                let b_taken = p.r[16] == 0u32;
                p.pc = if b_taken { 0x80116508 } else { 0x801166D0 };
                if b_taken { return; }
            }
            0x801166D0 => {
                p.cycles += 10;
                p.r[21] = p.r[21].wrapping_add(0x00000024);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[23] as i32) { 1 } else { 0 };
                p.r[8] = p.r[8].wrapping_add(0x00000004);
                p.r[9] = p.r[9].wrapping_add(0x0000000C);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[8]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[9]);
                p.pc = if b_taken { 0x80116704 } else { 0x801166F8 };
            }
            0x801166F8 => {
                p.cycles += 3;
                p.r[2] = p.r[20] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801164C4 } else { 0x80116704 };
                if b_taken { return; }
            }
            0x80116704 => {
                p.cycles += 2;
                let b_taken = (p.r[19] as i32) < 0;
                p.r[2] = p.r[19] << 3;
                p.pc = if b_taken { 0x80116B18 } else { 0x8011670C };
                if b_taken { return; }
            }
            0x8011670C => {
                p.cycles += 8;
                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.r[16] = p.r[2] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00007461)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801168D4 } else { 0x8011672C };
                if b_taken { return; }
            }
            0x8011672C => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000594));
                                p.r[2] = if (p.r[2] as i32) < 600 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80116748 } else { 0x80116740 };
            }
            0x80116740 => {
                p.cycles += 2;
                p.r[31] = 0x80116748;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80116FF8;
                return;
            }
            0x80116748 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00007450));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x801167C0 } else { 0x80116760 };
            }
            0x80116760 => {
                p.cycles += 2;
                p.r[31] = 0x80116768;
                p.pc = 0x8015531C;
                return;
            }
            0x80116768 => {
                p.cycles += 15;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00007450));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[4] << 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = p.lo;
                                                p.op_mult(p.r[3], p.r[4]);
                p.r[2] = p.lo;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x801167A8 } else { 0x801167A4 };
            }
            0x801167A4 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x0000000F);
                p.pc = 0x801167A8;
            }
            0x801167A8 => {
                p.cycles += 6;
                p.r[2] = ((p.r[2] as i32) >> 4) as u32;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0x0000744C), p.r[2]);
                p.r[17] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x801167D0;
            }
            0x801167C0 => {
                p.cycles += 4;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0x0000744C), 0u32);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = 0x801167D0;
            }
            0x801167D0 => {
                p.cycles += 9;
                p.r[2] = p.r[19] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.r[16] = p.r[2] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x0000744C));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x801167F8 } else { 0x801167F4 };
            }
            0x801167F4 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x0000001F);
                p.pc = 0x801167F8;
            }
            0x801167F8 => {
                p.cycles += 3;
                p.r[2] = ((p.r[2] as i32) >> 5) as u32;
                p.r[31] = 0x80116804;
                p.r[17] = p.r[17].wrapping_add(p.r[2]);
                p.pc = 0x8015531C;
                return;
            }
            0x80116804 => {
                p.cycles += 6;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 11) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[2] = if (p.r[2] as i32) < (p.r[17] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80116848 } else { 0x8011681C };
                if b_taken { return; }
            }
            0x8011681C => {
                p.cycles += 2;
                p.r[31] = 0x80116824;
                p.pc = 0x8015531C;
                return;
            }
            0x80116824 => {
                p.cycles += 9;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00007450));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0x00007450), p.r[3]);
                p.pc = 0x80116848;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80116848(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80116848 => {
                p.cycles += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0x0000744C), p.r[17]);
                p.r[31] = 0x8011685C;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80116B4C;
                return;
            }
            0x8011685C => {
                p.cycles += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x0000744C));
                p.r[31] = 0x80116870;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x800F25F4;
                return;
            }
            0x80116870 => {
                p.cycles += 9;
                p.r[2] = p.r[19] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF985C));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80116B18 } else { 0x80116894 };
                if b_taken { return; }
            }
            0x80116894 => {
                p.cycles += 14;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0x00007460), 0u32 as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000590));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00007458));
                p.w8(p.r[28].wrapping_add(0x00000584), 0u32 as u8);
                p.w32(p.r[28].wrapping_add(0x00000594), 0u32);
                p.w32(p.r[28].wrapping_add(0x0000059C), 0u32);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000590), p.r[2]);
                p.r[31] = 0x801168CC;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80116D94;
                return;
            }
            0x801168CC => {
                p.cycles += 2;
                p.pc = 0x80116B18;
                return;
            }
            0x801168D4 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00007462)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFE20);
                p.pc = if b_taken { 0x80116B18 } else { 0x801168EC };
                if b_taken { return; }
            }
            0x801168EC => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00007450));
                                let b_taken = p.r[3] == p.r[2];
                p.r[2] = p.r[3].wrapping_add(0x00000167);
                p.pc = if b_taken { 0x80116930 } else { 0x80116904 };
            }
            0x80116904 => {
                p.cycles += 3;
                p.r[2] = if p.r[2] < 0x00000004 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3].wrapping_add(0x000000EF);
                p.pc = if b_taken { 0x80116930 } else { 0x80116910 };
            }
            0x80116910 => {
                p.cycles += 3;
                p.r[2] = if p.r[2] < 0x00000004 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3].wrapping_add(0x00000077);
                p.pc = if b_taken { 0x80116930 } else { 0x8011691C };
            }
            0x8011691C => {
                p.cycles += 3;
                p.r[2] = if p.r[2] < 0x00000004 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[3] as i32) < -9 { 1 } else { 0 };
                p.pc = if b_taken { 0x80116930 } else { 0x80116928 };
            }
            0x80116928 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[19] << 3;
                p.pc = if b_taken { 0x801169AC } else { 0x80116930 };
            }
            0x80116930 => {
                p.cycles += 2;
                p.r[31] = 0x80116938;
                p.pc = 0x800D1C18;
                return;
            }
            0x80116938 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[19] << 1;
                p.pc = if b_taken { 0x80116960 } else { 0x80116940 };
            }
            0x80116940 => {
                p.cycles += 6;
                p.r[4] = p.r[4].wrapping_add(p.r[19]);
                p.r[4] = p.r[4] << 2;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFF9854);
                p.r[31] = 0x80116958;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.pc = 0x800D3550;
                return;
            }
            0x80116958 => {
                p.cycles += 2;
                p.pc = 0x8011697C;
            }
            0x80116960 => {
                p.cycles += 7;
                p.r[4] = p.r[4].wrapping_add(p.r[19]);
                p.r[4] = p.r[4] << 2;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFF9854);
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[31] = 0x8011697C;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x8011697C => {
                p.cycles += 2;
                p.r[31] = 0x80116984;
                p.pc = 0x800D3590;
                return;
            }
            0x80116984 => {
                p.cycles += 9;
                p.r[3] = 0xAAAA0000;
                p.r[3] = p.r[3] | 0xAAAB;
                p.op_multu(p.r[2], p.r[3]);
                p.r[4] = 0u32 | 0x1F;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x63;
                p.r[8] = p.hi;
                p.r[31] = 0x801169A8;
                p.r[5] = p.r[8] >> 1;
                p.pc = 0x800D3334;
                return;
            }
            0x801169A8 => {
                p.cycles += 1;
                p.r[2] = p.r[19] << 3;
                p.pc = 0x801169AC;
            }
            0x801169AC => {
                p.cycles += 9;
                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00007450));
                                p.r[2] = if (p.r[3] as i32) < -360 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[3] as i32) < -240 { 1 } else { 0 };
                p.pc = if b_taken { 0x801169E4 } else { 0x801169D0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801169d0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801169D0 => {
                p.cycles += 2;
                p.r[31] = 0x801169D8;
                p.pc = 0x80138888;
                return;
            }
            0x801169D8 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1F;
                p.r[3] = 0u32 | 0x11;
                p.pc = 0x80116A2C;
            }
            0x801169E4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[3] as i32) < -120 { 1 } else { 0 };
                p.pc = if b_taken { 0x80116A00 } else { 0x801169EC };
            }
            0x801169EC => {
                p.cycles += 2;
                p.r[31] = 0x801169F4;
                p.pc = 0x80138888;
                return;
            }
            0x801169F4 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x3F;
                p.r[3] = 0u32 | 0x1E;
                p.pc = 0x80116A2C;
            }
            0x80116A00 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80116A1C } else { 0x80116A08 };
            }
            0x80116A08 => {
                p.cycles += 2;
                p.r[31] = 0x80116A10;
                p.pc = 0x80138888;
                return;
            }
            0x80116A10 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x3F;
                p.r[3] = 0u32 | 0x22;
                p.pc = 0x80116A2C;
            }
            0x80116A1C => {
                p.cycles += 2;
                p.r[31] = 0x80116A24;
                p.pc = 0x80138888;
                return;
            }
            0x80116A24 => {
                p.cycles += 2;
                p.r[2] = p.r[2] & 0x3F;
                p.r[3] = 0u32 | 0x1F;
                p.pc = 0x80116A2C;
            }
            0x80116A2C => {
                p.cycles += 11;
                p.r[17] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = p.r[19] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF985C));
                                p.r[2] = if (p.r[3] as i32) < 4921 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[3] as i32) < 4752 { 1 } else { 0 };
                p.pc = if b_taken { 0x80116A60 } else { 0x80116A58 };
            }
            0x80116A58 => {
                p.cycles += 2;
                p.r[17] = 0u32.wrapping_add(0xFFFFFFD8);
                p.pc = 0x80116A6C;
            }
            0x80116A60 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[19] << 3;
                p.pc = if b_taken { 0x80116A70 } else { 0x80116A68 };
            }
            0x80116A68 => {
                p.cycles += 1;
                p.r[17] = 0u32 | 0x28;
                p.pc = 0x80116A6C;
            }
            0x80116A6C => {
                p.cycles += 1;
                p.r[2] = p.r[19] << 3;
                p.pc = 0x80116A70;
            }
            0x80116A70 => {
                p.cycles += 8;
                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.r[16] = p.r[2] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x0000744C));
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x80116A90;
                p.r[6] = 0u32 | 0x4B;
                p.pc = 0x80156C70;
                return;
            }
            0x80116A90 => {
                p.cycles += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0x0000744C), p.r[2]);
                p.r[31] = 0x80116AA4;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80116B4C;
                return;
            }
            0x80116AA4 => {
                p.cycles += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x0000744C));
                p.r[31] = 0x80116AB8;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x800F25F4;
                return;
            }
            0x80116AB8 => {
                p.cycles += 2;
                p.r[31] = 0x80116AC0;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80116FF8;
                return;
            }
            0x80116AC0 => {
                p.cycles += 2;
                p.r[31] = 0x80116AC8;
                p.pc = 0x8015531C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80116ac8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80116AC8 => {
                p.cycles += 11;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00007450));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0x00007450), p.r[3]);
                let b_taken = (p.r[3] as i32) < 0;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80116B18 } else { 0x80116AF4 };
            }
            0x80116AF4 => {
                p.cycles += 9;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0x00007462), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0x00007461), p.r[2] as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0x0000744C), 0u32);
                p.pc = 0x80116B18;
            }
            0x80116B18 => {
                p.cycles += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[29] = p.r[29].wrapping_add(0x00000068);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80116B4C => {
                p.cycles += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[8] = p.r[4].wrapping_add(0u32);
                p.r[2] = p.r[8] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[8]);
                p.r[5] = p.r[2] << 2;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00007448));
                                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x4;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80116BAC } else { 0x80116B88 };
            }
            0x80116B88 => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x0000744C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x0000000C), p.r[2]);
                p.r[4] = p.r[8] << 1;
                p.pc = 0x80116BE0;
            }
            0x80116BAC => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x5;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80116BDC } else { 0x80116BC0 };
            }
            0x80116BC0 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000020));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x0000744C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x00000020), p.r[2]);
                p.pc = 0x80116BDC;
            }
            0x80116BDC => {
                p.cycles += 1;
                p.r[4] = p.r[8] << 1;
                p.pc = 0x80116BE0;
            }
            0x80116BE0 => {
                p.cycles += 19;
                p.r[4] = p.r[4].wrapping_add(p.r[8]);
                p.r[4] = p.r[4] << 2;
                p.r[2] = p.r[8] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[8]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF985C));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x0000744C));
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = 0u32 | 0x6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w32(p.r[1].wrapping_add(0xFFFF985C), p.r[3]);
                let b_taken = p.r[8] != p.r[2];
                p.r[2] = 0u32 | 0xD;
                p.pc = if b_taken { 0x80116C6C } else { 0x80116C2C };
            }
            0x80116C2C => {
                p.cycles += 16;
                p.r[6] = 0x801B0000;
                p.r[6] = p.r[6].wrapping_add(0xFFFF98B0);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00007548));
                p.r[3] = 0x801B0000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFF98BC));
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x0000756C));
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.w32(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFF98BC), p.r[3]);
                p.r[5] = p.r[8] << 1;
                p.pc = 0x80116D04;
            }
            0x80116C6C => {
                p.cycles += 2;
                let b_taken = p.r[8] != p.r[2];
                p.r[2] = 0u32 | 0x13;
                p.pc = if b_taken { 0x80116C90 } else { 0x80116C74 };
            }
            0x80116C74 => {
                p.cycles += 7;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFF9904);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00007644));
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.pc = 0x80116CFC;
            }
            0x80116C90 => {
                p.cycles += 2;
                let b_taken = p.r[8] != p.r[2];
                p.r[2] = 0u32 | 0x16;
                p.pc = if b_taken { 0x80116CB4 } else { 0x80116C98 };
            }
            0x80116C98 => {
                p.cycles += 7;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFF994C);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x0000771C));
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.pc = 0x80116CFC;
            }
            0x80116CB4 => {
                p.cycles += 2;
                let b_taken = p.r[8] != p.r[2];
                p.r[2] = 0u32 | 0x1A;
                p.pc = if b_taken { 0x80116CD8 } else { 0x80116CBC };
            }
            0x80116CBC => {
                p.cycles += 7;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFF9970);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00007788));
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.pc = 0x80116CFC;
            }
            0x80116CD8 => {
                p.cycles += 2;
                let b_taken = p.r[8] != p.r[2];
                p.r[5] = p.r[8] << 1;
                p.pc = if b_taken { 0x80116D04 } else { 0x80116CE0 };
            }
            0x80116CE0 => {
                p.cycles += 7;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFF99A0);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00007818));
                                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.pc = 0x80116CFC;
            }
            0x80116CFC => {
                p.cycles += 2;
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[3]);
                p.r[5] = p.r[8] << 1;
                p.pc = 0x80116D04;
            }
            0x80116D04 => {
                p.cycles += 32;
                p.r[6] = 0x801B0000;
                p.r[6] = p.r[6].wrapping_add(0xFFFF99F8);
                p.r[7] = p.r[8] << 2;
                p.r[2] = p.r[7].wrapping_add(p.r[6]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[5] = p.r[5].wrapping_add(p.r[8]);
                p.r[5] = p.r[5] << 2;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFF9854));
                p.r[6] = p.r[6].wrapping_add(0x0000008C);
                p.r[7] = p.r[7].wrapping_add(p.r[6]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[4]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000000));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFF9858));
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[4]);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF985C));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x80116D84;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x8011909C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80116d84(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80116D84 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80116D94 => {
                p.cycles += 17;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[2] = p.r[16] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[5] = p.r[2] << 2;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00007448));
                                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x4;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80116E00 } else { 0x80116DD8 };
            }
            0x80116DD8 => {
                p.cycles += 8;
                p.w8(p.r[4].wrapping_add(0x00000012), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00007448));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = 0u32 | 0xC;
                p.r[31] = 0x80116DF8;
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.pc = 0x80138878;
                return;
            }
            0x80116DF8 => {
                p.cycles += 2;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.pc = 0x80116E50;
            }
            0x80116E00 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x5;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[16] << 1;
                p.pc = if b_taken { 0x80116E54 } else { 0x80116E14 };
            }
            0x80116E14 => {
                p.cycles += 15;
                p.w8(p.r[4].wrapping_add(0x00000026), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00007448));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000018));
                                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00007448));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000001C));
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x80116E50;
            }
            0x80116E50 => {
                p.cycles += 1;
                p.r[2] = p.r[16] << 1;
                p.pc = 0x80116E54;
            }
            0x80116E54 => {
                p.cycles += 9;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[17] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0xFFFF985C), p.r[17]);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80116E78;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFB0);
                p.pc = 0x800F26DC;
                return;
            }
            0x80116E78 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x6;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0u32 | 0xD;
                p.pc = if b_taken { 0x80116EA8 } else { 0x80116E84 };
            }
            0x80116E84 => {
                p.cycles += 7;
                p.r[4] = 0u32 | 0x7;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFF98B0), p.r[17]);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFF98BC), p.r[17]);
                p.r[31] = 0x80116EA0;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFB0);
                p.pc = 0x800F26DC;
                return;
            }
            0x80116EA0 => {
                p.cycles += 2;
                p.r[4] = 0u32 | 0x8;
                p.pc = 0x80116F00;
            }
            0x80116EA8 => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0u32 | 0x13;
                p.pc = if b_taken { 0x80116EC0 } else { 0x80116EB0 };
            }
            0x80116EB0 => {
                p.cycles += 4;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFF9904), p.r[17]);
                p.r[4] = 0u32 | 0xE;
                p.pc = 0x80116F00;
            }
            0x80116EC0 => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0u32 | 0x16;
                p.pc = if b_taken { 0x80116ED8 } else { 0x80116EC8 };
            }
            0x80116EC8 => {
                p.cycles += 4;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFF994C), p.r[17]);
                p.r[4] = 0u32 | 0x14;
                p.pc = 0x80116F00;
            }
            0x80116ED8 => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0u32 | 0x1A;
                p.pc = if b_taken { 0x80116EF0 } else { 0x80116EE0 };
            }
            0x80116EE0 => {
                p.cycles += 4;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFF9970), p.r[17]);
                p.r[4] = 0u32 | 0x17;
                p.pc = 0x80116F00;
            }
            0x80116EF0 => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[4] = 0u32 | 0x1B;
                p.pc = if b_taken { 0x80116F08 } else { 0x80116EF8 };
                if b_taken { return; }
            }
            0x80116EF8 => {
                p.cycles += 2;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFF99A0), p.r[17]);
                p.pc = 0x80116F00;
            }
            0x80116F00 => {
                p.cycles += 2;
                p.r[31] = 0x80116F08;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFB0);
                p.pc = 0x800F26DC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

