// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8013CC20 {
        if v_pc >= 0x8013BD68 && v_pc <= 0x8013BF50 { f_8013bd68(p); return; }
        if v_pc >= 0x8013BF60 && v_pc <= 0x8013C168 { f_8013bf60(p); return; }
        if v_pc >= 0x8013C1B8 && v_pc <= 0x8013C35C { f_8013c1b8(p); return; }
        if v_pc >= 0x8013C370 && v_pc <= 0x8013C500 { f_8013c370(p); return; }
        if v_pc >= 0x8013C510 && v_pc <= 0x8013C724 { f_8013c510(p); return; }
        if v_pc >= 0x8013C74C && v_pc <= 0x8013C954 { f_8013c74c(p); return; }
        if v_pc >= 0x8013C958 && v_pc <= 0x8013CA50 { f_8013c958(p); return; }
        if v_pc >= 0x8013CA68 && v_pc <= 0x8013CC18 { f_8013ca68(p); return; }
    } else {
        if v_pc >= 0x8013CC20 && v_pc <= 0x8013CE2C { f_8013cc20(p); return; }
        if v_pc >= 0x8013CE44 && v_pc <= 0x8013CFEC { f_8013ce44(p); return; }
        if v_pc >= 0x8013CFFC && v_pc <= 0x8013D0F8 { f_8013cffc(p); return; }
        if v_pc >= 0x8013D108 && v_pc <= 0x8013D24C { f_8013d108(p); return; }
        if v_pc >= 0x8013D274 && v_pc <= 0x8013D3DC { f_8013d274(p); return; }
        if v_pc >= 0x8013D3E8 && v_pc <= 0x8013D5FC { f_8013d3e8(p); return; }
        if v_pc >= 0x8013D600 && v_pc <= 0x8013D798 { f_8013d600(p); return; }
        if v_pc >= 0x8013D7B8 && v_pc <= 0x8013D970 { f_8013d7b8(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_8013bd68(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013BD68 => {
                p.cycles += 9;
                p.r[17] = 0x80170000;
                p.r[17] = p.r32(p.r[17].wrapping_add(0x00006B98));
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006BA8));
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006B98), 0u32);
                p.r[2] = p.r[2] & 0x10;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x16;
                p.pc = if b_taken { 0x8013BDD8 } else { 0x8013BD8C };
            }
            0x8013BD8C => {
                p.cycles += 1;
                p.r[2] = p.r[16] & 0xFF;
                p.pc = 0x8013BD90;
            }
            0x8013BD90 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8013BDA8 } else { 0x8013BD98 };
            }
            0x8013BD98 => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000698);
                p.r[31] = 0x8013BDA8;
                p.pc = 0x8013CF7C;
                return;
            }
            0x8013BDA8 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x1;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8013BDBC;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013B84C;
                return;
            }
            0x8013BDBC => {
                p.cycles += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006BA8));
                                p.r[2] = p.r[2] & 0x10;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[16] & 0xFF;
                p.pc = if b_taken { 0x8013BD90 } else { 0x8013BDD4 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013BDD4 => {
                p.cycles += 1;
                p.r[4] = 0u32 | 0x16;
                p.pc = 0x8013BDD8;
            }
            0x8013BDD8 => {
                p.cycles += 5;
                p.r[5] = 0x80170000;
                p.r[5] = p.r[5].wrapping_add(0x00006EA4);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8013BDEC;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013B84C;
                return;
            }
            0x8013BDEC => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8013BE1C } else { 0x8013BDF4 };
            }
            0x8013BDF4 => {
                p.cycles += 4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8013BE04;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013B84C;
                return;
            }
            0x8013BE04 => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x000006A8);
                p.r[31] = 0x8013BE14;
                p.pc = 0x8013CF7C;
                return;
            }
            0x8013BE14 => {
                p.cycles += 2;
                p.r[4] = 0u32 | 0x16;
                p.pc = 0x8013BDD8;
                if p.cycles >= p.next_event { return; }
            }
            0x8013BE1C => {
                p.cycles += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006BB0));
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006B98), p.r[17]);
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006EA0), p.r[2]);
                p.pc = 0x8013BE34;
            }
            0x8013BE34 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013BE4C => {
                p.cycles += 12;
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006E5C));
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006E68));
                                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] & 0x7;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32 | 0x7;
                p.pc = if b_taken { 0x8013BED0 } else { 0x8013BE7C };
            }
            0x8013BE7C => {
                p.cycles += 1;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x8013BE80;
            }
            0x8013BE80 => {
                p.cycles += 20;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006E5C));
                                p.w8(p.r[2].wrapping_add(0x00000000), p.r[4] as u8);
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006E68));
                                p.w8(p.r[2].wrapping_add(0x00000000), p.r[3] as u8);
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006E64));
                                p.w8(p.r[2].wrapping_add(0x00000000), p.r[3] as u8);
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006E68));
                                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] & 0x7;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8013BE80 } else { 0x8013BED0 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013BED0 => {
                p.cycles += 25;
                p.r[1] = 0x80170000;
                p.w8(p.r[1].wrapping_add(0x00006E76), 0u32 as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00006E76)) as u32;
                p.r[2] = 0x80170000;
                p.r[2] = p.r[2].wrapping_add(0x00006E75);
                p.r[1] = 0x80170000;
                p.w8(p.r[1].wrapping_add(0x00006BB8), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000000), p.r[3] as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006E5C));
                p.r[2] = 0u32 | 0x2;
                p.r[1] = 0x80170000;
                p.w8(p.r[1].wrapping_add(0x00006E74), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000000), 0u32 as u8);
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006E68));
                                p.w8(p.r[2].wrapping_add(0x00000000), 0u32 as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006E6C));
                p.r[2] = 0u32 | 0x1325;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013BF34 => {
                p.cycles += 7;
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006E70));
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x000001B8)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.pc = if b_taken { 0x8013BF70 } else { 0x8013BF50 };
                if b_taken { return; }
            }
            0x8013BF50 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[3].wrapping_add(0x000001BA)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x3FFF;
                p.pc = if b_taken { 0x8013BF74 } else { 0x8013BF60 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013bf60(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013BF60 => {
                p.cycles += 4;
                p.w16(p.r[3].wrapping_add(0x00000180), p.r[2] as u16);
                p.w16(p.r[3].wrapping_add(0x00000182), p.r[2] as u16);
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006E70));
                p.pc = 0x8013BF70;
            }
            0x8013BF70 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x3FFF;
                p.pc = 0x8013BF74;
            }
            0x8013BF74 => {
                p.cycles += 45;
                p.w16(p.r[3].wrapping_add(0x000001B0), p.r[2] as u16);
                p.w16(p.r[3].wrapping_add(0x000001B2), p.r[2] as u16);
                p.r[2] = 0u32 | 0xC001;
                p.w16(p.r[3].wrapping_add(0x000001AA), p.r[2] as u16);
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006E5C));
                p.r[2] = 0u32 | 0x80;
                p.w8(p.r[29].wrapping_add(0x00000002), p.r[2] as u8);
                p.w8(p.r[29].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = 0u32 | 0x2;
                p.w8(p.r[29].wrapping_add(0x00000003), 0u32 as u8);
                p.w8(p.r[29].wrapping_add(0x00000001), 0u32 as u8);
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006E64));
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000000)) as u32;
                                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006E68));
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006E5C));
                p.r[2] = 0u32 | 0x3;
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006E60));
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000002)) as u32;
                                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006E64));
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000003)) as u32;
                                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006E68));
                p.r[2] = 0u32 | 0x20;
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = 0u32.wrapping_add(0u32);
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013C028 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[3] = 0x80170000;
                p.r[3] = p.r[3].wrapping_add(0x00006E78);
                p.r[2] = 0u32 | 0x9;
                p.r[4] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006B9C), 0u32);
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006B98), 0u32);
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006BAC), 0u32);
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006BA8), 0u32);
                p.pc = 0x8013C060;
            }
            0x8013C060 => {
                p.cycles += 4;
                p.w32(p.r[3].wrapping_add(0x00000000), 0u32);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[4];
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8013C060 } else { 0x8013C070 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013C070 => {
                p.cycles += 2;
                p.r[31] = 0x8013C078;
                p.pc = 0x801452F0;
                return;
            }
            0x8013C078 => {
                p.cycles += 4;
                p.r[5] = 0x80140000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFCD30);
                p.r[31] = 0x8013C088;
                p.r[4] = 0u32 | 0x2;
                p.pc = 0x80145320;
                return;
            }
            0x8013C088 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013C098 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x000006EC);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[31] = 0x8013C0B4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x8013CF7C;
                return;
            }
            0x8013C0B4 => {
                p.cycles += 6;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x000006F8);
                p.r[5] = 0x80170000;
                p.r[5] = p.r[5].wrapping_add(0x00006EA8);
                p.r[31] = 0x8013C0CC;
                p.pc = 0x801388A8;
                return;
            }
            0x8013C0CC => {
                p.cycles += 16;
                p.r[3] = 0x80170000;
                p.r[3] = p.r[3].wrapping_add(0x00006E78);
                p.r[2] = 0u32 | 0x9;
                p.r[4] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[1] = 0x80170000;
                p.w8(p.r[1].wrapping_add(0x00006BB9), 0u32 as u8);
                p.r[1] = 0x80170000;
                p.w8(p.r[1].wrapping_add(0x00006BB8), 0u32 as u8);
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006B9C), 0u32);
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006B98), 0u32);
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006BAC), 0u32);
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006BA8), 0u32);
                p.pc = 0x8013C10C;
            }
            0x8013C10C => {
                p.cycles += 4;
                p.w32(p.r[3].wrapping_add(0x00000000), 0u32);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[4];
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8013C10C } else { 0x8013C11C };
                if p.cycles >= p.next_event { return; }
            }
            0x8013C11C => {
                p.cycles += 2;
                p.r[31] = 0x8013C124;
                p.pc = 0x801452F0;
                return;
            }
            0x8013C124 => {
                p.cycles += 4;
                p.r[5] = 0x80140000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFCD30);
                p.r[31] = 0x8013C134;
                p.r[4] = 0u32 | 0x2;
                p.pc = 0x80145320;
                return;
            }
            0x8013C134 => {
                p.cycles += 12;
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006E5C));
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006E68));
                                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] & 0x7;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8013C1B8 } else { 0x8013C164 };
                if b_taken { return; }
            }
            0x8013C164 => {
                p.cycles += 1;
                p.r[3] = 0u32 | 0x7;
                p.pc = 0x8013C168;
            }
            0x8013C168 => {
                p.cycles += 20;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006E5C));
                                p.w8(p.r[2].wrapping_add(0x00000000), p.r[4] as u8);
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006E68));
                                p.w8(p.r[2].wrapping_add(0x00000000), p.r[3] as u8);
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006E64));
                                p.w8(p.r[2].wrapping_add(0x00000000), p.r[3] as u8);
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006E68));
                                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] & 0x7;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8013C168 } else { 0x8013C1B8 };
                if !b_taken { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013c1b8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013C1B8 => {
                p.cycles += 28;
                p.r[4] = 0u32 | 0x1;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[1] = 0x80170000;
                p.w8(p.r[1].wrapping_add(0x00006E76), 0u32 as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00006E76)) as u32;
                p.r[2] = 0x80170000;
                p.r[2] = p.r[2].wrapping_add(0x00006E75);
                p.r[1] = 0x80170000;
                p.w8(p.r[1].wrapping_add(0x00006BB8), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000000), p.r[3] as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006E5C));
                p.r[2] = 0u32 | 0x2;
                p.r[1] = 0x80170000;
                p.w8(p.r[1].wrapping_add(0x00006E74), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000000), 0u32 as u8);
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006E68));
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w8(p.r[2].wrapping_add(0x00000000), 0u32 as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006E6C));
                p.r[2] = 0u32 | 0x1325;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[31] = 0x8013C228;
                p.pc = 0x8013B84C;
                return;
            }
            0x8013C228 => {
                p.cycles += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006BA8));
                                p.r[2] = p.r[2] & 0x10;
                let b_taken = p.r[2] == 0u32;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8013C254 } else { 0x8013C240 };
            }
            0x8013C240 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x1;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8013C254;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013B84C;
                return;
            }
            0x8013C254 => {
                p.cycles += 8;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006EA0));
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006BB0));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0xA;
                p.pc = if b_taken { 0x8013C344 } else { 0x8013C274 };
            }
            0x8013C274 => {
                p.cycles += 9;
                p.r[17] = 0x80170000;
                p.r[17] = p.r32(p.r[17].wrapping_add(0x00006B98));
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006BA8));
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006B98), 0u32);
                p.r[2] = p.r[2] & 0x10;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x16;
                p.pc = if b_taken { 0x8013C2E4 } else { 0x8013C298 };
            }
            0x8013C298 => {
                p.cycles += 1;
                p.r[2] = p.r[16] & 0xFF;
                p.pc = 0x8013C29C;
            }
            0x8013C29C => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8013C2B4 } else { 0x8013C2A4 };
            }
            0x8013C2A4 => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000698);
                p.r[31] = 0x8013C2B4;
                p.pc = 0x8013CF7C;
                return;
            }
            0x8013C2B4 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x1;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8013C2C8;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013B84C;
                return;
            }
            0x8013C2C8 => {
                p.cycles += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006BA8));
                                p.r[2] = p.r[2] & 0x10;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[16] & 0xFF;
                p.pc = if b_taken { 0x8013C29C } else { 0x8013C2E0 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013C2E0 => {
                p.cycles += 1;
                p.r[4] = 0u32 | 0x16;
                p.pc = 0x8013C2E4;
            }
            0x8013C2E4 => {
                p.cycles += 5;
                p.r[5] = 0x80170000;
                p.r[5] = p.r[5].wrapping_add(0x00006EA4);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8013C2F8;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013B84C;
                return;
            }
            0x8013C2F8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8013C328 } else { 0x8013C300 };
            }
            0x8013C300 => {
                p.cycles += 4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8013C310;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013B84C;
                return;
            }
            0x8013C310 => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x000006A8);
                p.r[31] = 0x8013C320;
                p.pc = 0x8013CF7C;
                return;
            }
            0x8013C320 => {
                p.cycles += 2;
                p.r[4] = 0u32 | 0x16;
                p.pc = 0x8013C2E4;
                if p.cycles >= p.next_event { return; }
            }
            0x8013C328 => {
                p.cycles += 7;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006BB0));
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006B98), p.r[17]);
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006EA0), p.r[2]);
                p.r[4] = 0u32 | 0xA;
                p.pc = 0x8013C344;
            }
            0x8013C344 => {
                p.cycles += 4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8013C354;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013B84C;
                return;
            }
            0x8013C354 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8013C390 } else { 0x8013C35C };
                if b_taken { return; }
            }
            0x8013C35C => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0xC;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8013C370;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013B84C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013c370(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013C370 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8013C390 } else { 0x8013C378 };
            }
            0x8013C378 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8013C384;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013B2F8;
                return;
            }
            0x8013C384 => {
                p.cycles += 3;
                p.r[2] = p.r[2] ^ 0x2;
                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8013C390;
            }
            0x8013C390 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013C3A8 => {
                p.cycles += 19;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.r[4] = 0x80170000;
                p.r[4] = p.r[4].wrapping_add(0x00006E78);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006B9C), 0u32);
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006B98), 0u32);
                p.r[2] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[2]);
                let b_taken = (p.r[3] as i32) <= 0;
                p.pc = if b_taken { 0x8013C6E8 } else { 0x8013C3F4 };
                if b_taken { return; }
            }
            0x8013C3F4 => {
                p.cycles += 4;
                p.r[21] = p.r[4].wrapping_add(0u32);
                p.r[20] = 0u32 | 0x1;
                p.r[19] = 0u32 | 0x7;
                p.r[18] = p.r[21].wrapping_add(0x00000010);
                p.pc = 0x8013C404;
            }
            0x8013C404 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[21].wrapping_add(0x00000000));
                                p.r[2] = if (p.r[2] as i32) < 7 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013C578 } else { 0x8013C418 };
                if b_taken { return; }
            }
            0x8013C418 => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000704);
                p.r[31] = 0x8013C428;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013CF7C;
                return;
            }
            0x8013C428 => {
                p.cycles += 11;
                p.r[6] = 0x80170000;
                p.r[6] = p.r8(p.r[6].wrapping_add(0x00006BB4)) as u32;
                p.r[5] = p.r32(p.r[21].wrapping_add(0x00000000));
                p.r[7] = 0x80170000;
                p.r[7] = p.r8(p.r[7].wrapping_add(0x00006BB5)) as u32;
                p.r[2] = 0x80170000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00006BB6)) as u32;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000714);
                p.r[31] = 0x8013C454;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x801388A8;
                return;
            }
            0x8013C454 => {
                p.cycles += 8;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006EA0));
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006BB0));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x9;
                p.pc = if b_taken { 0x8013C544 } else { 0x8013C474 };
                if b_taken { return; }
            }
            0x8013C474 => {
                p.cycles += 9;
                p.r[17] = 0x80170000;
                p.r[17] = p.r32(p.r[17].wrapping_add(0x00006B98));
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006BA8));
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006B98), 0u32);
                p.r[2] = p.r[2] & 0x10;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x16;
                p.pc = if b_taken { 0x8013C4E4 } else { 0x8013C498 };
            }
            0x8013C498 => {
                p.cycles += 1;
                p.r[2] = p.r[16] & 0xFF;
                p.pc = 0x8013C49C;
            }
            0x8013C49C => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8013C4B4 } else { 0x8013C4A4 };
            }
            0x8013C4A4 => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000698);
                p.r[31] = 0x8013C4B4;
                p.pc = 0x8013CF7C;
                return;
            }
            0x8013C4B4 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x1;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8013C4C8;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013B84C;
                return;
            }
            0x8013C4C8 => {
                p.cycles += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006BA8));
                                p.r[2] = p.r[2] & 0x10;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[16] & 0xFF;
                p.pc = if b_taken { 0x8013C49C } else { 0x8013C4E0 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013C4E0 => {
                p.cycles += 1;
                p.r[4] = 0u32 | 0x16;
                p.pc = 0x8013C4E4;
            }
            0x8013C4E4 => {
                p.cycles += 5;
                p.r[5] = 0x80170000;
                p.r[5] = p.r[5].wrapping_add(0x00006EA4);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8013C4F8;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013B84C;
                return;
            }
            0x8013C4F8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8013C528 } else { 0x8013C500 };
                if b_taken { return; }
            }
            0x8013C500 => {
                p.cycles += 4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8013C510;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013B84C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013c510(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013C510 => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x000006A8);
                p.r[31] = 0x8013C520;
                p.pc = 0x8013CF7C;
                return;
            }
            0x8013C520 => {
                p.cycles += 2;
                p.r[4] = 0u32 | 0x16;
                p.pc = 0x8013C4E4;
                return;
            }
            0x8013C528 => {
                p.cycles += 7;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006BB0));
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006B98), p.r[17]);
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006EA0), p.r[2]);
                p.r[4] = 0u32 | 0x9;
                p.pc = 0x8013C544;
            }
            0x8013C544 => {
                p.cycles += 4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8013C554;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013B84C;
                return;
            }
            0x8013C554 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x2;
                p.pc = if b_taken { 0x8013C6C8 } else { 0x8013C55C };
            }
            0x8013C55C => {
                p.cycles += 5;
                p.r[5] = 0x80170000;
                p.r[5] = p.r[5].wrapping_add(0x00006BB4);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8013C570;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013B84C;
                return;
            }
            0x8013C570 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8013C6C8 } else { 0x8013C578 };
            }
            0x8013C578 => {
                p.cycles += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006E5C));
                                p.w8(p.r[2].wrapping_add(0x00000000), p.r[20] as u8);
                p.pc = 0x8013C5C0;
            }
            0x8013C590 => {
                p.cycles += 12;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006E5C));
                                p.w8(p.r[2].wrapping_add(0x00000000), p.r[20] as u8);
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006E68));
                                p.w8(p.r[2].wrapping_add(0x00000000), p.r[19] as u8);
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006E64));
                                p.w8(p.r[2].wrapping_add(0x00000000), p.r[19] as u8);
                p.pc = 0x8013C5C0;
            }
            0x8013C5C0 => {
                p.cycles += 8;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006E68));
                                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] & 0x7;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8013C590 } else { 0x8013C5E0 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013C5E0 => {
                p.cycles += 30;
                p.r[1] = 0x80170000;
                p.w8(p.r[1].wrapping_add(0x00006E76), 0u32 as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00006E76)) as u32;
                p.r[2] = 0x80170000;
                p.r[2] = p.r[2].wrapping_add(0x00006E75);
                p.r[1] = 0x80170000;
                p.w8(p.r[1].wrapping_add(0x00006BB8), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000000), p.r[3] as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006E5C));
                p.r[2] = 0u32 | 0x2;
                p.r[1] = 0x80170000;
                p.w8(p.r[1].wrapping_add(0x00006E74), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000000), 0u32 as u8);
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006E68));
                                p.w8(p.r[2].wrapping_add(0x00000000), 0u32 as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006E6C));
                p.r[2] = 0u32 | 0x1325;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[3] = 0x80170000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00006BB8)) as u32;
                p.w8(p.r[29].wrapping_add(0x00000018), p.r[2] as u8);
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == p.r[3];
                p.r[4] = 0u32 | 0xE;
                p.pc = if b_taken { 0x8013C670 } else { 0x8013C658 };
            }
            0x8013C658 => {
                p.cycles += 4;
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8013C668;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013B84C;
                return;
            }
            0x8013C668 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8013C6C8 } else { 0x8013C670 };
            }
            0x8013C670 => {
                p.cycles += 12;
                p.r[4] = 0u32 | 0x6;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[3] = p.r32(p.r[18].wrapping_add(0xFFFFFFF8));
                p.r[2] = 0x80140000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFCE10);
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006B9C), p.r[2]);
                p.w32(p.r[18].wrapping_add(0xFFFFFFFC), p.r[3]);
                p.r[31] = 0x8013C6A0;
                p.pc = 0x8013B84C;
                return;
            }
            0x8013C6A0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[18].wrapping_add(0xFFFFFFF4));
                p.r[4] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[18].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = 0x8013C6B4;
                p.pc = 0x8014510C;
                return;
            }
            0x8013C6B4 => {
                p.cycles += 5;
                p.r[2] = p.r[2].wrapping_add(0x000001E0);
                p.w32(p.r[18].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.pc = 0x8013C6FC;
            }
            0x8013C6C8 => {
                p.cycles += 8;
                p.r[4] = 0x80170000;
                p.r[4] = p.r[4].wrapping_add(0x00006E78);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[2]);
                let b_taken = (p.r[3] as i32) > 0;
                p.pc = if b_taken { 0x8013C404 } else { 0x8013C6E8 };
                if b_taken { return; }
            }
            0x8013C6E8 => {
                p.cycles += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.r[2].wrapping_add(0x00006E90);
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[3]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.pc = 0x8013C6FC;
            }
            0x8013C6FC => {
                p.cycles += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013C724 => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x80170000;
                p.r[2] = p.r[2].wrapping_add(0x00006E88);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[6]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                                p.r[3] = p.r[2] & 0x30;
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0x20;
                p.pc = if b_taken { 0x8013C75C } else { 0x8013C74C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013c74c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013C74C => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32 | 0x249;
                p.pc = if b_taken { 0x8013C770 } else { 0x8013C754 };
            }
            0x8013C754 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x246;
                p.pc = 0x8013C780;
            }
            0x8013C75C => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0x200;
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006E8C), p.r[2]);
                p.pc = 0x8013C78C;
            }
            0x8013C770 => {
                p.cycles += 4;
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006E8C), p.r[2]);
                p.pc = 0x8013C78C;
            }
            0x8013C780 => {
                p.cycles += 3;
                p.r[3] = 0x80170000;
                p.r[3] = p.r[3].wrapping_add(0x00006E8C);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x8013C78C;
            }
            0x8013C78C => {
                p.cycles += 21;
                p.r[2] = 0x80170000;
                p.r[2] = p.r[2].wrapping_add(0x00006E80);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[4]);
                p.r[4] = 0x80170000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00006B98));
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006E7C), p.r[5]);
                p.r[5] = 0x80170000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00006B9C));
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006BA8));
                p.r[2] = 0u32 | 0x8;
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006E78), p.r[2]);
                p.r[3] = p.r[3] & 0xE0;
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006E98), p.r[4]);
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006E9C), p.r[5]);
                let b_taken = p.r[3] == 0u32;
                p.r[4] = 0u32 | 0x9;
                p.pc = if b_taken { 0x8013C7F0 } else { 0x8013C7E0 };
            }
            0x8013C7E0 => {
                p.cycles += 4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8013C7F0;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013B84C;
                return;
            }
            0x8013C7F0 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8013C7FC;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013B2F8;
                return;
            }
            0x8013C7FC => {
                p.cycles += 2;
                p.r[31] = 0x8013C804;
                p.pc = 0x8013C3A8;
                return;
            }
            0x8013C804 => {
                p.cycles += 6;
                p.r[2] = if (p.r[2] as i32) < 1 { 1 } else { 0 };
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013C81C => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[22]);
                p.r[22] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[23]);
                p.r[23] = p.r[5].wrapping_add(0u32);
                p.r[4] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[31] = 0x8013C854;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = 0x8014510C;
                return;
            }
            0x8013C854 => {
                p.cycles += 16;
                p.r[20] = 0x80170000;
                p.r[20] = p.r[20].wrapping_add(0x00006C3C);
                p.r[19] = 0x80170000;
                p.r[19] = p.r[19].wrapping_add(0x00006E74);
                p.r[21] = p.r[19].wrapping_add(0x00000001);
                p.r[18] = 0x80170000;
                p.r[18] = p.r[18].wrapping_add(0x00006E94);
                p.r[2] = p.r[2].wrapping_add(0x000001E0);
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00001500), p.r[2]);
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0x00000730);
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00001504), 0u32);
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00001508), p.r[2]);
                p.pc = 0x8013C894;
            }
            0x8013C894 => {
                p.cycles += 2;
                p.r[31] = 0x8013C89C;
                p.r[4] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8014510C;
                return;
            }
            0x8013C89C => {
                p.cycles += 6;
                p.r[3] = 0x80190000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00001500));
                                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x8013C8DC } else { 0x8013C8B4 };
            }
            0x8013C8B4 => {
                p.cycles += 10;
                p.r[3] = 0x80190000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00001504));
                                p.r[2] = p.r[3].wrapping_add(0x00000001);
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00001504), p.r[2]);
                p.r[2] = 0x001E0000;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013C954 } else { 0x8013C8DC };
            }
            0x8013C8DC => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x000005DC);
                p.r[31] = 0x8013C8EC;
                p.pc = 0x8013CF7C;
                return;
            }
            0x8013C8EC => {
                p.cycles += 22;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000001)) as u32;
                p.r[5] = 0x80190000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00001508));
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[20]);
                p.r[4] = p.r[4] << 2;
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[2] = 0x80170000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00006BB9)) as u32;
                p.r[4] = p.r[4].wrapping_add(p.r[20]);
                p.r[2] = p.r[2] << 2;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.r[1] = 0x80170000;
                p.r[1] = p.r[1].wrapping_add(0x00006BBC);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[6] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.r[7] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x000005EC);
                p.r[31] = 0x8013C944;
                p.pc = 0x801388A8;
                return;
            }
            0x8013C944 => {
                p.cycles += 2;
                p.r[31] = 0x8013C94C;
                p.pc = 0x8013BE4C;
                return;
            }
            0x8013C94C => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8013C958;
                return;
            }
            0x8013C954 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013C958;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013c958(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013C958 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8013CAA4 } else { 0x8013C960 };
                if b_taken { return; }
            }
            0x8013C960 => {
                p.cycles += 2;
                p.r[31] = 0x8013C968;
                p.pc = 0x80145444;
                return;
            }
            0x8013C968 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.pc = if b_taken { 0x8013CA1C } else { 0x8013C970 };
            }
            0x8013C970 => {
                p.cycles += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006E5C));
                                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.r[17] = p.r[2] & 0x3;
                p.pc = 0x8013C988;
            }
            0x8013C988 => {
                p.cycles += 2;
                p.r[31] = 0x8013C990;
                p.pc = 0x8013ADB4;
                return;
            }
            0x8013C990 => {
                p.cycles += 3;
                p.r[16] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[16] == 0u32;
                p.r[2] = p.r[16] & 0x4;
                p.pc = if b_taken { 0x8013CA08 } else { 0x8013C99C };
            }
            0x8013C99C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16] & 0x2;
                p.pc = if b_taken { 0x8013C9D0 } else { 0x8013C9A4 };
            }
            0x8013C9A4 => {
                p.cycles += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006B9C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013C9CC } else { 0x8013C9B8 };
            }
            0x8013C9B8 => {
                p.cycles += 5;
                p.r[4] = p.r8(p.r[21].wrapping_add(0x00000000)) as u32;
                p.r[5] = 0x80190000;
                p.r[5] = p.r[5].wrapping_add(0x000014F0);
                let j_tgt = p.r[2];
                p.r[31] = 0x8013C9CC;
                p.pc = j_tgt;
                return;
            }
            0x8013C9CC => {
                p.cycles += 1;
                p.r[2] = p.r[16] & 0x2;
                p.pc = 0x8013C9D0;
            }
            0x8013C9D0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013C988 } else { 0x8013C9D8 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013C9D8 => {
                p.cycles += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006B98));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013C988 } else { 0x8013C9EC };
                if p.cycles >= p.next_event { return; }
            }
            0x8013C9EC => {
                p.cycles += 5;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x00000000)) as u32;
                p.r[5] = 0x80190000;
                p.r[5] = p.r[5].wrapping_add(0x000014E8);
                let j_tgt = p.r[2];
                p.r[31] = 0x8013CA00;
                p.pc = j_tgt;
                return;
            }
            0x8013CA00 => {
                p.cycles += 2;
                p.pc = 0x8013C988;
                if p.cycles >= p.next_event { return; }
            }
            0x8013CA08 => {
                p.cycles += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006E5C));
                                p.w8(p.r[2].wrapping_add(0x00000000), p.r[17] as u8);
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.pc = 0x8013CA1C;
            }
            0x8013CA1C => {
                p.cycles += 4;
                p.r[5] = 0x80190000;
                p.r[5] = p.r[5].wrapping_add(0x000014F0);
                let b_taken = p.r[4] == 0u32;
                p.r[3] = 0u32 | 0x7;
                p.pc = if b_taken { 0x8013CA48 } else { 0x8013CA2C };
            }
            0x8013CA2C => {
                p.cycles += 1;
                p.r[6] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8013CA30;
            }
            0x8013CA30 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000000)) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[4].wrapping_add(0x00000000), p.r[2] as u8);
                let b_taken = p.r[3] != p.r[6];
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8013CA30 } else { 0x8013CA48 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013CA48 => {
                p.cycles += 2;
                p.r[31] = 0x8013CA50;
                p.r[4] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8014510C;
                return;
            }
            0x8013CA50 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000000));
                                p.r[3] = p.r[3].wrapping_add(0x0000003C);
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x8013CA70 } else { 0x8013CA68 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013ca68(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013CA68 => {
                p.cycles += 2;
                p.r[31] = 0x8013CA70;
                p.pc = 0x8013C3A8;
                return;
            }
            0x8013CA70 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0xFFFFFFFC));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8013CA88 } else { 0x8013CA80 };
            }
            0x8013CA80 => {
                p.cycles += 2;
                p.r[31] = 0x8013CA88;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013CAD4;
                return;
            }
            0x8013CA88 => {
                p.cycles += 2;
                let b_taken = p.r[22] != 0u32;
                p.pc = if b_taken { 0x8013CAA0 } else { 0x8013CA90 };
            }
            0x8013CA90 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0xFFFFFFFC));
                                let b_taken = (p.r[2] as i32) > 0;
                p.pc = if b_taken { 0x8013C894 } else { 0x8013CAA0 };
                if b_taken { return; }
            }
            0x8013CAA0 => {
                p.cycles += 1;
                p.r[2] = p.r32(p.r[18].wrapping_add(0xFFFFFFFC));
                p.pc = 0x8013CAA4;
            }
            0x8013CAA4 => {
                p.cycles += 12;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013CAD4 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = p.r[4].wrapping_add(0u32);
                p.r[4] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[31] = 0x8013CAF8;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = 0x8014510C;
                return;
            }
            0x8013CAF8 => {
                p.cycles += 15;
                p.r[19] = 0x80170000;
                p.r[19] = p.r[19].wrapping_add(0x00006BBC);
                p.r[17] = 0x80170000;
                p.r[17] = p.r[17].wrapping_add(0x00006E74);
                p.r[16] = 0x80170000;
                p.r[16] = p.r[16].wrapping_add(0x00006C3C);
                p.r[2] = p.r[2].wrapping_add(0x000001E0);
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00001500), p.r[2]);
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0x00000738);
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00001504), 0u32);
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00001508), p.r[2]);
                p.pc = 0x8013CB34;
            }
            0x8013CB34 => {
                p.cycles += 2;
                p.r[31] = 0x8013CB3C;
                p.r[4] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8014510C;
                return;
            }
            0x8013CB3C => {
                p.cycles += 6;
                p.r[3] = 0x80190000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00001500));
                                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x8013CB7C } else { 0x8013CB54 };
            }
            0x8013CB54 => {
                p.cycles += 10;
                p.r[3] = 0x80190000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00001504));
                                p.r[2] = p.r[3].wrapping_add(0x00000001);
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00001504), p.r[2]);
                p.r[2] = 0x001E0000;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013CBEC } else { 0x8013CB7C };
            }
            0x8013CB7C => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x000005DC);
                p.r[31] = 0x8013CB8C;
                p.pc = 0x8013CF7C;
                return;
            }
            0x8013CB8C => {
                p.cycles += 20;
                p.r[4] = p.r8(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                p.r[5] = 0x80190000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00001508));
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[4] = p.r[4] << 2;
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[2] = 0x80170000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00006BB9)) as u32;
                p.r[4] = p.r[4].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.r[6] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[7] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x000005EC);
                p.r[31] = 0x8013CBDC;
                p.pc = 0x801388A8;
                return;
            }
            0x8013CBDC => {
                p.cycles += 2;
                p.r[31] = 0x8013CBE4;
                p.pc = 0x8013BE4C;
                return;
            }
            0x8013CBE4 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8013CBF0;
            }
            0x8013CBEC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013CBF0;
            }
            0x8013CBF0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8013CC20 } else { 0x8013CBF8 };
                if b_taken { return; }
            }
            0x8013CBF8 => {
                p.cycles += 8;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006ED0));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[3] = 0x01000000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8013CC20 } else { 0x8013CC18 };
                if b_taken { return; }
            }
            0x8013CC18 => {
                p.cycles += 2;
                let b_taken = p.r[18] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8013CB34 } else { 0x8013CC20 };
                if !b_taken { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013cc20(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013CC20 => {
                p.cycles += 8;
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
            0x8013CC40 => {
                p.cycles += 44;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006E5C));
                p.r[6] = 0x00020000;
                p.w8(p.r[2].wrapping_add(0x00000000), 0u32 as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006E68));
                p.r[2] = 0u32 | 0x80;
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006EC0));
                p.r[6] = p.r[6] | 0x943;
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[6]);
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006E6C));
                p.r[2] = 0u32 | 0x1323;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006EC4));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                p.r[2] = p.r[2] | 0x8000;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006EC8));
                                p.w32(p.r[2].wrapping_add(0x00000000), p.r[4]);
                p.r[2] = 0x00010000;
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006ECC));
                p.r[5] = p.r[5] | p.r[2];
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[5]);
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006ED0));
                p.r[2] = 0x11000000;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[4] = 0x80170000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00006ED0));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[3] = 0x01000000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x8013CD08 } else { 0x8013CCF0 };
            }
            0x8013CCF0 => {
                p.cycles += 1;
                p.r[4] = 0x01000000;
                p.pc = 0x8013CCF4;
            }
            0x8013CCF4 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                p.r[2] = p.r[2] & p.r[4];
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8013CCF4 } else { 0x8013CD08 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013CD08 => {
                p.cycles += 6;
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006E6C));
                p.r[2] = 0u32 | 0x1325;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                let j_tgt = p.r[31];
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x8013CD20 => {
                p.cycles += 4;
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006E40), p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013CD30 => {
                p.cycles += 11;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006E5C));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[18] = 0x80170000;
                p.r[18] = p.r[18].wrapping_add(0x00006E75);
                p.r[17] = p.r[2] & 0x3;
                p.pc = 0x8013CD5C;
            }
            0x8013CD5C => {
                p.cycles += 2;
                p.r[31] = 0x8013CD64;
                p.pc = 0x8013ADB4;
                return;
            }
            0x8013CD64 => {
                p.cycles += 3;
                p.r[16] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[16] == 0u32;
                p.r[2] = p.r[16] & 0x4;
                p.pc = if b_taken { 0x8013CDE4 } else { 0x8013CD70 };
            }
            0x8013CD70 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16] & 0x2;
                p.pc = if b_taken { 0x8013CDA4 } else { 0x8013CD78 };
            }
            0x8013CD78 => {
                p.cycles += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006B9C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013CDA0 } else { 0x8013CD8C };
            }
            0x8013CD8C => {
                p.cycles += 5;
                p.r[4] = p.r8(p.r[18].wrapping_add(0x00000000)) as u32;
                p.r[5] = 0x80190000;
                p.r[5] = p.r[5].wrapping_add(0x000014F0);
                let j_tgt = p.r[2];
                p.r[31] = 0x8013CDA0;
                p.pc = j_tgt;
                return;
            }
            0x8013CDA0 => {
                p.cycles += 1;
                p.r[2] = p.r[16] & 0x2;
                p.pc = 0x8013CDA4;
            }
            0x8013CDA4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013CD5C } else { 0x8013CDAC };
                if p.cycles >= p.next_event { return; }
            }
            0x8013CDAC => {
                p.cycles += 5;
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006B98));
                                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x8013CD5C } else { 0x8013CDC0 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013CDC0 => {
                p.cycles += 7;
                p.r[2] = 0x80170000;
                p.r[2] = p.r[2].wrapping_add(0x00006E74);
                p.r[4] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[5] = 0x80190000;
                p.r[5] = p.r[5].wrapping_add(0x000014E8);
                let j_tgt = p.r[3];
                p.r[31] = 0x8013CDDC;
                p.pc = j_tgt;
                return;
            }
            0x8013CDDC => {
                p.cycles += 2;
                p.pc = 0x8013CD5C;
                if p.cycles >= p.next_event { return; }
            }
            0x8013CDE4 => {
                p.cycles += 11;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006E5C));
                                p.w8(p.r[2].wrapping_add(0x00000000), p.r[17] as u8);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013CE10 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                let b_taken = p.r[4] != p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = if b_taken { 0x8013CE98 } else { 0x8013CE2C };
                if b_taken { return; }
            }
            0x8013CE2C => {
                p.cycles += 6;
                p.r[16] = 0x80170000;
                p.r[16] = p.r[16].wrapping_add(0x00006E90);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x8013CEA8 } else { 0x8013CE44 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013ce44(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013CE44 => {
                p.cycles += 6;
                p.r[4] = 0x80170000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00006E84));
                p.r[5] = 0x80170000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00006E8C));
                p.r[31] = 0x8013CE5C;
                p.pc = 0x8013CC40;
                return;
            }
            0x8013CE5C => {
                p.cycles += 15;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006E8C));
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006E84));
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006E84), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.pc = 0x8013CEA8;
            }
            0x8013CE98 => {
                p.cycles += 4;
                p.r[3] = 0x80170000;
                p.r[3] = p.r[3].wrapping_add(0x00006E90);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x8013CEA8;
            }
            0x8013CEA8 => {
                p.cycles += 2;
                p.r[31] = 0x8013CEB0;
                p.r[4] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8014510C;
                return;
            }
            0x8013CEB0 => {
                p.cycles += 8;
                p.r[3] = 0x80170000;
                p.r[3] = p.r[3].wrapping_add(0x00006E94);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006E90));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8013CEEC } else { 0x8013CED0 };
            }
            0x8013CED0 => {
                p.cycles += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006E78));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x8013CEEC } else { 0x8013CEE4 };
            }
            0x8013CEE4 => {
                p.cycles += 2;
                p.r[31] = 0x8013CEEC;
                p.pc = 0x8013C3A8;
                return;
            }
            0x8013CEEC => {
                p.cycles += 6;
                p.r[16] = 0x80170000;
                p.r[16] = p.r[16].wrapping_add(0x00006E90);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                let b_taken = (p.r[2] as i32) > 0;
                p.r[4] = 0u32 | 0x9;
                p.pc = if b_taken { 0x8013CF64 } else { 0x8013CF04 };
            }
            0x8013CF04 => {
                p.cycles += 12;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006E98));
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006E9C));
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006B98), p.r[2]);
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006B9C), p.r[3]);
                p.r[31] = 0x8013CF34;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013B84C;
                return;
            }
            0x8013CF34 => {
                p.cycles += 5;
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006BA0));
                                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x8013CF64 } else { 0x8013CF48 };
            }
            0x8013CF48 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x5;
                p.pc = if b_taken { 0x8013CF5C } else { 0x8013CF58 };
            }
            0x8013CF58 => {
                p.cycles += 1;
                p.r[4] = 0u32 | 0x2;
                p.pc = 0x8013CF5C;
            }
            0x8013CF5C => {
                p.cycles += 2;
                let j_tgt = p.r[3];
                p.r[31] = 0x8013CF64;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x8013CF64 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013CF7C => {
                p.cycles += 3;
                p.r[10] = 0u32.wrapping_add(0x000000B0);
                let j_tgt = p.r[10];
                p.r[9] = 0u32.wrapping_add(0x0000003F);
                p.pc = j_tgt;
                return;
            }
            0x8013CF8C => {
                p.cycles += 15;
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006ED8));
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006BB0));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[21]);
                p.r[21] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[19]);
                p.r[19] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[17]);
                let b_taken = p.r[3] == p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[16]);
                p.pc = if b_taken { 0x8013CFEC } else { 0x8013CFC8 };
            }
            0x8013CFC8 => {
                p.cycles += 2;
                p.r[31] = 0x8013CFD0;
                p.pc = 0x8013D298;
                return;
            }
            0x8013CFD0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8013D24C } else { 0x8013CFD8 };
                if b_taken { return; }
            }
            0x8013CFD8 => {
                p.cycles += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006BB0));
                                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006ED8), p.r[2]);
                p.pc = 0x8013CFEC;
            }
            0x8013CFEC => {
                p.cycles += 4;
                p.r[3] = p.r8(p.r[19].wrapping_add(0x00000000)) as u32;
                p.r[2] = 0u32 | 0x5C;
                let b_taken = p.r[3] == p.r[2];
                p.r[4] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8013D00C } else { 0x8013CFFC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013cffc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013CFFC => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013D24C;
                return;
            }
            0x8013D004 => {
                p.cycles += 2;
                p.w8(p.r[29].wrapping_add(0x00000010), 0u32 as u8);
                p.pc = 0x8013D09C;
            }
            0x8013D00C => {
                p.cycles += 4;
                p.w8(p.r[29].wrapping_add(0x00000010), 0u32 as u8);
                p.r[16] = p.r[19].wrapping_add(0u32);
                p.r[18] = 0u32.wrapping_add(0u32);
                p.r[20] = 0u32 | 0x5C;
                p.pc = 0x8013D01C;
            }
            0x8013D01C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] == p.r[20];
                p.r[17] = p.r[29].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x8013D060 } else { 0x8013D02C };
            }
            0x8013D02C => {
                p.cycles += 2;
                p.r[3] = 0u32 | 0x5C;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                p.pc = 0x8013D034;
            }
            0x8013D034 => {
                p.cycles += 3;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[18] as i32) < 8 { 1 } else { 0 };
                p.pc = if b_taken { 0x8013D0A0 } else { 0x8013D040 };
            }
            0x8013D040 => {
                p.cycles += 7;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.w8(p.r[17].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != p.r[3];
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8013D034 } else { 0x8013D05C };
                if p.cycles >= p.next_event { return; }
            }
            0x8013D05C => {
                p.cycles += 1;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                p.pc = 0x8013D060;
            }
            0x8013D060 => {
                p.cycles += 3;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[18] as i32) < 8 { 1 } else { 0 };
                p.pc = if b_taken { 0x8013D0A0 } else { 0x8013D06C };
            }
            0x8013D06C => {
                p.cycles += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.w8(p.r[17].wrapping_add(0x00000000), 0u32 as u8);
                p.r[31] = 0x8013D07C;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x8013D58C;
                return;
            }
            0x8013D07C => {
                p.cycles += 4;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] == p.r[2];
                p.pc = if b_taken { 0x8013D004 } else { 0x8013D08C };
                if p.cycles >= p.next_event { return; }
            }
            0x8013D08C => {
                p.cycles += 4;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8013D01C } else { 0x8013D09C };
                if p.cycles >= p.next_event { return; }
            }
            0x8013D09C => {
                p.cycles += 1;
                p.r[2] = if (p.r[18] as i32) < 8 { 1 } else { 0 };
                p.pc = 0x8013D0A0;
            }
            0x8013D0A0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8013D0D4 } else { 0x8013D0A8 };
            }
            0x8013D0A8 => {
                p.cycles += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006BA4));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x8013D248 } else { 0x8013D0BC };
                if b_taken { return; }
            }
            0x8013D0BC => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000744);
                p.r[31] = 0x8013D0CC;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.pc = 0x801388A8;
                return;
            }
            0x8013D0CC => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013D24C;
                return;
            }
            0x8013D0D4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8013D108 } else { 0x8013D0E4 };
                if b_taken { return; }
            }
            0x8013D0E4 => {
                p.cycles += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006BA4));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x8013D248 } else { 0x8013D0F8 };
                if b_taken { return; }
            }
            0x8013D0F8 => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000760);
                p.pc = 0x8013D240;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013d108(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013D108 => {
                p.cycles += 2;
                p.r[31] = 0x8013D110;
                p.w8(p.r[17].wrapping_add(0x00000000), 0u32 as u8);
                p.pc = 0x8013D638;
                return;
            }
            0x8013D110 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8013D144 } else { 0x8013D118 };
            }
            0x8013D118 => {
                p.cycles += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006BA4));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8013D24C } else { 0x8013D12C };
            }
            0x8013D12C => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000778);
                p.r[31] = 0x8013D13C;
                p.pc = 0x801388A8;
                return;
            }
            0x8013D13C => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013D24C;
            }
            0x8013D144 => {
                p.cycles += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006BA4));
                                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8013D16C } else { 0x8013D15C };
            }
            0x8013D15C => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000794);
                p.r[31] = 0x8013D16C;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x801388A8;
                return;
            }
            0x8013D16C => {
                p.cycles += 5;
                p.r[2] = 0x80190000;
                p.r[2] = p.r[2].wrapping_add(0x00001514);
                p.r[16] = p.r[2].wrapping_add(0xFFFFFFF8);
                p.r[19] = p.r[2].wrapping_add(0u32);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013D180;
            }
            0x8013D180 => {
                p.cycles += 7;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(0x00001514);
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x8013D224 } else { 0x8013D19C };
            }
            0x8013D19C => {
                p.cycles += 2;
                p.r[31] = 0x8013D1A4;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x8013D274;
                return;
            }
            0x8013D1A4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013D20C } else { 0x8013D1AC };
            }
            0x8013D1AC => {
                p.cycles += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006BA4));
                                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8013D1D4 } else { 0x8013D1C4 };
            }
            0x8013D1C4 => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x000007B4);
                p.r[31] = 0x8013D1D4;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x801388A8;
                return;
            }
            0x8013D1D4 => {
                p.cycles += 14;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.w32(p.r[21].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[21].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[21].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[21].wrapping_add(0x0000000C), p.r[5]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.w32(p.r[21].wrapping_add(0x00000010), p.r[2]);
                p.w32(p.r[21].wrapping_add(0x00000014), p.r[3]);
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8013D24C;
            }
            0x8013D20C => {
                p.cycles += 6;
                p.r[16] = p.r[16].wrapping_add(0x00000018);
                p.r[19] = p.r[19].wrapping_add(0x00000018);
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < 64 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x8013D180 } else { 0x8013D224 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013D224 => {
                p.cycles += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006BA4));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x8013D248 } else { 0x8013D238 };
            }
            0x8013D238 => {
                p.cycles += 2;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x000007C0);
                p.pc = 0x8013D240;
            }
            0x8013D240 => {
                p.cycles += 2;
                p.r[31] = 0x8013D248;
                p.pc = 0x801388A8;
                return;
            }
            0x8013D248 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013D24C;
            }
            0x8013D24C => {
                p.cycles += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000048));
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
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013d274(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013D274 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8013D284;
                p.r[6] = 0u32 | 0xC;
                p.pc = 0x8013D9A4;
                return;
            }
            0x8013D284 => {
                p.cycles += 5;
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013D298 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.r[4] = 0u32 | 0x1;
                p.r[5] = 0u32 | 0x10;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = 0x80190000;
                p.r[16] = p.r[16].wrapping_add(0x0000310C);
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[31] = 0x8013D2D0;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.pc = 0x8013D8F4;
                return;
            }
            0x8013D2D0 => {
                p.cycles += 4;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[17] == p.r[2];
                p.r[4] = p.r[16].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8013D30C } else { 0x8013D2E0 };
            }
            0x8013D2E0 => {
                p.cycles += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006BA4));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8013D564 } else { 0x8013D2F4 };
                if b_taken { return; }
            }
            0x8013D2F4 => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x000007D0);
                p.r[31] = 0x8013D304;
                p.pc = 0x801388A8;
                return;
            }
            0x8013D304 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013D564;
                return;
            }
            0x8013D30C => {
                p.cycles += 4;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0x000007FC);
                p.r[31] = 0x8013D31C;
                p.r[6] = 0u32 | 0x5;
                p.pc = 0x8013D9A4;
                return;
            }
            0x8013D31C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013D350 } else { 0x8013D324 };
            }
            0x8013D324 => {
                p.cycles += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006BA4));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8013D564 } else { 0x8013D338 };
                if b_taken { return; }
            }
            0x8013D338 => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000804);
                p.r[31] = 0x8013D348;
                p.pc = 0x801388A8;
                return;
            }
            0x8013D348 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013D564;
                return;
            }
            0x8013D350 => {
                p.cycles += 11;
                p.r[5] = 0x80190000;
                p.r[5] = p.r[5].wrapping_add(0x00003198);
                p.r[2] = p.op_lwl(p.r[5].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[5].wrapping_add(0x00000000), p.r[2]);
                                p.op_swl(p.r[29].wrapping_add(0x0000001B), p.r[2]);
                p.op_swr(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[4] = 0u32 | 0x1;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[31] = 0x8013D37C;
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8013D8F4;
                return;
            }
            0x8013D37C => {
                p.cycles += 2;
                let b_taken = p.r[2] == p.r[17];
                p.pc = if b_taken { 0x8013D3B4 } else { 0x8013D384 };
            }
            0x8013D384 => {
                p.cycles += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006BA4));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8013D564 } else { 0x8013D398 };
                if b_taken { return; }
            }
            0x8013D398 => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000834);
                p.r[31] = 0x8013D3AC;
                p.pc = 0x801388A8;
                return;
            }
            0x8013D3AC => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013D564;
                return;
            }
            0x8013D3B4 => {
                p.cycles += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006BA4));
                                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x8013D3DC } else { 0x8013D3CC };
            }
            0x8013D3CC => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000858);
                p.r[31] = 0x8013D3DC;
                p.pc = 0x801388A8;
                return;
            }
            0x8013D3DC => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8013D508 } else { 0x8013D3E8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013d3e8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013D3E8 => {
                p.cycles += 3;
                p.r[20] = 0x80190000;
                p.r[20] = p.r[20].wrapping_add(0x00001B14);
                p.r[21] = p.r[20].wrapping_add(0x00000004);
                p.pc = 0x8013D3F4;
            }
            0x8013D3F4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[7] << 1;
                p.pc = if b_taken { 0x8013D508 } else { 0x8013D404 };
            }
            0x8013D404 => {
                p.cycles += 25;
                p.r[2] = p.r[2].wrapping_add(p.r[7]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[7]);
                p.r[16] = p.r[2] << 2;
                p.r[2] = p.r[16].wrapping_add(p.r[20]);
                p.r[3] = p.op_lwl(p.r[17].wrapping_add(0x00000005), p.r[3]);
                p.r[3] = p.op_lwr(p.r[17].wrapping_add(0x00000002), p.r[3]);
                                p.op_swl(p.r[2].wrapping_add(0x00000003), p.r[3]);
                p.op_swr(p.r[2].wrapping_add(0x00000000), p.r[3]);
                p.r[18] = p.r[16].wrapping_add(p.r[21]);
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000006)) as u32;
                p.r[19] = p.r[7].wrapping_add(0x00000001);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(0x00001B0C);
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0x00000000), p.r[19]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(0x00001B10);
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0x00000000), p.r[2]);
                p.r[6] = p.r8(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[31] = 0x8013D468;
                p.r[5] = p.r[17].wrapping_add(0x00000008);
                p.pc = 0x8013D960;
                return;
            }
            0x8013D468 => {
                p.cycles += 15;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[18].wrapping_add(p.r[2]);
                p.w8(p.r[2].wrapping_add(0x00000000), 0u32 as u8);
                p.r[3] = p.r8(p.r[17].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[3] & 0x1;
                p.r[2] = p.r[2].wrapping_add(0x00000008);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006BA4));
                                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(p.r[3]);
                p.pc = if b_taken { 0x8013D4E4 } else { 0x8013D4A4 };
            }
            0x8013D4A4 => {
                p.cycles += 16;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(0x00001B14);
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(0x00001B0C);
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[6] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(0x00001B10);
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[7] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000878);
                p.r[31] = 0x8013D4E4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[18]);
                p.pc = 0x801388A8;
                return;
            }
            0x8013D4E4 => {
                p.cycles += 4;
                p.r[7] = p.r[19].wrapping_add(0u32);
                p.r[2] = if (p.r[7] as i32) < 128 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013D534 } else { 0x8013D4F4 };
            }
            0x8013D4F4 => {
                p.cycles += 5;
                p.r[2] = 0x80190000;
                p.r[2] = p.r[2].wrapping_add(0x0000390C);
                p.r[2] = if p.r[17] < p.r[2] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8013D3F4 } else { 0x8013D508 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013D508 => {
                p.cycles += 3;
                p.r[2] = if (p.r[7] as i32) < 128 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[7] << 1;
                p.pc = if b_taken { 0x8013D534 } else { 0x8013D514 };
            }
            0x8013D514 => {
                p.cycles += 8;
                p.r[2] = p.r[2].wrapping_add(p.r[7]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[7]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(0x00001B10);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x00000000), 0u32);
                p.pc = 0x8013D534;
            }
            0x8013D534 => {
                p.cycles += 7;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006BA4));
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006ED4), 0u32);
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8013D564 } else { 0x8013D550 };
            }
            0x8013D550 => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x0000088C);
                p.r[31] = 0x8013D560;
                p.r[5] = p.r[7].wrapping_add(0u32);
                p.pc = 0x801388A8;
                return;
            }
            0x8013D560 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x8013D564;
            }
            0x8013D564 => {
                p.cycles += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013D58C => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = 0x80190000;
                p.r[18] = p.r[18].wrapping_add(0x00001B18);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.pc = 0x8013D5C0;
            }
            0x8013D5C0 => {
                p.cycles += 7;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(0x00001B10);
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013D610 } else { 0x8013D5DC };
                if b_taken { return; }
            }
            0x8013D5DC => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[19];
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.pc = if b_taken { 0x8013D5FC } else { 0x8013D5E4 };
            }
            0x8013D5E4 => {
                p.cycles += 2;
                p.r[31] = 0x8013D5EC;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8013D994;
                return;
            }
            0x8013D5EC => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[18] = p.r[18].wrapping_add(0x0000002C);
                p.pc = if b_taken { 0x8013D600 } else { 0x8013D5F4 };
                if b_taken { return; }
            }
            0x8013D5F4 => {
                p.cycles += 2;
                p.r[2] = p.r[16].wrapping_add(0x00000001);
                p.pc = 0x8013D614;
                return;
            }
            0x8013D5FC => {
                p.cycles += 1;
                p.r[18] = p.r[18].wrapping_add(0x0000002C);
                p.pc = 0x8013D600;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013d600(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013D600 => {
                p.cycles += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < 128 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x0000002C);
                p.pc = if b_taken { 0x8013D5C0 } else { 0x8013D610 };
                if b_taken { return; }
            }
            0x8013D610 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8013D614;
            }
            0x8013D614 => {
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
            0x8013D638 => {
                p.cycles += 13;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006ED4));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[22]);
                p.r[22] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                let b_taken = p.r[22] == p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.pc = if b_taken { 0x8013D8C4 } else { 0x8013D66C };
                if b_taken { return; }
            }
            0x8013D66C => {
                p.cycles += 14;
                p.r[4] = 0u32 | 0x1;
                p.r[2] = p.r[22] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[22]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[22]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(0x00001AE8);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.r[16] = 0x80190000;
                p.r[16] = p.r[16].wrapping_add(0x0000310C);
                p.r[31] = 0x8013D6A4;
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8013D8F4;
                return;
            }
            0x8013D6A4 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x8013D6DC } else { 0x8013D6B0 };
            }
            0x8013D6B0 => {
                p.cycles += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006BA4));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8013D8C8 } else { 0x8013D6C4 };
                if b_taken { return; }
            }
            0x8013D6C4 => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x000008B0);
                p.r[31] = 0x8013D6D4;
                p.pc = 0x801388A8;
                return;
            }
            0x8013D6D4 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8013D8C8;
                return;
            }
            0x8013D6DC => {
                p.cycles += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006BA4));
                                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8013D704 } else { 0x8013D6F4 };
            }
            0x8013D6F4 => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x000008D0);
                p.r[31] = 0x8013D704;
                p.pc = 0x801388A8;
                return;
            }
            0x8013D704 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013D870 } else { 0x8013D710 };
                if b_taken { return; }
            }
            0x8013D710 => {
                p.cycles += 5;
                p.r[21] = 0x80190000;
                p.r[21] = p.r[21].wrapping_add(0x0000150C);
                p.r[19] = p.r[21].wrapping_add(0x00000008);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.r[20] = p.r[21].wrapping_add(0u32);
                p.pc = 0x8013D724;
            }
            0x8013D724 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013D870 } else { 0x8013D734 };
                if b_taken { return; }
            }
            0x8013D734 => {
                p.cycles += 8;
                p.r[2] = p.op_lwl(p.r[16].wrapping_add(0x00000005), p.r[2]);
                p.r[2] = p.op_lwr(p.r[16].wrapping_add(0x00000002), p.r[2]);
                                p.op_swl(p.r[29].wrapping_add(0x0000001B), p.r[2]);
                p.op_swr(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[31] = 0x8013D754;
                p.r[5] = p.r[20].wrapping_add(0u32);
                p.pc = 0x8013AC30;
                return;
            }
            0x8013D754 => {
                p.cycles += 9;
                p.r[2] = p.r[21].wrapping_add(0x00000004);
                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.r[3] = p.op_lwl(p.r[16].wrapping_add(0x0000000D), p.r[3]);
                p.r[3] = p.op_lwr(p.r[16].wrapping_add(0x0000000A), p.r[3]);
                                p.op_swl(p.r[2].wrapping_add(0x00000003), p.r[3]);
                p.op_swr(p.r[2].wrapping_add(0x00000000), p.r[3]);
                let b_taken = p.r[18] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8013D788 } else { 0x8013D778 };
            }
            0x8013D778 => {
                p.cycles += 2;
                let b_taken = p.r[18] == p.r[2];
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x8013D798 } else { 0x8013D780 };
            }
            0x8013D780 => {
                p.cycles += 2;
                p.pc = 0x8013D7B8;
                return;
            }
            0x8013D788 => {
                p.cycles += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x000008EC)) as u32;
                p.w16(p.r[21].wrapping_add(0x00000008), p.r[2] as u16);
                p.pc = 0x8013D7D4;
                return;
            }
            0x8013D798 => {
                p.cycles += 8;
                p.r[2] = 0x800D0000;
                p.r[2] = (p.r16(p.r[2].wrapping_add(0x000008F0)) as i16 as i32) as u32;
                p.r[3] = 0x800D0000;
                p.r[3] = (p.r8(p.r[3].wrapping_add(0x000008F2)) as i8 as i32) as u32;
                p.w16(p.r[21].wrapping_add(0x00000020), p.r[2] as u16);
                p.w8(p.r[21].wrapping_add(0x00000022), p.r[3] as u8);
                p.pc = 0x8013D7D4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013d7b8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013D7B8 => {
                p.cycles += 3;
                p.r[6] = p.r8(p.r[16].wrapping_add(0x00000020)) as u32;
                p.r[31] = 0x8013D7C4;
                p.r[5] = p.r[16].wrapping_add(0x00000021);
                p.pc = 0x8013D960;
                return;
            }
            0x8013D7C4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000020)) as u32;
                                p.r[2] = p.r[19].wrapping_add(p.r[2]);
                p.w8(p.r[2].wrapping_add(0x00000000), 0u32 as u8);
                p.pc = 0x8013D7D4;
            }
            0x8013D7D4 => {
                p.cycles += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006BA4));
                                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[20] = p.r[20].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x8013D840 } else { 0x8013D7EC };
            }
            0x8013D7EC => {
                p.cycles += 21;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(0x0000150C);
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[5] = p.r8(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(0x0000150D);
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[6] = p.r8(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(0x0000150E);
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[7] = p.r8(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(0x00001510);
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x000008F4);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[19]);
                p.r[31] = 0x8013D840;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x801388A8;
                return;
            }
            0x8013D840 => {
                p.cycles += 7;
                p.r[19] = p.r[19].wrapping_add(0x00000018);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = if (p.r[18] as i32) < 64 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x8013D870 } else { 0x8013D85C };
            }
            0x8013D85C => {
                p.cycles += 5;
                p.r[2] = 0x80190000;
                p.r[2] = p.r[2].wrapping_add(0x0000390C);
                p.r[2] = if p.r[16] < p.r[2] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8013D724 } else { 0x8013D870 };
                if b_taken { return; }
            }
            0x8013D870 => {
                p.cycles += 5;
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006ED4), p.r[22]);
                p.r[2] = if (p.r[18] as i32) < 64 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[18] << 1;
                p.pc = if b_taken { 0x8013D89C } else { 0x8013D884 };
            }
            0x8013D884 => {
                p.cycles += 6;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(0x00001514);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1].wrapping_add(0x00000000), 0u32 as u8);
                p.pc = 0x8013D89C;
            }
            0x8013D89C => {
                p.cycles += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006BA4));
                                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8013D8C8 } else { 0x8013D8B4 };
            }
            0x8013D8B4 => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000910);
                p.r[31] = 0x8013D8C4;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = 0x801388A8;
                return;
            }
            0x8013D8C4 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x8013D8C8;
            }
            0x8013D8C8 => {
                p.cycles += 11;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013D8F4 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.r[4] = p.r[5].wrapping_add(0u32);
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x8013D918;
                p.r[16] = p.r[6].wrapping_add(0u32);
                p.pc = 0x8013AC30;
                return;
            }
            0x8013D918 => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0x2;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8013D928;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013A72C;
                return;
            }
            0x8013D928 => {
                p.cycles += 4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8013D938;
                p.r[6] = 0u32 | 0x80;
                p.pc = 0x8013ABB0;
                return;
            }
            0x8013D938 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8013D944;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013AB90;
                return;
            }
            0x8013D944 => {
                p.cycles += 7;
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013D960 => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                let b_taken = p.r[6] == 0u32;
                p.r[3] = p.r[6].wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8013D988 } else { 0x8013D96C };
                if b_taken { return; }
            }
            0x8013D96C => {
                p.cycles += 1;
                p.r[6] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8013D970;
            }
            0x8013D970 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000000)) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[4].wrapping_add(0x00000000), p.r[2] as u8);
                let b_taken = p.r[3] != p.r[6];
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8013D970 } else { 0x8013D988 };
                if !b_taken { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

