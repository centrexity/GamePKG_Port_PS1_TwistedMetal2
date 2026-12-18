// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800DCF40 {
        if v_pc >= 0x800DC45C && v_pc <= 0x800DC6F8 { f_800dc45c(p); return; }
        if v_pc >= 0x800DC708 && v_pc <= 0x800DC7E8 { f_800dc708(p); return; }
        if v_pc >= 0x800DC7F0 && v_pc <= 0x800DC90C { f_800dc7f0(p); return; }
        if v_pc >= 0x800DC914 && v_pc <= 0x800DCA68 { f_800dc914(p); return; }
        if v_pc >= 0x800DCA70 && v_pc <= 0x800DCB60 { f_800dca70(p); return; }
        if v_pc >= 0x800DCB78 && v_pc <= 0x800DCC74 { f_800dcb78(p); return; }
        if v_pc >= 0x800DCC7C && v_pc <= 0x800DCDA0 { f_800dcc7c(p); return; }
        if v_pc >= 0x800DCDB0 && v_pc <= 0x800DCF30 { f_800dcdb0(p); return; }
    } else {
        if v_pc >= 0x800DCF40 && v_pc <= 0x800DD064 { f_800dcf40(p); return; }
        if v_pc >= 0x800DD078 && v_pc <= 0x800DD1AC { f_800dd078(p); return; }
        if v_pc >= 0x800DD1C0 && v_pc <= 0x800DD358 { f_800dd1c0(p); return; }
        if v_pc >= 0x800DD36C && v_pc <= 0x800DD480 { f_800dd36c(p); return; }
        if v_pc >= 0x800DD494 && v_pc <= 0x800DD620 { f_800dd494(p); return; }
        if v_pc >= 0x800DD634 && v_pc <= 0x800DD7A8 { f_800dd634(p); return; }
        if v_pc >= 0x800DD7AC && v_pc <= 0x800DD8BC { f_800dd7ac(p); return; }
        if v_pc >= 0x800DD8C0 && v_pc <= 0x800DDA14 { f_800dd8c0(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800dc45c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DC45C => {
                p.cycles += 48;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[3] = 0u32 | 0x5;
                p.r[2] = 0u32 | 0x28;
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00001DFB), p.r[3] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00001DFF), p.r[2] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00001E13), p.r[3] as u8);
                p.r[3] = 0u32 | 0x140;
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00001E17), p.r[2] as u8);
                p.r[2] = 0u32 | 0xF0;
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0x00001DF8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00001DFC), p.r[5] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00001DFD), p.r[6] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00001DFE), p.r[7] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00001E14), p.r[5] as u8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00001E15), p.r[6] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00001E16), p.r[7] as u8);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00001E00), 0u32 as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00001E02), 0u32 as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00001E04), p.r[3] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00001E06), 0u32 as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00001E08), 0u32 as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00001E0A), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00001E0C), p.r[3] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00001E0E), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00001E18), 0u32 as u16);
                p.pc = 0x800DC51C;
            }
            0x800DC51C => {
                p.cycles += 16;
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00001E1A), 0u32 as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00001E1C), p.r[3] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00001E1E), 0u32 as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00001E20), 0u32 as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00001E22), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00001E24), p.r[3] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00001E26), p.r[2] as u16);
                p.r[31] = 0x800DC55C;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80144C54;
                return;
            }
            0x800DC55C => {
                p.cycles += 2;
                p.r[31] = 0x800DC564;
                p.pc = 0x800D1C18;
                return;
            }
            0x800DC564 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16] << 1;
                p.pc = if b_taken { 0x800DC578 } else { 0x800DC56C };
            }
            0x800DC56C => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x0000008C), p.r[2]);
                p.pc = 0x800DC57C;
            }
            0x800DC578 => {
                p.cycles += 1;
                p.w32(p.r[28].wrapping_add(0x0000008C), p.r[16]);
                p.pc = 0x800DC57C;
            }
            0x800DC57C => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800DC590 => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000064));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = p.r[2] << 1;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[5] = p.r[5] << 3;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00001DF8);
                p.r[31] = 0x800DC5B8;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.pc = 0x80144BA0;
                return;
            }
            0x800DC5B8 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000008C));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[28].wrapping_add(0x0000008C), p.r[2]);
                p.r[2] = if (p.r[2] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DC64C } else { 0x800DC5D4 };
            }
            0x800DC5D4 => {
                p.cycles += 30;
                p.r[2] = 0x80180000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00001DFC)) as u32;
                p.r[6] = 0x80180000;
                p.r[6] = p.r8(p.r[6].wrapping_add(0x00001DFD)) as u32;
                p.r[5] = 0x80180000;
                p.r[5] = p.r8(p.r[5].wrapping_add(0x00001DFE)) as u32;
                p.r[4] = p.r[2] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.r[4] = ((p.r[4] as i32) >> 2) as u32;
                p.r[3] = p.r[6] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[6]);
                p.r[3] = p.r[3].wrapping_add(0x00000080);
                p.r[3] = ((p.r[3] as i32) >> 2) as u32;
                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2].wrapping_add(0x00000080);
                p.r[2] = ((p.r[2] as i32) >> 2) as u32;
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00001DFC), p.r[4] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00001DFD), p.r[3] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00001DFE), p.r[2] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00001E14), p.r[4] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00001E15), p.r[3] as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00001E16), p.r[2] as u8);
                p.pc = 0x800DC64C;
            }
            0x800DC64C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800DC65C => {
                p.cycles += 19;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[22]);
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[21]);
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[20]);
                p.r[20] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[19]);
                p.r[19] = p.r[7].wrapping_add(0u32);
                p.r[5] = p.r[29].wrapping_add(0x00000028);
                p.r[6] = p.r[29].wrapping_add(0x0000002C);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[18]);
                p.r[31] = 0x800DC6A8;
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.pc = 0x8011D2C8;
                return;
            }
            0x800DC6A8 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[18] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x800DC6F8 } else { 0x800DC6B4 };
            }
            0x800DC6B4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000028)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DC6DC } else { 0x800DC6C4 };
            }
            0x800DC6C4 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[31] = 0x800DC6D0;
                p.pc = 0x8011CEE8;
                return;
            }
            0x800DC6D0 => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000004)) as u32;
                p.r[2] = p.r[2] << 16;
                p.pc = 0x800DC6F4;
            }
            0x800DC6DC => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[31] = 0x800DC6E8;
                p.pc = 0x8011D0EC;
                return;
            }
            0x800DC6E8 => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.pc = 0x800DC6F4;
            }
            0x800DC6F4 => {
                p.cycles += 1;
                p.r[18] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x800DC6F8;
            }
            0x800DC6F8 => {
                p.cycles += 4;
                p.r[2] = p.r[16].wrapping_add(0xFFFFFE0C);
                p.r[2] = if p.r[2] < 0x0000157C { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16].wrapping_add(0xFFFFF251);
                p.pc = if b_taken { 0x800DC748 } else { 0x800DC708 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dc708(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DC708 => {
                p.cycles += 3;
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800DC75C } else { 0x800DC714 };
            }
            0x800DC714 => {
                p.cycles += 2;
                p.r[31] = 0x800DC71C;
                p.pc = 0x801250CC;
                return;
            }
            0x800DC71C => {
                p.cycles += 11;
                p.r[3] = p.r[16] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[16]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[3].wrapping_add(0xFFFFD8F0)) as u32;
                p.r[3] = p.r16(p.r[3].wrapping_add(0xFFFFD8F2)) as u32;
                p.r[16] = 0u32 | 0x8;
                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[20] = ((p.r[3] as i32) >> 16) as u32;
                p.pc = 0x800DC748;
            }
            0x800DC748 => {
                p.cycles += 4;
                p.r[2] = p.r[16].wrapping_add(0xFFFFF251);
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 6000 { 1 } else { 0 };
                p.pc = if b_taken { 0x800DC760 } else { 0x800DC758 };
            }
            0x800DC758 => {
                p.cycles += 1;
                p.r[17] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800DC75C;
            }
            0x800DC75C => {
                p.cycles += 1;
                p.r[2] = if (p.r[16] as i32) < 6000 { 1 } else { 0 };
                p.pc = 0x800DC760;
            }
            0x800DC760 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x800DC778 } else { 0x800DC768 };
            }
            0x800DC768 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0xFFFFE890);
                p.r[31] = 0x800DC774;
                p.r[5] = p.r[21].wrapping_add(0u32);
                p.pc = 0x80127228;
                return;
            }
            0x800DC774 => {
                p.cycles += 1;
                p.r[2] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.pc = 0x800DC778;
            }
            0x800DC778 => {
                p.cycles += 3;
                p.r[2] = if p.r[2] < 0x00000063 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x8;
                p.pc = if b_taken { 0x800DC7B4 } else { 0x800DC784 };
            }
            0x800DC784 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.pc = if b_taken { 0x800DC7B4 } else { 0x800DC78C };
            }
            0x800DC78C => {
                p.cycles += 2;
                p.r[31] = 0x800DC794;
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x8013FE04;
                return;
            }
            0x800DC794 => {
                p.cycles += 6;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[18]);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[31] = 0x800DC7AC;
                p.r[7] = 0u32 | 0x1;
                p.pc = 0x800E5628;
                return;
            }
            0x800DC7AC => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x800DC860;
                return;
            }
            0x800DC7B4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[17] as i32) < 521 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[17] as i32) < 519 { 1 } else { 0 };
                p.pc = if b_taken { 0x800DC7F0 } else { 0x800DC7C0 };
                if b_taken { return; }
            }
            0x800DC7C0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[17] as i32) < 3005 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800DC860 } else { 0x800DC7CC };
                if b_taken { return; }
            }
            0x800DC7CC => {
                p.cycles += 3;
                p.r[2] = if (p.r[17] as i32) < 3007 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[17] as i32) < 3505 { 1 } else { 0 };
                p.pc = if b_taken { 0x800DC828 } else { 0x800DC7D8 };
                if b_taken { return; }
            }
            0x800DC7D8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[17] as i32) < 3503 { 1 } else { 0 };
                p.pc = if b_taken { 0x800DC854 } else { 0x800DC7E0 };
                if b_taken { return; }
            }
            0x800DC7E0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800DC860 } else { 0x800DC7E8 };
                if b_taken { return; }
            }
            0x800DC7E8 => {
                p.cycles += 2;
                p.r[4] = p.r[16].wrapping_add(0xFFFFF251);
                p.pc = 0x800DC838;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dc7f0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DC7F0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[17] as i32) < 511 { 1 } else { 0 };
                p.pc = if b_taken { 0x800DC808 } else { 0x800DC7F8 };
            }
            0x800DC7F8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[17] as i32) < 500 { 1 } else { 0 };
                p.pc = if b_taken { 0x800DC854 } else { 0x800DC800 };
            }
            0x800DC800 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800DC860 } else { 0x800DC808 };
            }
            0x800DC808 => {
                p.cycles += 3;
                p.r[2] = if (p.r[22] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800DC85C } else { 0x800DC814 };
            }
            0x800DC814 => {
                p.cycles += 3;
                p.r[5] = p.r[20].wrapping_add(0u32);
                p.r[31] = 0x800DC820;
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80125118;
                return;
            }
            0x800DC820 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x800DC860;
            }
            0x800DC828 => {
                p.cycles += 2;
                p.r[31] = 0x800DC830;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x800D6140;
                return;
            }
            0x800DC830 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x800DC860;
            }
            0x800DC838 => {
                p.cycles += 5;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[19] << 16;
                p.r[31] = 0x800DC84C;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80128140;
                return;
            }
            0x800DC84C => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x800DC860;
            }
            0x800DC854 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x800DC860;
            }
            0x800DC85C => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x800DC860;
            }
            0x800DC860 => {
                p.cycles += 11;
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
            0x800DC88C => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.r[4] = p.r[17].wrapping_add(0x0000014C);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x800DC8A8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x800FF878;
                return;
            }
            0x800DC8A8 => {
                p.cycles += 2;
                p.r[31] = 0x800DC8B0;
                p.pc = 0x8015532C;
                return;
            }
            0x800DC8B0 => {
                p.cycles += 6;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000160)) as u32;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                let b_taken = p.r[3] == p.r[4];
                p.pc = if b_taken { 0x800DC9E0 } else { 0x800DC8C8 };
                if b_taken { return; }
            }
            0x800DC8C8 => {
                p.cycles += 13;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x000006E6)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000160)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x800DC900 } else { 0x800DC8FC };
            }
            0x800DC8FC => {
                p.cycles += 1;
                p.on_break(0x800DC8FC);
                return;
            }
            0x800DC900 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800DC918 } else { 0x800DC90C };
                if b_taken { return; }
            }
            0x800DC90C => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800DC918 } else { 0x800DC914 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dc914(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DC914 => {
                p.cycles += 1;
                p.on_break(0x800DC914);
                return;
            }
            0x800DC918 => {
                p.cycles += 16;
                p.r[2] = p.lo;
                                p.w16(p.r[17].wrapping_add(0x000006E6), p.r[2] as u16);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x000006DC)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000160)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x800DC95C } else { 0x800DC958 };
            }
            0x800DC958 => {
                p.cycles += 1;
                p.on_break(0x800DC958);
                return;
            }
            0x800DC95C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800DC974 } else { 0x800DC968 };
            }
            0x800DC968 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800DC974 } else { 0x800DC970 };
            }
            0x800DC970 => {
                p.cycles += 1;
                p.on_break(0x800DC970);
                return;
            }
            0x800DC974 => {
                p.cycles += 16;
                p.r[2] = p.lo;
                                p.w16(p.r[17].wrapping_add(0x000006DC), p.r[2] as u16);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x000006F0)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000160)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x800DC9B8 } else { 0x800DC9B4 };
            }
            0x800DC9B4 => {
                p.cycles += 1;
                p.on_break(0x800DC9B4);
                return;
            }
            0x800DC9B8 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800DC9D0 } else { 0x800DC9C4 };
            }
            0x800DC9C4 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800DC9D0 } else { 0x800DC9CC };
            }
            0x800DC9CC => {
                p.cycles += 1;
                p.on_break(0x800DC9CC);
                return;
            }
            0x800DC9D0 => {
                p.cycles += 4;
                p.r[2] = p.lo;
                                p.w16(p.r[17].wrapping_add(0x000006F0), p.r[2] as u16);
                p.w16(p.r[17].wrapping_add(0x00000160), p.r[4] as u16);
                p.pc = 0x800DC9E0;
            }
            0x800DC9E0 => {
                p.cycles += 6;
                p.w16(p.r[17].wrapping_add(0x00000242), 0u32 as u16);
                p.w8(p.r[17].wrapping_add(0x000000A5), 0u32 as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000A9)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DCA50 } else { 0x800DC9F8 };
            }
            0x800DC9F8 => {
                p.cycles += 2;
                p.r[31] = 0x800DCA00;
                p.pc = 0x8015531C;
                return;
            }
            0x800DCA00 => {
                p.cycles += 9;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000166)) as u32;
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[17].wrapping_add(0x00000166), p.r[3] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000166)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                p.pc = if b_taken { 0x800DCA50 } else { 0x800DCA24 };
            }
            0x800DCA24 => {
                p.cycles += 7;
                p.w8(p.r[17].wrapping_add(0x000000A9), 0u32 as u8);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000168)) as u32;
                p.r[3] = 0u32 | 0x1;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800DCA50 } else { 0x800DCA40 };
            }
            0x800DCA40 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000090));
                p.r[31] = 0x800DCA4C;
                p.r[5] = 0u32 | 0x3;
                p.pc = 0x80124C00;
                return;
            }
            0x800DCA4C => {
                p.cycles += 1;
                p.w16(p.r[17].wrapping_add(0x00000168), 0u32 as u16);
                p.pc = 0x800DCA50;
            }
            0x800DCA50 => {
                p.cycles += 6;
                p.r[16] = p.r16(p.r[17].wrapping_add(0x000006E6)) as u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x1;
                p.r[16] = p.r[16] << 16;
                p.r[31] = 0x800DCA68;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.pc = 0x800DD304;
                return;
            }
            0x800DCA68 => {
                p.cycles += 2;
                p.r[31] = 0x800DCA70;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800DF770;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dca70(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DCA70 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000006E6)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.w32(p.r[17].wrapping_add(0x0000008C), p.r[2]);
                p.r[31] = 0x800DCA90;
                p.pc = 0x801551E8;
                return;
            }
            0x800DCA90 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800DCA9C;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x800EF5D0;
                return;
            }
            0x800DCA9C => {
                p.cycles += 2;
                p.r[31] = 0x800DCAA4;
                p.pc = 0x801551E8;
                return;
            }
            0x800DCAA4 => {
                p.cycles += 2;
                p.r[31] = 0x800DCAAC;
                p.pc = 0x801551E8;
                return;
            }
            0x800DCAAC => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800DCAB8;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x800EC994;
                return;
            }
            0x800DCAB8 => {
                p.cycles += 2;
                p.r[31] = 0x800DCAC0;
                p.pc = 0x801551E8;
                return;
            }
            0x800DCAC0 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800DCACC;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x800E6B78;
                return;
            }
            0x800DCACC => {
                p.cycles += 2;
                p.r[31] = 0x800DCAD4;
                p.pc = 0x8011EDAC;
                return;
            }
            0x800DCAD4 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x4;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x800DCAFC } else { 0x800DCAE0 };
            }
            0x800DCAE0 => {
                p.cycles += 2;
                p.r[31] = 0x800DCAE8;
                p.pc = 0x8011EDAC;
                return;
            }
            0x800DCAE8 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x2;
                let b_taken = p.r[2] == p.r[3];
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800DCAFC } else { 0x800DCAF4 };
            }
            0x800DCAF4 => {
                p.cycles += 2;
                p.r[31] = 0x800DCAFC;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x800F0450;
                return;
            }
            0x800DCAFC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000B0)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800DCB14 } else { 0x800DCB0C };
            }
            0x800DCB0C => {
                p.cycles += 2;
                p.r[31] = 0x800DCB14;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x800F39D0;
                return;
            }
            0x800DCB14 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800DCB20;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x800E5134;
                return;
            }
            0x800DCB20 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000810));
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800DCBD4 } else { 0x800DCB30 };
                if b_taken { return; }
            }
            0x800DCB30 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000810));
                                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DCB88 } else { 0x800DCB48 };
                if b_taken { return; }
            }
            0x800DCB48 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DCB60 } else { 0x800DCB58 };
            }
            0x800DCB58 => {
                p.cycles += 2;
                p.r[31] = 0x800DCB60;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x800F4058;
                return;
            }
            0x800DCB60 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000810));
                                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800DCBD0 } else { 0x800DCB78 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dcb78(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DCB78 => {
                p.cycles += 2;
                p.r[31] = 0x800DCB80;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x800F4CC0;
                return;
            }
            0x800DCB80 => {
                p.cycles += 2;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800DCBD4;
            }
            0x800DCB88 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800DCBD4 } else { 0x800DCB98 };
            }
            0x800DCB98 => {
                p.cycles += 8;
                p.r[4] = p.r16(p.r[3].wrapping_add(0x0000000E)) as u32;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000710));
                p.r[6] = 0u32 | 0x1;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800DCBB8;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x800F5D20;
                return;
            }
            0x800DCBB8 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000810));
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w16(p.r[3].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000810));
                                p.w8(p.r[2].wrapping_add(0x00000007), 0u32 as u8);
                p.pc = 0x800DCBD0;
            }
            0x800DCBD0 => {
                p.cycles += 1;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800DCBD4;
            }
            0x800DCBD4 => {
                p.cycles += 2;
                p.r[31] = 0x800DCBDC;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x800F0944;
                return;
            }
            0x800DCBDC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000009C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800DCBF4 } else { 0x800DCBEC };
            }
            0x800DCBEC => {
                p.cycles += 2;
                p.r[31] = 0x800DCBF4;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x800E75F4;
                return;
            }
            0x800DCBF4 => {
                p.cycles += 5;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x000006E6)) as u32;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000090));
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800DCC08;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80114B70;
                return;
            }
            0x800DCC08 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000009D)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800DCC28 } else { 0x800DCC18 };
            }
            0x800DCC18 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0x000006DC);
                p.r[31] = 0x800DCC24;
                p.r[5] = p.r[17].wrapping_add(0x0000009C);
                p.pc = 0x800DF990;
                return;
            }
            0x800DCC24 => {
                p.cycles += 1;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800DCC28;
            }
            0x800DCC28 => {
                p.cycles += 2;
                p.r[31] = 0x800DCC30;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x800DF3EC;
                return;
            }
            0x800DCC30 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800DCC3C;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x800DF594;
                return;
            }
            0x800DCC3C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000BB)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800DCC74 } else { 0x800DCC4C };
            }
            0x800DCC4C => {
                p.cycles += 2;
                p.r[31] = 0x800DCC54;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x8011EC0C;
                return;
            }
            0x800DCC54 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000704));
                                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800DCCC0 } else { 0x800DCC68 };
                if b_taken { return; }
            }
            0x800DCC68 => {
                p.cycles += 3;
                p.w8(p.r[17].wrapping_add(0x000000BB), p.r[2] as u8);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800DCCC4;
                return;
            }
            0x800DCC74 => {
                p.cycles += 2;
                p.r[31] = 0x800DCC7C;
                p.pc = 0x8011ECC4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dcc7c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DCC7C => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000704));
                                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x800DCC9C } else { 0x800DCC90 };
            }
            0x800DCC90 => {
                p.cycles += 3;
                p.w32(p.r[17].wrapping_add(0x000001F0), p.r[2]);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800DCCC4;
            }
            0x800DCC9C => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800DCCA8;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x8011EC0C;
                return;
            }
            0x800DCCA8 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000704));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800DCCC4 } else { 0x800DCCBC };
            }
            0x800DCCBC => {
                p.cycles += 1;
                p.w8(p.r[17].wrapping_add(0x000000BB), 0u32 as u8);
                p.pc = 0x800DCCC0;
            }
            0x800DCCC0 => {
                p.cycles += 1;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800DCCC4;
            }
            0x800DCCC4 => {
                p.cycles += 2;
                p.r[31] = 0x800DCCCC;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80114F24;
                return;
            }
            0x800DCCCC => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800DCCD8;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x8010388C;
                return;
            }
            0x800DCCD8 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800DCCE4;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x800DFA20;
                return;
            }
            0x800DCCE4 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800DCCF0;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x800DE4E8;
                return;
            }
            0x800DCCF0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000001E8));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DCD14 } else { 0x800DCD00 };
            }
            0x800DCD00 => {
                p.cycles += 4;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000090));
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800DCD10;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x800FD550;
                return;
            }
            0x800DCD10 => {
                p.cycles += 1;
                p.w32(p.r[17].wrapping_add(0x000001E8), 0u32);
                p.pc = 0x800DCD14;
            }
            0x800DCD14 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000C1)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DCEB4 } else { 0x800DCD24 };
                if b_taken { return; }
            }
            0x800DCD24 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000001DE)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DCD3C } else { 0x800DCD38 };
            }
            0x800DCD38 => {
                p.cycles += 1;
                p.w16(p.r[17].wrapping_add(0x000001DE), 0u32 as u16);
                p.pc = 0x800DCD3C;
            }
            0x800DCD3C => {
                p.cycles += 2;
                p.r[31] = 0x800DCD44;
                p.pc = 0x8015531C;
                return;
            }
            0x800DCD44 => {
                p.cycles += 11;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x000001DE)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[17].wrapping_add(0x000001DE), p.r[3] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000001DE)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 361 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DCF08 } else { 0x800DCD70 };
                if b_taken { return; }
            }
            0x800DCD70 => {
                p.cycles += 12;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000001E0)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[17].wrapping_add(0x000001E0), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000001E0)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000001E0)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DCEA8 } else { 0x800DCDA0 };
                if b_taken { return; }
            }
            0x800DCDA0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000007C8));
                                let b_taken = p.r[2] != 0u32;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800DCE24 } else { 0x800DCDB0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dcdb0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DCDB0 => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000007EC)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x000007EA)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) > 0;
                p.pc = if b_taken { 0x800DCDE4 } else { 0x800DCDD4 };
            }
            0x800DCDD4 => {
                p.cycles += 2;
                p.r[31] = 0x800DCDDC;
                p.pc = 0x800D1C18;
                return;
            }
            0x800DCDDC => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DCE24 } else { 0x800DCDE4 };
            }
            0x800DCDE4 => {
                p.cycles += 16;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000007D5)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 23) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[3] = p.r16(p.r[2].wrapping_add(0x000007D6)) as u32;
                p.r[4] = 0u32 | 0x23;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.w16(p.r[2].wrapping_add(0x000007D6), p.r[3] as u16);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x000007D6)) as u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[16] = 0u32 | 0x1;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[17].wrapping_add(0x000000AF), p.r[2] as u8);
                p.r[31] = 0x800DCE24;
                p.pc = 0x800FBBC4;
                return;
            }
            0x800DCE24 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000001F4));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DCEA8 } else { 0x800DCE34 };
            }
            0x800DCE34 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000186)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000001F0));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800DCEA8 } else { 0x800DCE50 };
            }
            0x800DCE50 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000001F0));
                                p.r[2] = p.r[2].wrapping_add(0x00000005);
                p.w32(p.r[17].wrapping_add(0x000001F0), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000186)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000001F0));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DCEA8 } else { 0x800DCE7C };
            }
            0x800DCE7C => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000186)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[17].wrapping_add(0x000001F0), p.r[2]);
                let b_taken = p.r[16] != 0u32;
                p.r[4] = 0u32 | 0x23;
                p.pc = if b_taken { 0x800DCEA8 } else { 0x800DCE98 };
            }
            0x800DCE98 => {
                p.cycles += 2;
                p.r[31] = 0x800DCEA0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800FBBC4;
                return;
            }
            0x800DCEA0 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[17].wrapping_add(0x000000AF), p.r[2] as u8);
                p.pc = 0x800DCEA8;
            }
            0x800DCEA8 => {
                p.cycles += 3;
                p.w16(p.r[17].wrapping_add(0x000001DE), 0u32 as u16);
                p.pc = 0x800DCF08;
            }
            0x800DCEB4 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000001DE)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800DCECC } else { 0x800DCEC8 };
            }
            0x800DCEC8 => {
                p.cycles += 1;
                p.w16(p.r[17].wrapping_add(0x000001DE), 0u32 as u16);
                p.pc = 0x800DCECC;
            }
            0x800DCECC => {
                p.cycles += 2;
                p.r[31] = 0x800DCED4;
                p.pc = 0x8015531C;
                return;
            }
            0x800DCED4 => {
                p.cycles += 11;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x000001DE)) as u32;
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[17].wrapping_add(0x000001DE), p.r[3] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000001DE)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < -3600 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DCF08 } else { 0x800DCF00 };
            }
            0x800DCF00 => {
                p.cycles += 2;
                p.w16(p.r[17].wrapping_add(0x000001DE), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x000001E0), 0u32 as u16);
                p.pc = 0x800DCF08;
            }
            0x800DCF08 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000014D)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DD044 } else { 0x800DCF18 };
                if b_taken { return; }
            }
            0x800DCF18 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000006E6)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DD044 } else { 0x800DCF28 };
                if b_taken { return; }
            }
            0x800DCF28 => {
                p.cycles += 2;
                p.r[31] = 0x800DCF30;
                p.pc = 0x80129AF8;
                return;
            }
            0x800DCF30 => {
                p.cycles += 4;
                p.r[3] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[3] < 0x0000000C { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                p.pc = if b_taken { 0x800DCFD0 } else { 0x800DCF40 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dcf40(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DCF40 => {
                p.cycles += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFEAE0));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x800DCF58 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x1FA8;
                p.r[3] = 0u32 | 0xD88;
                p.pc = 0x800DCFD8;
            }
            0x800DCF64 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0xFFFFF6F0);
                p.r[3] = 0u32.wrapping_add(0xFFFFFC28);
                p.pc = 0x800DCFD8;
            }
            0x800DCF70 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0xFFFFF530);
                p.r[3] = 0u32.wrapping_add(0xFFFFF440);
                p.pc = 0x800DCFD8;
            }
            0x800DCF7C => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0xA8;
                p.r[3] = 0u32 | 0x2DF0;
                p.pc = 0x800DCFD8;
            }
            0x800DCF88 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0xC0;
                p.r[3] = 0u32 | 0x320;
                p.pc = 0x800DCFD8;
            }
            0x800DCF94 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x39E8;
                p.r[3] = 0u32.wrapping_add(0xFFFFF570);
                p.pc = 0x800DCFD8;
            }
            0x800DCFA0 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0xFFFFFB70);
                p.r[3] = 0u32.wrapping_add(0xFFFFE7C8);
                p.pc = 0x800DCFD8;
            }
            0x800DCFAC => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0xFFFFF560);
                p.r[3] = 0u32 | 0xA60;
                p.pc = 0x800DCFD8;
            }
            0x800DCFB8 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x320;
                p.r[3] = 0u32.wrapping_add(0xFFFFF590);
                p.pc = 0x800DCFD8;
            }
            0x800DCFC4 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x5860;
                p.r[3] = 0u32 | 0x2D40;
                p.pc = 0x800DCFD8;
            }
            0x800DCFD0 => {
                p.cycles += 2;
                p.r[4] = 0u32 | 0x2A30;
                p.r[3] = 0u32 | 0x7D0;
                p.pc = 0x800DCFD8;
            }
            0x800DCFD8 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000006FC));
                p.r[5] = p.r[4].wrapping_add(0x00000040);
                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[3].wrapping_add(0x00000040);
                p.pc = if b_taken { 0x800DD044 } else { 0x800DCFEC };
            }
            0x800DCFEC => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000006FC));
                                p.r[2] = if (p.r[5] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DD044 } else { 0x800DD000 };
            }
            0x800DD000 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000700));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DD044 } else { 0x800DD014 };
            }
            0x800DD014 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000700));
                                p.r[2] = if (p.r[6] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DD044 } else { 0x800DD028 };
            }
            0x800DD028 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000186)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[17].wrapping_add(0x000001F0), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[17].wrapping_add(0x0000014D), p.r[2] as u8);
                p.pc = 0x800DD044;
            }
            0x800DD044 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000155)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DD0C4 } else { 0x800DD054 };
                if b_taken { return; }
            }
            0x800DD054 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000156)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DD0C4 } else { 0x800DD064 };
                if b_taken { return; }
            }
            0x800DD064 => {
                p.cycles += 5;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[4] = 0u32 | 0x2;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800DD078;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x8014A6A8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dd078(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DD078 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800DD094 } else { 0x800DD084 };
            }
            0x800DD084 => {
                p.cycles += 4;
                p.w8(p.r[17].wrapping_add(0x00000155), p.r[2] as u8);
                p.w8(p.r[17].wrapping_add(0x00000157), 0u32 as u8);
                p.pc = 0x800DD2EC;
                return;
            }
            0x800DD094 => {
                p.cycles += 5;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[4] = 0u32 | 0x4;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800DD0A8;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x8014A6A8;
                return;
            }
            0x800DD0A8 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800DD2EC } else { 0x800DD0B4 };
                if b_taken { return; }
            }
            0x800DD0B4 => {
                p.cycles += 4;
                p.w8(p.r[17].wrapping_add(0x00000156), p.r[2] as u8);
                p.w8(p.r[17].wrapping_add(0x00000157), 0u32 as u8);
                p.pc = 0x800DD2EC;
                return;
            }
            0x800DD0C4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000157)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DD10C } else { 0x800DD0D4 };
            }
            0x800DD0D4 => {
                p.cycles += 5;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800DD0E8;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8014A750;
                return;
            }
            0x800DD0E8 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800DD100 } else { 0x800DD0F4 };
            }
            0x800DD0F4 => {
                p.cycles += 3;
                p.w16(p.r[17].wrapping_add(0x0000015C), 0u32 as u16);
                p.pc = 0x800DD2EC;
                return;
            }
            0x800DD100 => {
                p.cycles += 3;
                p.w8(p.r[17].wrapping_add(0x00000157), p.r[2] as u8);
                p.pc = 0x800DD2EC;
                return;
            }
            0x800DD10C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000155)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DD254 } else { 0x800DD11C };
                if b_taken { return; }
            }
            0x800DD11C => {
                p.cycles += 5;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[4] = 0u32 | 0x3;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800DD130;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x8014A6A8;
                return;
            }
            0x800DD130 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DD1AC } else { 0x800DD13C };
            }
            0x800DD13C => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000188)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x19;
                p.pc = if b_taken { 0x800DD16C } else { 0x800DD14C };
            }
            0x800DD14C => {
                p.cycles += 5;
                p.w16(p.r[17].wrapping_add(0x00000188), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x000001C6), p.r[2] as u16);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000090));
                p.r[31] = 0x800DD160;
                p.pc = 0x800FE4F0;
                return;
            }
            0x800DD160 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0x0000014C);
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800DD19C;
            }
            0x800DD16C => {
                p.cycles += 12;
                p.r[2] = 0u32 | 0x1;
                p.w16(p.r[17].wrapping_add(0x00000188), p.r[2] as u16);
                p.r[2] = 0u32 | 0x64;
                p.w16(p.r[17].wrapping_add(0x000001C6), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000019E)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x0000003C);
                p.w16(p.r[17].wrapping_add(0x0000019E), p.r[2] as u16);
                p.r[5] = p.r16(p.r[17].wrapping_add(0x0000019E)) as u32;
                p.r[4] = p.r[17].wrapping_add(0x0000014C);
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x800DD19C;
            }
            0x800DD19C => {
                p.cycles += 2;
                p.r[31] = 0x800DD1A4;
                p.pc = 0x800FE478;
                return;
            }
            0x800DD1A4 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0xA;
                p.pc = 0x800DD2B0;
                return;
            }
            0x800DD1AC => {
                p.cycles += 5;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[4] = 0u32 | 0x8;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800DD1C0;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x8014A6A8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dd1c0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DD1C0 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DD200 } else { 0x800DD1CC };
            }
            0x800DD1CC => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000186)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000001F0));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0xA;
                p.pc = if b_taken { 0x800DD2B0 } else { 0x800DD1E8 };
            }
            0x800DD1E8 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000001F0));
                                p.r[2] = p.r[2].wrapping_add(0x00000032);
                p.w32(p.r[17].wrapping_add(0x000001F0), p.r[2]);
                p.r[2] = 0u32 | 0xA;
                p.pc = 0x800DD2B0;
            }
            0x800DD200 => {
                p.cycles += 5;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[4] = 0u32 | 0x9;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800DD214;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x8014A6A8;
                return;
            }
            0x800DD214 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DD2B4 } else { 0x800DD220 };
            }
            0x800DD220 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000007FA)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 750 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xA;
                p.pc = if b_taken { 0x800DD2B0 } else { 0x800DD23C };
            }
            0x800DD23C => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000007FA)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x000000FA);
                p.w16(p.r[17].wrapping_add(0x000007FA), p.r[2] as u16);
                p.r[2] = 0u32 | 0xA;
                p.pc = 0x800DD2B0;
            }
            0x800DD254 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000156)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DD2B4 } else { 0x800DD264 };
            }
            0x800DD264 => {
                p.cycles += 5;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[4] = 0u32 | 0x5;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800DD278;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x8014A6A8;
                return;
            }
            0x800DD278 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DD2B4 } else { 0x800DD284 };
            }
            0x800DD284 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000007C8));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800DD2A4 } else { 0x800DD294 };
            }
            0x800DD294 => {
                p.cycles += 4;
                p.w32(p.r[17].wrapping_add(0x000007C8), 0u32);
                p.w32(p.r[17].wrapping_add(0x000001F4), p.r[2]);
                p.r[2] = 0u32 | 0xA;
                p.pc = 0x800DD2B0;
            }
            0x800DD2A4 => {
                p.cycles += 3;
                p.w32(p.r[17].wrapping_add(0x000007C8), p.r[2]);
                p.w32(p.r[17].wrapping_add(0x000001F4), 0u32);
                p.r[2] = 0u32 | 0xA;
                p.pc = 0x800DD2B0;
            }
            0x800DD2B0 => {
                p.cycles += 1;
                p.w16(p.r[17].wrapping_add(0x0000015C), p.r[2] as u16);
                p.pc = 0x800DD2B4;
            }
            0x800DD2B4 => {
                p.cycles += 12;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000015C)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[17].wrapping_add(0x0000015C), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000015C)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000015C)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 11 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DD2EC } else { 0x800DD2E4 };
            }
            0x800DD2E4 => {
                p.cycles += 2;
                p.w8(p.r[17].wrapping_add(0x00000155), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000156), 0u32 as u8);
                p.pc = 0x800DD2EC;
            }
            0x800DD2EC => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800DD304 => {
                p.cycles += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFA8);
                p.w8(p.r[29].wrapping_add(0x00000018), p.r[5] as u8);
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[21]);
                p.r[21] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[16]);
                p.pc = if b_taken { 0x800DD358 } else { 0x800DD340 };
            }
            0x800DD340 => {
                p.cycles += 6;
                p.r[20] = p.r[21].wrapping_add(0x000000D0);
                p.r[17] = p.r[21].wrapping_add(0x0000009C);
                p.r[19] = p.r[21].wrapping_add(0x0000014C);
                p.r[18] = p.r[21].wrapping_add(0x000006DC);
                p.r[30] = p.r[21].wrapping_add(0x000007C8);
                p.pc = 0x800DD36C;
                return;
            }
            0x800DD358 => {
                p.cycles += 5;
                p.r[20] = p.r[21].wrapping_add(0x00000044);
                p.r[17] = p.r[21].wrapping_add(0x0000006C);
                p.r[19] = p.r[21].wrapping_add(0x000004FC);
                p.r[18] = p.r[21].wrapping_add(0x0000071C);
                p.r[30] = p.r[21].wrapping_add(0x00000808);
                p.pc = 0x800DD36C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dd36c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DD36C => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000B8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DD388 } else { 0x800DD384 };
            }
            0x800DD384 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800DD388;
            }
            0x800DD388 => {
                p.cycles += 3;
                p.r[3] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.pc = if b_taken { 0x800DD3A0 } else { 0x800DD394 };
            }
            0x800DD394 => {
                p.cycles += 3;
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.pc = 0x800DD3A4;
            }
            0x800DD3A0 => {
                p.cycles += 1;
                p.r[22] = p.r32(p.r[19].wrapping_add(0x000000B8));
                p.pc = 0x800DD3A4;
            }
            0x800DD3A4 => {
                p.cycles += 7;
                p.r[8] = p.r32(p.r[19].wrapping_add(0x000000B4));
                                p.w32(p.r[29].wrapping_add(0x00000028), p.r[8]);
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000006)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DD3D0 } else { 0x800DD3C0 };
            }
            0x800DD3C0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DD480 } else { 0x800DD3D0 };
            }
            0x800DD3D0 => {
                p.cycles += 11;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000064)) as u32;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000006E)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[4] = p.r8(p.r[17].wrapping_add(0x0000000B)) as u32;
                p.r[16] = p.lo;
                let b_taken = p.r[4] == 0u32;
                p.pc = if b_taken { 0x800DD410 } else { 0x800DD3FC };
            }
            0x800DD3FC => {
                p.cycles += 2;
                let b_taken = (p.r[16] as i32) >= 0;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800DD408 } else { 0x800DD404 };
            }
            0x800DD404 => {
                p.cycles += 1;
                p.r[2] = p.r[16].wrapping_add(0x00000003);
                p.pc = 0x800DD408;
            }
            0x800DD408 => {
                p.cycles += 2;
                p.r[16] = ((p.r[2] as i32) >> 2) as u32;
                p.pc = 0x800DD4A0;
                return;
            }
            0x800DD410 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DD4A0 } else { 0x800DD420 };
                if b_taken { return; }
            }
            0x800DD420 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000006)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DD4A0 } else { 0x800DD430 };
                if b_taken { return; }
            }
            0x800DD430 => {
                p.cycles += 10;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r[8] << 1;
                p.op_mult(p.r[16], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[22]);
                let b_taken = p.r[22] != 0u32;
                p.pc = if b_taken { 0x800DD45C } else { 0x800DD458 };
            }
            0x800DD458 => {
                p.cycles += 1;
                p.on_break(0x800DD458);
                return;
            }
            0x800DD45C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[22] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800DD474 } else { 0x800DD468 };
            }
            0x800DD468 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800DD474 } else { 0x800DD470 };
            }
            0x800DD470 => {
                p.cycles += 1;
                p.on_break(0x800DD470);
                return;
            }
            0x800DD474 => {
                p.cycles += 3;
                p.r[2] = p.lo;
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.pc = 0x800DD4A0;
                return;
            }
            0x800DD480 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000064)) as u32;
                p.r[3] = p.r8(p.r[17].wrapping_add(0x0000000B)) as u32;
                p.r[2] = p.r[2] << 16;
                let b_taken = p.r[3] == 0u32;
                p.r[16] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = if b_taken { 0x800DD4A0 } else { 0x800DD494 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dd494(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DD494 => {
                p.cycles += 3;
                p.r[2] = p.r[2] >> 31;
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[16] = ((p.r[2] as i32) >> 1) as u32;
                p.pc = 0x800DD4A0;
            }
            0x800DD4A0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DD4B8 } else { 0x800DD4B0 };
            }
            0x800DD4B0 => {
                p.cycles += 2;
                p.w8(p.r[20].wrapping_add(0x0000000F), 0u32 as u8);
                p.w8(p.r[20].wrapping_add(0x00000010), 0u32 as u8);
                p.pc = 0x800DD4B8;
            }
            0x800DD4B8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DD4D8 } else { 0x800DD4C8 };
            }
            0x800DD4C8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x0000000F)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DD734 } else { 0x800DD4D8 };
                if b_taken { return; }
            }
            0x800DD4D8 => {
                p.cycles += 2;
                p.r[31] = 0x800DD4E0;
                p.r[23] = 0x51EB0000;
                p.pc = 0x8015531C;
                return;
            }
            0x800DD4E0 => {
                p.cycles += 18;
                p.r[23] = p.r[23] | 0x851F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 4;
                p.op_mult(p.r[3], p.r[23]);
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[2] = if (p.r[2] as i32) < (p.r[8] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DD53C } else { 0x800DD528 };
            }
            0x800DD528 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000060)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[5] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x800DD5DC;
            }
            0x800DD53C => {
                p.cycles += 2;
                p.r[31] = 0x800DD544;
                p.pc = 0x8015531C;
                return;
            }
            0x800DD544 => {
                p.cycles += 27;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[2] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] << 5;
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4] << 4;
                p.op_mult(p.r[4], p.r[23]);
                p.r[5] = p.r16(p.r[19].wrapping_add(0x00000062)) as u32;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000062)) as u32;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000060)) as u32;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[6] = p.hi;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[8], p.r[2]);
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[2] = ((p.r[6] as i32) >> 5) as u32;
                p.r[3] = p.lo;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 5;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DD5B4 } else { 0x800DD5B0 };
            }
            0x800DD5B0 => {
                p.cycles += 1;
                p.on_break(0x800DD5B0);
                return;
            }
            0x800DD5B4 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800DD5CC } else { 0x800DD5C0 };
            }
            0x800DD5C0 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x800DD5CC } else { 0x800DD5C8 };
            }
            0x800DD5C8 => {
                p.cycles += 1;
                p.on_break(0x800DD5C8);
                return;
            }
            0x800DD5CC => {
                p.cycles += 4;
                p.r[2] = p.lo;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[5] = p.r[5].wrapping_sub(p.r[2]);
                p.pc = 0x800DD5DC;
            }
            0x800DD5DC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DD638 } else { 0x800DD5EC };
                if b_taken { return; }
            }
            0x800DD5EC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DD610 } else { 0x800DD5FC };
            }
            0x800DD5FC => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800DD634 } else { 0x800DD610 };
                if b_taken { return; }
            }
            0x800DD610 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x0000000F)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DD638 } else { 0x800DD620 };
                if b_taken { return; }
            }
            0x800DD620 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                p.pc = if b_taken { 0x800DD638 } else { 0x800DD634 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dd634(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DD634 => {
                p.cycles += 1;
                p.r[5] = p.r[5] << 1;
                p.pc = 0x800DD638;
            }
            0x800DD638 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x000000BC));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = if (p.r[2] as i32) < (p.r[8] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DD6B8 } else { 0x800DD650 };
            }
            0x800DD650 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000006)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DD670 } else { 0x800DD660 };
            }
            0x800DD660 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DD6B8 } else { 0x800DD670 };
            }
            0x800DD670 => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000006E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[5], p.r[2]);
                p.r[3] = p.r8(p.r[20].wrapping_add(0x00000002)) as u32;
                p.r[5] = p.lo;
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800DD6B8 } else { 0x800DD694 };
            }
            0x800DD694 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000006)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DD6B8 } else { 0x800DD6A4 };
            }
            0x800DD6A4 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000060)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.pc = 0x800DD6B8;
            }
            0x800DD6B8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DD700 } else { 0x800DD6C8 };
            }
            0x800DD6C8 => {
                p.cycles += 11;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.w16(p.r[18].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DD814 } else { 0x800DD6F4 };
                if b_taken { return; }
            }
            0x800DD6F4 => {
                p.cycles += 3;
                p.w16(p.r[18].wrapping_add(0x00000000), p.r[16] as u16);
                p.pc = 0x800DD814;
                return;
            }
            0x800DD700 => {
                p.cycles += 11;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                p.w16(p.r[18].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32.wrapping_sub(p.r[16]);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DD814 } else { 0x800DD72C };
                if b_taken { return; }
            }
            0x800DD72C => {
                p.cycles += 2;
                p.pc = 0x800DD80C;
                return;
            }
            0x800DD734 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DD814 } else { 0x800DD744 };
                if b_taken { return; }
            }
            0x800DD744 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000000)) as u32;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000062)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DD760 } else { 0x800DD75C };
            }
            0x800DD75C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800DD760;
            }
            0x800DD760 => {
                p.cycles += 5;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DD780 } else { 0x800DD774 };
            }
            0x800DD774 => {
                p.cycles += 3;
                p.w16(p.r[18].wrapping_add(0x00000000), 0u32 as u16);
                p.pc = 0x800DD814;
                return;
            }
            0x800DD780 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DD7C4 } else { 0x800DD790 };
                if b_taken { return; }
            }
            0x800DD790 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800DD7AC } else { 0x800DD7A8 };
                if b_taken { return; }
            }
            0x800DD7A8 => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x0000000F);
                p.pc = 0x800DD7AC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dd7ac(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DD7AC => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000000)) as u32;
                p.r[3] = ((p.r[3] as i32) >> 4) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[18].wrapping_add(0x00000000), p.r[2] as u16);
                p.pc = 0x800DD814;
            }
            0x800DD7C4 => {
                p.cycles += 2;
                p.r[31] = 0x800DD7CC;
                p.pc = 0x8015531C;
                return;
            }
            0x800DD7CC => {
                p.cycles += 8;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DD7F0 } else { 0x800DD7EC };
            }
            0x800DD7EC => {
                p.cycles += 1;
                p.on_break(0x800DD7EC);
                return;
            }
            0x800DD7F0 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800DD808 } else { 0x800DD7FC };
            }
            0x800DD7FC => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x800DD808 } else { 0x800DD804 };
            }
            0x800DD804 => {
                p.cycles += 1;
                p.on_break(0x800DD804);
                return;
            }
            0x800DD808 => {
                p.cycles += 1;
                p.r[3] = p.lo;
                p.pc = 0x800DD80C;
            }
            0x800DD80C => {
                p.cycles += 2;
                                p.w16(p.r[18].wrapping_add(0x00000000), p.r[3] as u16);
                p.pc = 0x800DD814;
            }
            0x800DD814 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x000000B4));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = if (p.r[2] as i32) < (p.r[8] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DD914 } else { 0x800DD82C };
                if b_taken { return; }
            }
            0x800DD82C => {
                p.cycles += 3;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                let b_taken = (p.r[8] as i32) >= 0;
                p.pc = if b_taken { 0x800DD83C } else { 0x800DD838 };
            }
            0x800DD838 => {
                p.cycles += 1;
                p.r[3] = p.r[8].wrapping_add(0x0000001F);
                p.pc = 0x800DD83C;
            }
            0x800DD83C => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000004C)) as u32;
                p.r[3] = ((p.r[3] as i32) >> 5) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800DD8D4 } else { 0x800DD858 };
                if b_taken { return; }
            }
            0x800DD858 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800DD874 } else { 0x800DD870 };
            }
            0x800DD870 => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x0000001F);
                p.pc = 0x800DD874;
            }
            0x800DD874 => {
                p.cycles += 12;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000000)) as u32;
                p.r[3] = ((p.r[3] as i32) >> 5) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000004C)) as u32;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DD8A8 } else { 0x800DD8A4 };
            }
            0x800DD8A4 => {
                p.cycles += 1;
                p.on_break(0x800DD8A4);
                return;
            }
            0x800DD8A8 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800DD8C0 } else { 0x800DD8B4 };
                if b_taken { return; }
            }
            0x800DD8B4 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x800DD8C0 } else { 0x800DD8BC };
                if b_taken { return; }
            }
            0x800DD8BC => {
                p.cycles += 1;
                p.on_break(0x800DD8BC);
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dd8c0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800DD8C0 => {
                p.cycles += 5;
                p.r[2] = p.lo;
                                p.w16(p.r[18].wrapping_add(0x00000014), p.r[2] as u16);
                p.pc = 0x800DD960;
            }
            0x800DD8D4 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000000)) as u32;
                                p.w16(p.r[18].wrapping_add(0x00000014), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800DD960 } else { 0x800DD8F4 };
            }
            0x800DD8F4 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000014)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w16(p.r[18].wrapping_add(0x00000014), p.r[2] as u16);
                p.pc = 0x800DD960;
            }
            0x800DD914 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000006)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DD95C } else { 0x800DD924 };
            }
            0x800DD924 => {
                p.cycles += 11;
                p.r[4] = p.r16(p.r[18].wrapping_add(0x00000014)) as u32;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000000)) as u32;
                p.r[6] = 0u32 | 0x5F;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[5] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[31] = 0x800DD950;
                p.r[5] = ((p.r[5] as i32) >> 1) as u32;
                p.pc = 0x80156B8C;
                return;
            }
            0x800DD950 => {
                p.cycles += 3;
                p.w16(p.r[18].wrapping_add(0x00000014), p.r[2] as u16);
                p.pc = 0x800DD960;
            }
            0x800DD95C => {
                p.cycles += 1;
                p.w16(p.r[18].wrapping_add(0x00000014), 0u32 as u16);
                p.pc = 0x800DD960;
            }
            0x800DD960 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800DD978 } else { 0x800DD970 };
            }
            0x800DD970 => {
                p.cycles += 2;
                p.w8(p.r[20].wrapping_add(0x00000013), p.r[2] as u8);
                p.w8(p.r[20].wrapping_add(0x00000012), 0u32 as u8);
                p.pc = 0x800DD978;
            }
            0x800DD978 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000001A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DDAAC } else { 0x800DD988 };
                if b_taken { return; }
            }
            0x800DD988 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DDA04 } else { 0x800DD998 };
            }
            0x800DD998 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000003)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800DD9DC } else { 0x800DD9A8 };
            }
            0x800DD9A8 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[30].wrapping_add(0x00000032)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 51 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800DD9DC } else { 0x800DD9C4 };
            }
            0x800DD9C4 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[30].wrapping_add(0x00000032)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFCE);
                p.w16(p.r[30].wrapping_add(0x00000032), p.r[2] as u16);
                p.pc = 0x800DDA5C;
                return;
            }
            0x800DD9DC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000003)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x3F;
                p.pc = if b_taken { 0x800DDA60 } else { 0x800DD9EC };
                if b_taken { return; }
            }
            0x800DD9EC => {
                p.cycles += 4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x800DD9FC;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x800DD9FC => {
                p.cycles += 2;
                p.pc = 0x800DDA60;
                return;
            }
            0x800DDA04 => {
                p.cycles += 2;
                p.r[31] = 0x800DDA0C;
                p.pc = 0x8011D5F4;
                return;
            }
            0x800DDA0C => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) > 0;
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                p.pc = if b_taken { 0x800DDA1C } else { 0x800DDA14 };
                if b_taken { return; }
            }
            0x800DDA14 => {
                p.cycles += 2;
                p.r[16] = 0u32 | 0x78;
                p.pc = 0x800DDA28;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

