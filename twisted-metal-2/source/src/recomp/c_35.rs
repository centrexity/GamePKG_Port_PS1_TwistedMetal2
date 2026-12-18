// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80106D80 {
        if v_pc >= 0x801063B0 && v_pc <= 0x80106524 { f_801063b0(p); return; }
        if v_pc >= 0x8010652C && v_pc <= 0x801066A8 { f_8010652c(p); return; }
        if v_pc >= 0x801066B0 && v_pc <= 0x80106800 { f_801066b0(p); return; }
        if v_pc >= 0x80106808 && v_pc <= 0x80106924 { f_80106808(p); return; }
        if v_pc >= 0x80106928 && v_pc <= 0x80106A68 { f_80106928(p); return; }
        if v_pc >= 0x80106A6C && v_pc <= 0x80106B50 { f_80106a6c(p); return; }
        if v_pc >= 0x80106B68 && v_pc <= 0x80106C80 { f_80106b68(p); return; }
        if v_pc >= 0x80106C98 && v_pc <= 0x80106D74 { f_80106c98(p); return; }
    } else {
        if v_pc >= 0x80106D80 && v_pc <= 0x80106E98 { f_80106d80(p); return; }
        if v_pc >= 0x80106EAC && v_pc <= 0x80107088 { f_80106eac(p); return; }
        if v_pc >= 0x80107094 && v_pc <= 0x80107348 { f_80107094(p); return; }
        if v_pc >= 0x80107350 && v_pc <= 0x801074CC { f_80107350(p); return; }
        if v_pc >= 0x801074E4 && v_pc <= 0x80107658 { f_801074e4(p); return; }
        if v_pc >= 0x80107660 && v_pc <= 0x80107764 { f_80107660(p); return; }
        if v_pc >= 0x80107768 && v_pc <= 0x8010786C { f_80107768(p); return; }
        if v_pc >= 0x80107878 && v_pc <= 0x8010795C { f_80107878(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_801063b0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801063B0 => {
                p.cycles += 2;
                p.r[31] = 0x801063B8;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x801063B8 => {
                p.cycles += 2;
                p.r[31] = 0x801063C0;
                p.pc = 0x800D3590;
                return;
            }
            0x801063C0 => {
                p.cycles += 2;
                p.r[31] = 0x801063C8;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x801063C8 => {
                p.cycles += 2;
                p.r[4] = 0u32 | 0x2D;
                p.pc = 0x80107364;
                return;
            }
            0x801063D0 => {
                p.cycles += 3;
                p.r[5] = p.r[30] & 0xFF;
                p.r[31] = 0x801063DC;
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8010A5F0;
                return;
            }
            0x801063DC => {
                p.cycles += 2;
                p.pc = 0x80107374;
                return;
            }
            0x801063E4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[29].wrapping_add(0x00000058);
                p.pc = if b_taken { 0x80106428 } else { 0x801063F4 };
            }
            0x801063F4 => {
                p.cycles += 5;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[6] = p.r[30] & 0xFF;
                p.w8(p.r[19].wrapping_add(0x00000005), 0u32 as u8);
                p.r[31] = 0x80106408;
                p.pc = 0x8010A2AC;
                return;
            }
            0x80106408 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000002C));
                p.w32(p.r[29].wrapping_add(0x0000004C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.r[2] = p.r[2] & 0xFFF;
                p.pc = 0x80106450;
            }
            0x80106428 => {
                p.cycles += 3;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[31] = 0x80106434;
                p.r[6] = p.r[30] & 0xFF;
                p.pc = 0x80109F94;
                return;
            }
            0x80106434 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000002C));
                                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000030));
                                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.pc = 0x80106450;
            }
            0x80106450 => {
                p.cycles += 16;
                                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                p.r[2] = p.r16(p.r[23].wrapping_add(0x000000E0)) as u32;
                p.w32(p.r[29].wrapping_add(0x0000002C), 0u32);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r16(p.r[23].wrapping_add(0x00000044)) as u32;
                p.r[4] = p.r[18].wrapping_add(0x00000050);
                p.r[5] = p.r[29].wrapping_add(0x00000028);
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000008);
                p.r[31] = 0x80106490;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.pc = 0x80154118;
                return;
            }
            0x80106490 => {
                p.cycles += 23;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000070)) as u32;
                p.r[6] = p.r[29].wrapping_add(0x00000048);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = 0u32 | 0xC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.r[4] = p.r[8] << 16;
                p.r[31] = 0x801064EC;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x800D9E60;
                return;
            }
            0x801064EC => {
                p.cycles += 3;
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                p.r[2] = p.r[30] & 0xFF;
                p.pc = if b_taken { 0x80107374 } else { 0x801064F8 };
                if b_taken { return; }
            }
            0x801064F8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x31;
                p.pc = if b_taken { 0x8010650C } else { 0x80106500 };
            }
            0x80106500 => {
                p.cycles += 3;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8010736C;
                return;
            }
            0x8010650C => {
                p.cycles += 2;
                p.r[31] = 0x80106514;
                p.pc = 0x800D1C18;
                return;
            }
            0x80106514 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.pc = if b_taken { 0x8010652C } else { 0x8010651C };
                if b_taken { return; }
            }
            0x8010651C => {
                p.cycles += 2;
                p.r[31] = 0x80106524;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.pc = 0x800D3550;
                return;
            }
            0x80106524 => {
                p.cycles += 2;
                p.pc = 0x80106534;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010652c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010652C => {
                p.cycles += 2;
                p.r[31] = 0x80106534;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x80106534 => {
                p.cycles += 2;
                p.r[31] = 0x8010653C;
                p.pc = 0x800D3590;
                return;
            }
            0x8010653C => {
                p.cycles += 2;
                p.r[31] = 0x80106544;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x80106544 => {
                p.cycles += 2;
                p.r[4] = 0u32 | 0x31;
                p.pc = 0x80107364;
                return;
            }
            0x8010654C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[29].wrapping_add(0x00000058);
                p.pc = if b_taken { 0x80106590 } else { 0x8010655C };
            }
            0x8010655C => {
                p.cycles += 5;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[6] = p.r[30] & 0xFF;
                p.w8(p.r[19].wrapping_add(0x00000005), 0u32 as u8);
                p.r[31] = 0x80106570;
                p.pc = 0x8010A2AC;
                return;
            }
            0x80106570 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000002C));
                p.w32(p.r[29].wrapping_add(0x0000004C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.r[2] = p.r[2] & 0xFFF;
                p.pc = 0x801065B8;
            }
            0x80106590 => {
                p.cycles += 3;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[31] = 0x8010659C;
                p.r[6] = p.r[30] & 0xFF;
                p.pc = 0x80109F94;
                return;
            }
            0x8010659C => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000002C));
                                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000030));
                                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.pc = 0x801065B8;
            }
            0x801065B8 => {
                p.cycles += 16;
                                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                p.r[2] = p.r16(p.r[23].wrapping_add(0x000000E0)) as u32;
                p.w32(p.r[29].wrapping_add(0x0000002C), 0u32);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r16(p.r[23].wrapping_add(0x00000044)) as u32;
                p.r[4] = p.r[18].wrapping_add(0x00000050);
                p.r[5] = p.r[29].wrapping_add(0x00000028);
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000008);
                p.r[31] = 0x801065F8;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.pc = 0x80154118;
                return;
            }
            0x801065F8 => {
                p.cycles += 25;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[8]);
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000070)) as u32;
                p.r[6] = p.r[29].wrapping_add(0x00000048);
                p.r[2] = 0u32 | 0xA;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.r[4] = p.r[8] << 16;
                p.r[31] = 0x8010665C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x800D98E0;
                return;
            }
            0x8010665C => {
                p.cycles += 4;
                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[17] as i32) < 0;
                p.r[2] = p.r[30] & 0xFF;
                p.pc = if b_taken { 0x80107374 } else { 0x8010666C };
                if b_taken { return; }
            }
            0x8010666C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x33;
                p.pc = if b_taken { 0x80106680 } else { 0x80106674 };
            }
            0x80106674 => {
                p.cycles += 3;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x801066C4;
                return;
            }
            0x80106680 => {
                p.cycles += 2;
                p.r[31] = 0x80106688;
                p.pc = 0x800D1C18;
                return;
            }
            0x80106688 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.pc = if b_taken { 0x801066A0 } else { 0x80106690 };
            }
            0x80106690 => {
                p.cycles += 2;
                p.r[31] = 0x80106698;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.pc = 0x800D3550;
                return;
            }
            0x80106698 => {
                p.cycles += 2;
                p.pc = 0x801066A8;
            }
            0x801066A0 => {
                p.cycles += 2;
                p.r[31] = 0x801066A8;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x801066A8 => {
                p.cycles += 2;
                p.r[31] = 0x801066B0;
                p.pc = 0x800D3590;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801066b0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801066B0 => {
                p.cycles += 2;
                p.r[31] = 0x801066B8;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x801066B8 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x33;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.pc = 0x801066C4;
            }
            0x801066C4 => {
                p.cycles += 5;
                p.r[7] = 0u32 | 0x63;
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.r[31] = 0x801066D8;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x800D33FC;
                return;
            }
            0x801066D8 => {
                p.cycles += 2;
                p.pc = 0x80107374;
                return;
            }
            0x801066E0 => {
                p.cycles += 6;
                p.r[7] = 0x80180000;
                p.r[7] = p.r[7].wrapping_add(0x00004DC0);
                p.r[2] = (p.r16(p.r[7].wrapping_add(0x00000000)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) > 0;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8010684C } else { 0x801066F8 };
                if b_taken { return; }
            }
            0x801066F8 => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000564));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.r[3] = 0u32 | 0x1;
                p.w32(p.r[8].wrapping_add(0x00000008), 0u32);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000004)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80106728 } else { 0x8010671C };
            }
            0x8010671C => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000568));
                                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.pc = 0x80106728;
            }
            0x80106728 => {
                p.cycles += 20;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000564));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.r[2] = 0u32 | 0x53;
                p.w16(p.r[7].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[5] = p.r[8].wrapping_add(0x000000A8);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000080));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00004DCC), p.r[8]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.r[6] = 0u32 | 0xC;
                p.r[2] = 0u32 | 0x2;
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00004DC4), p.r[2] as u16);
                p.r[2] = p.r[23].wrapping_add(0x000000A4);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00004DC8), p.r[2]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00004DD0), p.r[8]);
                p.r[31] = 0x80106778;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x80138878;
                return;
            }
            0x80106778 => {
                p.cycles += 7;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000568));
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00004DD0));
                p.r[6] = 0u32 | 0xC;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.r[31] = 0x80106794;
                p.r[5] = p.r[5].wrapping_add(0x000000A8);
                p.pc = 0x80138878;
                return;
            }
            0x80106794 => {
                p.cycles += 7;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000568));
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00004DD0));
                p.r[6] = 0u32 | 0x8;
                p.r[4] = p.r[4].wrapping_add(0x000000A0);
                p.r[31] = 0x801067B0;
                p.r[5] = p.r[5].wrapping_add(0x000000A0);
                p.pc = 0x80138878;
                return;
            }
            0x801067B0 => {
                p.cycles += 2;
                p.r[31] = 0x801067B8;
                p.r[4] = 0u32 | 0xA0;
                p.pc = 0x80114E88;
                return;
            }
            0x801067B8 => {
                p.cycles += 3;
                p.r[2] = p.r[30] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x35;
                p.pc = if b_taken { 0x801067D0 } else { 0x801067C4 };
            }
            0x801067C4 => {
                p.cycles += 3;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80106814;
                return;
            }
            0x801067D0 => {
                p.cycles += 2;
                p.r[31] = 0x801067D8;
                p.pc = 0x800D1C18;
                return;
            }
            0x801067D8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.pc = if b_taken { 0x801067F0 } else { 0x801067E0 };
            }
            0x801067E0 => {
                p.cycles += 2;
                p.r[31] = 0x801067E8;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.pc = 0x800D3550;
                return;
            }
            0x801067E8 => {
                p.cycles += 2;
                p.pc = 0x801067F8;
            }
            0x801067F0 => {
                p.cycles += 2;
                p.r[31] = 0x801067F8;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x801067F8 => {
                p.cycles += 2;
                p.r[31] = 0x80106800;
                p.pc = 0x800D3590;
                return;
            }
            0x80106800 => {
                p.cycles += 2;
                p.r[31] = 0x80106808;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80106808(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80106808 => {
                p.cycles += 1;
                p.r[4] = 0u32 | 0x35;
                p.pc = 0x8010680C;
            }
            0x8010680C => {
                p.cycles += 2;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80106814;
            }
            0x80106814 => {
                p.cycles += 2;
                p.r[31] = 0x8010681C;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x8010681C => {
                p.cycles += 3;
                p.r[2] = p.r[30] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80107374 } else { 0x80106828 };
                if b_taken { return; }
            }
            0x80106828 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x00000001)) as u32;
                p.r[3] = 0u32 | 0x1;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80107374 } else { 0x80106840 };
                if b_taken { return; }
            }
            0x80106840 => {
                p.cycles += 3;
                p.w8(p.r[22].wrapping_add(0x00000458), p.r[2] as u8);
                p.pc = 0x80107374;
                return;
            }
            0x8010684C => {
                p.cycles += 8;
                p.w16(p.r[19].wrapping_add(0x00000026), p.r[2] as u16);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[19].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000E)) as u32;
                p.pc = 0x80107374;
                return;
            }
            0x8010686C => {
                p.cycles += 3;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80106878;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80124384;
                return;
            }
            0x80106878 => {
                p.cycles += 3;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.r[31] = 0x80106884;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111AB0;
                return;
            }
            0x80106884 => {
                p.cycles += 2;
                p.r[21] = 0u32.wrapping_add(0u32);
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000088));
                p.pc = 0x8010688C;
            }
            0x8010688C => {
                p.cycles += 2;
                p.r[31] = 0x80106894;
                p.pc = 0x8011CED0;
                return;
            }
            0x80106894 => {
                p.cycles += 3;
                p.r[2] = if (p.r[21] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801069F0 } else { 0x801068A0 };
                if b_taken { return; }
            }
            0x801068A0 => {
                p.cycles += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000088));
                                let b_taken = p.r[8] == p.r[21];
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.pc = if b_taken { 0x801069E8 } else { 0x801068B0 };
                if b_taken { return; }
            }
            0x801068B0 => {
                p.cycles += 2;
                p.r[31] = 0x801068B8;
                p.r[5] = p.r[29].wrapping_add(0x0000005C);
                p.pc = 0x8011CFD0;
                return;
            }
            0x801068B8 => {
                p.cycles += 3;
                p.r[16] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[16] == 0u32;
                p.pc = if b_taken { 0x801069E8 } else { 0x801068C4 };
                if b_taken { return; }
            }
            0x801068C4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x0000005C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80106900 } else { 0x801068D4 };
            }
            0x801068D4 => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[19] = p.r[16].wrapping_add(0x000006FC);
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[20] = p.r[16].wrapping_add(0x0000009C);
                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x801068F8;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CB50;
                return;
            }
            0x801068F8 => {
                p.cycles += 2;
                p.r[22] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80106928;
                return;
            }
            0x80106900 => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[19] = p.r[16].wrapping_add(0x0000073C);
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[20] = p.r[16].wrapping_add(0x0000006C);
                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80106924;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CB70;
                return;
            }
            0x80106924 => {
                p.cycles += 1;
                p.r[22] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80106928;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80106928(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80106928 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000088));
                p.r[31] = 0x80106934;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011EBE0;
                return;
            }
            0x80106934 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 800 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801069E8 } else { 0x80106940 };
            }
            0x80106940 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801069E8 } else { 0x80106950 };
            }
            0x80106950 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010696C } else { 0x80106968 };
            }
            0x80106968 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010696C;
            }
            0x8010696C => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 200 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x801069E8 } else { 0x80106978 };
            }
            0x80106978 => {
                p.cycles += 2;
                p.r[31] = 0x80106980;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801116E0;
                return;
            }
            0x80106980 => {
                p.cycles += 5;
                p.r[5] = p.r8(p.r[29].wrapping_add(0x0000005C)) as u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x7;
                p.r[31] = 0x80106994;
                p.r[7] = 0u32 | 0x1;
                p.pc = 0x800E5FFC;
                return;
            }
            0x80106994 => {
                p.cycles += 21;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[2]);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.r[4] = p.r32(p.r[22].wrapping_add(0x00000118));
                p.r[5] = 0u32 | 0xF;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801069E8;
                p.r[7] = 0u32 | 0x2;
                p.pc = 0x800E5628;
                return;
            }
            0x801069E8 => {
                p.cycles += 2;
                p.r[21] = p.r[21].wrapping_add(0x00000001);
                p.pc = 0x8010688C;
                return;
            }
            0x801069F0 => {
                p.cycles += 3;
                p.r[2] = p.r[30] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80106BB0 } else { 0x801069FC };
                if b_taken { return; }
            }
            0x801069FC => {
                p.cycles += 2;
                p.r[31] = 0x80106A04;
                p.pc = 0x801250CC;
                return;
            }
            0x80106A04 => {
                p.cycles += 2;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80106A0C;
            }
            0x80106A0C => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x80106B9C } else { 0x80106A20 };
                if b_taken { return; }
            }
            0x80106A20 => {
                p.cycles += 10;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[6] = p.r32(p.r[16].wrapping_add(0x00000010));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x80106A4C } else { 0x80106A48 };
            }
            0x80106A48 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x80106A4C;
            }
            0x80106A4C => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80106A5C } else { 0x80106A58 };
            }
            0x80106A58 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80106A5C;
            }
            0x80106A5C => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x80106A6C } else { 0x80106A68 };
                if b_taken { return; }
            }
            0x80106A68 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x80106A6C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80106a6c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80106A6C => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80106AA8 } else { 0x80106A78 };
            }
            0x80106A78 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80106A94 } else { 0x80106A90 };
            }
            0x80106A90 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80106A94;
            }
            0x80106A94 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80106B50 } else { 0x80106AA0 };
            }
            0x80106AA0 => {
                p.cycles += 2;
                p.pc = 0x80106AD0;
            }
            0x80106AA8 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80106AC4 } else { 0x80106AC0 };
            }
            0x80106AC0 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80106AC4;
            }
            0x80106AC4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80106B50 } else { 0x80106AD0 };
            }
            0x80106AD0 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80106AF0 } else { 0x80106AEC };
            }
            0x80106AEC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80106AF0;
            }
            0x80106AF0 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x80106B00 } else { 0x80106AFC };
            }
            0x80106AFC => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x80106B00;
            }
            0x80106B00 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80106B1C } else { 0x80106B0C };
            }
            0x80106B0C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x80106B2C;
            }
            0x80106B1C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x80106B2C;
            }
            0x80106B2C => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80106B38 } else { 0x80106B34 };
            }
            0x80106B34 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80106B38;
            }
            0x80106B38 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 100 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80106B7C } else { 0x80106B48 };
                if b_taken { return; }
            }
            0x80106B48 => {
                p.cycles += 2;
                p.r[16] = p.r[16].wrapping_add(0x00000014);
                p.pc = 0x80106BA0;
                return;
            }
            0x80106B50 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80106B6C } else { 0x80106B68 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80106b68(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80106B68 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80106B6C;
            }
            0x80106B6C => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 100 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80106B9C } else { 0x80106B7C };
            }
            0x80106B7C => {
                p.cycles += 8;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[6] = 0u32 | 0xF;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80106B9C;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80125118;
                return;
            }
            0x80106B9C => {
                p.cycles += 1;
                p.r[16] = p.r[16].wrapping_add(0x00000014);
                p.pc = 0x80106BA0;
            }
            0x80106BA0 => {
                p.cycles += 4;
                p.r[2] = p.r[17].wrapping_add(0x000003E8);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80106A0C } else { 0x80106BB0 };
                if b_taken { return; }
            }
            0x80106BB0 => {
                p.cycles += 2;
                p.r[31] = 0x80106BB8;
                p.r[21] = 0u32.wrapping_add(0u32);
                p.pc = 0x80126454;
                return;
            }
            0x80106BB8 => {
                p.cycles += 1;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80106BBC;
            }
            0x80106BBC => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x80106D64 } else { 0x80106BD4 };
                if b_taken { return; }
            }
            0x80106BD4 => {
                p.cycles += 19;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFF0FC);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[4]);
                p.r[7] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000A8));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x80106C24 } else { 0x80106C20 };
            }
            0x80106C20 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x80106C24;
            }
            0x80106C24 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80106C34 } else { 0x80106C30 };
            }
            0x80106C30 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80106C34;
            }
            0x80106C34 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x80106C44 } else { 0x80106C40 };
            }
            0x80106C40 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x80106C44;
            }
            0x80106C44 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80106C80 } else { 0x80106C50 };
            }
            0x80106C50 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80106C6C } else { 0x80106C68 };
            }
            0x80106C68 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80106C6C;
            }
            0x80106C6C => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80106D2C } else { 0x80106C78 };
                if b_taken { return; }
            }
            0x80106C78 => {
                p.cycles += 2;
                p.pc = 0x80106CA8;
                return;
            }
            0x80106C80 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80106C9C } else { 0x80106C98 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80106c98(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80106C98 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80106C9C;
            }
            0x80106C9C => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80106D2C } else { 0x80106CA8 };
            }
            0x80106CA8 => {
                p.cycles += 8;
                p.r[6] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80106CCC } else { 0x80106CC8 };
            }
            0x80106CC8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80106CCC;
            }
            0x80106CCC => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x80106CDC } else { 0x80106CD8 };
            }
            0x80106CD8 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x80106CDC;
            }
            0x80106CDC => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80106CF8 } else { 0x80106CE8 };
            }
            0x80106CE8 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x80106D08;
            }
            0x80106CF8 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x80106D08;
            }
            0x80106D08 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80106D14 } else { 0x80106D10 };
            }
            0x80106D10 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80106D14;
            }
            0x80106D14 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 100 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.pc = if b_taken { 0x80106D5C } else { 0x80106D24 };
            }
            0x80106D24 => {
                p.cycles += 2;
                p.r[21] = p.r[21].wrapping_add(0x00000001);
                p.pc = 0x80106D68;
            }
            0x80106D2C => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x80106D4C } else { 0x80106D48 };
            }
            0x80106D48 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x80106D4C;
            }
            0x80106D4C => {
                p.cycles += 4;
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[3] = if (p.r[3] as i32) < 100 { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.pc = if b_taken { 0x80106D64 } else { 0x80106D5C };
            }
            0x80106D5C => {
                p.cycles += 2;
                p.r[31] = 0x80106D64;
                p.r[5] = p.r[29].wrapping_add(0x00000060);
                p.pc = 0x80127228;
                return;
            }
            0x80106D64 => {
                p.cycles += 1;
                p.r[21] = p.r[21].wrapping_add(0x00000001);
                p.pc = 0x80106D68;
            }
            0x80106D68 => {
                p.cycles += 3;
                p.r[2] = if (p.r[21] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x0000003C);
                p.pc = if b_taken { 0x80106BBC } else { 0x80106D74 };
                if b_taken { return; }
            }
            0x80106D74 => {
                p.cycles += 3;
                p.r[2] = p.r[30] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x37;
                p.pc = if b_taken { 0x80106D8C } else { 0x80106D80 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80106d80(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80106D80 => {
                p.cycles += 3;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8010736C;
                return;
            }
            0x80106D8C => {
                p.cycles += 2;
                p.r[31] = 0x80106D94;
                p.pc = 0x800D1C18;
                return;
            }
            0x80106D94 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.pc = if b_taken { 0x80106DAC } else { 0x80106D9C };
            }
            0x80106D9C => {
                p.cycles += 2;
                p.r[31] = 0x80106DA4;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.pc = 0x800D3550;
                return;
            }
            0x80106DA4 => {
                p.cycles += 2;
                p.pc = 0x80106DB4;
            }
            0x80106DAC => {
                p.cycles += 2;
                p.r[31] = 0x80106DB4;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x80106DB4 => {
                p.cycles += 2;
                p.r[31] = 0x80106DBC;
                p.pc = 0x800D3590;
                return;
            }
            0x80106DBC => {
                p.cycles += 2;
                p.r[31] = 0x80106DC4;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x80106DC4 => {
                p.cycles += 2;
                p.r[4] = 0u32 | 0x37;
                p.pc = 0x80107364;
                return;
            }
            0x80106DCC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000048));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80107374 } else { 0x80106DDC };
                if b_taken { return; }
            }
            0x80106DDC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80107374 } else { 0x80106DEC };
                if b_taken { return; }
            }
            0x80106DEC => {
                p.cycles += 2;
                p.r[31] = 0x80106DF4;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x8010EEA8;
                return;
            }
            0x80106DF4 => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000048));
                                p.w8(p.r[2].wrapping_add(0x0000000B), 0u32 as u8);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000048));
                p.r[3] = 0u32 | 0x1;
                p.w8(p.r[2].wrapping_add(0x00000000), p.r[3] as u8);
                p.r[2] = p.r[30] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80107374 } else { 0x80106E18 };
                if b_taken { return; }
            }
            0x80106E18 => {
                p.cycles += 3;
                p.w8(p.r[22].wrapping_add(0x00000458), p.r[3] as u8);
                p.pc = 0x80107374;
                return;
            }
            0x80106E24 => {
                p.cycles += 6;
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x00004E70);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80107374 } else { 0x80106E3C };
                if b_taken { return; }
            }
            0x80106E3C => {
                p.cycles += 6;
                p.r[2] = 0x80180000;
                p.r[2] = (p.r16(p.r[2].wrapping_add(0x00004E14)) as i16 as i32) as u32;
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0x00004E10), p.r[30] as u8);
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[30] & 0xFF;
                p.pc = if b_taken { 0x80106EB4 } else { 0x80106E54 };
                if b_taken { return; }
            }
            0x80106E54 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x915;
                p.pc = if b_taken { 0x80106EB4 } else { 0x80106E5C };
                if b_taken { return; }
            }
            0x80106E5C => {
                p.cycles += 7;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00004E14), 0u32 as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00004E16), 0u32 as u16);
                p.r[31] = 0x80106E78;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80124384;
                return;
            }
            0x80106E78 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004E70));
                                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80106E98;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x801117B4;
                return;
            }
            0x80106E98 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000088));
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80106EAC;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x8010B5C4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80106eac(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80106EAC => {
                p.cycles += 2;
                p.pc = 0x80107374;
                return;
            }
            0x80106EB4 => {
                p.cycles += 15;
                p.r[4] = 0u32 | 0x915;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000070)) as u32;
                p.r[16] = 0u32 | 0x1;
                p.r[2] = 0u32 | 0x64;
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00004E14), p.r[16] as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00004E16), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00004E6C), p.r[19]);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00004E12), p.r[8] as u16);
                p.r[31] = 0x80106EF0;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80124384;
                return;
            }
            0x80106EF0 => {
                p.cycles += 18;
                p.w16(p.r[19].wrapping_add(0x00000026), p.r[16] as u16);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[19].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000E)) as u32;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00004E70));
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004E70));
                                p.w32(p.r[2].wrapping_add(0x0000000C), 0u32);
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80106F64 } else { 0x80106F38 };
            }
            0x80106F38 => {
                p.cycles += 11;
                p.w8(p.r[19].wrapping_add(0x00000005), 0u32 as u8);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000002C));
                p.w32(p.r[29].wrapping_add(0x0000004C), 0u32);
                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.r[2] = p.r[2] & 0xFFF;
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.r[2] = p.r[2] & 0xFFF;
                p.pc = 0x80106F80;
            }
            0x80106F64 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000002C));
                                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000030));
                                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.pc = 0x80106F80;
            }
            0x80106F80 => {
                p.cycles += 24;
                                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00004E70));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000048));
                                p.w16(p.r[3].wrapping_add(0x000000A0), p.r[2] as u16);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00004E70));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000004C));
                                p.w16(p.r[3].wrapping_add(0x000000A2), p.r[2] as u16);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00004E70));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000050));
                                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00004E70));
                p.r[17] = p.r[18].wrapping_add(0x00000020);
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = 0u32 | 0xC;
                p.r[31] = 0x80106FE0;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x80138878;
                return;
            }
            0x80106FE0 => {
                p.cycles += 6;
                p.r[2] = 0u32 | 0x42;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00004E1C), p.r[2]);
                p.r[2] = p.r[30] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x3B;
                p.pc = if b_taken { 0x80107004 } else { 0x80106FF8 };
            }
            0x80106FF8 => {
                p.cycles += 3;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8010736C;
                return;
            }
            0x80107004 => {
                p.cycles += 2;
                p.r[31] = 0x8010700C;
                p.pc = 0x800D1C18;
                return;
            }
            0x8010700C => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x80107024 } else { 0x80107014 };
            }
            0x80107014 => {
                p.cycles += 2;
                p.r[31] = 0x8010701C;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D3550;
                return;
            }
            0x8010701C => {
                p.cycles += 2;
                p.pc = 0x8010702C;
            }
            0x80107024 => {
                p.cycles += 2;
                p.r[31] = 0x8010702C;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x8010702C => {
                p.cycles += 2;
                p.r[31] = 0x80107034;
                p.pc = 0x800D3590;
                return;
            }
            0x80107034 => {
                p.cycles += 2;
                p.r[31] = 0x8010703C;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x8010703C => {
                p.cycles += 2;
                p.r[4] = 0u32 | 0x3B;
                p.pc = 0x80107364;
                return;
            }
            0x80107044 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[29].wrapping_add(0x00000058);
                p.pc = if b_taken { 0x80107088 } else { 0x80107054 };
            }
            0x80107054 => {
                p.cycles += 5;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[6] = p.r[30] & 0xFF;
                p.w8(p.r[19].wrapping_add(0x00000005), 0u32 as u8);
                p.r[31] = 0x80107068;
                p.pc = 0x8010A2AC;
                return;
            }
            0x80107068 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000002C));
                p.w32(p.r[29].wrapping_add(0x0000004C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.r[2] = p.r[2] & 0xFFF;
                p.pc = 0x801070B0;
                return;
            }
            0x80107088 => {
                p.cycles += 3;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[31] = 0x80107094;
                p.r[6] = p.r[30] & 0xFF;
                p.pc = 0x80109F94;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80107094(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80107094 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000002C));
                                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000030));
                                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.pc = 0x801070B0;
            }
            0x801070B0 => {
                p.cycles += 18;
                                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                p.r[2] = p.r16(p.r[23].wrapping_add(0x000000E0)) as u32;
                p.r[20] = p.r[18].wrapping_add(0x00000050);
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), 0u32);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r16(p.r[23].wrapping_add(0x00000044)) as u32;
                p.r[17] = p.r[29].wrapping_add(0x00000028);
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000008);
                p.r[31] = 0x801070F8;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.pc = 0x80154118;
                return;
            }
            0x801070F8 => {
                p.cycles += 27;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000070)) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[21] = 0u32 | 0xA;
                p.r[16] = p.r[29].wrapping_add(0x00000048);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[2] = p.r[8] << 16;
                p.r[19] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000B28);
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.r[31] = 0x80107164;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x800DA448;
                return;
            }
            0x80107164 => {
                p.cycles += 18;
                p.r[2] = p.r16(p.r[23].wrapping_add(0x000000D8)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r16(p.r[23].wrapping_add(0x000000DA)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r16(p.r[23].wrapping_add(0x000000DC)) as u32;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[31] = 0x801071AC;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.pc = 0x80154118;
                return;
            }
            0x801071AC => {
                p.cycles += 24;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000B30);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8010720C;
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x800DA448;
                return;
            }
            0x8010720C => {
                p.cycles += 3;
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                p.pc = if b_taken { 0x80107230 } else { 0x80107218 };
            }
            0x80107218 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[23].wrapping_add(0x000000D8)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.pc = 0x80107230;
            }
            0x80107230 => {
                p.cycles += 13;
                p.r[2] = p.r16(p.r[23].wrapping_add(0x000000DA)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r16(p.r[23].wrapping_add(0x000000DC)) as u32;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[31] = 0x80107264;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.pc = 0x80154118;
                return;
            }
            0x80107264 => {
                p.cycles += 24;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000B10);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x801072C4;
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x800DA448;
                return;
            }
            0x801072C4 => {
                p.cycles += 3;
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                p.pc = if b_taken { 0x801072E0 } else { 0x801072D0 };
            }
            0x801072D0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(0x000000C8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.pc = 0x801072E0;
            }
            0x801072E0 => {
                p.cycles += 8;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.r[2] = 0u32 | 0x7;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[4] = p.r32(p.r[8].wrapping_add(0x00000118));
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80107300;
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x800D9AE0;
                return;
            }
            0x80107300 => {
                p.cycles += 3;
                p.r[2] = p.r[30] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0xD;
                p.pc = if b_taken { 0x80107318 } else { 0x8010730C };
            }
            0x8010730C => {
                p.cycles += 3;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8010736C;
                return;
            }
            0x80107318 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x00000034)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80107374 } else { 0x80107328 };
                if b_taken { return; }
            }
            0x80107328 => {
                p.cycles += 2;
                p.r[31] = 0x80107330;
                p.pc = 0x800D1C18;
                return;
            }
            0x80107330 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x80107348 } else { 0x80107338 };
            }
            0x80107338 => {
                p.cycles += 2;
                p.r[31] = 0x80107340;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x800D3550;
                return;
            }
            0x80107340 => {
                p.cycles += 2;
                p.pc = 0x80107350;
                return;
            }
            0x80107348 => {
                p.cycles += 2;
                p.r[31] = 0x80107350;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80107350(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80107350 => {
                p.cycles += 2;
                p.r[31] = 0x80107358;
                p.pc = 0x800D3590;
                return;
            }
            0x80107358 => {
                p.cycles += 2;
                p.r[31] = 0x80107360;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x80107360 => {
                p.cycles += 1;
                p.r[4] = 0u32 | 0xD;
                p.pc = 0x80107364;
            }
            0x80107364 => {
                p.cycles += 2;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8010736C;
            }
            0x8010736C => {
                p.cycles += 2;
                p.r[31] = 0x80107374;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x80107374 => {
                p.cycles += 3;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000080));
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[8].wrapping_add(0x00000009), p.r[2] as u8);
                p.pc = 0x80107380;
            }
            0x80107380 => {
                p.cycles += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x000000B4));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x000000B0));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x000000AC));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x000000A8));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x000000A4));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x000000A0));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000009C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000098));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000094));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000090));
                p.r[29] = p.r[29].wrapping_add(0x000000B8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801073B4 => {
                p.cycles += 7;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000D)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801073E4 } else { 0x801073D0 };
            }
            0x801073D0 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000D)) as u32;
                                p.r[2] = p.r[2] << 24;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x801073E8 } else { 0x801073E4 };
            }
            0x801073E4 => {
                p.cycles += 1;
                p.w8(p.r[4].wrapping_add(0x0000000D), 0u32 as u8);
                p.pc = 0x801073E8;
            }
            0x801073E8 => {
                p.cycles += 7;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000D)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[7] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[5] != p.r[2];
                p.pc = if b_taken { 0x801074E4 } else { 0x80107404 };
                if b_taken { return; }
            }
            0x80107404 => {
                p.cycles += 10;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000D)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[4].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000D)) as u32;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000D)) as u32;
                                p.r[2] = p.r[2] << 24;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[2] = p.r[6].wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x80107430 } else { 0x8010742C };
            }
            0x8010742C => {
                p.cycles += 1;
                p.w8(p.r[4].wrapping_add(0x0000000D), p.r[2] as u8);
                p.pc = 0x80107430;
            }
            0x80107430 => {
                p.cycles += 10;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000D)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 23) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                p.r[3] = p.r[6].wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x80107540 } else { 0x80107458 };
                if b_taken { return; }
            }
            0x80107458 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000D)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] == p.r[7];
                p.pc = if b_taken { 0x80107540 } else { 0x80107470 };
                if b_taken { return; }
            }
            0x80107470 => {
                p.cycles += 10;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000D)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[4].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000D)) as u32;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000D)) as u32;
                                p.r[2] = p.r[2] << 24;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010749C } else { 0x80107498 };
            }
            0x80107498 => {
                p.cycles += 1;
                p.w8(p.r[4].wrapping_add(0x0000000D), p.r[3] as u8);
                p.pc = 0x8010749C;
            }
            0x8010749C => {
                p.cycles += 10;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000D)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 23) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                p.pc = if b_taken { 0x80107540 } else { 0x801074C4 };
                if b_taken { return; }
            }
            0x801074C4 => {
                p.cycles += 2;
                p.pc = 0x80107458;
                if p.cycles >= p.next_event { return; }
            }
            0x801074CC => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000D)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] == p.r[7];
                p.pc = if b_taken { 0x80107540 } else { 0x801074E4 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801074e4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801074E4 => {
                p.cycles += 12;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000D)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w8(p.r[4].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000D)) as u32;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000D)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[6] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80107518 } else { 0x80107514 };
            }
            0x80107514 => {
                p.cycles += 1;
                p.w8(p.r[4].wrapping_add(0x0000000D), 0u32 as u8);
                p.pc = 0x80107518;
            }
            0x80107518 => {
                p.cycles += 10;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000D)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 23) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x801074CC } else { 0x80107540 };
                if b_taken { return; }
            }
            0x80107540 => {
                p.cycles += 10;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000D)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 23) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                p.pc = if b_taken { 0x8010756C } else { 0x80107568 };
            }
            0x80107568 => {
                p.cycles += 1;
                p.w8(p.r[4].wrapping_add(0x0000000D), p.r[6] as u8);
                p.pc = 0x8010756C;
            }
            0x8010756C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80107574 => {
                p.cycles += 2;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = 0x8010757C;
            }
            0x8010757C => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x000047B8)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = p.r[5].wrapping_add(0u32);
                p.pc = if b_taken { 0x801075C0 } else { 0x80107594 };
            }
            0x80107594 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x000047B4)) as i16 as i32) as u32;
                                let b_taken = p.r[2] == p.r[4];
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x801075C0 } else { 0x801075AC };
            }
            0x801075AC => {
                p.cycles += 4;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000014);
                p.pc = if b_taken { 0x8010757C } else { 0x801075BC };
                if p.cycles >= p.next_event { return; }
            }
            0x801075BC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x801075C0;
            }
            0x801075C0 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801075C8 => {
                p.cycles += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF98);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[30]);
                p.r[30] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[5]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[6]);
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000028), 0u32);
                p.pc = if b_taken { 0x80107624 } else { 0x80107608 };
            }
            0x80107608 => {
                p.cycles += 5;
                p.r[4] = p.r16(p.r[30].wrapping_add(0x00000000)) as u32;
                p.r[16] = p.r[30].wrapping_add(0x000006DC);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x8010761C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CB50;
                return;
            }
            0x8010761C => {
                p.cycles += 2;
                p.pc = 0x80107638;
            }
            0x80107624 => {
                p.cycles += 5;
                p.r[4] = p.r16(p.r[30].wrapping_add(0x00000004)) as u32;
                p.r[16] = p.r[30].wrapping_add(0x0000071C);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80107638;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CB70;
                return;
            }
            0x80107638 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[31] = 0x80107644;
                p.r[18] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80107574;
                return;
            }
            0x80107644 => {
                p.cycles += 3;
                p.r[21] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[21] as i32) < 0;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80107ACC } else { 0x80107650 };
                if b_taken { return; }
            }
            0x80107650 => {
                p.cycles += 2;
                p.r[31] = 0x80107658;
                p.r[23] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8011CEDC;
                return;
            }
            0x80107658 => {
                p.cycles += 2;
                p.r[31] = 0x80107660;
                p.r[22] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8011D0E0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80107660(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80107660 => {
                p.cycles += 7;
                p.r[19] = 0u32 | 0x50;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.r[20] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[18] = p.r32(p.r[18].wrapping_add(0x00000118));
                let b_taken = (p.r[22] as i32) <= 0;
                p.pc = if b_taken { 0x8010780C } else { 0x8010767C };
                if b_taken { return; }
            }
            0x8010767C => {
                p.cycles += 2;
                p.r[31] = 0x80107684;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011CB50;
                return;
            }
            0x80107684 => {
                p.cycles += 11;
                p.r[7] = p.r[2].wrapping_add(0u32);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000A8));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x801076B4 } else { 0x801076B0 };
            }
            0x801076B0 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x801076B4;
            }
            0x801076B4 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x801076C4 } else { 0x801076C0 };
            }
            0x801076C0 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x801076C4;
            }
            0x801076C4 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x801076D4 } else { 0x801076D0 };
            }
            0x801076D0 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x801076D4;
            }
            0x801076D4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80107710 } else { 0x801076E0 };
            }
            0x801076E0 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x801076FC } else { 0x801076F8 };
            }
            0x801076F8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x801076FC;
            }
            0x801076FC => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80107794 } else { 0x80107708 };
                if b_taken { return; }
            }
            0x80107708 => {
                p.cycles += 2;
                p.pc = 0x80107738;
            }
            0x80107710 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010772C } else { 0x80107728 };
            }
            0x80107728 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010772C;
            }
            0x8010772C => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80107794 } else { 0x80107738 };
                if b_taken { return; }
            }
            0x80107738 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80107758 } else { 0x80107754 };
            }
            0x80107754 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80107758;
            }
            0x80107758 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x80107768 } else { 0x80107764 };
                if b_taken { return; }
            }
            0x80107764 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x80107768;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80107768(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80107768 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80107784 } else { 0x80107774 };
            }
            0x80107774 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x801077A4;
            }
            0x80107784 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x801077A4;
            }
            0x80107794 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x801077A4;
            }
            0x801077A4 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x801077B0 } else { 0x801077AC };
            }
            0x801077AC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x801077B0;
            }
            0x801077B0 => {
                p.cycles += 5;
                p.r[3] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000118));
                                let b_taken = p.r[2] == p.r[18];
                p.r[2] = if (p.r[3] as i32) < 80 { 1 } else { 0 };
                p.pc = if b_taken { 0x801077FC } else { 0x801077C4 };
            }
            0x801077C4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[3] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x801077FC } else { 0x801077CC };
            }
            0x801077CC => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801077FC } else { 0x801077D4 };
            }
            0x801077D4 => {
                p.cycles += 4;
                p.r[19] = p.r[3].wrapping_add(0u32);
                p.r[23] = p.r32(p.r[7].wrapping_add(0x00000118));
                p.r[31] = 0x801077E4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x801077E4 => {
                p.cycles += 4;
                p.r[2] = p.r[2].wrapping_add(0x000006FC);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x801077F4;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.pc = 0x8011CEE8;
                return;
            }
            0x801077F4 => {
                p.cycles += 2;
                p.r[20] = 0u32 | 0x1;
                p.w32(p.r[28].wrapping_add(0x0000053C), p.r[2]);
                p.pc = 0x801077FC;
            }
            0x801077FC => {
                p.cycles += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[22] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010767C } else { 0x8010780C };
                if b_taken { return; }
            }
            0x8010780C => {
                p.cycles += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                                let b_taken = (p.r[8] as i32) <= 0;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x801079C8 } else { 0x8010781C };
                if b_taken { return; }
            }
            0x8010781C => {
                p.cycles += 2;
                p.r[31] = 0x80107824;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011D0EC;
                return;
            }
            0x80107824 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000005A0));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x801079B4 } else { 0x80107834 };
                if b_taken { return; }
            }
            0x80107834 => {
                p.cycles += 2;
                p.r[31] = 0x8010783C;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011CB70;
                return;
            }
            0x8010783C => {
                p.cycles += 11;
                p.r[7] = p.r[2].wrapping_add(0u32);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000A8));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x8010786C } else { 0x80107868 };
            }
            0x80107868 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x8010786C;
            }
            0x8010786C => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010787C } else { 0x80107878 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80107878(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80107878 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010787C;
            }
            0x8010787C => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010788C } else { 0x80107888 };
            }
            0x80107888 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010788C;
            }
            0x8010788C => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801078C8 } else { 0x80107898 };
            }
            0x80107898 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x801078B4 } else { 0x801078B0 };
            }
            0x801078B0 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x801078B4;
            }
            0x801078B4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010794C } else { 0x801078C0 };
            }
            0x801078C0 => {
                p.cycles += 2;
                p.pc = 0x801078F0;
            }
            0x801078C8 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x801078E4 } else { 0x801078E0 };
            }
            0x801078E0 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x801078E4;
            }
            0x801078E4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010794C } else { 0x801078F0 };
            }
            0x801078F0 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80107910 } else { 0x8010790C };
            }
            0x8010790C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80107910;
            }
            0x80107910 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x80107920 } else { 0x8010791C };
            }
            0x8010791C => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x80107920;
            }
            0x80107920 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010793C } else { 0x8010792C };
            }
            0x8010792C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010795C;
            }
            0x8010793C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010795C;
            }
            0x8010794C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010795C;
            }
            0x8010795C => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80107968 } else { 0x80107964 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

