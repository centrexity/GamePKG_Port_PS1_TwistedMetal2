// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80144B58 {
        if v_pc >= 0x80143CA4 && v_pc <= 0x80143E28 { f_80143ca4(p); return; }
        if v_pc >= 0x80143E30 && v_pc <= 0x80144068 { f_80143e30(p); return; }
        if v_pc >= 0x80144088 && v_pc <= 0x801442F0 { f_80144088(p); return; }
        if v_pc >= 0x80144344 && v_pc <= 0x80144498 { f_80144344(p); return; }
        if v_pc >= 0x801444A0 && v_pc <= 0x80144654 { f_801444a0(p); return; }
        if v_pc >= 0x80144664 && v_pc <= 0x801447BC { f_80144664(p); return; }
        if v_pc >= 0x801447D0 && v_pc <= 0x80144918 { f_801447d0(p); return; }
        if v_pc >= 0x80144928 && v_pc <= 0x80144B28 { f_80144928(p); return; }
    } else {
        if v_pc >= 0x80144B58 && v_pc <= 0x80144CF4 { f_80144b58(p); return; }
        if v_pc >= 0x80144D08 && v_pc <= 0x80144EC8 { f_80144d08(p); return; }
        if v_pc >= 0x80144ED4 && v_pc <= 0x801450F8 { f_80144ed4(p); return; }
        if v_pc >= 0x8014510C && v_pc <= 0x8014529C { f_8014510c(p); return; }
        if v_pc >= 0x801452AC && v_pc <= 0x80145444 { f_801452ac(p); return; }
        if v_pc >= 0x80145454 && v_pc <= 0x80145604 { f_80145454(p); return; }
        if v_pc >= 0x8014560C && v_pc <= 0x80145804 { f_8014560c(p); return; }
        if v_pc >= 0x8014580C && v_pc <= 0x80145974 { f_8014580c(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_80143ca4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80143CA4 => {
                p.cycles += 2;
                let b_taken = p.r[16] == 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80143CC8 } else { 0x80143CAC };
            }
            0x80143CAC => {
                p.cycles += 2;
                p.pc = 0x80143CFC;
            }
            0x80143CB4 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80143CF4 } else { 0x80143CC0 };
            }
            0x80143CC0 => {
                p.cycles += 2;
                p.pc = 0x80143CFC;
            }
            0x80143CC8 => {
                p.cycles += 2;
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x80143CD4 } else { 0x80143CD0 };
            }
            0x80143CD0 => {
                p.cycles += 1;
                p.r[2] = p.r[3].wrapping_add(0x00000003);
                p.pc = 0x80143CD4;
            }
            0x80143CD4 => {
                p.cycles += 3;
                p.r[2] = ((p.r[2] as i32) >> 2) as u32;
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[2] as u16);
                p.pc = 0x80143CF8;
            }
            0x80143CE0 => {
                p.cycles += 5;
                p.r[2] = p.r[3] >> 31;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[2] as u16);
                p.pc = 0x80143CF8;
            }
            0x80143CF4 => {
                p.cycles += 1;
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[3] as u16);
                p.pc = 0x80143CF8;
            }
            0x80143CF8 => {
                p.cycles += 1;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x80143CFC;
            }
            0x80143CFC => {
                p.cycles += 2;
                p.r[31] = 0x80143D04;
                p.r[5] = p.r[8].wrapping_add(0u32);
                p.pc = 0x801416F4;
                return;
            }
            0x80143D04 => {
                p.cycles += 5;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x80143D18;
                p.r[7] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80144978;
                return;
            }
            0x80143D18 => {
                p.cycles += 9;
                p.r[2] = p.r[2] & 0xFFFF;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80143D3C => {
                p.cycles += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[6].wrapping_add(0u32);
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x100;
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[16] as u16);
                p.w16(p.r[29].wrapping_add(0x00000012), p.r[17] as u16);
                p.r[31] = 0x80143D7C;
                p.w16(p.r[29].wrapping_add(0x00000016), p.r[2] as u16);
                p.pc = 0x801416F4;
                return;
            }
            0x80143D7C => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80143D88;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80144A40;
                return;
            }
            0x80143D88 => {
                p.cycles += 7;
                p.r[2] = p.r[2] & 0xFFFF;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80143DA4 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.r[31] = 0x80143DD8;
                p.r[16] = p.r[7].wrapping_add(0u32);
                p.pc = 0x80145E00;
                return;
            }
            0x80143DD8 => {
                p.cycles += 17;
                p.r[2] = 0u32 | 0x1;
                p.w16(p.r[20].wrapping_add(0x00000000), p.r[17] as u16);
                p.w16(p.r[20].wrapping_add(0x00000002), p.r[18] as u16);
                p.w16(p.r[20].wrapping_add(0x00000004), p.r[16] as u16);
                p.w16(p.r[20].wrapping_add(0x0000000C), 0u32 as u16);
                p.w16(p.r[20].wrapping_add(0x0000000E), 0u32 as u16);
                p.w16(p.r[20].wrapping_add(0x00000010), 0u32 as u16);
                p.w16(p.r[20].wrapping_add(0x00000012), 0u32 as u16);
                p.w8(p.r[20].wrapping_add(0x00000019), 0u32 as u8);
                p.w8(p.r[20].wrapping_add(0x0000001A), 0u32 as u8);
                p.w8(p.r[20].wrapping_add(0x0000001B), 0u32 as u8);
                p.w8(p.r[20].wrapping_add(0x00000016), p.r[2] as u8);
                p.w8(p.r[20].wrapping_add(0x00000017), 0u32 as u8);
                p.w16(p.r[20].wrapping_add(0x00000008), p.r[17] as u16);
                p.w16(p.r[20].wrapping_add(0x0000000A), p.r[18] as u16);
                p.r[31] = 0x80143E1C;
                p.w16(p.r[20].wrapping_add(0x00000006), p.r[19] as u16);
                p.pc = 0x801413B4;
                return;
            }
            0x80143E1C => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] == p.r[3];
                p.r[2] = p.r[20].wrapping_add(0u32);
                p.pc = if b_taken { 0x80143E34 } else { 0x80143E28 };
                if b_taken { return; }
            }
            0x80143E28 => {
                p.cycles += 2;
                p.r[31] = 0x80143E30;
                p.pc = 0x801413B4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80143e30(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80143E30 => {
                p.cycles += 1;
                p.r[2] = p.r[20].wrapping_add(0u32);
                p.pc = 0x80143E34;
            }
            0x80143E34 => {
                p.cycles += 12;
                p.r[3] = 0u32 | 0xA;
                p.w16(p.r[2].wrapping_add(0x00000014), p.r[3] as u16);
                p.w8(p.r[2].wrapping_add(0x00000018), 0u32 as u8);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80143E64 => {
                p.cycles += 15;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.w16(p.r[2].wrapping_add(0x00000000), p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x00000002), p.r[6] as u16);
                p.w16(p.r[2].wrapping_add(0x00000004), p.r[7] as u16);
                p.w16(p.r[2].wrapping_add(0x00000008), 0u32 as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), 0u32 as u16);
                p.w16(p.r[2].wrapping_add(0x0000000C), 0u32 as u16);
                p.w16(p.r[2].wrapping_add(0x0000000E), 0u32 as u16);
                p.w8(p.r[2].wrapping_add(0x00000011), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000010), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000013), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000012), 0u32 as u8);
                let j_tgt = p.r[31];
                p.w16(p.r[2].wrapping_add(0x00000006), p.r[3] as u16);
                p.pc = j_tgt;
                return;
            }
            0x80143EA0 => {
                p.cycles += 2;
                let b_taken = (p.r[4] as i32) < 0;
                p.pc = if b_taken { 0x80143ED8 } else { 0x80143EA8 };
            }
            0x80143EA8 => {
                p.cycles += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC5BC));
                                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80143ED8 } else { 0x80143EC0 };
            }
            0x80143EC0 => {
                p.cycles += 6;
                p.r[2] = 0x80140000;
                p.r[2] = p.r[2].wrapping_add(0x00004580);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFC5C0), p.r[4]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFC318), p.r[2]);
                p.pc = 0x80143ED8;
            }
            0x80143ED8 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80143EE0 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0xFFFFC5C4);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.r[31] = 0x80143F14;
                p.r[6] = p.r[17].wrapping_add(0x00000080);
                p.pc = 0x80143D3C;
                return;
            }
            0x80143F14 => {
                p.cycles += 12;
                p.r[4] = p.r[16].wrapping_add(0x00000200);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0x00007E54), p.r[2] as u16);
                p.r[2] = 0u32 | 0x80;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0u32 | 0x20;
                p.r[7] = p.r[18].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.r[31] = 0x80143F44;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x80143C50;
                return;
            }
            0x80143F44 => {
                p.cycles += 9;
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0xFFFFC43C);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0x00007E50), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFC5BC), 0u32);
                p.r[31] = 0x80143F68;
                p.r[6] = 0u32 | 0x180;
                p.pc = 0x80144968;
                return;
            }
            0x80143F68 => {
                p.cycles += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80143F84 => {
                p.cycles += 20;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC5BC));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[22]);
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[20]);
                p.r[20] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[21]);
                p.r[21] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.r[19] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[23]);
                p.r[23] = p.r[7].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[2] = if (p.r[3] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.pc = if b_taken { 0x80143FDC } else { 0x80143FD4 };
            }
            0x80143FD4 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80144228;
                return;
            }
            0x80143FDC => {
                p.cycles += 2;
                let b_taken = p.r[3] != 0u32;
                p.r[2] = p.r[3] << 1;
                p.pc = if b_taken { 0x80143FEC } else { 0x80143FE4 };
            }
            0x80143FE4 => {
                p.cycles += 2;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFCFC4), 0u32);
                p.pc = 0x80143FEC;
            }
            0x80143FEC => {
                p.cycles += 13;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r[2] << 4;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFCFC4));
                p.r[2] = if p.r[19] < 0x00000001 { 1 } else { 0 };
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFC468);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w32(p.r[1].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r[18].wrapping_add(p.r[3]);
                p.r[2] = if (p.r[2] as i32) < 1025 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80144028 } else { 0x80144020 };
            }
            0x80144020 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x400;
                p.r[18] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x80144028;
            }
            0x80144028 => {
                p.cycles += 14;
                p.r[17] = 0x80180000;
                p.r[17] = p.r[17].wrapping_add(0xFFFFC44C);
                p.r[4] = p.r[4].wrapping_add(p.r[17]);
                p.r[2] = 0u32 | 0x100;
                p.w16(p.r[29].wrapping_add(0x0000001C), p.r[2] as u16);
                p.w16(p.r[29].wrapping_add(0x0000001E), p.r[2] as u16);
                p.r[2] = p.r[29].wrapping_add(0x00000018);
                p.r[7] = 0x80190000;
                p.r[7] = p.r16(p.r[7].wrapping_add(0x00007E50)) as u32;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.w16(p.r[29].wrapping_add(0x00000018), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x0000001A), 0u32 as u16);
                p.r[31] = 0x80144060;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x8014215C;
                return;
            }
            0x80144060 => {
                p.cycles += 2;
                let b_taken = p.r[22] == 0u32;
                p.r[16] = p.r[17].wrapping_add(0xFFFFFFF0);
                p.pc = if b_taken { 0x80144108 } else { 0x80144068 };
                if b_taken { return; }
            }
            0x80144068 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC5BC));
                                p.r[4] = p.r[2] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] << 4;
                p.r[31] = 0x80144088;
                p.r[4] = p.r[4].wrapping_add(p.r[16]);
                p.pc = 0x80144DBC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80144088(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80144088 => {
                p.cycles += 32;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC5BC));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w8(p.r[2].wrapping_add(0x00000004), 0u32 as u8);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC5BC));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w8(p.r[2].wrapping_add(0x00000005), 0u32 as u8);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC5BC));
                p.r[5] = p.r[22] ^ 0x2;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w8(p.r[2].wrapping_add(0x00000006), 0u32 as u8);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC5BC));
                p.r[5] = if p.r[5] < 0x00000001 { 1 } else { 0 };
                p.r[4] = p.r[2] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] << 4;
                p.r[31] = 0x80144108;
                p.r[4] = p.r[4].wrapping_add(p.r[16]);
                p.pc = 0x80144C54;
                return;
            }
            0x80144108 => {
                p.cycles += 48;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFC5BC));
                p.r[2] = p.r[17].wrapping_add(0xFFFFFFF0);
                p.r[3] = p.r[4] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 4;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFCFC4));
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[2].wrapping_add(0x00000008), p.r[20] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), p.r[21] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000C), p.r[19] as u16);
                p.w16(p.r[2].wrapping_add(0x0000000E), p.r[23] as u16);
                p.r[2] = 0x80190000;
                p.r[2] = p.r[2].wrapping_add(0x00003A50);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFC458);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00000000), p.r[18]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFC464);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00000000), 0u32);
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] << 4;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFC460);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = 0x80190000;
                p.r[2] = p.r[2].wrapping_add(0x00003E50);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFC460);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFC45C);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00000000), p.r[4]);
                p.w8(p.r[5].wrapping_add(0x00000000), 0u32 as u8);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC5BC));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 4;
                p.r[1] = 0x80180000;
                p.pc = 0x801441C8;
            }
            0x801441C8 => {
                p.cycles += 5;
                p.r[1] = p.r[1].wrapping_add(0xFFFFC45C);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[16] = p.r32(p.r[1].wrapping_add(0x00000000));
                let b_taken = (p.r[18] as i32) <= 0;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80144200 } else { 0x801441DC };
            }
            0x801441DC => {
                p.cycles += 2;
                p.r[31] = 0x801441E4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80144D44;
                return;
            }
            0x801441E4 => {
                p.cycles += 7;
                p.r[2] = 0x80190000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00007E54)) as u32;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = if (p.r[17] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x801441DC } else { 0x80144200 };
                if p.cycles >= p.next_event { return; }
            }
            0x80144200 => {
                p.cycles += 10;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFCFC4));
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC5BC));
                p.r[3] = p.r[18].wrapping_add(p.r[3]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFCFC4), p.r[3]);
                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFC5BC), p.r[3]);
                p.pc = 0x80144228;
            }
            0x80144228 => {
                p.cycles += 12;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[29] = p.r[29].wrapping_add(0x00000050);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80144258 => {
                p.cycles += 17;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF98);
                p.r[6] = 0u32 | 0x80;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[6]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[6]);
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
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                let b_taken = (p.r[4] as i32) < 0;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[6]);
                p.pc = if b_taken { 0x801442B4 } else { 0x8014429C };
            }
            0x8014429C => {
                p.cycles += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC5BC));
                                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[4] << 1;
                p.pc = if b_taken { 0x801442F0 } else { 0x801442B4 };
            }
            0x801442B4 => {
                p.cycles += 13;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFC5C0));
                                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 4;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFC460);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00000000));
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[4] << 1;
                p.pc = if b_taken { 0x801442F0 } else { 0x801442E8 };
            }
            0x801442E8 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014454C;
                return;
            }
            0x801442F0 => {
                p.cycles += 21;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 4;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFC43C);
                p.r[19] = p.r[2].wrapping_add(p.r[3]);
                p.r[6] = p.r[19].wrapping_add(0x00000010);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[6]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[16] = p.r32(p.r[19].wrapping_add(0x00000024));
                p.r[30] = p.r32(p.r[19].wrapping_add(0x0000001C));
                p.r[17] = (p.r16(p.r[19].wrapping_add(0x00000008)) as i16 as i32) as u32;
                p.r[21] = (p.r16(p.r[19].wrapping_add(0x0000000A)) as i16 as i32) as u32;
                p.r[2] = (p.r16(p.r[19].wrapping_add(0x0000000C)) as i16 as i32) as u32;
                p.r[3] = (p.r16(p.r[19].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                                p.r[3] = p.r[21].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[3]);
                p.r[18] = p.r32(p.r[19].wrapping_add(0x00000020));
                p.r[22] = p.r32(p.r[19].wrapping_add(0x0000002C));
                p.r[31] = 0x80144344;
                p.r[23] = p.r[17].wrapping_add(p.r[2]);
                p.pc = 0x80144C3C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80144344(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80144344 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801444EC } else { 0x80144354 };
                if b_taken { return; }
            }
            0x80144354 => {
                p.cycles += 2;
                let b_taken = p.r[30] == 0u32;
                p.r[2] = 0u32 | 0x20;
                p.pc = if b_taken { 0x801444EC } else { 0x8014435C };
                if b_taken { return; }
            }
            0x8014435C => {
                p.cycles += 4;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[3] == p.r[2];
                p.r[20] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80144488 } else { 0x8014436C };
            }
            0x8014436C => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 33 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x9;
                p.pc = if b_taken { 0x80144390 } else { 0x80144378 };
            }
            0x80144378 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32 | 0xA;
                p.pc = if b_taken { 0x801443F0 } else { 0x80144380 };
            }
            0x80144380 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x801444A0 } else { 0x80144388 };
                if b_taken { return; }
            }
            0x80144388 => {
                p.cycles += 2;
                p.pc = 0x801443F8;
            }
            0x80144390 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x7E;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0u32 | 0x63;
                p.pc = if b_taken { 0x801443F8 } else { 0x8014439C };
            }
            0x8014439C => {
                p.cycles += 5;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[3] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x801444A4 } else { 0x801443B0 };
                if b_taken { return; }
            }
            0x801443B0 => {
                p.cycles += 16;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[3] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFD0);
                p.r[2] = p.r[2] << 4;
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[3] = p.r[3] << 4;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[3]);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFD0);
                p.r[2] = p.r[2] << 4;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.pc = 0x801444A4;
                return;
            }
            0x801443F0 => {
                p.cycles += 2;
                p.r[17] = p.r[17].wrapping_add(0x00000020);
                p.pc = 0x8014448C;
            }
            0x801443F8 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFF9F);
                p.r[2] = if p.r[2] < 0x0000001A { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8014441C } else { 0x80144410 };
            }
            0x80144410 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[3] = p.r[2].wrapping_add(0xFFFFFFC0);
                p.pc = 0x80144428;
            }
            0x8014441C => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                                p.r[3] = p.r[2].wrapping_add(0xFFFFFFE0);
                p.pc = 0x80144428;
            }
            0x80144428 => {
                p.cycles += 2;
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x80144434 } else { 0x80144430 };
            }
            0x80144430 => {
                p.cycles += 1;
                p.r[2] = p.r[3].wrapping_add(0x0000000F);
                p.pc = 0x80144434;
            }
            0x80144434 => {
                p.cycles += 21;
                p.r[5] = ((p.r[2] as i32) >> 4) as u32;
                p.r[2] = p.r[5] << 4;
                p.r[2] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[2] << 3;
                p.r[2] = p.r[5] << 3;
                p.w8(p.r[18].wrapping_add(0x0000000C), p.r[4] as u8);
                p.w8(p.r[18].wrapping_add(0x0000000D), p.r[2] as u8);
                p.w16(p.r[18].wrapping_add(0x00000008), p.r[17] as u16);
                p.w16(p.r[18].wrapping_add(0x0000000A), p.r[21] as u16);
                p.r[6] = p.r8(p.r[29].wrapping_add(0x00000028)) as u32;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.w8(p.r[18].wrapping_add(0x00000004), p.r[6] as u8);
                p.r[6] = p.r8(p.r[29].wrapping_add(0x00000030)) as u32;
                                p.w8(p.r[18].wrapping_add(0x00000005), p.r[6] as u8);
                p.r[6] = p.r8(p.r[29].wrapping_add(0x00000038)) as u32;
                                p.w8(p.r[18].wrapping_add(0x00000006), p.r[6] as u8);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[31] = 0x80144488;
                p.r[18] = p.r[18].wrapping_add(0x00000010);
                p.pc = 0x80144BA0;
                return;
            }
            0x80144488 => {
                p.cycles += 1;
                p.r[17] = p.r[17].wrapping_add(0x00000008);
                p.pc = 0x8014448C;
            }
            0x8014448C => {
                p.cycles += 3;
                p.r[2] = if (p.r[17] as i32) < (p.r[23] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801444A4 } else { 0x80144498 };
                if b_taken { return; }
            }
            0x80144498 => {
                p.cycles += 2;
                let b_taken = p.r[22] != 0u32;
                p.pc = if b_taken { 0x801444A4 } else { 0x801444A0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801444a0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801444A0 => {
                p.cycles += 1;
                p.r[20] = 0u32 | 0x1;
                p.pc = 0x801444A4;
            }
            0x801444A4 => {
                p.cycles += 2;
                let b_taken = p.r[20] == 0u32;
                p.pc = if b_taken { 0x801444D8 } else { 0x801444AC };
            }
            0x801444AC => {
                p.cycles += 5;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = if (p.r[6] as i32) < (p.r[17] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[21] = p.r[21].wrapping_add(0x00000008);
                p.pc = if b_taken { 0x801444C4 } else { 0x801444C0 };
            }
            0x801444C0 => {
                p.cycles += 1;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[17]);
                p.pc = 0x801444C4;
            }
            0x801444C4 => {
                p.cycles += 5;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = (p.r16(p.r[19].wrapping_add(0x00000008)) as i16 as i32) as u32;
                p.r[2] = if (p.r[21] as i32) < (p.r[6] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801444EC } else { 0x801444D8 };
            }
            0x801444D8 => {
                p.cycles += 5;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[30] = p.r[30].wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x80144354 } else { 0x801444EC };
                if b_taken { return; }
            }
            0x801444EC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80144530 } else { 0x801444FC };
            }
            0x801444FC => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[31] = 0x80144508;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80144BA0;
                return;
            }
            0x80144508 => {
                p.cycles += 2;
                let b_taken = p.r[22] == 0u32;
                p.pc = if b_taken { 0x80144530 } else { 0x80144510 };
            }
            0x80144510 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000008)) as u32;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r[6].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFF8);
                p.r[3] = p.r[21].wrapping_sub(p.r[3]);
                p.w16(p.r[19].wrapping_add(0x0000000C), p.r[2] as u16);
                p.w16(p.r[19].wrapping_add(0x0000000E), p.r[3] as u16);
                p.pc = 0x80144530;
            }
            0x80144530 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[31] = 0x8014453C;
                p.pc = 0x80141A30;
                return;
            }
            0x8014453C => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000024));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.w32(p.r[19].wrapping_add(0x00000028), 0u32);
                p.w8(p.r[3].wrapping_add(0x00000000), 0u32 as u8);
                p.pc = 0x8014454C;
            }
            0x8014454C => {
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
            0x80144580 => {
                p.cycles += 16;
                p.w32(p.r[29].wrapping_add(0x00000000), p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000004), p.r[5]);
                p.w32(p.r[29].wrapping_add(0x00000008), p.r[6]);
                p.w32(p.r[29].wrapping_add(0x0000000C), p.r[7]);
                p.r[29] = p.r[29].wrapping_add(0xFFFFFDC8);
                p.r[2] = p.r[29].wrapping_add(0x0000023C);
                p.w32(p.r[29].wrapping_add(0x00000230), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000022C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000228), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000224), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000220), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000021C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000218), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000238), p.r[4]);
                let b_taken = (p.r[4] as i32) < 0;
                p.w32(p.r[29].wrapping_add(0x00000210), p.r[2]);
                p.pc = if b_taken { 0x801445D8 } else { 0x801445C0 };
            }
            0x801445C0 => {
                p.cycles += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC5BC));
                                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[29].wrapping_add(0x00000240);
                p.pc = if b_taken { 0x80144614 } else { 0x801445D8 };
            }
            0x801445D8 => {
                p.cycles += 13;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC5C0));
                                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 4;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFC460);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.r[19] = p.r[4].wrapping_add(0u32);
                let b_taken = p.r[3] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000238), p.r[2]);
                p.pc = if b_taken { 0x8014461C } else { 0x8014460C };
            }
            0x8014460C => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80144940;
                return;
            }
            0x80144614 => {
                p.cycles += 2;
                p.w32(p.r[29].wrapping_add(0x00000210), p.r[2]);
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000023C));
                p.pc = 0x8014461C;
            }
            0x8014461C => {
                p.cycles += 14;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000238));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 4;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFC43C);
                p.r[17] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000001C));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8014460C } else { 0x80144654 };
                if p.cycles >= p.next_event { return; }
            }
            0x80144654 => {
                p.cycles += 4;
                p.r[5] = p.r8(p.r[19].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[5] == 0u32;
                p.pc = if b_taken { 0x80144928 } else { 0x80144664 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80144664(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80144664 => {
                p.cycles += 3;
                p.r[21] = 0u32 | 0x25;
                p.r[20] = 0xCCCC0000;
                p.r[20] = p.r[20] | 0xCCCD;
                p.pc = 0x80144670;
            }
            0x80144670 => {
                p.cycles += 2;
                let b_taken = p.r[5] != p.r[21];
                p.pc = if b_taken { 0x8014468C } else { 0x80144678 };
            }
            0x80144678 => {
                p.cycles += 5;
                p.r[19] = p.r[19].wrapping_add(0x00000001);
                p.r[5] = p.r8(p.r[19].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[5] != p.r[21];
                p.r[18] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x801446C4 } else { 0x8014468C };
            }
            0x8014468C => {
                p.cycles += 12;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000024));
                p.r[2] = p.r[4].wrapping_add(0x00000001);
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w32(p.r[17].wrapping_add(0x00000028), p.r[2]);
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[5] as u8);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000001C));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[19] = p.r[19].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x80144918 } else { 0x801446BC };
                if b_taken { return; }
            }
            0x801446BC => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80144940;
                return;
            }
            0x801446C4 => {
                p.cycles += 4;
                p.r[2] = p.r[5] ^ 0x30;
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[7] = p.r[2].wrapping_add(0u32);
                p.pc = 0x801446F0;
            }
            0x801446D4 => {
                p.cycles += 7;
                p.r[2] = p.r[18] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.r[2] = p.r[2] << 1;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFD0);
                p.r[18] = p.r[2].wrapping_add(p.r[5]);
                p.r[19] = p.r[19].wrapping_add(0x00000001);
                p.r[5] = p.r8(p.r[19].wrapping_add(0x00000000)) as u32;
                p.pc = 0x801446F0;
            }
            0x801446F0 => {
                p.cycles += 5;
                                p.r[2] = p.r[5].wrapping_add(0xFFFFFFD0);
                p.r[2] = if p.r[2] < 0x0000000A { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801446D4 } else { 0x80144704 };
                if p.cycles >= p.next_event { return; }
            }
            0x80144704 => {
                p.cycles += 2;
                let b_taken = (p.r[18] as i32) > 0;
                p.r[16] = p.r[29].wrapping_add(0x00000210);
                p.pc = if b_taken { 0x80144710 } else { 0x8014470C };
            }
            0x8014470C => {
                p.cycles += 1;
                p.r[18] = 0u32 | 0x1;
                p.pc = 0x80144710;
            }
            0x80144710 => {
                p.cycles += 4;
                p.r[3] = p.r[5].wrapping_add(0xFFFFFFA8);
                p.r[2] = if p.r[3] < 0x00000021 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                p.pc = if b_taken { 0x80144874 } else { 0x80144720 };
                if b_taken { return; }
            }
            0x80144720 => {
                p.cycles += 7;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(0x00000B9C);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00000000));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x8014473C => {
                p.cycles += 8;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000210));
                                p.r[2] = p.r[3].wrapping_add(0x00000004);
                p.w32(p.r[29].wrapping_add(0x00000210), p.r[2]);
                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000000));
                                let b_taken = (p.r[4] as i32) >= 0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80144764 } else { 0x8014475C };
            }
            0x8014475C => {
                p.cycles += 2;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.r[5] = 0u32 | 0x2D;
                p.pc = 0x80144764;
            }
            0x80144764 => {
                p.cycles += 1;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80144768;
            }
            0x80144768 => {
                p.cycles += 13;
                p.op_multu(p.r[4], p.r[20]);
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[3] = p.hi;
                p.r[3] = p.r[3] >> 3;
                p.r[2] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.r[2] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r[2].wrapping_add(0x00000030);
                p.w8(p.r[16].wrapping_add(0x00000000), p.r[2] as u8);
                let b_taken = p.r[6] == 0u32;
                p.r[4] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x80144768 } else { 0x8014479C };
                if p.cycles >= p.next_event { return; }
            }
            0x8014479C => {
                p.cycles += 2;
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x80144768 } else { 0x801447A4 };
                if p.cycles >= p.next_event { return; }
            }
            0x801447A4 => {
                p.cycles += 2;
                let b_taken = p.r[5] == 0u32;
                p.r[2] = if (p.r[6] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x80144878 } else { 0x801447AC };
                if b_taken { return; }
            }
            0x801447AC => {
                p.cycles += 4;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[16].wrapping_add(0x00000000), p.r[5] as u8);
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.pc = 0x80144874;
                return;
            }
            0x801447BC => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000210));
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r[3].wrapping_add(0x00000004);
                p.w32(p.r[29].wrapping_add(0x00000210), p.r[2]);
                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.pc = 0x801447D0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801447d0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801447D0 => {
                p.cycles += 1;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.pc = 0x801447D4;
            }
            0x801447D4 => {
                p.cycles += 9;
                p.r[2] = p.r[4] & 0xF;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFCFC8));
                p.r[4] = p.r[4] >> 4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000000)) as u32;
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                let b_taken = p.r[6] == 0u32;
                p.w8(p.r[16].wrapping_add(0x00000000), p.r[2] as u8);
                p.pc = if b_taken { 0x801447D0 } else { 0x801447F8 };
                if p.cycles >= p.next_event { return; }
            }
            0x801447F8 => {
                p.cycles += 2;
                let b_taken = p.r[4] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x801447D4 } else { 0x80144800 };
                if p.cycles >= p.next_event { return; }
            }
            0x80144800 => {
                p.cycles += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = p.r[7] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[6] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x80144874 } else { 0x80144810 };
            }
            0x80144810 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32 | 0x30;
                p.pc = if b_taken { 0x801448C0 } else { 0x80144818 };
            }
            0x80144818 => {
                p.cycles += 5;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[2] = if (p.r[6] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w8(p.r[16].wrapping_add(0x00000000), p.r[3] as u8);
                p.pc = if b_taken { 0x80144818 } else { 0x8014482C };
                if p.cycles >= p.next_event { return; }
            }
            0x8014482C => {
                p.cycles += 2;
                p.pc = 0x80144878;
            }
            0x80144834 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000210));
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.r[3] = p.r[2].wrapping_add(0x00000004);
                p.w32(p.r[29].wrapping_add(0x00000210), p.r[3]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[6] = 0u32 | 0x1;
                p.w8(p.r[16].wrapping_add(0x00000000), p.r[2] as u8);
                p.pc = 0x80144874;
            }
            0x80144854 => {
                p.cycles += 7;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000210));
                                p.r[2] = p.r[3].wrapping_add(0x00000004);
                p.w32(p.r[29].wrapping_add(0x00000210), p.r[2]);
                p.r[16] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[31] = 0x80144870;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801393F8;
                return;
            }
            0x80144870 => {
                p.cycles += 1;
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80144874;
            }
            0x80144874 => {
                p.cycles += 1;
                p.r[2] = if (p.r[6] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                p.pc = 0x80144878;
            }
            0x80144878 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801448C0 } else { 0x80144880 };
            }
            0x80144880 => {
                p.cycles += 1;
                p.r[5] = 0u32 | 0x20;
                p.pc = 0x80144884;
            }
            0x80144884 => {
                p.cycles += 12;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000024));
                p.r[2] = p.r[4].wrapping_add(0x00000001);
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w32(p.r[17].wrapping_add(0x00000028), p.r[2]);
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[5] as u8);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000001C));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = p.r[18].wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8014460C } else { 0x801448B4 };
                if b_taken { return; }
            }
            0x801448B4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[6] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80144884 } else { 0x801448C0 };
                if p.cycles >= p.next_event { return; }
            }
            0x801448C0 => {
                p.cycles += 4;
                p.r[6] = p.r[6].wrapping_add(0xFFFFFFFF);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[6] == p.r[2];
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x80144914 } else { 0x801448D0 };
            }
            0x801448D0 => {
                p.cycles += 14;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000028));
                                p.r[2] = p.r[4].wrapping_add(0x00000001);
                p.w32(p.r[17].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000024));
                p.r[3] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w8(p.r[2].wrapping_add(0x00000000), p.r[3] as u8);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000001C));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8014460C } else { 0x80144908 };
                if b_taken { return; }
            }
            0x80144908 => {
                p.cycles += 3;
                p.r[6] = p.r[6].wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[6] != p.r[5];
                p.pc = if b_taken { 0x801448D0 } else { 0x80144914 };
                if p.cycles >= p.next_event { return; }
            }
            0x80144914 => {
                p.cycles += 1;
                p.r[19] = p.r[19].wrapping_add(0x00000001);
                p.pc = 0x80144918;
            }
            0x80144918 => {
                p.cycles += 4;
                p.r[5] = p.r8(p.r[19].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[5] != 0u32;
                p.pc = if b_taken { 0x80144670 } else { 0x80144928 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80144928(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80144928 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w8(p.r[2].wrapping_add(0x00000000), 0u32 as u8);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.pc = 0x80144940;
            }
            0x80144940 => {
                p.cycles += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000230));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000022C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000228));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000224));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000220));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000021C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000218));
                p.r[29] = p.r[29].wrapping_add(0x00000238);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80144968 => {
                p.cycles += 3;
                p.r[10] = 0u32.wrapping_add(0x000000A0);
                let j_tgt = p.r[10];
                p.r[9] = 0u32.wrapping_add(0x0000002B);
                p.pc = j_tgt;
                return;
            }
            0x80144978 => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x801449A4;
                p.r[17] = p.r[7].wrapping_add(0u32);
                p.pc = 0x801413B4;
                return;
            }
            0x801449A4 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] == p.r[3];
                p.r[3] = p.r[16] & 0x3;
                p.pc = if b_taken { 0x801449C4 } else { 0x801449B0 };
            }
            0x801449B0 => {
                p.cycles += 2;
                p.r[31] = 0x801449B8;
                p.pc = 0x801413B4;
                return;
            }
            0x801449B8 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x2;
                let b_taken = p.r[2] != p.r[3];
                p.r[3] = p.r[16] & 0x3;
                p.pc = if b_taken { 0x801449EC } else { 0x801449C4 };
            }
            0x801449C4 => {
                p.cycles += 10;
                p.r[3] = p.r[3] << 9;
                p.r[2] = p.r[18] & 0x3;
                p.r[2] = p.r[2] << 7;
                p.r[3] = p.r[3] | p.r[2];
                p.r[2] = p.r[17] & 0x300;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[3] = p.r[3] | p.r[2];
                p.r[2] = p.r[19] & 0x3FF;
                p.r[2] = ((p.r[2] as i32) >> 6) as u32;
                p.pc = 0x80144A1C;
            }
            0x801449EC => {
                p.cycles += 12;
                p.r[3] = p.r[3] << 7;
                p.r[2] = p.r[18] & 0x3;
                p.r[2] = p.r[2] << 5;
                p.r[3] = p.r[3] | p.r[2];
                p.r[2] = p.r[17] & 0x100;
                p.r[2] = ((p.r[2] as i32) >> 4) as u32;
                p.r[3] = p.r[3] | p.r[2];
                p.r[2] = p.r[19] & 0x3FF;
                p.r[2] = ((p.r[2] as i32) >> 6) as u32;
                p.r[3] = p.r[3] | p.r[2];
                p.r[2] = p.r[17] & 0x200;
                p.r[2] = p.r[2] << 2;
                p.pc = 0x80144A1C;
            }
            0x80144A1C => {
                p.cycles += 9;
                p.r[2] = p.r[3] | p.r[2];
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
            0x80144A40 => {
                p.cycles += 6;
                p.r[2] = p.r[5] << 6;
                p.r[4] = ((p.r[4] as i32) >> 4) as u32;
                p.r[4] = p.r[4] & 0x3F;
                p.r[2] = p.r[2] | p.r[4];
                let j_tgt = p.r[31];
                p.r[2] = p.r[2] & 0xFFFF;
                p.pc = j_tgt;
                return;
            }
            0x80144A58 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[31] = 0x80144A6C;
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.pc = 0x801413B4;
                return;
            }
            0x80144A6C => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x80144A8C } else { 0x80144A78 };
            }
            0x80144A78 => {
                p.cycles += 2;
                p.r[31] = 0x80144A80;
                p.pc = 0x801413B4;
                return;
            }
            0x80144A80 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x2;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[16] & 0xFFFF;
                p.pc = if b_taken { 0x80144AD0 } else { 0x80144A8C };
            }
            0x80144A8C => {
                p.cycles += 15;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000C20);
                p.r[2] = p.r[16] & 0xFFFF;
                p.r[5] = p.r[2] >> 9;
                p.r[5] = p.r[5] & 0x3;
                p.r[6] = p.r[2] >> 7;
                p.r[6] = p.r[6] & 0x3;
                p.r[7] = p.r[2] << 6;
                p.r[7] = p.r[7] & 0x7C0;
                p.r[2] = p.r[2] << 3;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC318));
                p.r[2] = p.r[2] & 0x300;
                let j_tgt = p.r[3];
                p.r[31] = 0x80144AC8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = j_tgt;
                return;
            }
            0x80144AC8 => {
                p.cycles += 2;
                p.pc = 0x80144B14;
            }
            0x80144AD0 => {
                p.cycles += 17;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000C20);
                p.r[5] = p.r[2] >> 7;
                p.r[5] = p.r[5] & 0x3;
                p.r[6] = p.r[2] >> 5;
                p.r[6] = p.r[6] & 0x3;
                p.r[7] = p.r[2] << 6;
                p.r[7] = p.r[7] & 0x7C0;
                p.r[3] = p.r[2] << 4;
                p.r[3] = p.r[3] & 0x100;
                p.r[2] = p.r[2] >> 2;
                p.r[2] = p.r[2] & 0x200;
                p.r[8] = 0x80180000;
                p.r[8] = p.r32(p.r[8].wrapping_add(0xFFFFC318));
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                let j_tgt = p.r[8];
                p.r[31] = 0x80144B14;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = j_tgt;
                return;
            }
            0x80144B14 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80144B28 => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[6] = p.r[4].wrapping_add(0u32);
                p.r[5] = p.r[6] & 0x3F;
                p.r[6] = p.r[6] & 0xFFFF;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000C38);
                p.r[5] = p.r[5] << 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC318));
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                let j_tgt = p.r[2];
                p.r[31] = 0x80144B58;
                p.r[6] = p.r[6] >> 6;
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80144b58(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80144B58 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80144B68 => {
                p.cycles += 7;
                p.r[3] = 0x00FF0000;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[3] = p.r[3] | 0xFFFF;
                p.r[2] = p.r[2] & p.r[3];
                p.r[3] = 0x80000000;
                let j_tgt = p.r[31];
                p.r[2] = p.r[2] | p.r[3];
                p.pc = j_tgt;
                return;
            }
            0x80144B84 => {
                p.cycles += 7;
                p.r[3] = 0x00FF0000;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[3] = p.r[3] | 0xFFFF;
                p.r[2] = p.r[2] & p.r[3];
                p.r[2] = p.r[2] ^ p.r[3];
                let j_tgt = p.r[31];
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.pc = j_tgt;
                return;
            }
            0x80144BA0 => {
                p.cycles += 15;
                p.r[6] = 0x00FF0000;
                p.r[6] = p.r[6] | 0xFFFF;
                p.r[7] = 0xFF000000;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[3] = p.r[3] & p.r[7];
                p.r[2] = p.r[2] & p.r[6];
                p.r[3] = p.r[3] | p.r[2];
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[3]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[5] = p.r[5] & p.r[6];
                p.r[2] = p.r[2] & p.r[7];
                p.r[2] = p.r[2] | p.r[5];
                let j_tgt = p.r[31];
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[2]);
                p.pc = j_tgt;
                return;
            }
            0x80144BDC => {
                p.cycles += 15;
                p.r[7] = 0x00FF0000;
                p.r[7] = p.r[7] | 0xFFFF;
                p.r[8] = 0xFF000000;
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[3] = p.r[3] & p.r[8];
                p.r[2] = p.r[2] & p.r[7];
                p.r[3] = p.r[3] | p.r[2];
                p.w32(p.r[6].wrapping_add(0x00000000), p.r[3]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[5] = p.r[5] & p.r[7];
                p.r[2] = p.r[2] & p.r[8];
                p.r[2] = p.r[2] | p.r[5];
                let j_tgt = p.r[31];
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[2]);
                p.pc = j_tgt;
                return;
            }
            0x80144C18 => {
                p.cycles += 9;
                p.r[6] = 0x00FF0000;
                p.r[6] = p.r[6] | 0xFFFF;
                p.r[3] = 0xFF000000;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[5] = p.r[5] & p.r[6];
                p.r[2] = p.r[2] & p.r[3];
                p.r[2] = p.r[2] | p.r[5];
                let j_tgt = p.r[31];
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[2]);
                p.pc = j_tgt;
                return;
            }
            0x80144C3C => {
                p.cycles += 6;
                p.r[3] = 0x00FF0000;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[3] = p.r[3] | 0xFFFF;
                p.r[2] = p.r[2] | p.r[3];
                let j_tgt = p.r[31];
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[2]);
                p.pc = j_tgt;
                return;
            }
            0x80144C54 => {
                p.cycles += 2;
                let b_taken = p.r[5] == 0u32;
                p.pc = if b_taken { 0x80144C68 } else { 0x80144C5C };
            }
            0x80144C5C => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000007)) as u32;
                p.r[2] = p.r[2] | 0x2;
                p.pc = 0x80144C74;
            }
            0x80144C68 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000007)) as u32;
                                p.r[2] = p.r[2] & 0xFD;
                p.pc = 0x80144C74;
            }
            0x80144C74 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.pc = j_tgt;
                return;
            }
            0x80144C7C => {
                p.cycles += 2;
                let b_taken = p.r[5] == 0u32;
                p.pc = if b_taken { 0x80144C90 } else { 0x80144C84 };
            }
            0x80144C84 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000007)) as u32;
                p.r[2] = p.r[2] | 0x1;
                p.pc = 0x80144C9C;
            }
            0x80144C90 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000007)) as u32;
                                p.r[2] = p.r[2] & 0xFE;
                p.pc = 0x80144C9C;
            }
            0x80144C9C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.pc = j_tgt;
                return;
            }
            0x80144CA4 => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0x4;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x20;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.pc = j_tgt;
                return;
            }
            0x80144CB8 => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0x7;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x24;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.pc = j_tgt;
                return;
            }
            0x80144CCC => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0x6;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x30;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.pc = j_tgt;
                return;
            }
            0x80144CE0 => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0x9;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x34;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.pc = j_tgt;
                return;
            }
            0x80144CF4 => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0x5;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x28;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80144d08(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80144D08 => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0x9;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x2C;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.pc = j_tgt;
                return;
            }
            0x80144D1C => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0x8;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x38;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.pc = j_tgt;
                return;
            }
            0x80144D30 => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0xC;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x3C;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.pc = j_tgt;
                return;
            }
            0x80144D44 => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0x3;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x74;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.pc = j_tgt;
                return;
            }
            0x80144D58 => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0x3;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x7C;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.pc = j_tgt;
                return;
            }
            0x80144D6C => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0x4;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x64;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.pc = j_tgt;
                return;
            }
            0x80144D80 => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0x2;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x68;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.pc = j_tgt;
                return;
            }
            0x80144D94 => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0x2;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x70;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.pc = j_tgt;
                return;
            }
            0x80144DA8 => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0x2;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x78;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.pc = j_tgt;
                return;
            }
            0x80144DBC => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0x3;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x60;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.pc = j_tgt;
                return;
            }
            0x80144DD0 => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0x3;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x40;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.pc = j_tgt;
                return;
            }
            0x80144DE4 => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0x4;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x50;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.pc = j_tgt;
                return;
            }
            0x80144DF8 => {
                p.cycles += 8;
                p.r[3] = 0x55550000;
                p.r[3] = p.r[3] | 0x5555;
                p.r[2] = 0u32 | 0x5;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x48;
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                let j_tgt = p.r[31];
                p.w32(p.r[4].wrapping_add(0x00000014), p.r[3]);
                p.pc = j_tgt;
                return;
            }
            0x80144E18 => {
                p.cycles += 8;
                p.r[3] = 0x55550000;
                p.r[3] = p.r[3] | 0x5555;
                p.r[2] = 0u32 | 0x7;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x58;
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                let j_tgt = p.r[31];
                p.w32(p.r[4].wrapping_add(0x0000001C), p.r[3]);
                p.pc = j_tgt;
                return;
            }
            0x80144E38 => {
                p.cycles += 8;
                p.r[3] = 0x55550000;
                p.r[3] = p.r[3] | 0x5555;
                p.r[2] = 0u32 | 0x6;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x4C;
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                let j_tgt = p.r[31];
                p.w32(p.r[4].wrapping_add(0x00000018), p.r[3]);
                p.pc = j_tgt;
                return;
            }
            0x80144E58 => {
                p.cycles += 8;
                p.r[3] = 0x55550000;
                p.r[3] = p.r[3] | 0x5555;
                p.r[2] = 0u32 | 0x9;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x5C;
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                let j_tgt = p.r[31];
                p.w32(p.r[4].wrapping_add(0x00000024), p.r[3]);
                p.pc = j_tgt;
                return;
            }
            0x80144E78 => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0x3;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x2;
                let j_tgt = p.r[31];
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.pc = j_tgt;
                return;
            }
            0x80144E8C => {
                p.cycles += 7;
                p.r[2] = 0u32 | 0x5;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = 0x80000000;
                let j_tgt = p.r[31];
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                p.pc = j_tgt;
                return;
            }
            0x80144EA8 => {
                p.cycles += 8;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000003)) as u32;
                p.r[3] = p.r8(p.r[5].wrapping_add(0x00000003)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 33 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80144ED4 } else { 0x80144EC8 };
                if b_taken { return; }
            }
            0x80144EC8 => {
                p.cycles += 3;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[3] as u8);
                p.w32(p.r[5].wrapping_add(0x00000000), 0u32);
                p.pc = 0x80144ED8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80144ed4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80144ED4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80144ED8;
            }
            0x80144ED8 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80144EE0 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[5] = (p.r16(p.r[16].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[6] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[7] = (p.r16(p.r[16].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[2] = (p.r16(p.r[16].wrapping_add(0x00000006)) as i16 as i32) as u32;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC318));
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000C48);
                let j_tgt = p.r[3];
                p.r[31] = 0x80144F18;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = j_tgt;
                return;
            }
            0x80144F18 => {
                p.cycles += 8;
                p.r[5] = (p.r16(p.r[16].wrapping_add(0x00000008)) as i16 as i32) as u32;
                p.r[6] = (p.r16(p.r[16].wrapping_add(0x0000000A)) as i16 as i32) as u32;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC318));
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000C60);
                let j_tgt = p.r[2];
                p.r[31] = 0x80144F38;
                p.pc = j_tgt;
                return;
            }
            0x80144F38 => {
                p.cycles += 10;
                p.r[5] = (p.r16(p.r[16].wrapping_add(0x0000000C)) as i16 as i32) as u32;
                p.r[6] = (p.r16(p.r[16].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                p.r[7] = (p.r16(p.r[16].wrapping_add(0x00000010)) as i16 as i32) as u32;
                p.r[2] = (p.r16(p.r[16].wrapping_add(0x00000012)) as i16 as i32) as u32;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC318));
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000C70);
                let j_tgt = p.r[3];
                p.r[31] = 0x80144F60;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = j_tgt;
                return;
            }
            0x80144F60 => {
                p.cycles += 7;
                p.r[5] = p.r8(p.r[16].wrapping_add(0x00000016)) as u32;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC318));
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000C88);
                let j_tgt = p.r[2];
                p.r[31] = 0x80144F7C;
                p.pc = j_tgt;
                return;
            }
            0x80144F7C => {
                p.cycles += 7;
                p.r[5] = p.r8(p.r[16].wrapping_add(0x00000017)) as u32;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC318));
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000C94);
                let j_tgt = p.r[2];
                p.r[31] = 0x80144F98;
                p.pc = j_tgt;
                return;
            }
            0x80144F98 => {
                p.cycles += 2;
                p.r[31] = 0x80144FA0;
                p.pc = 0x801413B4;
                return;
            }
            0x80144FA0 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x80144FC0 } else { 0x80144FAC };
            }
            0x80144FAC => {
                p.cycles += 2;
                p.r[31] = 0x80144FB4;
                p.pc = 0x801413B4;
                return;
            }
            0x80144FB4 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x2;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80145004 } else { 0x80144FC0 };
            }
            0x80144FC0 => {
                p.cycles += 15;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000C20);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000014)) as u32;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC318));
                p.r[5] = p.r[2] >> 9;
                p.r[5] = p.r[5] & 0x3;
                p.r[6] = p.r[2] >> 7;
                p.r[6] = p.r[6] & 0x3;
                p.r[7] = p.r[2] << 6;
                p.r[7] = p.r[7] & 0x7C0;
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2] & 0x300;
                let j_tgt = p.r[3];
                p.r[31] = 0x80144FFC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = j_tgt;
                return;
            }
            0x80144FFC => {
                p.cycles += 2;
                p.pc = 0x8014504C;
            }
            0x80145004 => {
                p.cycles += 18;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000C20);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000014)) as u32;
                p.r[8] = 0x80180000;
                p.r[8] = p.r32(p.r[8].wrapping_add(0xFFFFC318));
                p.r[5] = p.r[2] >> 7;
                p.r[5] = p.r[5] & 0x3;
                p.r[6] = p.r[2] >> 5;
                p.r[6] = p.r[6] & 0x3;
                p.r[7] = p.r[2] << 6;
                p.r[7] = p.r[7] & 0x7C0;
                p.r[3] = p.r[2] << 4;
                p.r[3] = p.r[3] & 0x100;
                p.r[2] = p.r[2] >> 2;
                p.r[2] = p.r[2] & 0x200;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                let j_tgt = p.r[8];
                p.r[31] = 0x8014504C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = j_tgt;
                return;
            }
            0x8014504C => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80145060 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[5] = (p.r16(p.r[16].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[6] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[7] = (p.r16(p.r[16].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[2] = (p.r16(p.r[16].wrapping_add(0x00000006)) as i16 as i32) as u32;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC318));
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000CA0);
                let j_tgt = p.r[3];
                p.r[31] = 0x80145098;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = j_tgt;
                return;
            }
            0x80145098 => {
                p.cycles += 10;
                p.r[5] = (p.r16(p.r[16].wrapping_add(0x00000008)) as i16 as i32) as u32;
                p.r[6] = (p.r16(p.r[16].wrapping_add(0x0000000A)) as i16 as i32) as u32;
                p.r[7] = (p.r16(p.r[16].wrapping_add(0x0000000C)) as i16 as i32) as u32;
                p.r[2] = (p.r16(p.r[16].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC318));
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000CBC);
                let j_tgt = p.r[3];
                p.r[31] = 0x801450C0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = j_tgt;
                return;
            }
            0x801450C0 => {
                p.cycles += 7;
                p.r[5] = p.r8(p.r[16].wrapping_add(0x00000010)) as u32;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC318));
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000CD8);
                let j_tgt = p.r[2];
                p.r[31] = 0x801450DC;
                p.pc = j_tgt;
                return;
            }
            0x801450DC => {
                p.cycles += 7;
                p.r[5] = p.r8(p.r[16].wrapping_add(0x00000011)) as u32;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC318));
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000CE4);
                let j_tgt = p.r[2];
                p.r[31] = 0x801450F8;
                p.pc = j_tgt;
                return;
            }
            0x801450F8 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014510c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014510C => {
                p.cycles += 16;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFCFCC));
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFCFD0));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFCFD4));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[17] = p.r[2] & 0xFFFF;
                p.pc = if b_taken { 0x8014515C } else { 0x8014514C };
            }
            0x8014514C => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE098));
                p.pc = 0x8014523C;
            }
            0x8014515C => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x8014523C } else { 0x80145168 };
            }
            0x80145168 => {
                p.cycles += 2;
                let b_taken = (p.r[4] as i32) <= 0;
                p.pc = if b_taken { 0x80145188 } else { 0x80145170 };
            }
            0x80145170 => {
                p.cycles += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFCFD8));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.pc = 0x80145190;
            }
            0x80145188 => {
                p.cycles += 2;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFCFD8));
                p.pc = 0x80145190;
            }
            0x80145190 => {
                p.cycles += 2;
                let b_taken = (p.r[4] as i32) <= 0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8014519C } else { 0x80145198 };
            }
            0x80145198 => {
                p.cycles += 1;
                p.r[5] = p.r[4].wrapping_add(0xFFFFFFFF);
                p.pc = 0x8014519C;
            }
            0x8014519C => {
                p.cycles += 2;
                p.r[31] = 0x801451A4;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80145254;
                return;
            }
            0x801451A4 => {
                p.cycles += 9;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFCFCC));
                                p.r[16] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFE098));
                p.r[5] = 0u32 | 0x1;
                p.r[31] = 0x801451C8;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.pc = 0x80145254;
                return;
            }
            0x801451C8 => {
                p.cycles += 4;
                p.r[2] = 0x00080000;
                p.r[2] = p.r[16] & p.r[2];
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80145214 } else { 0x801451D8 };
            }
            0x801451D8 => {
                p.cycles += 8;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFCFCC));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                p.r[2] = p.r[16] ^ p.r[2];
                let b_taken = (p.r[2] as i32) < 0;
                p.pc = if b_taken { 0x80145214 } else { 0x801451F8 };
            }
            0x801451F8 => {
                p.cycles += 1;
                p.r[4] = 0x80000000;
                p.pc = 0x801451FC;
            }
            0x801451FC => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                p.r[2] = p.r[16] ^ p.r[2];
                p.r[2] = p.r[2] & p.r[4];
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801451FC } else { 0x80145214 };
                if p.cycles >= p.next_event { return; }
            }
            0x80145214 => {
                p.cycles += 10;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE098));
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFCFD0));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFCFD8), p.r[2]);
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFCFD4), p.r[3]);
                p.pc = 0x8014523C;
            }
            0x8014523C => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80145254 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[5] = p.r[5] << 15;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[5]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE098));
                                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.pc = if b_taken { 0x801452E0 } else { 0x80145278 };
                if b_taken { return; }
            }
            0x80145278 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8014527C;
            }
            0x8014527C => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x801452C8 } else { 0x8014529C };
                if b_taken { return; }
            }
            0x8014529C => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000CF0);
                p.r[31] = 0x801452AC;
                p.pc = 0x8013CF7C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801452ac(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801452AC => {
                p.cycles += 2;
                p.r[31] = 0x801452B4;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80145EA0;
                return;
            }
            0x801452B4 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x3;
                p.r[31] = 0x801452C0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80145EB0;
                return;
            }
            0x801452C0 => {
                p.cycles += 2;
                p.pc = 0x801452E0;
            }
            0x801452C8 => {
                p.cycles += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE098));
                                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8014527C } else { 0x801452E0 };
                if b_taken { return; }
            }
            0x801452E0 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801452F0 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE064));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80145310;
                p.pc = j_tgt;
                return;
            }
            0x80145310 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80145320 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE064));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80145340;
                p.pc = j_tgt;
                return;
            }
            0x80145340 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80145350 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE064));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000004));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80145370;
                p.pc = j_tgt;
                return;
            }
            0x80145370 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80145380 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE064));
                p.r[5] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                                let j_tgt = p.r[2];
                p.r[31] = 0x801453A4;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x801453A4 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801453B4 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE064));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                                let j_tgt = p.r[2];
                p.r[31] = 0x801453D4;
                p.pc = j_tgt;
                return;
            }
            0x801453D4 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801453E4 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE064));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000010));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80145404;
                p.pc = j_tgt;
                return;
            }
            0x80145404 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80145414 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE064));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000018));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80145434;
                p.pc = j_tgt;
                return;
            }
            0x80145434 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80145444 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0xFFFFCFDE)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80145454(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80145454 => {
                p.cycles += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE06C));
                                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000000)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014546C => {
                p.cycles += 7;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE06C));
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                p.w16(p.r[3].wrapping_add(0x00000000), p.r[4] as u16);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80145488 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0xFFFFCFDC);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80145550 } else { 0x801454AC };
            }
            0x801454AC => {
                p.cycles += 15;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE068));
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE06C));
                p.r[5] = 0x33330000;
                p.w16(p.r[2].wrapping_add(0x00000000), 0u32 as u16);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[5] = p.r[5] | 0x3333;
                p.w16(p.r[3].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE070));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[5]);
                p.r[31] = 0x801454E8;
                p.r[5] = 0u32 | 0x41A;
                p.pc = 0x801459D8;
                return;
            }
            0x801454E8 => {
                p.cycles += 2;
                p.r[31] = 0x801454F0;
                p.r[4] = p.r[16].wrapping_add(0x00000038);
                p.pc = 0x80145A04;
                return;
            }
            0x801454F0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80145500 } else { 0x801454F8 };
            }
            0x801454F8 => {
                p.cycles += 2;
                p.r[31] = 0x80145500;
                p.pc = 0x80145564;
                return;
            }
            0x80145500 => {
                p.cycles += 6;
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0xFFFFD018);
                p.r[4] = p.r[16].wrapping_add(0xFFFFFFFC);
                p.r[2] = p.r[16].wrapping_add(0x00000FDC);
                p.r[31] = 0x80145518;
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x80145E70;
                return;
            }
            0x80145518 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x1;
                p.r[31] = 0x80145524;
                p.w16(p.r[16].wrapping_add(0xFFFFFFC4), p.r[2] as u16);
                p.pc = 0x80145A14;
                return;
            }
            0x80145524 => {
                p.cycles += 4;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE064));
                p.r[31] = 0x80145534;
                p.w32(p.r[3].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x80145B40;
                return;
            }
            0x80145534 => {
                p.cycles += 4;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFE064));
                p.r[31] = 0x80145544;
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[2]);
                p.pc = 0x80145E40;
                return;
            }
            0x80145544 => {
                p.cycles += 2;
                p.r[31] = 0x8014554C;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFC4);
                p.pc = 0x80145E90;
                return;
            }
            0x8014554C => {
                p.cycles += 1;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80145550;
            }
            0x80145550 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80145564 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x80180000;
                p.r[17] = p.r[17].wrapping_add(0xFFFFCFDC);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801455C0 } else { 0x80145598 };
            }
            0x80145598 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE068));
                                p.r[5] = p.r16(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000D34);
                p.r[31] = 0x801455B8;
                p.pc = 0x801388A8;
                return;
            }
            0x801455B8 => {
                p.cycles += 2;
                p.r[31] = 0x801455C0;
                p.pc = 0x80145E50;
                return;
            }
            0x801455C0 => {
                p.cycles += 15;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFE068));
                p.r[2] = 0u32 | 0x1;
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0xFFFFCFDE), p.r[2] as u16);
                p.r[2] = 0x80180000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0xFFFFD00C)) as u32;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE06C));
                p.r[4] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[2] & p.r[4];
                p.r[16] = p.r[3] & p.r[2];
                let b_taken = p.r[16] == 0u32;
                p.pc = if b_taken { 0x80145690 } else { 0x801455FC };
                if b_taken { return; }
            }
            0x801455FC => {
                p.cycles += 2;
                p.r[19] = 0u32 | 0x1;
                p.r[20] = p.r[17].wrapping_add(0x00000004);
                p.pc = 0x80145604;
            }
            0x80145604 => {
                p.cycles += 2;
                let b_taken = p.r[16] == 0u32;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80145660 } else { 0x8014560C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014560c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014560C => {
                p.cycles += 1;
                p.r[18] = p.r[20].wrapping_add(0u32);
                p.pc = 0x80145610;
            }
            0x80145610 => {
                p.cycles += 3;
                p.r[2] = if (p.r[17] as i32) < 11 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16] & 0x1;
                p.pc = if b_taken { 0x80145660 } else { 0x8014561C };
            }
            0x8014561C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[19] << (p.r[17] & 31);
                p.pc = if b_taken { 0x8014564C } else { 0x80145624 };
            }
            0x80145624 => {
                p.cycles += 8;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE068));
                p.r[2] = !(0u32 | p.r[2]);
                p.w16(p.r[3].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8014564C } else { 0x80145644 };
            }
            0x80145644 => {
                p.cycles += 2;
                let j_tgt = p.r[2];
                p.r[31] = 0x8014564C;
                p.pc = j_tgt;
                return;
            }
            0x8014564C => {
                p.cycles += 5;
                p.r[18] = p.r[18].wrapping_add(0x00000004);
                p.r[16] = p.r[16] >> 1;
                p.r[2] = p.r[16] & 0xFFFF;
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x80145610 } else { 0x80145660 };
                if p.cycles >= p.next_event { return; }
            }
            0x80145660 => {
                p.cycles += 12;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFE068));
                p.r[2] = 0x80180000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0xFFFFD00C)) as u32;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE06C));
                p.r[4] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[2] & p.r[4];
                p.r[16] = p.r[3] & p.r[2];
                let b_taken = p.r[16] != 0u32;
                p.pc = if b_taken { 0x80145604 } else { 0x80145690 };
                if b_taken { return; }
            }
            0x80145690 => {
                p.cycles += 10;
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFFE068));
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0xFFFFE06C));
                p.r[2] = p.r16(p.r[5].wrapping_add(0x00000000)) as u32;
                p.r[3] = p.r16(p.r[6].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80145710 } else { 0x801456B8 };
            }
            0x801456B8 => {
                p.cycles += 9;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE074));
                                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = if (p.r[2] as i32) < 2049 { 1 } else { 0 };
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE074), p.r[3]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80145718 } else { 0x801456DC };
            }
            0x801456DC => {
                p.cycles += 6;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000D50);
                p.r[5] = p.r16(p.r[5].wrapping_add(0x00000000)) as u32;
                p.r[6] = p.r16(p.r[6].wrapping_add(0x00000000)) as u32;
                p.r[31] = 0x801456F4;
                p.pc = 0x801388A8;
                return;
            }
            0x801456F4 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE068));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE074), 0u32);
                p.w16(p.r[2].wrapping_add(0x00000000), 0u32 as u16);
                p.pc = 0x80145718;
            }
            0x80145710 => {
                p.cycles += 2;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE074), 0u32);
                p.pc = 0x80145718;
            }
            0x80145718 => {
                p.cycles += 4;
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0xFFFFCFDE), 0u32 as u16);
                p.r[31] = 0x80145728;
                p.pc = 0x80145E50;
                return;
            }
            0x80145728 => {
                p.cycles += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014574C => {
                p.cycles += 17;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFCFE0);
                p.r[2] = p.r[17] << 2;
                p.r[4] = p.r[2].wrapping_add(p.r[5]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[20] = p.r32(p.r[4].wrapping_add(0x00000000));
                                let b_taken = p.r[18] == p.r[20];
                p.r[2] = p.r[20].wrapping_add(0u32);
                p.pc = if b_taken { 0x8014587C } else { 0x80145790 };
                if b_taken { return; }
            }
            0x80145790 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[5].wrapping_add(0xFFFFFFFC)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[20].wrapping_add(0u32);
                p.pc = if b_taken { 0x8014587C } else { 0x801457A0 };
                if b_taken { return; }
            }
            0x801457A0 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE06C));
                                p.r[3] = p.r16(p.r[2].wrapping_add(0x00000000)) as u32;
                p.w16(p.r[2].wrapping_add(0x00000000), 0u32 as u16);
                let b_taken = p.r[18] == 0u32;
                p.r[19] = p.r[3] & 0xFFFF;
                p.pc = if b_taken { 0x801457DC } else { 0x801457BC };
            }
            0x801457BC => {
                p.cycles += 8;
                p.r[3] = 0u32 | 0x1;
                p.r[3] = p.r[3] << (p.r[17] & 31);
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[18]);
                p.r[2] = p.r16(p.r[5].wrapping_add(0x0000002C)) as u32;
                p.r[19] = p.r[19] | p.r[3];
                p.r[2] = p.r[2] | p.r[3];
                p.w16(p.r[5].wrapping_add(0x0000002C), p.r[2] as u16);
                p.pc = 0x80145804;
            }
            0x801457DC => {
                p.cycles += 10;
                p.r[2] = 0u32 | 0x1;
                p.r[2] = p.r[2] << (p.r[17] & 31);
                p.r[2] = !(0u32 | p.r[2]);
                p.w32(p.r[4].wrapping_add(0x00000000), 0u32);
                p.r[3] = 0x80180000;
                p.r[3] = p.r16(p.r[3].wrapping_add(0xFFFFD00C)) as u32;
                p.r[19] = p.r[19] & p.r[2];
                p.r[3] = p.r[3] & p.r[2];
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0xFFFFD00C), p.r[3] as u16);
                p.pc = 0x80145804;
            }
            0x80145804 => {
                p.cycles += 2;
                let b_taken = p.r[17] != 0u32;
                p.r[2] = 0u32 | 0x4;
                p.pc = if b_taken { 0x80145828 } else { 0x8014580C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014580c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014580C => {
                p.cycles += 3;
                p.r[16] = if p.r[18] < 0x00000001 { 1 } else { 0 };
                p.r[31] = 0x80145818;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80145EA0;
                return;
            }
            0x80145818 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x3;
                p.r[31] = 0x80145824;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80145EB0;
                return;
            }
            0x80145824 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x4;
                p.pc = 0x80145828;
            }
            0x80145828 => {
                p.cycles += 2;
                let b_taken = p.r[17] != p.r[2];
                p.r[2] = 0u32 | 0x5;
                p.pc = if b_taken { 0x80145840 } else { 0x80145830 };
            }
            0x80145830 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8014583C;
                p.r[5] = if p.r[18] < 0x00000001 { 1 } else { 0 };
                p.pc = 0x80145EB0;
                return;
            }
            0x8014583C => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x5;
                p.pc = 0x80145840;
            }
            0x80145840 => {
                p.cycles += 2;
                let b_taken = p.r[17] != p.r[2];
                p.r[2] = 0u32 | 0x6;
                p.pc = if b_taken { 0x80145858 } else { 0x80145848 };
            }
            0x80145848 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x1;
                p.r[31] = 0x80145854;
                p.r[5] = if p.r[18] < 0x00000001 { 1 } else { 0 };
                p.pc = 0x80145EB0;
                return;
            }
            0x80145854 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x6;
                p.pc = 0x80145858;
            }
            0x80145858 => {
                p.cycles += 2;
                let b_taken = p.r[17] != p.r[2];
                p.r[4] = 0u32 | 0x2;
                p.pc = if b_taken { 0x80145868 } else { 0x80145860 };
            }
            0x80145860 => {
                p.cycles += 2;
                p.r[31] = 0x80145868;
                p.r[5] = if p.r[18] < 0x00000001 { 1 } else { 0 };
                p.pc = 0x80145EB0;
                return;
            }
            0x80145868 => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE06C));
                                p.w16(p.r[2].wrapping_add(0x00000000), p.r[19] as u16);
                p.r[2] = p.r[20].wrapping_add(0u32);
                p.pc = 0x8014587C;
            }
            0x8014587C => {
                p.cycles += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801458A0 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0xFFFFCFDC);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8014593C } else { 0x801458C4 };
            }
            0x801458C4 => {
                p.cycles += 2;
                p.r[31] = 0x801458CC;
                p.pc = 0x80145E80;
                return;
            }
            0x801458CC => {
                p.cycles += 26;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE06C));
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFE070));
                p.r[3] = p.r16(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0xFFFFD00E), p.r[3] as u16);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFE068));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFD010), p.r[3]);
                p.w16(p.r[2].wrapping_add(0x00000000), 0u32 as u16);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.w16(p.r[4].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFE070));
                p.r[3] = 0x77770000;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[3] = p.r[3] | 0x7777;
                p.r[2] = p.r[2] & p.r[3];
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[2]);
                p.r[31] = 0x80145934;
                p.pc = 0x80145E60;
                return;
            }
            0x80145934 => {
                p.cycles += 2;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.w16(p.r[2].wrapping_add(0x00000000), 0u32 as u16);
                p.pc = 0x8014593C;
            }
            0x8014593C => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80145950 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0xFFFFCFDC);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801459C0 } else { 0x80145974 };
                if b_taken { return; }
            }
            0x80145974 => {
                p.cycles += 2;
                p.r[31] = 0x8014597C;
                p.r[4] = p.r[16].wrapping_add(0x00000038);
                p.pc = 0x80145E70;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

