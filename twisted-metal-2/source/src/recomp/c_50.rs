// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8011DEDC {
        if v_pc >= 0x8011D350 && v_pc <= 0x8011D57C { f_8011d350(p); return; }
        if v_pc >= 0x8011D58C && v_pc <= 0x8011D6F4 { f_8011d58c(p); return; }
        if v_pc >= 0x8011D73C && v_pc <= 0x8011D8F4 { f_8011d73c(p); return; }
        if v_pc >= 0x8011D908 && v_pc <= 0x8011DA1C { f_8011d908(p); return; }
        if v_pc >= 0x8011DA28 && v_pc <= 0x8011DC08 { f_8011da28(p); return; }
        if v_pc >= 0x8011DC14 && v_pc <= 0x8011DCF0 { f_8011dc14(p); return; }
        if v_pc >= 0x8011DD04 && v_pc <= 0x8011DDF8 { f_8011dd04(p); return; }
        if v_pc >= 0x8011DDFC && v_pc <= 0x8011DED4 { f_8011ddfc(p); return; }
    } else {
        if v_pc >= 0x8011DEDC && v_pc <= 0x8011DF80 { f_8011dedc(p); return; }
        if v_pc >= 0x8011DF88 && v_pc <= 0x8011E094 { f_8011df88(p); return; }
        if v_pc >= 0x8011E0B0 && v_pc <= 0x8011E24C { f_8011e0b0(p); return; }
        if v_pc >= 0x8011E250 && v_pc <= 0x8011E3CC { f_8011e250(p); return; }
        if v_pc >= 0x8011E3EC && v_pc <= 0x8011E520 { f_8011e3ec(p); return; }
        if v_pc >= 0x8011E5E0 && v_pc <= 0x8011E860 { f_8011e5e0(p); return; }
        if v_pc >= 0x8011E87C && v_pc <= 0x8011EAE4 { f_8011e87c(p); return; }
        if v_pc >= 0x8011EB18 && v_pc <= 0x8011ECC4 { f_8011eb18(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_8011d350(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011D350 => {
                p.cycles += 7;
                p.r[10] = p.r[10].wrapping_add(0x00000004);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000614));
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[2] = if (p.r[8] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[9] = p.r[9].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8011D378 } else { 0x8011D36C };
            }
            0x8011D36C => {
                p.cycles += 3;
                p.r[2] = p.r[7] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011D2F8 } else { 0x8011D378 };
                if b_taken { return; }
            }
            0x8011D378 => {
                p.cycles += 4;
                p.r[2] = p.r[7].wrapping_add(0u32);
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011D388 => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[7] = p.r[5].wrapping_add(0u32);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00001024);
                p.r[4] = p.r[4] << 2;
                p.r[5] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011D428 } else { 0x8011D3B4 };
            }
            0x8011D3B4 => {
                p.cycles += 29;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000000));
                                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[2]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000004));
                                p.w32(p.r[3].wrapping_add(0x000000AC), p.r[2]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000008));
                                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[2] = p.r16(p.r[6].wrapping_add(0x00000000)) as u32;
                                p.w16(p.r[3].wrapping_add(0x000000A0), p.r[2] as u16);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[2] = p.r16(p.r[6].wrapping_add(0x00000002)) as u32;
                                p.w16(p.r[3].wrapping_add(0x000000A2), p.r[2] as u16);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[2] = p.r16(p.r[6].wrapping_add(0x00000004)) as u32;
                                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[4] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[4] = p.r[4].wrapping_add(0x000000A0);
                p.r[31] = 0x8011D428;
                p.r[5] = p.r[5].wrapping_add(0x00000080);
                p.pc = 0x801409D4;
                return;
            }
            0x8011D428 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011D438 => {
                p.cycles += 41;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00001024);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.w32(p.r[5].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                                p.w32(p.r[5].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000B0));
                                p.w32(p.r[5].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r16(p.r[2].wrapping_add(0x000000A0)) as u32;
                                p.w16(p.r[6].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r16(p.r[2].wrapping_add(0x000000A2)) as u32;
                                p.w16(p.r[6].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r16(p.r[2].wrapping_add(0x000000A4)) as u32;
                                p.w16(p.r[6].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[5] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[4] = p.r[2].wrapping_add(0x000000A0);
                p.r[31] = 0x8011D4DC;
                p.r[5] = p.r[5].wrapping_add(0x00000080);
                p.pc = 0x801409D4;
                return;
            }
            0x8011D4DC => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011D4EC => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00001024);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011D508 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x0000065C)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011D514 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x000005C8)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011D520 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011D528 => {
                p.cycles += 8;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005E4));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                let b_taken = p.r[3] == p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = if b_taken { 0x8011D578 } else { 0x8011D548 };
            }
            0x8011D548 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011D564 } else { 0x8011D554 };
            }
            0x8011D554 => {
                p.cycles += 2;
                let b_taken = p.r[3] == 0u32;
                p.r[18] = 0u32 | 0x4B;
                p.pc = if b_taken { 0x8011D57C } else { 0x8011D55C };
            }
            0x8011D55C => {
                p.cycles += 2;
                p.r[18] = 0u32 | 0x78;
                p.pc = 0x8011D57C;
            }
            0x8011D564 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[3] == p.r[2];
                p.r[18] = 0u32 | 0x8C;
                p.pc = if b_taken { 0x8011D57C } else { 0x8011D570 };
            }
            0x8011D570 => {
                p.cycles += 2;
                p.r[18] = 0u32 | 0x78;
                p.pc = 0x8011D57C;
            }
            0x8011D578 => {
                p.cycles += 1;
                p.r[18] = 0u32 | 0x78;
                p.pc = 0x8011D57C;
            }
            0x8011D57C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8011D5B4 } else { 0x8011D58C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011d58c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011D58C => {
                p.cycles += 2;
                p.r[17] = 0x80190000;
                p.r[17] = p.r[17].wrapping_add(0xFFFF9058);
                p.pc = 0x8011D594;
            }
            0x8011D594 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8011D5A0;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800FFECC;
                return;
            }
            0x8011D5A0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000854);
                p.pc = if b_taken { 0x8011D594 } else { 0x8011D5B4 };
                if p.cycles >= p.next_event { return; }
            }
            0x8011D5B4 => {
                p.cycles += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011D5D0 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x000005E4), p.r[4]);
                p.r[31] = 0x8011D5E4;
                p.pc = 0x8011D528;
                return;
            }
            0x8011D5E4 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011D5F4 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005E4));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011D600 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5] << 16;
                p.r[17] = ((p.r[17] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x8011D624;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x8011D624 => {
                p.cycles += 9;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00000FFC);
                p.r[17] = p.r[17] << 2;
                p.r[17] = p.r[17].wrapping_add(p.r[3]);
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.w32(p.r[17].wrapping_add(0x00000000), p.r[16]);
                p.r[31] = 0x8011D648;
                p.pc = 0x8011D6A4;
                return;
            }
            0x8011D648 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011D660 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x8011D67C;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x8011D67C => {
                p.cycles += 10;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000FFC);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011D6A4 => {
                p.cycles += 5;
                p.r[6] = 0u32 | 0xC;
                p.w8(p.r[4].wrapping_add(0x00000109), p.r[6] as u8);
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[5] == p.r[2];
                p.r[3] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8011D73C } else { 0x8011D6B8 };
                if b_taken { return; }
            }
            0x8011D6B8 => {
                p.cycles += 3;
                p.r[2] = if (p.r[5] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011D6D4 } else { 0x8011D6C4 };
            }
            0x8011D6C4 => {
                p.cycles += 2;
                let b_taken = p.r[5] == 0u32;
                p.pc = if b_taken { 0x8011D6F4 } else { 0x8011D6CC };
            }
            0x8011D6CC => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x5;
                p.pc = 0x8011D740;
                return;
            }
            0x8011D6D4 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[5] == p.r[2];
                p.r[3] = 0u32 | 0x2;
                p.pc = if b_taken { 0x8011D7B0 } else { 0x8011D6E0 };
                if b_taken { return; }
            }
            0x8011D6E0 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x3;
                let b_taken = p.r[5] == p.r[2];
                p.r[3] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8011D7F4 } else { 0x8011D6EC };
                if b_taken { return; }
            }
            0x8011D6EC => {
                p.cycles += 2;
                p.pc = 0x8011D73C;
                return;
            }
            0x8011D6F4 => {
                p.cycles += 18;
                p.r[2] = 0u32 | 0x5;
                p.w8(p.r[4].wrapping_add(0x000000E5), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x000000F8), p.r[2] as u8);
                p.r[2] = 0u32 | 0x6;
                p.w8(p.r[4].wrapping_add(0x000000FA), p.r[2] as u8);
                p.r[2] = 0u32 | 0x8;
                p.w8(p.r[4].wrapping_add(0x000000FC), p.r[2] as u8);
                p.r[2] = 0u32 | 0x7;
                p.w8(p.r[4].wrapping_add(0x000000FB), p.r[2] as u8);
                p.r[2] = 0u32 | 0x2;
                p.w8(p.r[4].wrapping_add(0x00000107), p.r[2] as u8);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[4].wrapping_add(0x00000108), p.r[2] as u8);
                p.r[2] = 0u32 | 0x4;
                p.w8(p.r[4].wrapping_add(0x000000FD), p.r[6] as u8);
                p.w8(p.r[4].wrapping_add(0x000000F9), p.r[2] as u8);
                p.r[2] = 0u32 | 0xA;
                p.pc = 0x8011D844;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011d73c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011D73C => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x5;
                p.pc = 0x8011D740;
            }
            0x8011D740 => {
                p.cycles += 28;
                p.w8(p.r[4].wrapping_add(0x000000E5), p.r[3] as u8);
                p.w8(p.r[4].wrapping_add(0x000000F8), p.r[2] as u8);
                p.r[2] = 0u32 | 0x6;
                p.w8(p.r[4].wrapping_add(0x000000FA), p.r[2] as u8);
                p.r[2] = 0u32 | 0x8;
                p.w8(p.r[4].wrapping_add(0x000000FC), p.r[2] as u8);
                p.r[2] = 0u32 | 0x7;
                p.w8(p.r[4].wrapping_add(0x000000FB), p.r[2] as u8);
                p.r[2] = 0u32 | 0x2;
                p.w8(p.r[4].wrapping_add(0x00000107), p.r[2] as u8);
                p.r[2] = 0u32 | 0xD;
                p.w8(p.r[4].wrapping_add(0x00000108), p.r[3] as u8);
                p.w8(p.r[4].wrapping_add(0x000000FD), p.r[2] as u8);
                p.r[2] = 0u32 | 0xB;
                p.w8(p.r[4].wrapping_add(0x000000FE), p.r[2] as u8);
                p.r[2] = 0u32 | 0xE;
                p.w8(p.r[4].wrapping_add(0x000000F9), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x000000FF), p.r[2] as u8);
                p.r[2] = 0u32 | 0x9;
                p.w8(p.r[4].wrapping_add(0x00000102), p.r[2] as u8);
                p.r[2] = 0u32 | 0x3;
                p.w8(p.r[4].wrapping_add(0x00000103), p.r[2] as u8);
                p.r[2] = 0u32 | 0x4;
                p.w8(p.r[4].wrapping_add(0x00000104), p.r[2] as u8);
                p.r[2] = 0u32 | 0xA;
                p.w8(p.r[4].wrapping_add(0x00000105), p.r[2] as u8);
                p.r[2] = 0u32 | 0xC;
                p.pc = 0x8011D844;
            }
            0x8011D7B0 => {
                p.cycles += 17;
                p.r[2] = 0u32 | 0x5;
                p.w8(p.r[4].wrapping_add(0x000000E5), p.r[3] as u8);
                p.w8(p.r[4].wrapping_add(0x000000F8), p.r[2] as u8);
                p.r[2] = 0u32 | 0x6;
                p.w8(p.r[4].wrapping_add(0x000000FA), p.r[2] as u8);
                p.r[2] = 0u32 | 0x8;
                p.w8(p.r[4].wrapping_add(0x000000FC), p.r[2] as u8);
                p.r[2] = 0u32 | 0x7;
                p.w8(p.r[4].wrapping_add(0x000000FB), p.r[2] as u8);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[4].wrapping_add(0x00000107), p.r[3] as u8);
                p.w8(p.r[4].wrapping_add(0x00000108), p.r[2] as u8);
                p.r[2] = 0u32 | 0x4;
                p.w8(p.r[4].wrapping_add(0x000000FD), p.r[6] as u8);
                p.w8(p.r[4].wrapping_add(0x000000F9), p.r[2] as u8);
                p.r[2] = 0u32 | 0xA;
                p.pc = 0x8011D844;
            }
            0x8011D7F4 => {
                p.cycles += 20;
                p.r[2] = 0u32 | 0x3;
                p.w8(p.r[4].wrapping_add(0x000000E5), p.r[2] as u8);
                p.r[2] = 0u32 | 0x5;
                p.w8(p.r[4].wrapping_add(0x000000F8), p.r[2] as u8);
                p.r[2] = 0u32 | 0x6;
                p.w8(p.r[4].wrapping_add(0x000000FA), p.r[2] as u8);
                p.r[2] = 0u32 | 0x8;
                p.w8(p.r[4].wrapping_add(0x000000FC), p.r[2] as u8);
                p.r[2] = 0u32 | 0x7;
                p.w8(p.r[4].wrapping_add(0x000000FB), p.r[2] as u8);
                p.r[2] = 0u32 | 0x2;
                p.w8(p.r[4].wrapping_add(0x00000107), p.r[2] as u8);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[4].wrapping_add(0x00000108), p.r[2] as u8);
                p.r[2] = 0u32 | 0xA;
                p.w8(p.r[4].wrapping_add(0x000000FD), p.r[2] as u8);
                p.r[2] = 0u32 | 0x9;
                p.w8(p.r[4].wrapping_add(0x000000F9), p.r[2] as u8);
                p.r[2] = 0u32 | 0x4;
                p.w8(p.r[4].wrapping_add(0x000000FF), 0u32 as u8);
                p.pc = 0x8011D844;
            }
            0x8011D844 => {
                p.cycles += 4;
                p.w8(p.r[4].wrapping_add(0x00000100), p.r[2] as u8);
                p.w8(p.r[4].wrapping_add(0x00000101), p.r[2] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011D854 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x70;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = if (p.r[4] as i32) < 113 { 1 } else { 0 };
                p.pc = if b_taken { 0x8011D8B0 } else { 0x8011D860 };
            }
            0x8011D860 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011D880 } else { 0x8011D868 };
            }
            0x8011D868 => {
                p.cycles += 2;
                let b_taken = p.r[4] == 0u32;
                p.r[2] = 0u32 | 0x30;
                p.pc = if b_taken { 0x8011D8B0 } else { 0x8011D870 };
            }
            0x8011D870 => {
                p.cycles += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8011D8B4 } else { 0x8011D878 };
            }
            0x8011D878 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011D8B4;
            }
            0x8011D880 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xB0;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = if (p.r[4] as i32) < 177 { 1 } else { 0 };
                p.pc = if b_taken { 0x8011D8B0 } else { 0x8011D88C };
            }
            0x8011D88C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xA0;
                p.pc = if b_taken { 0x8011D8A4 } else { 0x8011D894 };
            }
            0x8011D894 => {
                p.cycles += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8011D8B4 } else { 0x8011D89C };
            }
            0x8011D89C => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011D8B4;
            }
            0x8011D8A4 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xC0;
                let b_taken = p.r[4] != p.r[2];
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8011D8B4 } else { 0x8011D8B0 };
            }
            0x8011D8B0 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x8011D8B4;
            }
            0x8011D8B4 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011D8BC => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000FF4);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011D8D8 => {
                p.cycles += 7;
                p.r[2] = 0x80190000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFD650);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011D8F4 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000614));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.r[6] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8011D93C } else { 0x8011D908 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011d908(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011D908 => {
                p.cycles += 3;
                p.r[7] = p.r[2].wrapping_add(0u32);
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0x00007A98);
                p.pc = 0x8011D914;
            }
            0x8011D914 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                                let b_taken = p.r[2] != p.r[4];
                p.pc = if b_taken { 0x8011D92C } else { 0x8011D924 };
            }
            0x8011D924 => {
                p.cycles += 2;
                p.r[6] = p.r[3].wrapping_add(0u32);
                p.pc = 0x8011D93C;
            }
            0x8011D92C => {
                p.cycles += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8011D914 } else { 0x8011D93C };
                if p.cycles >= p.next_event { return; }
            }
            0x8011D93C => {
                p.cycles += 4;
                p.r[2] = p.r[6].wrapping_add(0u32);
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011D94C => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005E4));
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 2 { 1 } else { 0 };
                p.pc = if b_taken { 0x8011D978 } else { 0x8011D95C };
            }
            0x8011D95C => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x4B;
                p.pc = if b_taken { 0x8011D984 } else { 0x8011D964 };
            }
            0x8011D964 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32 | 0x4B;
                p.pc = if b_taken { 0x8011D980 } else { 0x8011D970 };
            }
            0x8011D970 => {
                p.cycles += 2;
                p.pc = 0x8011D984;
            }
            0x8011D978 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x78;
                p.pc = 0x8011D984;
            }
            0x8011D980 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x8C;
                p.pc = 0x8011D984;
            }
            0x8011D984 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011D98C => {
                p.cycles += 5;
                p.r[5] = p.r[5] & 0xFF;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFF8B38);
                let b_taken = p.r[5] == 0u32;
                p.r[2] = p.r[4] << 2;
                p.pc = if b_taken { 0x8011D9A8 } else { 0x8011D9A0 };
            }
            0x8011D9A0 => {
                p.cycles += 2;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00000FEC);
                p.pc = 0x8011D9A8;
            }
            0x8011D9A8 => {
                p.cycles += 5;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[6] = p.r32(p.r[2].wrapping_add(0x00000000));
                                let b_taken = p.r[6] == 0u32;
                p.pc = if b_taken { 0x8011DA14 } else { 0x8011D9BC };
            }
            0x8011D9BC => {
                p.cycles += 7;
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000011C));
                                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x1;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8011DA14 } else { 0x8011D9D8 };
            }
            0x8011D9D8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000014)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 7;
                p.pc = if b_taken { 0x8011DA14 } else { 0x8011D9E8 };
            }
            0x8011D9E8 => {
                p.cycles += 11;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = p.r8(p.r[5].wrapping_add(0x00000014)) as u32;
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00007C6E), p.r[3] as u16);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x0000011C));
                                p.w8(p.r[2].wrapping_add(0x00000014), 0u32 as u8);
                p.pc = 0x8011DA14;
            }
            0x8011DA14 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011DA1C => {
                p.cycles += 3;
                p.r[5] = p.r[5] & 0xFF;
                let b_taken = p.r[5] == 0u32;
                p.r[2] = p.r[4] << 2;
                p.pc = if b_taken { 0x8011DA60 } else { 0x8011DA28 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011da28(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011DA28 => {
                p.cycles += 14;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00000FEC);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[2] = p.r[4] << 7;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = (p.r16(p.r[1].wrapping_add(0x00007C6E)) as i16 as i32) as u32;
                p.pc = 0x8011DA98;
            }
            0x8011DA60 => {
                p.cycles += 14;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFF8B38);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[2] = p.r[4] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = (p.r16(p.r[1].wrapping_add(0xFFFF906A)) as i16 as i32) as u32;
                p.pc = 0x8011DA98;
            }
            0x8011DA98 => {
                p.cycles += 3;
                                let b_taken = p.r[4] == 0u32;
                p.pc = if b_taken { 0x8011DACC } else { 0x8011DAA4 };
            }
            0x8011DAA4 => {
                p.cycles += 2;
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x8011DACC } else { 0x8011DAAC };
            }
            0x8011DAAC => {
                p.cycles += 7;
                p.r[5] = p.r32(p.r[3].wrapping_add(0x0000011C));
                                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x1;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8011DACC } else { 0x8011DAC8 };
            }
            0x8011DAC8 => {
                p.cycles += 1;
                p.w8(p.r[5].wrapping_add(0x00000014), p.r[4] as u8);
                p.pc = 0x8011DACC;
            }
            0x8011DACC => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011DAD4 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005D4));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011DAE0 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005D8));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011DAEC => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x000005D0)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011DAF8 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x1;
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0x00007B10);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x000005D0), p.r[2]);
                p.r[31] = 0x8011DB18;
                p.r[5] = 0u32 | 0x7;
                p.pc = 0x800E7380;
                return;
            }
            0x8011DB18 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000005D8));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x000005D8), p.r[2]);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8011DB38 } else { 0x8011DB34 };
            }
            0x8011DB34 => {
                p.cycles += 1;
                p.w32(p.r[28].wrapping_add(0x000005D8), 0u32);
                p.pc = 0x8011DB38;
            }
            0x8011DB38 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011DB48 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0x00007B10);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x000005D0), 0u32);
                p.r[31] = 0x8011DB64;
                p.r[5] = 0u32 | 0x2;
                p.pc = 0x800E7380;
                return;
            }
            0x8011DB64 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011DB74 => {
                p.cycles += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFA8);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[30]);
                p.r[30] = p.r[6].wrapping_add(0u32);
                p.r[2] = p.r[30] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[18]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[17]);
                p.pc = if b_taken { 0x8011DBE0 } else { 0x8011DBB0 };
            }
            0x8011DBB0 => {
                p.cycles += 12;
                p.r[17] = p.r32(p.r[16].wrapping_add(0x00000090));
                p.r[8] = p.r32(p.r[16].wrapping_add(0x0000008C));
                p.r[18] = p.r[16].wrapping_add(0x0000009C);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[8]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[22] = p.r[16].wrapping_add(0x000006DC);
                p.r[23] = p.r[16].wrapping_add(0x000000D0);
                p.r[8] = p.r[16].wrapping_add(0x0000014C);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[8]);
                p.r[8] = p.r[16].wrapping_add(0x00000234);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[8]);
                p.pc = 0x8011DC08;
            }
            0x8011DBE0 => {
                p.cycles += 10;
                p.r[18] = p.r[16].wrapping_add(0x0000006C);
                p.r[8] = p.r[16].wrapping_add(0x000004FC);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[8]);
                p.r[17] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[22] = p.r[16].wrapping_add(0x0000071C);
                p.r[8] = p.r[16].wrapping_add(0x000000D8);
                p.r[23] = p.r[16].wrapping_add(0x00000044);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000028), 0u32);
                p.pc = 0x8011DC08;
            }
            0x8011DC08 => {
                p.cycles += 3;
                p.r[2] = p.r[2] << 16;
                p.r[31] = 0x8011DC14;
                p.r[19] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x800D1C18;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011dc14(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011DC14 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[22].wrapping_add(0x00000020);
                p.pc = if b_taken { 0x8011DC2C } else { 0x8011DC1C };
            }
            0x8011DC1C => {
                p.cycles += 2;
                p.r[31] = 0x8011DC24;
                p.r[4] = p.r[22].wrapping_add(0x00000020);
                p.pc = 0x800D3550;
                return;
            }
            0x8011DC24 => {
                p.cycles += 2;
                p.pc = 0x8011DC34;
            }
            0x8011DC2C => {
                p.cycles += 2;
                p.r[31] = 0x8011DC34;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x8011DC34 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000005F0));
                p.r[2] = 0u32 | 0x4;
                let b_taken = p.r[3] != p.r[2];
                p.r[21] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8011DC4C } else { 0x8011DC44 };
            }
            0x8011DC44 => {
                p.cycles += 2;
                p.r[20] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011DC60;
            }
            0x8011DC4C => {
                p.cycles += 2;
                p.r[31] = 0x8011DC54;
                p.pc = 0x800D3590;
                return;
            }
            0x8011DC54 => {
                p.cycles += 2;
                p.r[31] = 0x8011DC5C;
                p.r[21] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x8011DC5C => {
                p.cycles += 1;
                p.r[20] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8011DC60;
            }
            0x8011DC60 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011DCB0 } else { 0x8011DC70 };
            }
            0x8011DC70 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000022)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8011DCB0 } else { 0x8011DC80 };
            }
            0x8011DC80 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000021)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8011DCB0 } else { 0x8011DC90 };
            }
            0x8011DC90 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8011DCB0 } else { 0x8011DCA0 };
            }
            0x8011DCA0 => {
                p.cycles += 4;
                p.r[5] = p.r[21].wrapping_add(0u32);
                p.r[6] = p.r[20].wrapping_add(0u32);
                p.r[31] = 0x8011DCB0;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x8011DCB0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000013)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x7;
                p.pc = if b_taken { 0x8011DCD4 } else { 0x8011DCC0 };
            }
            0x8011DCC0 => {
                p.cycles += 4;
                p.r[5] = p.r[21].wrapping_add(0u32);
                p.r[6] = p.r[20].wrapping_add(0u32);
                p.r[31] = 0x8011DCD0;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x8011DCD0 => {
                p.cycles += 1;
                p.w8(p.r[18].wrapping_add(0x00000013), 0u32 as u8);
                p.pc = 0x8011DCD4;
            }
            0x8011DCD4 => {
                p.cycles += 3;
                p.r[2] = p.r[30] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011DDB8 } else { 0x8011DCE0 };
                if b_taken { return; }
            }
            0x8011DCE0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000000E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x15;
                p.pc = if b_taken { 0x8011DD0C } else { 0x8011DCF0 };
                if b_taken { return; }
            }
            0x8011DCF0 => {
                p.cycles += 5;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[19]);
                p.r[5] = p.r[21].wrapping_add(0u32);
                p.r[6] = p.r[20].wrapping_add(0u32);
                p.r[31] = 0x8011DD04;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3398;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011dd04(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011DD04 => {
                p.cycles += 2;
                p.pc = 0x8011DD14;
            }
            0x8011DD0C => {
                p.cycles += 2;
                p.r[31] = 0x8011DD14;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x800D3490;
                return;
            }
            0x8011DD14 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000001A)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8011DD34 } else { 0x8011DD24 };
            }
            0x8011DD24 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000022)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011DD6C } else { 0x8011DD34 };
            }
            0x8011DD34 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000000E)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x20;
                p.pc = if b_taken { 0x8011DD6C } else { 0x8011DD44 };
            }
            0x8011DD44 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[5] = p.r[21].wrapping_add(0u32);
                p.r[6] = p.r[20].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x63;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[31] = 0x8011DD64;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x800D3244;
                return;
            }
            0x8011DD64 => {
                p.cycles += 2;
                p.pc = 0x8011DDB8;
            }
            0x8011DD6C => {
                p.cycles += 2;
                let b_taken = p.r[19] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8011DD94 } else { 0x8011DD74 };
            }
            0x8011DD74 => {
                p.cycles += 2;
                p.r[31] = 0x8011DD7C;
                p.pc = 0x800D386C;
                return;
            }
            0x8011DD7C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x20;
                p.pc = if b_taken { 0x8011DD90 } else { 0x8011DD88 };
            }
            0x8011DD88 => {
                p.cycles += 2;
                p.r[31] = 0x8011DD90;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800D328C;
                return;
            }
            0x8011DD90 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x8011DD94;
            }
            0x8011DD94 => {
                p.cycles += 2;
                let b_taken = p.r[19] != p.r[2];
                p.pc = if b_taken { 0x8011DDB8 } else { 0x8011DD9C };
            }
            0x8011DD9C => {
                p.cycles += 2;
                p.r[31] = 0x8011DDA4;
                p.pc = 0x800D3878;
                return;
            }
            0x8011DDA4 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x20;
                p.pc = if b_taken { 0x8011DDB8 } else { 0x8011DDB0 };
            }
            0x8011DDB0 => {
                p.cycles += 2;
                p.r[31] = 0x8011DDB8;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x800D328C;
                return;
            }
            0x8011DDB8 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[22].wrapping_add(0x0000000A)) as u32;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8011DDD4 } else { 0x8011DDD0 };
            }
            0x8011DDD0 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8011DDD4;
            }
            0x8011DDD4 => {
                p.cycles += 9;
                p.r[4] = p.r[2] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[8].wrapping_add(0x000000B8));
                p.r[4] = p.r[4] << 3;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] << 2;
                p.op_div(p.r[4], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x8011DDFC } else { 0x8011DDF8 };
                if b_taken { return; }
            }
            0x8011DDF8 => {
                p.cycles += 1;
                p.on_break(0x8011DDF8);
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011ddfc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011DDFC => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8011DE14 } else { 0x8011DE08 };
            }
            0x8011DE08 => {
                p.cycles += 2;
                let b_taken = p.r[4] != p.r[1];
                p.pc = if b_taken { 0x8011DE14 } else { 0x8011DE10 };
            }
            0x8011DE10 => {
                p.cycles += 1;
                p.on_break(0x8011DE10);
                return;
            }
            0x8011DE14 => {
                p.cycles += 12;
                p.r[4] = p.lo;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[6] = p.r16(p.r[22].wrapping_add(0x0000000A)) as u32;
                p.r[7] = p.r8(p.r[23].wrapping_add(0x0000000D)) as u32;
                p.r[2] = p.r8(p.r[23].wrapping_add(0x0000000E)) as u32;
                p.r[16] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r8(p.r[23].wrapping_add(0x00000012)) as u32;
                p.r[6] = p.r[6] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.r[31] = 0x8011DE44;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x800D31A4;
                return;
            }
            0x8011DE44 => {
                p.cycles += 4;
                p.r[7] = p.r[2].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x70;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = if (p.r[17] as i32) < 113 { 1 } else { 0 };
                p.pc = if b_taken { 0x8011DF78 } else { 0x8011DE54 };
                if b_taken { return; }
            }
            0x8011DE54 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x30;
                p.pc = if b_taken { 0x8011DEC8 } else { 0x8011DE5C };
            }
            0x8011DE5C => {
                p.cycles += 2;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = if (p.r[17] as i32) < 49 { 1 } else { 0 };
                p.pc = if b_taken { 0x8011DF58 } else { 0x8011DE64 };
                if b_taken { return; }
            }
            0x8011DE64 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x10;
                p.pc = if b_taken { 0x8011DE90 } else { 0x8011DE6C };
            }
            0x8011DE6C => {
                p.cycles += 2;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = if (p.r[17] as i32) < 17 { 1 } else { 0 };
                p.pc = if b_taken { 0x8011DF48 } else { 0x8011DE74 };
                if b_taken { return; }
            }
            0x8011DE74 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8011DFB8 } else { 0x8011DE7C };
                if b_taken { return; }
            }
            0x8011DE7C => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x20;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8011DF50 } else { 0x8011DE88 };
                if b_taken { return; }
            }
            0x8011DE88 => {
                p.cycles += 2;
                p.pc = 0x8011DFB8;
                return;
            }
            0x8011DE90 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x50;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = if (p.r[17] as i32) < 81 { 1 } else { 0 };
                p.pc = if b_taken { 0x8011DF68 } else { 0x8011DE9C };
                if b_taken { return; }
            }
            0x8011DE9C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x40;
                p.pc = if b_taken { 0x8011DEB4 } else { 0x8011DEA4 };
            }
            0x8011DEA4 => {
                p.cycles += 2;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8011DF60 } else { 0x8011DEAC };
                if b_taken { return; }
            }
            0x8011DEAC => {
                p.cycles += 2;
                p.pc = 0x8011DFB8;
                return;
            }
            0x8011DEB4 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x60;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8011DF70 } else { 0x8011DEC0 };
                if b_taken { return; }
            }
            0x8011DEC0 => {
                p.cycles += 2;
                p.pc = 0x8011DFB8;
                return;
            }
            0x8011DEC8 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xB0;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = if (p.r[17] as i32) < 177 { 1 } else { 0 };
                p.pc = if b_taken { 0x8011DF98 } else { 0x8011DED4 };
                if b_taken { return; }
            }
            0x8011DED4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x90;
                p.pc = if b_taken { 0x8011DF10 } else { 0x8011DEDC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011dedc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011DEDC => {
                p.cycles += 2;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = if (p.r[17] as i32) < 145 { 1 } else { 0 };
                p.pc = if b_taken { 0x8011DF88 } else { 0x8011DEE4 };
                if b_taken { return; }
            }
            0x8011DEE4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x80;
                p.pc = if b_taken { 0x8011DEFC } else { 0x8011DEEC };
            }
            0x8011DEEC => {
                p.cycles += 2;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8011DF80 } else { 0x8011DEF4 };
            }
            0x8011DEF4 => {
                p.cycles += 2;
                p.pc = 0x8011DFB8;
                return;
            }
            0x8011DEFC => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xA0;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8011DF90 } else { 0x8011DF08 };
                if b_taken { return; }
            }
            0x8011DF08 => {
                p.cycles += 2;
                p.pc = 0x8011DFB8;
                return;
            }
            0x8011DF10 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xD0;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = if (p.r[17] as i32) < 209 { 1 } else { 0 };
                p.pc = if b_taken { 0x8011DFA8 } else { 0x8011DF1C };
                if b_taken { return; }
            }
            0x8011DF1C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xC0;
                p.pc = if b_taken { 0x8011DF34 } else { 0x8011DF24 };
            }
            0x8011DF24 => {
                p.cycles += 2;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8011DFA0 } else { 0x8011DF2C };
                if b_taken { return; }
            }
            0x8011DF2C => {
                p.cycles += 2;
                p.pc = 0x8011DFB8;
                return;
            }
            0x8011DF34 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xE0;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8011DFB0 } else { 0x8011DF40 };
                if b_taken { return; }
            }
            0x8011DF40 => {
                p.cycles += 2;
                p.pc = 0x8011DFB8;
                return;
            }
            0x8011DF48 => {
                p.cycles += 2;
                p.r[16] = 0u32 | 0x3C;
                p.pc = 0x8011DFB4;
                return;
            }
            0x8011DF50 => {
                p.cycles += 2;
                p.r[16] = 0u32 | 0x24;
                p.pc = 0x8011DFB4;
                return;
            }
            0x8011DF58 => {
                p.cycles += 2;
                p.r[16] = 0u32 | 0x26;
                p.pc = 0x8011DFB4;
                return;
            }
            0x8011DF60 => {
                p.cycles += 2;
                p.r[16] = 0u32 | 0x28;
                p.pc = 0x8011DFB4;
                return;
            }
            0x8011DF68 => {
                p.cycles += 2;
                p.r[16] = 0u32 | 0x2A;
                p.pc = 0x8011DFB4;
                return;
            }
            0x8011DF70 => {
                p.cycles += 2;
                p.r[16] = 0u32 | 0x2C;
                p.pc = 0x8011DFB4;
                return;
            }
            0x8011DF78 => {
                p.cycles += 2;
                p.r[16] = 0u32 | 0x2E;
                p.pc = 0x8011DFB4;
                return;
            }
            0x8011DF80 => {
                p.cycles += 2;
                p.r[16] = 0u32 | 0x30;
                p.pc = 0x8011DFB4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011df88(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011DF88 => {
                p.cycles += 2;
                p.r[16] = 0u32 | 0x32;
                p.pc = 0x8011DFB4;
            }
            0x8011DF90 => {
                p.cycles += 2;
                p.r[16] = 0u32 | 0x34;
                p.pc = 0x8011DFB4;
            }
            0x8011DF98 => {
                p.cycles += 2;
                p.r[16] = 0u32 | 0x36;
                p.pc = 0x8011DFB4;
            }
            0x8011DFA0 => {
                p.cycles += 2;
                p.r[16] = 0u32 | 0x38;
                p.pc = 0x8011DFB4;
            }
            0x8011DFA8 => {
                p.cycles += 2;
                p.r[16] = 0u32 | 0x3A;
                p.pc = 0x8011DFB4;
            }
            0x8011DFB0 => {
                p.cycles += 1;
                p.r[16] = 0u32 | 0x41;
                p.pc = 0x8011DFB4;
            }
            0x8011DFB4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8011DFB8;
            }
            0x8011DFB8 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.pc = if b_taken { 0x8011E000 } else { 0x8011DFC0 };
            }
            0x8011DFC0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x8011DFE4 } else { 0x8011DFD0 };
            }
            0x8011DFD0 => {
                p.cycles += 3;
                p.r[5] = p.r[21].wrapping_add(0u32);
                p.r[31] = 0x8011DFDC;
                p.r[6] = p.r[20].wrapping_add(0u32);
                p.pc = 0x800D3334;
                return;
            }
            0x8011DFDC => {
                p.cycles += 2;
                p.pc = 0x8011E000;
            }
            0x8011DFE4 => {
                p.cycles += 2;
                p.r[31] = 0x8011DFEC;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800D3638;
                return;
            }
            0x8011DFEC => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011E000 } else { 0x8011DFF8 };
            }
            0x8011DFF8 => {
                p.cycles += 2;
                p.r[31] = 0x8011E000;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800D3464;
                return;
            }
            0x8011E000 => {
                p.cycles += 6;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r16(p.r[8].wrapping_add(0x0000000E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8011E044 } else { 0x8011E018 };
            }
            0x8011E018 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8011E044 } else { 0x8011E028 };
            }
            0x8011E028 => {
                p.cycles += 7;
                p.r[7] = p.r16(p.r[8].wrapping_add(0x0000000E)) as u32;
                p.r[4] = 0u32 | 0x3;
                p.r[5] = p.r[21].wrapping_add(0u32);
                p.r[6] = p.r[20].wrapping_add(0u32);
                p.r[7] = p.r[7] << 16;
                p.r[31] = 0x8011E044;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.pc = 0x800D3334;
                return;
            }
            0x8011E044 => {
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
            0x8011E078 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000FE0);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011E094 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000FD8);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011e0b0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011E0B0 => {
                p.cycles += 11;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000FD8);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011E0DC => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000FD8);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[5]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011E0F8 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000FE0);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[5]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011E114 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x8011E124;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x8011D07C;
                return;
            }
            0x8011E124 => {
                p.cycles += 11;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[6] = p.r8(p.r[1].wrapping_add(0x00000FA0)) as u32;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000090));
                p.r[31] = 0x8011E150;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800FD550;
                return;
            }
            0x8011E150 => {
                p.cycles += 7;
                p.r[2] = 0u32 | 0x4;
                p.w8(p.r[16].wrapping_add(0x00000151), p.r[2] as u8);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011E16C => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.r[4] = 0u32.wrapping_add(0u32);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8011E1B4 } else { 0x8011E180 };
            }
            0x8011E180 => {
                p.cycles += 2;
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011E188;
            }
            0x8011E188 => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF90FC));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x8011E1A4 } else { 0x8011E1A0 };
            }
            0x8011E1A0 => {
                p.cycles += 1;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.pc = 0x8011E1A4;
            }
            0x8011E1A4 => {
                p.cycles += 4;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < (p.r[6] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000854);
                p.pc = if b_taken { 0x8011E188 } else { 0x8011E1B4 };
                if p.cycles >= p.next_event { return; }
            }
            0x8011E1B4 => {
                p.cycles += 4;
                p.r[2] = p.r[5].wrapping_add(0u32);
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011E1C4 => {
                p.cycles += 3;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.r[5] = 0x80160000;
                p.r[5] = p.r[5].wrapping_add(0x00002F28);
                p.pc = 0x8011E1D0;
            }
            0x8011E1D0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                                let b_taken = p.r[4] == p.r[2];
                p.pc = if b_taken { 0x8011E1F0 } else { 0x8011E1E0 };
            }
            0x8011E1E0 => {
                p.cycles += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 14 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8011E1D0 } else { 0x8011E1F0 };
                if p.cycles >= p.next_event { return; }
            }
            0x8011E1F0 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x8011E1F8 => {
                p.cycles += 7;
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x00002F28);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011E214 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x000005DC)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011E220 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000640));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF88);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[17]);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[18]);
                let b_taken = (p.r[2] as i32) <= 0;
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[16]);
                p.pc = if b_taken { 0x8011E284 } else { 0x8011E24C };
                if b_taken { return; }
            }
            0x8011E24C => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011E250;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011e250(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011E250 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x5;
                p.r[3] = p.r[4].wrapping_add(0x000000B4);
                p.pc = 0x8011E258;
            }
            0x8011E258 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00007FB8), 0u32 as u8);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFDC);
                p.pc = if b_taken { 0x8011E258 } else { 0x8011E270 };
                if p.cycles >= p.next_event { return; }
            }
            0x8011E270 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000640));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000814);
                p.pc = if b_taken { 0x8011E250 } else { 0x8011E284 };
                if p.cycles >= p.next_event { return; }
            }
            0x8011E284 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8011E2CC } else { 0x8011E294 };
            }
            0x8011E294 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011E298;
            }
            0x8011E298 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x5;
                p.r[3] = p.r[4].wrapping_add(0x000000B4);
                p.pc = 0x8011E2A0;
            }
            0x8011E2A0 => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0xFFFF8EA8), 0u32 as u8);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFDC);
                p.pc = if b_taken { 0x8011E2A0 } else { 0x8011E2B8 };
                if p.cycles >= p.next_event { return; }
            }
            0x8011E2B8 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000854);
                p.pc = if b_taken { 0x8011E298 } else { 0x8011E2CC };
                if p.cycles >= p.next_event { return; }
            }
            0x8011E2CC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000640));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8011E35C } else { 0x8011E2DC };
            }
            0x8011E2DC => {
                p.cycles += 7;
                p.r[21] = 0x80180000;
                p.r[21] = p.r[21].wrapping_add(0x00007D44);
                p.r[20] = p.r[21].wrapping_add(0xFFFFFDCC);
                p.r[19] = 0x80180000;
                p.r[19] = p.r[19].wrapping_add(0x00000FEC);
                p.r[18] = p.r[21].wrapping_add(0u32);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011E2F8;
            }
            0x8011E2F8 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00007CFC));
                                let b_taken = p.r[2] == 0u32;
                p.r[7] = p.r[21].wrapping_add(0x000004A8);
                p.pc = if b_taken { 0x8011E33C } else { 0x8011E310 };
            }
            0x8011E310 => {
                p.cycles += 8;
                p.r[7] = p.r[16].wrapping_add(p.r[7]);
                p.r[2] = p.r[7].wrapping_add(0x000000B0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[5] = p.r[18].wrapping_add(0x00000018);
                p.r[6] = 0u32 | 0x1;
                p.r[31] = 0x8011E330;
                p.r[7] = p.r[7].wrapping_add(0x000000C8);
                p.pc = 0x8014E66C;
                return;
            }
            0x8011E330 => {
                p.cycles += 3;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[31] = 0x8011E33C;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x800E05F0;
                return;
            }
            0x8011E33C => {
                p.cycles += 8;
                p.r[20] = p.r[20].wrapping_add(0x00000814);
                p.r[19] = p.r[19].wrapping_add(0x00000004);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000640));
                p.r[18] = p.r[18].wrapping_add(0x00000814);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000814);
                p.pc = if b_taken { 0x8011E2F8 } else { 0x8011E35C };
                if p.cycles >= p.next_event { return; }
            }
            0x8011E35C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8011E3EC } else { 0x8011E36C };
                if b_taken { return; }
            }
            0x8011E36C => {
                p.cycles += 7;
                p.r[21] = 0x80190000;
                p.r[21] = p.r[21].wrapping_add(0xFFFF8C34);
                p.r[20] = p.r[21].wrapping_add(0xFFFFFF28);
                p.r[19] = 0x80190000;
                p.r[19] = p.r[19].wrapping_add(0xFFFF8B38);
                p.r[18] = p.r[21].wrapping_add(0u32);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011E388;
            }
            0x8011E388 => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF90F8));
                                let b_taken = p.r[2] == 0u32;
                p.r[7] = p.r[21].wrapping_add(0x00000644);
                p.pc = if b_taken { 0x8011E3CC } else { 0x8011E3A0 };
            }
            0x8011E3A0 => {
                p.cycles += 8;
                p.r[7] = p.r[16].wrapping_add(p.r[7]);
                p.r[2] = p.r[7].wrapping_add(0x000000B0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[5] = p.r[18].wrapping_add(0x00000018);
                p.r[6] = 0u32 | 0x1;
                p.r[31] = 0x8011E3C0;
                p.r[7] = p.r[7].wrapping_add(0x000000C8);
                p.pc = 0x8014E66C;
                return;
            }
            0x8011E3C0 => {
                p.cycles += 3;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[31] = 0x8011E3CC;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800E05F0;
                return;
            }
            0x8011E3CC => {
                p.cycles += 8;
                p.r[20] = p.r[20].wrapping_add(0x00000854);
                p.r[19] = p.r[19].wrapping_add(0x00000004);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[18] = p.r[18].wrapping_add(0x00000854);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000854);
                p.pc = if b_taken { 0x8011E388 } else { 0x8011E3EC };
                if !b_taken { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011e3ec(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011E3EC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000640));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8011E424 } else { 0x8011E3FC };
            }
            0x8011E3FC => {
                p.cycles += 2;
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x00007B10);
                p.pc = 0x8011E404;
            }
            0x8011E404 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8011E410;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x800E2DD0;
                return;
            }
            0x8011E410 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000640));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000814);
                p.pc = if b_taken { 0x8011E404 } else { 0x8011E424 };
                if p.cycles >= p.next_event { return; }
            }
            0x8011E424 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8011E4C0 } else { 0x8011E434 };
            }
            0x8011E434 => {
                p.cycles += 3;
                p.r[18] = 0x80190000;
                p.r[18] = p.r[18].wrapping_add(0xFFFF8B5C);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011E440;
            }
            0x8011E440 => {
                p.cycles += 3;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x8011E44C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800E2DD0;
                return;
            }
            0x8011E44C => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0xFFFF8C3A)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x8011E4A8 } else { 0x8011E464 };
            }
            0x8011E464 => {
                p.cycles += 10;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF92AC));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF92B8));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8011E490 } else { 0x8011E48C };
            }
            0x8011E48C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8011E490;
            }
            0x8011E490 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 683 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8011E4A8 } else { 0x8011E49C };
            }
            0x8011E49C => {
                p.cycles += 3;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0xFFFF8B9B), p.r[2] as u8);
                p.pc = 0x8011E4A8;
            }
            0x8011E4A8 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[18] = p.r[18].wrapping_add(0x00000854);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000854);
                p.pc = if b_taken { 0x8011E440 } else { 0x8011E4C0 };
                if p.cycles >= p.next_event { return; }
            }
            0x8011E4C0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000640));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8011E638 } else { 0x8011E4D0 };
                if b_taken { return; }
            }
            0x8011E4D0 => {
                p.cycles += 3;
                p.r[18] = 0x80180000;
                p.r[18] = p.r[18].wrapping_add(0x00007B10);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011E4DC;
            }
            0x8011E4DC => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00007D46)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x8011E504 } else { 0x8011E4F4 };
            }
            0x8011E4F4 => {
                p.cycles += 2;
                p.r[31] = 0x8011E4FC;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x800E3800;
                return;
            }
            0x8011E4FC => {
                p.cycles += 2;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8011E618;
                return;
            }
            0x8011E504 => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00007D54)) as i16 as i32) as u32;
                                p.r[2] = if (p.r[2] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8011E618 } else { 0x8011E520 };
                if b_taken { return; }
            }
            0x8011E520 => {
                p.cycles += 48;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0xFFFF81F4)) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0xFFFF81F6)) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[7] = p.r16(p.r[1].wrapping_add(0xFFFF81F8)) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[8] = p.r32(p.r[1].wrapping_add(0xFFFF820C));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[9] = p.r32(p.r[1].wrapping_add(0xFFFF8210));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[10] = p.r32(p.r[1].wrapping_add(0xFFFF8214));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[11] = p.r32(p.r[1].wrapping_add(0xFFFF8224));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[12] = p.r32(p.r[1].wrapping_add(0xFFFF8228));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[13] = p.r32(p.r[1].wrapping_add(0xFFFF822C));
                p.r[5] = 0x80190000;
                p.r[5] = p.r[5].wrapping_add(0xFFFF81EC);
                p.r[5] = p.r[16].wrapping_add(p.r[5]);
                p.r[4] = p.r[5].wrapping_add(0x000000C8);
                p.r[5] = p.r[5].wrapping_add(0x00000050);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0xFFFF8204), p.r[2] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0xFFFF8206), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0xFFFF8208), p.r[7] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0xFFFF829C), p.r[8]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0xFFFF82A0), p.r[9]);
                p.r[1] = 0x80190000;
                p.pc = 0x8011E5E0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011e5e0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011E5E0 => {
                p.cycles += 13;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0xFFFF82A4), p.r[10]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0xFFFF82A8), p.r[11]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0xFFFF82AC), p.r[12]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0xFFFF82B0), p.r[13]);
                p.r[31] = 0x8011E614;
                p.r[6] = 0u32 | 0x8;
                p.pc = 0x8015465C;
                return;
            }
            0x8011E614 => {
                p.cycles += 1;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8011E618;
            }
            0x8011E618 => {
                p.cycles += 2;
                p.r[31] = 0x8011E620;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x800E405C;
                return;
            }
            0x8011E620 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000640));
                p.r[18] = p.r[18].wrapping_add(0x00000814);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000814);
                p.pc = if b_taken { 0x8011E4DC } else { 0x8011E638 };
                if b_taken { return; }
            }
            0x8011E638 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8011E7B0 } else { 0x8011E648 };
            }
            0x8011E648 => {
                p.cycles += 3;
                p.r[18] = 0x80190000;
                p.r[18] = p.r[18].wrapping_add(0xFFFF8B5C);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011E654;
            }
            0x8011E654 => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFF8C36)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x8011E67C } else { 0x8011E66C };
            }
            0x8011E66C => {
                p.cycles += 2;
                p.r[31] = 0x8011E674;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800E3800;
                return;
            }
            0x8011E674 => {
                p.cycles += 2;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8011E790;
            }
            0x8011E67C => {
                p.cycles += 7;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0xFFFF8C44)) as i16 as i32) as u32;
                                p.r[2] = if (p.r[2] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8011E790 } else { 0x8011E698 };
            }
            0x8011E698 => {
                p.cycles += 48;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0xFFFF9280)) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0xFFFF9282)) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[7] = p.r16(p.r[1].wrapping_add(0xFFFF9284)) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[8] = p.r32(p.r[1].wrapping_add(0xFFFF9298));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[9] = p.r32(p.r[1].wrapping_add(0xFFFF929C));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[10] = p.r32(p.r[1].wrapping_add(0xFFFF92A0));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[11] = p.r32(p.r[1].wrapping_add(0xFFFF92B0));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[12] = p.r32(p.r[1].wrapping_add(0xFFFF92B4));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[13] = p.r32(p.r[1].wrapping_add(0xFFFF92B8));
                p.r[5] = 0x80190000;
                p.r[5] = p.r[5].wrapping_add(0xFFFF9278);
                p.r[5] = p.r[16].wrapping_add(p.r[5]);
                p.r[4] = p.r[5].wrapping_add(0x000000C8);
                p.r[5] = p.r[5].wrapping_add(0x00000050);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0xFFFF9290), p.r[2] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0xFFFF9292), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0xFFFF9294), p.r[7] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0xFFFF9328), p.r[8]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0xFFFF932C), p.r[9]);
                p.r[1] = 0x80190000;
                p.pc = 0x8011E758;
            }
            0x8011E758 => {
                p.cycles += 13;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0xFFFF9330), p.r[10]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0xFFFF9334), p.r[11]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0xFFFF9338), p.r[12]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0xFFFF933C), p.r[13]);
                p.r[31] = 0x8011E78C;
                p.r[6] = 0u32 | 0x8;
                p.pc = 0x8015465C;
                return;
            }
            0x8011E78C => {
                p.cycles += 1;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8011E790;
            }
            0x8011E790 => {
                p.cycles += 2;
                p.r[31] = 0x8011E798;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800E405C;
                return;
            }
            0x8011E798 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000648));
                p.r[18] = p.r[18].wrapping_add(0x00000854);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000854);
                p.pc = if b_taken { 0x8011E654 } else { 0x8011E7B0 };
                if p.cycles >= p.next_event { return; }
            }
            0x8011E7B0 => {
                p.cycles += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000070));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000006C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[29] = p.r[29].wrapping_add(0x00000078);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011E7D8 => {
                p.cycles += 14;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000614));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF98);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                let b_taken = (p.r[2] as i32) <= 0;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = if b_taken { 0x8011EAE4 } else { 0x8011E810 };
                if b_taken { return; }
            }
            0x8011E810 => {
                p.cycles += 8;
                p.r[6] = 0x80190000;
                p.r[6] = p.r[6].wrapping_add(0xFFFFEF10);
                p.r[30] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[6]);
                p.r[6] = 0x80180000;
                p.r[6] = p.r[6].wrapping_add(0x00007A5C);
                p.w32(p.r[29].wrapping_add(0x00000030), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[6]);
                p.pc = 0x8011E830;
            }
            0x8011E830 => {
                p.cycles += 12;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[6] << 2;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00007A20);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[4] << 7;
                p.pc = if b_taken { 0x8011E87C } else { 0x8011E860 };
                if b_taken { return; }
            }
            0x8011E860 => {
                p.cycles += 7;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFF820C);
                p.r[2] = p.r[2] << 2;
                p.pc = 0x8011E8A0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011e87c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011E87C => {
                p.cycles += 9;
                p.r[2] = p.r[4] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFF9298);
                p.pc = 0x8011E8A0;
            }
            0x8011E8A0 => {
                p.cycles += 5;
                p.r[22] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000614));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[20] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8011EA98 } else { 0x8011E8B4 };
            }
            0x8011E8B4 => {
                p.cycles += 3;
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = 0u32.wrapping_add(0u32);
                p.r[21] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011E8C0;
            }
            0x8011E8C0 => {
                p.cycles += 4;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = p.r[6] == p.r[20];
                p.pc = if b_taken { 0x8011EA80 } else { 0x8011E8D0 };
            }
            0x8011E8D0 => {
                p.cycles += 11;
                p.r[6] = 0x80180000;
                p.r[6] = p.r[6].wrapping_add(0x00007A5C);
                p.r[2] = p.r[19].wrapping_add(p.r[6]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00007A20);
                p.r[2] = p.r[19].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3] << 7;
                p.pc = if b_taken { 0x8011E918 } else { 0x8011E8FC };
            }
            0x8011E8FC => {
                p.cycles += 7;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFF820C);
                p.r[2] = p.r[2] << 2;
                p.pc = 0x8011E93C;
            }
            0x8011E918 => {
                p.cycles += 9;
                p.r[2] = p.r[3] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFF9298);
                p.pc = 0x8011E93C;
            }
            0x8011E93C => {
                p.cycles += 29;
                p.r[5] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[22].wrapping_add(0x00000000));
                p.r[18] = p.r[21].wrapping_add(p.r[30]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.w32(p.r[1].wrapping_add(0xFFFFD674), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[22].wrapping_add(0x00000004));
                p.r[4] = 0x80190000;
                p.r[4] = p.r[4].wrapping_add(0xFFFFD674);
                p.r[4] = p.r[21].wrapping_add(p.r[4]);
                p.r[4] = p.r[30].wrapping_add(p.r[4]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.w32(p.r[1].wrapping_add(0xFFFFD678), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[22].wrapping_add(0x00000008));
                p.r[5] = 0x80190000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFE484);
                p.r[5] = p.r[21].wrapping_add(p.r[5]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.w32(p.r[1].wrapping_add(0xFFFFD67C), p.r[2]);
                p.r[31] = 0x8011E9B0;
                p.r[5] = p.r[30].wrapping_add(p.r[5]);
                p.pc = 0x8013FE04;
                return;
            }
            0x8011E9B0 => {
                p.cycles += 13;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r[20] << 1;
                p.r[17] = p.r[17].wrapping_add(p.r[6]);
                p.r[16] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFFE484));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0xFFFFE488));
                p.r[16] = p.r[16] << 16;
                p.r[31] = 0x8011E9E4;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.pc = 0x80140E04;
                return;
            }
            0x8011E9E4 => {
                p.cycles += 11;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFE100);
                p.r[4] = p.r[19].wrapping_add(p.r[3]);
                p.r[4] = p.r[23].wrapping_add(p.r[4]);
                p.r[3] = p.r[23].wrapping_add(p.r[3]);
                p.r[3] = p.r[19].wrapping_add(p.r[3]);
                p.w16(p.r[17].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[31] = 0x8011EA10;
                p.pc = 0x80156ABC;
                return;
            }
            0x8011EA10 => {
                p.cycles += 23;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFD674));
                                p.op_mult(p.r[2], p.r[2]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFD678));
                p.r[4] = p.lo;
                                                p.op_mult(p.r[2], p.r[2]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFD67C));
                p.r[3] = p.lo;
                                                p.op_mult(p.r[2], p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[7] = p.lo;
                p.r[31] = 0x8011EA6C;
                p.r[4] = p.r[4].wrapping_add(p.r[7]);
                p.pc = 0x8013FC44;
                return;
            }
            0x8011EA6C => {
                p.cycles += 5;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF0D4);
                p.r[3] = p.r[23].wrapping_add(p.r[3]);
                p.r[3] = p.r[19].wrapping_add(p.r[3]);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x8011EA80;
            }
            0x8011EA80 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000614));
                p.r[19] = p.r[19].wrapping_add(0x00000004);
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.r[2] = if (p.r[20] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[21] = p.r[21].wrapping_add(0x0000000C);
                p.pc = if b_taken { 0x8011E8C0 } else { 0x8011EA98 };
                if p.cycles >= p.next_event { return; }
            }
            0x8011EA98 => {
                p.cycles += 19;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.r[6] = p.r[6].wrapping_add(0x0000001E);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[6]);
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000030));
                                p.r[6] = p.r[6].wrapping_add(0x0000003C);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[6]);
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000038));
                                p.r[6] = p.r[6].wrapping_add(0x00000004);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[6]);
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000614));
                p.r[30] = p.r[30].wrapping_add(0x000000B4);
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[2] = if (p.r[6] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[6]);
                p.pc = if b_taken { 0x8011E830 } else { 0x8011EAE4 };
                if b_taken { return; }
            }
            0x8011EAE4 => {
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
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011eb18(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011EB18 => {
                p.cycles += 13;
                p.r[3] = p.r[4] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[5] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = 0x80190000;
                p.r[4] = p.r[4].wrapping_add(0xFFFFD674);
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                let j_tgt = p.r[31];
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.pc = j_tgt;
                return;
            }
            0x8011EB4C => {
                p.cycles += 11;
                p.r[2] = 0x80190000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFE100);
                p.r[3] = p.r[4] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[5] = p.r[5] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011EB78 => {
                p.cycles += 13;
                p.r[3] = p.r[4] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[5] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = 0x80190000;
                p.r[4] = p.r[4].wrapping_add(0xFFFFE484);
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                let j_tgt = p.r[31];
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.pc = j_tgt;
                return;
            }
            0x8011EBAC => {
                p.cycles += 13;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFEF10);
                p.r[2] = p.r[4] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[5] = p.r[5] << 1;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[5].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                let j_tgt = p.r[31];
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = j_tgt;
                return;
            }
            0x8011EBE0 => {
                p.cycles += 11;
                p.r[2] = 0x80190000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFF0D4);
                p.r[3] = p.r[4] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[5] = p.r[5] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011EC0C => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x8011EC28;
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.pc = 0x80129AF8;
                return;
            }
            0x8011EC28 => {
                p.cycles += 4;
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x6;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if p.r[3] < 0x00000007 { 1 } else { 0 };
                p.pc = if b_taken { 0x8011ECA4 } else { 0x8011EC38 };
            }
            0x8011EC38 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x5;
                p.pc = if b_taken { 0x8011EC50 } else { 0x8011EC40 };
            }
            0x8011EC40 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[3] = 0u32 | 0x1770;
                p.pc = if b_taken { 0x8011ECA8 } else { 0x8011EC48 };
            }
            0x8011EC48 => {
                p.cycles += 2;
                p.r[3] = 0u32.wrapping_add(0xFFFFE0C0);
                p.pc = 0x8011ECA8;
            }
            0x8011EC50 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x8;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32 | 0xC;
                p.pc = if b_taken { 0x8011EC6C } else { 0x8011EC5C };
            }
            0x8011EC5C => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[3] = 0u32 | 0x1770;
                p.pc = if b_taken { 0x8011ECA8 } else { 0x8011EC64 };
            }
            0x8011EC64 => {
                p.cycles += 2;
                p.r[3] = 0u32.wrapping_add(0xFFFFE0C0);
                p.pc = 0x8011ECA8;
            }
            0x8011EC6C => {
                p.cycles += 3;
                p.r[2] = p.r[17] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32.wrapping_add(0xFFFFE0C0);
                p.pc = if b_taken { 0x8011ECA8 } else { 0x8011EC78 };
            }
            0x8011EC78 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000704));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x8011ECAC } else { 0x8011EC88 };
            }
            0x8011EC88 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000700));
                                p.r[2] = if (p.r[2] as i32) < -13920 { 1 } else { 0 };
                p.r[2] = p.r[2] ^ 0x1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[3] = p.r[2] & p.r[3];
                p.pc = 0x8011ECA8;
            }
            0x8011ECA4 => {
                p.cycles += 1;
                p.r[3] = 0u32 | 0xF00;
                p.pc = 0x8011ECA8;
            }
            0x8011ECA8 => {
                p.cycles += 1;
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = 0x8011ECAC;
            }
            0x8011ECAC => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011ECC4 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8011ECD4;
                p.pc = 0x80129AF8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

