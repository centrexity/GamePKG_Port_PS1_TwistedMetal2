// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800D6CA0 {
        if v_pc >= 0x800D6000 && v_pc <= 0x800D612C { f_800d6000(p); return; }
        if v_pc >= 0x800D6140 && v_pc <= 0x800D629C { f_800d6140(p); return; }
        if v_pc >= 0x800D62C0 && v_pc <= 0x800D6430 { f_800d62c0(p); return; }
        if v_pc >= 0x800D6464 && v_pc <= 0x800D65CC { f_800d6464(p); return; }
        if v_pc >= 0x800D65EC && v_pc <= 0x800D6860 { f_800d65ec(p); return; }
        if v_pc >= 0x800D6868 && v_pc <= 0x800D6A44 { f_800d6868(p); return; }
        if v_pc >= 0x800D6A50 && v_pc <= 0x800D6B80 { f_800d6a50(p); return; }
        if v_pc >= 0x800D6B94 && v_pc <= 0x800D6C90 { f_800d6b94(p); return; }
    } else {
        if v_pc >= 0x800D6CA0 && v_pc <= 0x800D6F14 { f_800d6ca0(p); return; }
        if v_pc >= 0x800D6F1C && v_pc <= 0x800D6FD8 { f_800d6f1c(p); return; }
        if v_pc >= 0x800D7018 && v_pc <= 0x800D7110 { f_800d7018(p); return; }
        if v_pc >= 0x800D7114 && v_pc <= 0x800D71FC { f_800d7114(p); return; }
        if v_pc >= 0x800D7204 && v_pc <= 0x800D72E8 { f_800d7204(p); return; }
        if v_pc >= 0x800D72F0 && v_pc <= 0x800D73B4 { f_800d72f0(p); return; }
        if v_pc >= 0x800D73C4 && v_pc <= 0x800D74C8 { f_800d73c4(p); return; }
        if v_pc >= 0x800D74D4 && v_pc <= 0x800D75C8 { f_800d74d4(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800d6000(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D6000 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D600C } else { 0x800D6008 };
            }
            0x800D6008 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000007);
                p.pc = 0x800D600C;
            }
            0x800D600C => {
                p.cycles += 5;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002DFC), p.r[2] as u16);
                p.r[31] = 0x800D6020;
                p.pc = 0x80138888;
                return;
            }
            0x800D6020 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D602C } else { 0x800D6028 };
            }
            0x800D6028 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000007);
                p.pc = 0x800D602C;
            }
            0x800D602C => {
                p.cycles += 8;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002DFE), p.r[2] as u16);
                p.r[2] = 0u32 | 0xFFF;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002E00), p.r[2] as u16);
                p.r[31] = 0x800D604C;
                p.pc = 0x80138888;
                return;
            }
            0x800D604C => {
                p.cycles += 8;
                p.r[2] = ((p.r[2] as i32) >> 9) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000064);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002DD4), p.r[2] as u16);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002DD1), 0u32 as u8);
                p.r[31] = 0x800D606C;
                p.pc = 0x80138888;
                return;
            }
            0x800D606C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D608C } else { 0x800D6078 };
            }
            0x800D6078 => {
                p.cycles += 2;
                p.r[31] = 0x800D6080;
                p.pc = 0x80138888;
                return;
            }
            0x800D6080 => {
                p.cycles += 3;
                p.r[3] = 0xA0030000;
                p.r[3] = p.r[3] | 0xC017;
                p.pc = 0x800D60A0;
            }
            0x800D608C => {
                p.cycles += 2;
                p.r[31] = 0x800D6094;
                p.pc = 0x80138888;
                return;
            }
            0x800D6094 => {
                p.cycles += 3;
                p.r[3] = 0xA0030000;
                p.r[3] = p.r[3] | 0xC017;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D60A0;
            }
            0x800D60A0 => {
                p.cycles += 10;
                p.op_mult(p.r[2], p.r[3]);
                p.r[4] = p.hi;
                p.r[3] = p.r[4].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002DE8), p.r[3] as u16);
                p.r[31] = 0x800D60C8;
                p.pc = 0x80138888;
                return;
            }
            0x800D60C8 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D60E8 } else { 0x800D60D4 };
            }
            0x800D60D4 => {
                p.cycles += 2;
                p.r[31] = 0x800D60DC;
                p.pc = 0x80138888;
                return;
            }
            0x800D60DC => {
                p.cycles += 3;
                p.r[3] = 0xA0030000;
                p.r[3] = p.r[3] | 0xC017;
                p.pc = 0x800D60FC;
            }
            0x800D60E8 => {
                p.cycles += 2;
                p.r[31] = 0x800D60F0;
                p.pc = 0x80138888;
                return;
            }
            0x800D60F0 => {
                p.cycles += 3;
                p.r[3] = 0xA0030000;
                p.r[3] = p.r[3] | 0xC017;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D60FC;
            }
            0x800D60FC => {
                p.cycles += 12;
                p.op_mult(p.r[2], p.r[3]);
                p.r[4] = p.hi;
                p.r[3] = p.r[4].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x0000001E), p.r[3] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFA);
                p.w16(p.r[16].wrapping_add(0x00000020), 0u32 as u16);
                p.w32(p.r[16].wrapping_add(0x00000024), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000028), 0u32);
                p.w32(p.r[16].wrapping_add(0x0000002C), p.r[2]);
                p.pc = 0x800D612C;
            }
            0x800D612C => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d6140(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D6140 => {
                p.cycles += 12;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002DCD)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002DCD), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002DCD)) as u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = p.r[2] << 24;
                let b_taken = (p.r[2] as i32) > 0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.pc = if b_taken { 0x800D6178 } else { 0x800D6170 };
            }
            0x800D6170 => {
                p.cycles += 2;
                p.r[31] = 0x800D6178;
                p.pc = 0x800D5F94;
                return;
            }
            0x800D6178 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D6188 => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.r[19] = 0x801B0000;
                p.r[19] = p.r[19].wrapping_add(0x00002DCC);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D65CC } else { 0x800D61B8 };
                if b_taken { return; }
            }
            0x800D61B8 => {
                p.cycles += 19;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00002DD2)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002DD2), p.r[2] as u16);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00002DD2)) as u32;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002DCF)) as u32;
                                p.r[3] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < 5 { 1 } else { 0 };
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002DCF), p.r[3] as u8);
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x5;
                p.pc = if b_taken { 0x800D620C } else { 0x800D6204 };
            }
            0x800D6204 => {
                p.cycles += 2;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002DCF), p.r[2] as u8);
                p.pc = 0x800D620C;
            }
            0x800D620C => {
                p.cycles += 2;
                p.r[31] = 0x800D6214;
                p.pc = 0x80138888;
                return;
            }
            0x800D6214 => {
                p.cycles += 8;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00002DCF)) as u32;
                                p.r[3] = p.r[3] << 24;
                p.r[3] = ((p.r[3] as i32) >> 24) as u32;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800D6238 } else { 0x800D6234 };
            }
            0x800D6234 => {
                p.cycles += 1;
                p.on_break(0x800D6234);
                return;
            }
            0x800D6238 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800D6250 } else { 0x800D6244 };
            }
            0x800D6244 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800D6250 } else { 0x800D624C };
            }
            0x800D624C => {
                p.cycles += 1;
                p.on_break(0x800D624C);
                return;
            }
            0x800D6250 => {
                p.cycles += 4;
                p.r[3] = p.hi;
                                let b_taken = p.r[3] != 0u32;
                p.r[4] = p.r[19].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x800D631C } else { 0x800D6260 };
                if b_taken { return; }
            }
            0x800D6260 => {
                p.cycles += 4;
                p.r[5] = 0u32 | 0x52;
                p.r[6] = 0u32 | 0x52;
                p.r[31] = 0x800D6270;
                p.r[7] = 0u32 | 0x52;
                p.pc = 0x8010BDE8;
                return;
            }
            0x800D6270 => {
                p.cycles += 2;
                p.r[31] = 0x800D6278;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80138888;
                return;
            }
            0x800D6278 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D6294 } else { 0x800D6284 };
            }
            0x800D6284 => {
                p.cycles += 2;
                p.r[31] = 0x800D628C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011160C;
                return;
            }
            0x800D628C => {
                p.cycles += 2;
                p.pc = 0x800D629C;
            }
            0x800D6294 => {
                p.cycles += 2;
                p.r[31] = 0x800D629C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801116E0;
                return;
            }
            0x800D629C => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000008)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D631C } else { 0x800D62C0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d62c0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D62C0 => {
                p.cycles += 3;
                p.r[17] = 0u32 | 0x1;
                p.r[18] = 0x801B0000;
                p.r[18] = p.r[18].wrapping_add(0x00002B6C);
                p.pc = 0x800D62CC;
            }
            0x800D62CC => {
                p.cycles += 5;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x80;
                p.r[6] = 0u32 | 0x80;
                p.r[31] = 0x800D62E0;
                p.r[7] = 0u32 | 0x80;
                p.pc = 0x8010BDE8;
                return;
            }
            0x800D62E0 => {
                p.cycles += 2;
                p.r[31] = 0x800D62E8;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80138888;
                return;
            }
            0x800D62E8 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D6304 } else { 0x800D62F4 };
            }
            0x800D62F4 => {
                p.cycles += 2;
                p.r[31] = 0x800D62FC;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011160C;
                return;
            }
            0x800D62FC => {
                p.cycles += 2;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = 0x800D6310;
            }
            0x800D6304 => {
                p.cycles += 2;
                p.r[31] = 0x800D630C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801116E0;
                return;
            }
            0x800D630C => {
                p.cycles += 1;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = 0x800D6310;
            }
            0x800D6310 => {
                p.cycles += 3;
                p.r[2] = if (p.r[17] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = p.r[18].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x800D62CC } else { 0x800D631C };
                if p.cycles >= p.next_event { return; }
            }
            0x800D631C => {
                p.cycles += 8;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x800D63F8 } else { 0x800D633C };
            }
            0x800D633C => {
                p.cycles += 19;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r32(p.r[19].wrapping_add(0x0000000C));
                p.r[5] = p.r[19].wrapping_add(0x00000010);
                p.r[6] = p.r[19].wrapping_add(0x00000030);
                p.r[7] = p.r[19].wrapping_add(0x0000001C);
                p.r[17] = 0u32 | 0x1;
                p.r[16] = 0x801B0000;
                p.r[16] = p.r[16].wrapping_add(0x00002B6C);
                p.r[2] = p.r[19].wrapping_add(0x00000024);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x14;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0u32 | 0xC8;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[31] = 0x800D6388;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.pc = 0x8014B820;
                return;
            }
            0x800D6388 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x0000000C));
                p.r[4] = 0u32 | 0xBBC;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1;
                p.w8(p.r[2].wrapping_add(0x00000012), 0u32 as u8);
                p.r[31] = 0x800D63A4;
                p.pc = 0x80124384;
                return;
            }
            0x800D63A4 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x3;
                p.r[5] = 0u32 | 0xFF;
                p.r[6] = 0u32 | 0xC8;
                p.r[31] = 0x800D63B8;
                p.r[7] = 0u32 | 0xC8;
                p.pc = 0x800DC45C;
                return;
            }
            0x800D63B8 => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0xBBB;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800D63C8;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80124384;
                return;
            }
            0x800D63C8 => {
                p.cycles += 5;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x80;
                p.r[6] = 0u32 | 0x80;
                p.r[31] = 0x800D63DC;
                p.r[7] = 0u32 | 0x80;
                p.pc = 0x8010BDE8;
                return;
            }
            0x800D63DC => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800D63E8;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801117B4;
                return;
            }
            0x800D63E8 => {
                p.cycles += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x800D63B8 } else { 0x800D63F8 };
                if p.cycles >= p.next_event { return; }
            }
            0x800D63F8 => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000008)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D6430 } else { 0x800D641C };
            }
            0x800D641C => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x0000002C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[19].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x800D6430;
            }
            0x800D6430 => {
                p.cycles += 13;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D64F4 } else { 0x800D6464 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d6464(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D6464 => {
                p.cycles += 14;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3].wrapping_add(0x0000000A);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D64F4 } else { 0x800D649C };
            }
            0x800D649C => {
                p.cycles += 2;
                p.r[31] = 0x800D64A4;
                p.pc = 0x80138888;
                return;
            }
            0x800D64A4 => {
                p.cycles += 10;
                p.r[3] = 0x55550000;
                p.r[3] = p.r[3] | 0x5556;
                p.op_mult(p.r[2], p.r[3]);
                p.r[4] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[4] = p.r[8].wrapping_sub(p.r[4]);
                p.r[3] = p.r[4] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800D64F0 } else { 0x800D64CC };
            }
            0x800D64CC => {
                p.cycles += 5;
                p.r[4] = p.r[19].wrapping_add(0x00000010);
                p.r[5] = 0u32 | 0x52;
                p.r[6] = 0u32 | 0x52;
                p.r[31] = 0x800D64E0;
                p.r[7] = 0u32 | 0x52;
                p.pc = 0x8010BDE8;
                return;
            }
            0x800D64E0 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800D64EC;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801117B4;
                return;
            }
            0x800D64EC => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x800D64F0;
            }
            0x800D64F0 => {
                p.cycles += 1;
                p.w8(p.r[19].wrapping_add(0x00000005), p.r[2] as u8);
                p.pc = 0x800D64F4;
            }
            0x800D64F4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D6574 } else { 0x800D6504 };
            }
            0x800D6504 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000004)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[19].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x800D6574 } else { 0x800D6514 };
            }
            0x800D6514 => {
                p.cycles += 4;
                p.r[5] = 0u32 | 0x147;
                p.r[6] = 0u32 | 0x147;
                p.r[31] = 0x800D6524;
                p.r[7] = 0u32 | 0x37;
                p.pc = 0x8010BDE8;
                return;
            }
            0x800D6524 => {
                p.cycles += 8;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFE70);
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = 0x800D6544;
                p.pc = 0x801117B4;
                return;
            }
            0x800D6544 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x3;
                p.r[5] = 0u32 | 0xFF;
                p.r[6] = 0u32 | 0xC8;
                p.r[31] = 0x800D6558;
                p.r[7] = 0u32 | 0xC8;
                p.pc = 0x800DC45C;
                return;
            }
            0x800D6558 => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0xBBD;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x800D6568;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80124384;
                return;
            }
            0x800D6568 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[19].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[19].wrapping_add(0x00000000), 0u32 as u8);
                p.pc = 0x800D6574;
            }
            0x800D6574 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D65CC } else { 0x800D6584 };
            }
            0x800D6584 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D65A4 } else { 0x800D6594 };
            }
            0x800D6594 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000014);
                p.w8(p.r[19].wrapping_add(0x00000002), p.r[2] as u8);
                p.pc = 0x800D65A4;
            }
            0x800D65A4 => {
                p.cycles += 9;
                p.r[3] = p.r8(p.r[19].wrapping_add(0x00000002)) as u32;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r[3] << 24;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = ((p.r[3] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D65CC } else { 0x800D65C8 };
            }
            0x800D65C8 => {
                p.cycles += 1;
                p.w8(p.r[19].wrapping_add(0x00000000), 0u32 as u8);
                p.pc = 0x800D65CC;
            }
            0x800D65CC => {
                p.cycles += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d65ec(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D65EC => {
                p.cycles += 4;
                p.r[2] = 0x801B0000;
                p.r[2] = (p.r8(p.r[2].wrapping_add(0x00002DD1)) as i8 as i32) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D65FC => {
                p.cycles += 15;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[5] = p.r[5] << 4;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w32(p.r[1].wrapping_add(0x00002B5C), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w32(p.r[1].wrapping_add(0x00002B60), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w32(p.r[1].wrapping_add(0x00002B64), p.r[2]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D6638 => {
                p.cycles += 17;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[2] = p.r[5] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0xFFFFAFE4), p.r[3]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0xFFFFAFE8), p.r[3]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0xFFFFAFEC), p.r[3]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D667C => {
                p.cycles += 7;
                p.r[3] = p.r[4] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFAFDC);
                let j_tgt = p.r[31];
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.pc = j_tgt;
                return;
            }
            0x800D6698 => {
                p.cycles += 9;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFB82C));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D66C0 } else { 0x800D66BC };
            }
            0x800D66BC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D66C0;
            }
            0x800D66C0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 1200 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D6700 } else { 0x800D66CC };
            }
            0x800D66CC => {
                p.cycles += 7;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFB830));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D66EC } else { 0x800D66E8 };
            }
            0x800D66E8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D66EC;
            }
            0x800D66EC => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 1200 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D6700 } else { 0x800D66F8 };
            }
            0x800D66F8 => {
                p.cycles += 2;
                p.r[31] = 0x800D6700;
                p.pc = 0x800D6710;
                return;
            }
            0x800D6700 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D6710 => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x801B0000;
                p.r[16] = p.r[16].wrapping_add(0xFFFFB810);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[3] = 0x00FF0000;
                p.r[3] = p.r[3] | 0xFF;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800D67EC } else { 0x800D673C };
            }
            0x800D673C => {
                p.cycles += 8;
                p.w8(p.r[16].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = 0u32 | 0x14;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0xFFFFB818), 0u32 as u16);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0xFFFFB811), p.r[2] as u8);
                p.r[31] = 0x800D675C;
                p.pc = 0x80138888;
                return;
            }
            0x800D675C => {
                p.cycles += 28;
                p.r[3] = 0x63E70000;
                p.r[3] = p.r[3] | 0x63F;
                p.r[6] = 0x801B0000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0xFFFFB830));
                p.op_mult(p.r[2], p.r[3]);
                p.r[7] = 0x801B0000;
                p.r[7] = p.r32(p.r[7].wrapping_add(0xFFFFB834));
                p.r[4] = p.r[16].wrapping_add(0x0000001C);
                p.r[3] = 0u32 | 0x4B;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0xFFFFB814), 0u32 as u16);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0xFFFFB816), p.r[3] as u16);
                p.r[6] = p.r[6].wrapping_add(0x00000258);
                p.r[7] = p.r[7].wrapping_add(0x00000320);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFB830), p.r[6]);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFB834), p.r[7]);
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 8) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3].wrapping_add(0x00000032);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0xFFFFB81A), p.r[3] as u16);
                p.r[31] = 0x800D67CC;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111888;
                return;
            }
            0x800D67CC => {
                p.cycles += 8;
                p.r[5] = 0x801B0000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFFB81C));
                p.r[4] = p.r[16].wrapping_add(0x00000028);
                p.r[2] = 0u32 | 0x540;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFB834), p.r[2]);
                p.r[31] = 0x800D67EC;
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.pc = 0x801409D4;
                return;
            }
            0x800D67EC => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D6800 => {
                p.cycles += 9;
                p.r[2] = 0x801B0000;
                p.r[2] = (p.r8(p.r[2].wrapping_add(0xFFFFB810)) as i8 as i32) as u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.pc = if b_taken { 0x800D6D34 } else { 0x800D6824 };
                if b_taken { return; }
            }
            0x800D6824 => {
                p.cycles += 15;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r16(p.r[3].wrapping_add(0xFFFFB818)) as u32;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0xFFFFB811)) as u32;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0xFFFFB811), p.r[2] as u8);
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0xFFFFB818), p.r[3] as u16);
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x800D6868 } else { 0x800D6860 };
                if b_taken { return; }
            }
            0x800D6860 => {
                p.cycles += 2;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0xFFFFB811), p.r[2] as u8);
                p.pc = 0x800D6868;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d6868(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D6868 => {
                p.cycles += 7;
                p.r[4] = 0x801B0000;
                p.r[4] = (p.r16(p.r[4].wrapping_add(0xFFFFB81A)) as i16 as i32) as u32;
                p.r[2] = p.r[3] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4].wrapping_add(0x0000000C);
                p.pc = if b_taken { 0x800D6AEC } else { 0x800D6884 };
                if b_taken { return; }
            }
            0x800D6884 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D68DC } else { 0x800D6890 };
            }
            0x800D6890 => {
                p.cycles += 19;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFB81C));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x0000001C));
                                p.r[2] = p.r[2].wrapping_add(0x00000005);
                p.w32(p.r[3].wrapping_add(0x0000001C), p.r[2]);
                p.r[4] = 0x801B0000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFB81C));
                p.r[3] = 0x801B0000;
                p.r[3] = (p.r16(p.r[3].wrapping_add(0xFFFFB816)) as i16 as i32) as u32;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0xFFFFB816)) as u32;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFF1);
                p.pc = 0x800D691C;
            }
            0x800D68DC => {
                p.cycles += 4;
                p.r[2] = p.r[4].wrapping_add(0x00000010);
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D6924 } else { 0x800D68EC };
            }
            0x800D68EC => {
                p.cycles += 12;
                p.r[4] = 0x801B0000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFB81C));
                p.r[3] = 0x801B0000;
                p.r[3] = (p.r16(p.r[3].wrapping_add(0xFFFFB816)) as i16 as i32) as u32;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0xFFFFB816)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000004);
                p.pc = 0x800D691C;
            }
            0x800D691C => {
                p.cycles += 2;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0xFFFFB816), p.r[2] as u16);
                p.pc = 0x800D6924;
            }
            0x800D6924 => {
                p.cycles += 6;
                p.r[16] = 0x801B0000;
                p.r[16] = p.r[16].wrapping_add(0xFFFFB83C);
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[5] = 0u32 | 0x5B;
                p.r[31] = 0x800D693C;
                p.r[6] = 0u32 | 0x5A;
                p.pc = 0x80156B8C;
                return;
            }
            0x800D693C => {
                p.cycles += 25;
                p.r[4] = 0x801B0000;
                p.r[4] = p.r16(p.r[4].wrapping_add(0xFFFFB818)) as u32;
                p.r[3] = 0x66660000;
                p.r[3] = p.r[3] | 0x6667;
                p.r[4] = p.r[4] << 16;
                p.r[5] = ((p.r[4] as i32) >> 16) as u32;
                p.op_mult(p.r[5], p.r[3]);
                p.r[6] = 0x801B0000;
                p.r[6] = p.r16(p.r[6].wrapping_add(0xFFFFB814)) as u32;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r16(p.r[3].wrapping_add(0xFFFFB838)) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.w16(p.r[16].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[7] = p.r[3].wrapping_add(p.r[6]);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0xFFFFB838), p.r[7] as u16);
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 1) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[2] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[5] = p.r[5].wrapping_sub(p.r[2]);
                p.r[5] = p.r[5] << 16;
                let b_taken = p.r[5] != 0u32;
                p.r[2] = p.r[7] << 16;
                p.pc = if b_taken { 0x800D69B0 } else { 0x800D69A0 };
            }
            0x800D69A0 => {
                p.cycles += 4;
                p.r[2] = p.r[6].wrapping_add(0x00000001);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0xFFFFB814), p.r[2] as u16);
                p.r[2] = p.r[7] << 16;
                p.pc = 0x800D69B0;
            }
            0x800D69B0 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 1093 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x444;
                p.pc = if b_taken { 0x800D6AD4 } else { 0x800D69C0 };
                if b_taken { return; }
            }
            0x800D69C0 => {
                p.cycles += 9;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0xFFFFB838), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0xFFFFB810), 0u32 as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0xFFFFB812), p.r[2] as u8);
                p.r[31] = 0x800D69E4;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = 0x800F600C;
                return;
            }
            0x800D69E4 => {
                p.cycles += 2;
                p.r[31] = 0x800D69EC;
                p.pc = 0x800F603C;
                return;
            }
            0x800D69EC => {
                p.cycles += 2;
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x0000148C);
                p.pc = 0x800D69F4;
            }
            0x800D69F4 => {
                p.cycles += 4;
                p.r[4] = 0x80160000;
                p.r[4] = p.r[4].wrapping_add(0x00002824);
                p.r[31] = 0x800D6A04;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800D6D54;
                return;
            }
            0x800D6A04 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800D6A10;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111888;
                return;
            }
            0x800D6A10 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800D6A1C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801121D4;
                return;
            }
            0x800D6A1C => {
                p.cycles += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D69F4 } else { 0x800D6A2C };
                if p.cycles >= p.next_event { return; }
            }
            0x800D6A2C => {
                p.cycles += 3;
                p.r[17] = 0u32 | 0x4;
                p.r[16] = 0x80160000;
                p.r[16] = p.r[16].wrapping_add(0x000027A0);
                p.pc = 0x800D6A38;
            }
            0x800D6A38 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800D6A44;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111888;
                return;
            }
            0x800D6A44 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800D6A50;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801121D4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d6a50(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D6A50 => {
                p.cycles += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 9 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x0000000C);
                p.pc = if b_taken { 0x800D6A38 } else { 0x800D6A60 };
                if b_taken { return; }
            }
            0x800D6A60 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x3;
                p.r[5] = 0u32 | 0xFF;
                p.r[6] = 0u32 | 0xC8;
                p.r[31] = 0x800D6A74;
                p.r[7] = 0u32 | 0xC8;
                p.pc = 0x800DC45C;
                return;
            }
            0x800D6A74 => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0xC80;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x800D6A84;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80124384;
                return;
            }
            0x800D6A84 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x3E;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0xFFFFFD80);
                p.r[31] = 0x800D6A98;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x800D6A98 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x2;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0xFFFFFD80);
                p.r[31] = 0x800D6AAC;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x800D6AAC => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x13;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x280;
                p.r[31] = 0x800D6AC0;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x800D6AC0 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x1E;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x280;
                p.r[31] = 0x800D6AD4;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x800D6AD4 => {
                p.cycles += 6;
                p.r[5] = 0x801B0000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFFB81C));
                p.r[4] = 0x801B0000;
                p.r[4] = p.r[4].wrapping_add(0xFFFFB838);
                p.r[31] = 0x800D6AEC;
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.pc = 0x801409D4;
                return;
            }
            0x800D6AEC => {
                p.cycles += 2;
                p.r[31] = 0x800D6AF4;
                p.pc = 0x80138888;
                return;
            }
            0x800D6AF4 => {
                p.cycles += 6;
                p.r[3] = 0x801B0000;
                p.r[3] = (p.r8(p.r[3].wrapping_add(0xFFFFB811)) as i8 as i32) as u32;
                                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800D6B10 } else { 0x800D6B0C };
            }
            0x800D6B0C => {
                p.cycles += 1;
                p.on_break(0x800D6B0C);
                return;
            }
            0x800D6B10 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800D6B28 } else { 0x800D6B1C };
            }
            0x800D6B1C => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800D6B28 } else { 0x800D6B24 };
            }
            0x800D6B24 => {
                p.cycles += 1;
                p.on_break(0x800D6B24);
                return;
            }
            0x800D6B28 => {
                p.cycles += 4;
                p.r[3] = p.hi;
                                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800D6C38 } else { 0x800D6B38 };
                if b_taken { return; }
            }
            0x800D6B38 => {
                p.cycles += 5;
                p.r[2] = 0x801B0000;
                p.r[2] = (p.r8(p.r[2].wrapping_add(0xFFFFB812)) as i8 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[6] = 0u32 | 0x51;
                p.pc = if b_taken { 0x800D6C38 } else { 0x800D6B4C };
                if b_taken { return; }
            }
            0x800D6B4C => {
                p.cycles += 6;
                p.r[16] = 0x80160000;
                p.r[16] = p.r[16].wrapping_add(0x000027DC);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x29;
                p.r[31] = 0x800D6B64;
                p.r[7] = 0u32 | 0x51;
                p.pc = 0x8010BDE8;
                return;
            }
            0x800D6B64 => {
                p.cycles += 4;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.w32(p.r[28].wrapping_add(0x0000052C), p.r[4]);
                p.r[31] = 0x800D6B74;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111888;
                return;
            }
            0x800D6B74 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000052C));
                p.r[31] = 0x800D6B80;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801121D4;
                return;
            }
            0x800D6B80 => {
                p.cycles += 5;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x29;
                p.r[6] = 0u32 | 0x51;
                p.r[31] = 0x800D6B94;
                p.r[7] = 0u32 | 0x51;
                p.pc = 0x8010BDE8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d6b94(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D6B94 => {
                p.cycles += 4;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.w32(p.r[28].wrapping_add(0x0000052C), p.r[4]);
                p.r[31] = 0x800D6BA4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111888;
                return;
            }
            0x800D6BA4 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000052C));
                p.r[31] = 0x800D6BB0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801121D4;
                return;
            }
            0x800D6BB0 => {
                p.cycles += 7;
                p.r[17] = 0x80160000;
                p.r[17] = p.r[17].wrapping_add(0x00002824);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x0000148C);
                p.r[31] = 0x800D6BCC;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800D6D54;
                return;
            }
            0x800D6BCC => {
                p.cycles += 2;
                p.r[31] = 0x800D6BD4;
                p.pc = 0x80138888;
                return;
            }
            0x800D6BD4 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D6BF0 } else { 0x800D6BE0 };
            }
            0x800D6BE0 => {
                p.cycles += 2;
                p.r[31] = 0x800D6BE8;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801116E0;
                return;
            }
            0x800D6BE8 => {
                p.cycles += 2;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800D6BFC;
            }
            0x800D6BF0 => {
                p.cycles += 2;
                p.r[31] = 0x800D6BF8;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801117B4;
                return;
            }
            0x800D6BF8 => {
                p.cycles += 1;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800D6BFC;
            }
            0x800D6BFC => {
                p.cycles += 2;
                p.r[31] = 0x800D6C04;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801121D4;
                return;
            }
            0x800D6C04 => {
                p.cycles += 2;
                p.r[31] = 0x800D6C0C;
                p.pc = 0x80138888;
                return;
            }
            0x800D6C0C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D6C38 } else { 0x800D6C18 };
            }
            0x800D6C18 => {
                p.cycles += 2;
                p.r[31] = 0x800D6C20;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800D6D54;
                return;
            }
            0x800D6C20 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800D6C2C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111888;
                return;
            }
            0x800D6C2C => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800D6C38;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801121D4;
                return;
            }
            0x800D6C38 => {
                p.cycles += 7;
                p.r[3] = 0x801B0000;
                p.r[3] = (p.r16(p.r[3].wrapping_add(0xFFFFB818)) as i16 as i32) as u32;
                p.r[2] = 0x801B0000;
                p.r[2] = (p.r16(p.r[2].wrapping_add(0xFFFFB81A)) as i16 as i32) as u32;
                                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x800D6D34 } else { 0x800D6C54 };
                if b_taken { return; }
            }
            0x800D6C54 => {
                p.cycles += 9;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFB81C));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000020));
                p.r[17] = 0u32.wrapping_add(0u32);
                p.r[16] = 0x80160000;
                p.r[16] = p.r[16].wrapping_add(0x00002770);
                p.r[2] = p.r[2].wrapping_add(0x000000C8);
                p.w32(p.r[3].wrapping_add(0x00000020), p.r[2]);
                p.pc = 0x800D6C78;
            }
            0x800D6C78 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800D6C84;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111888;
                return;
            }
            0x800D6C84 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800D6C90;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801121D4;
                return;
            }
            0x800D6C90 => {
                p.cycles += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x0000000C);
                p.pc = if b_taken { 0x800D6C78 } else { 0x800D6CA0 };
                if !b_taken { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d6ca0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D6CA0 => {
                p.cycles += 5;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.r[16] = 0x801B0000;
                p.r[16] = p.r[16].wrapping_add(0xFFFFB820);
                p.r[19] = p.r[16].wrapping_add(0u32);
                p.r[18] = 0u32.wrapping_add(0u32);
                p.pc = 0x800D6CB4;
            }
            0x800D6CB4 => {
                p.cycles += 2;
                p.r[31] = 0x800D6CBC;
                p.pc = 0x80138888;
                return;
            }
            0x800D6CBC => {
                p.cycles += 3;
                p.r[3] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800D6CCC } else { 0x800D6CC8 };
            }
            0x800D6CC8 => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x000003FF);
                p.pc = 0x800D6CCC;
            }
            0x800D6CCC => {
                p.cycles += 23;
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x00002800);
                p.r[2] = p.r[18].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = ((p.r[3] as i32) >> 10) as u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0u32 | 0x4B;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0u32 | 0xC8;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[5] = p.r[19].wrapping_add(0x0000000C);
                p.r[2] = p.r[17] << 3;
                p.r[6] = 0x80160000;
                p.r[6] = p.r[6].wrapping_add(0x000027E8);
                p.r[6] = p.r[2].wrapping_add(p.r[6]);
                p.r[7] = 0x80180000;
                p.r[7] = p.r[7].wrapping_add(0x00000A30);
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.r[18] = p.r[18].wrapping_add(0x0000000C);
                p.r[31] = 0x800D6D28;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = 0x8014B820;
                return;
            }
            0x800D6D28 => {
                p.cycles += 3;
                p.r[2] = if (p.r[17] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D6CB4 } else { 0x800D6D34 };
                if p.cycles >= p.next_event { return; }
            }
            0x800D6D34 => {
                p.cycles += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D6D54 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x51;
                p.r[6] = 0u32 | 0x51;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x800D6D74;
                p.r[7] = 0u32 | 0xF;
                p.pc = 0x8010BDE8;
                return;
            }
            0x800D6D74 => {
                p.cycles += 6;
                p.r[4] = 0x801B0000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFB81C));
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800D6D8C;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.pc = 0x80154118;
                return;
            }
            0x800D6D8C => {
                p.cycles += 23;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[3] = 0x801B0000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFB82C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = 0x801B0000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFB830));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = 0x801B0000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFB834));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D6DE8 => {
                p.cycles += 18;
                p.r[2] = 0u32.wrapping_add(0xFFFFE800);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFB830), p.r[2]);
                p.r[2] = 0u32 | 0xF0;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFB82C), 0u32);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFB834), p.r[2]);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0xFFFFB838), 0u32 as u16);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0xFFFFB83A), 0u32 as u16);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0xFFFFB83C), 0u32 as u16);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFB81C), p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D6E30 => {
                p.cycles += 7;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFB820);
                p.r[5] = p.r[5] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D6E4C => {
                p.cycles += 29;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFB81C));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[4] = 0u32 | 0xC80;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x801B0000;
                p.r[16] = p.r[16].wrapping_add(0xFFFFB810);
                p.r[2] = 0u32.wrapping_add(0xFFFFE800);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.w8(p.r[16].wrapping_add(0x00000000), 0u32 as u8);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFB830), p.r[2]);
                p.r[2] = 0u32 | 0xF0;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0xFFFFB812), 0u32 as u8);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFB82C), 0u32);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFB834), p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000028), 0u32 as u16);
                p.r[16] = p.r[16].wrapping_add(0x00000028);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0xFFFFB83A), 0u32 as u16);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0xFFFFB83C), 0u32 as u16);
                p.w32(p.r[3].wrapping_add(0x00000020), 0u32);
                p.r[31] = 0x800D6EC0;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80124384;
                return;
            }
            0x800D6EC0 => {
                p.cycles += 5;
                p.r[5] = 0x801B0000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFFB81C));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800D6ED4;
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.pc = 0x801409D4;
                return;
            }
            0x800D6ED4 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D6EE8 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000530), p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D6EF4 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000534), p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D6F00 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x8FD;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 2302 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D6FCC } else { 0x800D6F0C };
                if b_taken { return; }
            }
            0x800D6F0C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x89A;
                p.pc = if b_taken { 0x800D6F48 } else { 0x800D6F14 };
                if b_taken { return; }
            }
            0x800D6F14 => {
                p.cycles += 2;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 2203 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D6F90 } else { 0x800D6F1C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d6f1c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D6F1C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x899;
                p.pc = if b_taken { 0x800D6F34 } else { 0x800D6F24 };
            }
            0x800D6F24 => {
                p.cycles += 2;
                let b_taken = p.r[5] == p.r[2];
                p.pc = if b_taken { 0x800D6F80 } else { 0x800D6F2C };
            }
            0x800D6F2C => {
                p.cycles += 2;
                p.pc = 0x800D6FD0;
            }
            0x800D6F34 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x8A0;
                let b_taken = p.r[5] == p.r[2];
                p.pc = if b_taken { 0x800D6F9C } else { 0x800D6F40 };
            }
            0x800D6F40 => {
                p.cycles += 2;
                p.pc = 0x800D6FD0;
            }
            0x800D6F48 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x912;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 2323 { 1 } else { 0 };
                p.pc = if b_taken { 0x800D6FB4 } else { 0x800D6F54 };
            }
            0x800D6F54 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x911;
                p.pc = if b_taken { 0x800D6F6C } else { 0x800D6F5C };
            }
            0x800D6F5C => {
                p.cycles += 2;
                let b_taken = p.r[5] == p.r[2];
                p.pc = if b_taken { 0x800D6FA8 } else { 0x800D6F64 };
            }
            0x800D6F64 => {
                p.cycles += 2;
                p.pc = 0x800D6FD0;
            }
            0x800D6F6C => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x916;
                let b_taken = p.r[5] == p.r[2];
                p.pc = if b_taken { 0x800D6FC0 } else { 0x800D6F78 };
            }
            0x800D6F78 => {
                p.cycles += 2;
                p.pc = 0x800D6FD0;
            }
            0x800D6F80 => {
                p.cycles += 4;
                p.w32(p.r[28].wrapping_add(0x00000068), p.r[4]);
                p.w32(p.r[28].wrapping_add(0x00000078), p.r[4]);
                p.pc = 0x800D6FD0;
            }
            0x800D6F90 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x0000006C), p.r[4]);
                p.pc = 0x800D6FD0;
            }
            0x800D6F9C => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000070), p.r[4]);
                p.pc = 0x800D6FD0;
            }
            0x800D6FA8 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000080), p.r[4]);
                p.pc = 0x800D6FD0;
            }
            0x800D6FB4 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000084), p.r[4]);
                p.pc = 0x800D6FD0;
            }
            0x800D6FC0 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x0000007C), p.r[4]);
                p.pc = 0x800D6FD0;
            }
            0x800D6FCC => {
                p.cycles += 1;
                p.w32(p.r[28].wrapping_add(0x00000088), p.r[4]);
                p.pc = 0x800D6FD0;
            }
            0x800D6FD0 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D6FD8 => {
                p.cycles += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[21]);
                p.r[21] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[20]);
                p.r[20] = p.r[7].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.r[31] = 0x800D7018;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[6]);
                p.pc = 0x8011CEDC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d7018(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D7018 => {
                p.cycles += 2;
                p.r[31] = 0x800D7020;
                p.r[22] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8011D0E0;
                return;
            }
            0x800D7020 => {
                p.cycles += 3;
                p.r[18] = 0u32.wrapping_add(0u32);
                let b_taken = (p.r[22] as i32) <= 0;
                p.r[30] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D7384 } else { 0x800D702C };
                if b_taken { return; }
            }
            0x800D702C => {
                p.cycles += 4;
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[16] = p.r[10].wrapping_add(0x00000001);
                p.r[23] = 0u32 | 0x1;
                p.pc = 0x800D703C;
            }
            0x800D703C => {
                p.cycles += 2;
                p.r[31] = 0x800D7044;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8011CB50;
                return;
            }
            0x800D7044 => {
                p.cycles += 5;
                p.r[19] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000008));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D7070 } else { 0x800D7058 };
            }
            0x800D7058 => {
                p.cycles += 2;
                p.r[31] = 0x800D7060;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x800D7060 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x0000009C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D7374 } else { 0x800D7070 };
                if b_taken { return; }
            }
            0x800D7070 => {
                p.cycles += 10;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[19].wrapping_add(0x000000A8));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[19].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[19].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x800D709C } else { 0x800D7098 };
            }
            0x800D7098 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x800D709C;
            }
            0x800D709C => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D70AC } else { 0x800D70A8 };
            }
            0x800D70A8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D70AC;
            }
            0x800D70AC => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800D70BC } else { 0x800D70B8 };
            }
            0x800D70B8 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800D70BC;
            }
            0x800D70BC => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D70F8 } else { 0x800D70C8 };
            }
            0x800D70C8 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D70E4 } else { 0x800D70E0 };
            }
            0x800D70E0 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D70E4;
            }
            0x800D70E4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D71A0 } else { 0x800D70F0 };
                if b_taken { return; }
            }
            0x800D70F0 => {
                p.cycles += 2;
                p.pc = 0x800D7120;
                return;
            }
            0x800D70F8 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D7114 } else { 0x800D7110 };
                if b_taken { return; }
            }
            0x800D7110 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D7114;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d7114(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D7114 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D71A0 } else { 0x800D7120 };
            }
            0x800D7120 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[19].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D7140 } else { 0x800D713C };
            }
            0x800D713C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D7140;
            }
            0x800D7140 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800D7150 } else { 0x800D714C };
            }
            0x800D714C => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800D7150;
            }
            0x800D7150 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D716C } else { 0x800D715C };
            }
            0x800D715C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800D717C;
            }
            0x800D716C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800D717C;
            }
            0x800D717C => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D7188 } else { 0x800D7184 };
            }
            0x800D7184 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D7188;
            }
            0x800D7188 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D71CC } else { 0x800D7198 };
            }
            0x800D7198 => {
                p.cycles += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x800D7378;
                return;
            }
            0x800D71A0 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D71BC } else { 0x800D71B8 };
            }
            0x800D71B8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D71BC;
            }
            0x800D71BC => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D7374 } else { 0x800D71CC };
                if b_taken { return; }
            }
            0x800D71CC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000118));
                                let b_taken = p.r[2] == p.r[21];
                p.r[2] = 0u32 | 0xE;
                p.pc = if b_taken { 0x800D735C } else { 0x800D71DC };
                if b_taken { return; }
            }
            0x800D71DC => {
                p.cycles += 2;
                let b_taken = p.r[20] != p.r[2];
                p.r[2] = 0u32 | 0xF;
                p.pc = if b_taken { 0x800D7278 } else { 0x800D71E4 };
                if b_taken { return; }
            }
            0x800D71E4 => {
                p.cycles += 2;
                p.r[31] = 0x800D71EC;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x800D71EC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x000000A9)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D7264 } else { 0x800D71FC };
                if b_taken { return; }
            }
            0x800D71FC => {
                p.cycles += 2;
                p.r[31] = 0x800D7204;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d7204(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D7204 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x000000AA)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D7264 } else { 0x800D7214 };
            }
            0x800D7214 => {
                p.cycles += 2;
                p.r[31] = 0x800D721C;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x800D721C => {
                p.cycles += 4;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.w8(p.r[2].wrapping_add(0x000000A9), p.r[23] as u8);
                p.r[31] = 0x800D722C;
                p.pc = 0x8011CEE8;
                return;
            }
            0x800D722C => {
                p.cycles += 5;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[3] = 0u32 | 0x12C;
                p.w16(p.r[2].wrapping_add(0x00000166), p.r[3] as u16);
                p.r[31] = 0x800D7240;
                p.pc = 0x8011CEE8;
                return;
            }
            0x800D7240 => {
                p.cycles += 4;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.w16(p.r[2].wrapping_add(0x00000168), p.r[23] as u16);
                p.r[31] = 0x800D7250;
                p.pc = 0x8011CEE8;
                return;
            }
            0x800D7250 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000090));
                p.r[31] = 0x800D725C;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80124C00;
                return;
            }
            0x800D725C => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0xF;
                p.pc = 0x800D7278;
            }
            0x800D7264 => {
                p.cycles += 2;
                p.r[31] = 0x800D726C;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x800D726C => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x12C;
                p.w16(p.r[2].wrapping_add(0x00000166), p.r[3] as u16);
                p.r[2] = 0u32 | 0xF;
                p.pc = 0x800D7278;
            }
            0x800D7278 => {
                p.cycles += 2;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = 0u32 | 0x2F;
                p.pc = if b_taken { 0x800D7288 } else { 0x800D7280 };
            }
            0x800D7280 => {
                p.cycles += 2;
                let b_taken = p.r[20] != p.r[2];
                p.r[2] = 0u32 | 0x14;
                p.pc = if b_taken { 0x800D7330 } else { 0x800D7288 };
                if b_taken { return; }
            }
            0x800D7288 => {
                p.cycles += 2;
                p.r[31] = 0x800D7290;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x800D7290 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x000000B6)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D7320 } else { 0x800D72A0 };
                if b_taken { return; }
            }
            0x800D72A0 => {
                p.cycles += 2;
                p.r[31] = 0x800D72A8;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x800D72A8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x000000AA)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D7320 } else { 0x800D72B8 };
                if b_taken { return; }
            }
            0x800D72B8 => {
                p.cycles += 2;
                p.r[31] = 0x800D72C0;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x800D72C0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x000000BD)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D7320 } else { 0x800D72D0 };
                if b_taken { return; }
            }
            0x800D72D0 => {
                p.cycles += 2;
                p.r[31] = 0x800D72D8;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x800D72D8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x000000BF)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D7320 } else { 0x800D72E8 };
                if b_taken { return; }
            }
            0x800D72E8 => {
                p.cycles += 2;
                p.r[31] = 0x800D72F0;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d72f0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D72F0 => {
                p.cycles += 5;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[3] = 0u32 | 0x1;
                p.w8(p.r[2].wrapping_add(0x000000B6), p.r[3] as u8);
                p.r[31] = 0x800D7304;
                p.pc = 0x8011CEE8;
                return;
            }
            0x800D7304 => {
                p.cycles += 3;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x800D7310;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x800D7310 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0x000006FC);
                p.r[31] = 0x800D731C;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80111D84;
                return;
            }
            0x800D731C => {
                p.cycles += 1;
                p.w32(p.r[16].wrapping_add(0x0000080C), p.r[2]);
                p.pc = 0x800D7320;
            }
            0x800D7320 => {
                p.cycles += 2;
                p.r[31] = 0x800D7328;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x800D7328 => {
                p.cycles += 2;
                p.w16(p.r[2].wrapping_add(0x0000016E), 0u32 as u16);
                p.r[2] = 0u32 | 0x14;
                p.pc = 0x800D7330;
            }
            0x800D7330 => {
                p.cycles += 2;
                let b_taken = p.r[20] != p.r[2];
                p.pc = if b_taken { 0x800D7368 } else { 0x800D7338 };
            }
            0x800D7338 => {
                p.cycles += 2;
                p.r[31] = 0x800D7340;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x800D7340 => {
                p.cycles += 5;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x1;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x800D7354;
                p.r[7] = 0u32 | 0x1;
                p.pc = 0x800E5FFC;
                return;
            }
            0x800D7354 => {
                p.cycles += 2;
                p.pc = 0x800D7368;
            }
            0x800D735C => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x33;
                let b_taken = p.r[20] != p.r[2];
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x800D7378 } else { 0x800D7368 };
            }
            0x800D7368 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000118));
                p.pc = 0x800D7990;
                return;
            }
            0x800D7374 => {
                p.cycles += 1;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x800D7378;
            }
            0x800D7378 => {
                p.cycles += 3;
                p.r[2] = if (p.r[18] as i32) < (p.r[22] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D703C } else { 0x800D7384 };
                if b_taken { return; }
            }
            0x800D7384 => {
                p.cycles += 2;
                let b_taken = (p.r[30] as i32) <= 0;
                p.r[18] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800D7618 } else { 0x800D738C };
                if b_taken { return; }
            }
            0x800D738C => {
                p.cycles += 1;
                p.r[22] = 0u32 | 0x1;
                p.pc = 0x800D7390;
            }
            0x800D7390 => {
                p.cycles += 2;
                p.r[31] = 0x800D7398;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8011CB70;
                return;
            }
            0x800D7398 => {
                p.cycles += 3;
                p.r[19] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800D73A4;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8011D0EC;
                return;
            }
            0x800D73A4 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000008));
                                let b_taken = p.r[3] != 0u32;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D73C4 } else { 0x800D73B4 };
                if b_taken { return; }
            }
            0x800D73B4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000006C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D7608 } else { 0x800D73C4 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d73c4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D73C4 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000118));
                p.r[2] = p.r[2] ^ 0xF0;
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                let b_taken = p.r[3] == p.r[21];
                p.r[5] = p.r[2] & 0x19;
                p.pc = if b_taken { 0x800D7608 } else { 0x800D73E0 };
                if b_taken { return; }
            }
            0x800D73E0 => {
                p.cycles += 12;
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000A8));
                p.r[2] = p.r[10].wrapping_add(0x00000001);
                p.r[7] = p.r[2].wrapping_add(p.r[5]);
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[19].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[19].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x800D7414 } else { 0x800D7410 };
            }
            0x800D7410 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x800D7414;
            }
            0x800D7414 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D7424 } else { 0x800D7420 };
            }
            0x800D7420 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D7424;
            }
            0x800D7424 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800D7434 } else { 0x800D7430 };
            }
            0x800D7430 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800D7434;
            }
            0x800D7434 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D7470 } else { 0x800D7440 };
            }
            0x800D7440 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D745C } else { 0x800D7458 };
            }
            0x800D7458 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D745C;
            }
            0x800D745C => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D7518 } else { 0x800D7468 };
                if b_taken { return; }
            }
            0x800D7468 => {
                p.cycles += 2;
                p.pc = 0x800D7498;
            }
            0x800D7470 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D748C } else { 0x800D7488 };
            }
            0x800D7488 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D748C;
            }
            0x800D748C => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D7518 } else { 0x800D7498 };
                if b_taken { return; }
            }
            0x800D7498 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[19].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D74B8 } else { 0x800D74B4 };
            }
            0x800D74B4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D74B8;
            }
            0x800D74B8 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800D74C8 } else { 0x800D74C4 };
            }
            0x800D74C4 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800D74C8;
            }
            0x800D74C8 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D74E4 } else { 0x800D74D4 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d74d4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D74D4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800D74F4;
            }
            0x800D74E4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800D74F4;
            }
            0x800D74F4 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D7500 } else { 0x800D74FC };
            }
            0x800D74FC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D7500;
            }
            0x800D7500 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0xE;
                p.pc = if b_taken { 0x800D7544 } else { 0x800D7510 };
            }
            0x800D7510 => {
                p.cycles += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x800D760C;
                return;
            }
            0x800D7518 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D7534 } else { 0x800D7530 };
            }
            0x800D7530 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D7534;
            }
            0x800D7534 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xE;
                p.pc = if b_taken { 0x800D7608 } else { 0x800D7544 };
                if b_taken { return; }
            }
            0x800D7544 => {
                p.cycles += 2;
                let b_taken = p.r[20] != p.r[2];
                p.r[2] = 0u32 | 0xF;
                p.pc = if b_taken { 0x800D7588 } else { 0x800D754C };
            }
            0x800D754C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000079)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x12C;
                p.pc = if b_taken { 0x800D7580 } else { 0x800D755C };
            }
            0x800D755C => {
                p.cycles += 7;
                p.w8(p.r[16].wrapping_add(0x00000079), p.r[22] as u8);
                p.w16(p.r[16].wrapping_add(0x00000516), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x00000518), p.r[22] as u16);
                p.w16(p.r[16].wrapping_add(0x0000051A), 0u32 as u16);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[31] = 0x800D7578;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80124C00;
                return;
            }
            0x800D7578 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0xF;
                p.pc = 0x800D7588;
            }
            0x800D7580 => {
                p.cycles += 2;
                p.w16(p.r[16].wrapping_add(0x00000516), p.r[2] as u16);
                p.r[2] = 0u32 | 0xF;
                p.pc = 0x800D7588;
            }
            0x800D7588 => {
                p.cycles += 2;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = 0u32 | 0x2F;
                p.pc = if b_taken { 0x800D7598 } else { 0x800D7590 };
            }
            0x800D7590 => {
                p.cycles += 2;
                let b_taken = p.r[20] != p.r[2];
                p.r[2] = 0u32 | 0x14;
                p.pc = if b_taken { 0x800D75E8 } else { 0x800D7598 };
                if b_taken { return; }
            }
            0x800D7598 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000086)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D75E0 } else { 0x800D75A8 };
                if b_taken { return; }
            }
            0x800D75A8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000008D)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D75E0 } else { 0x800D75B8 };
                if b_taken { return; }
            }
            0x800D75B8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000008F)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0x0000073C);
                p.pc = if b_taken { 0x800D75E0 } else { 0x800D75C8 };
                if b_taken { return; }
            }
            0x800D75C8 => {
                p.cycles += 5;
                p.r[5] = 0u32 | 0x1;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[16].wrapping_add(0x00000086), p.r[2] as u8);
                p.r[31] = 0x800D75DC;
                p.pc = 0x80111D84;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

