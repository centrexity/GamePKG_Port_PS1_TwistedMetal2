// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8011711C {
        if v_pc >= 0x80116280 && v_pc <= 0x80116420 { f_80116280(p); return; }
        if v_pc >= 0x80116434 && v_pc <= 0x801165D4 { f_80116434(p); return; }
        if v_pc >= 0x801165DC && v_pc <= 0x801167A4 { f_801165dc(p); return; }
        if v_pc >= 0x801167A8 && v_pc <= 0x80116960 { f_801167a8(p); return; }
        if v_pc >= 0x8011697C && v_pc <= 0x80116AC0 { f_8011697c(p); return; }
        if v_pc >= 0x80116AC8 && v_pc <= 0x80116D84 { f_80116ac8(p); return; }
        if v_pc >= 0x80116D94 && v_pc <= 0x80116F54 { f_80116d94(p); return; }
        if v_pc >= 0x80116F64 && v_pc <= 0x80117118 { f_80116f64(p); return; }
    } else {
        if v_pc >= 0x8011711C && v_pc <= 0x801172F4 { f_8011711c(p); return; }
        if v_pc >= 0x80117300 && v_pc <= 0x801174B8 { f_80117300(p); return; }
        if v_pc >= 0x801174C0 && v_pc <= 0x8011768C { f_801174c0(p); return; }
        if v_pc >= 0x801176C0 && v_pc <= 0x80117888 { f_801176c0(p); return; }
        if v_pc >= 0x80117890 && v_pc <= 0x80117AD4 { f_80117890(p); return; }
        if v_pc >= 0x80117AE0 && v_pc <= 0x80117C6C { f_80117ae0(p); return; }
        if v_pc >= 0x80117C74 && v_pc <= 0x80117F20 { f_80117c74(p); return; }
        if v_pc >= 0x80117F3C && v_pc <= 0x80117FEC { f_80117f3c(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_80116280(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80116280 => {
                cyc += 6;
                p.r[5] = p.r[4];
                p.r[2] = p.r8(p.r[5]) as u32;
                p.r[3] = 0x00000004;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x801162A4 } else { 0x80116298 };
            }
            0x80116298 => {
                cyc += 3;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x00000010)) as u32;
                p.r[3] = p.r[2] & 0xFFFF;
                cur_pc = 0x801162C4;
            }
            0x801162A4 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[5]) as u32;
                p.r[3] = 0x00000005;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[3] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x801162C4 } else { 0x801162B8 };
            }
            0x801162B8 => {
                cyc += 3;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x00000024)) as u32;
                                p.r[3] = p.r[2] & 0xFFFF;
                cur_pc = 0x801162C4;
            }
            0x801162C4 => {
                cyc += 2;
                let b_taken = (p.r[3] as i32) < 0;
                p.r[2] = p.r[3] << 3;
                cur_pc = if b_taken { 0x80116308 } else { 0x801162CC };
            }
            0x801162CC => {
                cyc += 15;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x00000001;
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
                cur_pc = 0x80116308;
            }
            0x80116308 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80116310 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[31] = 0x80116324;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.cycles = cyc; p.pc = 0x8011EDAC; return;
            }
            0x80116324 => {
                cyc += 3;
                p.r[3] = 0x00000004;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x80116344 } else { 0x80116330 };
            }
            0x80116330 => {
                cyc += 2;
                p.r[31] = 0x80116338;
                p.cycles = cyc; p.pc = 0x8011EDAC; return;
            }
            0x80116338 => {
                cyc += 3;
                p.r[3] = 0x00000002;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x8011635C } else { 0x80116344 };
            }
            0x80116344 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000590));
                                p.r[2] = if (p.r[2] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000006;
                cur_pc = if b_taken { 0x8011635C } else { 0x80116358 };
            }
            0x80116358 => {
                cyc += 1;
                p.w32(p.r[28].wrapping_add(0x00000590), p.r[2]);
                cur_pc = 0x8011635C;
            }
            0x8011635C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000590));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[16] = 0x00000000;
                cur_pc = if b_taken { 0x801163A0 } else { 0x8011636C };
            }
            0x8011636C => {
                cyc += 1;
                p.r[17] = 0x00000000;
                cur_pc = 0x80116370;
            }
            0x80116370 => {
                cyc += 2;
                p.r[31] = 0x80116378;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80116F30; return;
            }
            0x80116378 => {
                cyc += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w8(p.r[1].wrapping_add(0x00007460), 0u32 as u8);
                p.r[31] = 0x8011638C;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800F20C8; return;
            }
            0x8011638C => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000590));
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000024);
                cur_pc = if b_taken { 0x80116370 } else { 0x801163A0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801163A0 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801163B8 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF98);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[19]);
                p.r[19] = 0xFFFFFFFF;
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
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x801163EC => {
                cyc += 8;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000594));
                p.r[4] = p.r8(p.r[28].wrapping_add(0x00000584)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000594), p.r[2]);
                let b_taken = p.r[4] == 0u32;
                p.r[2] = if (p.r[2] as i32) < 361 { 1 } else { 0 };
                cur_pc = if b_taken { 0x80116418 } else { 0x8011640C };
            }
            0x8011640C => {
                cyc += 3;
                p.r[19] = p.r32(p.r[28].wrapping_add(0x00000588));
                p.cycles = cyc; p.pc = 0x80116704; return;
            }
            0x80116418 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80116704; return; }
                cur_pc = 0x80116420;
            }
            0x80116420 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000590));
                                p.r[2] = if (p.r[3] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000000;
                p.cycles = cyc; p.pc = if b_taken { 0x8011643C } else { 0x80116434 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80116434(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80116434 => {
                cyc += 2;
                p.r[23] = 0x00000006;
                cur_pc = 0x80116480;
            }
            0x8011643C => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 18 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000006;
                cur_pc = if b_taken { 0x80116450 } else { 0x80116448 };
            }
            0x80116448 => {
                cyc += 2;
                p.r[23] = 0x00000012;
                cur_pc = 0x80116480;
            }
            0x80116450 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 25 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000012;
                cur_pc = if b_taken { 0x80116464 } else { 0x8011645C };
            }
            0x8011645C => {
                cyc += 2;
                p.r[23] = 0x00000019;
                cur_pc = 0x80116480;
            }
            0x80116464 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 29 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000019;
                cur_pc = if b_taken { 0x80116478 } else { 0x80116470 };
            }
            0x80116470 => {
                cyc += 2;
                p.r[23] = 0x0000001D;
                cur_pc = 0x80116480;
            }
            0x80116478 => {
                cyc += 2;
                p.r[2] = 0x00000001;
                p.r[23] = 0x00000000;
                cur_pc = 0x80116480;
            }
            0x80116480 => {
                cyc += 4;
                p.r[17] = p.r[2];
                p.r[2] = if (p.r[17] as i32) < (p.r[23] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[20] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x80116704; return; }
                cur_pc = 0x80116490;
            }
            0x80116490 => {
                cyc += 13;
                p.r[2] = p.r[17] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[21] = p.r[2] << 2;
                p.r[8] = 0x801B0000;
                p.r[8] = 0x801A99F8;
                p.r[3] = 0x801A9A84;
                p.r[2] = p.r[17] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = p.r[17] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                cur_pc = 0x801164C4;
            }
            0x801164C4 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[21]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00007460)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801166D0; return; }
                cur_pc = 0x801164DC;
            }
            0x801164DC => {
                cyc += 2;
                p.r[31] = 0x801164E4;
                p.r[18] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011CEDC; return;
            }
            0x801164E4 => {
                cyc += 3;
                p.r[30] = p.r[2];
                let b_taken = (p.r[30] as i32) <= 0;
                p.r[2] = p.r[20] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x801166D0; return; }
                cur_pc = 0x801164F0;
            }
            0x801164F0 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[9] = p.r[17] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x801166D0; return; }
                cur_pc = 0x801164F8;
            }
            0x801164F8 => {
                cyc += 4;
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[9]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[8]);
                cur_pc = 0x80116508;
            }
            0x80116508 => {
                cyc += 2;
                p.r[31] = 0x80116510;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x80116510 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000594));
                                p.r[3] = if (p.r[3] as i32) < 781 { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.r[16] = p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x801165F4; return; }
                cur_pc = 0x80116524;
            }
            0x80116524 => {
                cyc += 26;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[8] = 0x801B0000;
                p.r[8] = 0x801A99F8;
                p.r[2] = p.r[9].wrapping_add(p.r[8]);
                p.r[2] = p.r32(p.r[2]);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[22]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFF9854));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x000006FC));
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[9]);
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
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x8011658C => {
                cyc += 5;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000710));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x801165A0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x801165A0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x801165B4 } else { 0x801165B0 };
            }
            0x801165B0 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x801165B4;
            }
            0x801165B4 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 227 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80116654; return; }
                cur_pc = 0x801165C0;
            }
            0x801165C0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000594));
                                p.r[2] = if (p.r[2] as i32) < 1081 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80116658; return; }
                cur_pc = 0x801165D4;
            }
            0x801165D4 => {
                cyc += 2;
                p.r[31] = 0x801165DC;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801165dc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801165DC => {
                cyc += 4;
                p.r[2] = p.r[2] & 0x3;
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] != p.r[3];
                p.r[16] = p.r[20] & 0xFF;
                cur_pc = if b_taken { 0x8011665C } else { 0x801165EC };
            }
            0x801165EC => {
                cyc += 2;
                p.r[20] = 0x00000001;
                cur_pc = 0x80116658;
            }
            0x801165F4 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000005CC)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[17];
                cur_pc = if b_taken { 0x80116658 } else { 0x8011660C };
            }
            0x8011660C => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000614)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[17];
                cur_pc = if b_taken { 0x80116658 } else { 0x80116624 };
            }
            0x80116624 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000065C)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[17];
                cur_pc = if b_taken { 0x80116658 } else { 0x8011663C };
            }
            0x8011663C => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000006A4)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[17];
                p.r[16] = p.r[20] & 0xFF;
                cur_pc = if b_taken { 0x8011665C } else { 0x80116654 };
            }
            0x80116654 => {
                cyc += 1;
                p.r[20] = 0x00000001;
                cur_pc = 0x80116658;
            }
            0x80116658 => {
                cyc += 1;
                p.r[16] = p.r[20] & 0xFF;
                cur_pc = 0x8011665C;
            }
            0x8011665C => {
                cyc += 2;
                let b_taken = p.r[16] == 0u32;
                p.r[3] = 0x00000001;
                cur_pc = if b_taken { 0x801166B8 } else { 0x80116664 };
            }
            0x80116664 => {
                cyc += 14;
                p.r[19] = p.r[17];
                p.r[2] = 0xFFFFFE20;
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
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x800F2288; return;
            }
            0x8011669C => {
                cyc += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[21]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x0000745C));
                p.r[31] = 0x801166B0;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x800F2420; return;
            }
            0x801166B0 => {
                cyc += 2;
                p.r[31] = 0x801166B8;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x80116F30; return;
            }
            0x801166B8 => {
                cyc += 4;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < (p.r[30] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801166D0 } else { 0x801166C8 };
            }
            0x801166C8 => {
                cyc += 2;
                let b_taken = p.r[16] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80116508; return; }
                cur_pc = 0x801166D0;
            }
            0x801166D0 => {
                cyc += 10;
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
                cur_pc = if b_taken { 0x80116704 } else { 0x801166F8 };
            }
            0x801166F8 => {
                cyc += 3;
                p.r[2] = p.r[20] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801164C4; return; }
                cur_pc = 0x80116704;
            }
            0x80116704 => {
                cyc += 2;
                let b_taken = (p.r[19] as i32) < 0;
                p.r[2] = p.r[19] << 3;
                if b_taken { p.cycles = cyc; p.pc = 0x80116B18; return; }
                cur_pc = 0x8011670C;
            }
            0x8011670C => {
                cyc += 8;
                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.r[16] = p.r[2] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00007461)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801168D4; return; }
                cur_pc = 0x8011672C;
            }
            0x8011672C => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000594));
                                p.r[2] = if (p.r[2] as i32) < 600 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80116748 } else { 0x80116740 };
            }
            0x80116740 => {
                cyc += 2;
                p.r[31] = 0x80116748;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x80116FF8; return;
            }
            0x80116748 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00007450));
                                let b_taken = (p.r[2] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x801167C0; return; }
                cur_pc = 0x80116760;
            }
            0x80116760 => {
                cyc += 2;
                p.r[31] = 0x80116768;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x80116768 => {
                cyc += 15;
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
                if b_taken { p.cycles = cyc; p.pc = 0x801167A8; return; }
                cur_pc = 0x801167A4;
            }
            0x801167A4 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x0000000F);
                p.cycles = cyc; p.pc = 0x801167A8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801167a8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801167A8 => {
                cyc += 6;
                p.r[2] = ((p.r[2] as i32) >> 4) as u32;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0x0000744C), p.r[2]);
                p.r[17] = 0xFFFFFFFF;
                cur_pc = 0x801167D0;
            }
            0x801167C0 => {
                cyc += 4;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0x0000744C), 0u32);
                p.r[17] = 0x00000000;
                cur_pc = 0x801167D0;
            }
            0x801167D0 => {
                cyc += 9;
                p.r[2] = p.r[19] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.r[16] = p.r[2] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x0000744C));
                                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x801167F8 } else { 0x801167F4 };
            }
            0x801167F4 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x0000001F);
                cur_pc = 0x801167F8;
            }
            0x801167F8 => {
                cyc += 3;
                p.r[2] = ((p.r[2] as i32) >> 5) as u32;
                p.r[31] = 0x80116804;
                p.r[17] = p.r[17].wrapping_add(p.r[2]);
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x80116804 => {
                cyc += 6;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 11) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[2] = if (p.r[2] as i32) < (p.r[17] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80116848 } else { 0x8011681C };
            }
            0x8011681C => {
                cyc += 2;
                p.r[31] = 0x80116824;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x80116824 => {
                cyc += 9;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00007450));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0x00007450), p.r[3]);
                cur_pc = 0x80116848;
            }
            0x80116848 => {
                cyc += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0x0000744C), p.r[17]);
                p.r[31] = 0x8011685C;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x80116B4C; return;
            }
            0x8011685C => {
                cyc += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x0000744C));
                p.r[31] = 0x80116870;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x800F25F4; return;
            }
            0x80116870 => {
                cyc += 9;
                p.r[2] = p.r[19] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF985C));
                                let b_taken = (p.r[2] as i32) >= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x80116B18; return; }
                cur_pc = 0x80116894;
            }
            0x80116894 => {
                cyc += 14;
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
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x80116D94; return;
            }
            0x801168CC => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80116B18; return;
            }
            0x801168D4 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00007462)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFFE20;
                if b_taken { p.cycles = cyc; p.pc = 0x80116B18; return; }
                cur_pc = 0x801168EC;
            }
            0x801168EC => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00007450));
                                let b_taken = p.r[3] == p.r[2];
                p.r[2] = p.r[3].wrapping_add(0x00000167);
                cur_pc = if b_taken { 0x80116930 } else { 0x80116904 };
            }
            0x80116904 => {
                cyc += 3;
                p.r[2] = if p.r[2] < 0x00000004 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3].wrapping_add(0x000000EF);
                cur_pc = if b_taken { 0x80116930 } else { 0x80116910 };
            }
            0x80116910 => {
                cyc += 3;
                p.r[2] = if p.r[2] < 0x00000004 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3].wrapping_add(0x00000077);
                cur_pc = if b_taken { 0x80116930 } else { 0x8011691C };
            }
            0x8011691C => {
                cyc += 3;
                p.r[2] = if p.r[2] < 0x00000004 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[3] as i32) < -9 { 1 } else { 0 };
                cur_pc = if b_taken { 0x80116930 } else { 0x80116928 };
            }
            0x80116928 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[19] << 3;
                if b_taken { p.cycles = cyc; p.pc = 0x801169AC; return; }
                cur_pc = 0x80116930;
            }
            0x80116930 => {
                cyc += 2;
                p.r[31] = 0x80116938;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x80116938 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[19] << 1;
                cur_pc = if b_taken { 0x80116960 } else { 0x80116940 };
            }
            0x80116940 => {
                cyc += 6;
                p.r[4] = p.r[4].wrapping_add(p.r[19]);
                p.r[4] = p.r[4] << 2;
                p.r[2] = 0x801B0000;
                p.r[2] = 0x801A9854;
                p.r[31] = 0x80116958;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x80116958 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8011697C; return;
            }
            0x80116960 => {
                cyc += 7;
                p.r[4] = p.r[4].wrapping_add(p.r[19]);
                p.r[4] = p.r[4] << 2;
                p.r[2] = 0x801B0000;
                p.r[2] = 0x801A9854;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[31] = 0x8011697C;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011697c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011697C => {
                cyc += 2;
                p.r[31] = 0x80116984;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x80116984 => {
                cyc += 9;
                p.r[3] = 0xAAAA0000;
                p.r[3] = 0xAAAAAAAB;
                p.op_multu(p.r[2], p.r[3]);
                p.r[4] = 0x0000001F;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000063;
                p.r[8] = p.hi;
                p.r[31] = 0x801169A8;
                p.r[5] = p.r[8] >> 1;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x801169A8 => {
                cyc += 1;
                p.r[2] = p.r[19] << 3;
                cur_pc = 0x801169AC;
            }
            0x801169AC => {
                cyc += 9;
                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00007450));
                                p.r[2] = if (p.r[3] as i32) < -360 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[3] as i32) < -240 { 1 } else { 0 };
                cur_pc = if b_taken { 0x801169E4 } else { 0x801169D0 };
            }
            0x801169D0 => {
                cyc += 2;
                p.r[31] = 0x801169D8;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x801169D8 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1F;
                p.r[3] = 0x00000011;
                cur_pc = 0x80116A2C;
            }
            0x801169E4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[3] as i32) < -120 { 1 } else { 0 };
                cur_pc = if b_taken { 0x80116A00 } else { 0x801169EC };
            }
            0x801169EC => {
                cyc += 2;
                p.r[31] = 0x801169F4;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x801169F4 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x3F;
                p.r[3] = 0x0000001E;
                cur_pc = 0x80116A2C;
            }
            0x80116A00 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80116A1C } else { 0x80116A08 };
            }
            0x80116A08 => {
                cyc += 2;
                p.r[31] = 0x80116A10;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80116A10 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x3F;
                p.r[3] = 0x00000022;
                cur_pc = 0x80116A2C;
            }
            0x80116A1C => {
                cyc += 2;
                p.r[31] = 0x80116A24;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80116A24 => {
                cyc += 2;
                p.r[2] = p.r[2] & 0x3F;
                p.r[3] = 0x0000001F;
                cur_pc = 0x80116A2C;
            }
            0x80116A2C => {
                cyc += 11;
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
                cur_pc = if b_taken { 0x80116A60 } else { 0x80116A58 };
            }
            0x80116A58 => {
                cyc += 2;
                p.r[17] = 0xFFFFFFD8;
                cur_pc = 0x80116A6C;
            }
            0x80116A60 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[19] << 3;
                cur_pc = if b_taken { 0x80116A70 } else { 0x80116A68 };
            }
            0x80116A68 => {
                cyc += 1;
                p.r[17] = 0x00000028;
                cur_pc = 0x80116A6C;
            }
            0x80116A6C => {
                cyc += 1;
                p.r[2] = p.r[19] << 3;
                cur_pc = 0x80116A70;
            }
            0x80116A70 => {
                cyc += 8;
                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.r[16] = p.r[2] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x0000744C));
                p.r[5] = p.r[17];
                p.r[31] = 0x80116A90;
                p.r[6] = 0x0000004B;
                p.cycles = cyc; p.pc = 0x80156C70; return;
            }
            0x80116A90 => {
                cyc += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0x0000744C), p.r[2]);
                p.r[31] = 0x80116AA4;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x80116B4C; return;
            }
            0x80116AA4 => {
                cyc += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x0000744C));
                p.r[31] = 0x80116AB8;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x800F25F4; return;
            }
            0x80116AB8 => {
                cyc += 2;
                p.r[31] = 0x80116AC0;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x80116FF8; return;
            }
            0x80116AC0 => {
                cyc += 2;
                p.r[31] = 0x80116AC8;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80116ac8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80116AC8 => {
                cyc += 11;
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
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x80116B18 } else { 0x80116AF4 };
            }
            0x80116AF4 => {
                cyc += 9;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0x00007462), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0x00007461), p.r[2] as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0x0000744C), 0u32);
                cur_pc = 0x80116B18;
            }
            0x80116B18 => {
                cyc += 13;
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80116B4C => {
                cyc += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[8] = p.r[4];
                p.r[2] = p.r[8] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[8]);
                p.r[5] = p.r[2] << 2;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00007448));
                                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = 0x00000004;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80116BAC } else { 0x80116B88 };
            }
            0x80116B88 => {
                cyc += 9;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x0000744C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x0000000C), p.r[2]);
                p.r[4] = p.r[8] << 1;
                cur_pc = 0x80116BE0;
            }
            0x80116BAC => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = 0x00000005;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80116BDC } else { 0x80116BC0 };
            }
            0x80116BC0 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000020));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x0000744C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x00000020), p.r[2]);
                cur_pc = 0x80116BDC;
            }
            0x80116BDC => {
                cyc += 1;
                p.r[4] = p.r[8] << 1;
                cur_pc = 0x80116BE0;
            }
            0x80116BE0 => {
                cyc += 19;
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
                p.r[2] = 0x00000006;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w32(p.r[1].wrapping_add(0xFFFF985C), p.r[3]);
                let b_taken = p.r[8] != p.r[2];
                p.r[2] = 0x0000000D;
                cur_pc = if b_taken { 0x80116C6C } else { 0x80116C2C };
            }
            0x80116C2C => {
                cyc += 16;
                p.r[6] = 0x801B0000;
                p.r[6] = 0x801A98B0;
                p.r[2] = p.ram[0x6A62C];
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x61D52];
                p.r[3] = 0x801B0000;
                p.r[3] = p.ram[0x6A62F];
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x61D5B];
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.w32_ram(0x6A62C, p.r[2]);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6A62F, p.r[3]);
                p.r[5] = p.r[8] << 1;
                cur_pc = 0x80116D04;
            }
            0x80116C6C => {
                cyc += 2;
                let b_taken = p.r[8] != p.r[2];
                p.r[2] = 0x00000013;
                cur_pc = if b_taken { 0x80116C90 } else { 0x80116C74 };
            }
            0x80116C74 => {
                cyc += 7;
                p.r[2] = 0x801B0000;
                p.r[2] = 0x801A9904;
                p.r[3] = p.ram[0x6A641];
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x61D91];
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                cur_pc = 0x80116CFC;
            }
            0x80116C90 => {
                cyc += 2;
                let b_taken = p.r[8] != p.r[2];
                p.r[2] = 0x00000016;
                cur_pc = if b_taken { 0x80116CB4 } else { 0x80116C98 };
            }
            0x80116C98 => {
                cyc += 7;
                p.r[2] = 0x801B0000;
                p.r[2] = 0x801A994C;
                p.r[3] = p.ram[0x6A653];
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x61DC7];
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                cur_pc = 0x80116CFC;
            }
            0x80116CB4 => {
                cyc += 2;
                let b_taken = p.r[8] != p.r[2];
                p.r[2] = 0x0000001A;
                cur_pc = if b_taken { 0x80116CD8 } else { 0x80116CBC };
            }
            0x80116CBC => {
                cyc += 7;
                p.r[2] = 0x801B0000;
                p.r[2] = 0x801A9970;
                p.r[3] = p.ram[0x6A65C];
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x61DE2];
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                cur_pc = 0x80116CFC;
            }
            0x80116CD8 => {
                cyc += 2;
                let b_taken = p.r[8] != p.r[2];
                p.r[5] = p.r[8] << 1;
                cur_pc = if b_taken { 0x80116D04 } else { 0x80116CE0 };
            }
            0x80116CE0 => {
                cyc += 7;
                p.r[2] = 0x801B0000;
                p.r[2] = 0x801A99A0;
                p.r[3] = p.ram[0x6A668];
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x61E06];
                                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                cur_pc = 0x80116CFC;
            }
            0x80116CFC => {
                cyc += 2;
                p.w32(p.r[2], p.r[3]);
                p.r[5] = p.r[8] << 1;
                cur_pc = 0x80116D04;
            }
            0x80116D04 => {
                cyc += 32;
                p.r[6] = 0x801B0000;
                p.r[6] = 0x801A99F8;
                p.r[7] = p.r[8] << 2;
                p.r[2] = p.r[7].wrapping_add(p.r[6]);
                p.r[2] = p.r32(p.r[2]);
                p.r[5] = p.r[5].wrapping_add(p.r[8]);
                p.r[5] = p.r[5] << 2;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFF9854));
                p.r[6] = 0x801A9A84;
                p.r[7] = p.r[7].wrapping_add(p.r[6]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[4]);
                p.r[2] = p.r32(p.r[7]);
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
                p.cycles = cyc; p.pc = 0x8011909C; return;
            }
            0x80116D84 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80116d94(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80116D94 => {
                cyc += 17;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[4];
                p.r[2] = p.r[16] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[5] = p.r[2] << 2;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00007448));
                                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = 0x00000004;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80116E00 } else { 0x80116DD8 };
            }
            0x80116DD8 => {
                cyc += 8;
                p.w8(p.r[4].wrapping_add(0x00000012), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00007448));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = 0x0000000C;
                p.r[31] = 0x80116DF8;
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.cycles = cyc; p.pc = 0x80138878; return;
            }
            0x80116DF8 => {
                cyc += 2;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                cur_pc = 0x80116E50;
            }
            0x80116E00 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = 0x00000005;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[16] << 1;
                cur_pc = if b_taken { 0x80116E54 } else { 0x80116E14 };
            }
            0x80116E14 => {
                cyc += 15;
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
                cur_pc = 0x80116E50;
            }
            0x80116E50 => {
                cyc += 1;
                p.r[2] = p.r[16] << 1;
                cur_pc = 0x80116E54;
            }
            0x80116E54 => {
                cyc += 9;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[17] = 0xFFFFFFFF;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0xFFFF985C), p.r[17]);
                p.r[4] = p.r[16];
                p.r[31] = 0x80116E78;
                p.r[5] = 0xFFFFFFB0;
                p.cycles = cyc; p.pc = 0x800F26DC; return;
            }
            0x80116E78 => {
                cyc += 3;
                p.r[2] = 0x00000006;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0x0000000D;
                cur_pc = if b_taken { 0x80116EA8 } else { 0x80116E84 };
            }
            0x80116E84 => {
                cyc += 7;
                p.r[4] = 0x00000007;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6A62C, p.r[17]);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6A62F, p.r[17]);
                p.r[31] = 0x80116EA0;
                p.r[5] = 0xFFFFFFB0;
                p.cycles = cyc; p.pc = 0x800F26DC; return;
            }
            0x80116EA0 => {
                cyc += 2;
                p.r[4] = 0x00000008;
                cur_pc = 0x80116F00;
            }
            0x80116EA8 => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0x00000013;
                cur_pc = if b_taken { 0x80116EC0 } else { 0x80116EB0 };
            }
            0x80116EB0 => {
                cyc += 4;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6A641, p.r[17]);
                p.r[4] = 0x0000000E;
                cur_pc = 0x80116F00;
            }
            0x80116EC0 => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0x00000016;
                cur_pc = if b_taken { 0x80116ED8 } else { 0x80116EC8 };
            }
            0x80116EC8 => {
                cyc += 4;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6A653, p.r[17]);
                p.r[4] = 0x00000014;
                cur_pc = 0x80116F00;
            }
            0x80116ED8 => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0x0000001A;
                cur_pc = if b_taken { 0x80116EF0 } else { 0x80116EE0 };
            }
            0x80116EE0 => {
                cyc += 4;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6A65C, p.r[17]);
                p.r[4] = 0x00000017;
                cur_pc = 0x80116F00;
            }
            0x80116EF0 => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[4] = 0x0000001B;
                cur_pc = if b_taken { 0x80116F08 } else { 0x80116EF8 };
            }
            0x80116EF8 => {
                cyc += 2;
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6A668, p.r[17]);
                cur_pc = 0x80116F00;
            }
            0x80116F00 => {
                cyc += 2;
                p.r[31] = 0x80116F08;
                p.r[5] = 0xFFFFFFB0;
                p.cycles = cyc; p.pc = 0x800F26DC; return;
            }
            0x80116F08 => {
                cyc += 2;
                p.r[31] = 0x80116F10;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x80119088; return;
            }
            0x80116F10 => {
                cyc += 2;
                p.r[31] = 0x80116F18;
                p.cycles = cyc; p.pc = 0x801190F8; return;
            }
            0x80116F18 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80116F30 => {
                cyc += 9;
                p.r[11] = 0x00000000;
                p.r[10] = 0xFFFFFFFF;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80187469;
                p.r[9] = 0x80187468;
                p.r[8] = 0x80187467;
                p.r[7] = 0x80187466;
                p.r[6] = 0x80187465;
                p.r[5] = 0x80187464;
                cur_pc = 0x80116F54;
            }
            0x80116F54 => {
                cyc += 4;
                p.r[2] = (p.r8(p.r[5]) as i8 as i32) as u32;
                                let b_taken = p.r[2] != p.r[4];
                p.cycles = cyc; p.pc = if b_taken { 0x80116F68 } else { 0x80116F64 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80116f64(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80116F64 => {
                cyc += 1;
                p.w8(p.r[5], p.r[10] as u8);
                cur_pc = 0x80116F68;
            }
            0x80116F68 => {
                cyc += 4;
                p.r[2] = (p.r8(p.r[6]) as i8 as i32) as u32;
                                let b_taken = p.r[2] != p.r[4];
                cur_pc = if b_taken { 0x80116F7C } else { 0x80116F78 };
            }
            0x80116F78 => {
                cyc += 1;
                p.w8(p.r[6], p.r[10] as u8);
                cur_pc = 0x80116F7C;
            }
            0x80116F7C => {
                cyc += 4;
                p.r[2] = (p.r8(p.r[7]) as i8 as i32) as u32;
                                let b_taken = p.r[2] != p.r[4];
                cur_pc = if b_taken { 0x80116F90 } else { 0x80116F8C };
            }
            0x80116F8C => {
                cyc += 1;
                p.w8(p.r[7], p.r[10] as u8);
                cur_pc = 0x80116F90;
            }
            0x80116F90 => {
                cyc += 4;
                p.r[2] = (p.r8(p.r[8]) as i8 as i32) as u32;
                                let b_taken = p.r[2] != p.r[4];
                cur_pc = if b_taken { 0x80116FA4 } else { 0x80116FA0 };
            }
            0x80116FA0 => {
                cyc += 1;
                p.w8(p.r[8], p.r[10] as u8);
                cur_pc = 0x80116FA4;
            }
            0x80116FA4 => {
                cyc += 4;
                p.r[2] = (p.r8(p.r[9]) as i8 as i32) as u32;
                                let b_taken = p.r[2] != p.r[4];
                cur_pc = if b_taken { 0x80116FB8 } else { 0x80116FB4 };
            }
            0x80116FB4 => {
                cyc += 1;
                p.w8(p.r[9], p.r[10] as u8);
                cur_pc = 0x80116FB8;
            }
            0x80116FB8 => {
                cyc += 4;
                p.r[2] = (p.r8(p.r[3]) as i8 as i32) as u32;
                                let b_taken = p.r[2] != p.r[4];
                cur_pc = if b_taken { 0x80116FCC } else { 0x80116FC8 };
            }
            0x80116FC8 => {
                cyc += 1;
                p.w8(p.r[3], p.r[10] as u8);
                cur_pc = 0x80116FCC;
            }
            0x80116FCC => {
                cyc += 9;
                p.r[3] = p.r[3].wrapping_add(0x00000024);
                p.r[9] = p.r[9].wrapping_add(0x00000024);
                p.r[8] = p.r[8].wrapping_add(0x00000024);
                p.r[7] = p.r[7].wrapping_add(0x00000024);
                p.r[6] = p.r[6].wrapping_add(0x00000024);
                p.r[11] = p.r[11].wrapping_add(0x00000001);
                p.r[2] = if (p.r[11] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x00000024);
                if b_taken { p.cycles = cyc; p.pc = 0x80116F54; return; }
                cur_pc = 0x80116FF0;
            }
            0x80116FF0 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80116FF8 => {
                cyc += 20;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFA8);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[22]);
                p.r[22] = p.r[4];
                p.r[2] = 0x801B0000;
                p.r[2] = 0x801A99F8;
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
                p.r[3] = p.r32(p.r[4]);
                                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8011704C } else { 0x80117048 };
            }
            0x80117048 => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000003);
                cur_pc = 0x8011704C;
            }
            0x8011704C => {
                cyc += 14;
                p.r[4] = p.r32(p.r[4]);
                p.r[18] = ((p.r[3] as i32) >> 2) as u32;
                p.r[2] = p.r[2].wrapping_add(0x0000008C);
                p.r[2] = p.r[6].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[2]);
                p.r[5] = p.r[4] >> 31;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.r[21] = ((p.r[4] as i32) >> 1) as u32;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000594));
                p.r[2] = p.r[3] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = if (p.r[4] as i32) < 300 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[16] = ((p.r[3] as i32) >> 1) as u32;
                cur_pc = if b_taken { 0x801170B0 } else { 0x80117084 };
            }
            0x80117084 => {
                cyc += 11;
                p.r[2] = 0x88880000;
                p.r[2] = 0x88888889;
                p.op_mult(p.r[4], p.r[2]);
                p.r[3] = ((p.r[4] as i32) >> 31) as u32;
                p.r[7] = p.hi;
                p.r[2] = p.r[7].wrapping_add(p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                cur_pc = 0x801170B8;
            }
            0x801170B0 => {
                cyc += 2;
                p.r[7] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[7]);
                cur_pc = 0x801170B8;
            }
            0x801170B8 => {
                cyc += 4;
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000020));
                                let b_taken = (p.r[7] as i32) <= 0;
                p.r[23] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8011768C; return; }
                cur_pc = 0x801170C8;
            }
            0x801170C8 => {
                cyc += 7;
                p.r[30] = 0xFFFFFFFF;
                p.r[2] = p.r[22] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[22]);
                p.r[17] = p.r[2] << 2;
                p.r[20] = 0x88880000;
                p.r[20] = 0x88888889;
                p.r[2] = p.r[22] << 3;
                cur_pc = 0x801170E4;
            }
            0x801170E4 => {
                cyc += 8;
                p.r[2] = p.r[2].wrapping_add(p.r[22]);
                p.r[19] = p.r[2] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00007464)) as i8 as i32) as u32;
                                let b_taken = p.r[2] == p.r[30];
                if b_taken { p.cycles = cyc; p.pc = 0x801171BC; return; }
                cur_pc = 0x80117104;
            }
            0x80117104 => {
                cyc += 2;
                p.r[31] = 0x8011710C;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8011710C => {
                cyc += 3;
                p.op_div(p.r[2], p.r[21]);
                let b_taken = p.r[21] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8011711C; return; }
                cur_pc = 0x80117118;
            }
            0x80117118 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80117118); return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011711c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011711C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[21] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x80117134 } else { 0x80117128 };
            }
            0x80117128 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x80117134 } else { 0x80117130 };
            }
            0x80117130 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80117130); return;
            }
            0x80117134 => {
                cyc += 20;
                p.r[3] = p.hi;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF9854));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = 0x801B0000;
                p.r[3] = 0x801A9A84;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r[22] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF9858));
                p.r[2] = p.r32(p.r[2]);
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[31] = 0x80117184;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80117184 => {
                cyc += 14;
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
                p.cycles = cyc; p.pc = 0x801176C0; return;
            }
            0x801171BC => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00007465)) as i8 as i32) as u32;
                                let b_taken = p.r[2] == p.r[30];
                cur_pc = if b_taken { 0x801172C4 } else { 0x801171D4 };
            }
            0x801171D4 => {
                cyc += 2;
                p.r[31] = 0x801171DC;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x801171DC => {
                cyc += 3;
                p.op_div(p.r[2], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                cur_pc = if b_taken { 0x801171EC } else { 0x801171E8 };
            }
            0x801171E8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801171E8); return;
            }
            0x801171EC => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x80117204 } else { 0x801171F8 };
            }
            0x801171F8 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x80117204 } else { 0x80117200 };
            }
            0x80117200 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80117200); return;
            }
            0x80117204 => {
                cyc += 10;
                p.r[4] = p.hi;
                                p.r[2] = p.r[16].wrapping_sub(p.r[4]);
                p.op_mult(p.r[2], p.r[18]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                cur_pc = if b_taken { 0x80117230 } else { 0x8011722C };
            }
            0x8011722C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8011722C); return;
            }
            0x80117230 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x80117248 } else { 0x8011723C };
            }
            0x8011723C => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x80117248 } else { 0x80117244 };
            }
            0x80117244 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80117244); return;
            }
            0x80117248 => {
                cyc += 17;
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
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8011728C => {
                cyc += 14;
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
                p.cycles = cyc; p.pc = 0x801176C0; return;
            }
            0x801172C4 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00007466)) as i8 as i32) as u32;
                                let b_taken = p.r[2] == p.r[30];
                if b_taken { p.cycles = cyc; p.pc = 0x801173C8; return; }
                cur_pc = 0x801172DC;
            }
            0x801172DC => {
                cyc += 2;
                p.r[31] = 0x801172E4;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x801172E4 => {
                cyc += 3;
                p.op_div(p.r[2], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                cur_pc = if b_taken { 0x801172F4 } else { 0x801172F0 };
            }
            0x801172F0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801172F0); return;
            }
            0x801172F4 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                p.cycles = cyc; p.pc = if b_taken { 0x8011730C } else { 0x80117300 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80117300(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80117300 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x8011730C } else { 0x80117308 };
            }
            0x80117308 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80117308); return;
            }
            0x8011730C => {
                cyc += 10;
                p.r[4] = p.hi;
                                                p.op_mult(p.r[4], p.r[18]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                cur_pc = if b_taken { 0x80117338 } else { 0x80117334 };
            }
            0x80117334 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80117334); return;
            }
            0x80117338 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x80117350 } else { 0x80117344 };
            }
            0x80117344 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x80117350 } else { 0x8011734C };
            }
            0x8011734C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8011734C); return;
            }
            0x80117350 => {
                cyc += 16;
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
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80117390 => {
                cyc += 14;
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
                p.cycles = cyc; p.pc = 0x801176C0; return;
            }
            0x801173C8 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00007467)) as i8 as i32) as u32;
                                let b_taken = p.r[2] == p.r[30];
                cur_pc = if b_taken { 0x8011747C } else { 0x801173E0 };
            }
            0x801173E0 => {
                cyc += 2;
                p.r[31] = 0x801173E8;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x801173E8 => {
                cyc += 3;
                p.op_div(p.r[2], p.r[21]);
                let b_taken = p.r[21] != 0u32;
                cur_pc = if b_taken { 0x801173F8 } else { 0x801173F4 };
            }
            0x801173F4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801173F4); return;
            }
            0x801173F8 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[21] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x80117410 } else { 0x80117404 };
            }
            0x80117404 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x80117410 } else { 0x8011740C };
            }
            0x8011740C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8011740C); return;
            }
            0x80117410 => {
                cyc += 13;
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
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80117444 => {
                cyc += 14;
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
                p.cycles = cyc; p.pc = 0x801176C0; return;
            }
            0x8011747C => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00007468)) as i8 as i32) as u32;
                                let b_taken = p.r[2] == p.r[30];
                if b_taken { p.cycles = cyc; p.pc = 0x80117578; return; }
                cur_pc = 0x80117494;
            }
            0x80117494 => {
                cyc += 2;
                p.r[31] = 0x8011749C;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8011749C => {
                cyc += 3;
                p.op_div(p.r[2], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                cur_pc = if b_taken { 0x801174AC } else { 0x801174A8 };
            }
            0x801174A8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801174A8); return;
            }
            0x801174AC => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                if b_taken { p.cycles = cyc; p.pc = 0x801174C4; return; }
                cur_pc = 0x801174B8;
            }
            0x801174B8 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                p.cycles = cyc; p.pc = if b_taken { 0x801174C4 } else { 0x801174C0 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801174c0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801174C0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801174C0); return;
            }
            0x801174C4 => {
                cyc += 10;
                p.r[4] = p.hi;
                                p.r[2] = p.r[16].wrapping_sub(p.r[4]);
                p.op_mult(p.r[2], p.r[18]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                cur_pc = if b_taken { 0x801174F0 } else { 0x801174EC };
            }
            0x801174EC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801174EC); return;
            }
            0x801174F0 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x80117508 } else { 0x801174FC };
            }
            0x801174FC => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x80117508 } else { 0x80117504 };
            }
            0x80117504 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80117504); return;
            }
            0x80117508 => {
                cyc += 14;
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
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80117540 => {
                cyc += 14;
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
                p.cycles = cyc; p.pc = 0x801176C0; return;
            }
            0x80117578 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00007469)) as i8 as i32) as u32;
                                let b_taken = p.r[2] == p.r[30];
                cur_pc = if b_taken { 0x80117678 } else { 0x80117590 };
            }
            0x80117590 => {
                cyc += 2;
                p.r[31] = 0x80117598;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80117598 => {
                cyc += 3;
                p.op_div(p.r[2], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                cur_pc = if b_taken { 0x801175A8 } else { 0x801175A4 };
            }
            0x801175A4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801175A4); return;
            }
            0x801175A8 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x801175C0 } else { 0x801175B4 };
            }
            0x801175B4 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x801175C0 } else { 0x801175BC };
            }
            0x801175BC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801175BC); return;
            }
            0x801175C0 => {
                cyc += 10;
                p.r[4] = p.hi;
                                                p.op_mult(p.r[4], p.r[18]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                cur_pc = if b_taken { 0x801175EC } else { 0x801175E8 };
            }
            0x801175E8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801175E8); return;
            }
            0x801175EC => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x80117604 } else { 0x801175F8 };
            }
            0x801175F8 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x80117604 } else { 0x80117600 };
            }
            0x80117600 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80117600); return;
            }
            0x80117604 => {
                cyc += 15;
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
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80117640 => {
                cyc += 14;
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
                p.cycles = cyc; p.pc = 0x801176C0; return;
            }
            0x80117678 => {
                cyc += 5;
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[23] = p.r[23].wrapping_add(0x00000001);
                p.r[2] = if (p.r[23] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[22] << 3;
                if b_taken { p.cycles = cyc; p.pc = 0x801170E4; return; }
                cur_pc = 0x8011768C;
            }
            0x8011768C => {
                cyc += 13;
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801176c0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801176C0 => {
                cyc += 20;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000594));
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = 0x88880000;
                p.r[18] = 0x88888889;
                p.op_mult(p.r[4], p.r[18]);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000059C));
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x00000000;
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_add(p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 4) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                cur_pc = if b_taken { 0x8011778C } else { 0x80117710 };
            }
            0x80117710 => {
                cyc += 2;
                p.r[31] = 0x80117718;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80117718 => {
                cyc += 4;
                p.r[2] = p.r[2] & 0x7;
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x8011778C } else { 0x80117728 };
            }
            0x80117728 => {
                cyc += 2;
                p.r[31] = 0x80117730;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80117730 => {
                cyc += 16;
                p.op_mult(p.r[2], p.r[18]);
                p.r[4] = p.r[16];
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
                p.cycles = cyc; p.pc = 0x80119468; return;
            }
            0x80117770 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8011778C } else { 0x8011777C };
            }
            0x8011777C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000059C));
                p.r[17] = 0x00000001;
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x0000059C), p.r[2]);
                cur_pc = 0x8011778C;
            }
            0x8011778C => {
                cyc += 2;
                p.r[31] = 0x80117794;
                p.cycles = cyc; p.pc = 0x8011EDAC; return;
            }
            0x80117794 => {
                cyc += 3;
                p.r[3] = 0x00000004;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x801177B4 } else { 0x801177A0 };
            }
            0x801177A0 => {
                cyc += 2;
                p.r[31] = 0x801177A8;
                p.cycles = cyc; p.pc = 0x8011EDAC; return;
            }
            0x801177A8 => {
                cyc += 3;
                p.r[3] = 0x00000002;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[17] & 0xFF;
                cur_pc = if b_taken { 0x801177BC } else { 0x801177B4 };
            }
            0x801177B4 => {
                cyc += 2;
                p.r[17] = 0x00000001;
                p.r[2] = 0x00000001;
                cur_pc = 0x801177BC;
            }
            0x801177BC => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80117928; return; }
                cur_pc = 0x801177C4;
            }
            0x801177C4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000598));
                                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x801177F8 } else { 0x801177D4 };
            }
            0x801177D4 => {
                cyc += 2;
                p.r[31] = 0x801177DC;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x801177DC => {
                cyc += 7;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000598));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000598), p.r[3]);
                p.cycles = cyc; p.pc = 0x80117928; return;
            }
            0x801177F8 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000594));
                                p.r[2] = if (p.r[3] as i32) < 120 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000078;
                cur_pc = if b_taken { 0x8011781C } else { 0x8011780C };
            }
            0x8011780C => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 240 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000003C;
                cur_pc = if b_taken { 0x8011781C } else { 0x80117818 };
            }
            0x80117818 => {
                cyc += 1;
                p.r[2] = 0x00000014;
                cur_pc = 0x8011781C;
            }
            0x8011781C => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000598), p.r[2]);
                p.r[31] = 0x80117828;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80117828 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80117890; return; }
                cur_pc = 0x80117834;
            }
            0x80117834 => {
                cyc += 2;
                p.r[31] = 0x8011783C;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8011783C => {
                cyc += 19;
                p.r[3] = 0x88880000;
                p.r[3] = 0x88888889;
                p.op_mult(p.r[2], p.r[3]);
                p.r[4] = p.r[16];
                p.r[5] = 0x00000000;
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
                p.cycles = cyc; p.pc = 0x80111A6C; return;
            }
            0x80117888 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80117928; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80117890(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80117890 => {
                cyc += 2;
                p.r[31] = 0x80117898;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80117898 => {
                cyc += 4;
                p.r[2] = p.r[2] & 0x3;
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x801178B8 } else { 0x801178A8 };
            }
            0x801178A8 => {
                cyc += 2;
                p.r[31] = 0x801178B0;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801119E4; return;
            }
            0x801178B0 => {
                cyc += 2;
                cur_pc = 0x80117928;
            }
            0x801178B8 => {
                cyc += 2;
                p.r[31] = 0x801178C0;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x801178C0 => {
                cyc += 17;
                p.r[3] = 0x88880000;
                p.r[3] = 0x88888889;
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
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80117904 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x80117920 } else { 0x80117910 };
            }
            0x80117910 => {
                cyc += 2;
                p.r[31] = 0x80117918;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80112594; return;
            }
            0x80117918 => {
                cyc += 2;
                cur_pc = 0x80117928;
            }
            0x80117920 => {
                cyc += 2;
                p.r[31] = 0x80117928;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80112528; return;
            }
            0x80117928 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80117944 => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80187448;
                p.w32(p.r[28].wrapping_add(0x000005B0), p.r[2]);
                p.r[4] = 0x00000000;
                p.r[3] = 0x80187448;
                cur_pc = 0x80117958;
            }
            0x80117958 => {
                cyc += 6;
                p.w32(p.r[3].wrapping_add(0x00000034), 0u32);
                p.w32(p.r[3].wrapping_add(0x0000000C), 0u32);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000038);
                cur_pc = if b_taken { 0x80117958 } else { 0x80117970 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80117970 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80117978 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[6] = p.r[4];
                let b_taken = p.r[6] == 0u32;
                p.r[4] = p.r[5];
                cur_pc = if b_taken { 0x801179BC } else { 0x8011798C };
            }
            0x8011798C => {
                cyc += 12;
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
                p.cycles = cyc; p.pc = 0x801179CC; return;
            }
            0x801179BC => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801179CC => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                let b_taken = p.r[4] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                cur_pc = if b_taken { 0x80117A60 } else { 0x801179D8 };
            }
            0x801179D8 => {
                cyc += 6;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000034));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFD2C0;
                if b_taken { p.cycles = cyc; p.pc = 0x80117AE0; return; }
                cur_pc = 0x801179F0;
            }
            0x801179F0 => {
                cyc += 23;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000034));
                                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[2]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000034));
                p.r[2] = 0xFFFFF380;
                p.w32(p.r[3].wrapping_add(0x000000AC), p.r[2]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000034));
                p.r[2] = 0xFFFFFFC0;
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
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x80117A4C => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.w32(p.r[2], 0u32);
                p.cycles = cyc; p.pc = 0x80117AE0; return;
            }
            0x80117A60 => {
                cyc += 6;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[2] = p.r32(p.r[5].wrapping_add(0x0000006C));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFD200;
                if b_taken { p.cycles = cyc; p.pc = 0x80117AE0; return; }
                cur_pc = 0x80117A78;
            }
            0x80117A78 => {
                cyc += 23;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x0000006C));
                                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[2]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x0000006C));
                p.r[2] = 0xFFFFFB50;
                p.w32(p.r[3].wrapping_add(0x000000AC), p.r[2]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x0000006C));
                p.r[2] = 0xFFFFFFC0;
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x0000006C));
                                p.w16(p.r[2].wrapping_add(0x000000A0), 0u32 as u16);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x0000006C));
                                p.w16(p.r[2].wrapping_add(0x000000A2), 0u32 as u16);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x0000006C));
                p.r[2] = 0x00000800;
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[4] = p.r32(p.r[5].wrapping_add(0x0000006C));
                p.r[5] = p.r32(p.r[5].wrapping_add(0x0000006C));
                p.r[4] = p.r[4].wrapping_add(0x000000A0);
                p.r[31] = 0x80117AD4;
                p.r[5] = p.r[5].wrapping_add(0x00000080);
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x80117AD4 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.w32(p.r[2].wrapping_add(0x00000038), 0u32);
                p.cycles = cyc; p.pc = 0x80117AE0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80117ae0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80117AE0 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80117AF0 => {
                cyc += 12;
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80117B20 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005B0));
                p.r[3] = p.r[4] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000034));
                let j_tgt = p.r[31];
                p.r[2] = p.r[2].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80117B40 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB8);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[17]);
                p.r[31] = 0x80117B60;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[16]);
                p.cycles = cyc; p.pc = 0x80118B20; return;
            }
            0x80117B60 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[5] = 0x00000002;
                cur_pc = if b_taken { 0x80117C48 } else { 0x80117B6C };
            }
            0x80117B6C => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000005B0));
                p.r[7] = 0x00001900;
                p.r[6] = p.r[4].wrapping_add(0x00000070);
                cur_pc = 0x80117B78;
            }
            0x80117B78 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000000C));
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80117C30 } else { 0x80117B88 };
            }
            0x80117B88 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80117C30 } else { 0x80117BA0 };
            }
            0x80117BA0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000A8));
                                p.r[2] = if (p.r[2] as i32) < 6401 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x80117C2C } else { 0x80117BB4 };
            }
            0x80117BB4 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000A8));
                                p.r[2] = if (p.r[2] as i32) < 3201 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80117BE4 } else { 0x80117BC8 };
            }
            0x80117BC8 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[4]);
                                let b_taken = p.r[2] != p.r[5];
                p.r[2] = 0x00000C80;
                cur_pc = if b_taken { 0x80117C20 } else { 0x80117BD8 };
            }
            0x80117BD8 => {
                cyc += 3;
                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[7]);
                cur_pc = 0x80117C24;
            }
            0x80117BE4 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000A8));
                                p.r[2] = if (p.r[2] as i32) < -6400 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80117C24 } else { 0x80117BF8 };
            }
            0x80117BF8 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000A8));
                                p.r[2] = if (p.r[2] as i32) < -6400 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80117C24 } else { 0x80117C0C };
            }
            0x80117C0C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[4]);
                                let b_taken = p.r[2] != p.r[5];
                p.r[2] = 0xFFFFE700;
                cur_pc = if b_taken { 0x80117C20 } else { 0x80117C1C };
            }
            0x80117C1C => {
                cyc += 1;
                p.r[2] = 0xFFFFF380;
                cur_pc = 0x80117C20;
            }
            0x80117C20 => {
                cyc += 1;
                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[2]);
                cur_pc = 0x80117C24;
            }
            0x80117C24 => {
                cyc += 2;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[2] = 0x00000001;
                cur_pc = 0x80117C2C;
            }
            0x80117C2C => {
                cyc += 1;
                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                cur_pc = 0x80117C30;
            }
            0x80117C30 => {
                cyc += 4;
                p.r[4] = p.r[4].wrapping_add(0x00000038);
                p.r[2] = if (p.r[4] as i32) < (p.r[6] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80117D2C; return; }
                cur_pc = 0x80117C40;
            }
            0x80117C40 => {
                cyc += 2;
                cur_pc = 0x80117B78;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80117C48 => {
                cyc += 2;
                p.r[17] = 0x00000000;
                p.r[16] = 0x00000000;
                cur_pc = 0x80117C50;
            }
            0x80117C50 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[3] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x0000000C));
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80117C8C; return; }
                cur_pc = 0x80117C6C;
            }
            0x80117C6C => {
                cyc += 2;
                p.r[31] = 0x80117C74;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x801179CC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80117c74(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80117C74 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.w32(p.r[2].wrapping_add(0x0000000C), 0u32);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                cur_pc = 0x80117D20;
            }
            0x80117C8C => {
                cyc += 6;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80117D1C } else { 0x80117CA4 };
            }
            0x80117CA4 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000A8));
                                p.r[2] = if (p.r[2] as i32) < 6401 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000000;
                cur_pc = if b_taken { 0x80117CF4 } else { 0x80117CB8 };
            }
            0x80117CB8 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000A8));
                                p.r[2] = if (p.r[2] as i32) < 3201 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] & 0xFF;
                cur_pc = if b_taken { 0x80117CFC } else { 0x80117CCC };
            }
            0x80117CCC => {
                cyc += 5;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000A8));
                                p.r[2] = if (p.r[2] as i32) < -3199 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80117CF4 } else { 0x80117CE0 };
            }
            0x80117CE0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000A8));
                                p.r[2] = if (p.r[2] as i32) < -6400 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] & 0xFF;
                cur_pc = if b_taken { 0x80117CFC } else { 0x80117CF4 };
            }
            0x80117CF4 => {
                cyc += 2;
                p.r[4] = 0x00000001;
                p.r[2] = 0x00000001;
                cur_pc = 0x80117CFC;
            }
            0x80117CFC => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80117D1C } else { 0x80117D04 };
            }
            0x80117D04 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000034));
                                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                cur_pc = 0x80117D1C;
            }
            0x80117D1C => {
                cyc += 1;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                cur_pc = 0x80117D20;
            }
            0x80117D20 => {
                cyc += 3;
                p.r[2] = if (p.r[17] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000038);
                if b_taken { p.cycles = cyc; p.pc = 0x80117C50; return; }
                cur_pc = 0x80117D2C;
            }
            0x80117D2C => {
                cyc += 6;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000034));
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801183F4; return; }
                cur_pc = 0x80117D44;
            }
            0x80117D44 => {
                cyc += 14;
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
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x80117D7C => {
                cyc += 23;
                p.r[4] = 0x51EB0000;
                p.r[4] = 0x51EB851F;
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
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x80117DD8 => {
                cyc += 24;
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
                p.r[3] = p.r32(p.r[5]);
                p.r[2] = p.r[2] << 16;
                p.r[3] = if p.r[3] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[20] = ((p.r[2] as i32) >> 16) as u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80118374; return; }
                cur_pc = 0x80117E38;
            }
            0x80117E38 => {
                cyc += 9;
                p.r[2] = p.r32(p.r[5]);
                                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFF270));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80117E5C => {
                cyc += 15;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[2] = 0xFFFFD2C0;
                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                                p.w16(p.r[2].wrapping_add(0x000000A4), 0u32 as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                                p.r[2] = if (p.r[2] as i32) < -799 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x80118374; return; }
                cur_pc = 0x80117E98;
            }
            0x80117E98 => {
                cyc += 3;
                p.w32(p.r[4], p.r[2]);
                p.cycles = cyc; p.pc = 0x80118374; return;
            }
            0x80117EA4 => {
                cyc += 11;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000034));
                                p.r[3] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                p.r[18] = p.r[3].wrapping_add(0x00002120);
                p.r[19] = p.r[2].wrapping_add(0x00000320);
                p.r[4] = p.r[18];
                p.r[31] = 0x80117ED0;
                p.r[5] = p.r[19];
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x80117ED0 => {
                cyc += 9;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000034));
                p.r[16] = p.r[2];
                p.r[4] = p.r[16];
                p.r[2] = p.r[16].wrapping_add(0x00000400);
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[31] = 0x80117EF4;
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x80117EF4 => {
                cyc += 7;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[17] = ((p.r[3] as i32) >> 12) as u32;
                cur_pc = if b_taken { 0x80117F18 } else { 0x80117F10 };
            }
            0x80117F10 => {
                cyc += 2;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                p.r[17] = ((p.r[3] as i32) >> 12) as u32;
                cur_pc = 0x80117F18;
            }
            0x80117F18 => {
                cyc += 2;
                p.r[31] = 0x80117F20;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8013F33C; return;
            }
            0x80117F20 => {
                cyc += 7;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[5] = p.r[3] << 5;
                let b_taken = (p.r[5] as i32) >= 0;
                p.cycles = cyc; p.pc = if b_taken { 0x80117F40 } else { 0x80117F3C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80117f3c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80117F3C => {
                cyc += 1;
                p.r[5] = p.r[5].wrapping_add(0x00000FFF);
                cur_pc = 0x80117F40;
            }
            0x80117F40 => {
                cyc += 22;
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
                p.r[2] = 0x00000002;
                if b_taken { p.cycles = cyc; p.pc = 0x80118374; return; }
                cur_pc = 0x80117F98;
            }
            0x80117F98 => {
                cyc += 3;
                p.w32(p.r[6], p.r[2]);
                p.cycles = cyc; p.pc = 0x80118374; return;
            }
            0x80117FA4 => {
                cyc += 15;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[2] = 0x00000900;
                p.w32(p.r[3].wrapping_add(0x000000AC), p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[2] = 0x00000400;
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[2] = if (p.r[2] as i32) < 8481 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000003;
                if b_taken { p.cycles = cyc; p.pc = 0x80118374; return; }
                cur_pc = 0x80117FE0;
            }
            0x80117FE0 => {
                cyc += 3;
                p.w32(p.r[4], p.r[2]);
                p.cycles = cyc; p.pc = 0x80118374; return;
            }
            0x80117FEC => {
                cyc += 11;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005B0));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000034));
                                p.r[3] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                p.r[18] = p.r[3].wrapping_add(0xFFFFDEE0);
                p.r[19] = p.r[2].wrapping_add(0x00000320);
                p.r[4] = p.r[18];
                p.r[31] = 0x80118018;
                p.r[5] = p.r[19];
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

