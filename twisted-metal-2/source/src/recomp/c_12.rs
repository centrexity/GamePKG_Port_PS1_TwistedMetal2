// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800E0F88 {
        if v_pc >= 0x800E03F0 && v_pc <= 0x800E0500 { f_800e03f0(p); return; }
        if v_pc >= 0x800E0508 && v_pc <= 0x800E063C { f_800e0508(p); return; }
        if v_pc >= 0x800E064C && v_pc <= 0x800E082C { f_800e064c(p); return; }
        if v_pc >= 0x800E0844 && v_pc <= 0x800E0988 { f_800e0844(p); return; }
        if v_pc >= 0x800E0998 && v_pc <= 0x800E0AC0 { f_800e0998(p); return; }
        if v_pc >= 0x800E0AD0 && v_pc <= 0x800E0BCC { f_800e0ad0(p); return; }
        if v_pc >= 0x800E0BD4 && v_pc <= 0x800E0DF4 { f_800e0bd4(p); return; }
        if v_pc >= 0x800E0E18 && v_pc <= 0x800E0F78 { f_800e0e18(p); return; }
    } else {
        if v_pc >= 0x800E0F88 && v_pc <= 0x800E10D4 { f_800e0f88(p); return; }
        if v_pc >= 0x800E10F4 && v_pc <= 0x800E1394 { f_800e10f4(p); return; }
        if v_pc >= 0x800E13A4 && v_pc <= 0x800E1478 { f_800e13a4(p); return; }
        if v_pc >= 0x800E1490 && v_pc <= 0x800E15D4 { f_800e1490(p); return; }
        if v_pc >= 0x800E15D8 && v_pc <= 0x800E1738 { f_800e15d8(p); return; }
        if v_pc >= 0x800E1750 && v_pc <= 0x800E19B8 { f_800e1750(p); return; }
        if v_pc >= 0x800E19E4 && v_pc <= 0x800E1AF8 { f_800e19e4(p); return; }
        if v_pc >= 0x800E1B04 && v_pc <= 0x800E1BEC { f_800e1b04(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800e03f0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E03F0 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E0408 } else { 0x800E03FC };
            }
            0x800E03FC => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x800E0408 } else { 0x800E0404 };
            }
            0x800E0404 => {
                p.cycles += 1;
                p.on_break(0x800E0404);
                return;
            }
            0x800E0408 => {
                p.cycles += 5;
                p.r[17] = p.lo;
                                p.r[2] = if (p.r[18] as i32) < (p.r[17] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32.wrapping_sub(p.r[18]);
                p.pc = if b_taken { 0x800E0424 } else { 0x800E041C };
            }
            0x800E041C => {
                p.cycles += 2;
                p.r[17] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800E0434;
            }
            0x800E0424 => {
                p.cycles += 3;
                p.r[2] = if (p.r[17] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E0434 } else { 0x800E0430 };
            }
            0x800E0430 => {
                p.cycles += 1;
                p.r[17] = p.r[3].wrapping_add(0u32);
                p.pc = 0x800E0434;
            }
            0x800E0434 => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x00000040)) as u32;
                p.r[3] = p.r16(p.r[20].wrapping_add(0x00000088)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E0464 } else { 0x800E0458 };
            }
            0x800E0458 => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x00000040)) as u32;
                p.r[2] = p.r[2] << 16;
                p.pc = 0x800E0470;
            }
            0x800E0464 => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x00000088)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.pc = 0x800E0470;
            }
            0x800E0470 => {
                p.cycles += 8;
                p.r[16] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x000000D0)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E04A0 } else { 0x800E0490 };
            }
            0x800E0490 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x000000D0)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x800E04A0;
            }
            0x800E04A0 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x00000118)) as u32;
                p.r[16] = p.r[3].wrapping_add(0u32);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E04D0 } else { 0x800E04BC };
            }
            0x800E04BC => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x00000118)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x800E04D4;
            }
            0x800E04D0 => {
                p.cycles += 1;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800E04D4;
            }
            0x800E04D4 => {
                p.cycles += 2;
                p.r[31] = 0x800E04DC;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8015531C;
                return;
            }
            0x800E04DC => {
                p.cycles += 5;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[16], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E04F4 } else { 0x800E04F0 };
            }
            0x800E04F0 => {
                p.cycles += 1;
                p.on_break(0x800E04F0);
                return;
            }
            0x800E04F4 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E050C } else { 0x800E0500 };
                if b_taken { return; }
            }
            0x800E0500 => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[1];
                p.pc = if b_taken { 0x800E050C } else { 0x800E0508 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e0508(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E0508 => {
                p.cycles += 1;
                p.on_break(0x800E0508);
                return;
            }
            0x800E050C => {
                p.cycles += 6;
                p.r[16] = p.lo;
                                p.r[2] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[2] < 0x00000004 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17] << 2;
                p.pc = if b_taken { 0x800E0554 } else { 0x800E0524 };
            }
            0x800E0524 => {
                p.cycles += 4;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.op_div(p.r[2], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                p.pc = if b_taken { 0x800E0538 } else { 0x800E0534 };
            }
            0x800E0534 => {
                p.cycles += 1;
                p.on_break(0x800E0534);
                return;
            }
            0x800E0538 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E0550 } else { 0x800E0544 };
            }
            0x800E0544 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800E0550 } else { 0x800E054C };
            }
            0x800E054C => {
                p.cycles += 1;
                p.on_break(0x800E054C);
                return;
            }
            0x800E0550 => {
                p.cycles += 1;
                p.r[17] = p.lo;
                p.pc = 0x800E0554;
            }
            0x800E0554 => {
                p.cycles += 2;
                                p.r[18] = p.r[18].wrapping_add(p.r[17]);
                p.pc = 0x800E055C;
            }
            0x800E055C => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800E059C } else { 0x800E0570 };
            }
            0x800E0570 => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[18]);
                p.w16(p.r[19].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E05C8 } else { 0x800E0594 };
            }
            0x800E0594 => {
                p.cycles += 2;
                p.pc = 0x800E05C0;
            }
            0x800E059C => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w16(p.r[19].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E05C8 } else { 0x800E05C0 };
            }
            0x800E05C0 => {
                p.cycles += 2;
                p.r[31] = 0x800E05C8;
                p.r[5] = p.r[21].wrapping_add(0u32);
                p.pc = 0x800DF990;
                return;
            }
            0x800E05C8 => {
                p.cycles += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800E05F0 => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = 0u32 | 0x1;
                p.r[2] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = if b_taken { 0x800E0628 } else { 0x800E0620 };
            }
            0x800E0620 => {
                p.cycles += 2;
                p.r[2] = p.r[19].wrapping_add(0x00000234);
                p.pc = 0x800E062C;
            }
            0x800E0628 => {
                p.cycles += 1;
                p.r[2] = p.r[19].wrapping_add(0x000000D8);
                p.pc = 0x800E062C;
            }
            0x800E062C => {
                p.cycles += 4;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.r[20] = p.r[5] & 0xFF;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[18] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800E063C;
            }
            0x800E063C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000001C));
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E0690 } else { 0x800E064C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e064c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E064C => {
                p.cycles += 4;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[6] = p.r[20].wrapping_add(0u32);
                p.r[31] = 0x800E065C;
                p.r[7] = p.r[21].wrapping_add(0u32);
                p.pc = 0x800E06CC;
                return;
            }
            0x800E065C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E067C } else { 0x800E0668 };
            }
            0x800E0668 => {
                p.cycles += 5;
                p.r[21] = 0u32.wrapping_add(0u32);
                p.w8(p.r[16].wrapping_add(0x0000019E), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x0000019D), 0u32 as u8);
                p.r[16] = p.r[16].wrapping_add(0x00000024);
                p.pc = 0x800E0694;
            }
            0x800E067C => {
                p.cycles += 5;
                p.w8(p.r[16].wrapping_add(0x0000019E), 0u32 as u8);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x800E0690;
                p.r[6] = p.r[20].wrapping_add(0u32);
                p.pc = 0x800E0C28;
                return;
            }
            0x800E0690 => {
                p.cycles += 1;
                p.r[16] = p.r[16].wrapping_add(0x00000024);
                p.pc = 0x800E0694;
            }
            0x800E0694 => {
                p.cycles += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = p.r[18].wrapping_add(0x00000020);
                p.pc = if b_taken { 0x800E063C } else { 0x800E06A4 };
                if b_taken { return; }
            }
            0x800E06A4 => {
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
            0x800E06CC => {
                p.cycles += 18;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB8);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[21]);
                p.r[21] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[30]);
                p.r[30] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[23]);
                p.r[23] = p.r[7].wrapping_add(0u32);
                p.r[2] = p.r[30] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[4]);
                p.pc = if b_taken { 0x800E0748 } else { 0x800E0714 };
            }
            0x800E0714 => {
                p.cycles += 10;
                p.r[20] = p.r[17].wrapping_add(0x0000009C);
                p.r[8] = p.r[17].wrapping_add(0x0000014C);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[8]);
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[18] = p.r[17].wrapping_add(0x00000234);
                p.r[19] = p.r[17].wrapping_add(0x000006DC);
                p.r[22] = p.r[17].wrapping_add(0x000007C8);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800E073C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CB50;
                return;
            }
            0x800E073C => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000090));
                p.r[4] = p.r[17].wrapping_add(0x000000D0);
                p.pc = 0x800E0778;
            }
            0x800E0748 => {
                p.cycles += 10;
                p.r[20] = p.r[17].wrapping_add(0x0000006C);
                p.r[18] = p.r[17].wrapping_add(0x000000D8);
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[8] = p.r[17].wrapping_add(0x000004FC);
                p.r[19] = p.r[17].wrapping_add(0x0000071C);
                p.r[22] = p.r[17].wrapping_add(0x00000808);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[8]);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800E0770;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CB70;
                return;
            }
            0x800E0770 => {
                p.cycles += 2;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[4] = p.r[17].wrapping_add(0x00000044);
                p.pc = 0x800E0778;
            }
            0x800E0778 => {
                p.cycles += 9;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[8] << 5;
                p.r[2] = p.r[2].wrapping_add(0x0000001C);
                p.r[16] = p.r[18].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[21].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E0BF4 } else { 0x800E079C };
                if b_taken { return; }
            }
            0x800E079C => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                p.r[3] = 0u32 | 0xBBA;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x800E0A98 } else { 0x800E07B4 };
                if b_taken { return; }
            }
            0x800E07B4 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 401 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E082C } else { 0x800E07D0 };
            }
            0x800E07D0 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 481 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E082C } else { 0x800E07EC };
            }
            0x800E07EC => {
                p.cycles += 5;
                p.r[21] = 0u32 | 0x1;
                p.w32(p.r[16].wrapping_add(0x00000000), 0u32);
                p.r[2] = p.r[23] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[21].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E0BF4 } else { 0x800E0800 };
                if b_taken { return; }
            }
            0x800E0800 => {
                p.cycles += 9;
                p.r[6] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[7] = p.r16(p.r[16].wrapping_add(0x0000001C)) as u32;
                p.r[5] = p.r[30] & 0xFF;
                p.r[6] = p.r[6] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.r[7] = p.r[7] << 16;
                p.r[31] = 0x800E0824;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.pc = 0x8010AFC8;
                return;
            }
            0x800E0824 => {
                p.cycles += 2;
                p.r[2] = p.r[21].wrapping_add(0u32);
                p.pc = 0x800E0BF4;
                return;
            }
            0x800E082C => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                p.r[3] = 0u32 | 0x29A;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800E08DC } else { 0x800E0844 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e0844(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E0844 => {
                p.cycles += 5;
                p.r[21] = 0u32 | 0x1;
                p.w32(p.r[16].wrapping_add(0x00000000), 0u32);
                p.r[2] = p.r[23] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[21].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E0BF4 } else { 0x800E0858 };
                if b_taken { return; }
            }
            0x800E0858 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x0000001A)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[21].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E0BF4 } else { 0x800E0868 };
                if b_taken { return; }
            }
            0x800E0868 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x0000000E)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[21].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E0BF4 } else { 0x800E0878 };
                if b_taken { return; }
            }
            0x800E0878 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000003)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E08B4 } else { 0x800E0888 };
            }
            0x800E0888 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000003)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[21].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E0BF4 } else { 0x800E0898 };
                if b_taken { return; }
            }
            0x800E0898 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000032)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[21].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E0BF4 } else { 0x800E08B4 };
                if b_taken { return; }
            }
            0x800E08B4 => {
                p.cycles += 7;
                p.w8(p.r[20].wrapping_add(0x0000001A), p.r[21] as u8);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[4] = p.r[19].wrapping_add(0x00000020);
                p.r[5] = 0u32 | 0x1;
                p.w16(p.r[8].wrapping_add(0x00000022), 0u32 as u16);
                p.r[31] = 0x800E08D0;
                p.pc = 0x80111D84;
                return;
            }
            0x800E08D0 => {
                p.cycles += 3;
                p.w32(p.r[22].wrapping_add(0x00000044), p.r[2]);
                p.r[2] = p.r[21].wrapping_add(0u32);
                p.pc = 0x800E0BF4;
                return;
            }
            0x800E08DC => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 694 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E0A08 } else { 0x800E08F8 };
                if b_taken { return; }
            }
            0x800E08F8 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 698 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[23] & 0xFF;
                p.pc = if b_taken { 0x800E0A08 } else { 0x800E0914 };
                if b_taken { return; }
            }
            0x800E0914 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[21] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E0BF0 } else { 0x800E091C };
                if b_taken { return; }
            }
            0x800E091C => {
                p.cycles += 3;
                p.r[2] = p.r[30] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800E0978 } else { 0x800E0928 };
            }
            0x800E0928 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000019E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xE0;
                p.pc = if b_taken { 0x800E0968 } else { 0x800E0938 };
            }
            0x800E0938 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x000001C2)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xE0;
                p.pc = if b_taken { 0x800E0968 } else { 0x800E0948 };
            }
            0x800E0948 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x000001E6)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xE0;
                p.pc = if b_taken { 0x800E0968 } else { 0x800E0958 };
            }
            0x800E0958 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000020A)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0xE0;
                p.pc = if b_taken { 0x800E09B8 } else { 0x800E0968 };
                if b_taken { return; }
            }
            0x800E0968 => {
                p.cycles += 2;
                let b_taken = p.r[5] != p.r[2];
                p.r[2] = p.r[3] & 0xFF;
                p.pc = if b_taken { 0x800E09C0 } else { 0x800E0970 };
                if b_taken { return; }
            }
            0x800E0970 => {
                p.cycles += 2;
                p.r[3] = 0u32 | 0x1;
                p.pc = 0x800E09BC;
                return;
            }
            0x800E0978 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000019E)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E09B8 } else { 0x800E0988 };
                if b_taken { return; }
            }
            0x800E0988 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x000001C2)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E09B8 } else { 0x800E0998 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e0998(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E0998 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x000001E6)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E09B8 } else { 0x800E09A8 };
            }
            0x800E09A8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000020A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] & 0xFF;
                p.pc = if b_taken { 0x800E09C0 } else { 0x800E09B8 };
            }
            0x800E09B8 => {
                p.cycles += 1;
                p.r[3] = 0u32 | 0x1;
                p.pc = 0x800E09BC;
            }
            0x800E09BC => {
                p.cycles += 1;
                p.r[2] = p.r[3] & 0xFF;
                p.pc = 0x800E09C0;
            }
            0x800E09C0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[21].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E0BF4 } else { 0x800E09C8 };
                if b_taken { return; }
            }
            0x800E09C8 => {
                p.cycles += 7;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = p.r[30] & 0xFF;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[31] = 0x800E09E4;
                p.r[4] = p.r[4].wrapping_add(0xFFFFFD4A);
                p.pc = 0x8011566C;
                return;
            }
            0x800E09E4 => {
                p.cycles += 2;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[3] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800E09EC;
            }
            0x800E09EC => {
                p.cycles += 5;
                p.w8(p.r[3].wrapping_add(0x0000019E), 0u32 as u8);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000024);
                p.pc = if b_taken { 0x800E09EC } else { 0x800E0A00 };
                if p.cycles >= p.next_event { return; }
            }
            0x800E0A00 => {
                p.cycles += 2;
                p.r[2] = p.r[21].wrapping_add(0u32);
                p.pc = 0x800E0BF4;
                return;
            }
            0x800E0A08 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                p.r[3] = 0u32 | 0x1F4;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x800E0A38 } else { 0x800E0A20 };
            }
            0x800E0A20 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                p.r[3] = 0u32 | 0x208;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800E0A74 } else { 0x800E0A38 };
            }
            0x800E0A38 => {
                p.cycles += 5;
                p.r[21] = 0u32 | 0x1;
                p.w32(p.r[16].wrapping_add(0x00000000), 0u32);
                p.r[2] = p.r[23] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[21].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E0BF4 } else { 0x800E0A4C };
                if b_taken { return; }
            }
            0x800E0A4C => {
                p.cycles += 8;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x0000001C)) as u32;
                p.r[6] = 0u32 | 0x1;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800E0A6C;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80125118;
                return;
            }
            0x800E0A6C => {
                p.cycles += 2;
                p.r[2] = p.r[21].wrapping_add(0u32);
                p.pc = 0x800E0BF4;
                return;
            }
            0x800E0A74 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                p.r[3] = 0u32 | 0xE10;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0u32 | 0xF0;
                p.pc = if b_taken { 0x800E0AA8 } else { 0x800E0A8C };
            }
            0x800E0A8C => {
                p.cycles += 3;
                p.r[2] = p.r[30] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[21].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E0BF4 } else { 0x800E0A98 };
                if b_taken { return; }
            }
            0x800E0A98 => {
                p.cycles += 4;
                p.r[21] = 0u32 | 0x1;
                p.w32(p.r[16].wrapping_add(0x00000000), 0u32);
                p.r[2] = p.r[21].wrapping_add(0u32);
                p.pc = 0x800E0BF4;
                return;
            }
            0x800E0AA8 => {
                p.cycles += 2;
                let b_taken = p.r[5] != p.r[2];
                p.r[2] = p.r[21].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E0BF4 } else { 0x800E0AB0 };
                if b_taken { return; }
            }
            0x800E0AB0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000001C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E0B1C } else { 0x800E0AC0 };
                if b_taken { return; }
            }
            0x800E0AC0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000003C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E0B1C } else { 0x800E0AD0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e0ad0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E0AD0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000005C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E0B1C } else { 0x800E0AE0 };
            }
            0x800E0AE0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000007C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E0B1C } else { 0x800E0AF0 };
            }
            0x800E0AF0 => {
                p.cycles += 2;
                p.r[31] = 0x800E0AF8;
                p.pc = 0x8011C3EC;
                return;
            }
            0x800E0AF8 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x2;
                p.pc = if b_taken { 0x800E0B10 } else { 0x800E0B04 };
            }
            0x800E0B04 => {
                p.cycles += 3;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800E0B10;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011566C;
                return;
            }
            0x800E0B10 => {
                p.cycles += 3;
                p.w32(p.r[16].wrapping_add(0x00000000), 0u32);
                p.r[21] = 0u32 | 0x1;
                p.pc = 0x800E0BEC;
                return;
            }
            0x800E0B1C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000001C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E0B70 } else { 0x800E0B2C };
            }
            0x800E0B2C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000005C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E0B70 } else { 0x800E0B3C };
            }
            0x800E0B3C => {
                p.cycles += 2;
                p.r[31] = 0x800E0B44;
                p.pc = 0x8011C3EC;
                return;
            }
            0x800E0B44 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E0BEC } else { 0x800E0B50 };
                if b_taken { return; }
            }
            0x800E0B50 => {
                p.cycles += 4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x4;
                p.r[31] = 0x800E0B60;
                p.r[7] = 0u32 | 0x1;
                p.pc = 0x800E5FFC;
                return;
            }
            0x800E0B60 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[4] = p.r[19].wrapping_add(0x00000040);
                p.r[2] = p.r[2].wrapping_add(0x00000400);
                p.pc = 0x800E0BC0;
            }
            0x800E0B70 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000003C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E0BD4 } else { 0x800E0B80 };
                if b_taken { return; }
            }
            0x800E0B80 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000007C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E0BD4 } else { 0x800E0B90 };
                if b_taken { return; }
            }
            0x800E0B90 => {
                p.cycles += 2;
                p.r[31] = 0x800E0B98;
                p.pc = 0x8011C3EC;
                return;
            }
            0x800E0B98 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E0BEC } else { 0x800E0BA4 };
                if b_taken { return; }
            }
            0x800E0BA4 => {
                p.cycles += 4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x4;
                p.r[31] = 0x800E0BB4;
                p.r[7] = 0u32 | 0x1;
                p.pc = 0x800E5FFC;
                return;
            }
            0x800E0BB4 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[4] = p.r[19].wrapping_add(0x00000040);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFC00);
                p.pc = 0x800E0BC0;
            }
            0x800E0BC0 => {
                p.cycles += 3;
                p.w32(p.r[19].wrapping_add(0x00000040), p.r[2]);
                p.r[31] = 0x800E0BCC;
                p.pc = 0x80156ABC;
                return;
            }
            0x800E0BCC => {
                p.cycles += 2;
                p.pc = 0x800E0BEC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e0bd4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E0BD4 => {
                p.cycles += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = 0u32 | 0x5;
                let b_taken = p.r[8] != p.r[2];
                p.pc = if b_taken { 0x800E0BEC } else { 0x800E0BE4 };
            }
            0x800E0BE4 => {
                p.cycles += 2;
                p.r[21] = 0u32 | 0x1;
                p.w32(p.r[16].wrapping_add(0x00000000), 0u32);
                p.pc = 0x800E0BEC;
            }
            0x800E0BEC => {
                p.cycles += 1;
                p.w16(p.r[18].wrapping_add(0x00000010), 0u32 as u16);
                p.pc = 0x800E0BF0;
            }
            0x800E0BF0 => {
                p.cycles += 1;
                p.r[2] = p.r[21].wrapping_add(0u32);
                p.pc = 0x800E0BF4;
            }
            0x800E0BF4 => {
                p.cycles += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000048);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800E0C28 => {
                p.cycles += 17;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF68);
                p.w8(p.r[29].wrapping_add(0x00000038), p.r[6] as u8);
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000038)) as u32;
                p.w32(p.r[29].wrapping_add(0x0000008C), p.r[23]);
                p.r[23] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000007C), p.r[19]);
                p.r[19] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000094), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000090), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000088), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000084), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000080), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000078), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000074), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[16]);
                let b_taken = p.r[2] == 0u32;
                p.w8(p.r[29].wrapping_add(0x00000040), 0u32 as u8);
                p.pc = if b_taken { 0x800E0CE4 } else { 0x800E0C6C };
            }
            0x800E0C6C => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000000)) as u32;
                p.r[8] = p.r32(p.r[19].wrapping_add(0x00000090));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[8]);
                p.r[31] = 0x800E0C88;
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[2]);
                p.pc = 0x8015531C;
                return;
            }
            0x800E0C88 => {
                p.cycles += 23;
                p.r[4] = 0x51EB0000;
                p.r[4] = p.r[4] | 0x851F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.op_mult(p.r[3], p.r[4]);
                p.r[30] = p.r[19].wrapping_add(0x0000009C);
                p.r[21] = p.r[19].wrapping_add(0x0000014C);
                p.r[16] = p.r[19].wrapping_add(0x00000234);
                p.r[17] = p.r[19].wrapping_add(0x000006DC);
                p.r[22] = p.r[19].wrapping_add(0x000007C8);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.w32(p.r[29].wrapping_add(0x00000048), 0u32);
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                p.pc = 0x800E0D1C;
            }
            0x800E0CE4 => {
                p.cycles += 14;
                p.r[8] = p.r32(p.r[19].wrapping_add(0x00000030));
                p.r[30] = p.r[19].wrapping_add(0x0000006C);
                p.r[16] = p.r[19].wrapping_add(0x000000D8);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[8]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000004)) as u32;
                p.r[8] = p.r32(p.r[19].wrapping_add(0x00000028));
                p.r[21] = p.r[19].wrapping_add(0x000004FC);
                p.r[17] = p.r[19].wrapping_add(0x0000071C);
                p.r[22] = p.r[19].wrapping_add(0x00000808);
                p.w32(p.r[29].wrapping_add(0x00000050), 0u32);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[2]);
                p.pc = 0x800E0D1C;
            }
            0x800E0D1C => {
                p.cycles += 10;
                p.r[2] = p.r[23] << 5;
                p.r[2] = p.r[2].wrapping_add(0x0000001C);
                p.r[20] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r[23] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[23]);
                p.r[3] = p.r32(p.r[20].wrapping_add(0x00000008));
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(0x0000019C);
                let b_taken = p.r[3] != 0u32;
                p.r[18] = p.r[16].wrapping_add(p.r[2]);
                p.pc = if b_taken { 0x800E0D4C } else { 0x800E0D44 };
            }
            0x800E0D44 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[20].wrapping_add(0x00000008), p.r[2]);
                p.pc = 0x800E0D4C;
            }
            0x800E0D4C => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[20].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[20].wrapping_add(0x00000008));
                p.r[31] = 0x800E0D5C;
                p.pc = 0x80140E04;
                return;
            }
            0x800E0D5C => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[20].wrapping_add(0x0000000C));
                                let b_taken = (p.r[3] as i32) >= 0;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.pc = if b_taken { 0x800E0DD0 } else { 0x800E0D6C };
            }
            0x800E0D6C => {
                p.cycles += 21;
                p.r[3] = p.r32(p.r[20].wrapping_add(0x00000004));
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000004));
                                p.op_mult(p.r[3], p.r[2]);
                p.r[3] = p.r32(p.r[20].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000008));
                p.r[5] = p.lo;
                                                p.op_mult(p.r[3], p.r[2]);
                p.r[3] = p.r32(p.r[20].wrapping_add(0x0000000C));
                p.r[2] = p.r32(p.r[20].wrapping_add(0x0000000C));
                p.r[4] = p.lo;
                                                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r[5].wrapping_add(p.r[4]);
                p.r[3] = p.lo;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x5;
                p.pc = if b_taken { 0x800E0DD4 } else { 0x800E0DC0 };
            }
            0x800E0DC0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000C4));
                p.r[8] = 0u32 | 0x1;
                p.w8(p.r[29].wrapping_add(0x00000040), p.r[8] as u8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.pc = 0x800E0DD0;
            }
            0x800E0DD0 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x5;
                p.pc = 0x800E0DD4;
            }
            0x800E0DD4 => {
                p.cycles += 2;
                let b_taken = p.r[23] != p.r[2];
                p.pc = if b_taken { 0x800E0DEC } else { 0x800E0DDC };
            }
            0x800E0DDC => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000C4));
                p.r[2] = 0u32 | 0x800;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.pc = 0x800E0DEC;
            }
            0x800E0DEC => {
                p.cycles += 2;
                p.r[31] = 0x800E0DF4;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.pc = 0x80156ABC;
                return;
            }
            0x800E0DF4 => {
                p.cycles += 9;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.w16(p.r[18].wrapping_add(0x0000000A), p.r[4] as u16);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000C4));
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000001A)) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[3]);
                p.pc = if b_taken { 0x800E0E20 } else { 0x800E0E18 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e0e18(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E0E18 => {
                p.cycles += 2;
                p.r[2] = p.r[3].wrapping_add(0x00000800);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.pc = 0x800E0E20;
            }
            0x800E0E20 => {
                p.cycles += 5;
                p.r[8] = p.r[29].wrapping_add(0x00000024);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[31] = 0x800E0E34;
                p.pc = 0x80156ABC;
                return;
            }
            0x800E0E34 => {
                p.cycles += 7;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[4] = p.r[29].wrapping_add(0x00000028);
                p.r[2] = 0u32 | 0x800;
                p.r[3] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800E0E50;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800E0E50 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[4] = p.r[18].wrapping_add(0x00000018);
                p.r[5] = p.r[20].wrapping_add(0x00000004);
                p.r[6] = 0u32 | 0xC;
                p.w16(p.r[18].wrapping_add(0x0000000C), p.r[2] as u16);
                p.w8(p.r[18].wrapping_add(0x00000003), p.r[23] as u8);
                p.r[31] = 0x800E0E70;
                p.pc = 0x80138878;
                return;
            }
            0x800E0E70 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000010));
                                p.w16(p.r[18].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000014));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E1560 } else { 0x800E0E8C };
                if b_taken { return; }
            }
            0x800E0E8C => {
                p.cycles += 7;
                p.r[3] = p.r32(p.r[20].wrapping_add(0x00000014));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000118));
                                p.r[2] = if (p.r[2] as i32) < 6000 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E1560 } else { 0x800E0EA8 };
                if b_taken { return; }
            }
            0x800E0EA8 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000118));
                p.r[2] = 0u32 | 0x8;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E1560 } else { 0x800E0EB8 };
                if b_taken { return; }
            }
            0x800E0EB8 => {
                p.cycles += 6;
                p.w8(p.r[18].wrapping_add(0x00000001), 0u32 as u8);
                p.w8(p.r[18].wrapping_add(0x00000000), 0u32 as u8);
                p.r[4] = p.r32(p.r[20].wrapping_add(0x00000014));
                p.r[5] = p.r[29].wrapping_add(0x0000002C);
                p.r[31] = 0x800E0ED0;
                p.r[6] = p.r[29].wrapping_add(0x00000030);
                p.pc = 0x8011D1CC;
                return;
            }
            0x800E0ED0 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E1014 } else { 0x800E0EDC };
                if b_taken { return; }
            }
            0x800E0EDC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x0000002C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E0F5C } else { 0x800E0EEC };
            }
            0x800E0EEC => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[31] = 0x800E0EF8;
                p.pc = 0x8011CEE8;
                return;
            }
            0x800E0EF8 => {
                p.cycles += 4;
                p.r[3] = p.r8(p.r[30].wrapping_add(0x0000001A)) as u32;
                                let b_taken = p.r[3] == 0u32;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E0FDC } else { 0x800E0F08 };
                if b_taken { return; }
            }
            0x800E0F08 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[21].wrapping_add(0x000000A4));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800E0FDC } else { 0x800E0F18 };
                if b_taken { return; }
            }
            0x800E0F18 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000B6)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E0FDC } else { 0x800E0F28 };
                if b_taken { return; }
            }
            0x800E0F28 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000AA)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0x000006FC);
                p.pc = if b_taken { 0x800E0FDC } else { 0x800E0F38 };
                if b_taken { return; }
            }
            0x800E0F38 => {
                p.cycles += 6;
                p.r[5] = 0u32 | 0x1;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[16].wrapping_add(0x000000B6), p.r[2] as u8);
                p.w16(p.r[16].wrapping_add(0x0000016E), 0u32 as u16);
                p.r[31] = 0x800E0F50;
                p.pc = 0x80111D84;
                return;
            }
            0x800E0F50 => {
                p.cycles += 3;
                p.w32(p.r[16].wrapping_add(0x0000080C), p.r[2]);
                p.pc = 0x800E0FC4;
                return;
            }
            0x800E0F5C => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[31] = 0x800E0F68;
                p.pc = 0x8011D0EC;
                return;
            }
            0x800E0F68 => {
                p.cycles += 4;
                p.r[3] = p.r8(p.r[30].wrapping_add(0x0000001A)) as u32;
                                let b_taken = p.r[3] == 0u32;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E0FDC } else { 0x800E0F78 };
                if b_taken { return; }
            }
            0x800E0F78 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[21].wrapping_add(0x000000A4));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800E0FDC } else { 0x800E0F88 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e0f88(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E0F88 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000086)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E0FDC } else { 0x800E0F98 };
            }
            0x800E0F98 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[2] = 0u32 | 0xF0;
                let b_taken = p.r[3] == p.r[2];
                p.r[4] = p.r[16].wrapping_add(0x0000073C);
                p.pc = if b_taken { 0x800E0FDC } else { 0x800E0FA8 };
            }
            0x800E0FA8 => {
                p.cycles += 6;
                p.r[5] = 0u32 | 0x1;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[16].wrapping_add(0x00000086), p.r[2] as u8);
                p.w16(p.r[16].wrapping_add(0x0000051E), 0u32 as u16);
                p.r[31] = 0x800E0FC0;
                p.pc = 0x80111D84;
                return;
            }
            0x800E0FC0 => {
                p.cycles += 1;
                p.w32(p.r[16].wrapping_add(0x0000084C), p.r[2]);
                p.pc = 0x800E0FC4;
            }
            0x800E0FC4 => {
                p.cycles += 5;
                p.w8(p.r[30].wrapping_add(0x0000001A), 0u32 as u8);
                p.r[2] = p.r32(p.r[22].wrapping_add(0x00000044));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E0FDC } else { 0x800E0FD8 };
            }
            0x800E0FD8 => {
                p.cycles += 1;
                p.w16(p.r[2].wrapping_add(0x0000000C), 0u32 as u16);
                p.pc = 0x800E0FDC;
            }
            0x800E0FDC => {
                p.cycles += 12;
                p.r[7] = p.r8(p.r[29].wrapping_add(0x0000002C)) as u32;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000E)) as u32;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = p.r8(p.r[29].wrapping_add(0x00000038)) as u32;
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[31] = 0x800E100C;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x800E184C;
                return;
            }
            0x800E100C => {
                p.cycles += 2;
                p.w8(p.r[29].wrapping_add(0x00000040), p.r[2] as u8);
                p.pc = 0x800E1794;
                return;
            }
            0x800E1014 => {
                p.cycles += 6;
                p.r[4] = p.r32(p.r[20].wrapping_add(0x00000014));
                                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000118));
                p.r[2] = 0u32 | 0x64;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x800E103C } else { 0x800E102C };
            }
            0x800E102C => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000118));
                p.r[2] = 0u32 | 0x65;
                let b_taken = p.r[3] != p.r[2];
                p.r[8] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E1558 } else { 0x800E103C };
                if b_taken { return; }
            }
            0x800E103C => {
                p.cycles += 5;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000048));
                                p.r[2] = if (p.r[8] as i32) < 4001 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[8] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E1558 } else { 0x800E1050 };
                if b_taken { return; }
            }
            0x800E1050 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000118));
                p.r[31] = 0x800E105C;
                p.r[4] = p.r[4].wrapping_add(0xFFFFFF9C);
                p.pc = 0x80117B20;
                return;
            }
            0x800E105C => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[17].wrapping_add(0x00000020));
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000024));
                p.r[5] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[4] = p.r[6].wrapping_sub(p.r[4]);
                p.r[31] = 0x800E1078;
                p.r[5] = p.r[3].wrapping_sub(p.r[5]);
                p.pc = 0x80140E04;
                return;
            }
            0x800E1078 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[20].wrapping_add(0x00000014));
                                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000118));
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800E1090;
                p.r[4] = p.r[4].wrapping_add(0xFFFFFF9C);
                p.pc = 0x80117AF0;
                return;
            }
            0x800E1090 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.r[31] = 0x800E10A4;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800E10A4 => {
                p.cycles += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[2] = 0u32 | 0xF0;
                let b_taken = p.r[8] == p.r[2];
                p.r[22] = 0u32 | 0x19;
                p.pc = if b_taken { 0x800E14B8 } else { 0x800E10B4 };
                if b_taken { return; }
            }
            0x800E10B4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000024));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E10C8 } else { 0x800E10C4 };
            }
            0x800E10C4 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800E10C8;
            }
            0x800E10C8 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 1707 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[3] as i32) < 341 { 1 } else { 0 };
                p.pc = if b_taken { 0x800E1248 } else { 0x800E10D4 };
                if b_taken { return; }
            }
            0x800E10D4 => {
                p.cycles += 8;
                p.r[2] = 0u32 | 0x1;
                p.w16(p.r[18].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[16] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[19] = 0x51EB0000;
                p.r[19] = p.r[19] | 0x851F;
                p.r[16] = p.r[16] << 16;
                p.r[31] = 0x800E10F4;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.pc = 0x8015531C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e10f4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E10F4 => {
                p.cycles += 18;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.op_mult(p.r[3], p.r[19]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[22] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E1184 } else { 0x800E113C };
            }
            0x800E113C => {
                p.cycles += 2;
                p.r[31] = 0x800E1144;
                p.pc = 0x8015531C;
                return;
            }
            0x800E1144 => {
                p.cycles += 16;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.op_mult(p.r[3], p.r[19]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[2] as u16);
                p.pc = 0x800E1184;
            }
            0x800E1184 => {
                p.cycles += 2;
                p.r[31] = 0x800E118C;
                p.pc = 0x80138888;
                return;
            }
            0x800E118C => {
                p.cycles += 18;
                p.r[3] = 0x300C0000;
                p.r[3] = p.r[3] | 0x301;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[5] = ((p.r[8] as i32) >> 7) as u32;
                p.r[5] = p.r[5].wrapping_sub(p.r[3]);
                p.r[3] = p.r[5] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[4] = p.r[3] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[3] = p.r[3] << 1;
                p.r[3] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[4] as i32) <= 0;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[3]);
                p.pc = if b_taken { 0x800E1210 } else { 0x800E11D4 };
            }
            0x800E11D4 => {
                p.cycles += 15;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r16(p.r[21].wrapping_add(0x00000064)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w16(p.r[17].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x800E13D4;
                return;
            }
            0x800E1210 => {
                p.cycles += 14;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r16(p.r[21].wrapping_add(0x00000064)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w16(p.r[17].wrapping_add(0x00000000), p.r[3] as u16);
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x800E13D4;
                return;
            }
            0x800E1248 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x800E13E4 } else { 0x800E1250 };
                if b_taken { return; }
            }
            0x800E1250 => {
                p.cycles += 3;
                p.w16(p.r[18].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[31] = 0x800E125C;
                p.pc = 0x8015531C;
                return;
            }
            0x800E125C => {
                p.cycles += 10;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[3] as u16);
                p.r[31] = 0x800E1284;
                p.r[22] = 0u32 | 0x4;
                p.pc = 0x80138888;
                return;
            }
            0x800E1284 => {
                p.cycles += 18;
                p.r[3] = 0x300C0000;
                p.r[3] = p.r[3] | 0x301;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[5] = ((p.r[8] as i32) >> 7) as u32;
                p.r[5] = p.r[5].wrapping_sub(p.r[3]);
                p.r[3] = p.r[5] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[4] = p.r[3] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[3] = p.r[3] << 1;
                p.r[3] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[4] as i32) <= 0;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[3]);
                p.pc = if b_taken { 0x800E1308 } else { 0x800E12CC };
            }
            0x800E12CC => {
                p.cycles += 15;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r16(p.r[21].wrapping_add(0x00000064)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w16(p.r[17].wrapping_add(0x00000000), p.r[2] as u16);
                p.pc = 0x800E1338;
            }
            0x800E1308 => {
                p.cycles += 12;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r16(p.r[21].wrapping_add(0x00000064)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w16(p.r[17].wrapping_add(0x00000000), p.r[3] as u16);
                p.pc = 0x800E1338;
            }
            0x800E1338 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[4] = p.r[29].wrapping_add(0x00000024);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800E1350;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800E1350 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000024));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E1364 } else { 0x800E1360 };
            }
            0x800E1360 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800E1364;
            }
            0x800E1364 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 456 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[3] as i32) < 1479 { 1 } else { 0 };
                p.pc = if b_taken { 0x800E13BC } else { 0x800E1370 };
                if b_taken { return; }
            }
            0x800E1370 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E13BC } else { 0x800E1378 };
                if b_taken { return; }
            }
            0x800E1378 => {
                p.cycles += 7;
                p.w8(p.r[30].wrapping_add(0x00000012), p.r[2] as u8);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000040));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.w16(p.r[17].wrapping_add(0x00000002), p.r[2] as u16);
                p.w16(p.r[21].wrapping_add(0x00000020), 0u32 as u16);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E13A4 } else { 0x800E1394 };
                if b_taken { return; }
            }
            0x800E1394 => {
                p.cycles += 4;
                p.w16(p.r[17].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000040));
                p.r[2] = p.r[2].wrapping_add(0x00000400);
                p.pc = 0x800E13B8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e13a4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E13A4 => {
                p.cycles += 5;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w16(p.r[17].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000040));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFC00);
                p.pc = 0x800E13B8;
            }
            0x800E13B8 => {
                p.cycles += 1;
                p.w16(p.r[17].wrapping_add(0x00000004), p.r[2] as u16);
                p.pc = 0x800E13BC;
            }
            0x800E13BC => {
                p.cycles += 5;
                p.r[5] = p.r8(p.r[29].wrapping_add(0x00000038)) as u32;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[6] = 0u32 | 0xA;
                p.r[31] = 0x800E13D0;
                p.r[7] = 0u32 | 0x1;
                p.pc = 0x800E5FFC;
                return;
            }
            0x800E13D0 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x800E13D4;
            }
            0x800E13D4 => {
                p.cycles += 4;
                p.r[8] = 0u32 | 0x1;
                p.w8(p.r[30].wrapping_add(0x00000001), p.r[2] as u8);
                p.w8(p.r[29].wrapping_add(0x00000040), p.r[8] as u8);
                p.pc = 0x800E14B8;
                return;
            }
            0x800E13E4 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000028));
                                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x800E13F8 } else { 0x800E13F4 };
            }
            0x800E13F4 => {
                p.cycles += 1;
                p.r[4] = p.r[4].wrapping_add(0x00000003);
                p.pc = 0x800E13F8;
            }
            0x800E13F8 => {
                p.cycles += 2;
                p.r[31] = 0x800E1400;
                p.r[4] = ((p.r[4] as i32) >> 2) as u32;
                p.pc = 0x8013F260;
                return;
            }
            0x800E1400 => {
                p.cycles += 6;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800E141C } else { 0x800E1418 };
            }
            0x800E1418 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800E141C;
            }
            0x800E141C => {
                p.cycles += 5;
                p.op_mult(p.r[2], p.r[3]);
                p.r[4] = p.r32(p.r[21].wrapping_add(0x000000B8));
                p.r[8] = p.lo;
                let b_taken = (p.r[8] as i32) >= 0;
                p.r[3] = p.r[8].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E1434 } else { 0x800E1430 };
            }
            0x800E1430 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800E1434;
            }
            0x800E1434 => {
                p.cycles += 5;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x800E144C } else { 0x800E1448 };
            }
            0x800E1448 => {
                p.cycles += 1;
                p.on_break(0x800E1448);
                return;
            }
            0x800E144C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E1464 } else { 0x800E1458 };
            }
            0x800E1458 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800E1464 } else { 0x800E1460 };
            }
            0x800E1460 => {
                p.cycles += 1;
                p.on_break(0x800E1460);
                return;
            }
            0x800E1464 => {
                p.cycles += 4;
                p.r[4] = p.lo;
                                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x800E1478 } else { 0x800E1474 };
            }
            0x800E1474 => {
                p.cycles += 1;
                p.r[4] = p.r[4].wrapping_add(0x00000FFF);
                p.pc = 0x800E1478;
            }
            0x800E1478 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[22] = 0u32 | 0x2;
                p.r[2] = ((p.r[4] as i32) >> 12) as u32;
                p.w16(p.r[18].wrapping_add(0x00000004), p.r[2] as u16);
                let b_taken = (p.r[3] as i32) <= 0;
                p.pc = if b_taken { 0x800E149C } else { 0x800E1490 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e1490(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E1490 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[2] = p.r[2].wrapping_add(0x00000071);
                p.pc = 0x800E14A8;
            }
            0x800E149C => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFF8F);
                p.pc = 0x800E14A8;
            }
            0x800E14A8 => {
                p.cycles += 4;
                p.w32(p.r[17].wrapping_add(0x00000034), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[18].wrapping_add(0x00000001), p.r[2] as u8);
                p.w8(p.r[18].wrapping_add(0x00000000), p.r[2] as u8);
                p.pc = 0x800E14B8;
            }
            0x800E14B8 => {
                p.cycles += 4;
                p.r[5] = p.r8(p.r[29].wrapping_add(0x00000038)) as u32;
                                let b_taken = p.r[5] == 0u32;
                p.pc = if b_taken { 0x800E14F8 } else { 0x800E14C8 };
            }
            0x800E14C8 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[31] = 0x800E14D4;
                p.pc = 0x8011D280;
                return;
            }
            0x800E14D4 => {
                p.cycles += 9;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[5] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800E14F8;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x800E5628;
                return;
            }
            0x800E14F8 => {
                p.cycles += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[2] = 0u32 | 0xF0;
                let b_taken = p.r[8] == p.r[2];
                p.pc = if b_taken { 0x800E1520 } else { 0x800E1508 };
            }
            0x800E1508 => {
                p.cycles += 2;
                p.r[31] = 0x800E1510;
                p.pc = 0x80155370;
                return;
            }
            0x800E1510 => {
                p.cycles += 4;
                p.r[2] = p.r[2] & 0x5;
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800E1794 } else { 0x800E1520 };
                if b_taken { return; }
            }
            0x800E1520 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000014));
                                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000118));
                p.r[2] = 0u32 | 0x64;
                let b_taken = p.r[3] != p.r[2];
                p.r[4] = 0u32 | 0x1FB;
                p.pc = if b_taken { 0x800E1544 } else { 0x800E1538 };
            }
            0x800E1538 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x1FA;
                p.r[5] = 0u32 | 0x4;
                p.pc = 0x800E1548;
            }
            0x800E1544 => {
                p.cycles += 1;
                p.r[5] = 0u32 | 0x5;
                p.pc = 0x800E1548;
            }
            0x800E1548 => {
                p.cycles += 2;
                p.r[31] = 0x800E1550;
                p.r[6] = p.r[22].wrapping_add(0u32);
                p.pc = 0x80125118;
                return;
            }
            0x800E1550 => {
                p.cycles += 2;
                p.pc = 0x800E1794;
                return;
            }
            0x800E1558 => {
                p.cycles += 2;
                p.w8(p.r[29].wrapping_add(0x00000040), p.r[8] as u8);
                p.pc = 0x800E1794;
                return;
            }
            0x800E1560 => {
                p.cycles += 21;
                p.w8(p.r[18].wrapping_add(0x00000001), p.r[2] as u8);
                p.w8(p.r[18].wrapping_add(0x00000000), p.r[2] as u8);
                p.w16(p.r[18].wrapping_add(0x00000004), 0u32 as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000018));
                                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w32(p.r[18].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000001C));
                                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w32(p.r[18].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000020));
                                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w32(p.r[18].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E15B8 } else { 0x800E15B4 };
            }
            0x800E15B4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800E15B8;
            }
            0x800E15B8 => {
                p.cycles += 3;
                p.r[2] = if (p.r[8] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E1794 } else { 0x800E15C4 };
                if b_taken { return; }
            }
            0x800E15C4 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000028));
                                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x800E15D8 } else { 0x800E15D4 };
                if b_taken { return; }
            }
            0x800E15D4 => {
                p.cycles += 1;
                p.r[4] = p.r[4].wrapping_add(0x00000003);
                p.pc = 0x800E15D8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e15d8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E15D8 => {
                p.cycles += 2;
                p.r[31] = 0x800E15E0;
                p.r[4] = ((p.r[4] as i32) >> 2) as u32;
                p.pc = 0x8013F260;
                return;
            }
            0x800E15E0 => {
                p.cycles += 6;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800E15FC } else { 0x800E15F8 };
            }
            0x800E15F8 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800E15FC;
            }
            0x800E15FC => {
                p.cycles += 5;
                p.op_mult(p.r[2], p.r[3]);
                p.r[4] = p.r32(p.r[21].wrapping_add(0x000000B8));
                p.r[8] = p.lo;
                let b_taken = (p.r[8] as i32) >= 0;
                p.r[3] = p.r[8].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E1614 } else { 0x800E1610 };
            }
            0x800E1610 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800E1614;
            }
            0x800E1614 => {
                p.cycles += 6;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x800E1630 } else { 0x800E162C };
            }
            0x800E162C => {
                p.cycles += 1;
                p.on_break(0x800E162C);
                return;
            }
            0x800E1630 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E1648 } else { 0x800E163C };
            }
            0x800E163C => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800E1648 } else { 0x800E1644 };
            }
            0x800E1644 => {
                p.cycles += 1;
                p.on_break(0x800E1644);
                return;
            }
            0x800E1648 => {
                p.cycles += 4;
                p.r[3] = p.lo;
                                let b_taken = (p.r[3] as i32) >= 0;
                p.r[2] = ((p.r[3] as i32) >> 12) as u32;
                p.pc = if b_taken { 0x800E1660 } else { 0x800E1658 };
            }
            0x800E1658 => {
                p.cycles += 2;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                p.r[2] = ((p.r[3] as i32) >> 12) as u32;
                p.pc = 0x800E1660;
            }
            0x800E1660 => {
                p.cycles += 20;
                p.w16(p.r[18].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[3] = p.r16(p.r[21].wrapping_add(0x0000007A)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                p.r[3] = 0x3E0F0000;
                p.r[3] = p.r[3] | 0x83E1;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 3) as u32;
                p.r[16] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000038)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E16D4 } else { 0x800E16B0 };
            }
            0x800E16B0 => {
                p.cycles += 9;
                p.r[4] = p.r16(p.r[20].wrapping_add(0x0000001E)) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.r[5] = p.r16(p.r[20].wrapping_add(0x0000001C)) as u32;
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800E16D4;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80125118;
                return;
            }
            0x800E16D4 => {
                p.cycles += 2;
                let b_taken = (p.r[16] as i32) <= 0;
                p.pc = if b_taken { 0x800E1794 } else { 0x800E16DC };
                if b_taken { return; }
            }
            0x800E16DC => {
                p.cycles += 13;
                p.r[3] = p.r32(p.r[20].wrapping_add(0x00000014));
                p.r[5] = p.r16(p.r[20].wrapping_add(0x0000001E)) as u32;
                p.r[6] = p.r16(p.r[20].wrapping_add(0x0000001C)) as u32;
                p.r[7] = p.r[16].wrapping_add(0u32);
                p.r[2] = p.r[17].wrapping_add(0x00000038);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000118));
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[6] = p.r[6] << 16;
                p.r[31] = 0x800E1710;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.pc = 0x800DC65C;
                return;
            }
            0x800E1710 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[21].wrapping_add(0x000000B8));
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = if b_taken { 0x800E1728 } else { 0x800E1724 };
            }
            0x800E1724 => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000003);
                p.pc = 0x800E1728;
            }
            0x800E1728 => {
                p.cycles += 4;
                p.r[2] = ((p.r[3] as i32) >> 2) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E1794 } else { 0x800E1738 };
                if b_taken { return; }
            }
            0x800E1738 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x0000001E)) as u32;
                p.r[3] = 0u32 | 0x1F4;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800E1794 } else { 0x800E1750 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e1750(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E1750 => {
                p.cycles += 7;
                p.w16(p.r[18].wrapping_add(0x00000004), 0u32 as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E1770 } else { 0x800E176C };
            }
            0x800E176C => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000003);
                p.pc = 0x800E1770;
            }
            0x800E1770 => {
                p.cycles += 9;
                p.r[2] = ((p.r[2] as i32) >> 2) as u32;
                p.w16(p.r[18].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000040));
                                p.w16(p.r[18].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000040));
                                p.w16(p.r[18].wrapping_add(0x00000010), p.r[2] as u16);
                p.w16(p.r[18].wrapping_add(0x0000000C), 0u32 as u16);
                p.pc = 0x800E1794;
            }
            0x800E1794 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000040)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E17A8 } else { 0x800E17A4 };
            }
            0x800E17A4 => {
                p.cycles += 1;
                p.w32(p.r[20].wrapping_add(0x00000000), 0u32);
                p.pc = 0x800E17A8;
            }
            0x800E17A8 => {
                p.cycles += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000094));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000090));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000008C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000088));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000084));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000080));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000007C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000074));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000070));
                p.r[29] = p.r[29].wrapping_add(0x00000098);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800E17DC => {
                p.cycles += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000474)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[16].wrapping_add(0x00000474), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000474)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000474)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E1824 } else { 0x800E181C };
            }
            0x800E181C => {
                p.cycles += 2;
                p.r[31] = 0x800E1824;
                p.pc = 0x800EC890;
                return;
            }
            0x800E1824 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000041)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1E;
                p.pc = if b_taken { 0x800E1838 } else { 0x800E1834 };
            }
            0x800E1834 => {
                p.cycles += 1;
                p.w16(p.r[16].wrapping_add(0x00000476), p.r[2] as u16);
                p.pc = 0x800E1838;
            }
            0x800E1838 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800E184C => {
                p.cycles += 19;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFED8);
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000140)) as u32;
                p.w32(p.r[29].wrapping_add(0x00000114), p.r[21]);
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000013C));
                p.w32(p.r[29].wrapping_add(0x00000100), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000110), p.r[20]);
                p.r[20] = p.r[5].wrapping_add(0u32);
                p.r[2] = p.r[20] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000124), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000120), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000011C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000118), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000010C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000108), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000104), p.r[17]);
                p.w8(p.r[29].wrapping_add(0x00000070), 0u32 as u8);
                let b_taken = p.r[2] == 0u32;
                p.w16(p.r[29].wrapping_add(0x00000068), p.r[8] as u16);
                p.pc = if b_taken { 0x800E18D0 } else { 0x800E1898 };
            }
            0x800E1898 => {
                p.cycles += 14;
                p.r[9] = p.r[16].wrapping_add(0x0000009C);
                p.r[8] = p.r[16].wrapping_add(0x00000234);
                p.w32(p.r[29].wrapping_add(0x000000E0), p.r[9]);
                p.w32(p.r[29].wrapping_add(0x000000D0), p.r[8]);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[22] = p.r32(p.r[16].wrapping_add(0x00000090));
                p.r[9] = p.r[16].wrapping_add(0x000005A4);
                p.w32(p.r[29].wrapping_add(0x000000F0), p.r[9]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[30] = p.r[16].wrapping_add(0x0000014C);
                p.r[23] = p.r[16].wrapping_add(0x000006DC);
                p.r[17] = p.r[16].wrapping_add(0x000007C8);
                p.w32(p.r[29].wrapping_add(0x000000B0), 0u32);
                p.pc = 0x800E1908;
            }
            0x800E18D0 => {
                p.cycles += 14;
                p.r[8] = p.r[16].wrapping_add(0x0000006C);
                p.r[30] = p.r[16].wrapping_add(0x000004FC);
                p.r[9] = p.r[16].wrapping_add(0x000000D8);
                p.w32(p.r[29].wrapping_add(0x000000E0), p.r[8]);
                p.w32(p.r[29].wrapping_add(0x000000D0), p.r[9]);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[22] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[23] = p.r[16].wrapping_add(0x0000071C);
                p.r[8] = p.r[16].wrapping_add(0x000005E4);
                p.r[9] = p.r[16].wrapping_add(0x00000034);
                p.w32(p.r[29].wrapping_add(0x000000F0), p.r[8]);
                p.w32(p.r[29].wrapping_add(0x000000B0), p.r[9]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = 0x800E1908;
            }
            0x800E1908 => {
                p.cycles += 9;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000080), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000090), p.r[2]);
                p.r[2] = p.r[7] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x0000009C);
                p.pc = if b_taken { 0x800E1980 } else { 0x800E192C };
            }
            0x800E192C => {
                p.cycles += 13;
                p.r[9] = p.r[6].wrapping_add(0x0000014C);
                p.w32(p.r[29].wrapping_add(0x000000E8), p.r[8]);
                p.r[8] = p.r[6].wrapping_add(0x00000234);
                p.w32(p.r[29].wrapping_add(0x000000C0), p.r[9]);
                p.r[9] = p.r[6].wrapping_add(0x000006DC);
                p.w32(p.r[29].wrapping_add(0x000000D8), p.r[8]);
                p.w32(p.r[29].wrapping_add(0x000000C8), p.r[9]);
                p.r[2] = p.r16(p.r[6].wrapping_add(0x00000000)) as u32;
                p.r[8] = p.r[6].wrapping_add(0x000005A4);
                p.w32(p.r[29].wrapping_add(0x000000F8), p.r[8]);
                p.r[3] = p.r16(p.r[6].wrapping_add(0x00000004)) as u32;
                p.w32(p.r[29].wrapping_add(0x000000B8), 0u32);
                p.pc = 0x800E19B8;
            }
            0x800E1960 => {
                p.cycles += 4;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000D0));
                p.r[2] = p.r[5].wrapping_add(0x00000274);
                p.r[18] = p.r[9].wrapping_add(p.r[2]);
                p.pc = 0x800E1A04;
                return;
            }
            0x800E1970 => {
                p.cycles += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000D8));
                p.r[2] = p.r[5].wrapping_add(0x00000274);
                p.r[19] = p.r[8].wrapping_add(p.r[2]);
                p.pc = 0x800E1A38;
                return;
            }
            0x800E1980 => {
                p.cycles += 14;
                p.r[9] = p.r[6].wrapping_add(0x0000006C);
                p.r[8] = p.r[6].wrapping_add(0x000004FC);
                p.w32(p.r[29].wrapping_add(0x000000E8), p.r[9]);
                p.r[9] = p.r[6].wrapping_add(0x000000D8);
                p.w32(p.r[29].wrapping_add(0x000000C0), p.r[8]);
                p.r[8] = p.r[6].wrapping_add(0x0000071C);
                p.w32(p.r[29].wrapping_add(0x000000D8), p.r[9]);
                p.w32(p.r[29].wrapping_add(0x000000C8), p.r[8]);
                p.r[2] = p.r16(p.r[6].wrapping_add(0x00000004)) as u32;
                p.r[9] = p.r[6].wrapping_add(0x000005E4);
                p.w32(p.r[29].wrapping_add(0x000000F8), p.r[9]);
                p.r[3] = p.r16(p.r[6].wrapping_add(0x00000006)) as u32;
                p.r[8] = p.r[6].wrapping_add(0x00000034);
                p.w32(p.r[29].wrapping_add(0x000000B8), p.r[8]);
                p.pc = 0x800E19B8;
            }
            0x800E19B8 => {
                p.cycles += 11;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000088), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000098), p.r[3]);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000D0));
                p.r[3] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000000D0));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[18] = p.r[9].wrapping_add(0x00000328);
                p.pc = 0x800E19E4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e19e4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E19E4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000274)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000024);
                p.pc = if b_taken { 0x800E1960 } else { 0x800E19F4 };
                if b_taken { return; }
            }
            0x800E19F4 => {
                p.cycles += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x00000024);
                p.pc = if b_taken { 0x800E19E4 } else { 0x800E1A04 };
                if p.cycles >= p.next_event { return; }
            }
            0x800E1A04 => {
                p.cycles += 5;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000D8));
                p.r[3] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000000D8));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[19] = p.r[8].wrapping_add(0x00000328);
                p.pc = 0x800E1A18;
            }
            0x800E1A18 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000274)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000024);
                p.pc = if b_taken { 0x800E1970 } else { 0x800E1A28 };
                if b_taken { return; }
            }
            0x800E1A28 => {
                p.cycles += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x00000024);
                p.pc = if b_taken { 0x800E1A18 } else { 0x800E1A38 };
                if p.cycles >= p.next_event { return; }
            }
            0x800E1A38 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[30].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E1AEC } else { 0x800E1A48 };
            }
            0x800E1A48 => {
                p.cycles += 6;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000E0));
                                p.r[2] = p.r8(p.r[9].wrapping_add(0x00000014)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[8] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E1A68 } else { 0x800E1A60 };
            }
            0x800E1A60 => {
                p.cycles += 2;
                p.w8(p.r[29].wrapping_add(0x00000070), p.r[8] as u8);
                p.pc = 0x800E1B08;
                return;
            }
            0x800E1A68 => {
                p.cycles += 3;
                p.r[2] = if p.r[21] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E1A84 } else { 0x800E1A74 };
            }
            0x800E1A74 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x4;
                let b_taken = p.r[21] != p.r[2];
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800E1A84 } else { 0x800E1A80 };
            }
            0x800E1A80 => {
                p.cycles += 1;
                p.r[3] = 0u32 | 0x1;
                p.pc = 0x800E1A84;
            }
            0x800E1A84 => {
                p.cycles += 6;
                p.r[2] = p.r[21].wrapping_add(0xFFFFFFFE);
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r[3] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] & 0xFF;
                p.pc = if b_taken { 0x800E1AB4 } else { 0x800E1A9C };
            }
            0x800E1A9C => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[23].wrapping_add(0x0000001A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                p.pc = if b_taken { 0x800E1AD0 } else { 0x800E1AB0 };
            }
            0x800E1AB0 => {
                p.cycles += 1;
                p.r[2] = p.r[4] & 0xFF;
                p.pc = 0x800E1AB4;
            }
            0x800E1AB4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E1B08 } else { 0x800E1ABC };
                if b_taken { return; }
            }
            0x800E1ABC => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[23].wrapping_add(0x0000001A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E1B08 } else { 0x800E1AD0 };
                if b_taken { return; }
            }
            0x800E1AD0 => {
                p.cycles += 5;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[20] & 0xFF;
                p.r[31] = 0x800E1AE4;
                p.r[7] = p.r[7] & 0xFF;
                p.pc = 0x800E6D14;
                return;
            }
            0x800E1AE4 => {
                p.cycles += 2;
                p.r[2] = p.r[2] & 0xFF;
                p.pc = 0x800E1AF8;
            }
            0x800E1AEC => {
                p.cycles += 3;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000E8));
                                p.r[2] = p.r8(p.r[8].wrapping_add(0x00000015)) as u32;
                p.pc = 0x800E1AF8;
            }
            0x800E1AF8 => {
                p.cycles += 3;
                                let b_taken = p.r[2] == 0u32;
                p.r[9] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E1B08 } else { 0x800E1B04 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e1b04(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E1B04 => {
                p.cycles += 1;
                p.w8(p.r[29].wrapping_add(0x00000070), p.r[9] as u8);
                p.pc = 0x800E1B08;
            }
            0x800E1B08 => {
                p.cycles += 2;
                p.r[31] = 0x800E1B10;
                p.pc = 0x8011D5F4;
                return;
            }
            0x800E1B10 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) > 0;
                p.r[2] = 0u32 | 0xC0;
                p.pc = if b_taken { 0x800E1B9C } else { 0x800E1B18 };
            }
            0x800E1B18 => {
                p.cycles += 2;
                let b_taken = p.r[22] != p.r[2];
                p.r[2] = if p.r[21] < 0x00000002 { 1 } else { 0 };
                p.pc = if b_taken { 0x800E1B9C } else { 0x800E1B20 };
            }
            0x800E1B20 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x4;
                p.pc = if b_taken { 0x800E1B30 } else { 0x800E1B28 };
            }
            0x800E1B28 => {
                p.cycles += 2;
                let b_taken = p.r[21] != p.r[2];
                p.pc = if b_taken { 0x800E1B9C } else { 0x800E1B30 };
            }
            0x800E1B30 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[23].wrapping_add(0x0000001A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800E1B9C } else { 0x800E1B44 };
            }
            0x800E1B44 => {
                p.cycles += 2;
                let b_taken = p.r[17] == 0u32;
                p.pc = if b_taken { 0x800E1B9C } else { 0x800E1B4C };
            }
            0x800E1B4C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000048));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E1B9C } else { 0x800E1B5C };
            }
            0x800E1B5C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E1B9C } else { 0x800E1B6C };
            }
            0x800E1B6C => {
                p.cycles += 2;
                p.r[31] = 0x800E1B74;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8010EEA8;
                return;
            }
            0x800E1B74 => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000048));
                p.r[3] = 0u32 | 0x1;
                p.w8(p.r[2].wrapping_add(0x0000000B), p.r[3] as u8);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000048));
                                p.w8(p.r[2].wrapping_add(0x00000000), p.r[3] as u8);
                p.r[2] = p.r[20] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E1B9C } else { 0x800E1B98 };
            }
            0x800E1B98 => {
                p.cycles += 1;
                p.w8(p.r[16].wrapping_add(0x00000458), p.r[3] as u8);
                p.pc = 0x800E1B9C;
            }
            0x800E1B9C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000070)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E2D90 } else { 0x800E1BAC };
                if b_taken { return; }
            }
            0x800E1BAC => {
                p.cycles += 8;
                p.w16(p.r[18].wrapping_add(0x0000000C), 0u32 as u16);
                p.w16(p.r[19].wrapping_add(0x0000000C), 0u32 as u16);
                p.r[2] = p.r16(p.r[23].wrapping_add(0x0000001A)) as u32;
                p.r[3] = p.r32(p.r[30].wrapping_add(0x000000B4));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E1BD0 } else { 0x800E1BCC };
            }
            0x800E1BCC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800E1BD0;
            }
            0x800E1BD0 => {
                p.cycles += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800E1BE8 } else { 0x800E1BDC };
            }
            0x800E1BDC => {
                p.cycles += 3;
                p.r[22] = p.r32(p.r[23].wrapping_add(0x000000C4));
                p.pc = 0x800E1BEC;
            }
            0x800E1BE8 => {
                p.cycles += 1;
                p.r[22] = p.r32(p.r[23].wrapping_add(0x00000034));
                p.pc = 0x800E1BEC;
            }
            0x800E1BEC => {
                p.cycles += 8;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000C8));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000C0));
                p.r[2] = p.r16(p.r[8].wrapping_add(0x0000001A)) as u32;
                p.r[3] = p.r32(p.r[9].wrapping_add(0x000000B4));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E1C10 } else { 0x800E1C0C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

