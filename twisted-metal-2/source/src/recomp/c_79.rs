// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8014F058 {
        if v_pc >= 0x8014E130 && v_pc <= 0x8014E338 { f_8014e130(p); return; }
        if v_pc >= 0x8014E3E0 && v_pc <= 0x8014E614 { f_8014e3e0(p); return; }
        if v_pc >= 0x8014E618 && v_pc <= 0x8014E85C { f_8014e618(p); return; }
        if v_pc >= 0x8014E870 && v_pc <= 0x8014EB14 { f_8014e870(p); return; }
        if v_pc >= 0x8014EB2C && v_pc <= 0x8014ECBC { f_8014eb2c(p); return; }
        if v_pc >= 0x8014ECC8 && v_pc <= 0x8014EDFC { f_8014ecc8(p); return; }
        if v_pc >= 0x8014EE10 && v_pc <= 0x8014EEF4 { f_8014ee10(p); return; }
        if v_pc >= 0x8014EF00 && v_pc <= 0x8014F010 { f_8014ef00(p); return; }
    } else {
        if v_pc >= 0x8014F058 && v_pc <= 0x8014F22C { f_8014f058(p); return; }
        if v_pc >= 0x8014F244 && v_pc <= 0x8014F424 { f_8014f244(p); return; }
        if v_pc >= 0x8014F430 && v_pc <= 0x8014F57C { f_8014f430(p); return; }
        if v_pc >= 0x8014F5BC && v_pc <= 0x8014F71C { f_8014f5bc(p); return; }
        if v_pc >= 0x8014F730 && v_pc <= 0x8014F888 { f_8014f730(p); return; }
        if v_pc >= 0x8014F890 && v_pc <= 0x8014FA10 { f_8014f890(p); return; }
        if v_pc >= 0x8014FA1C && v_pc <= 0x8014FB9C { f_8014fa1c(p); return; }
        if v_pc >= 0x8014FBA8 && v_pc <= 0x8014FD5C { f_8014fba8(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_8014e130(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014E130 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[31] = 0x8014E144;
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.pc = 0x8014E008;
                return;
            }
            0x8014E144 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[4] as i32) <= 0;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8014E17C } else { 0x8014E150 };
            }
            0x8014E150 => {
                p.cycles += 11;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w8(p.r[16].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000003)) as u32;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w8(p.r[16].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000008);
                p.pc = if b_taken { 0x8014E150 } else { 0x8014E17C };
                if p.cycles >= p.next_event { return; }
            }
            0x8014E17C => {
                p.cycles += 6;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014E194 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[10] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[7].wrapping_add(0u32);
                p.r[2] = if (p.r[10] as i32) < 10 { 1 } else { 0 };
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = if b_taken { 0x8014E210 } else { 0x8014E1C8 };
            }
            0x8014E1C8 => {
                p.cycles += 18;
                p.r[3] = p.r[10] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000000)) as u32;
                                p.w8(p.r[17].wrapping_add(0x0000000C), p.r[2] as u8);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[17].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[17].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000003)) as u32;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[5].wrapping_add(0x00000012), p.r[2] as u16);
                p.pc = 0x8014E49C;
                return;
            }
            0x8014E210 => {
                p.cycles += 3;
                p.r[2] = if (p.r[10] as i32) < 100 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x66660000;
                p.pc = if b_taken { 0x8014E2F4 } else { 0x8014E21C };
            }
            0x8014E21C => {
                p.cycles += 29;
                p.r[2] = p.r[2] | 0x6667;
                p.op_mult(p.r[10], p.r[2]);
                p.r[2] = ((p.r[10] as i32) >> 31) as u32;
                p.r[11] = p.hi;
                p.r[3] = ((p.r[11] as i32) >> 2) as u32;
                p.r[16] = p.r[3].wrapping_sub(p.r[2]);
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.r[3] = p.r[6] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000000)) as u32;
                                p.w8(p.r[17].wrapping_add(0x0000000C), p.r[2] as u8);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[17].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000002)) as u32;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[17].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[2] = p.r[6] << 2;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00000003)) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = p.r[2] << 1;
                p.r[16] = p.r[10].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] & 0xFF;
                p.w16(p.r[17].wrapping_add(0x00000012), p.r[3] as u16);
                p.r[31] = 0x8014E290;
                p.pc = 0x80144BA0;
                return;
            }
            0x8014E290 => {
                p.cycles += 25;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[3] = p.r[16] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[19]);
                p.w16(p.r[17].wrapping_add(0x0000001C), p.r[2] as u16);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000000)) as u32;
                                p.w8(p.r[17].wrapping_add(0x00000020), p.r[2] as u8);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[17].wrapping_add(0x00000021), p.r[2] as u8);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[17].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000003)) as u32;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[5] = p.r[17].wrapping_add(0x00000014);
                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[17].wrapping_add(0x00000026), p.r[2] as u16);
                p.pc = 0x8014E49C;
                return;
            }
            0x8014E2F4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[10] as i32) < 1000 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x51EB0000;
                p.pc = if b_taken { 0x8014E338 } else { 0x8014E300 };
            }
            0x8014E300 => {
                p.cycles += 14;
                p.r[2] = 0x10620000;
                p.r[2] = p.r[2] | 0x4DD3;
                p.op_mult(p.r[10], p.r[2]);
                p.r[2] = ((p.r[10] as i32) >> 31) as u32;
                p.r[11] = p.hi;
                p.r[3] = ((p.r[11] as i32) >> 6) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = p.r[3] << 5;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[10] = p.r[10].wrapping_sub(p.r[2]);
                p.r[2] = 0x51EB0000;
                p.pc = 0x8014E338;
            }
            0x8014E338 => {
                p.cycles += 42;
                p.r[2] = p.r[2] | 0x851F;
                p.op_mult(p.r[10], p.r[2]);
                p.r[9] = ((p.r[10] as i32) >> 31) as u32;
                p.r[2] = p.hi;
                p.r[2] = ((p.r[2] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[9]);
                p.r[7] = p.r[2] << 3;
                p.r[7] = p.r[7].wrapping_add(p.r[19]);
                p.r[3] = p.r8(p.r[7].wrapping_add(0x00000000)) as u32;
                p.r[8] = 0x66660000;
                p.r[8] = p.r[8] | 0x6667;
                p.op_mult(p.r[10], p.r[8]);
                p.w8(p.r[17].wrapping_add(0x0000000C), p.r[3] as u8);
                p.r[3] = p.r8(p.r[7].wrapping_add(0x00000001)) as u32;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.w8(p.r[17].wrapping_add(0x0000000D), p.r[3] as u8);
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[6] = p.r8(p.r[7].wrapping_add(0x00000002)) as u32;
                p.r[3] = p.r[3] << 2;
                p.r[12] = p.hi;
                p.r[3] = p.r[10].wrapping_sub(p.r[3]);
                p.r[6] = p.r[6] & 0xFF;
                p.op_mult(p.r[3], p.r[8]);
                p.w16(p.r[17].wrapping_add(0x00000010), p.r[6] as u16);
                p.r[6] = p.r8(p.r[7].wrapping_add(0x00000003)) as u32;
                p.r[2] = ((p.r[12] as i32) >> 2) as u32;
                p.r[18] = p.r[2].wrapping_sub(p.r[9]);
                p.r[2] = p.r[18] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.r[2] = p.r[2] << 1;
                p.r[18] = p.r[10].wrapping_sub(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[6] = p.r[6] & 0xFF;
                p.w16(p.r[17].wrapping_add(0x00000012), p.r[6] as u16);
                p.r[8] = p.hi;
                p.r[16] = ((p.r[8] as i32) >> 2) as u32;
                p.r[31] = 0x8014E3E0;
                p.r[16] = p.r[16].wrapping_sub(p.r[3]);
                p.pc = 0x80144BA0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014e3e0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014E3E0 => {
                p.cycles += 24;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000010)) as u32;
                p.r[16] = p.r[16] << 3;
                p.r[16] = p.r[16].wrapping_add(p.r[19]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[17].wrapping_add(0x0000001C), p.r[2] as u16);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                                p.w8(p.r[17].wrapping_add(0x00000020), p.r[2] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[17].wrapping_add(0x00000021), p.r[2] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[17].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000003)) as u32;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[5] = p.r[17].wrapping_add(0x00000014);
                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[17].wrapping_add(0x00000026), p.r[2] as u16);
                p.r[31] = 0x8014E440;
                p.pc = 0x80144BA0;
                return;
            }
            0x8014E440 => {
                p.cycles += 23;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000001C)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000024)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[3] = p.r[18] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[19]);
                p.w16(p.r[17].wrapping_add(0x00000030), p.r[2] as u16);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000000)) as u32;
                                p.w8(p.r[17].wrapping_add(0x00000034), p.r[2] as u8);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[17].wrapping_add(0x00000035), p.r[2] as u8);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[17].wrapping_add(0x00000038), p.r[2] as u16);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000003)) as u32;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[5] = p.r[17].wrapping_add(0x00000028);
                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[17].wrapping_add(0x0000003A), p.r[2] as u16);
                p.pc = 0x8014E49C;
            }
            0x8014E49C => {
                p.cycles += 2;
                p.r[31] = 0x8014E4A4;
                p.pc = 0x80144BA0;
                return;
            }
            0x8014E4A4 => {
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
            0x8014E4C8 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.r[31] = 0x8014E4DC;
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x8013E8B0;
                return;
            }
            0x8014E4DC => {
                p.cycles += 11;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[2] = p.r16(p.r[29].wrapping_add(0x0000001C)) as u32;
                p.r[3] = p.r16(p.r[29].wrapping_add(0x0000001E)) as u32;
                p.r[6] = p.r16(p.r[29].wrapping_add(0x00000020)) as u32;
                p.r[7] = p.r16(p.r[29].wrapping_add(0x00000022)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[2] as u16);
                p.w16(p.r[29].wrapping_add(0x00000012), p.r[3] as u16);
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[6] as u16);
                p.r[31] = 0x8014E508;
                p.w16(p.r[29].wrapping_add(0x00000016), p.r[7] as u16);
                p.pc = 0x801416F4;
                return;
            }
            0x8014E508 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = p.r[2] >> 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x8014E548 } else { 0x8014E520 };
            }
            0x8014E520 => {
                p.cycles += 10;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000028)) as u32;
                p.r[3] = p.r16(p.r[29].wrapping_add(0x0000002A)) as u32;
                p.r[6] = p.r16(p.r[29].wrapping_add(0x0000002C)) as u32;
                p.r[7] = p.r16(p.r[29].wrapping_add(0x0000002E)) as u32;
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[2] as u16);
                p.w16(p.r[29].wrapping_add(0x00000012), p.r[3] as u16);
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[6] as u16);
                p.r[31] = 0x8014E548;
                p.w16(p.r[29].wrapping_add(0x00000016), p.r[7] as u16);
                p.pc = 0x801416F4;
                return;
            }
            0x8014E548 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014E558 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                let b_taken = p.r[16] != 0u32;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.pc = if b_taken { 0x8014E584 } else { 0x8014E57C };
            }
            0x8014E57C => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014E648;
                return;
            }
            0x8014E584 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[2] = 0x50530000;
                p.r[2] = p.r[2] | 0x5854;
                let b_taken = p.r[3] == p.r[2];
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8014E5B0 } else { 0x8014E598 };
            }
            0x8014E598 => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000FDC);
                p.r[31] = 0x8014E5A8;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFC);
                p.pc = 0x801388A8;
                return;
            }
            0x8014E5A8 => {
                p.cycles += 2;
                p.r[31] = 0x8014E5B0;
                p.r[4] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80138848;
                return;
            }
            0x8014E5B0 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[2] = 0u32 | 0x43;
                let b_taken = p.r[3] == p.r[2];
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8014E5EC } else { 0x8014E5C0 };
            }
            0x8014E5C0 => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00001008);
                p.r[31] = 0x8014E5D0;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFC);
                p.pc = 0x801388A8;
                return;
            }
            0x8014E5D0 => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00001038);
                p.r[31] = 0x8014E5E4;
                p.r[6] = 0u32 | 0x43;
                p.pc = 0x801388A8;
                return;
            }
            0x8014E5E4 => {
                p.cycles += 2;
                p.r[31] = 0x8014E5EC;
                p.r[4] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80138848;
                return;
            }
            0x8014E5EC => {
                p.cycles += 10;
                p.r[20] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.r[19] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r[19] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[18] = p.r32(p.r[16].wrapping_add(0x00000000));
                let b_taken = (p.r[19] as i32) <= 0;
                p.r[2] = p.r[20].wrapping_add(0u32);
                p.pc = if b_taken { 0x8014E648 } else { 0x8014E614 };
                if b_taken { return; }
            }
            0x8014E614 => {
                p.cycles += 1;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.pc = 0x8014E618;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014e618(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014E618 => {
                p.cycles += 2;
                p.r[31] = 0x8014E620;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8014E4C8;
                return;
            }
            0x8014E620 => {
                p.cycles += 8;
                p.r[2] = p.r[18] >> 2;
                p.r[2] = p.r[2] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[18] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8014E618 } else { 0x8014E640 };
                if p.cycles >= p.next_event { return; }
            }
            0x8014E640 => {
                p.cycles += 2;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFC);
                p.r[2] = p.r[20].wrapping_add(0u32);
                p.pc = 0x8014E648;
            }
            0x8014E648 => {
                p.cycles += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014E66C => {
                p.cycles += 28;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000394));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000720));
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000394));
                p.r[8] = p.r32(p.r[28].wrapping_add(0x0000038C));
                p.r[9] = p.r32(p.r[28].wrapping_add(0x00000390));
                p.r[19] = 0x801A0000;
                p.r[19] = p.r[19].wrapping_add(0x00004A58);
                p.r[2] = 0x801A0000;
                p.r[2] = p.r[2].wrapping_add(0x00004A80);
                p.w32(p.r[3].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = 0x801A0000;
                p.r[2] = p.r[2].wrapping_add(0x00004728);
                p.w32(p.r[3].wrapping_add(0x0000001C), p.r[8]);
                p.w32(p.r[3].wrapping_add(0x00000020), p.r[2]);
                p.w32(p.r[3].wrapping_add(0x000000B4), p.r[19]);
                p.w32(p.r[3].wrapping_add(0x000000C4), p.r[9]);
                p.r[31] = 0x8014E6DC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[10]);
                p.pc = 0x8014FAB0;
                return;
            }
            0x8014E6DC => {
                p.cycles += 5;
                p.r[2] = 0x801A0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00004A54)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x8014E6FC } else { 0x8014E6F0 };
            }
            0x8014E6F0 => {
                p.cycles += 3;
                p.r[5] = p.r[4].wrapping_add(0x000000A8);
                p.r[31] = 0x8014E6FC;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8014E824;
                return;
            }
            0x8014E6FC => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000394));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000B0));
                                let b_taken = p.r[2] == 0u32;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8014E768 } else { 0x8014E714 };
            }
            0x8014E714 => {
                p.cycles += 2;
                p.r[18] = 0u32 | 0x8;
                p.r[16] = p.r[19].wrapping_add(0u32);
                p.pc = 0x8014E71C;
            }
            0x8014E71C => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != p.r[18];
                p.pc = if b_taken { 0x8014E74C } else { 0x8014E734 };
            }
            0x8014E734 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.r[5] = p.r8(p.r[2].wrapping_add(0x0000000B)) as u32;
                p.r[4] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[31] = 0x8014E74C;
                p.pc = 0x80151F90;
                return;
            }
            0x8014E74C => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000394));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000B0));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if p.r[17] < p.r[2] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8014E71C } else { 0x8014E768 };
                if p.cycles >= p.next_event { return; }
            }
            0x8014E768 => {
                p.cycles += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014E788 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[28].wrapping_add(0x00000720), p.r[4]);
                p.r[4] = 0x801A0000;
                p.r[4] = p.r[4].wrapping_add(0x00004A80);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[1] = 0x801A0000;
                p.w8(p.r[1].wrapping_add(0x00004A54), 0u32 as u8);
                p.r[31] = 0x8014E7AC;
                p.pc = 0x8014E9B0;
                return;
            }
            0x8014E7AC => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014E7BC => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x0000038C), p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014E7C8 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000390), p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014E7D4 => {
                p.cycles += 20;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[1] = 0x801A0000;
                p.w16(p.r[1].wrapping_add(0x00004A48), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000002)) as u32;
                p.r[1] = 0x801A0000;
                p.w16(p.r[1].wrapping_add(0x00004A4A), p.r[2] as u16);
                p.r[3] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                p.r[2] = 0u32 | 0x1;
                p.r[1] = 0x801A0000;
                p.w32(p.r[1].wrapping_add(0x00004A50), p.r[5]);
                p.r[1] = 0x801A0000;
                p.w8(p.r[1].wrapping_add(0x00004A54), p.r[2] as u8);
                p.r[1] = 0x801A0000;
                p.w8(p.r[1].wrapping_add(0x00004A55), p.r[6] as u8);
                p.r[1] = 0x801A0000;
                p.w16(p.r[1].wrapping_add(0x00004A56), p.r[7] as u16);
                p.r[1] = 0x801A0000;
                p.w16(p.r[1].wrapping_add(0x00004A4C), p.r[3] as u16);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014E824 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB8);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.r[19] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x000000B4));
                p.r[20] = p.r[5].wrapping_add(0u32);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[18] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8014E984 } else { 0x8014E85C };
                if b_taken { return; }
            }
            0x8014E85C => {
                p.cycles += 5;
                p.r[17] = 0x801A0000;
                p.r[17] = p.r[17].wrapping_add(0x00004A48);
                p.r[22] = p.r[17].wrapping_add(0x00000002);
                p.r[21] = p.r[17].wrapping_add(0x00000004);
                p.r[16] = p.r[6].wrapping_add(0u32);
                p.pc = 0x8014E870;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014e870(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014E870 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[18] << 3;
                p.pc = if b_taken { 0x8014E970 } else { 0x8014E880 };
            }
            0x8014E880 => {
                p.cycles += 5;
                p.r[5] = p.r[5].wrapping_add(0x000000B8);
                p.r[4] = p.r[19].wrapping_add(0x00000080);
                p.r[5] = p.r[19].wrapping_add(p.r[5]);
                p.r[31] = 0x8014E894;
                p.r[6] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x80154380;
                return;
            }
            0x8014E894 => {
                p.cycles += 27;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[3] = p.r32(p.r[20].wrapping_add(0x00000000));
                p.r[4] = (p.r16(p.r[17].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.op_mult(p.r[2], p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[3] = p.r32(p.r[20].wrapping_add(0x00000004));
                p.r[4] = (p.r16(p.r[17].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[6] = p.lo;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                                p.op_mult(p.r[2], p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[3] = p.r32(p.r[20].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[4] = (p.r16(p.r[17].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[5] = p.lo;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                                p.op_mult(p.r[2], p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r[6].wrapping_add(p.r[5]);
                p.r[3] = p.lo;
                p.r[3] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8014E904 } else { 0x8014E900 };
            }
            0x8014E900 => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                p.pc = 0x8014E904;
            }
            0x8014E904 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8014E970 } else { 0x8014E918 };
            }
            0x8014E918 => {
                p.cycles += 22;
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000018), 0u32);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000022), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x00000020), 0u32 as u16);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000D)) as u32;
                                p.w16(p.r[16].wrapping_add(0x0000001C), p.r[2] as u16);
                p.r[2] = (p.r16(p.r[17].wrapping_add(0x00000000)) as i16 as i32) as u32;
                                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = (p.r16(p.r[22].wrapping_add(0x00000000)) as i16 as i32) as u32;
                                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = (p.r16(p.r[21].wrapping_add(0x00000000)) as i16 as i32) as u32;
                                p.w32(p.r[16].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000008));
                                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x8014E970;
            }
            0x8014E970 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x000000B4));
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000020);
                p.pc = if b_taken { 0x8014E870 } else { 0x8014E984 };
                if p.cycles >= p.next_event { return; }
            }
            0x8014E984 => {
                p.cycles += 11;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[29] = p.r[29].wrapping_add(0x00000048);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014E9B0 => {
                p.cycles += 44;
                p.r[2] = 0x80150000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFEA74);
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFEB00);
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFEBD0);
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFEE18);
                p.w32(p.r[4].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFEC70);
                p.w32(p.r[4].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFECD0);
                p.w32(p.r[4].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFEA74);
                p.w32(p.r[4].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFEA74);
                p.w32(p.r[4].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFED88);
                p.w32(p.r[4].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFEDE0);
                p.w32(p.r[4].wrapping_add(0x00000024), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFEA74);
                p.w32(p.r[4].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFEE50);
                p.w32(p.r[4].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFEEC0);
                p.w32(p.r[4].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFEA74);
                p.w32(p.r[4].wrapping_add(0x00000034), p.r[2]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014EA60 => {
                p.cycles += 5;
                p.w32(p.r[16].wrapping_add(0x000000CC), p.r[31]);
                p.r[15] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[14] = p.r[16].wrapping_add(0x000000D0);
                p.r[24] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014EAC4;
            }
            0x8014EA74 => {
                p.cycles += 3;
                p.r[24] = p.r[24].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[24] as i32) < 0;
                p.r[17] = if p.r[24] < 0x00000021 { 1 } else { 0 };
                p.pc = if b_taken { 0x8014EAC4 } else { 0x8014EA80 };
            }
            0x8014EA80 => {
                p.cycles += 2;
                let b_taken = p.r[17] == 0u32;
                p.pc = if b_taken { 0x8014EAA8 } else { 0x8014EA88 };
            }
            0x8014EA88 => {
                p.cycles += 8;
                p.r[14] = p.r[14].wrapping_add(0xFFFFFFE8);
                p.r[8] = p.r32(p.r[14].wrapping_add(0x00000000));
                p.r[9] = p.r32(p.r[14].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[14].wrapping_add(0x00000008));
                p.r[11] = p.r32(p.r[14].wrapping_add(0x0000000C));
                p.r[12] = p.r32(p.r[14].wrapping_add(0x00000010));
                p.r[13] = p.r32(p.r[14].wrapping_add(0x00000014));
                p.pc = 0x8014EAC4;
            }
            0x8014EAA8 => {
                p.cycles += 7;
                p.r[15] = p.r[15].wrapping_add(0xFFFFFFE8);
                p.r[8] = p.r32(p.r[15].wrapping_add(0x00000000));
                p.r[9] = p.r32(p.r[15].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[15].wrapping_add(0x00000008));
                p.r[11] = p.r32(p.r[15].wrapping_add(0x0000000C));
                p.r[12] = p.r32(p.r[15].wrapping_add(0x00000010));
                p.r[13] = p.r32(p.r[15].wrapping_add(0x00000014));
                p.pc = 0x8014EAC4;
            }
            0x8014EAC4 => {
                p.cycles += 3;
                p.r[18] = p.r32(p.r[16].wrapping_add(0x000000BC));
                let b_taken = (p.r[24] as i32) < 0;
                p.pc = if b_taken { 0x8014EF2C } else { 0x8014EAD0 };
                if b_taken { return; }
            }
            0x8014EAD0 => {
                p.cycles += 2;
                let b_taken = (p.r[18] as i32) <= 0;
                p.pc = if b_taken { 0x8014EF2C } else { 0x8014EAD8 };
                if b_taken { return; }
            }
            0x8014EAD8 => {
                p.cycles += 5;
                p.r[18] = p.r8(p.r[8].wrapping_add(0x00000000)) as u32;
                p.r[19] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[20] = if p.r[18] < 0x0000000D { 1 } else { 0 };
                let b_taken = p.r[20] == 0u32;
                p.r[18] = p.r[18] << 2;
                p.pc = if b_taken { 0x8014EA74 } else { 0x8014EAEC };
                if p.cycles >= p.next_event { return; }
            }
            0x8014EAEC => {
                p.cycles += 5;
                p.r[18] = p.r[19].wrapping_add(p.r[18]);
                p.r[18] = p.r32(p.r[18].wrapping_add(0x00000000));
                                let j_tgt = p.r[18];
                p.pc = j_tgt;
                return;
            }
            0x8014EB00 => {
                p.cycles += 5;
                p.r[17] = p.r8(p.r[8].wrapping_add(0x00000015)) as u32;
                p.r[18] = p.r8(p.r[8].wrapping_add(0x00000014)) as u32;
                p.r[19] = p.r[17] & 0x1;
                let b_taken = p.r[19] != 0u32;
                p.r[20] = p.r[17] & 0x4;
                p.pc = if b_taken { 0x8014EA74 } else { 0x8014EB14 };
                if p.cycles >= p.next_event { return; }
            }
            0x8014EB14 => {
                p.cycles += 6;
                p.r[21] = p.r32(p.r[8].wrapping_add(0x00000010));
                p.r[22] = p.r[8].wrapping_add(0x00000004);
                p.r[3] = 0u32 | 0xB504;
                p.r[23] = if (p.r[21] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[23] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8014EB90 } else { 0x8014EB2C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014eb2c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014EB2C => {
                p.cycles += 21;
                p.r[23] = p.r32(p.r[22].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[22].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[22].wrapping_add(0x00000008));
                p.r[23] = p.r[23].wrapping_sub(p.r[9]);
                p.r[3] = p.r[3].wrapping_sub(p.r[10]);
                p.r[4] = p.r[4].wrapping_sub(p.r[11]);
                p.gte.write_data(9, p.r[23]);
                p.gte.write_data(10, p.r[3]);
                p.gte.write_data(11, p.r[4]);
                p.gte.execute(0x4AA00428);
                p.op_mult(p.r[21], p.r[21]);
                p.r[23] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[3] = p.lo;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.r[4] = p.gte.read_data(25);
                p.r[5] = p.gte.read_data(26);
                p.r[6] = p.gte.read_data(27);
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.r[6] = p.r[6].wrapping_add(p.r[4]);
                let b_taken = (p.r[6] as i32) < 0;
                p.r[3] = p.r[23].wrapping_add(p.r[3]);
                p.pc = if b_taken { 0x8014EB90 } else { 0x8014EB80 };
            }
            0x8014EB80 => {
                p.cycles += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[6] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x8014EB90 } else { 0x8014EB8C };
            }
            0x8014EB8C => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x8014EB90;
            }
            0x8014EB90 => {
                p.cycles += 3;
                p.r[23] = p.r[2] | p.r[20];
                let b_taken = p.r[23] == 0u32;
                p.r[22] = p.r[8].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x8014EA74 } else { 0x8014EB9C };
                if b_taken { return; }
            }
            0x8014EB9C => {
                p.cycles += 4;
                p.r[19] = p.r16(p.r[8].wrapping_add(0x00000002)) as u32;
                p.r[20] = p.r8(p.r[8].wrapping_add(0x00000016)) as u32;
                let b_taken = p.r[19] == 0u32;
                p.pc = if b_taken { 0x8014EBB4 } else { 0x8014EBAC };
            }
            0x8014EBAC => {
                p.cycles += 2;
                p.r[19] = p.r[19] << 16;
                p.r[13] = p.r[19] | p.r[20];
                p.pc = 0x8014EBB4;
            }
            0x8014EBB4 => {
                p.cycles += 2;
                let b_taken = (p.r[18] as i32) <= 0;
                p.r[4] = p.r32(p.r[22].wrapping_add(0x00000000));
                p.pc = if b_taken { 0x8014EA74 } else { 0x8014EBBC };
                if b_taken { return; }
            }
            0x8014EBBC => {
                p.cycles += 3;
                p.r[18] = p.r[18].wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x8014EBC8;
                p.pc = 0x8014EF3C;
                return;
            }
            0x8014EBC8 => {
                p.cycles += 2;
                p.r[22] = p.r[22].wrapping_add(0x00000004);
                p.pc = 0x8014EBB4;
                if p.cycles >= p.next_event { return; }
            }
            0x8014EBD0 => {
                p.cycles += 22;
                p.r[17] = p.r32(p.r[8].wrapping_add(0x00000004));
                p.r[18] = p.r32(p.r[8].wrapping_add(0x00000008));
                p.r[19] = p.r32(p.r[8].wrapping_add(0x0000000C));
                p.r[17] = p.r[17].wrapping_sub(p.r[9]);
                p.r[18] = p.r[18].wrapping_sub(p.r[10]);
                p.r[19] = p.r[19].wrapping_sub(p.r[11]);
                p.r[20] = p.r[12] >> 16;
                p.r[17] = ((p.r[17] as i32) >> (p.r[20] & 31)) as u32;
                p.r[18] = ((p.r[18] as i32) >> (p.r[20] & 31)) as u32;
                p.r[19] = ((p.r[19] as i32) >> (p.r[20] & 31)) as u32;
                p.gte.write_data(9, p.r[17]);
                p.gte.write_data(10, p.r[18]);
                p.gte.write_data(11, p.r[19]);
                p.gte.execute(0x4AA00428);
                p.r[18] = p.r32(p.r[8].wrapping_add(0x00000010));
                p.r[19] = p.r[8].wrapping_add(0x00000014);
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[17] = p.gte.read_data(25);
                p.r[20] = p.gte.read_data(26);
                p.r[21] = p.gte.read_data(27);
                p.r[17] = p.r[17].wrapping_add(p.r[20]);
                p.r[17] = p.r[17].wrapping_add(p.r[21]);
                p.pc = 0x8014EC28;
            }
            0x8014EC28 => {
                p.cycles += 3;
                p.r[18] = p.r[18].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[18] as i32) <= 0;
                p.pc = if b_taken { 0x8014EC68 } else { 0x8014EC34 };
            }
            0x8014EC34 => {
                p.cycles += 7;
                p.r[22] = p.r32(p.r[19].wrapping_add(0x00000000));
                                p.r[20] = p.r32(p.r[22].wrapping_add(0x00000004));
                p.r[21] = p.r32(p.r[22].wrapping_add(0x00000000));
                p.r[20] = if p.r[17] < p.r[20] { 1 } else { 0 };
                let b_taken = p.r[20] != 0u32;
                p.r[19] = p.r[19].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8014EC28 } else { 0x8014EC50 };
                if p.cycles >= p.next_event { return; }
            }
            0x8014EC50 => {
                p.cycles += 3;
                p.r[21] = if p.r[17] < p.r[21] { 1 } else { 0 };
                let b_taken = p.r[21] == 0u32;
                p.pc = if b_taken { 0x8014EC28 } else { 0x8014EC5C };
                if p.cycles >= p.next_event { return; }
            }
            0x8014EC5C => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[22].wrapping_add(0x00000008));
                p.r[31] = 0x8014EC68;
                p.pc = 0x8014EF3C;
                return;
            }
            0x8014EC68 => {
                p.cycles += 2;
                p.pc = 0x8014EA74;
                return;
            }
            0x8014EC70 => {
                p.cycles += 5;
                p.r[17] = p.r8(p.r[8].wrapping_add(0x00000013)) as u32;
                p.r[18] = p.r8(p.r[8].wrapping_add(0x00000012)) as u32;
                p.r[19] = p.r[17] & 0x1;
                let b_taken = p.r[19] != 0u32;
                p.pc = if b_taken { 0x8014EA74 } else { 0x8014EC84 };
                if b_taken { return; }
            }
            0x8014EC84 => {
                p.cycles += 10;
                p.r[20] = p.r32(p.r[8].wrapping_add(0x00000004));
                p.r[21] = p.r32(p.r[8].wrapping_add(0x00000008));
                p.r[22] = p.r32(p.r[8].wrapping_add(0x0000000C));
                p.r[9] = p.r[9].wrapping_sub(p.r[20]);
                p.r[10] = p.r[10].wrapping_sub(p.r[21]);
                p.r[11] = p.r[11].wrapping_sub(p.r[22]);
                p.r[19] = p.r16(p.r[8].wrapping_add(0x00000002)) as u32;
                p.r[20] = p.r16(p.r[8].wrapping_add(0x00000010)) as u32;
                let b_taken = p.r[19] == 0u32;
                p.r[22] = p.r[8].wrapping_add(0x00000014);
                p.pc = if b_taken { 0x8014ECB4 } else { 0x8014ECAC };
            }
            0x8014ECAC => {
                p.cycles += 2;
                p.r[19] = p.r[19] << 16;
                p.r[13] = p.r[19] | p.r[20];
                p.pc = 0x8014ECB4;
            }
            0x8014ECB4 => {
                p.cycles += 2;
                let b_taken = (p.r[18] as i32) <= 0;
                p.r[4] = p.r32(p.r[22].wrapping_add(0x00000000));
                p.pc = if b_taken { 0x8014EA74 } else { 0x8014ECBC };
                if b_taken { return; }
            }
            0x8014ECBC => {
                p.cycles += 3;
                p.r[18] = p.r[18].wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x8014ECC8;
                p.pc = 0x8014EF3C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014ecc8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014ECC8 => {
                p.cycles += 2;
                p.r[22] = p.r[22].wrapping_add(0x00000004);
                p.pc = 0x8014ECB4;
                return;
            }
            0x8014ECD0 => {
                p.cycles += 5;
                p.r[17] = p.r8(p.r[8].wrapping_add(0x00000027)) as u32;
                p.r[18] = p.r8(p.r[8].wrapping_add(0x00000026)) as u32;
                p.r[19] = p.r[17] & 0x1;
                let b_taken = p.r[19] != 0u32;
                p.pc = if b_taken { 0x8014EA74 } else { 0x8014ECE4 };
                if b_taken { return; }
            }
            0x8014ECE4 => {
                p.cycles += 19;
                p.r[20] = p.r32(p.r[8].wrapping_add(0x00000018));
                p.r[21] = p.r32(p.r[8].wrapping_add(0x0000001C));
                p.r[22] = p.r32(p.r[8].wrapping_add(0x00000020));
                p.r[4] = p.r[9].wrapping_sub(p.r[20]);
                p.r[5] = p.r[10].wrapping_sub(p.r[21]);
                p.r[6] = p.r[11].wrapping_sub(p.r[22]);
                p.r[20] = p.r[8].wrapping_add(0x00000004);
                p.r[19] = p.r32(p.r[20].wrapping_add(0x00000000));
                p.r[21] = p.r32(p.r[20].wrapping_add(0x00000004));
                p.r[22] = p.r32(p.r[20].wrapping_add(0x00000008));
                p.r[23] = p.r32(p.r[20].wrapping_add(0x0000000C));
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000010));
                p.gte.write_ctrl(0, p.r[19]);
                p.gte.write_ctrl(1, p.r[21]);
                p.gte.write_ctrl(2, p.r[22]);
                p.gte.write_ctrl(3, p.r[23]);
                p.gte.write_ctrl(4, p.r[2]);
                p.r[31] = 0x8014ED30;
                p.r[23] = p.r[8].wrapping_add(0x00000004);
                p.pc = 0x8014EF98;
                return;
            }
            0x8014ED30 => {
                p.cycles += 13;
                p.r[9] = p.r[2].wrapping_add(0u32);
                p.r[10] = p.r[3].wrapping_add(0u32);
                p.r[11] = p.r[7].wrapping_add(0u32);
                p.r[19] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[22] = p.r[12] & 0xFFFF;
                p.r[21] = p.r[22] << 2;
                p.r[21] = p.r[21].wrapping_add(p.r[19]);
                p.w32(p.r[21].wrapping_add(0x00000000), p.r[20]);
                p.r[12] = p.r[12].wrapping_add(0x00000001);
                p.r[19] = p.r16(p.r[8].wrapping_add(0x00000002)) as u32;
                p.r[20] = p.r16(p.r[8].wrapping_add(0x00000024)) as u32;
                let b_taken = p.r[19] == 0u32;
                p.r[22] = p.r[8].wrapping_add(0x00000028);
                p.pc = if b_taken { 0x8014ED6C } else { 0x8014ED64 };
            }
            0x8014ED64 => {
                p.cycles += 2;
                p.r[19] = p.r[19] << 16;
                p.r[13] = p.r[19] | p.r[20];
                p.pc = 0x8014ED6C;
            }
            0x8014ED6C => {
                p.cycles += 2;
                let b_taken = (p.r[18] as i32) <= 0;
                p.r[4] = p.r32(p.r[22].wrapping_add(0x00000000));
                p.pc = if b_taken { 0x8014EA74 } else { 0x8014ED74 };
                if b_taken { return; }
            }
            0x8014ED74 => {
                p.cycles += 3;
                p.r[18] = p.r[18].wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x8014ED80;
                p.pc = 0x8014EF3C;
                return;
            }
            0x8014ED80 => {
                p.cycles += 2;
                p.r[22] = p.r[22].wrapping_add(0x00000004);
                p.pc = 0x8014ED6C;
                if p.cycles >= p.next_event { return; }
            }
            0x8014ED88 => {
                p.cycles += 5;
                p.r[17] = p.r8(p.r[8].wrapping_add(0x00000007)) as u32;
                p.r[18] = (p.r8(p.r[8].wrapping_add(0x00000005)) as i8 as i32) as u32;
                p.r[20] = 0u32 | 0x1;
                let b_taken = p.r[17] == p.r[20];
                p.r[19] = 0u32.wrapping_add(0xFFFFFFFE);
                p.pc = if b_taken { 0x8014EA74 } else { 0x8014ED9C };
                if b_taken { return; }
            }
            0x8014ED9C => {
                p.cycles += 3;
                p.r[20] = p.r32(p.r[16].wrapping_add(0x000000C4));
                let b_taken = p.r[19] != p.r[18];
                p.pc = if b_taken { 0x8014EDD0 } else { 0x8014EDA8 };
            }
            0x8014EDA8 => {
                p.cycles += 2;
                let b_taken = p.r[20] != 0u32;
                p.pc = if b_taken { 0x8014EDC0 } else { 0x8014EDB0 };
            }
            0x8014EDB0 => {
                p.cycles += 2;
                p.r[31] = 0x8014EDB8;
                p.pc = 0x8014F750;
                return;
            }
            0x8014EDB8 => {
                p.cycles += 2;
                p.pc = 0x8014EA74;
                return;
            }
            0x8014EDC0 => {
                p.cycles += 2;
                p.r[31] = 0x8014EDC8;
                p.pc = 0x8014F8C8;
                return;
            }
            0x8014EDC8 => {
                p.cycles += 2;
                p.pc = 0x8014EA74;
                return;
            }
            0x8014EDD0 => {
                p.cycles += 2;
                p.r[31] = 0x8014EDD8;
                p.pc = 0x8014F168;
                return;
            }
            0x8014EDD8 => {
                p.cycles += 2;
                p.pc = 0x8014EA74;
                return;
            }
            0x8014EDE0 => {
                p.cycles += 5;
                p.r[19] = p.r16(p.r[8].wrapping_add(0x00000002)) as u32;
                p.r[20] = p.r16(p.r[8].wrapping_add(0x00000004)) as u32;
                p.r[23] = p.r8(p.r[8].wrapping_add(0x00000007)) as u32;
                let b_taken = p.r[19] == 0u32;
                p.r[22] = p.r[8].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x8014EDFC } else { 0x8014EDF4 };
            }
            0x8014EDF4 => {
                p.cycles += 2;
                p.r[19] = p.r[19] << 16;
                p.r[13] = p.r[19] | p.r[20];
                p.pc = 0x8014EDFC;
            }
            0x8014EDFC => {
                p.cycles += 5;
                p.r[23] = p.r[23] << 2;
                p.r[22] = p.r[22].wrapping_add(p.r[23]);
                p.r[4] = p.r32(p.r[22].wrapping_add(0x00000000));
                p.r[31] = 0x8014EE10;
                p.pc = 0x8014EF3C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014ee10(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014EE10 => {
                p.cycles += 2;
                p.pc = 0x8014EA74;
                return;
            }
            0x8014EE18 => {
                p.cycles += 5;
                p.r[19] = p.r16(p.r[8].wrapping_add(0x00000002)) as u32;
                p.r[20] = p.r16(p.r[8].wrapping_add(0x00000004)) as u32;
                p.r[23] = p.r8(p.r[8].wrapping_add(0x0000000C)) as u32;
                let b_taken = p.r[19] == 0u32;
                p.r[22] = p.r[8].wrapping_add(0x00000020);
                p.pc = if b_taken { 0x8014EE34 } else { 0x8014EE2C };
            }
            0x8014EE2C => {
                p.cycles += 2;
                p.r[19] = p.r[19] << 16;
                p.r[13] = p.r[19] | p.r[20];
                p.pc = 0x8014EE34;
            }
            0x8014EE34 => {
                p.cycles += 5;
                p.r[23] = p.r[23] << 2;
                p.r[22] = p.r[22].wrapping_add(p.r[23]);
                p.r[4] = p.r32(p.r[22].wrapping_add(0x00000000));
                p.r[31] = 0x8014EE48;
                p.pc = 0x8014EF3C;
                return;
            }
            0x8014EE48 => {
                p.cycles += 2;
                p.pc = 0x8014EA74;
                return;
            }
            0x8014EE50 => {
                p.cycles += 6;
                p.r[21] = p.r16(p.r[8].wrapping_add(0x00000002)) as u32;
                p.r[17] = p.r8(p.r[8].wrapping_add(0x00000004)) as u32;
                p.r[20] = p.r8(p.r[8].wrapping_add(0x00000005)) as u32;
                p.r[19] = p.r[17] & 0x1;
                let b_taken = p.r[19] != 0u32;
                p.pc = if b_taken { 0x8014EA74 } else { 0x8014EE68 };
                if b_taken { return; }
            }
            0x8014EE68 => {
                p.cycles += 2;
                let b_taken = p.r[21] == 0u32;
                p.r[21] = p.r[21] << 16;
                p.pc = if b_taken { 0x8014EE74 } else { 0x8014EE70 };
            }
            0x8014EE70 => {
                p.cycles += 1;
                p.r[13] = p.r[21] | p.r[20];
                p.pc = 0x8014EE74;
            }
            0x8014EE74 => {
                p.cycles += 2;
                p.r[18] = p.r[8].wrapping_add(0x00000010);
                p.r[25] = p.r8(p.r[8].wrapping_add(0x00000006)) as u32;
                p.pc = 0x8014EE7C;
            }
            0x8014EE7C => {
                p.cycles += 3;
                p.r[19] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[31] = 0x8014EE88;
                p.pc = 0x8014F9C8;
                return;
            }
            0x8014EE88 => {
                p.cycles += 2;
                let b_taken = p.r[17] != 0u32;
                p.r[4] = p.r32(p.r[8].wrapping_add(0x0000000C));
                p.pc = if b_taken { 0x8014EEA4 } else { 0x8014EE90 };
            }
            0x8014EE90 => {
                p.cycles += 4;
                p.r[25] = p.r[25].wrapping_add(0xFFFFFFFF);
                p.r[18] = p.r[18].wrapping_add(0x00000004);
                let b_taken = (p.r[25] as i32) > 0;
                p.pc = if b_taken { 0x8014EE7C } else { 0x8014EEA0 };
                if p.cycles >= p.next_event { return; }
            }
            0x8014EEA0 => {
                p.cycles += 1;
                p.r[4] = p.r32(p.r[8].wrapping_add(0x00000008));
                p.pc = 0x8014EEA4;
            }
            0x8014EEA4 => {
                p.cycles += 3;
                                let b_taken = p.r[4] == 0u32;
                p.pc = if b_taken { 0x8014EA74 } else { 0x8014EEB0 };
                if b_taken { return; }
            }
            0x8014EEB0 => {
                p.cycles += 2;
                p.r[31] = 0x8014EEB8;
                p.pc = 0x8014EF3C;
                return;
            }
            0x8014EEB8 => {
                p.cycles += 2;
                p.pc = 0x8014EA74;
                return;
            }
            0x8014EEC0 => {
                p.cycles += 5;
                p.r[18] = p.r16(p.r[8].wrapping_add(0x00000004)) as u32;
                p.r[19] = p.r[12] >> 16;
                p.r[20] = p.r[19].wrapping_sub(p.r[18]);
                let b_taken = (p.r[20] as i32) >= 0;
                p.pc = if b_taken { 0x8014EEEC } else { 0x8014EED4 };
            }
            0x8014EED4 => {
                p.cycles += 6;
                p.r[20] = 0u32.wrapping_sub(p.r[20]);
                p.r[9] = p.r[9] << (p.r[20] & 31);
                p.r[10] = p.r[10] << (p.r[20] & 31);
                p.r[11] = p.r[11] << (p.r[20] & 31);
                p.pc = 0x8014EF00;
                return;
            }
            0x8014EEEC => {
                p.cycles += 2;
                let b_taken = (p.r[20] as i32) <= 0;
                p.pc = if b_taken { 0x8014EF00 } else { 0x8014EEF4 };
                if b_taken { return; }
            }
            0x8014EEF4 => {
                p.cycles += 3;
                p.r[9] = ((p.r[9] as i32) >> (p.r[20] & 31)) as u32;
                p.r[10] = ((p.r[10] as i32) >> (p.r[20] & 31)) as u32;
                p.r[11] = ((p.r[11] as i32) >> (p.r[20] & 31)) as u32;
                p.pc = 0x8014EF00;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014ef00(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014EF00 => {
                p.cycles += 5;
                p.r[18] = p.r[18] << 16;
                p.r[12] = p.r[12] & 0xFFFF;
                p.r[12] = p.r[12] | p.r[18];
                p.r[18] = p.r16(p.r[8].wrapping_add(0x00000006)) as u32;
                p.r[19] = p.r[8].wrapping_add(0x00000008);
                p.pc = 0x8014EF14;
            }
            0x8014EF14 => {
                p.cycles += 2;
                let b_taken = (p.r[18] as i32) <= 0;
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.pc = if b_taken { 0x8014EA74 } else { 0x8014EF1C };
                if b_taken { return; }
            }
            0x8014EF1C => {
                p.cycles += 2;
                p.r[31] = 0x8014EF24;
                p.r[18] = p.r[18].wrapping_add(0xFFFFFFFF);
                p.pc = 0x8014EF3C;
                return;
            }
            0x8014EF24 => {
                p.cycles += 2;
                p.r[19] = p.r[19].wrapping_add(0x00000004);
                p.pc = 0x8014EF14;
                if p.cycles >= p.next_event { return; }
            }
            0x8014EF2C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[16].wrapping_add(0x000000CC));
                                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014EF3C => {
                p.cycles += 3;
                p.r[3] = if p.r[24] < 0x00000021 { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.w32(p.r[14].wrapping_add(0x00000000), p.r[4]);
                p.pc = if b_taken { 0x8014EF78 } else { 0x8014EF48 };
            }
            0x8014EF48 => {
                p.cycles += 9;
                p.w32(p.r[15].wrapping_add(0x00000000), p.r[4]);
                p.w32(p.r[15].wrapping_add(0x00000004), p.r[9]);
                p.w32(p.r[15].wrapping_add(0x00000008), p.r[10]);
                p.w32(p.r[15].wrapping_add(0x0000000C), p.r[11]);
                p.w32(p.r[15].wrapping_add(0x00000010), p.r[12]);
                p.w32(p.r[15].wrapping_add(0x00000014), p.r[13]);
                p.r[3] = if p.r[24] < 0x000000C8 { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.r[15] = p.r[15].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x8014EF90 } else { 0x8014EF6C };
            }
            0x8014EF6C => {
                p.cycles += 3;
                p.r[15] = p.r[15].wrapping_add(0xFFFFFFE8);
                p.r[24] = p.r[24].wrapping_add(0xFFFFFFFF);
                p.pc = 0x8014EF90;
            }
            0x8014EF78 => {
                p.cycles += 6;
                p.w32(p.r[14].wrapping_add(0x00000004), p.r[9]);
                p.w32(p.r[14].wrapping_add(0x00000008), p.r[10]);
                p.w32(p.r[14].wrapping_add(0x0000000C), p.r[11]);
                p.w32(p.r[14].wrapping_add(0x00000010), p.r[12]);
                p.w32(p.r[14].wrapping_add(0x00000014), p.r[13]);
                p.r[14] = p.r[14].wrapping_add(0x00000018);
                p.pc = 0x8014EF90;
            }
            0x8014EF90 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[24] = p.r[24].wrapping_add(0x00000001);
                p.pc = j_tgt;
                return;
            }
            0x8014EF98 => {
                p.cycles += 5;
                p.w32(p.r[16].wrapping_add(0x00000024), p.r[4]);
                p.w32(p.r[16].wrapping_add(0x00000028), p.r[5]);
                p.w32(p.r[16].wrapping_add(0x0000002C), p.r[6]);
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[2] = ((p.r[4] as i32) >> 15) as u32;
                p.pc = if b_taken { 0x8014EFC4 } else { 0x8014EFAC };
            }
            0x8014EFAC => {
                p.cycles += 6;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.r[2] = ((p.r[4] as i32) >> 15) as u32;
                p.r[4] = p.r[4] & 0x7FFF;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x8014EFC8;
            }
            0x8014EFC4 => {
                p.cycles += 1;
                p.r[4] = p.r[4] & 0x7FFF;
                p.pc = 0x8014EFC8;
            }
            0x8014EFC8 => {
                p.cycles += 2;
                let b_taken = (p.r[5] as i32) >= 0;
                p.r[3] = ((p.r[5] as i32) >> 15) as u32;
                p.pc = if b_taken { 0x8014EFE8 } else { 0x8014EFD0 };
            }
            0x8014EFD0 => {
                p.cycles += 6;
                p.r[5] = 0u32.wrapping_sub(p.r[5]);
                p.r[3] = ((p.r[5] as i32) >> 15) as u32;
                p.r[5] = p.r[5] & 0x7FFF;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.r[5] = 0u32.wrapping_sub(p.r[5]);
                p.pc = 0x8014EFEC;
            }
            0x8014EFE8 => {
                p.cycles += 1;
                p.r[5] = p.r[5] & 0x7FFF;
                p.pc = 0x8014EFEC;
            }
            0x8014EFEC => {
                p.cycles += 2;
                let b_taken = (p.r[6] as i32) >= 0;
                p.r[7] = ((p.r[6] as i32) >> 15) as u32;
                p.pc = if b_taken { 0x8014F00C } else { 0x8014EFF4 };
            }
            0x8014EFF4 => {
                p.cycles += 6;
                p.r[6] = 0u32.wrapping_sub(p.r[6]);
                p.r[7] = ((p.r[6] as i32) >> 15) as u32;
                p.r[6] = p.r[6] & 0x7FFF;
                p.r[7] = 0u32.wrapping_sub(p.r[7]);
                p.r[6] = 0u32.wrapping_sub(p.r[6]);
                p.pc = 0x8014F010;
            }
            0x8014F00C => {
                p.cycles += 1;
                p.r[6] = p.r[6] & 0x7FFF;
                p.pc = 0x8014F010;
            }
            0x8014F010 => {
                p.cycles += 18;
                p.gte.write_data(9, p.r[2]);
                p.gte.write_data(10, p.r[3]);
                p.gte.write_data(11, p.r[7]);
                                p.gte.execute(0x4A41E012);
                p.r[28] = p.r32(p.r[23].wrapping_add(0x00000000));
                p.r[29] = p.r32(p.r[23].wrapping_add(0x00000004));
                p.r[30] = p.r32(p.r[23].wrapping_add(0x00000008));
                p.r[2] = p.gte.read_data(25);
                p.r[3] = p.gte.read_data(26);
                p.r[7] = p.gte.read_data(27);
                p.gte.write_data(9, p.r[4]);
                p.gte.write_data(10, p.r[5]);
                p.gte.write_data(11, p.r[6]);
                                p.gte.execute(0x4A49E012);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8014F068 } else { 0x8014F058 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014f058(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014F058 => {
                p.cycles += 4;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8014F06C;
            }
            0x8014F068 => {
                p.cycles += 1;
                p.r[2] = p.r[2] << 3;
                p.pc = 0x8014F06C;
            }
            0x8014F06C => {
                p.cycles += 2;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8014F084 } else { 0x8014F074 };
            }
            0x8014F074 => {
                p.cycles += 4;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8014F088;
            }
            0x8014F084 => {
                p.cycles += 1;
                p.r[3] = p.r[3] << 3;
                p.pc = 0x8014F088;
            }
            0x8014F088 => {
                p.cycles += 2;
                let b_taken = (p.r[7] as i32) >= 0;
                p.pc = if b_taken { 0x8014F0A0 } else { 0x8014F090 };
            }
            0x8014F090 => {
                p.cycles += 4;
                p.r[7] = 0u32.wrapping_sub(p.r[7]);
                p.r[7] = p.r[7] << 3;
                p.r[7] = 0u32.wrapping_sub(p.r[7]);
                p.pc = 0x8014F0A4;
            }
            0x8014F0A0 => {
                p.cycles += 1;
                p.r[7] = p.r[7] << 3;
                p.pc = 0x8014F0A4;
            }
            0x8014F0A4 => {
                p.cycles += 10;
                p.r[4] = p.gte.read_data(25);
                p.r[5] = p.gte.read_data(26);
                p.r[6] = p.gte.read_data(27);
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[3] = p.r[5].wrapping_add(p.r[3]);
                p.r[7] = p.r[6].wrapping_add(p.r[7]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000028));
                let j_tgt = p.r[31];
                p.r[6] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.pc = j_tgt;
                return;
            }
            0x8014F0CC => {
                p.cycles += 39;
                p.r[2] = (p.r16(p.r[4].wrapping_add(0x00000006)) as i16 as i32) as u32;
                p.r[3] = (p.r16(p.r[4].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[3] = p.r[3] & 0xFFFF;
                p.r[3] = p.r[3] | p.r[2];
                p.gte.write_ctrl(0, p.r[3]);
                p.r[2] = (p.r16(p.r[4].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[3] = (p.r16(p.r[4].wrapping_add(0x0000000C)) as i16 as i32) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[3] = p.r[3] & 0xFFFF;
                p.r[3] = p.r[3] | p.r[2];
                p.gte.write_ctrl(1, p.r[3]);
                p.r[2] = (p.r16(p.r[4].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                p.r[3] = (p.r16(p.r[4].wrapping_add(0x00000008)) as i16 as i32) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[3] = p.r[3] & 0xFFFF;
                p.r[3] = p.r[3] | p.r[2];
                p.gte.write_ctrl(2, p.r[3]);
                p.r[2] = (p.r16(p.r[4].wrapping_add(0x0000000A)) as i16 as i32) as u32;
                p.r[3] = (p.r16(p.r[4].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[3] = p.r[3] & 0xFFFF;
                p.r[3] = p.r[3] | p.r[2];
                p.gte.write_ctrl(3, p.r[3]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000010));
                                p.gte.write_ctrl(4, p.r[2]);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000000)); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                                p.gte.execute(0x4A486012);
                p.r[28] = p.r32(p.r[23].wrapping_add(0x00000000));
                p.r[29] = p.r32(p.r[23].wrapping_add(0x00000004));
                p.r[30] = p.r32(p.r[23].wrapping_add(0x00000008));
                p.r[2] = p.gte.read_data(25);
                p.r[3] = p.gte.read_data(26);
                p.r[7] = p.gte.read_data(27);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014F168 => {
                p.cycles += 4;
                p.w32(p.r[16].wrapping_add(0x000000C8), p.r[31]);
                p.r[17] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[18] = p.r32(p.r[16].wrapping_add(0x00000018));
                p.r[25] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.pc = 0x8014F178;
            }
            0x8014F178 => {
                p.cycles += 2;
                let b_taken = (p.r[17] as i32) <= 0;
                p.r[21] = p.r[12] & 0xFFFF;
                p.pc = if b_taken { 0x8014F6A8 } else { 0x8014F180 };
                if b_taken { return; }
            }
            0x8014F180 => {
                p.cycles += 4;
                p.r[19] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[20] = p.r32(p.r[16].wrapping_add(0x00000008));
                let b_taken = p.r[19] != 0u32;
                p.r[4] = p.r[20].wrapping_add(0x00000080);
                p.pc = if b_taken { 0x8014F698 } else { 0x8014F190 };
                if b_taken { return; }
            }
            0x8014F190 => {
                p.cycles += 3;
                p.r[5] = p.r[25].wrapping_add(0u32);
                p.r[31] = 0x8014F19C;
                p.r[23] = p.r[20].wrapping_add(0x000000A8);
                p.pc = 0x8014F0CC;
                return;
            }
            0x8014F19C => {
                p.cycles += 9;
                p.r[28] = p.r[2].wrapping_add(p.r[28]);
                p.r[29] = p.r[3].wrapping_add(p.r[29]);
                p.r[30] = p.r[7].wrapping_add(p.r[30]);
                p.w32(p.r[16].wrapping_add(0x00000030), p.r[28]);
                p.w32(p.r[16].wrapping_add(0x00000034), p.r[29]);
                p.w32(p.r[16].wrapping_add(0x00000038), p.r[30]);
                p.r[22] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[31] = 0x8014F1C0;
                p.r[23] = p.r[16].wrapping_add(0x0000001C);
                p.pc = 0x8014F6B8;
                return;
            }
            0x8014F1C0 => {
                p.cycles += 19;
                p.r[4] = p.r[2].wrapping_add(p.r[9]);
                p.r[5] = p.r[3].wrapping_add(p.r[10]);
                p.r[6] = p.r[7].wrapping_add(p.r[11]);
                p.w32(p.r[16].wrapping_add(0x0000003C), p.r[4]);
                p.w32(p.r[16].wrapping_add(0x00000040), p.r[5]);
                p.w32(p.r[16].wrapping_add(0x00000044), p.r[6]);
                p.r[20] = p.r[8].wrapping_add(0x00000010);
                p.r[22] = p.r32(p.r[20].wrapping_add(0x00000000));
                p.r[23] = p.r32(p.r[20].wrapping_add(0x00000004));
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[20].wrapping_add(0x0000000C));
                p.r[7] = p.r32(p.r[20].wrapping_add(0x00000010));
                p.gte.write_ctrl(0, p.r[22]);
                p.gte.write_ctrl(1, p.r[23]);
                p.gte.write_ctrl(2, p.r[2]);
                p.gte.write_ctrl(3, p.r[3]);
                p.gte.write_ctrl(4, p.r[7]);
                p.r[31] = 0x8014F20C;
                p.r[23] = p.r[8].wrapping_add(0x00000024);
                p.pc = 0x8014EF98;
                return;
            }
            0x8014F20C => {
                p.cycles += 4;
                p.r[20] = p.r[2].wrapping_add(p.r[28]);
                p.w32(p.r[16].wrapping_add(0x00000048), p.r[20]);
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[21] = p.r[3].wrapping_add(p.r[29]);
                p.pc = if b_taken { 0x8014F698 } else { 0x8014F21C };
                if b_taken { return; }
            }
            0x8014F21C => {
                p.cycles += 2;
                let b_taken = (p.r[21] as i32) <= 0;
                p.r[22] = p.r[7].wrapping_add(p.r[30]);
                p.pc = if b_taken { 0x8014F698 } else { 0x8014F224 };
                if b_taken { return; }
            }
            0x8014F224 => {
                p.cycles += 2;
                let b_taken = (p.r[22] as i32) <= 0;
                p.pc = if b_taken { 0x8014F698 } else { 0x8014F22C };
                if b_taken { return; }
            }
            0x8014F22C => {
                p.cycles += 6;
                p.r[20] = p.r8(p.r[8].wrapping_add(0x00000004)) as u32;
                p.w32(p.r[16].wrapping_add(0x0000004C), p.r[21]);
                p.w32(p.r[16].wrapping_add(0x00000050), p.r[22]);
                p.r[21] = if p.r[20] < 0x00000004 { 1 } else { 0 };
                let b_taken = p.r[21] != 0u32;
                p.r[23] = p.r[8].wrapping_add(0x00000030);
                p.pc = if b_taken { 0x8014F2AC } else { 0x8014F244 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014f244(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014F244 => {
                p.cycles += 12;
                p.r[2] = p.r32(p.r[23].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[23].wrapping_add(0x00000004));
                p.r[7] = p.r32(p.r[23].wrapping_add(0x00000008));
                p.r[29] = p.r32(p.r[23].wrapping_add(0x0000000C));
                p.r[28] = p.r32(p.r[23].wrapping_add(0x00000010));
                p.gte.write_ctrl(0, p.r[2]);
                p.gte.write_ctrl(1, p.r[3]);
                p.gte.write_ctrl(2, p.r[7]);
                p.gte.write_ctrl(3, p.r[29]);
                p.gte.write_ctrl(4, p.r[28]);
                p.r[31] = 0x8014F274;
                p.r[23] = p.r[8].wrapping_add(0x00000044);
                p.pc = 0x8014EF98;
                return;
            }
            0x8014F274 => {
                p.cycles += 4;
                p.r[21] = p.r[2].wrapping_add(p.r[28]);
                p.w32(p.r[16].wrapping_add(0x00000054), p.r[21]);
                let b_taken = (p.r[21] as i32) <= 0;
                p.r[23] = if p.r[20] < 0x00000005 { 1 } else { 0 };
                p.pc = if b_taken { 0x8014F698 } else { 0x8014F284 };
                if b_taken { return; }
            }
            0x8014F284 => {
                p.cycles += 2;
                let b_taken = p.r[23] != 0u32;
                p.r[22] = p.r[3].wrapping_add(p.r[29]);
                p.pc = if b_taken { 0x8014F2AC } else { 0x8014F28C };
            }
            0x8014F28C => {
                p.cycles += 3;
                p.w32(p.r[16].wrapping_add(0x00000058), p.r[22]);
                let b_taken = (p.r[22] as i32) <= 0;
                p.r[23] = if p.r[20] < 0x00000006 { 1 } else { 0 };
                p.pc = if b_taken { 0x8014F698 } else { 0x8014F298 };
                if b_taken { return; }
            }
            0x8014F298 => {
                p.cycles += 2;
                let b_taken = p.r[23] != 0u32;
                p.r[22] = p.r[7].wrapping_add(p.r[30]);
                p.pc = if b_taken { 0x8014F2AC } else { 0x8014F2A0 };
            }
            0x8014F2A0 => {
                p.cycles += 3;
                p.w32(p.r[16].wrapping_add(0x0000005C), p.r[22]);
                let b_taken = (p.r[22] as i32) <= 0;
                p.pc = if b_taken { 0x8014F698 } else { 0x8014F2AC };
                if b_taken { return; }
            }
            0x8014F2AC => {
                p.cycles += 4;
                p.r[20] = (p.r8(p.r[8].wrapping_add(0x00000005)) as i8 as i32) as u32;
                                let b_taken = (p.r[20] as i32) < 0;
                p.r[21] = p.r[20] << 1;
                p.pc = if b_taken { 0x8014F2F0 } else { 0x8014F2BC };
            }
            0x8014F2BC => {
                p.cycles += 6;
                p.r[21] = p.r[21].wrapping_add(p.r[20]);
                p.r[21] = p.r[21] << 1;
                p.r[21] = p.r[21].wrapping_add(p.r[8]);
                p.r[22] = if (p.r[20] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[22] == 0u32;
                p.r[23] = p.r[21].wrapping_add(0x0000001E);
                p.pc = if b_taken { 0x8014F2D8 } else { 0x8014F2D4 };
            }
            0x8014F2D4 => {
                p.cycles += 1;
                p.r[23] = p.r[21].wrapping_add(0x00000010);
                p.pc = 0x8014F2D8;
            }
            0x8014F2D8 => {
                p.cycles += 6;
                p.w32(p.r[16].wrapping_add(0x00000060), p.r[23]);
                p.r[21] = p.r[16].wrapping_add(0x00000048);
                p.r[22] = p.r[20] << 2;
                p.r[22] = p.r[22].wrapping_add(p.r[21]);
                p.w32(p.r[16].wrapping_add(0x00000064), p.r[22]);
                p.pc = 0x8014F4A8;
                return;
            }
            0x8014F2F0 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x000000A4));
                p.r[23] = p.r32(p.r[16].wrapping_add(0x000000A8));
                p.r[31] = 0x8014F300;
                p.r[5] = p.r[25].wrapping_add(0u32);
                p.pc = 0x8014F0CC;
                return;
            }
            0x8014F300 => {
                p.cycles += 13;
                p.r[20] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[28] = p.r[2].wrapping_add(p.r[28]);
                p.r[21] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[29] = p.r[3].wrapping_add(p.r[29]);
                p.r[22] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[30] = p.r[7].wrapping_add(p.r[30]);
                p.r[2] = p.r[28].wrapping_sub(p.r[20]);
                p.r[3] = p.r[29].wrapping_sub(p.r[21]);
                p.r[7] = p.r[30].wrapping_sub(p.r[22]);
                p.r[21] = p.r[12] & 0xFFFF;
                p.r[22] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[31] = 0x8014F334;
                p.r[23] = p.r[16].wrapping_add(0x0000001C);
                p.pc = 0x8014F6B8;
                return;
            }
            0x8014F334 => {
                p.cycles += 19;
                p.r[20] = p.r32(p.r[16].wrapping_add(0x0000003C));
                p.r[21] = p.r32(p.r[16].wrapping_add(0x00000040));
                p.r[22] = p.r32(p.r[16].wrapping_add(0x00000044));
                p.r[4] = p.r[2].wrapping_add(p.r[20]);
                p.r[5] = p.r[3].wrapping_add(p.r[21]);
                p.r[6] = p.r[7].wrapping_add(p.r[22]);
                p.r[20] = p.r[8].wrapping_add(0x00000010);
                p.r[22] = p.r32(p.r[20].wrapping_add(0x00000000));
                p.r[23] = p.r32(p.r[20].wrapping_add(0x00000004));
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[20].wrapping_add(0x0000000C));
                p.r[7] = p.r32(p.r[20].wrapping_add(0x00000010));
                p.gte.write_ctrl(0, p.r[22]);
                p.gte.write_ctrl(1, p.r[23]);
                p.gte.write_ctrl(2, p.r[2]);
                p.gte.write_ctrl(3, p.r[3]);
                p.gte.write_ctrl(4, p.r[7]);
                p.r[31] = 0x8014F380;
                p.r[23] = p.r[8].wrapping_add(0x00000024);
                p.pc = 0x8014EF98;
                return;
            }
            0x8014F380 => {
                p.cycles += 10;
                p.r[20] = p.r[2].wrapping_add(p.r[28]);
                p.w32(p.r[16].wrapping_add(0x00000030), p.r[20]);
                p.r[21] = p.r[3].wrapping_add(p.r[29]);
                p.w32(p.r[16].wrapping_add(0x00000034), p.r[21]);
                p.r[2] = p.r8(p.r[8].wrapping_add(0x00000004)) as u32;
                p.r[22] = p.r[7].wrapping_add(p.r[30]);
                p.w32(p.r[16].wrapping_add(0x00000038), p.r[22]);
                p.r[2] = if p.r[2] < 0x00000004 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[23] = p.r[8].wrapping_add(0x00000030);
                p.pc = if b_taken { 0x8014F3F0 } else { 0x8014F3A8 };
            }
            0x8014F3A8 => {
                p.cycles += 12;
                p.r[2] = p.r32(p.r[23].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[23].wrapping_add(0x00000004));
                p.r[7] = p.r32(p.r[23].wrapping_add(0x00000008));
                p.r[29] = p.r32(p.r[23].wrapping_add(0x0000000C));
                p.r[28] = p.r32(p.r[23].wrapping_add(0x00000010));
                p.gte.write_ctrl(0, p.r[2]);
                p.gte.write_ctrl(1, p.r[3]);
                p.gte.write_ctrl(2, p.r[7]);
                p.gte.write_ctrl(3, p.r[29]);
                p.gte.write_ctrl(4, p.r[28]);
                p.r[31] = 0x8014F3D8;
                p.r[23] = p.r[8].wrapping_add(0x00000044);
                p.pc = 0x8014EF98;
                return;
            }
            0x8014F3D8 => {
                p.cycles += 6;
                p.r[2] = p.r[2].wrapping_add(p.r[28]);
                p.w32(p.r[16].wrapping_add(0x0000003C), p.r[2]);
                p.r[3] = p.r[3].wrapping_add(p.r[29]);
                p.w32(p.r[16].wrapping_add(0x00000040), p.r[3]);
                p.r[7] = p.r[7].wrapping_add(p.r[30]);
                p.w32(p.r[16].wrapping_add(0x00000044), p.r[7]);
                p.pc = 0x8014F3F0;
            }
            0x8014F3F0 => {
                p.cycles += 6;
                p.r[23] = p.r8(p.r[8].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[2] = p.r[23].wrapping_add(0u32);
                p.r[22] = p.r[16].wrapping_add(0x00000030);
                p.r[5] = 0x7FFF0000;
                p.r[4] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8014F408;
            }
            0x8014F408 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                let b_taken = (p.r[23] as i32) <= 0;
                p.r[20] = p.r32(p.r[22].wrapping_add(0x00000000));
                p.pc = if b_taken { 0x8014F43C } else { 0x8014F414 };
                if b_taken { return; }
            }
            0x8014F414 => {
                p.cycles += 4;
                p.r[21] = p.r32(p.r[22].wrapping_add(0x00000018));
                p.r[22] = p.r[22].wrapping_add(0x00000004);
                let b_taken = (p.r[20] as i32) > 0;
                p.r[23] = p.r[23].wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8014F408 } else { 0x8014F424 };
                if p.cycles >= p.next_event { return; }
            }
            0x8014F424 => {
                p.cycles += 3;
                p.r[6] = if (p.r[21] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[6] == 0u32;
                p.pc = if b_taken { 0x8014F408 } else { 0x8014F430 };
                if !b_taken { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014f430(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014F430 => {
                p.cycles += 3;
                p.r[5] = p.r[21].wrapping_add(0u32);
                p.r[4] = p.r[3].wrapping_add(0u32);
                p.pc = 0x8014F408;
                return;
            }
            0x8014F43C => {
                p.cycles += 2;
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[5] = 0x7FFF0000;
                p.pc = if b_taken { 0x8014F474 } else { 0x8014F444 };
            }
            0x8014F444 => {
                p.cycles += 2;
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[22] = p.r[16].wrapping_add(0x00000030);
                p.pc = 0x8014F44C;
            }
            0x8014F44C => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[20] = p.r32(p.r[22].wrapping_add(0x00000000));
                p.pc = if b_taken { 0x8014F474 } else { 0x8014F458 };
            }
            0x8014F458 => {
                p.cycles += 4;
                p.r[22] = p.r[22].wrapping_add(0x00000004);
                p.r[6] = if (p.r[20] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[6] == 0u32;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8014F44C } else { 0x8014F468 };
                if p.cycles >= p.next_event { return; }
            }
            0x8014F468 => {
                p.cycles += 3;
                p.r[5] = p.r[20].wrapping_add(0u32);
                p.r[4] = p.r[3].wrapping_add(0u32);
                p.pc = 0x8014F44C;
                if p.cycles >= p.next_event { return; }
            }
            0x8014F474 => {
                p.cycles += 7;
                p.r[21] = p.r[4] << 1;
                p.r[21] = p.r[21].wrapping_add(p.r[4]);
                p.r[21] = p.r[21] << 1;
                p.r[21] = p.r[21].wrapping_add(p.r[8]);
                p.r[22] = if (p.r[4] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[22] == 0u32;
                p.r[23] = p.r[21].wrapping_add(0x0000001E);
                p.pc = if b_taken { 0x8014F494 } else { 0x8014F490 };
            }
            0x8014F490 => {
                p.cycles += 1;
                p.r[23] = p.r[21].wrapping_add(0x00000010);
                p.pc = 0x8014F494;
            }
            0x8014F494 => {
                p.cycles += 5;
                p.w32(p.r[16].wrapping_add(0x00000060), p.r[23]);
                p.r[21] = p.r[16].wrapping_add(0x00000048);
                p.r[22] = p.r[4] << 2;
                p.r[22] = p.r[22].wrapping_add(p.r[21]);
                p.w32(p.r[16].wrapping_add(0x00000064), p.r[22]);
                p.pc = 0x8014F4A8;
            }
            0x8014F4A8 => {
                p.cycles += 6;
                p.r[19] = p.r32(p.r[16].wrapping_add(0x00000064));
                p.r[20] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[21] = p.r[12] >> 16;
                p.r[21] = p.r[21].wrapping_sub(p.r[20]);
                let b_taken = (p.r[21] as i32) >= 0;
                p.r[22] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.pc = if b_taken { 0x8014F4CC } else { 0x8014F4C0 };
            }
            0x8014F4C0 => {
                p.cycles += 3;
                p.r[21] = 0u32.wrapping_sub(p.r[21]);
                p.r[22] = p.r[22] << (p.r[21] & 31);
                p.pc = 0x8014F4D8;
            }
            0x8014F4CC => {
                p.cycles += 2;
                let b_taken = p.r[21] == 0u32;
                p.pc = if b_taken { 0x8014F4D8 } else { 0x8014F4D4 };
            }
            0x8014F4D4 => {
                p.cycles += 1;
                p.r[22] = ((p.r[22] as i32) >> (p.r[21] & 31)) as u32;
                p.pc = 0x8014F4D8;
            }
            0x8014F4D8 => {
                p.cycles += 5;
                p.r[19] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[20] = p.r32(p.r[18].wrapping_add(0x00000010));
                p.r[21] = 0u32 | 0x1;
                let b_taken = p.r[19] != p.r[21];
                p.r[23] = if (p.r[22] as i32) < (p.r[20] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x8014F4F4 } else { 0x8014F4EC };
            }
            0x8014F4EC => {
                p.cycles += 2;
                let b_taken = p.r[23] != 0u32;
                p.pc = if b_taken { 0x8014F698 } else { 0x8014F4F4 };
                if b_taken { return; }
            }
            0x8014F4F4 => {
                p.cycles += 13;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000AC));
                p.w32(p.r[18].wrapping_add(0x00000000), p.r[21]);
                p.w32(p.r[18].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[18].wrapping_add(0x00000010), p.r[22]);
                p.r[19] = p.r[12] & 0xFFFF;
                p.r[21] = p.r32(p.r[16].wrapping_add(0x00000060));
                p.r[19] = p.r[19].wrapping_add(0xFFFFFFFF);
                p.r[2] = (p.r16(p.r[21].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[3] = (p.r16(p.r[21].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[4] = (p.r16(p.r[21].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[20] = p.r[19] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[20]);
                p.pc = 0x8014F528;
            }
            0x8014F528 => {
                p.cycles += 2;
                let b_taken = (p.r[19] as i32) < 0;
                p.pc = if b_taken { 0x8014F620 } else { 0x8014F530 };
                if b_taken { return; }
            }
            0x8014F530 => {
                p.cycles += 18;
                p.r[20] = p.r32(p.r[5].wrapping_add(0x00000000));
                                p.r[28] = (p.r16(p.r[20].wrapping_add(0x00000000)) as i16 as i32) as u32;
                                p.op_mult(p.r[28], p.r[2]);
                p.r[28] = p.lo;
                p.r[23] = (p.r16(p.r[20].wrapping_add(0x00000006)) as i16 as i32) as u32;
                                p.op_mult(p.r[23], p.r[3]);
                p.r[23] = p.lo;
                p.r[28] = p.r[23].wrapping_add(p.r[28]);
                p.r[23] = (p.r16(p.r[20].wrapping_add(0x0000000C)) as i16 as i32) as u32;
                                p.op_mult(p.r[23], p.r[4]);
                p.r[23] = p.lo;
                p.r[28] = p.r[28].wrapping_add(p.r[23]);
                let b_taken = (p.r[28] as i32) >= 0;
                p.pc = if b_taken { 0x8014F57C } else { 0x8014F578 };
            }
            0x8014F578 => {
                p.cycles += 1;
                p.r[28] = p.r[28].wrapping_add(0x00000FFF);
                p.pc = 0x8014F57C;
            }
            0x8014F57C => {
                p.cycles += 16;
                p.r[29] = (p.r16(p.r[20].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[28] = ((p.r[28] as i32) >> 12) as u32;
                p.op_mult(p.r[29], p.r[2]);
                p.r[29] = p.lo;
                p.r[23] = (p.r16(p.r[20].wrapping_add(0x00000008)) as i16 as i32) as u32;
                                p.op_mult(p.r[23], p.r[3]);
                p.r[23] = p.lo;
                p.r[29] = p.r[23].wrapping_add(p.r[29]);
                p.r[23] = (p.r16(p.r[20].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                                p.op_mult(p.r[23], p.r[4]);
                p.r[23] = p.lo;
                p.r[29] = p.r[29].wrapping_add(p.r[23]);
                let b_taken = (p.r[29] as i32) >= 0;
                p.pc = if b_taken { 0x8014F5C0 } else { 0x8014F5BC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014f5bc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014F5BC => {
                p.cycles += 1;
                p.r[29] = p.r[29].wrapping_add(0x00000FFF);
                p.pc = 0x8014F5C0;
            }
            0x8014F5C0 => {
                p.cycles += 16;
                p.r[30] = (p.r16(p.r[20].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[29] = ((p.r[29] as i32) >> 12) as u32;
                p.op_mult(p.r[30], p.r[2]);
                p.r[30] = p.lo;
                p.r[23] = (p.r16(p.r[20].wrapping_add(0x0000000A)) as i16 as i32) as u32;
                                p.op_mult(p.r[23], p.r[3]);
                p.r[23] = p.lo;
                p.r[30] = p.r[23].wrapping_add(p.r[30]);
                p.r[23] = (p.r16(p.r[20].wrapping_add(0x00000010)) as i16 as i32) as u32;
                                p.op_mult(p.r[23], p.r[4]);
                p.r[23] = p.lo;
                p.r[30] = p.r[30].wrapping_add(p.r[23]);
                let b_taken = (p.r[30] as i32) >= 0;
                p.pc = if b_taken { 0x8014F604 } else { 0x8014F600 };
            }
            0x8014F600 => {
                p.cycles += 1;
                p.r[30] = p.r[30].wrapping_add(0x00000FFF);
                p.pc = 0x8014F604;
            }
            0x8014F604 => {
                p.cycles += 7;
                p.r[30] = ((p.r[30] as i32) >> 12) as u32;
                p.r[2] = p.r[28].wrapping_add(0u32);
                p.r[3] = p.r[29].wrapping_add(0u32);
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = p.r[5].wrapping_add(0xFFFFFFFC);
                p.r[19] = p.r[19].wrapping_add(0xFFFFFFFF);
                p.pc = 0x8014F528;
                return;
            }
            0x8014F620 => {
                p.cycles += 7;
                p.w32(p.r[18].wrapping_add(0x00000004), p.r[2]);
                p.w32(p.r[18].wrapping_add(0x00000008), p.r[3]);
                p.r[20] = (p.r16(p.r[8].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.w32(p.r[18].wrapping_add(0x0000000C), p.r[4]);
                p.r[23] = p.r8(p.r[8].wrapping_add(0x00000008)) as u32;
                let b_taken = p.r[20] == 0u32;
                p.w32(p.r[18].wrapping_add(0x0000001C), p.r[13]);
                p.pc = if b_taken { 0x8014F64C } else { 0x8014F63C };
            }
            0x8014F63C => {
                p.cycles += 4;
                p.r[21] = p.r8(p.r[8].wrapping_add(0x00000006)) as u32;
                                p.w16(p.r[18].wrapping_add(0x0000001C), p.r[21] as u16);
                p.w16(p.r[18].wrapping_add(0x0000001E), p.r[20] as u16);
                p.pc = 0x8014F64C;
            }
            0x8014F64C => {
                p.cycles += 4;
                p.r[20] = p.r32(p.r[8].wrapping_add(0x0000000C));
                p.w32(p.r[18].wrapping_add(0x00000018), p.r[23]);
                let b_taken = p.r[20] == 0u32;
                p.r[21] = p.r32(p.r[16].wrapping_add(0x000000B0));
                p.pc = if b_taken { 0x8014F698 } else { 0x8014F65C };
            }
            0x8014F65C => {
                p.cycles += 4;
                p.r[22] = p.r32(p.r[16].wrapping_add(0x000000B4));
                p.r[23] = if (p.r[21] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[23] == 0u32;
                p.pc = if b_taken { 0x8014F698 } else { 0x8014F66C };
            }
            0x8014F66C => {
                p.cycles += 2;
                let b_taken = (p.r[21] as i32) <= 0;
                p.r[4] = p.r32(p.r[22].wrapping_add(0x00000000));
                p.pc = if b_taken { 0x8014F688 } else { 0x8014F674 };
            }
            0x8014F674 => {
                p.cycles += 3;
                                let b_taken = p.r[4] == p.r[8];
                p.r[21] = p.r[21].wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8014F698 } else { 0x8014F680 };
            }
            0x8014F680 => {
                p.cycles += 2;
                p.r[22] = p.r[22].wrapping_add(0x00000004);
                p.pc = 0x8014F66C;
                if p.cycles >= p.next_event { return; }
            }
            0x8014F688 => {
                p.cycles += 4;
                p.r[21] = p.r32(p.r[16].wrapping_add(0x000000B0));
                p.w32(p.r[22].wrapping_add(0x00000000), p.r[8]);
                p.r[21] = p.r[21].wrapping_add(0x00000001);
                p.w32(p.r[16].wrapping_add(0x000000B0), p.r[21]);
                p.pc = 0x8014F698;
            }
            0x8014F698 => {
                p.cycles += 4;
                p.r[25] = p.r[25].wrapping_add(0x00000008);
                p.r[17] = p.r[17].wrapping_add(0xFFFFFFFF);
                p.r[18] = p.r[18].wrapping_add(0x00000020);
                p.pc = 0x8014F178;
                return;
            }
            0x8014F6A8 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[16].wrapping_add(0x000000C8));
                                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014F6B8 => {
                p.cycles += 1;
                p.r[20] = p.r[31].wrapping_add(0u32);
                p.pc = 0x8014F6BC;
            }
            0x8014F6BC => {
                p.cycles += 2;
                let b_taken = (p.r[21] as i32) <= 0;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x8014F708 } else { 0x8014F6C4 };
            }
            0x8014F6C4 => {
                p.cycles += 14;
                p.r[6] = p.r32(p.r[22].wrapping_add(0x00000000));
                p.r[5] = p.r[3].wrapping_add(0u32);
                p.r[19] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[30] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[28] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000010));
                p.gte.write_ctrl(0, p.r[19]);
                p.gte.write_ctrl(1, p.r[30]);
                p.gte.write_ctrl(2, p.r[28]);
                p.gte.write_ctrl(3, p.r[2]);
                p.gte.write_ctrl(4, p.r[3]);
                p.r[31] = 0x8014F6FC;
                p.r[6] = p.r[7].wrapping_add(0u32);
                p.pc = 0x8014EF98;
                return;
            }
            0x8014F6FC => {
                p.cycles += 3;
                p.r[21] = p.r[21].wrapping_add(0xFFFFFFFF);
                p.r[22] = p.r[22].wrapping_add(0x00000004);
                p.pc = 0x8014F6BC;
                if p.cycles >= p.next_event { return; }
            }
            0x8014F708 => {
                p.cycles += 5;
                p.r[28] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[19] = p.r[12] >> 16;
                p.r[19] = p.r[19].wrapping_sub(p.r[28]);
                let b_taken = (p.r[19] as i32) >= 0;
                p.pc = if b_taken { 0x8014F730 } else { 0x8014F71C };
                if b_taken { return; }
            }
            0x8014F71C => {
                p.cycles += 5;
                p.r[19] = 0u32.wrapping_sub(p.r[19]);
                p.r[2] = ((p.r[2] as i32) >> (p.r[19] & 31)) as u32;
                p.r[3] = ((p.r[3] as i32) >> (p.r[19] & 31)) as u32;
                p.r[7] = ((p.r[7] as i32) >> (p.r[19] & 31)) as u32;
                p.pc = 0x8014F744;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014f730(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014F730 => {
                p.cycles += 2;
                let b_taken = (p.r[19] as i32) <= 0;
                p.pc = if b_taken { 0x8014F744 } else { 0x8014F738 };
            }
            0x8014F738 => {
                p.cycles += 3;
                p.r[2] = p.r[2] << (p.r[19] & 31);
                p.r[3] = p.r[3] << (p.r[19] & 31);
                p.r[7] = p.r[7] << (p.r[19] & 31);
                p.pc = 0x8014F744;
            }
            0x8014F744 => {
                p.cycles += 3;
                p.r[31] = p.r[20].wrapping_add(0u32);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014F750 => {
                p.cycles += 4;
                p.w32(p.r[16].wrapping_add(0x00000030), p.r[31]);
                p.r[17] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[18] = p.r32(p.r[16].wrapping_add(0x00000018));
                p.r[25] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.pc = 0x8014F760;
            }
            0x8014F760 => {
                p.cycles += 2;
                let b_taken = (p.r[17] as i32) <= 0;
                p.r[21] = p.r[12] & 0xFFFF;
                p.pc = if b_taken { 0x8014F8B8 } else { 0x8014F768 };
                if b_taken { return; }
            }
            0x8014F768 => {
                p.cycles += 4;
                p.r[22] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[20] = p.r32(p.r[16].wrapping_add(0x00000008));
                let b_taken = p.r[22] != 0u32;
                p.r[4] = p.r[20].wrapping_add(0x00000080);
                p.pc = if b_taken { 0x8014F8A8 } else { 0x8014F778 };
                if b_taken { return; }
            }
            0x8014F778 => {
                p.cycles += 3;
                p.r[5] = p.r[25].wrapping_add(0u32);
                p.r[31] = 0x8014F784;
                p.r[23] = p.r[20].wrapping_add(0x000000A8);
                p.pc = 0x8014F0CC;
                return;
            }
            0x8014F784 => {
                p.cycles += 1;
                p.r[22] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.pc = 0x8014F788;
            }
            0x8014F788 => {
                p.cycles += 2;
                let b_taken = (p.r[21] as i32) <= 0;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x8014F7D4 } else { 0x8014F790 };
            }
            0x8014F790 => {
                p.cycles += 14;
                p.r[6] = p.r32(p.r[22].wrapping_add(0x00000000));
                p.r[5] = p.r[3].wrapping_add(0u32);
                p.r[29] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[30] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[28] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000010));
                p.gte.write_ctrl(0, p.r[29]);
                p.gte.write_ctrl(1, p.r[30]);
                p.gte.write_ctrl(2, p.r[28]);
                p.gte.write_ctrl(3, p.r[2]);
                p.gte.write_ctrl(4, p.r[3]);
                p.r[31] = 0x8014F7C8;
                p.r[6] = p.r[7].wrapping_add(0u32);
                p.pc = 0x8014EF98;
                return;
            }
            0x8014F7C8 => {
                p.cycles += 3;
                p.r[21] = p.r[21].wrapping_add(0xFFFFFFFF);
                p.r[22] = p.r[22].wrapping_add(0x00000004);
                p.pc = 0x8014F788;
                if p.cycles >= p.next_event { return; }
            }
            0x8014F7D4 => {
                p.cycles += 16;
                p.r[4] = p.r[2].wrapping_add(p.r[9]);
                p.r[5] = p.r[3].wrapping_add(p.r[10]);
                p.r[6] = p.r[7].wrapping_add(p.r[11]);
                p.r[20] = p.r[8].wrapping_add(0x00000010);
                p.r[22] = p.r32(p.r[20].wrapping_add(0x00000000));
                p.r[23] = p.r32(p.r[20].wrapping_add(0x00000004));
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[20].wrapping_add(0x0000000C));
                p.r[7] = p.r32(p.r[20].wrapping_add(0x00000010));
                p.gte.write_ctrl(0, p.r[22]);
                p.gte.write_ctrl(1, p.r[23]);
                p.gte.write_ctrl(2, p.r[2]);
                p.gte.write_ctrl(3, p.r[3]);
                p.gte.write_ctrl(4, p.r[7]);
                p.r[31] = 0x8014F814;
                p.r[23] = p.r[8].wrapping_add(0x00000024);
                p.pc = 0x8014EF98;
                return;
            }
            0x8014F814 => {
                p.cycles += 3;
                p.r[20] = p.r[2].wrapping_add(p.r[28]);
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[21] = p.r[3].wrapping_add(p.r[29]);
                p.pc = if b_taken { 0x8014F8A8 } else { 0x8014F820 };
                if b_taken { return; }
            }
            0x8014F820 => {
                p.cycles += 2;
                let b_taken = (p.r[21] as i32) <= 0;
                p.r[22] = p.r[7].wrapping_add(p.r[30]);
                p.pc = if b_taken { 0x8014F8A8 } else { 0x8014F828 };
                if b_taken { return; }
            }
            0x8014F828 => {
                p.cycles += 2;
                let b_taken = (p.r[22] as i32) <= 0;
                p.pc = if b_taken { 0x8014F8A8 } else { 0x8014F830 };
                if b_taken { return; }
            }
            0x8014F830 => {
                p.cycles += 5;
                p.r[20] = p.r8(p.r[8].wrapping_add(0x00000004)) as u32;
                                p.r[21] = if p.r[20] < 0x00000004 { 1 } else { 0 };
                let b_taken = p.r[21] != 0u32;
                p.r[23] = p.r[8].wrapping_add(0x00000030);
                p.pc = if b_taken { 0x8014F8A0 } else { 0x8014F844 };
                if b_taken { return; }
            }
            0x8014F844 => {
                p.cycles += 12;
                p.r[2] = p.r32(p.r[23].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[23].wrapping_add(0x00000004));
                p.r[7] = p.r32(p.r[23].wrapping_add(0x00000008));
                p.r[29] = p.r32(p.r[23].wrapping_add(0x0000000C));
                p.r[28] = p.r32(p.r[23].wrapping_add(0x00000010));
                p.gte.write_ctrl(0, p.r[2]);
                p.gte.write_ctrl(1, p.r[3]);
                p.gte.write_ctrl(2, p.r[7]);
                p.gte.write_ctrl(3, p.r[29]);
                p.gte.write_ctrl(4, p.r[28]);
                p.r[31] = 0x8014F874;
                p.r[23] = p.r[8].wrapping_add(0x00000044);
                p.pc = 0x8014EF98;
                return;
            }
            0x8014F874 => {
                p.cycles += 3;
                p.r[21] = p.r[2].wrapping_add(p.r[28]);
                let b_taken = (p.r[21] as i32) <= 0;
                p.r[23] = if p.r[20] < 0x00000005 { 1 } else { 0 };
                p.pc = if b_taken { 0x8014F8A8 } else { 0x8014F880 };
                if b_taken { return; }
            }
            0x8014F880 => {
                p.cycles += 2;
                let b_taken = p.r[23] != 0u32;
                p.r[22] = p.r[3].wrapping_add(p.r[29]);
                p.pc = if b_taken { 0x8014F8A0 } else { 0x8014F888 };
                if b_taken { return; }
            }
            0x8014F888 => {
                p.cycles += 2;
                let b_taken = (p.r[22] as i32) <= 0;
                p.r[23] = if p.r[20] < 0x00000006 { 1 } else { 0 };
                p.pc = if b_taken { 0x8014F8A8 } else { 0x8014F890 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014f890(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014F890 => {
                p.cycles += 2;
                let b_taken = p.r[23] != 0u32;
                p.r[22] = p.r[7].wrapping_add(p.r[30]);
                p.pc = if b_taken { 0x8014F8A0 } else { 0x8014F898 };
            }
            0x8014F898 => {
                p.cycles += 2;
                let b_taken = (p.r[22] as i32) <= 0;
                p.pc = if b_taken { 0x8014F8A8 } else { 0x8014F8A0 };
            }
            0x8014F8A0 => {
                p.cycles += 2;
                p.r[20] = 0u32 | 0x2;
                p.w32(p.r[18].wrapping_add(0x00000000), p.r[20]);
                p.pc = 0x8014F8A8;
            }
            0x8014F8A8 => {
                p.cycles += 4;
                p.r[25] = p.r[25].wrapping_add(0x00000008);
                p.r[17] = p.r[17].wrapping_add(0xFFFFFFFF);
                p.r[18] = p.r[18].wrapping_add(0x00000020);
                p.pc = 0x8014F760;
                return;
            }
            0x8014F8B8 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[16].wrapping_add(0x00000030));
                                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014F8C8 => {
                p.cycles += 17;
                p.w32(p.r[16].wrapping_add(0x00000030), p.r[31]);
                p.r[4] = p.r[9].wrapping_add(0u32);
                p.r[5] = p.r[10].wrapping_add(0u32);
                p.r[6] = p.r[11].wrapping_add(0u32);
                p.r[20] = p.r[8].wrapping_add(0x00000010);
                p.r[22] = p.r32(p.r[20].wrapping_add(0x00000000));
                p.r[23] = p.r32(p.r[20].wrapping_add(0x00000004));
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[20].wrapping_add(0x0000000C));
                p.r[7] = p.r32(p.r[20].wrapping_add(0x00000010));
                p.gte.write_ctrl(0, p.r[22]);
                p.gte.write_ctrl(1, p.r[23]);
                p.gte.write_ctrl(2, p.r[2]);
                p.gte.write_ctrl(3, p.r[3]);
                p.gte.write_ctrl(4, p.r[7]);
                p.r[31] = 0x8014F90C;
                p.r[23] = p.r[8].wrapping_add(0x00000024);
                p.pc = 0x8014EF98;
                return;
            }
            0x8014F90C => {
                p.cycles += 5;
                p.r[17] = p.r32(p.r[16].wrapping_add(0x000000C0));
                p.r[20] = p.r[2].wrapping_add(p.r[28]);
                p.r[20] = p.r[20].wrapping_sub(p.r[17]);
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[21] = p.r[3].wrapping_add(p.r[29]);
                p.pc = if b_taken { 0x8014F9B8 } else { 0x8014F920 };
            }
            0x8014F920 => {
                p.cycles += 3;
                p.r[21] = p.r[21].wrapping_sub(p.r[17]);
                let b_taken = (p.r[21] as i32) <= 0;
                p.r[22] = p.r[7].wrapping_add(p.r[30]);
                p.pc = if b_taken { 0x8014F9B8 } else { 0x8014F92C };
            }
            0x8014F92C => {
                p.cycles += 2;
                let b_taken = (p.r[22] as i32) <= 0;
                p.pc = if b_taken { 0x8014F9B8 } else { 0x8014F934 };
            }
            0x8014F934 => {
                p.cycles += 5;
                p.r[20] = p.r8(p.r[8].wrapping_add(0x00000004)) as u32;
                                p.r[21] = if p.r[20] < 0x00000004 { 1 } else { 0 };
                let b_taken = p.r[21] != 0u32;
                p.r[23] = p.r[8].wrapping_add(0x00000030);
                p.pc = if b_taken { 0x8014F9AC } else { 0x8014F948 };
            }
            0x8014F948 => {
                p.cycles += 12;
                p.r[2] = p.r32(p.r[23].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[23].wrapping_add(0x00000004));
                p.r[7] = p.r32(p.r[23].wrapping_add(0x00000008));
                p.r[29] = p.r32(p.r[23].wrapping_add(0x0000000C));
                p.r[28] = p.r32(p.r[23].wrapping_add(0x00000010));
                p.gte.write_ctrl(0, p.r[2]);
                p.gte.write_ctrl(1, p.r[3]);
                p.gte.write_ctrl(2, p.r[7]);
                p.gte.write_ctrl(3, p.r[29]);
                p.gte.write_ctrl(4, p.r[28]);
                p.r[31] = 0x8014F978;
                p.r[23] = p.r[8].wrapping_add(0x00000044);
                p.pc = 0x8014EF98;
                return;
            }
            0x8014F978 => {
                p.cycles += 4;
                p.r[21] = p.r[2].wrapping_add(p.r[28]);
                p.r[21] = p.r[21].wrapping_sub(p.r[17]);
                let b_taken = (p.r[21] as i32) <= 0;
                p.r[23] = if p.r[20] < 0x00000005 { 1 } else { 0 };
                p.pc = if b_taken { 0x8014F9B8 } else { 0x8014F988 };
            }
            0x8014F988 => {
                p.cycles += 2;
                let b_taken = p.r[23] != 0u32;
                p.r[22] = p.r[3].wrapping_add(p.r[29]);
                p.pc = if b_taken { 0x8014F9AC } else { 0x8014F990 };
            }
            0x8014F990 => {
                p.cycles += 3;
                p.r[22] = p.r[22].wrapping_sub(p.r[17]);
                let b_taken = (p.r[22] as i32) <= 0;
                p.r[23] = if p.r[20] < 0x00000006 { 1 } else { 0 };
                p.pc = if b_taken { 0x8014F9B8 } else { 0x8014F99C };
            }
            0x8014F99C => {
                p.cycles += 2;
                let b_taken = p.r[23] != 0u32;
                p.r[22] = p.r[7].wrapping_add(p.r[30]);
                p.pc = if b_taken { 0x8014F9AC } else { 0x8014F9A4 };
            }
            0x8014F9A4 => {
                p.cycles += 2;
                let b_taken = (p.r[22] as i32) <= 0;
                p.pc = if b_taken { 0x8014F9B8 } else { 0x8014F9AC };
            }
            0x8014F9AC => {
                p.cycles += 3;
                p.w32(p.r[16].wrapping_add(0x000000BC), 0u32);
                p.r[20] = 0u32 | 0x1;
                p.w32(p.r[16].wrapping_add(0x000000B8), p.r[20]);
                p.pc = 0x8014F9B8;
            }
            0x8014F9B8 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[16].wrapping_add(0x00000030));
                                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014F9C8 => {
                p.cycles += 18;
                p.w32(p.r[16].wrapping_add(0x00000030), p.r[31]);
                p.r[4] = p.r[9].wrapping_add(0u32);
                p.r[5] = p.r[10].wrapping_add(0u32);
                p.r[6] = p.r[11].wrapping_add(0u32);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.r[20] = p.r[19].wrapping_add(0x00000004);
                p.r[22] = p.r32(p.r[20].wrapping_add(0x00000000));
                p.r[23] = p.r32(p.r[20].wrapping_add(0x00000004));
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[20].wrapping_add(0x0000000C));
                p.r[7] = p.r32(p.r[20].wrapping_add(0x00000010));
                p.gte.write_ctrl(0, p.r[22]);
                p.gte.write_ctrl(1, p.r[23]);
                p.gte.write_ctrl(2, p.r[2]);
                p.gte.write_ctrl(3, p.r[3]);
                p.gte.write_ctrl(4, p.r[7]);
                p.r[31] = 0x8014FA10;
                p.r[23] = p.r[19].wrapping_add(0x00000018);
                p.pc = 0x8014EF98;
                return;
            }
            0x8014FA10 => {
                p.cycles += 3;
                p.r[20] = p.r[2].wrapping_add(p.r[28]);
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[21] = p.r[3].wrapping_add(p.r[29]);
                p.pc = if b_taken { 0x8014FAA0 } else { 0x8014FA1C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014fa1c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014FA1C => {
                p.cycles += 2;
                let b_taken = (p.r[21] as i32) <= 0;
                p.r[22] = p.r[7].wrapping_add(p.r[30]);
                p.pc = if b_taken { 0x8014FAA0 } else { 0x8014FA24 };
            }
            0x8014FA24 => {
                p.cycles += 2;
                let b_taken = (p.r[22] as i32) <= 0;
                p.pc = if b_taken { 0x8014FAA0 } else { 0x8014FA2C };
            }
            0x8014FA2C => {
                p.cycles += 5;
                p.r[20] = p.r8(p.r[19].wrapping_add(0x00000000)) as u32;
                                p.r[21] = if p.r[20] < 0x00000004 { 1 } else { 0 };
                let b_taken = p.r[21] != 0u32;
                p.r[23] = p.r[19].wrapping_add(0x00000024);
                p.pc = if b_taken { 0x8014FA9C } else { 0x8014FA40 };
            }
            0x8014FA40 => {
                p.cycles += 12;
                p.r[2] = p.r32(p.r[23].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[23].wrapping_add(0x00000004));
                p.r[7] = p.r32(p.r[23].wrapping_add(0x00000008));
                p.r[29] = p.r32(p.r[23].wrapping_add(0x0000000C));
                p.r[28] = p.r32(p.r[23].wrapping_add(0x00000010));
                p.gte.write_ctrl(0, p.r[2]);
                p.gte.write_ctrl(1, p.r[3]);
                p.gte.write_ctrl(2, p.r[7]);
                p.gte.write_ctrl(3, p.r[29]);
                p.gte.write_ctrl(4, p.r[28]);
                p.r[31] = 0x8014FA70;
                p.r[23] = p.r[19].wrapping_add(0x00000038);
                p.pc = 0x8014EF98;
                return;
            }
            0x8014FA70 => {
                p.cycles += 3;
                p.r[21] = p.r[2].wrapping_add(p.r[28]);
                let b_taken = (p.r[21] as i32) <= 0;
                p.r[23] = if p.r[20] < 0x00000005 { 1 } else { 0 };
                p.pc = if b_taken { 0x8014FAA0 } else { 0x8014FA7C };
            }
            0x8014FA7C => {
                p.cycles += 2;
                let b_taken = p.r[23] != 0u32;
                p.r[22] = p.r[3].wrapping_add(p.r[29]);
                p.pc = if b_taken { 0x8014FA9C } else { 0x8014FA84 };
            }
            0x8014FA84 => {
                p.cycles += 2;
                let b_taken = (p.r[22] as i32) <= 0;
                p.r[23] = if p.r[20] < 0x00000006 { 1 } else { 0 };
                p.pc = if b_taken { 0x8014FAA0 } else { 0x8014FA8C };
            }
            0x8014FA8C => {
                p.cycles += 2;
                let b_taken = p.r[23] != 0u32;
                p.r[22] = p.r[7].wrapping_add(p.r[30]);
                p.pc = if b_taken { 0x8014FA9C } else { 0x8014FA94 };
            }
            0x8014FA94 => {
                p.cycles += 2;
                let b_taken = (p.r[22] as i32) <= 0;
                p.pc = if b_taken { 0x8014FAA0 } else { 0x8014FA9C };
            }
            0x8014FA9C => {
                p.cycles += 1;
                p.r[17] = 0u32 | 0x1;
                p.pc = 0x8014FAA0;
            }
            0x8014FAA0 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[16].wrapping_add(0x00000030));
                                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014FAB0 => {
                p.cycles += 30;
                p.r[8] = 0x1F800000;
                p.w32(p.r[8].wrapping_add(0x0000006C), p.r[16]);
                p.r[16] = 0x1F800000;
                p.w32(p.r[16].wrapping_add(0x00000070), p.r[17]);
                p.w32(p.r[16].wrapping_add(0x00000074), p.r[18]);
                p.w32(p.r[16].wrapping_add(0x00000078), p.r[19]);
                p.w32(p.r[16].wrapping_add(0x0000007C), p.r[20]);
                p.w32(p.r[16].wrapping_add(0x00000080), p.r[21]);
                p.w32(p.r[16].wrapping_add(0x00000084), p.r[22]);
                p.w32(p.r[16].wrapping_add(0x00000088), p.r[23]);
                p.w32(p.r[16].wrapping_add(0x0000008C), p.r[29]);
                p.w32(p.r[16].wrapping_add(0x00000090), p.r[28]);
                p.w32(p.r[16].wrapping_add(0x00000094), p.r[4]);
                p.w32(p.r[16].wrapping_add(0x00000098), p.r[5]);
                p.w32(p.r[16].wrapping_add(0x0000009C), p.r[31]);
                p.w32(p.r[16].wrapping_add(0x000000A0), p.r[30]);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[4]);
                p.r[23] = p.r32(p.r[4].wrapping_add(0x000000B4));
                p.r[18] = p.r[4].wrapping_add(0x000000B8);
                p.w32(p.r[16].wrapping_add(0x00000010), p.r[23]);
                p.w32(p.r[16].wrapping_add(0x000000BC), p.r[23]);
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[18]);
                p.r[22] = p.r[5].wrapping_add(0x00000004);
                p.w32(p.r[16].wrapping_add(0x00000018), p.r[22]);
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.w32(p.r[16].wrapping_add(0x000000A4), p.r[7]);
                p.w32(p.r[16].wrapping_add(0x000000A8), p.r[17]);
                p.w32(p.r[16].wrapping_add(0x000000B0), 0u32);
                p.w32(p.r[16].wrapping_add(0x000000B8), 0u32);
                p.r[17] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8014FB28;
            }
            0x8014FB28 => {
                p.cycles += 9;
                p.w32(p.r[22].wrapping_add(0x00000000), 0u32);
                p.w16(p.r[22].wrapping_add(0x0000001A), 0u32 as u16);
                p.w32(p.r[22].wrapping_add(0x00000014), 0u32);
                p.w16(p.r[22].wrapping_add(0x0000001C), p.r[17] as u16);
                p.w16(p.r[22].wrapping_add(0x0000001E), 0u32 as u16);
                p.w32(p.r[22].wrapping_add(0x00000018), 0u32);
                p.r[23] = p.r[23].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[23] as i32) > 0;
                p.r[22] = p.r[22].wrapping_add(0x00000020);
                p.pc = if b_taken { 0x8014FB28 } else { 0x8014FB4C };
                if p.cycles >= p.next_event { return; }
            }
            0x8014FB4C => {
                p.cycles += 2;
                p.r[17] = p.r32(p.r[16].wrapping_add(0x000000B4));
                p.r[18] = 0u32 | 0xA;
                p.pc = 0x8014FB54;
            }
            0x8014FB54 => {
                p.cycles += 4;
                p.w32(p.r[17].wrapping_add(0x00000000), 0u32);
                p.r[18] = p.r[18].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[18] as i32) > 0;
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8014FB54 } else { 0x8014FB64 };
                if p.cycles >= p.next_event { return; }
            }
            0x8014FB64 => {
                p.cycles += 4;
                p.r[8] = p.r32(p.r[4].wrapping_add(0x0000011C));
                p.r[19] = 0u32 | 0x1;
                let b_taken = p.r[8] == 0u32;
                p.r[20] = 0u32 | 0x64;
                p.pc = if b_taken { 0x8014FB88 } else { 0x8014FB74 };
            }
            0x8014FB74 => {
                p.cycles += 4;
                p.r[18] = p.r8(p.r[8].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[18] != p.r[19];
                p.pc = if b_taken { 0x8014FB88 } else { 0x8014FB84 };
            }
            0x8014FB84 => {
                p.cycles += 1;
                p.r[20] = p.r32(p.r[8].wrapping_add(0x00000010));
                p.pc = 0x8014FB88;
            }
            0x8014FB88 => {
                p.cycles += 5;
                p.r[28] = p.r32(p.r[16].wrapping_add(0x00000090));
                p.r[30] = p.r32(p.r[16].wrapping_add(0x000000A0));
                p.r[29] = p.r32(p.r[16].wrapping_add(0x0000008C));
                p.r[31] = 0x8014FB9C;
                p.w32(p.r[16].wrapping_add(0x000000C0), p.r[20]);
                p.pc = 0x801495F8;
                return;
            }
            0x8014FB9C => {
                p.cycles += 3;
                p.r[8] = p.r32(p.r[2].wrapping_add(0x0000011C));
                let b_taken = p.r[6] == 0u32;
                p.pc = if b_taken { 0x8014FC28 } else { 0x8014FBA8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014fba8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014FBA8 => {
                p.cycles += 2;
                let b_taken = p.r[8] == 0u32;
                p.pc = if b_taken { 0x8014FC28 } else { 0x8014FBB0 };
            }
            0x8014FBB0 => {
                p.cycles += 13;
                p.op_mult(p.r[20], p.r[20]);
                p.r[18] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[12] = 0u32.wrapping_add(0u32);
                p.r[18] = p.r[18] << 16;
                p.r[12] = p.r[12] | p.r[18];
                p.w32(p.r[16].wrapping_add(0x000000AC), p.r[2]);
                p.r[20] = p.lo;
                p.r[9] = p.r32(p.r[4].wrapping_add(0x000000A8));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x000000AC));
                p.r[11] = p.r32(p.r[4].wrapping_add(0x000000B0));
                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[20]);
                p.r[31] = 0x8014FBE4;
                p.r[13] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014EA60;
                return;
            }
            0x8014FBE4 => {
                p.cycles += 4;
                p.r[17] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[19] = p.r32(p.r[16].wrapping_add(0x000000B8));
                p.r[18] = p.r32(p.r[16].wrapping_add(0x00000018));
                p.r[22] = p.r32(p.r[16].wrapping_add(0x000000BC));
                p.pc = 0x8014FBF4;
            }
            0x8014FBF4 => {
                p.cycles += 2;
                let b_taken = (p.r[17] as i32) <= 0;
                p.pc = if b_taken { 0x8014FC28 } else { 0x8014FBFC };
            }
            0x8014FBFC => {
                p.cycles += 2;
                let b_taken = p.r[19] != 0u32;
                p.r[23] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8014FC14 } else { 0x8014FC04 };
            }
            0x8014FC04 => {
                p.cycles += 4;
                p.r[20] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[21] = 0u32 | 0x2;
                let b_taken = p.r[20] != p.r[21];
                p.pc = if b_taken { 0x8014FC1C } else { 0x8014FC14 };
            }
            0x8014FC14 => {
                p.cycles += 2;
                p.w32(p.r[18].wrapping_add(0x00000000), p.r[23]);
                p.r[22] = p.r[22].wrapping_add(0x00000001);
                p.pc = 0x8014FC1C;
            }
            0x8014FC1C => {
                p.cycles += 3;
                p.r[17] = p.r[17].wrapping_add(0xFFFFFFFF);
                p.r[18] = p.r[18].wrapping_add(0x00000020);
                p.pc = 0x8014FBF4;
                if p.cycles >= p.next_event { return; }
            }
            0x8014FC28 => {
                p.cycles += 5;
                p.r[28] = p.r32(p.r[16].wrapping_add(0x00000090));
                p.r[30] = p.r32(p.r[16].wrapping_add(0x000000A0));
                p.r[29] = p.r32(p.r[16].wrapping_add(0x0000008C));
                p.r[31] = 0x8014FC3C;
                p.w32(p.r[16].wrapping_add(0x000000BC), p.r[22]);
                p.pc = 0x80149438;
                return;
            }
            0x8014FC3C => {
                p.cycles += 2;
                let b_taken = (p.r[22] as i32) <= 0;
                p.r[17] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.pc = if b_taken { 0x8014FCFC } else { 0x8014FC44 };
            }
            0x8014FC44 => {
                p.cycles += 3;
                p.w32(p.r[16].wrapping_add(0x000000AC), p.r[2]);
                let b_taken = p.r[2] == 0u32;
                p.r[12] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8014FCFC } else { 0x8014FC50 };
            }
            0x8014FC50 => {
                p.cycles += 7;
                p.r[18] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[19] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[17] = p.r[17] << 16;
                p.r[18] = p.r[18] & p.r[19];
                p.r[20] = p.r32(p.r[16].wrapping_add(0x00000008));
                let b_taken = p.r[18] == 0u32;
                p.r[12] = p.r[12] | p.r[17];
                p.pc = if b_taken { 0x8014FCEC } else { 0x8014FC6C };
            }
            0x8014FC6C => {
                p.cycles += 2;
                let b_taken = p.r[20] == p.r[2];
                p.pc = if b_taken { 0x8014FCEC } else { 0x8014FC74 };
            }
            0x8014FC74 => {
                p.cycles += 25;
                p.r[17] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[18] = p.r[2].wrapping_add(0x00000080);
                p.w32(p.r[17].wrapping_add(0x00000000), p.r[18]);
                p.r[19] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[21] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[22] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[23] = p.r32(p.r[18].wrapping_add(0x0000000C));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000010));
                p.gte.write_ctrl(0, p.r[19]);
                p.gte.write_ctrl(1, p.r[21]);
                p.gte.write_ctrl(2, p.r[22]);
                p.gte.write_ctrl(3, p.r[23]);
                p.gte.write_ctrl(4, p.r[3]);
                p.r[19] = p.r32(p.r[20].wrapping_add(0x000000A8));
                p.r[21] = p.r32(p.r[20].wrapping_add(0x000000AC));
                p.r[23] = p.r32(p.r[20].wrapping_add(0x000000B0));
                p.r[4] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[5] = p.r32(p.r[2].wrapping_add(0x000000AC));
                p.r[6] = p.r32(p.r[2].wrapping_add(0x000000B0));
                p.r[8] = p.r32(p.r[2].wrapping_add(0x0000011C));
                p.r[4] = p.r[19].wrapping_sub(p.r[4]);
                p.r[5] = p.r[21].wrapping_sub(p.r[5]);
                p.r[6] = p.r[23].wrapping_sub(p.r[6]);
                p.r[31] = 0x8014FCD8;
                p.r[23] = p.r[20].wrapping_add(0u32);
                p.pc = 0x8014EF98;
                return;
            }
            0x8014FCD8 => {
                p.cycles += 5;
                p.r[9] = p.r[2].wrapping_add(0u32);
                p.r[10] = p.r[3].wrapping_add(0u32);
                p.r[11] = p.r[7].wrapping_add(0u32);
                p.r[31] = 0x8014FCEC;
                p.r[13] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014EA60;
                return;
            }
            0x8014FCEC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000AC));
                p.r[22] = p.r32(p.r[16].wrapping_add(0x000000BC));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000120));
                p.pc = 0x8014FC3C;
                if p.cycles >= p.next_event { return; }
            }
            0x8014FCFC => {
                p.cycles += 16;
                p.r[17] = p.r32(p.r[16].wrapping_add(0x00000070));
                p.r[18] = p.r32(p.r[16].wrapping_add(0x00000074));
                p.r[19] = p.r32(p.r[16].wrapping_add(0x00000078));
                p.r[20] = p.r32(p.r[16].wrapping_add(0x0000007C));
                p.r[21] = p.r32(p.r[16].wrapping_add(0x00000080));
                p.r[22] = p.r32(p.r[16].wrapping_add(0x00000084));
                p.r[23] = p.r32(p.r[16].wrapping_add(0x00000088));
                p.r[29] = p.r32(p.r[16].wrapping_add(0x0000008C));
                p.r[28] = p.r32(p.r[16].wrapping_add(0x00000090));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000094));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000098));
                p.r[31] = p.r32(p.r[16].wrapping_add(0x0000009C));
                p.r[30] = p.r32(p.r[16].wrapping_add(0x000000A0));
                p.r[16] = p.r32(p.r[16].wrapping_add(0x0000006C));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014FD3C => {
                p.cycles += 5;
                p.r[8] = p.r32(p.r[28].wrapping_add(0x00000728));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = if p.r[8] < 0x00000029 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[8] << 1;
                p.pc = if b_taken { 0x8014FD5C } else { 0x8014FD50 };
            }
            0x8014FD50 => {
                p.cycles += 3;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000398));
                p.pc = 0x8014FD60;
                return;
            }
            0x8014FD5C => {
                p.cycles += 1;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000724));
                p.pc = 0x8014FD60;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

