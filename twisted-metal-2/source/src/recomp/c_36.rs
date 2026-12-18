// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80108420 {
        if v_pc >= 0x80107964 && v_pc <= 0x80107B3C { f_80107964(p); return; }
        if v_pc >= 0x80107B44 && v_pc <= 0x80107C24 { f_80107b44(p); return; }
        if v_pc >= 0x80107C44 && v_pc <= 0x80107DC8 { f_80107c44(p); return; }
        if v_pc >= 0x80107E00 && v_pc <= 0x80107F58 { f_80107e00(p); return; }
        if v_pc >= 0x80107F5C && v_pc <= 0x80108054 { f_80107f5c(p); return; }
        if v_pc >= 0x80108064 && v_pc <= 0x801081A0 { f_80108064(p); return; }
        if v_pc >= 0x801081A8 && v_pc <= 0x801082BC { f_801081a8(p); return; }
        if v_pc >= 0x801082C8 && v_pc <= 0x80108414 { f_801082c8(p); return; }
    } else {
        if v_pc >= 0x80108420 && v_pc <= 0x80108638 { f_80108420(p); return; }
        if v_pc >= 0x8010868C && v_pc <= 0x80108934 { f_8010868c(p); return; }
        if v_pc >= 0x8010893C && v_pc <= 0x80108A9C { f_8010893c(p); return; }
        if v_pc >= 0x80108AA4 && v_pc <= 0x80108C2C { f_80108aa4(p); return; }
        if v_pc >= 0x80108C40 && v_pc <= 0x80108E14 { f_80108c40(p); return; }
        if v_pc >= 0x80108E24 && v_pc <= 0x80108FD8 { f_80108e24(p); return; }
        if v_pc >= 0x80108FF0 && v_pc <= 0x801090D4 { f_80108ff0(p); return; }
        if v_pc >= 0x801090DC && v_pc <= 0x80109250 { f_801090dc(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_80107964(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80107964 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80107968;
            }
            0x80107968 => {
                p.cycles += 5;
                p.r[3] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000118));
                                let b_taken = p.r[2] == p.r[18];
                p.r[2] = if (p.r[3] as i32) < 80 { 1 } else { 0 };
                p.pc = if b_taken { 0x801079B4 } else { 0x8010797C };
            }
            0x8010797C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[3] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x801079B4 } else { 0x80107984 };
            }
            0x80107984 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801079B4 } else { 0x8010798C };
            }
            0x8010798C => {
                p.cycles += 4;
                p.r[19] = p.r[3].wrapping_add(0u32);
                p.r[23] = p.r32(p.r[7].wrapping_add(0x00000118));
                p.r[31] = 0x8010799C;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011D0EC;
                return;
            }
            0x8010799C => {
                p.cycles += 4;
                p.r[2] = p.r[2].wrapping_add(0x0000073C);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x801079AC;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.pc = 0x8011D0EC;
                return;
            }
            0x801079AC => {
                p.cycles += 2;
                p.r[20] = 0u32.wrapping_add(0u32);
                p.w32(p.r[28].wrapping_add(0x0000053C), p.r[2]);
                p.pc = 0x801079B4;
            }
            0x801079B4 => {
                p.cycles += 5;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[8] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010781C } else { 0x801079C8 };
                if b_taken { return; }
            }
            0x801079C8 => {
                p.cycles += 9;
                p.r[2] = p.r[21] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[21]);
                p.r[3] = p.r[2] << 2;
                p.r[2] = 0u32 | 0x28;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000047B8), p.r[2] as u16);
                let b_taken = (p.r[23] as i32) >= 0;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x80107A24 } else { 0x801079EC };
            }
            0x801079EC => {
                p.cycles += 14;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000047B4), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000047B6), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000047BC), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x000047C4), 0u32);
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x80107AA4;
            }
            0x80107A24 => {
                p.cycles += 8;
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000018)) as u32;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000047B4), p.r[8] as u16);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = p.r[8] == 0u32;
                p.pc = if b_taken { 0x80107A54 } else { 0x80107A44 };
            }
            0x80107A44 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000053C));
                p.r[2] = p.r16(p.r[30].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[20].wrapping_add(0u32);
                p.pc = 0x80107A60;
            }
            0x80107A54 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000053C));
                p.r[2] = p.r16(p.r[30].wrapping_add(0x00000006)) as u32;
                p.r[5] = p.r[20].wrapping_add(0u32);
                p.pc = 0x80107A60;
            }
            0x80107A60 => {
                p.cycles += 6;
                p.r[6] = 0u32 | 0x6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000047B6), p.r[2] as u16);
                p.r[31] = 0x80107A78;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x800E5FFC;
                return;
            }
            0x80107A78 => {
                p.cycles += 11;
                p.r[2] = p.r[21] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[21]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x000047BC), p.r[23] as u16);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000047C4), p.r[8]);
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x80107AA4;
            }
            0x80107AA4 => {
                p.cycles += 10;
                p.r[3] = p.r[21] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[21]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r[16].wrapping_add(0x00000020);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000047BA), 0u32 as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x000047C0), p.r[4]);
                p.pc = 0x80107ACC;
            }
            0x80107ACC => {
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
            0x80107B00 => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[17]);
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[16]);
                p.pc = if b_taken { 0x80107B44 } else { 0x80107B28 };
                if b_taken { return; }
            }
            0x80107B28 => {
                p.cycles += 5;
                p.r[4] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80107B3C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CB50;
                return;
            }
            0x80107B3C => {
                p.cycles += 2;
                p.pc = 0x80107B58;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80107b44(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80107B44 => {
                p.cycles += 5;
                p.r[4] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80107B58;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CB70;
                return;
            }
            0x80107B58 => {
                p.cycles += 2;
                p.r[31] = 0x80107B60;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8011CEDC;
                return;
            }
            0x80107B60 => {
                p.cycles += 2;
                p.r[31] = 0x80107B68;
                p.r[21] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8011D0E0;
                return;
            }
            0x80107B68 => {
                p.cycles += 3;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000118));
                p.r[31] = 0x80107B74;
                p.r[22] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80129AF8;
                return;
            }
            0x80107B74 => {
                p.cycles += 4;
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if p.r[3] < 0x00000003 { 1 } else { 0 };
                p.pc = if b_taken { 0x80107BB0 } else { 0x80107B84 };
            }
            0x80107B84 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80107B9C } else { 0x80107B8C };
            }
            0x80107B8C => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80107E94 } else { 0x80107B94 };
                if b_taken { return; }
            }
            0x80107B94 => {
                p.cycles += 2;
                p.pc = 0x80108490;
                return;
            }
            0x80107B9C => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x8;
                let b_taken = p.r[3] == p.r[2];
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80107E94 } else { 0x80107BA8 };
                if b_taken { return; }
            }
            0x80107BA8 => {
                p.cycles += 2;
                p.pc = 0x80108490;
                return;
            }
            0x80107BB0 => {
                p.cycles += 2;
                let b_taken = (p.r[21] as i32) <= 0;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80107CDC } else { 0x80107BB8 };
                if b_taken { return; }
            }
            0x80107BB8 => {
                p.cycles += 2;
                p.r[31] = 0x80107BC0;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011CB50;
                return;
            }
            0x80107BC0 => {
                p.cycles += 4;
                p.r[18] = p.r[2].wrapping_add(0u32);
                p.r[19] = p.r32(p.r[18].wrapping_add(0x00000118));
                p.r[31] = 0x80107BD0;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x80107BD0 => {
                p.cycles += 7;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x000000A8));
                p.r[5] = p.r32(p.r[18].wrapping_add(0x000000AC));
                p.r[6] = p.r32(p.r[18].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_add(0x000006FC);
                p.w32(p.r[28].wrapping_add(0x00000164), p.r[2]);
                p.r[31] = 0x80107BEC;
                p.r[16] = 0u32 | 0x1;
                p.pc = 0x800EFF34;
                return;
            }
            0x80107BEC => {
                p.cycles += 1;
                p.r[20] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80107BF0;
            }
            0x80107BF0 => {
                p.cycles += 2;
                p.r[31] = 0x80107BF8;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800D44E0;
                return;
            }
            0x80107BF8 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000000C)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[20] != p.r[2];
                p.pc = if b_taken { 0x80107CBC } else { 0x80107C10 };
                if b_taken { return; }
            }
            0x80107C10 => {
                p.cycles += 2;
                p.r[31] = 0x80107C18;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80107574;
                return;
            }
            0x80107C18 => {
                p.cycles += 3;
                p.r[6] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[6] as i32) < 0;
                p.r[2] = p.r[6] << 2;
                p.pc = if b_taken { 0x80107CBC } else { 0x80107C24 };
                if b_taken { return; }
            }
            0x80107C24 => {
                p.cycles += 8;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[3] = p.r[2] << 2;
                p.r[2] = 0u32 | 0x28;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000047B8), p.r[2] as u16);
                let b_taken = (p.r[19] as i32) >= 0;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x80107C64 } else { 0x80107C44 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80107c44(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80107C44 => {
                p.cycles += 8;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000047BC), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x000047C4), 0u32);
                p.r[4] = p.r[18].wrapping_add(0x000000A8);
                p.pc = 0x80107C84;
            }
            0x80107C64 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000164));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000047BC), p.r[19] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x000047C4), p.r[2]);
                p.r[4] = p.r[18].wrapping_add(0x000000A8);
                p.pc = 0x80107C84;
            }
            0x80107C84 => {
                p.cycles += 14;
                p.r[2] = p.r[6] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x80160000;
                p.r[3] = p.r[3].wrapping_add(0x00002938);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000047C0), p.r[3]);
                p.r[3] = 0u32 | 0x1;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x000047BA), p.r[3] as u16);
                p.r[31] = 0x80107CBC;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80112600;
                return;
            }
            0x80107CBC => {
                p.cycles += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80107BF0 } else { 0x80107CCC };
                if b_taken { return; }
            }
            0x80107CCC => {
                p.cycles += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[21] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80107BB8 } else { 0x80107CDC };
                if b_taken { return; }
            }
            0x80107CDC => {
                p.cycles += 2;
                let b_taken = (p.r[22] as i32) <= 0;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80107E48 } else { 0x80107CE4 };
                if b_taken { return; }
            }
            0x80107CE4 => {
                p.cycles += 2;
                p.r[31] = 0x80107CEC;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011D0EC;
                return;
            }
            0x80107CEC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000005A0));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x80107E38 } else { 0x80107CFC };
                if b_taken { return; }
            }
            0x80107CFC => {
                p.cycles += 2;
                p.r[31] = 0x80107D04;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011CB70;
                return;
            }
            0x80107D04 => {
                p.cycles += 4;
                p.r[18] = p.r[2].wrapping_add(0u32);
                p.r[19] = p.r32(p.r[18].wrapping_add(0x00000118));
                p.r[31] = 0x80107D14;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011D0EC;
                return;
            }
            0x80107D14 => {
                p.cycles += 7;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x000000A8));
                p.r[5] = p.r32(p.r[18].wrapping_add(0x000000AC));
                p.r[6] = p.r32(p.r[18].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_add(0x0000073C);
                p.w32(p.r[28].wrapping_add(0x00000164), p.r[2]);
                p.r[31] = 0x80107D30;
                p.r[16] = 0u32 | 0x1;
                p.pc = 0x800EFF34;
                return;
            }
            0x80107D30 => {
                p.cycles += 1;
                p.r[20] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80107D34;
            }
            0x80107D34 => {
                p.cycles += 2;
                p.r[31] = 0x80107D3C;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800D44E0;
                return;
            }
            0x80107D3C => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000000C)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[20] != p.r[2];
                p.pc = if b_taken { 0x80107E28 } else { 0x80107D54 };
                if b_taken { return; }
            }
            0x80107D54 => {
                p.cycles += 2;
                p.r[31] = 0x80107D5C;
                p.r[4] = p.r[17].wrapping_add(0x00000064);
                p.pc = 0x80107574;
                return;
            }
            0x80107D5C => {
                p.cycles += 3;
                p.r[6] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[6] as i32) < 0;
                p.r[2] = p.r[6] << 2;
                p.pc = if b_taken { 0x80107E28 } else { 0x80107D68 };
                if b_taken { return; }
            }
            0x80107D68 => {
                p.cycles += 8;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[3] = p.r[2] << 2;
                p.r[2] = 0u32 | 0x28;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000047B8), p.r[2] as u16);
                let b_taken = (p.r[19] as i32) >= 0;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x80107DA8 } else { 0x80107D88 };
            }
            0x80107D88 => {
                p.cycles += 8;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000047BC), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x000047C4), 0u32);
                p.r[4] = p.r[18].wrapping_add(0x000000A8);
                p.pc = 0x80107DC8;
            }
            0x80107DA8 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000164));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000047BC), p.r[19] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x000047C4), p.r[2]);
                p.r[4] = p.r[18].wrapping_add(0x000000A8);
                p.pc = 0x80107DC8;
            }
            0x80107DC8 => {
                p.cycles += 14;
                p.r[2] = p.r[6] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x80160000;
                p.r[3] = p.r[3].wrapping_add(0x00002938);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000047C0), p.r[3]);
                p.r[3] = 0u32 | 0x1;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x000047BA), p.r[3] as u16);
                p.r[31] = 0x80107E00;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80112600;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80107e00(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80107E00 => {
                p.cycles += 2;
                p.r[31] = 0x80107E08;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011D0EC;
                return;
            }
            0x80107E08 => {
                p.cycles += 5;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x6;
                p.r[31] = 0x80107E1C;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x800E5FFC;
                return;
            }
            0x80107E1C => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000164));
                p.r[31] = 0x80107E28;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801116E0;
                return;
            }
            0x80107E28 => {
                p.cycles += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80107D34 } else { 0x80107E38 };
                if b_taken { return; }
            }
            0x80107E38 => {
                p.cycles += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[22] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80107CE4 } else { 0x80107E48 };
                if b_taken { return; }
            }
            0x80107E48 => {
                p.cycles += 2;
                p.r[31] = 0x80107E50;
                p.r[4] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80107574;
                return;
            }
            0x80107E50 => {
                p.cycles += 3;
                p.r[6] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[6] as i32) < 0;
                p.r[2] = p.r[6] << 2;
                p.pc = if b_taken { 0x8010848C } else { 0x80107E5C };
                if b_taken { return; }
            }
            0x80107E5C => {
                p.cycles += 14;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0u32 | 0x28;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x000047B8), p.r[3] as u16);
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x000047BC), p.r[3] as u16);
                p.r[3] = 0x80160000;
                p.r[3] = p.r[3].wrapping_add(0x00002938);
                p.pc = 0x80108464;
                return;
            }
            0x80107E94 => {
                p.cycles += 2;
                p.r[31] = 0x80107E9C;
                p.pc = 0x80129AF8;
                return;
            }
            0x80107E9C => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] != p.r[3];
                p.r[16] = 0u32 | 0x15E;
                p.pc = if b_taken { 0x80107ECC } else { 0x80107EA8 };
            }
            0x80107EA8 => {
                p.cycles += 9;
                p.r[16] = 0u32 | 0xFA;
                p.r[2] = 0u32.wrapping_add(0xFFFFEE00);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00003F20), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFF770);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00003F24), p.r[2]);
                p.r[2] = 0u32 | 0x320;
                p.pc = 0x80107EE0;
            }
            0x80107ECC => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0xA00;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00003F20), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00003F24), 0u32);
                p.pc = 0x80107EE0;
            }
            0x80107EE0 => {
                p.cycles += 4;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00003F28), p.r[2]);
                let b_taken = (p.r[21] as i32) <= 0;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80108178 } else { 0x80107EF0 };
                if b_taken { return; }
            }
            0x80107EF0 => {
                p.cycles += 2;
                p.r[20] = 0x80180000;
                p.r[20] = p.r[20].wrapping_add(0x00003F20);
                p.pc = 0x80107EF8;
            }
            0x80107EF8 => {
                p.cycles += 2;
                p.r[31] = 0x80107F00;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011CB50;
                return;
            }
            0x80107F00 => {
                p.cycles += 4;
                p.r[18] = p.r[2].wrapping_add(0u32);
                p.r[19] = p.r32(p.r[18].wrapping_add(0x00000118));
                p.r[31] = 0x80107F10;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x80107F10 => {
                p.cycles += 14;
                p.r[7] = p.r[2].wrapping_add(0u32);
                p.r[4] = p.r32(p.r[20].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000006FC));
                p.r[2] = p.r[7].wrapping_add(0x000006FC);
                p.w32(p.r[28].wrapping_add(0x00000164), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00003F24));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000700));
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00003F28));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x00000704));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x80107F4C } else { 0x80107F48 };
            }
            0x80107F48 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x80107F4C;
            }
            0x80107F4C => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80107F5C } else { 0x80107F58 };
                if b_taken { return; }
            }
            0x80107F58 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80107F5C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80107f5c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80107F5C => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x80107F6C } else { 0x80107F68 };
            }
            0x80107F68 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x80107F6C;
            }
            0x80107F6C => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80107FAC } else { 0x80107F78 };
            }
            0x80107F78 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00003F28));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000704));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80107F98 } else { 0x80107F94 };
            }
            0x80107F94 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80107F98;
            }
            0x80107F98 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010806C } else { 0x80107FA4 };
                if b_taken { return; }
            }
            0x80107FA4 => {
                p.cycles += 2;
                p.pc = 0x80107FD8;
            }
            0x80107FAC => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00003F24));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000700));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80107FCC } else { 0x80107FC8 };
            }
            0x80107FC8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80107FCC;
            }
            0x80107FCC => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010806C } else { 0x80107FD8 };
                if b_taken { return; }
            }
            0x80107FD8 => {
                p.cycles += 10;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x00000164));
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00003F24));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00003F28));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80108004 } else { 0x80108000 };
            }
            0x80108000 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80108004;
            }
            0x80108004 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x80108014 } else { 0x80108010 };
            }
            0x80108010 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x80108014;
            }
            0x80108014 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80108034 } else { 0x80108020 };
            }
            0x80108020 => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00003F28));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x80108048;
            }
            0x80108034 => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00003F24));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x80108048;
            }
            0x80108048 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80108054 } else { 0x80108050 };
            }
            0x80108050 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80108054;
            }
            0x80108054 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010809C } else { 0x80108064 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80108064(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80108064 => {
                p.cycles += 2;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = 0x8010816C;
            }
            0x8010806C => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000164));
                p.r[3] = p.r32(p.r[20].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010808C } else { 0x80108088 };
            }
            0x80108088 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010808C;
            }
            0x8010808C => {
                p.cycles += 4;
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x80108168 } else { 0x8010809C };
            }
            0x8010809C => {
                p.cycles += 2;
                p.r[31] = 0x801080A4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80107574;
                return;
            }
            0x801080A4 => {
                p.cycles += 3;
                p.r[6] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[6] as i32) < 0;
                p.r[2] = p.r[6] << 2;
                p.pc = if b_taken { 0x80108168 } else { 0x801080B0 };
            }
            0x801080B0 => {
                p.cycles += 8;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[3] = p.r[2] << 2;
                p.r[2] = 0u32 | 0x28;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000047B8), p.r[2] as u16);
                let b_taken = (p.r[19] as i32) >= 0;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x801080F0 } else { 0x801080D0 };
            }
            0x801080D0 => {
                p.cycles += 8;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000047BC), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x000047C4), 0u32);
                p.r[4] = p.r[18].wrapping_add(0x000000A8);
                p.pc = 0x80108110;
            }
            0x801080F0 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000164));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000047BC), p.r[19] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x000047C4), p.r[2]);
                p.r[4] = p.r[18].wrapping_add(0x000000A8);
                p.pc = 0x80108110;
            }
            0x80108110 => {
                p.cycles += 12;
                p.r[2] = p.r[6] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0u32 | 0x1;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000047C0), p.r[20]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x000047BA), p.r[3] as u16);
                p.r[31] = 0x80108140;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80112600;
                return;
            }
            0x80108140 => {
                p.cycles += 2;
                p.r[31] = 0x80108148;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x80108148 => {
                p.cycles += 5;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x1;
                p.r[6] = 0u32 | 0x6;
                p.r[31] = 0x8010815C;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x800E5FFC;
                return;
            }
            0x8010815C => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000164));
                p.r[31] = 0x80108168;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801116E0;
                return;
            }
            0x80108168 => {
                p.cycles += 1;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = 0x8010816C;
            }
            0x8010816C => {
                p.cycles += 3;
                p.r[2] = if (p.r[17] as i32) < (p.r[21] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80107EF8 } else { 0x80108178 };
                if b_taken { return; }
            }
            0x80108178 => {
                p.cycles += 2;
                let b_taken = (p.r[22] as i32) <= 0;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80108420 } else { 0x80108180 };
                if b_taken { return; }
            }
            0x80108180 => {
                p.cycles += 2;
                p.r[20] = 0x80180000;
                p.r[20] = p.r[20].wrapping_add(0x00003F20);
                p.pc = 0x80108188;
            }
            0x80108188 => {
                p.cycles += 2;
                p.r[31] = 0x80108190;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011D0EC;
                return;
            }
            0x80108190 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000005A0));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x80108410 } else { 0x801081A0 };
                if b_taken { return; }
            }
            0x801081A0 => {
                p.cycles += 2;
                p.r[31] = 0x801081A8;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011CB70;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801081a8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801081A8 => {
                p.cycles += 4;
                p.r[18] = p.r[2].wrapping_add(0u32);
                p.r[19] = p.r32(p.r[18].wrapping_add(0x00000118));
                p.r[31] = 0x801081B8;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011D0EC;
                return;
            }
            0x801081B8 => {
                p.cycles += 14;
                p.r[7] = p.r[2].wrapping_add(0u32);
                p.r[4] = p.r32(p.r[20].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x0000073C));
                p.r[2] = p.r[7].wrapping_add(0x0000073C);
                p.w32(p.r[28].wrapping_add(0x00000164), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00003F24));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000740));
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00003F28));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x00000744));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x801081F4 } else { 0x801081F0 };
            }
            0x801081F0 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x801081F4;
            }
            0x801081F4 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80108204 } else { 0x80108200 };
            }
            0x80108200 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80108204;
            }
            0x80108204 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x80108214 } else { 0x80108210 };
            }
            0x80108210 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x80108214;
            }
            0x80108214 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80108254 } else { 0x80108220 };
            }
            0x80108220 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00003F28));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000744));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80108240 } else { 0x8010823C };
            }
            0x8010823C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80108240;
            }
            0x80108240 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80108314 } else { 0x8010824C };
                if b_taken { return; }
            }
            0x8010824C => {
                p.cycles += 2;
                p.pc = 0x80108280;
            }
            0x80108254 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00003F24));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000740));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80108274 } else { 0x80108270 };
            }
            0x80108270 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80108274;
            }
            0x80108274 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80108314 } else { 0x80108280 };
                if b_taken { return; }
            }
            0x80108280 => {
                p.cycles += 10;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x00000164));
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00003F24));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00003F28));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x801082AC } else { 0x801082A8 };
            }
            0x801082A8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x801082AC;
            }
            0x801082AC => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x801082BC } else { 0x801082B8 };
            }
            0x801082B8 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x801082BC;
            }
            0x801082BC => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801082DC } else { 0x801082C8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801082c8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801082C8 => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00003F28));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x801082F0;
            }
            0x801082DC => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00003F24));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x801082F0;
            }
            0x801082F0 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x801082FC } else { 0x801082F8 };
            }
            0x801082F8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x801082FC;
            }
            0x801082FC => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80108344 } else { 0x8010830C };
            }
            0x8010830C => {
                p.cycles += 2;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = 0x80108414;
            }
            0x80108314 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000164));
                p.r[3] = p.r32(p.r[20].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x80108334 } else { 0x80108330 };
            }
            0x80108330 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x80108334;
            }
            0x80108334 => {
                p.cycles += 4;
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x80108410 } else { 0x80108344 };
            }
            0x80108344 => {
                p.cycles += 2;
                p.r[31] = 0x8010834C;
                p.r[4] = p.r[17].wrapping_add(0x00000064);
                p.pc = 0x80107574;
                return;
            }
            0x8010834C => {
                p.cycles += 3;
                p.r[6] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[6] as i32) < 0;
                p.r[2] = p.r[6] << 2;
                p.pc = if b_taken { 0x80108410 } else { 0x80108358 };
            }
            0x80108358 => {
                p.cycles += 8;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[3] = p.r[2] << 2;
                p.r[2] = 0u32 | 0x28;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000047B8), p.r[2] as u16);
                let b_taken = (p.r[19] as i32) >= 0;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x80108398 } else { 0x80108378 };
            }
            0x80108378 => {
                p.cycles += 8;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000047BC), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x000047C4), 0u32);
                p.r[4] = p.r[18].wrapping_add(0x000000A8);
                p.pc = 0x801083B8;
            }
            0x80108398 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000164));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000047BC), p.r[19] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x000047C4), p.r[2]);
                p.r[4] = p.r[18].wrapping_add(0x000000A8);
                p.pc = 0x801083B8;
            }
            0x801083B8 => {
                p.cycles += 12;
                p.r[2] = p.r[6] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0u32 | 0x1;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000047C0), p.r[20]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x000047BA), p.r[3] as u16);
                p.r[31] = 0x801083E8;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80112600;
                return;
            }
            0x801083E8 => {
                p.cycles += 2;
                p.r[31] = 0x801083F0;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011D0EC;
                return;
            }
            0x801083F0 => {
                p.cycles += 5;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x6;
                p.r[31] = 0x80108404;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x800E5FFC;
                return;
            }
            0x80108404 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000164));
                p.r[31] = 0x80108410;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801116E0;
                return;
            }
            0x80108410 => {
                p.cycles += 1;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = 0x80108414;
            }
            0x80108414 => {
                p.cycles += 3;
                p.r[2] = if (p.r[17] as i32) < (p.r[22] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80108188 } else { 0x80108420 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80108420(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80108420 => {
                p.cycles += 2;
                p.r[31] = 0x80108428;
                p.r[4] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80107574;
                return;
            }
            0x80108428 => {
                p.cycles += 3;
                p.r[6] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[6] as i32) < 0;
                p.r[2] = p.r[6] << 2;
                p.pc = if b_taken { 0x8010848C } else { 0x80108434 };
            }
            0x80108434 => {
                p.cycles += 12;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0u32 | 0x28;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x000047B8), p.r[3] as u16);
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x000047BC), p.r[3] as u16);
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00003F20);
                p.pc = 0x80108464;
            }
            0x80108464 => {
                p.cycles += 10;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000047C0), p.r[3]);
                p.r[3] = 0u32 | 0x1;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000047C4), 0u32);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x000047BA), p.r[3] as u16);
                p.pc = 0x8010848C;
            }
            0x8010848C => {
                p.cycles += 1;
                p.r[16] = 0u32 | 0x1;
                p.pc = 0x80108490;
            }
            0x80108490 => {
                p.cycles += 2;
                let b_taken = p.r[16] == 0u32;
                p.r[4] = 0u32 | 0x5;
                p.pc = if b_taken { 0x801084A8 } else { 0x80108498 };
            }
            0x80108498 => {
                p.cycles += 4;
                p.r[5] = 0u32 | 0xFA;
                p.r[6] = 0u32 | 0xC8;
                p.r[31] = 0x801084A8;
                p.r[7] = 0u32 | 0xC8;
                p.pc = 0x800DC45C;
                return;
            }
            0x801084A8 => {
                p.cycles += 12;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[29] = p.r[29].wrapping_add(0x00000050);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801084D8 => {
                p.cycles += 19;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFDD8);
                p.w32(p.r[29].wrapping_add(0x00000214), p.r[21]);
                p.r[21] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000200), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000224), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000220), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000021C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000218), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000210), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000020C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000208), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000204), p.r[17]);
                p.r[8] = p.r32(p.r[21].wrapping_add(0x00000000));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[29].wrapping_add(0x000001C8);
                p.r[6] = p.r[29].wrapping_add(0x000001CC);
                p.r[31] = 0x80108524;
                p.w32(p.r[29].wrapping_add(0x000001E0), p.r[8]);
                p.pc = 0x80156614;
                return;
            }
            0x80108524 => {
                p.cycles += 2;
                p.r[31] = 0x8010852C;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801555FC;
                return;
            }
            0x8010852C => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80108538;
                p.w32(p.r[29].wrapping_add(0x000001E8), p.r[2]);
                p.pc = 0x80155634;
                return;
            }
            0x80108538 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80108544;
                p.w32(p.r[29].wrapping_add(0x000001F0), p.r[2]);
                p.pc = 0x80156694;
                return;
            }
            0x80108544 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80108550;
                p.r[23] = p.r[2].wrapping_add(0u32);
                p.pc = 0x801566B0;
                return;
            }
            0x80108550 => {
                p.cycles += 10;
                p.r[8] = 0x66660000;
                p.r[8] = p.r[8] | 0x6667;
                p.r[30] = 0xA00A0000;
                p.r[30] = p.r[30] | 0xA1;
                p.r[22] = p.r[29].wrapping_add(0x000000F8);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x000001D8), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x000001D0), 0u32);
                p.w32(p.r[29].wrapping_add(0x000001F8), p.r[8]);
                p.w32(p.r[28].wrapping_add(0x00000168), 0u32);
                p.pc = 0x80108578;
            }
            0x80108578 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x000047B8)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80108CA4 } else { 0x80108590 };
                if b_taken { return; }
            }
            0x80108590 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x000047BC)) as i16 as i32) as u32;
                p.w32(p.r[28].wrapping_add(0x00000168), p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[2] = p.r[29].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x8010868C } else { 0x801085A8 };
                if b_taken { return; }
            }
            0x801085A8 => {
                p.cycles += 12;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x000047B8)) as i16 as i32) as u32;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w32(p.r[1].wrapping_add(0x000047C4), p.r[2]);
                p.r[4] = p.r[3] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[4] = p.r[4] << 3;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[31] = 0x801085D8;
                p.r[4] = p.r[4] << 4;
                p.pc = 0x8013F33C;
                return;
            }
            0x801085D8 => {
                p.cycles += 24;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000001F8));
                                p.op_mult(p.r[2], p.r[8]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x000047C0));
                                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 1) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[4]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x000047B8)) as i16 as i32) as u32;
                                p.r[4] = p.r[2] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] << 3;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[31] = 0x80108638;
                p.r[4] = p.r[4] << 4;
                p.pc = 0x8013F260;
                return;
            }
            0x80108638 => {
                p.cycles += 21;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000001F8));
                                p.op_mult(p.r[2], p.r[8]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x000047C0));
                                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000004));
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 1) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[4]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000047C0));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.pc = 0x8010868C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010868c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010868C => {
                p.cycles += 48;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000047C4));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x000047C0));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x000001B8), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000047C4));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x000047C0));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x000001BC), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000047C4));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x000047C0));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x000001C0), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000047C0));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000047C0));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000004));
                                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[2]);
                p.r[1] = 0x80180000;
                p.pc = 0x8010874C;
            }
            0x8010874C => {
                p.cycles += 9;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000047C0));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(0x0000001E);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.r[31] = 0x80108770;
                p.pc = 0x80138888;
                return;
            }
            0x80108770 => {
                p.cycles += 15;
                p.op_mult(p.r[2], p.r[30]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000047C4));
                                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[8] = p.hi;
                p.r[3] = p.r[8].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 9) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x000000EC), p.r[4]);
                p.r[31] = 0x801087AC;
                p.pc = 0x80138888;
                return;
            }
            0x801087AC => {
                p.cycles += 15;
                p.op_mult(p.r[2], p.r[30]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000047C4));
                                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[8] = p.hi;
                p.r[3] = p.r[8].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 9) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x000000F0), p.r[4]);
                p.r[31] = 0x801087E8;
                p.r[18] = 0u32 | 0x1;
                p.pc = 0x80138888;
                return;
            }
            0x801087E8 => {
                p.cycles += 14;
                p.op_mult(p.r[2], p.r[30]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000047C4));
                p.r[20] = p.r[17].wrapping_add(0u32);
                p.r[19] = 0u32 | 0xC;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[8] = p.hi;
                p.r[3] = p.r[8].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 9) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x000000F4), p.r[4]);
                p.pc = 0x80108820;
            }
            0x80108820 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000001B8));
                                p.op_mult(p.r[2], p.r[18]);
                p.r[2] = p.r[29].wrapping_add(0x00000018);
                p.r[4] = p.r[19].wrapping_add(p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[20]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000047C0));
                p.r[3] = p.lo;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x80108850 } else { 0x8010884C };
            }
            0x8010884C => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x0000000F);
                p.pc = 0x80108850;
            }
            0x80108850 => {
                p.cycles += 13;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[3] = ((p.r[3] as i32) >> 4) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000001BC));
                                p.op_mult(p.r[2], p.r[18]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[20]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000047C0));
                p.r[3] = p.lo;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x80108888 } else { 0x80108884 };
            }
            0x80108884 => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x0000000F);
                p.pc = 0x80108888;
            }
            0x80108888 => {
                p.cycles += 13;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[3] = ((p.r[3] as i32) >> 4) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x00000024), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000001C0));
                                p.op_mult(p.r[2], p.r[18]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[20]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x000047C0));
                p.r[2] = p.lo;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x801088C0 } else { 0x801088BC };
            }
            0x801088BC => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x0000000F);
                p.pc = 0x801088C0;
            }
            0x801088C0 => {
                p.cycles += 7;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000008));
                p.r[2] = ((p.r[2] as i32) >> 4) as u32;
                p.r[2] = p.r[2].wrapping_add(0x0000001E);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[4].wrapping_add(0x00000028), p.r[3]);
                p.r[31] = 0x801088DC;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x80138888;
                return;
            }
            0x801088DC => {
                p.cycles += 8;
                p.r[16] = p.r[29].wrapping_add(0x00000038);
                p.r[16] = p.r[16].wrapping_add(p.r[19]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[2] = p.r[2] & 0x3F;
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFE0);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[31] = 0x801088FC;
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[3]);
                p.pc = 0x80138888;
                return;
            }
            0x801088FC => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[2] = p.r[2] & 0x3F;
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFE0);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[31] = 0x80108914;
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[3]);
                p.pc = 0x80138888;
                return;
            }
            0x80108914 => {
                p.cycles += 8;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[19] = p.r[19].wrapping_add(0x0000000C);
                p.r[2] = p.r[2] & 0x3F;
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFE0);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = if (p.r[18] as i32) < 15 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[3]);
                p.pc = if b_taken { 0x80108820 } else { 0x80108934 };
                if p.cycles >= p.next_event { return; }
            }
            0x80108934 => {
                p.cycles += 2;
                p.r[18] = 0u32.wrapping_add(0u32);
                p.r[19] = 0u32.wrapping_add(0u32);
                p.pc = 0x8010893C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010893c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010893C => {
                p.cycles += 20;
                p.r[5] = p.r[29].wrapping_add(0x00000038);
                p.r[5] = p.r[5].wrapping_add(p.r[19]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[23].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[23].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000001D8));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[23].wrapping_add(0x00000008));
                p.r[16] = p.r[22].wrapping_add(p.r[19]);
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[29].wrapping_add(0x00000028);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[31] = 0x8010898C;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.pc = 0x80153FE4;
                return;
            }
            0x8010898C => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                                let b_taken = (p.r[3] as i32) <= 0;
                p.pc = if b_taken { 0x80108A8C } else { 0x8010899C };
            }
            0x8010899C => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000001E8));
                                p.op_mult(p.r[2], p.r[8]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x801089C8 } else { 0x801089C4 };
            }
            0x801089C4 => {
                p.cycles += 1;
                p.on_break(0x801089C4);
                return;
            }
            0x801089C8 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x801089E0 } else { 0x801089D4 };
            }
            0x801089D4 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x801089E0 } else { 0x801089DC };
            }
            0x801089DC => {
                p.cycles += 1;
                p.on_break(0x801089DC);
                return;
            }
            0x801089E0 => {
                p.cycles += 12;
                p.r[5] = p.lo;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000001F0));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.op_mult(p.r[2], p.r[8]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x80108A14 } else { 0x80108A10 };
            }
            0x80108A10 => {
                p.cycles += 1;
                p.on_break(0x80108A10);
                return;
            }
            0x80108A14 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80108A2C } else { 0x80108A20 };
            }
            0x80108A20 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x80108A2C } else { 0x80108A28 };
            }
            0x80108A28 => {
                p.cycles += 1;
                p.on_break(0x80108A28);
                return;
            }
            0x80108A2C => {
                p.cycles += 9;
                p.r[4] = p.lo;
                p.r[6] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000001C8));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x000001CC));
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                let b_taken = (p.r[6] as i32) >= 0;
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[3]);
                p.pc = if b_taken { 0x80108A54 } else { 0x80108A50 };
            }
            0x80108A50 => {
                p.cycles += 1;
                p.r[6] = p.r[6].wrapping_add(0x00000003);
                p.pc = 0x80108A54;
            }
            0x80108A54 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[3] = ((p.r[6] as i32) >> 2) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000FA0);
                p.r[2] = if p.r[2] < 0x00001F41 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[3]);
                p.pc = if b_taken { 0x80108A70 } else { 0x80108A6C };
            }
            0x80108A6C => {
                p.cycles += 1;
                p.w32(p.r[16].wrapping_add(0x00000008), 0u32);
                p.pc = 0x80108A70;
            }
            0x80108A70 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(0x00000FA0);
                p.r[2] = if p.r[2] < 0x00001F41 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80108A8C } else { 0x80108A88 };
            }
            0x80108A88 => {
                p.cycles += 1;
                p.w32(p.r[16].wrapping_add(0x00000008), 0u32);
                p.pc = 0x80108A8C;
            }
            0x80108A8C => {
                p.cycles += 4;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[19] = p.r[19].wrapping_add(0x0000000C);
                p.pc = if b_taken { 0x8010893C } else { 0x80108A9C };
                if p.cycles >= p.next_event { return; }
            }
            0x80108A9C => {
                p.cycles += 2;
                p.r[31] = 0x80108AA4;
                p.pc = 0x80138888;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80108aa4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80108AA4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 512 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80108AC4 } else { 0x80108AB0 };
            }
            0x80108AB0 => {
                p.cycles += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000047C4));
                p.r[31] = 0x80108AC4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801124BC;
                return;
            }
            0x80108AC4 => {
                p.cycles += 2;
                p.r[31] = 0x80108ACC;
                p.pc = 0x80138888;
                return;
            }
            0x80108ACC => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 512 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80108AEC } else { 0x80108AD8 };
            }
            0x80108AD8 => {
                p.cycles += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000047C4));
                p.r[31] = 0x80108AEC;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111538;
                return;
            }
            0x80108AEC => {
                p.cycles += 12;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x000047B8)) as u32;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[4] = (p.r16(p.r[1].wrapping_add(0x000047BC)) as i16 as i32) as u32;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w16(p.r[1].wrapping_add(0x000047B8), p.r[2] as u16);
                let b_taken = (p.r[4] as i32) < 0;
                p.r[2] = 0u32 | 0x27;
                p.pc = if b_taken { 0x80108BA0 } else { 0x80108B1C };
            }
            0x80108B1C => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x000047B8)) as i16 as i32) as u32;
                                let b_taken = p.r[3] != p.r[2];
                p.r[5] = 0u32 | 0xA;
                p.pc = if b_taken { 0x80108B50 } else { 0x80108B34 };
            }
            0x80108B34 => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x000047B6)) as i16 as i32) as u32;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80108B50;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x800E5628;
                return;
            }
            0x80108B50 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[4] = (p.r16(p.r[1].wrapping_add(0x000047BC)) as i16 as i32) as u32;
                                let b_taken = (p.r[4] as i32) < 0;
                p.pc = if b_taken { 0x80108BA0 } else { 0x80108B68 };
            }
            0x80108B68 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x000047B8)) as i16 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[19] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x80108BA4 } else { 0x80108B80 };
            }
            0x80108B80 => {
                p.cycles += 8;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x000047B6)) as i16 as i32) as u32;
                p.r[5] = 0u32 | 0xA;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80108BA0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x800E5628;
                return;
            }
            0x80108BA0 => {
                p.cycles += 1;
                p.r[19] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80108BA4;
            }
            0x80108BA4 => {
                p.cycles += 2;
                p.r[18] = 0u32 | 0xC;
                p.r[16] = p.r[22].wrapping_add(0u32);
                p.pc = 0x80108BAC;
            }
            0x80108BAC => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000008));
                                let b_taken = (p.r[4] as i32) <= 0;
                p.r[2] = p.r[22].wrapping_add(p.r[18]);
                p.pc = if b_taken { 0x80108C90 } else { 0x80108BBC };
                if b_taken { return; }
            }
            0x80108BBC => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000008));
                                let b_taken = (p.r[3] as i32) <= 0;
                p.r[2] = if (p.r[4] as i32) < 4091 { 1 } else { 0 };
                p.pc = if b_taken { 0x80108C90 } else { 0x80108BCC };
                if b_taken { return; }
            }
            0x80108BCC => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[3] as i32) < 4091 { 1 } else { 0 };
                p.pc = if b_taken { 0x80108C90 } else { 0x80108BD4 };
                if b_taken { return; }
            }
            0x80108BD4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80108C90 } else { 0x80108BDC };
                if b_taken { return; }
            }
            0x80108BDC => {
                p.cycles += 7;
                p.r[5] = p.r32(p.r[21].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[21].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[21].wrapping_add(0x0000000C));
                p.r[2] = p.r[2].wrapping_add(0x00000040);
                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x80108C90 } else { 0x80108BF8 };
                if b_taken { return; }
            }
            0x80108BF8 => {
                p.cycles += 13;
                p.w8(p.r[5].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x40;
                p.w8(p.r[5].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = p.r32(p.r[21].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(0x00000040);
                p.w32(p.r[21].wrapping_add(0x00000008), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x000047BA)) as i16 as i32) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xFF;
                p.pc = if b_taken { 0x80108C40 } else { 0x80108C2C };
                if b_taken { return; }
            }
            0x80108C2C => {
                p.cycles += 5;
                p.w8(p.r[5].wrapping_add(0x00000004), p.r[2] as u8);
                p.r[2] = 0u32 | 0xC8;
                p.w8(p.r[5].wrapping_add(0x00000005), p.r[2] as u8);
                p.r[2] = 0u32 | 0x32;
                p.pc = 0x80108C54;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80108c40(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80108C40 => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0xAA;
                p.w8(p.r[5].wrapping_add(0x00000004), p.r[2] as u8);
                p.r[2] = 0u32 | 0xB4;
                p.w8(p.r[5].wrapping_add(0x00000005), p.r[2] as u8);
                p.r[2] = 0u32 | 0xFF;
                p.pc = 0x80108C54;
            }
            0x80108C54 => {
                p.cycles += 15;
                p.w8(p.r[5].wrapping_add(0x00000006), p.r[2] as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.w16(p.r[5].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r[22].wrapping_add(p.r[18]);
                p.w16(p.r[5].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                p.w16(p.r[5].wrapping_add(0x0000000C), p.r[2] as u16);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000001E0));
                p.w16(p.r[5].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[31] = 0x80108C90;
                p.pc = 0x80144BA0;
                return;
            }
            0x80108C90 => {
                p.cycles += 5;
                p.r[16] = p.r[16].wrapping_add(0x0000000C);
                p.r[2] = p.r[22].wrapping_add(0x000000B4);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = p.r[18].wrapping_add(0x0000000C);
                p.pc = if b_taken { 0x80108BAC } else { 0x80108CA4 };
                if b_taken { return; }
            }
            0x80108CA4 => {
                p.cycles += 6;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000001D0));
                p.r[17] = p.r[17].wrapping_add(0x00000014);
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[2] = if (p.r[8] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x000001D0), p.r[8]);
                p.pc = if b_taken { 0x80108578 } else { 0x80108CBC };
                if b_taken { return; }
            }
            0x80108CBC => {
                p.cycles += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000224));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000220));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000021C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000218));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000214));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000210));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000020C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000208));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000204));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000200));
                p.r[29] = p.r[29].wrapping_add(0x00000228);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80108CF0 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[31] = 0x80108D00;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = 0x80129AF8;
                return;
            }
            0x80108D00 => {
                p.cycles += 2;
                p.r[31] = 0x80108D08;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8011D5F4;
                return;
            }
            0x80108D08 => {
                p.cycles += 8;
                p.r[16] = p.r[16] << 2;
                p.r[3] = 0u32 | 0x50;
                p.r[3] = p.r[3].wrapping_sub(p.r[16]);
                p.r[3] = p.r[3] >> (p.r[2] & 31);
                p.r[6] = 0x80180000;
                p.r[6] = p.r[6].wrapping_add(0x000042D8);
                p.w32(p.r[28].wrapping_add(0x00000570), p.r[3]);
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = 0x80108D28;
            }
            0x80108D28 => {
                p.cycles += 17;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r[6].wrapping_add(0u32);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x000042C4), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000042C8), 0u32 as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x000042CC), 0u32);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x000042D0), 0u32);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x000042D4), 0u32);
                p.pc = 0x80108D6C;
            }
            0x80108D6C => {
                p.cycles += 5;
                p.w32(p.r[4].wrapping_add(0x00000000), 0u32);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80108D6C } else { 0x80108D80 };
                if p.cycles >= p.next_event { return; }
            }
            0x80108D80 => {
                p.cycles += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000028);
                p.r[2] = if (p.r[3] as i32) < 1200 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[6].wrapping_add(0x00000028);
                p.pc = if b_taken { 0x80108D28 } else { 0x80108D90 };
                if p.cycles >= p.next_event { return; }
            }
            0x80108D90 => {
                p.cycles += 2;
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[2] = 0u32 | 0x50;
                p.pc = 0x80108D98;
            }
            0x80108D98 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x000047B8), p.r[3] as u16);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFEC);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80108D98 } else { 0x80108DB0 };
                if p.cycles >= p.next_event { return; }
            }
            0x80108DB0 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x20;
                p.pc = 0x80108DB4;
            }
            0x80108DB4 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00004774), 0u32 as u16);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFE0);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80108DB4 } else { 0x80108DCC };
                if p.cycles >= p.next_event { return; }
            }
            0x80108DCC => {
                p.cycles += 4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x000048B4);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80108DDC;
            }
            0x80108DDC => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w16(p.r[1].wrapping_add(0x0000488C), 0u32 as u16);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80108E00 } else { 0x80108DF8 };
            }
            0x80108DF8 => {
                p.cycles += 2;
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.w32(p.r[3].wrapping_add(0x00000000), 0u32);
                p.pc = 0x80108E00;
            }
            0x80108E00 => {
                p.cycles += 5;
                p.r[3] = p.r[3].wrapping_add(0x00000030);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000030);
                p.pc = if b_taken { 0x80108DDC } else { 0x80108E14 };
                if p.cycles >= p.next_event { return; }
            }
            0x80108E14 => {
                p.cycles += 4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0x00004A80);
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = 0x80108E24;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80108e24(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80108E24 => {
                p.cycles += 13;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00004A78), 0u32 as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00004A7A), 0u32 as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00004A7C), 0u32);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80108E60 } else { 0x80108E58 };
            }
            0x80108E58 => {
                p.cycles += 2;
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.w32(p.r[4].wrapping_add(0x00000000), 0u32);
                p.pc = 0x80108E60;
            }
            0x80108E60 => {
                p.cycles += 5;
                p.r[4] = p.r[4].wrapping_add(0x0000000C);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x0000000C);
                p.pc = if b_taken { 0x80108E24 } else { 0x80108E74 };
                if p.cycles >= p.next_event { return; }
            }
            0x80108E74 => {
                p.cycles += 9;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00004DC0);
                p.r[2] = (p.r16(p.r[3].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00004DD4), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00004DE2), 0u32 as u16);
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x80108EC0 } else { 0x80108E98 };
            }
            0x80108E98 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000564));
                                let b_taken = p.r[2] == 0u32;
                p.w16(p.r[3].wrapping_add(0x00000000), 0u32 as u16);
                p.pc = if b_taken { 0x80108EAC } else { 0x80108EA8 };
            }
            0x80108EA8 => {
                p.cycles += 1;
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.pc = 0x80108EAC;
            }
            0x80108EAC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000568));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80108EC0 } else { 0x80108EBC };
            }
            0x80108EBC => {
                p.cycles += 1;
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.pc = 0x80108EC0;
            }
            0x80108EC0 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000011C));
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00004E14), 0u32 as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00004E16), 0u32 as u16);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80108F4C } else { 0x80108EDC };
            }
            0x80108EDC => {
                p.cycles += 2;
                p.r[4] = 0u32 | 0x1;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = 0x80108EE4;
            }
            0x80108EE4 => {
                p.cycles += 26;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00004818), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00004819), p.r[4] as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x0000481A), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x0000481F), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x0000481B), p.r[4] as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00004823), 0u32 as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000011C));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00004828), 0u32 as u16);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000012);
                p.pc = if b_taken { 0x80108EE4 } else { 0x80108F4C };
                if p.cycles >= p.next_event { return; }
            }
            0x80108F4C => {
                p.cycles += 2;
                p.r[31] = 0x80108F54;
                p.r[4] = 0u32 | 0x2E3;
                p.pc = 0x8011526C;
                return;
            }
            0x80108F54 => {
                p.cycles += 2;
                p.r[31] = 0x80108F5C;
                p.r[4] = 0u32.wrapping_add(0xFFFFFF8F);
                p.pc = 0x80115230;
                return;
            }
            0x80108F5C => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80108F70 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x1B0;
                p.pc = 0x80108F74;
            }
            0x80108F74 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000048B4), 0u32);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFD0);
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80108F74 } else { 0x80108F8C };
                if p.cycles >= p.next_event { return; }
            }
            0x80108F8C => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = 0x80108F90;
            }
            0x80108F90 => {
                p.cycles += 10;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00004A7C), 0u32);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00004A80), 0u32);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x0000000C);
                p.pc = if b_taken { 0x80108F90 } else { 0x80108FB8 };
                if p.cycles >= p.next_event { return; }
            }
            0x80108FB8 => {
                p.cycles += 8;
                p.r[2] = 0u32 | 0x2A0;
                p.w32(p.r[28].wrapping_add(0x00000564), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000568), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00004DD0), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00004E70), 0u32);
                p.w32(p.r[28].wrapping_add(0x0000056C), 0u32);
                p.pc = 0x80108FD8;
            }
            0x80108FD8 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x00004B1C), 0u32);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFE4);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80108FD8 } else { 0x80108FF0 };
                if !b_taken { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80108ff0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80108FF0 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00004AA8);
                p.pc = 0x80108FFC;
            }
            0x80108FFC => {
                p.cycles += 5;
                p.w32(p.r[3].wrapping_add(0x00000000), 0u32);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 23 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80108FFC } else { 0x80109010 };
                if p.cycles >= p.next_event { return; }
            }
            0x80109010 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00000F30);
                p.pc = 0x8010901C;
            }
            0x8010901C => {
                p.cycles += 5;
                p.w32(p.r[3].wrapping_add(0x00000000), 0u32);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8010901C } else { 0x80109030 };
                if p.cycles >= p.next_event { return; }
            }
            0x80109030 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80109038 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[4].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x8A4;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                let b_taken = p.r[5] == p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = if b_taken { 0x801090E4 } else { 0x8010905C };
                if b_taken { return; }
            }
            0x8010905C => {
                p.cycles += 3;
                p.r[2] = if (p.r[5] as i32) < 2213 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xF9;
                p.pc = if b_taken { 0x801090A4 } else { 0x80109068 };
            }
            0x80109068 => {
                p.cycles += 2;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 250 { 1 } else { 0 };
                p.pc = if b_taken { 0x801093F8 } else { 0x80109070 };
                if b_taken { return; }
            }
            0x80109070 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xA0;
                p.pc = if b_taken { 0x80109088 } else { 0x80109078 };
            }
            0x80109078 => {
                p.cycles += 2;
                let b_taken = p.r[5] == p.r[2];
                p.pc = if b_taken { 0x801092C0 } else { 0x80109080 };
                if b_taken { return; }
            }
            0x80109080 => {
                p.cycles += 2;
                p.pc = 0x80109420;
                return;
            }
            0x80109088 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x8A1;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = 0u32 | 0x8A2;
                p.pc = if b_taken { 0x80109138 } else { 0x80109094 };
                if b_taken { return; }
            }
            0x80109094 => {
                p.cycles += 2;
                let b_taken = p.r[5] == p.r[2];
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8010918C } else { 0x8010909C };
                if b_taken { return; }
            }
            0x8010909C => {
                p.cycles += 2;
                p.pc = 0x80109420;
                return;
            }
            0x801090A4 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x8A9;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 2218 { 1 } else { 0 };
                p.pc = if b_taken { 0x8010923C } else { 0x801090B0 };
                if b_taken { return; }
            }
            0x801090B0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x8A6;
                p.pc = if b_taken { 0x801090C8 } else { 0x801090B8 };
            }
            0x801090B8 => {
                p.cycles += 2;
                let b_taken = p.r[5] == p.r[2];
                p.pc = if b_taken { 0x80109230 } else { 0x801090C0 };
                if b_taken { return; }
            }
            0x801090C0 => {
                p.cycles += 2;
                p.pc = 0x80109420;
                return;
            }
            0x801090C8 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x913;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = 0u32 | 0x915;
                p.pc = if b_taken { 0x80109290 } else { 0x801090D4 };
                if b_taken { return; }
            }
            0x801090D4 => {
                p.cycles += 2;
                let b_taken = p.r[5] == p.r[2];
                p.pc = if b_taken { 0x801092F0 } else { 0x801090DC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801090dc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801090DC => {
                p.cycles += 2;
                p.pc = 0x80109420;
                return;
            }
            0x801090E4 => {
                p.cycles += 3;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x00004AA8);
                p.pc = 0x801090F0;
            }
            0x801090F0 => {
                p.cycles += 2;
                p.r[31] = 0x801090F8;
                p.pc = 0x8014952C;
                return;
            }
            0x801090F8 => {
                p.cycles += 4;
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[31] = 0x80109108;
                p.pc = 0x80149444;
                return;
            }
            0x80109108 => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.w32(p.r[2].wrapping_add(0x0000011C), p.r[18]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.r[2] = if (p.r[17] as i32) < 23 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80109420 } else { 0x80109130 };
                if b_taken { return; }
            }
            0x80109130 => {
                p.cycles += 2;
                p.pc = 0x801090F0;
                if p.cycles >= p.next_event { return; }
            }
            0x80109138 => {
                p.cycles += 3;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x00000F30);
                p.pc = 0x80109144;
            }
            0x80109144 => {
                p.cycles += 2;
                p.r[31] = 0x8010914C;
                p.pc = 0x8014952C;
                return;
            }
            0x8010914C => {
                p.cycles += 4;
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[31] = 0x8010915C;
                p.pc = 0x80149444;
                return;
            }
            0x8010915C => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.w32(p.r[2].wrapping_add(0x0000011C), p.r[18]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.r[2] = if (p.r[17] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80109420 } else { 0x80109184 };
                if b_taken { return; }
            }
            0x80109184 => {
                p.cycles += 2;
                p.pc = 0x80109144;
                if p.cycles >= p.next_event { return; }
            }
            0x8010918C => {
                p.cycles += 3;
                p.r[19] = 0u32 | 0x1;
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x00004860);
                p.pc = 0x80109198;
            }
            0x80109198 => {
                p.cycles += 2;
                p.r[31] = 0x801091A0;
                p.pc = 0x8014952C;
                return;
            }
            0x801091A0 => {
                p.cycles += 4;
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[31] = 0x801091B0;
                p.pc = 0x80149444;
                return;
            }
            0x801091B0 => {
                p.cycles += 30;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.w32(p.r[2].wrapping_add(0x0000011C), p.r[18]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[2] = 0u32 | 0x8A2;
                p.w32(p.r[3].wrapping_add(0x00000118), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[19]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.w32(p.r[2].wrapping_add(0x000000B4), p.r[19]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.w16(p.r[2].wrapping_add(0x000000B8), 0u32 as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.w16(p.r[2].wrapping_add(0x000000BA), 0u32 as u16);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x00000558), p.r[18]);
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.r[2] = 0u32 | 0x28;
                p.w16(p.r[3].wrapping_add(0x000000BC), p.r[2] as u16);
                p.r[2] = if (p.r[17] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80109420 } else { 0x80109228 };
                if b_taken { return; }
            }
            0x80109228 => {
                p.cycles += 2;
                p.pc = 0x80109198;
                if p.cycles >= p.next_event { return; }
            }
            0x80109230 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000554), p.r[18]);
                p.pc = 0x80109420;
                return;
            }
            0x8010923C => {
                p.cycles += 3;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x00004A68);
                p.pc = 0x80109248;
            }
            0x80109248 => {
                p.cycles += 2;
                p.r[31] = 0x80109250;
                p.pc = 0x8014952C;
                return;
            }
            0x80109250 => {
                p.cycles += 4;
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[31] = 0x80109260;
                p.pc = 0x80149444;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

