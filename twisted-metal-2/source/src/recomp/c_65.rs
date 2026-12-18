// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8014F010 {
        if v_pc >= 0x8014E008 && v_pc <= 0x8014E2F4 { f_8014e008(p); return; }
        if v_pc >= 0x8014E300 && v_pc <= 0x8014E5EC { f_8014e300(p); return; }
        if v_pc >= 0x8014E614 && v_pc <= 0x8014E894 { f_8014e614(p); return; }
        if v_pc >= 0x8014E900 && v_pc <= 0x8014EBB4 { f_8014e900(p); return; }
        if v_pc >= 0x8014EBBC && v_pc <= 0x8014EDA8 { f_8014ebbc(p); return; }
        if v_pc >= 0x8014EDB0 && v_pc <= 0x8014EEB0 { f_8014edb0(p); return; }
        if v_pc >= 0x8014EEB8 && v_pc <= 0x8014F00C { f_8014eeb8(p); return; }
    } else {
        if v_pc >= 0x8014F010 && v_pc <= 0x8014F284 { f_8014f010(p); return; }
        if v_pc >= 0x8014F28C && v_pc <= 0x8014F474 { f_8014f28c(p); return; }
        if v_pc >= 0x8014F490 && v_pc <= 0x8014F680 { f_8014f490(p); return; }
        if v_pc >= 0x8014F688 && v_pc <= 0x8014F828 { f_8014f688(p); return; }
        if v_pc >= 0x8014F830 && v_pc <= 0x8014F9C8 { f_8014f830(p); return; }
        if v_pc >= 0x8014FA10 && v_pc <= 0x8014FBE4 { f_8014fa10(p); return; }
        if v_pc >= 0x8014FBF4 && v_pc <= 0x8014FDEC { f_8014fbf4(p); return; }
        if v_pc >= 0x8014FDF0 && v_pc <= 0x8014FFEC { f_8014fdf0(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_8014e008(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014E008 => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[17] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[20]);
                p.r[20] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                let b_taken = p.r[4] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                cur_pc = if b_taken { 0x8014E040 } else { 0x8014E030 };
            }
            0x8014E030 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[4]) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8014E048 } else { 0x8014E040 };
            }
            0x8014E040 => {
                cyc += 2;
                p.r[2] = 0x00000000;
                cur_pc = 0x8014E10C;
            }
            0x8014E048 => {
                cyc += 6;
                p.r[18] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.r[6] = p.r[20];
                p.r[2] = if p.r[20] < p.r[2] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[20] = p.r[6];
                cur_pc = if b_taken { 0x8014E06C } else { 0x8014E060 };
            }
            0x8014E060 => {
                cyc += 3;
                p.r[6] = p.r32(p.r[4].wrapping_add(0x00000010));
                                p.r[20] = p.r[6];
                cur_pc = 0x8014E06C;
            }
            0x8014E06C => {
                cyc += 2;
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[19] = 0x00000000;
                cur_pc = if b_taken { 0x8014E108 } else { 0x8014E074 };
            }
            0x8014E074 => {
                cyc += 12;
                p.r[3] = p.r8(p.r[18].wrapping_add(0x0000000F)) as u32;
                p.r[2] = p.r[29].wrapping_add(0x0000001E);
                p.r[16] = p.r[18].wrapping_add(0x00000010);
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[6] = p.r[29].wrapping_add(0x0000001A);
                p.r[7] = p.r[29].wrapping_add(0x0000001C);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[3] = p.r[3] >> 2;
                p.r[3] = p.r[3] & 0x1C;
                p.r[16] = p.r[16].wrapping_add(p.r[3]);
                p.r[31] = 0x8014E0A4;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8014DD74; return;
            }
            0x8014E0A4 => {
                cyc += 25;
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000018)) as u32;
                                p.w8(p.r[17], p.r[2] as u8);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x0000001A)) as u32;
                                p.w8(p.r[17].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x0000001C)) as u32;
                                p.w8(p.r[17].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x0000001E)) as u32;
                                p.w8(p.r[17].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000006)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000002)) as u32;
                p.r[19] = p.r[19].wrapping_add(0x00000001);
                p.r[2] = p.r[2] << 2;
                p.r[18] = p.r[18].wrapping_add(p.r[2]);
                p.r[2] = if (p.r[19] as i32) < (p.r[20] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000008);
                cur_pc = if b_taken { 0x8014E074 } else { 0x8014E108 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014E108 => {
                cyc += 1;
                p.r[2] = p.r[20];
                cur_pc = 0x8014E10C;
            }
            0x8014E10C => {
                cyc += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014E130 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[31] = 0x8014E144;
                p.r[16] = p.r[5];
                p.cycles = cyc; p.pc = 0x8014E008; return;
            }
            0x8014E144 => {
                cyc += 3;
                p.r[4] = p.r[2];
                let b_taken = (p.r[4] as i32) <= 0;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x8014E17C } else { 0x8014E150 };
            }
            0x8014E150 => {
                cyc += 11;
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
                cur_pc = if b_taken { 0x8014E150 } else { 0x8014E17C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014E17C => {
                cyc += 6;
                p.r[2] = p.r[4];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014E194 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[10] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[7];
                p.r[2] = if (p.r[10] as i32) < 10 { 1 } else { 0 };
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                cur_pc = if b_taken { 0x8014E210 } else { 0x8014E1C8 };
            }
            0x8014E1C8 => {
                cyc += 18;
                p.r[3] = p.r[10] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[3]) as u32;
                                p.w8(p.r[17].wrapping_add(0x0000000C), p.r[2] as u8);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[17].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[17].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000003)) as u32;
                p.r[4] = p.r[20];
                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[5].wrapping_add(0x00000012), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x8014E49C; return;
            }
            0x8014E210 => {
                cyc += 3;
                p.r[2] = if (p.r[10] as i32) < 100 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x66660000;
                cur_pc = if b_taken { 0x8014E2F4 } else { 0x8014E21C };
            }
            0x8014E21C => {
                cyc += 29;
                p.r[2] = p.r[2] | 0x6667;
                p.op_mult(p.r[10], p.r[2]);
                p.r[2] = ((p.r[10] as i32) >> 31) as u32;
                p.r[11] = p.hi;
                p.r[3] = ((p.r[11] as i32) >> 2) as u32;
                p.r[16] = p.r[3].wrapping_sub(p.r[2]);
                p.r[6] = p.r[16];
                p.r[3] = p.r[6] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[3]) as u32;
                                p.w8(p.r[17].wrapping_add(0x0000000C), p.r[2] as u8);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[17].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000002)) as u32;
                p.r[4] = p.r[20];
                p.r[5] = p.r[17];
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
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x8014E290 => {
                cyc += 25;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[3] = p.r[16] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[19]);
                p.w16(p.r[17].wrapping_add(0x0000001C), p.r[2] as u16);
                p.r[2] = p.r8(p.r[3]) as u32;
                                p.w8(p.r[17].wrapping_add(0x00000020), p.r[2] as u8);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[17].wrapping_add(0x00000021), p.r[2] as u8);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[17].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000003)) as u32;
                p.r[4] = p.r[20];
                p.r[5] = p.r[17].wrapping_add(0x00000014);
                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[17].wrapping_add(0x00000026), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x8014E49C; return;
            }
            0x8014E2F4 => {
                cyc += 3;
                p.r[2] = if (p.r[10] as i32) < 1000 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x51EB0000;
                p.cycles = cyc; p.pc = if b_taken { 0x8014E338 } else { 0x8014E300 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014e300(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014E300 => {
                cyc += 14;
                p.r[2] = 0x10620000;
                p.r[2] = 0x10624DD3;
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
                cur_pc = 0x8014E338;
            }
            0x8014E338 => {
                cyc += 42;
                p.r[2] = p.r[2] | 0x851F;
                p.op_mult(p.r[10], p.r[2]);
                p.r[9] = ((p.r[10] as i32) >> 31) as u32;
                p.r[2] = p.hi;
                p.r[2] = ((p.r[2] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[9]);
                p.r[7] = p.r[2] << 3;
                p.r[7] = p.r[7].wrapping_add(p.r[19]);
                p.r[3] = p.r8(p.r[7]) as u32;
                p.r[8] = 0x66660000;
                p.r[8] = 0x66666667;
                p.op_mult(p.r[10], p.r[8]);
                p.w8(p.r[17].wrapping_add(0x0000000C), p.r[3] as u8);
                p.r[3] = p.r8(p.r[7].wrapping_add(0x00000001)) as u32;
                p.r[4] = p.r[20];
                p.r[5] = p.r[17];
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
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x8014E3E0 => {
                cyc += 24;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000010)) as u32;
                p.r[16] = p.r[16] << 3;
                p.r[16] = p.r[16].wrapping_add(p.r[19]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[17].wrapping_add(0x0000001C), p.r[2] as u16);
                p.r[2] = p.r8(p.r[16]) as u32;
                                p.w8(p.r[17].wrapping_add(0x00000020), p.r[2] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[17].wrapping_add(0x00000021), p.r[2] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[17].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000003)) as u32;
                p.r[4] = p.r[20];
                p.r[5] = p.r[17].wrapping_add(0x00000014);
                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[17].wrapping_add(0x00000026), p.r[2] as u16);
                p.r[31] = 0x8014E440;
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x8014E440 => {
                cyc += 23;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000001C)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000024)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[3] = p.r[18] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[19]);
                p.w16(p.r[17].wrapping_add(0x00000030), p.r[2] as u16);
                p.r[2] = p.r8(p.r[3]) as u32;
                                p.w8(p.r[17].wrapping_add(0x00000034), p.r[2] as u8);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[17].wrapping_add(0x00000035), p.r[2] as u8);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[17].wrapping_add(0x00000038), p.r[2] as u16);
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000003)) as u32;
                p.r[4] = p.r[20];
                p.r[5] = p.r[17].wrapping_add(0x00000028);
                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[17].wrapping_add(0x0000003A), p.r[2] as u16);
                cur_pc = 0x8014E49C;
            }
            0x8014E49C => {
                cyc += 2;
                p.r[31] = 0x8014E4A4;
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x8014E4A4 => {
                cyc += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014E4C8 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.r[31] = 0x8014E4DC;
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x8013E8B0; return;
            }
            0x8014E4DC => {
                cyc += 11;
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
                p.cycles = cyc; p.pc = 0x801416F4; return;
            }
            0x8014E508 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = p.r[2] >> 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x8014E548 } else { 0x8014E520 };
            }
            0x8014E520 => {
                cyc += 10;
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
                p.cycles = cyc; p.pc = 0x801416F4; return;
            }
            0x8014E548 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014E558 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                let b_taken = p.r[16] != 0u32;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                cur_pc = if b_taken { 0x8014E584 } else { 0x8014E57C };
            }
            0x8014E57C => {
                cyc += 2;
                p.r[2] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8014E648; return;
            }
            0x8014E584 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[16]);
                p.r[2] = 0x50530000;
                p.r[2] = 0x50535854;
                let b_taken = p.r[3] == p.r[2];
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8014E5B0 } else { 0x8014E598 };
            }
            0x8014E598 => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0FDC;
                p.r[31] = 0x8014E5A8;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFC);
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x8014E5A8 => {
                cyc += 2;
                p.r[31] = 0x8014E5B0;
                p.r[4] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x80138848; return;
            }
            0x8014E5B0 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[16]);
                p.r[2] = 0x00000043;
                let b_taken = p.r[3] == p.r[2];
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8014E5EC } else { 0x8014E5C0 };
            }
            0x8014E5C0 => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D1008;
                p.r[31] = 0x8014E5D0;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFC);
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x8014E5D0 => {
                cyc += 5;
                p.r[5] = p.r32(p.r[16]);
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D1038;
                p.r[31] = 0x8014E5E4;
                p.r[6] = 0x00000043;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x8014E5E4 => {
                cyc += 2;
                p.r[31] = 0x8014E5EC;
                p.r[4] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x80138848; return;
            }
            0x8014E5EC => {
                cyc += 10;
                p.r[20] = p.r32(p.r[16]);
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.r[19] = p.r32(p.r[16]);
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.r[17] = 0x00000000;
                p.r[2] = p.r[19] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[18] = p.r32(p.r[16]);
                let b_taken = (p.r[19] as i32) <= 0;
                p.r[2] = p.r[20];
                p.cycles = cyc; p.pc = if b_taken { 0x8014E648 } else { 0x8014E614 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014e614(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014E614 => {
                cyc += 1;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                cur_pc = 0x8014E618;
            }
            0x8014E618 => {
                cyc += 2;
                p.r[31] = 0x8014E620;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8014E4C8; return;
            }
            0x8014E620 => {
                cyc += 8;
                p.r[2] = p.r[18] >> 2;
                p.r[2] = p.r[2] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[18] = p.r32(p.r[16]);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8014E618 } else { 0x8014E640 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014E640 => {
                cyc += 2;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFC);
                p.r[2] = p.r[20];
                cur_pc = 0x8014E648;
            }
            0x8014E648 => {
                cyc += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014E66C => {
                cyc += 28;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000394));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000720));
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[3], p.r[2]);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000394));
                p.r[8] = p.r32(p.r[28].wrapping_add(0x0000038C));
                p.r[9] = p.r32(p.r[28].wrapping_add(0x00000390));
                p.r[19] = 0x801A0000;
                p.r[19] = 0x801A4A58;
                p.r[2] = 0x801A0000;
                p.r[2] = 0x801A4A80;
                p.w32(p.r[3].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = 0x801A0000;
                p.r[2] = 0x801A4728;
                p.w32(p.r[3].wrapping_add(0x0000001C), p.r[8]);
                p.w32(p.r[3].wrapping_add(0x00000020), p.r[2]);
                p.w32(p.r[3].wrapping_add(0x000000B4), p.r[19]);
                p.w32(p.r[3].wrapping_add(0x000000C4), p.r[9]);
                p.r[31] = 0x8014E6DC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[10]);
                p.cycles = cyc; p.pc = 0x8014FAB0; return;
            }
            0x8014E6DC => {
                cyc += 5;
                p.r[2] = 0x801A0000;
                p.r[2] = p.ram[0x69295] & 0xFF;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x8014E6FC } else { 0x8014E6F0 };
            }
            0x8014E6F0 => {
                cyc += 3;
                p.r[5] = p.r[4].wrapping_add(0x000000A8);
                p.r[31] = 0x8014E6FC;
                p.r[6] = p.r[17];
                p.cycles = cyc; p.pc = 0x8014E824; return;
            }
            0x8014E6FC => {
                cyc += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000394));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000B0));
                                let b_taken = p.r[2] == 0u32;
                p.r[17] = 0x00000000;
                cur_pc = if b_taken { 0x8014E768 } else { 0x8014E714 };
            }
            0x8014E714 => {
                cyc += 2;
                p.r[18] = 0x00000008;
                p.r[16] = p.r[19];
                cur_pc = 0x8014E71C;
            }
            0x8014E71C => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16]);
                                p.r[2] = p.r8(p.r[2]) as u32;
                                let b_taken = p.r[2] != p.r[18];
                cur_pc = if b_taken { 0x8014E74C } else { 0x8014E734 };
            }
            0x8014E734 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16]);
                                p.r[5] = p.r8(p.r[2].wrapping_add(0x0000000B)) as u32;
                p.r[4] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[31] = 0x8014E74C;
                p.cycles = cyc; p.pc = 0x80151F90; return;
            }
            0x8014E74C => {
                cyc += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000394));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000B0));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if p.r[17] < p.r[2] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8014E71C } else { 0x8014E768 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014E768 => {
                cyc += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014E788 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[28].wrapping_add(0x00000720), p.r[4]);
                p.r[4] = 0x801A0000;
                p.r[4] = 0x801A4A80;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[1] = 0x801A0000;
                p.w8_ram(0x69295, 0, 0u32 as u8);
                p.r[31] = 0x8014E7AC;
                p.cycles = cyc; p.pc = 0x8014E9B0; return;
            }
            0x8014E7AC => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014E7BC => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x0000038C), p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014E7C8 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000390), p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014E7D4 => {
                cyc += 20;
                p.r[2] = p.r16(p.r[4]) as u32;
                p.r[1] = 0x801A0000;
                p.w16_ram(0x69292, 0, p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000002)) as u32;
                p.r[1] = 0x801A0000;
                p.w16_ram(0x69292, 16, p.r[2] as u16);
                p.r[3] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                p.r[2] = 0x00000001;
                p.r[1] = 0x801A0000;
                p.w32_ram(0x69294, p.r[5]);
                p.r[1] = 0x801A0000;
                p.w8_ram(0x69295, 0, p.r[2] as u8);
                p.r[1] = 0x801A0000;
                p.w8_ram(0x69295, 8, p.r[6] as u8);
                p.r[1] = 0x801A0000;
                p.w16_ram(0x69295, 16, p.r[7] as u16);
                p.r[1] = 0x801A0000;
                p.w16_ram(0x69293, 0, p.r[3] as u16);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014E824 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB8);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.r[19] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x000000B4));
                p.r[20] = p.r[5];
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[18] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8014E984; return; }
                cur_pc = 0x8014E85C;
            }
            0x8014E85C => {
                cyc += 5;
                p.r[17] = 0x801A0000;
                p.r[17] = 0x801A4A48;
                p.r[22] = 0x801A4A4A;
                p.r[21] = 0x801A4A4C;
                p.r[16] = p.r[6];
                cur_pc = 0x8014E870;
            }
            0x8014E870 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[18] << 3;
                if b_taken { p.cycles = cyc; p.pc = 0x8014E970; return; }
                cur_pc = 0x8014E880;
            }
            0x8014E880 => {
                cyc += 5;
                p.r[5] = p.r[5].wrapping_add(0x000000B8);
                p.r[4] = p.r[19].wrapping_add(0x00000080);
                p.r[5] = p.r[19].wrapping_add(p.r[5]);
                p.r[31] = 0x8014E894;
                p.r[6] = p.r[29].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x80154380; return;
            }
            0x8014E894 => {
                cyc += 27;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[3] = p.r32(p.r[20]);
                p.r[4] = (p.r16(p.r[17]) as i16 as i32) as u32;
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
                p.cycles = cyc; p.pc = if b_taken { 0x8014E904 } else { 0x8014E900 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014e900(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014E900 => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                cur_pc = 0x8014E904;
            }
            0x8014E904 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8014E970 } else { 0x8014E918 };
            }
            0x8014E918 => {
                cyc += 22;
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000018), 0u32);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000022), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x00000020), 0u32 as u16);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000D)) as u32;
                                p.w16(p.r[16].wrapping_add(0x0000001C), p.r[2] as u16);
                p.r[2] = (p.r16(p.r[17]) as i16 as i32) as u32;
                                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = (p.r16(p.r[22]) as i16 as i32) as u32;
                                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = (p.r16(p.r[21]) as i16 as i32) as u32;
                                p.w32(p.r[16].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000008));
                                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                cur_pc = 0x8014E970;
            }
            0x8014E970 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x000000B4));
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000020);
                if b_taken { p.cycles = cyc; p.pc = 0x8014E870; return; }
                cur_pc = 0x8014E984;
            }
            0x8014E984 => {
                cyc += 11;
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014E9B0 => {
                cyc += 44;
                p.r[2] = 0x80150000;
                p.r[2] = 0x8014EA74;
                p.w32(p.r[4], p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = 0x8014EB00;
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = 0x8014EBD0;
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = 0x8014EE18;
                p.w32(p.r[4].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = 0x8014EC70;
                p.w32(p.r[4].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = 0x8014ECD0;
                p.w32(p.r[4].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = 0x8014EA74;
                p.w32(p.r[4].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = 0x8014EA74;
                p.w32(p.r[4].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = 0x8014ED88;
                p.w32(p.r[4].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = 0x8014EDE0;
                p.w32(p.r[4].wrapping_add(0x00000024), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = 0x8014EA74;
                p.w32(p.r[4].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = 0x8014EE50;
                p.w32(p.r[4].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = 0x8014EEC0;
                p.w32(p.r[4].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = 0x8014EA74;
                p.w32(p.r[4].wrapping_add(0x00000034), p.r[2]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014EA60 => {
                cyc += 5;
                p.w32(p.r[16].wrapping_add(0x000000CC), p.r[31]);
                p.r[15] = p.r32(p.r[16]);
                p.r[14] = p.r[16].wrapping_add(0x000000D0);
                p.r[24] = 0x00000000;
                cur_pc = 0x8014EAC4;
            }
            0x8014EA74 => {
                cyc += 3;
                p.r[24] = p.r[24].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[24] as i32) < 0;
                p.r[17] = if p.r[24] < 0x00000021 { 1 } else { 0 };
                cur_pc = if b_taken { 0x8014EAC4 } else { 0x8014EA80 };
            }
            0x8014EA80 => {
                cyc += 2;
                let b_taken = p.r[17] == 0u32;
                cur_pc = if b_taken { 0x8014EAA8 } else { 0x8014EA88 };
            }
            0x8014EA88 => {
                cyc += 8;
                p.r[14] = p.r[14].wrapping_add(0xFFFFFFE8);
                p.r[8] = p.r32(p.r[14]);
                p.r[9] = p.r32(p.r[14].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[14].wrapping_add(0x00000008));
                p.r[11] = p.r32(p.r[14].wrapping_add(0x0000000C));
                p.r[12] = p.r32(p.r[14].wrapping_add(0x00000010));
                p.r[13] = p.r32(p.r[14].wrapping_add(0x00000014));
                cur_pc = 0x8014EAC4;
            }
            0x8014EAA8 => {
                cyc += 7;
                p.r[15] = p.r[15].wrapping_add(0xFFFFFFE8);
                p.r[8] = p.r32(p.r[15]);
                p.r[9] = p.r32(p.r[15].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[15].wrapping_add(0x00000008));
                p.r[11] = p.r32(p.r[15].wrapping_add(0x0000000C));
                p.r[12] = p.r32(p.r[15].wrapping_add(0x00000010));
                p.r[13] = p.r32(p.r[15].wrapping_add(0x00000014));
                cur_pc = 0x8014EAC4;
            }
            0x8014EAC4 => {
                cyc += 3;
                p.r[18] = p.r32(p.r[16].wrapping_add(0x000000BC));
                let b_taken = (p.r[24] as i32) < 0;
                if b_taken { p.cycles = cyc; p.pc = 0x8014EF2C; return; }
                cur_pc = 0x8014EAD0;
            }
            0x8014EAD0 => {
                cyc += 2;
                let b_taken = (p.r[18] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x8014EF2C; return; }
                cur_pc = 0x8014EAD8;
            }
            0x8014EAD8 => {
                cyc += 5;
                p.r[18] = p.r8(p.r[8]) as u32;
                p.r[19] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[20] = if p.r[18] < 0x0000000D { 1 } else { 0 };
                let b_taken = p.r[20] == 0u32;
                p.r[18] = p.r[18] << 2;
                cur_pc = if b_taken { 0x8014EA74 } else { 0x8014EAEC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014EAEC => {
                cyc += 5;
                p.r[18] = p.r[19].wrapping_add(p.r[18]);
                p.r[18] = p.r32(p.r[18]);
                                let j_tgt = p.r[18];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014EB00 => {
                cyc += 5;
                p.r[17] = p.r8(p.r[8].wrapping_add(0x00000015)) as u32;
                p.r[18] = p.r8(p.r[8].wrapping_add(0x00000014)) as u32;
                p.r[19] = p.r[17] & 0x1;
                let b_taken = p.r[19] != 0u32;
                p.r[20] = p.r[17] & 0x4;
                cur_pc = if b_taken { 0x8014EA74 } else { 0x8014EB14 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014EB14 => {
                cyc += 6;
                p.r[21] = p.r32(p.r[8].wrapping_add(0x00000010));
                p.r[22] = p.r[8].wrapping_add(0x00000004);
                p.r[3] = 0x0000B504;
                p.r[23] = if (p.r[21] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[23] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8014EB90 } else { 0x8014EB2C };
            }
            0x8014EB2C => {
                cyc += 21;
                p.r[23] = p.r32(p.r[22]);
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
                p.r[2] = 0x00000000;
                p.r[4] = p.gte.read_data(25);
                p.r[5] = p.gte.read_data(26);
                p.r[6] = p.gte.read_data(27);
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.r[6] = p.r[6].wrapping_add(p.r[4]);
                let b_taken = (p.r[6] as i32) < 0;
                p.r[3] = p.r[23].wrapping_add(p.r[3]);
                cur_pc = if b_taken { 0x8014EB90 } else { 0x8014EB80 };
            }
            0x8014EB80 => {
                cyc += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[6] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x8014EB90 } else { 0x8014EB8C };
            }
            0x8014EB8C => {
                cyc += 1;
                p.r[2] = 0x00000001;
                cur_pc = 0x8014EB90;
            }
            0x8014EB90 => {
                cyc += 3;
                p.r[23] = p.r[2] | p.r[20];
                let b_taken = p.r[23] == 0u32;
                p.r[22] = p.r[8].wrapping_add(0x00000018);
                cur_pc = if b_taken { 0x8014EA74 } else { 0x8014EB9C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014EB9C => {
                cyc += 4;
                p.r[19] = p.r16(p.r[8].wrapping_add(0x00000002)) as u32;
                p.r[20] = p.r8(p.r[8].wrapping_add(0x00000016)) as u32;
                let b_taken = p.r[19] == 0u32;
                cur_pc = if b_taken { 0x8014EBB4 } else { 0x8014EBAC };
            }
            0x8014EBAC => {
                cyc += 2;
                p.r[19] = p.r[19] << 16;
                p.r[13] = p.r[19] | p.r[20];
                cur_pc = 0x8014EBB4;
            }
            0x8014EBB4 => {
                cyc += 2;
                let b_taken = (p.r[18] as i32) <= 0;
                p.r[4] = p.r32(p.r[22]);
                if !b_taken { p.cycles = cyc; p.pc = 0x8014EBBC; return; }
                cur_pc = 0x8014EA74;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014ebbc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014EBBC => {
                cyc += 3;
                p.r[18] = p.r[18].wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x8014EBC8;
                p.cycles = cyc; p.pc = 0x8014EF3C; return;
            }
            0x8014EBC8 => {
                cyc += 2;
                p.r[22] = p.r[22].wrapping_add(0x00000004);
                p.cycles = cyc; p.pc = 0x8014EBB4; return;
            }
            0x8014EBD0 => {
                cyc += 22;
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
                cur_pc = 0x8014EC28;
            }
            0x8014EC28 => {
                cyc += 3;
                p.r[18] = p.r[18].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[18] as i32) <= 0;
                cur_pc = if b_taken { 0x8014EC68 } else { 0x8014EC34 };
            }
            0x8014EC34 => {
                cyc += 7;
                p.r[22] = p.r32(p.r[19]);
                                p.r[20] = p.r32(p.r[22].wrapping_add(0x00000004));
                p.r[21] = p.r32(p.r[22]);
                p.r[20] = if p.r[17] < p.r[20] { 1 } else { 0 };
                let b_taken = p.r[20] != 0u32;
                p.r[19] = p.r[19].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8014EC28 } else { 0x8014EC50 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014EC50 => {
                cyc += 3;
                p.r[21] = if p.r[17] < p.r[21] { 1 } else { 0 };
                let b_taken = p.r[21] == 0u32;
                cur_pc = if b_taken { 0x8014EC28 } else { 0x8014EC5C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014EC5C => {
                cyc += 3;
                p.r[4] = p.r32(p.r[22].wrapping_add(0x00000008));
                p.r[31] = 0x8014EC68;
                p.cycles = cyc; p.pc = 0x8014EF3C; return;
            }
            0x8014EC68 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8014EA74; return;
            }
            0x8014EC70 => {
                cyc += 5;
                p.r[17] = p.r8(p.r[8].wrapping_add(0x00000013)) as u32;
                p.r[18] = p.r8(p.r[8].wrapping_add(0x00000012)) as u32;
                p.r[19] = p.r[17] & 0x1;
                let b_taken = p.r[19] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8014EA74; return; }
                cur_pc = 0x8014EC84;
            }
            0x8014EC84 => {
                cyc += 10;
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
                cur_pc = if b_taken { 0x8014ECB4 } else { 0x8014ECAC };
            }
            0x8014ECAC => {
                cyc += 2;
                p.r[19] = p.r[19] << 16;
                p.r[13] = p.r[19] | p.r[20];
                cur_pc = 0x8014ECB4;
            }
            0x8014ECB4 => {
                cyc += 2;
                let b_taken = (p.r[18] as i32) <= 0;
                p.r[4] = p.r32(p.r[22]);
                if b_taken { p.cycles = cyc; p.pc = 0x8014EA74; return; }
                cur_pc = 0x8014ECBC;
            }
            0x8014ECBC => {
                cyc += 3;
                p.r[18] = p.r[18].wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x8014ECC8;
                p.cycles = cyc; p.pc = 0x8014EF3C; return;
            }
            0x8014ECC8 => {
                cyc += 2;
                p.r[22] = p.r[22].wrapping_add(0x00000004);
                cur_pc = 0x8014ECB4;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014ECD0 => {
                cyc += 5;
                p.r[17] = p.r8(p.r[8].wrapping_add(0x00000027)) as u32;
                p.r[18] = p.r8(p.r[8].wrapping_add(0x00000026)) as u32;
                p.r[19] = p.r[17] & 0x1;
                let b_taken = p.r[19] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8014EA74; return; }
                cur_pc = 0x8014ECE4;
            }
            0x8014ECE4 => {
                cyc += 19;
                p.r[20] = p.r32(p.r[8].wrapping_add(0x00000018));
                p.r[21] = p.r32(p.r[8].wrapping_add(0x0000001C));
                p.r[22] = p.r32(p.r[8].wrapping_add(0x00000020));
                p.r[4] = p.r[9].wrapping_sub(p.r[20]);
                p.r[5] = p.r[10].wrapping_sub(p.r[21]);
                p.r[6] = p.r[11].wrapping_sub(p.r[22]);
                p.r[20] = p.r[8].wrapping_add(0x00000004);
                p.r[19] = p.r32(p.r[20]);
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
                p.cycles = cyc; p.pc = 0x8014EF98; return;
            }
            0x8014ED30 => {
                cyc += 13;
                p.r[9] = p.r[2];
                p.r[10] = p.r[3];
                p.r[11] = p.r[7];
                p.r[19] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[22] = p.r[12] & 0xFFFF;
                p.r[21] = p.r[22] << 2;
                p.r[21] = p.r[21].wrapping_add(p.r[19]);
                p.w32(p.r[21], p.r[20]);
                p.r[12] = p.r[12].wrapping_add(0x00000001);
                p.r[19] = p.r16(p.r[8].wrapping_add(0x00000002)) as u32;
                p.r[20] = p.r16(p.r[8].wrapping_add(0x00000024)) as u32;
                let b_taken = p.r[19] == 0u32;
                p.r[22] = p.r[8].wrapping_add(0x00000028);
                cur_pc = if b_taken { 0x8014ED6C } else { 0x8014ED64 };
            }
            0x8014ED64 => {
                cyc += 2;
                p.r[19] = p.r[19] << 16;
                p.r[13] = p.r[19] | p.r[20];
                cur_pc = 0x8014ED6C;
            }
            0x8014ED6C => {
                cyc += 2;
                let b_taken = (p.r[18] as i32) <= 0;
                p.r[4] = p.r32(p.r[22]);
                if b_taken { p.cycles = cyc; p.pc = 0x8014EA74; return; }
                cur_pc = 0x8014ED74;
            }
            0x8014ED74 => {
                cyc += 3;
                p.r[18] = p.r[18].wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x8014ED80;
                p.cycles = cyc; p.pc = 0x8014EF3C; return;
            }
            0x8014ED80 => {
                cyc += 2;
                p.r[22] = p.r[22].wrapping_add(0x00000004);
                cur_pc = 0x8014ED6C;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014ED88 => {
                cyc += 5;
                p.r[17] = p.r8(p.r[8].wrapping_add(0x00000007)) as u32;
                p.r[18] = (p.r8(p.r[8].wrapping_add(0x00000005)) as i8 as i32) as u32;
                p.r[20] = 0x00000001;
                let b_taken = p.r[17] == p.r[20];
                p.r[19] = 0xFFFFFFFE;
                if b_taken { p.cycles = cyc; p.pc = 0x8014EA74; return; }
                cur_pc = 0x8014ED9C;
            }
            0x8014ED9C => {
                cyc += 3;
                p.r[20] = p.r32(p.r[16].wrapping_add(0x000000C4));
                let b_taken = p.r[19] != p.r[18];
                if b_taken { p.cycles = cyc; p.pc = 0x8014EDD0; return; }
                cur_pc = 0x8014EDA8;
            }
            0x8014EDA8 => {
                cyc += 2;
                let b_taken = p.r[20] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x8014EDC0 } else { 0x8014EDB0 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014edb0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014EDB0 => {
                cyc += 2;
                p.r[31] = 0x8014EDB8;
                p.cycles = cyc; p.pc = 0x8014F750; return;
            }
            0x8014EDB8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8014EA74; return;
            }
            0x8014EDC0 => {
                cyc += 2;
                p.r[31] = 0x8014EDC8;
                p.cycles = cyc; p.pc = 0x8014F8C8; return;
            }
            0x8014EDC8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8014EA74; return;
            }
            0x8014EDD0 => {
                cyc += 2;
                p.r[31] = 0x8014EDD8;
                p.cycles = cyc; p.pc = 0x8014F168; return;
            }
            0x8014EDD8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8014EA74; return;
            }
            0x8014EDE0 => {
                cyc += 5;
                p.r[19] = p.r16(p.r[8].wrapping_add(0x00000002)) as u32;
                p.r[20] = p.r16(p.r[8].wrapping_add(0x00000004)) as u32;
                p.r[23] = p.r8(p.r[8].wrapping_add(0x00000007)) as u32;
                let b_taken = p.r[19] == 0u32;
                p.r[22] = p.r[8].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x8014EDFC } else { 0x8014EDF4 };
            }
            0x8014EDF4 => {
                cyc += 2;
                p.r[19] = p.r[19] << 16;
                p.r[13] = p.r[19] | p.r[20];
                cur_pc = 0x8014EDFC;
            }
            0x8014EDFC => {
                cyc += 5;
                p.r[23] = p.r[23] << 2;
                p.r[22] = p.r[22].wrapping_add(p.r[23]);
                p.r[4] = p.r32(p.r[22]);
                p.r[31] = 0x8014EE10;
                p.cycles = cyc; p.pc = 0x8014EF3C; return;
            }
            0x8014EE10 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8014EA74; return;
            }
            0x8014EE18 => {
                cyc += 5;
                p.r[19] = p.r16(p.r[8].wrapping_add(0x00000002)) as u32;
                p.r[20] = p.r16(p.r[8].wrapping_add(0x00000004)) as u32;
                p.r[23] = p.r8(p.r[8].wrapping_add(0x0000000C)) as u32;
                let b_taken = p.r[19] == 0u32;
                p.r[22] = p.r[8].wrapping_add(0x00000020);
                cur_pc = if b_taken { 0x8014EE34 } else { 0x8014EE2C };
            }
            0x8014EE2C => {
                cyc += 2;
                p.r[19] = p.r[19] << 16;
                p.r[13] = p.r[19] | p.r[20];
                cur_pc = 0x8014EE34;
            }
            0x8014EE34 => {
                cyc += 5;
                p.r[23] = p.r[23] << 2;
                p.r[22] = p.r[22].wrapping_add(p.r[23]);
                p.r[4] = p.r32(p.r[22]);
                p.r[31] = 0x8014EE48;
                p.cycles = cyc; p.pc = 0x8014EF3C; return;
            }
            0x8014EE48 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8014EA74; return;
            }
            0x8014EE50 => {
                cyc += 6;
                p.r[21] = p.r16(p.r[8].wrapping_add(0x00000002)) as u32;
                p.r[17] = p.r8(p.r[8].wrapping_add(0x00000004)) as u32;
                p.r[20] = p.r8(p.r[8].wrapping_add(0x00000005)) as u32;
                p.r[19] = p.r[17] & 0x1;
                let b_taken = p.r[19] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8014EA74; return; }
                cur_pc = 0x8014EE68;
            }
            0x8014EE68 => {
                cyc += 2;
                let b_taken = p.r[21] == 0u32;
                p.r[21] = p.r[21] << 16;
                cur_pc = if b_taken { 0x8014EE74 } else { 0x8014EE70 };
            }
            0x8014EE70 => {
                cyc += 1;
                p.r[13] = p.r[21] | p.r[20];
                cur_pc = 0x8014EE74;
            }
            0x8014EE74 => {
                cyc += 2;
                p.r[18] = p.r[8].wrapping_add(0x00000010);
                p.r[25] = p.r8(p.r[8].wrapping_add(0x00000006)) as u32;
                cur_pc = 0x8014EE7C;
            }
            0x8014EE7C => {
                cyc += 3;
                p.r[19] = p.r32(p.r[18]);
                p.r[31] = 0x8014EE88;
                p.cycles = cyc; p.pc = 0x8014F9C8; return;
            }
            0x8014EE88 => {
                cyc += 2;
                let b_taken = p.r[17] != 0u32;
                p.r[4] = p.r32(p.r[8].wrapping_add(0x0000000C));
                cur_pc = if b_taken { 0x8014EEA4 } else { 0x8014EE90 };
            }
            0x8014EE90 => {
                cyc += 4;
                p.r[25] = p.r[25].wrapping_add(0xFFFFFFFF);
                p.r[18] = p.r[18].wrapping_add(0x00000004);
                let b_taken = (p.r[25] as i32) > 0;
                cur_pc = if b_taken { 0x8014EE7C } else { 0x8014EEA0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014EEA0 => {
                cyc += 1;
                p.r[4] = p.r32(p.r[8].wrapping_add(0x00000008));
                cur_pc = 0x8014EEA4;
            }
            0x8014EEA4 => {
                cyc += 3;
                                let b_taken = p.r[4] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8014EA74; return; }
                cur_pc = 0x8014EEB0;
            }
            0x8014EEB0 => {
                cyc += 2;
                p.r[31] = 0x8014EEB8;
                p.cycles = cyc; p.pc = 0x8014EF3C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014eeb8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014EEB8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8014EA74; return;
            }
            0x8014EEC0 => {
                cyc += 5;
                p.r[18] = p.r16(p.r[8].wrapping_add(0x00000004)) as u32;
                p.r[19] = p.r[12] >> 16;
                p.r[20] = p.r[19].wrapping_sub(p.r[18]);
                let b_taken = (p.r[20] as i32) >= 0;
                cur_pc = if b_taken { 0x8014EEEC } else { 0x8014EED4 };
            }
            0x8014EED4 => {
                cyc += 6;
                p.r[20] = 0u32.wrapping_sub(p.r[20]);
                p.r[9] = p.r[9] << (p.r[20] & 31);
                p.r[10] = p.r[10] << (p.r[20] & 31);
                p.r[11] = p.r[11] << (p.r[20] & 31);
                cur_pc = 0x8014EF00;
            }
            0x8014EEEC => {
                cyc += 2;
                let b_taken = (p.r[20] as i32) <= 0;
                cur_pc = if b_taken { 0x8014EF00 } else { 0x8014EEF4 };
            }
            0x8014EEF4 => {
                cyc += 3;
                p.r[9] = ((p.r[9] as i32) >> (p.r[20] & 31)) as u32;
                p.r[10] = ((p.r[10] as i32) >> (p.r[20] & 31)) as u32;
                p.r[11] = ((p.r[11] as i32) >> (p.r[20] & 31)) as u32;
                cur_pc = 0x8014EF00;
            }
            0x8014EF00 => {
                cyc += 5;
                p.r[18] = p.r[18] << 16;
                p.r[12] = p.r[12] & 0xFFFF;
                p.r[12] = p.r[12] | p.r[18];
                p.r[18] = p.r16(p.r[8].wrapping_add(0x00000006)) as u32;
                p.r[19] = p.r[8].wrapping_add(0x00000008);
                cur_pc = 0x8014EF14;
            }
            0x8014EF14 => {
                cyc += 2;
                let b_taken = (p.r[18] as i32) <= 0;
                p.r[4] = p.r32(p.r[19]);
                if b_taken { p.cycles = cyc; p.pc = 0x8014EA74; return; }
                cur_pc = 0x8014EF1C;
            }
            0x8014EF1C => {
                cyc += 2;
                p.r[31] = 0x8014EF24;
                p.r[18] = p.r[18].wrapping_add(0xFFFFFFFF);
                p.cycles = cyc; p.pc = 0x8014EF3C; return;
            }
            0x8014EF24 => {
                cyc += 2;
                p.r[19] = p.r[19].wrapping_add(0x00000004);
                cur_pc = 0x8014EF14;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014EF2C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[16].wrapping_add(0x000000CC));
                                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014EF3C => {
                cyc += 3;
                p.r[3] = if p.r[24] < 0x00000021 { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.w32(p.r[14], p.r[4]);
                cur_pc = if b_taken { 0x8014EF78 } else { 0x8014EF48 };
            }
            0x8014EF48 => {
                cyc += 9;
                p.w32(p.r[15], p.r[4]);
                p.w32(p.r[15].wrapping_add(0x00000004), p.r[9]);
                p.w32(p.r[15].wrapping_add(0x00000008), p.r[10]);
                p.w32(p.r[15].wrapping_add(0x0000000C), p.r[11]);
                p.w32(p.r[15].wrapping_add(0x00000010), p.r[12]);
                p.w32(p.r[15].wrapping_add(0x00000014), p.r[13]);
                p.r[3] = if p.r[24] < 0x000000C8 { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.r[15] = p.r[15].wrapping_add(0x00000018);
                cur_pc = if b_taken { 0x8014EF90 } else { 0x8014EF6C };
            }
            0x8014EF6C => {
                cyc += 3;
                p.r[15] = p.r[15].wrapping_add(0xFFFFFFE8);
                p.r[24] = p.r[24].wrapping_add(0xFFFFFFFF);
                cur_pc = 0x8014EF90;
            }
            0x8014EF78 => {
                cyc += 6;
                p.w32(p.r[14].wrapping_add(0x00000004), p.r[9]);
                p.w32(p.r[14].wrapping_add(0x00000008), p.r[10]);
                p.w32(p.r[14].wrapping_add(0x0000000C), p.r[11]);
                p.w32(p.r[14].wrapping_add(0x00000010), p.r[12]);
                p.w32(p.r[14].wrapping_add(0x00000014), p.r[13]);
                p.r[14] = p.r[14].wrapping_add(0x00000018);
                cur_pc = 0x8014EF90;
            }
            0x8014EF90 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[24] = p.r[24].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014EF98 => {
                cyc += 5;
                p.w32(p.r[16].wrapping_add(0x00000024), p.r[4]);
                p.w32(p.r[16].wrapping_add(0x00000028), p.r[5]);
                p.w32(p.r[16].wrapping_add(0x0000002C), p.r[6]);
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[2] = ((p.r[4] as i32) >> 15) as u32;
                cur_pc = if b_taken { 0x8014EFC4 } else { 0x8014EFAC };
            }
            0x8014EFAC => {
                cyc += 6;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.r[2] = ((p.r[4] as i32) >> 15) as u32;
                p.r[4] = p.r[4] & 0x7FFF;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x8014EFC8;
            }
            0x8014EFC4 => {
                cyc += 1;
                p.r[4] = p.r[4] & 0x7FFF;
                cur_pc = 0x8014EFC8;
            }
            0x8014EFC8 => {
                cyc += 2;
                let b_taken = (p.r[5] as i32) >= 0;
                p.r[3] = ((p.r[5] as i32) >> 15) as u32;
                cur_pc = if b_taken { 0x8014EFE8 } else { 0x8014EFD0 };
            }
            0x8014EFD0 => {
                cyc += 6;
                p.r[5] = 0u32.wrapping_sub(p.r[5]);
                p.r[3] = ((p.r[5] as i32) >> 15) as u32;
                p.r[5] = p.r[5] & 0x7FFF;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.r[5] = 0u32.wrapping_sub(p.r[5]);
                cur_pc = 0x8014EFEC;
            }
            0x8014EFE8 => {
                cyc += 1;
                p.r[5] = p.r[5] & 0x7FFF;
                cur_pc = 0x8014EFEC;
            }
            0x8014EFEC => {
                cyc += 2;
                let b_taken = (p.r[6] as i32) >= 0;
                p.r[7] = ((p.r[6] as i32) >> 15) as u32;
                cur_pc = if b_taken { 0x8014F00C } else { 0x8014EFF4 };
            }
            0x8014EFF4 => {
                cyc += 6;
                p.r[6] = 0u32.wrapping_sub(p.r[6]);
                p.r[7] = ((p.r[6] as i32) >> 15) as u32;
                p.r[6] = p.r[6] & 0x7FFF;
                p.r[7] = 0u32.wrapping_sub(p.r[7]);
                p.r[6] = 0u32.wrapping_sub(p.r[6]);
                p.cycles = cyc; p.pc = 0x8014F010; return;
            }
            0x8014F00C => {
                cyc += 1;
                p.r[6] = p.r[6] & 0x7FFF;
                p.cycles = cyc; p.pc = 0x8014F010; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014f010(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014F010 => {
                cyc += 18;
                p.gte.write_data(9, p.r[2]);
                p.gte.write_data(10, p.r[3]);
                p.gte.write_data(11, p.r[7]);
                                p.gte.execute(0x4A41E012);
                p.r[28] = p.r32(p.r[23]);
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
                cur_pc = if b_taken { 0x8014F068 } else { 0x8014F058 };
            }
            0x8014F058 => {
                cyc += 4;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8014F06C;
            }
            0x8014F068 => {
                cyc += 1;
                p.r[2] = p.r[2] << 3;
                cur_pc = 0x8014F06C;
            }
            0x8014F06C => {
                cyc += 2;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8014F084 } else { 0x8014F074 };
            }
            0x8014F074 => {
                cyc += 4;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8014F088;
            }
            0x8014F084 => {
                cyc += 1;
                p.r[3] = p.r[3] << 3;
                cur_pc = 0x8014F088;
            }
            0x8014F088 => {
                cyc += 2;
                let b_taken = (p.r[7] as i32) >= 0;
                cur_pc = if b_taken { 0x8014F0A0 } else { 0x8014F090 };
            }
            0x8014F090 => {
                cyc += 4;
                p.r[7] = 0u32.wrapping_sub(p.r[7]);
                p.r[7] = p.r[7] << 3;
                p.r[7] = 0u32.wrapping_sub(p.r[7]);
                cur_pc = 0x8014F0A4;
            }
            0x8014F0A0 => {
                cyc += 1;
                p.r[7] = p.r[7] << 3;
                cur_pc = 0x8014F0A4;
            }
            0x8014F0A4 => {
                cyc += 10;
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014F0CC => {
                cyc += 39;
                p.r[2] = (p.r16(p.r[4].wrapping_add(0x00000006)) as i16 as i32) as u32;
                p.r[3] = (p.r16(p.r[4]) as i16 as i32) as u32;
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
                let v_c2 = p.r32(p.r[5]); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                                p.gte.execute(0x4A486012);
                p.r[28] = p.r32(p.r[23]);
                p.r[29] = p.r32(p.r[23].wrapping_add(0x00000004));
                p.r[30] = p.r32(p.r[23].wrapping_add(0x00000008));
                p.r[2] = p.gte.read_data(25);
                p.r[3] = p.gte.read_data(26);
                p.r[7] = p.gte.read_data(27);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014F168 => {
                cyc += 4;
                p.w32(p.r[16].wrapping_add(0x000000C8), p.r[31]);
                p.r[17] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[18] = p.r32(p.r[16].wrapping_add(0x00000018));
                p.r[25] = p.r32(p.r[16].wrapping_add(0x00000014));
                cur_pc = 0x8014F178;
            }
            0x8014F178 => {
                cyc += 2;
                let b_taken = (p.r[17] as i32) <= 0;
                p.r[21] = p.r[12] & 0xFFFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8014F6A8; return; }
                cur_pc = 0x8014F180;
            }
            0x8014F180 => {
                cyc += 4;
                p.r[19] = p.r32(p.r[18]);
                p.r[20] = p.r32(p.r[16].wrapping_add(0x00000008));
                let b_taken = p.r[19] != 0u32;
                p.r[4] = p.r[20].wrapping_add(0x00000080);
                if b_taken { p.cycles = cyc; p.pc = 0x8014F698; return; }
                cur_pc = 0x8014F190;
            }
            0x8014F190 => {
                cyc += 3;
                p.r[5] = p.r[25];
                p.r[31] = 0x8014F19C;
                p.r[23] = p.r[20].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x8014F0CC; return;
            }
            0x8014F19C => {
                cyc += 9;
                p.r[28] = p.r[2].wrapping_add(p.r[28]);
                p.r[29] = p.r[3].wrapping_add(p.r[29]);
                p.r[30] = p.r[7].wrapping_add(p.r[30]);
                p.w32(p.r[16].wrapping_add(0x00000030), p.r[28]);
                p.w32(p.r[16].wrapping_add(0x00000034), p.r[29]);
                p.w32(p.r[16].wrapping_add(0x00000038), p.r[30]);
                p.r[22] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[31] = 0x8014F1C0;
                p.r[23] = p.r[16].wrapping_add(0x0000001C);
                p.cycles = cyc; p.pc = 0x8014F6B8; return;
            }
            0x8014F1C0 => {
                cyc += 19;
                p.r[4] = p.r[2].wrapping_add(p.r[9]);
                p.r[5] = p.r[3].wrapping_add(p.r[10]);
                p.r[6] = p.r[7].wrapping_add(p.r[11]);
                p.w32(p.r[16].wrapping_add(0x0000003C), p.r[4]);
                p.w32(p.r[16].wrapping_add(0x00000040), p.r[5]);
                p.w32(p.r[16].wrapping_add(0x00000044), p.r[6]);
                p.r[20] = p.r[8].wrapping_add(0x00000010);
                p.r[22] = p.r32(p.r[20]);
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
                p.cycles = cyc; p.pc = 0x8014EF98; return;
            }
            0x8014F20C => {
                cyc += 4;
                p.r[20] = p.r[2].wrapping_add(p.r[28]);
                p.w32(p.r[16].wrapping_add(0x00000048), p.r[20]);
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[21] = p.r[3].wrapping_add(p.r[29]);
                if b_taken { p.cycles = cyc; p.pc = 0x8014F698; return; }
                cur_pc = 0x8014F21C;
            }
            0x8014F21C => {
                cyc += 2;
                let b_taken = (p.r[21] as i32) <= 0;
                p.r[22] = p.r[7].wrapping_add(p.r[30]);
                if b_taken { p.cycles = cyc; p.pc = 0x8014F698; return; }
                cur_pc = 0x8014F224;
            }
            0x8014F224 => {
                cyc += 2;
                let b_taken = (p.r[22] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x8014F698; return; }
                cur_pc = 0x8014F22C;
            }
            0x8014F22C => {
                cyc += 6;
                p.r[20] = p.r8(p.r[8].wrapping_add(0x00000004)) as u32;
                p.w32(p.r[16].wrapping_add(0x0000004C), p.r[21]);
                p.w32(p.r[16].wrapping_add(0x00000050), p.r[22]);
                p.r[21] = if p.r[20] < 0x00000004 { 1 } else { 0 };
                let b_taken = p.r[21] != 0u32;
                p.r[23] = p.r[8].wrapping_add(0x00000030);
                if b_taken { p.cycles = cyc; p.pc = 0x8014F2AC; return; }
                cur_pc = 0x8014F244;
            }
            0x8014F244 => {
                cyc += 12;
                p.r[2] = p.r32(p.r[23]);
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
                p.cycles = cyc; p.pc = 0x8014EF98; return;
            }
            0x8014F274 => {
                cyc += 4;
                p.r[21] = p.r[2].wrapping_add(p.r[28]);
                p.w32(p.r[16].wrapping_add(0x00000054), p.r[21]);
                let b_taken = (p.r[21] as i32) <= 0;
                p.r[23] = if p.r[20] < 0x00000005 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x8014F698; return; }
                cur_pc = 0x8014F284;
            }
            0x8014F284 => {
                cyc += 2;
                let b_taken = p.r[23] != 0u32;
                p.r[22] = p.r[3].wrapping_add(p.r[29]);
                p.cycles = cyc; p.pc = if b_taken { 0x8014F2AC } else { 0x8014F28C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014f28c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014F28C => {
                cyc += 3;
                p.w32(p.r[16].wrapping_add(0x00000058), p.r[22]);
                let b_taken = (p.r[22] as i32) <= 0;
                p.r[23] = if p.r[20] < 0x00000006 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x8014F698; return; }
                cur_pc = 0x8014F298;
            }
            0x8014F298 => {
                cyc += 2;
                let b_taken = p.r[23] != 0u32;
                p.r[22] = p.r[7].wrapping_add(p.r[30]);
                cur_pc = if b_taken { 0x8014F2AC } else { 0x8014F2A0 };
            }
            0x8014F2A0 => {
                cyc += 3;
                p.w32(p.r[16].wrapping_add(0x0000005C), p.r[22]);
                let b_taken = (p.r[22] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x8014F698; return; }
                cur_pc = 0x8014F2AC;
            }
            0x8014F2AC => {
                cyc += 4;
                p.r[20] = (p.r8(p.r[8].wrapping_add(0x00000005)) as i8 as i32) as u32;
                                let b_taken = (p.r[20] as i32) < 0;
                p.r[21] = p.r[20] << 1;
                cur_pc = if b_taken { 0x8014F2F0 } else { 0x8014F2BC };
            }
            0x8014F2BC => {
                cyc += 6;
                p.r[21] = p.r[21].wrapping_add(p.r[20]);
                p.r[21] = p.r[21] << 1;
                p.r[21] = p.r[21].wrapping_add(p.r[8]);
                p.r[22] = if (p.r[20] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[22] == 0u32;
                p.r[23] = p.r[21].wrapping_add(0x0000001E);
                cur_pc = if b_taken { 0x8014F2D8 } else { 0x8014F2D4 };
            }
            0x8014F2D4 => {
                cyc += 1;
                p.r[23] = p.r[21].wrapping_add(0x00000010);
                cur_pc = 0x8014F2D8;
            }
            0x8014F2D8 => {
                cyc += 6;
                p.w32(p.r[16].wrapping_add(0x00000060), p.r[23]);
                p.r[21] = p.r[16].wrapping_add(0x00000048);
                p.r[22] = p.r[20] << 2;
                p.r[22] = p.r[22].wrapping_add(p.r[21]);
                p.w32(p.r[16].wrapping_add(0x00000064), p.r[22]);
                p.cycles = cyc; p.pc = 0x8014F4A8; return;
            }
            0x8014F2F0 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x000000A4));
                p.r[23] = p.r32(p.r[16].wrapping_add(0x000000A8));
                p.r[31] = 0x8014F300;
                p.r[5] = p.r[25];
                p.cycles = cyc; p.pc = 0x8014F0CC; return;
            }
            0x8014F300 => {
                cyc += 13;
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
                p.cycles = cyc; p.pc = 0x8014F6B8; return;
            }
            0x8014F334 => {
                cyc += 19;
                p.r[20] = p.r32(p.r[16].wrapping_add(0x0000003C));
                p.r[21] = p.r32(p.r[16].wrapping_add(0x00000040));
                p.r[22] = p.r32(p.r[16].wrapping_add(0x00000044));
                p.r[4] = p.r[2].wrapping_add(p.r[20]);
                p.r[5] = p.r[3].wrapping_add(p.r[21]);
                p.r[6] = p.r[7].wrapping_add(p.r[22]);
                p.r[20] = p.r[8].wrapping_add(0x00000010);
                p.r[22] = p.r32(p.r[20]);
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
                p.cycles = cyc; p.pc = 0x8014EF98; return;
            }
            0x8014F380 => {
                cyc += 10;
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
                cur_pc = if b_taken { 0x8014F3F0 } else { 0x8014F3A8 };
            }
            0x8014F3A8 => {
                cyc += 12;
                p.r[2] = p.r32(p.r[23]);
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
                p.cycles = cyc; p.pc = 0x8014EF98; return;
            }
            0x8014F3D8 => {
                cyc += 6;
                p.r[2] = p.r[2].wrapping_add(p.r[28]);
                p.w32(p.r[16].wrapping_add(0x0000003C), p.r[2]);
                p.r[3] = p.r[3].wrapping_add(p.r[29]);
                p.w32(p.r[16].wrapping_add(0x00000040), p.r[3]);
                p.r[7] = p.r[7].wrapping_add(p.r[30]);
                p.w32(p.r[16].wrapping_add(0x00000044), p.r[7]);
                cur_pc = 0x8014F3F0;
            }
            0x8014F3F0 => {
                cyc += 6;
                p.r[23] = p.r8(p.r[8].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0xFFFFFFFF;
                p.r[2] = p.r[23];
                p.r[22] = p.r[16].wrapping_add(0x00000030);
                p.r[5] = 0x7FFF0000;
                p.r[4] = 0xFFFFFFFF;
                cur_pc = 0x8014F408;
            }
            0x8014F408 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                let b_taken = (p.r[23] as i32) <= 0;
                p.r[20] = p.r32(p.r[22]);
                cur_pc = if b_taken { 0x8014F43C } else { 0x8014F414 };
            }
            0x8014F414 => {
                cyc += 4;
                p.r[21] = p.r32(p.r[22].wrapping_add(0x00000018));
                p.r[22] = p.r[22].wrapping_add(0x00000004);
                let b_taken = (p.r[20] as i32) > 0;
                p.r[23] = p.r[23].wrapping_add(0xFFFFFFFF);
                cur_pc = if b_taken { 0x8014F408 } else { 0x8014F424 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014F424 => {
                cyc += 3;
                p.r[6] = if (p.r[21] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[6] == 0u32;
                cur_pc = if b_taken { 0x8014F408 } else { 0x8014F430 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014F430 => {
                cyc += 3;
                p.r[5] = p.r[21];
                p.r[4] = p.r[3];
                cur_pc = 0x8014F408;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014F43C => {
                cyc += 2;
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[5] = 0x7FFF0000;
                cur_pc = if b_taken { 0x8014F474 } else { 0x8014F444 };
            }
            0x8014F444 => {
                cyc += 2;
                p.r[3] = 0xFFFFFFFF;
                p.r[22] = p.r[16].wrapping_add(0x00000030);
                cur_pc = 0x8014F44C;
            }
            0x8014F44C => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[20] = p.r32(p.r[22]);
                cur_pc = if b_taken { 0x8014F474 } else { 0x8014F458 };
            }
            0x8014F458 => {
                cyc += 4;
                p.r[22] = p.r[22].wrapping_add(0x00000004);
                p.r[6] = if (p.r[20] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[6] == 0u32;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                cur_pc = if b_taken { 0x8014F44C } else { 0x8014F468 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014F468 => {
                cyc += 3;
                p.r[5] = p.r[20];
                p.r[4] = p.r[3];
                cur_pc = 0x8014F44C;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014F474 => {
                cyc += 7;
                p.r[21] = p.r[4] << 1;
                p.r[21] = p.r[21].wrapping_add(p.r[4]);
                p.r[21] = p.r[21] << 1;
                p.r[21] = p.r[21].wrapping_add(p.r[8]);
                p.r[22] = if (p.r[4] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[22] == 0u32;
                p.r[23] = p.r[21].wrapping_add(0x0000001E);
                p.cycles = cyc; p.pc = if b_taken { 0x8014F494 } else { 0x8014F490 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014f490(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014F490 => {
                cyc += 1;
                p.r[23] = p.r[21].wrapping_add(0x00000010);
                cur_pc = 0x8014F494;
            }
            0x8014F494 => {
                cyc += 5;
                p.w32(p.r[16].wrapping_add(0x00000060), p.r[23]);
                p.r[21] = p.r[16].wrapping_add(0x00000048);
                p.r[22] = p.r[4] << 2;
                p.r[22] = p.r[22].wrapping_add(p.r[21]);
                p.w32(p.r[16].wrapping_add(0x00000064), p.r[22]);
                cur_pc = 0x8014F4A8;
            }
            0x8014F4A8 => {
                cyc += 6;
                p.r[19] = p.r32(p.r[16].wrapping_add(0x00000064));
                p.r[20] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[21] = p.r[12] >> 16;
                p.r[21] = p.r[21].wrapping_sub(p.r[20]);
                let b_taken = (p.r[21] as i32) >= 0;
                p.r[22] = p.r32(p.r[19]);
                cur_pc = if b_taken { 0x8014F4CC } else { 0x8014F4C0 };
            }
            0x8014F4C0 => {
                cyc += 3;
                p.r[21] = 0u32.wrapping_sub(p.r[21]);
                p.r[22] = p.r[22] << (p.r[21] & 31);
                cur_pc = 0x8014F4D8;
            }
            0x8014F4CC => {
                cyc += 2;
                let b_taken = p.r[21] == 0u32;
                cur_pc = if b_taken { 0x8014F4D8 } else { 0x8014F4D4 };
            }
            0x8014F4D4 => {
                cyc += 1;
                p.r[22] = ((p.r[22] as i32) >> (p.r[21] & 31)) as u32;
                cur_pc = 0x8014F4D8;
            }
            0x8014F4D8 => {
                cyc += 5;
                p.r[19] = p.r32(p.r[18]);
                p.r[20] = p.r32(p.r[18].wrapping_add(0x00000010));
                p.r[21] = 0x00000001;
                let b_taken = p.r[19] != p.r[21];
                p.r[23] = if (p.r[22] as i32) < (p.r[20] as i32) { 1 } else { 0 };
                cur_pc = if b_taken { 0x8014F4F4 } else { 0x8014F4EC };
            }
            0x8014F4EC => {
                cyc += 2;
                let b_taken = p.r[23] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8014F698; return; }
                cur_pc = 0x8014F4F4;
            }
            0x8014F4F4 => {
                cyc += 13;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000AC));
                p.w32(p.r[18], p.r[21]);
                p.w32(p.r[18].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[18].wrapping_add(0x00000010), p.r[22]);
                p.r[19] = p.r[12] & 0xFFFF;
                p.r[21] = p.r32(p.r[16].wrapping_add(0x00000060));
                p.r[19] = p.r[19].wrapping_add(0xFFFFFFFF);
                p.r[2] = (p.r16(p.r[21]) as i16 as i32) as u32;
                p.r[3] = (p.r16(p.r[21].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[4] = (p.r16(p.r[21].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[20] = p.r[19] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[20]);
                cur_pc = 0x8014F528;
            }
            0x8014F528 => {
                cyc += 2;
                let b_taken = (p.r[19] as i32) < 0;
                cur_pc = if b_taken { 0x8014F620 } else { 0x8014F530 };
            }
            0x8014F530 => {
                cyc += 18;
                p.r[20] = p.r32(p.r[5]);
                                p.r[28] = (p.r16(p.r[20]) as i16 as i32) as u32;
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
                cur_pc = if b_taken { 0x8014F57C } else { 0x8014F578 };
            }
            0x8014F578 => {
                cyc += 1;
                p.r[28] = p.r[28].wrapping_add(0x00000FFF);
                cur_pc = 0x8014F57C;
            }
            0x8014F57C => {
                cyc += 16;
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
                cur_pc = if b_taken { 0x8014F5C0 } else { 0x8014F5BC };
            }
            0x8014F5BC => {
                cyc += 1;
                p.r[29] = p.r[29].wrapping_add(0x00000FFF);
                cur_pc = 0x8014F5C0;
            }
            0x8014F5C0 => {
                cyc += 16;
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
                cur_pc = if b_taken { 0x8014F604 } else { 0x8014F600 };
            }
            0x8014F600 => {
                cyc += 1;
                p.r[30] = p.r[30].wrapping_add(0x00000FFF);
                cur_pc = 0x8014F604;
            }
            0x8014F604 => {
                cyc += 7;
                p.r[30] = ((p.r[30] as i32) >> 12) as u32;
                p.r[2] = p.r[28];
                p.r[3] = p.r[29];
                p.r[4] = p.r[30];
                p.r[5] = p.r[5].wrapping_add(0xFFFFFFFC);
                p.r[19] = p.r[19].wrapping_add(0xFFFFFFFF);
                cur_pc = 0x8014F528;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014F620 => {
                cyc += 7;
                p.w32(p.r[18].wrapping_add(0x00000004), p.r[2]);
                p.w32(p.r[18].wrapping_add(0x00000008), p.r[3]);
                p.r[20] = (p.r16(p.r[8].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.w32(p.r[18].wrapping_add(0x0000000C), p.r[4]);
                p.r[23] = p.r8(p.r[8].wrapping_add(0x00000008)) as u32;
                let b_taken = p.r[20] == 0u32;
                p.w32(p.r[18].wrapping_add(0x0000001C), p.r[13]);
                cur_pc = if b_taken { 0x8014F64C } else { 0x8014F63C };
            }
            0x8014F63C => {
                cyc += 4;
                p.r[21] = p.r8(p.r[8].wrapping_add(0x00000006)) as u32;
                                p.w16(p.r[18].wrapping_add(0x0000001C), p.r[21] as u16);
                p.w16(p.r[18].wrapping_add(0x0000001E), p.r[20] as u16);
                cur_pc = 0x8014F64C;
            }
            0x8014F64C => {
                cyc += 4;
                p.r[20] = p.r32(p.r[8].wrapping_add(0x0000000C));
                p.w32(p.r[18].wrapping_add(0x00000018), p.r[23]);
                let b_taken = p.r[20] == 0u32;
                p.r[21] = p.r32(p.r[16].wrapping_add(0x000000B0));
                if b_taken { p.cycles = cyc; p.pc = 0x8014F698; return; }
                cur_pc = 0x8014F65C;
            }
            0x8014F65C => {
                cyc += 4;
                p.r[22] = p.r32(p.r[16].wrapping_add(0x000000B4));
                p.r[23] = if (p.r[21] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[23] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8014F698; return; }
                cur_pc = 0x8014F66C;
            }
            0x8014F66C => {
                cyc += 2;
                let b_taken = (p.r[21] as i32) <= 0;
                p.r[4] = p.r32(p.r[22]);
                if b_taken { p.cycles = cyc; p.pc = 0x8014F688; return; }
                cur_pc = 0x8014F674;
            }
            0x8014F674 => {
                cyc += 3;
                                let b_taken = p.r[4] == p.r[8];
                p.r[21] = p.r[21].wrapping_add(0xFFFFFFFF);
                if b_taken { p.cycles = cyc; p.pc = 0x8014F698; return; }
                cur_pc = 0x8014F680;
            }
            0x8014F680 => {
                cyc += 2;
                p.r[22] = p.r[22].wrapping_add(0x00000004);
                cur_pc = 0x8014F66C;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014f688(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014F688 => {
                cyc += 4;
                p.r[21] = p.r32(p.r[16].wrapping_add(0x000000B0));
                p.w32(p.r[22], p.r[8]);
                p.r[21] = p.r[21].wrapping_add(0x00000001);
                p.w32(p.r[16].wrapping_add(0x000000B0), p.r[21]);
                cur_pc = 0x8014F698;
            }
            0x8014F698 => {
                cyc += 4;
                p.r[25] = p.r[25].wrapping_add(0x00000008);
                p.r[17] = p.r[17].wrapping_add(0xFFFFFFFF);
                p.r[18] = p.r[18].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x8014F178; return;
            }
            0x8014F6A8 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[16].wrapping_add(0x000000C8));
                                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014F6B8 => {
                cyc += 1;
                p.r[20] = p.r[31];
                cur_pc = 0x8014F6BC;
            }
            0x8014F6BC => {
                cyc += 2;
                let b_taken = (p.r[21] as i32) <= 0;
                p.r[4] = p.r[2];
                cur_pc = if b_taken { 0x8014F708 } else { 0x8014F6C4 };
            }
            0x8014F6C4 => {
                cyc += 14;
                p.r[6] = p.r32(p.r[22]);
                p.r[5] = p.r[3];
                p.r[19] = p.r32(p.r[6]);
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
                p.r[6] = p.r[7];
                p.cycles = cyc; p.pc = 0x8014EF98; return;
            }
            0x8014F6FC => {
                cyc += 3;
                p.r[21] = p.r[21].wrapping_add(0xFFFFFFFF);
                p.r[22] = p.r[22].wrapping_add(0x00000004);
                cur_pc = 0x8014F6BC;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014F708 => {
                cyc += 5;
                p.r[28] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[19] = p.r[12] >> 16;
                p.r[19] = p.r[19].wrapping_sub(p.r[28]);
                let b_taken = (p.r[19] as i32) >= 0;
                cur_pc = if b_taken { 0x8014F730 } else { 0x8014F71C };
            }
            0x8014F71C => {
                cyc += 5;
                p.r[19] = 0u32.wrapping_sub(p.r[19]);
                p.r[2] = ((p.r[2] as i32) >> (p.r[19] & 31)) as u32;
                p.r[3] = ((p.r[3] as i32) >> (p.r[19] & 31)) as u32;
                p.r[7] = ((p.r[7] as i32) >> (p.r[19] & 31)) as u32;
                cur_pc = 0x8014F744;
            }
            0x8014F730 => {
                cyc += 2;
                let b_taken = (p.r[19] as i32) <= 0;
                cur_pc = if b_taken { 0x8014F744 } else { 0x8014F738 };
            }
            0x8014F738 => {
                cyc += 3;
                p.r[2] = p.r[2] << (p.r[19] & 31);
                p.r[3] = p.r[3] << (p.r[19] & 31);
                p.r[7] = p.r[7] << (p.r[19] & 31);
                cur_pc = 0x8014F744;
            }
            0x8014F744 => {
                cyc += 3;
                p.r[31] = p.r[20];
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014F750 => {
                cyc += 4;
                p.w32(p.r[16].wrapping_add(0x00000030), p.r[31]);
                p.r[17] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[18] = p.r32(p.r[16].wrapping_add(0x00000018));
                p.r[25] = p.r32(p.r[16].wrapping_add(0x00000014));
                cur_pc = 0x8014F760;
            }
            0x8014F760 => {
                cyc += 2;
                let b_taken = (p.r[17] as i32) <= 0;
                p.r[21] = p.r[12] & 0xFFFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8014F8B8; return; }
                cur_pc = 0x8014F768;
            }
            0x8014F768 => {
                cyc += 4;
                p.r[22] = p.r32(p.r[18]);
                p.r[20] = p.r32(p.r[16].wrapping_add(0x00000008));
                let b_taken = p.r[22] != 0u32;
                p.r[4] = p.r[20].wrapping_add(0x00000080);
                if b_taken { p.cycles = cyc; p.pc = 0x8014F8A8; return; }
                cur_pc = 0x8014F778;
            }
            0x8014F778 => {
                cyc += 3;
                p.r[5] = p.r[25];
                p.r[31] = 0x8014F784;
                p.r[23] = p.r[20].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x8014F0CC; return;
            }
            0x8014F784 => {
                cyc += 1;
                p.r[22] = p.r32(p.r[16].wrapping_add(0x00000020));
                cur_pc = 0x8014F788;
            }
            0x8014F788 => {
                cyc += 2;
                let b_taken = (p.r[21] as i32) <= 0;
                p.r[4] = p.r[2];
                cur_pc = if b_taken { 0x8014F7D4 } else { 0x8014F790 };
            }
            0x8014F790 => {
                cyc += 14;
                p.r[6] = p.r32(p.r[22]);
                p.r[5] = p.r[3];
                p.r[29] = p.r32(p.r[6]);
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
                p.r[6] = p.r[7];
                p.cycles = cyc; p.pc = 0x8014EF98; return;
            }
            0x8014F7C8 => {
                cyc += 3;
                p.r[21] = p.r[21].wrapping_add(0xFFFFFFFF);
                p.r[22] = p.r[22].wrapping_add(0x00000004);
                cur_pc = 0x8014F788;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014F7D4 => {
                cyc += 16;
                p.r[4] = p.r[2].wrapping_add(p.r[9]);
                p.r[5] = p.r[3].wrapping_add(p.r[10]);
                p.r[6] = p.r[7].wrapping_add(p.r[11]);
                p.r[20] = p.r[8].wrapping_add(0x00000010);
                p.r[22] = p.r32(p.r[20]);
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
                p.cycles = cyc; p.pc = 0x8014EF98; return;
            }
            0x8014F814 => {
                cyc += 3;
                p.r[20] = p.r[2].wrapping_add(p.r[28]);
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[21] = p.r[3].wrapping_add(p.r[29]);
                if b_taken { p.cycles = cyc; p.pc = 0x8014F8A8; return; }
                cur_pc = 0x8014F820;
            }
            0x8014F820 => {
                cyc += 2;
                let b_taken = (p.r[21] as i32) <= 0;
                p.r[22] = p.r[7].wrapping_add(p.r[30]);
                if b_taken { p.cycles = cyc; p.pc = 0x8014F8A8; return; }
                cur_pc = 0x8014F828;
            }
            0x8014F828 => {
                cyc += 2;
                let b_taken = (p.r[22] as i32) <= 0;
                p.cycles = cyc; p.pc = if b_taken { 0x8014F8A8 } else { 0x8014F830 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014f830(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014F830 => {
                cyc += 5;
                p.r[20] = p.r8(p.r[8].wrapping_add(0x00000004)) as u32;
                                p.r[21] = if p.r[20] < 0x00000004 { 1 } else { 0 };
                let b_taken = p.r[21] != 0u32;
                p.r[23] = p.r[8].wrapping_add(0x00000030);
                cur_pc = if b_taken { 0x8014F8A0 } else { 0x8014F844 };
            }
            0x8014F844 => {
                cyc += 12;
                p.r[2] = p.r32(p.r[23]);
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
                p.cycles = cyc; p.pc = 0x8014EF98; return;
            }
            0x8014F874 => {
                cyc += 3;
                p.r[21] = p.r[2].wrapping_add(p.r[28]);
                let b_taken = (p.r[21] as i32) <= 0;
                p.r[23] = if p.r[20] < 0x00000005 { 1 } else { 0 };
                cur_pc = if b_taken { 0x8014F8A8 } else { 0x8014F880 };
            }
            0x8014F880 => {
                cyc += 2;
                let b_taken = p.r[23] != 0u32;
                p.r[22] = p.r[3].wrapping_add(p.r[29]);
                cur_pc = if b_taken { 0x8014F8A0 } else { 0x8014F888 };
            }
            0x8014F888 => {
                cyc += 2;
                let b_taken = (p.r[22] as i32) <= 0;
                p.r[23] = if p.r[20] < 0x00000006 { 1 } else { 0 };
                cur_pc = if b_taken { 0x8014F8A8 } else { 0x8014F890 };
            }
            0x8014F890 => {
                cyc += 2;
                let b_taken = p.r[23] != 0u32;
                p.r[22] = p.r[7].wrapping_add(p.r[30]);
                cur_pc = if b_taken { 0x8014F8A0 } else { 0x8014F898 };
            }
            0x8014F898 => {
                cyc += 2;
                let b_taken = (p.r[22] as i32) <= 0;
                cur_pc = if b_taken { 0x8014F8A8 } else { 0x8014F8A0 };
            }
            0x8014F8A0 => {
                cyc += 2;
                p.r[20] = 0x00000002;
                p.w32(p.r[18], p.r[20]);
                cur_pc = 0x8014F8A8;
            }
            0x8014F8A8 => {
                cyc += 4;
                p.r[25] = p.r[25].wrapping_add(0x00000008);
                p.r[17] = p.r[17].wrapping_add(0xFFFFFFFF);
                p.r[18] = p.r[18].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x8014F760; return;
            }
            0x8014F8B8 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[16].wrapping_add(0x00000030));
                                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014F8C8 => {
                cyc += 17;
                p.w32(p.r[16].wrapping_add(0x00000030), p.r[31]);
                p.r[4] = p.r[9];
                p.r[5] = p.r[10];
                p.r[6] = p.r[11];
                p.r[20] = p.r[8].wrapping_add(0x00000010);
                p.r[22] = p.r32(p.r[20]);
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
                p.cycles = cyc; p.pc = 0x8014EF98; return;
            }
            0x8014F90C => {
                cyc += 5;
                p.r[17] = p.r32(p.r[16].wrapping_add(0x000000C0));
                p.r[20] = p.r[2].wrapping_add(p.r[28]);
                p.r[20] = p.r[20].wrapping_sub(p.r[17]);
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[21] = p.r[3].wrapping_add(p.r[29]);
                cur_pc = if b_taken { 0x8014F9B8 } else { 0x8014F920 };
            }
            0x8014F920 => {
                cyc += 3;
                p.r[21] = p.r[21].wrapping_sub(p.r[17]);
                let b_taken = (p.r[21] as i32) <= 0;
                p.r[22] = p.r[7].wrapping_add(p.r[30]);
                cur_pc = if b_taken { 0x8014F9B8 } else { 0x8014F92C };
            }
            0x8014F92C => {
                cyc += 2;
                let b_taken = (p.r[22] as i32) <= 0;
                cur_pc = if b_taken { 0x8014F9B8 } else { 0x8014F934 };
            }
            0x8014F934 => {
                cyc += 5;
                p.r[20] = p.r8(p.r[8].wrapping_add(0x00000004)) as u32;
                                p.r[21] = if p.r[20] < 0x00000004 { 1 } else { 0 };
                let b_taken = p.r[21] != 0u32;
                p.r[23] = p.r[8].wrapping_add(0x00000030);
                cur_pc = if b_taken { 0x8014F9AC } else { 0x8014F948 };
            }
            0x8014F948 => {
                cyc += 12;
                p.r[2] = p.r32(p.r[23]);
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
                p.cycles = cyc; p.pc = 0x8014EF98; return;
            }
            0x8014F978 => {
                cyc += 4;
                p.r[21] = p.r[2].wrapping_add(p.r[28]);
                p.r[21] = p.r[21].wrapping_sub(p.r[17]);
                let b_taken = (p.r[21] as i32) <= 0;
                p.r[23] = if p.r[20] < 0x00000005 { 1 } else { 0 };
                cur_pc = if b_taken { 0x8014F9B8 } else { 0x8014F988 };
            }
            0x8014F988 => {
                cyc += 2;
                let b_taken = p.r[23] != 0u32;
                p.r[22] = p.r[3].wrapping_add(p.r[29]);
                cur_pc = if b_taken { 0x8014F9AC } else { 0x8014F990 };
            }
            0x8014F990 => {
                cyc += 3;
                p.r[22] = p.r[22].wrapping_sub(p.r[17]);
                let b_taken = (p.r[22] as i32) <= 0;
                p.r[23] = if p.r[20] < 0x00000006 { 1 } else { 0 };
                cur_pc = if b_taken { 0x8014F9B8 } else { 0x8014F99C };
            }
            0x8014F99C => {
                cyc += 2;
                let b_taken = p.r[23] != 0u32;
                p.r[22] = p.r[7].wrapping_add(p.r[30]);
                cur_pc = if b_taken { 0x8014F9AC } else { 0x8014F9A4 };
            }
            0x8014F9A4 => {
                cyc += 2;
                let b_taken = (p.r[22] as i32) <= 0;
                cur_pc = if b_taken { 0x8014F9B8 } else { 0x8014F9AC };
            }
            0x8014F9AC => {
                cyc += 3;
                p.w32(p.r[16].wrapping_add(0x000000BC), 0u32);
                p.r[20] = 0x00000001;
                p.w32(p.r[16].wrapping_add(0x000000B8), p.r[20]);
                cur_pc = 0x8014F9B8;
            }
            0x8014F9B8 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[16].wrapping_add(0x00000030));
                                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014F9C8 => {
                cyc += 18;
                p.w32(p.r[16].wrapping_add(0x00000030), p.r[31]);
                p.r[4] = p.r[9];
                p.r[5] = p.r[10];
                p.r[6] = p.r[11];
                p.r[17] = 0x00000000;
                p.r[20] = p.r[19].wrapping_add(0x00000004);
                p.r[22] = p.r32(p.r[20]);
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
                p.cycles = cyc; p.pc = 0x8014EF98; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014fa10(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014FA10 => {
                cyc += 3;
                p.r[20] = p.r[2].wrapping_add(p.r[28]);
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[21] = p.r[3].wrapping_add(p.r[29]);
                cur_pc = if b_taken { 0x8014FAA0 } else { 0x8014FA1C };
            }
            0x8014FA1C => {
                cyc += 2;
                let b_taken = (p.r[21] as i32) <= 0;
                p.r[22] = p.r[7].wrapping_add(p.r[30]);
                cur_pc = if b_taken { 0x8014FAA0 } else { 0x8014FA24 };
            }
            0x8014FA24 => {
                cyc += 2;
                let b_taken = (p.r[22] as i32) <= 0;
                cur_pc = if b_taken { 0x8014FAA0 } else { 0x8014FA2C };
            }
            0x8014FA2C => {
                cyc += 5;
                p.r[20] = p.r8(p.r[19]) as u32;
                                p.r[21] = if p.r[20] < 0x00000004 { 1 } else { 0 };
                let b_taken = p.r[21] != 0u32;
                p.r[23] = p.r[19].wrapping_add(0x00000024);
                cur_pc = if b_taken { 0x8014FA9C } else { 0x8014FA40 };
            }
            0x8014FA40 => {
                cyc += 12;
                p.r[2] = p.r32(p.r[23]);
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
                p.cycles = cyc; p.pc = 0x8014EF98; return;
            }
            0x8014FA70 => {
                cyc += 3;
                p.r[21] = p.r[2].wrapping_add(p.r[28]);
                let b_taken = (p.r[21] as i32) <= 0;
                p.r[23] = if p.r[20] < 0x00000005 { 1 } else { 0 };
                cur_pc = if b_taken { 0x8014FAA0 } else { 0x8014FA7C };
            }
            0x8014FA7C => {
                cyc += 2;
                let b_taken = p.r[23] != 0u32;
                p.r[22] = p.r[3].wrapping_add(p.r[29]);
                cur_pc = if b_taken { 0x8014FA9C } else { 0x8014FA84 };
            }
            0x8014FA84 => {
                cyc += 2;
                let b_taken = (p.r[22] as i32) <= 0;
                p.r[23] = if p.r[20] < 0x00000006 { 1 } else { 0 };
                cur_pc = if b_taken { 0x8014FAA0 } else { 0x8014FA8C };
            }
            0x8014FA8C => {
                cyc += 2;
                let b_taken = p.r[23] != 0u32;
                p.r[22] = p.r[7].wrapping_add(p.r[30]);
                cur_pc = if b_taken { 0x8014FA9C } else { 0x8014FA94 };
            }
            0x8014FA94 => {
                cyc += 2;
                let b_taken = (p.r[22] as i32) <= 0;
                cur_pc = if b_taken { 0x8014FAA0 } else { 0x8014FA9C };
            }
            0x8014FA9C => {
                cyc += 1;
                p.r[17] = 0x00000001;
                cur_pc = 0x8014FAA0;
            }
            0x8014FAA0 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[16].wrapping_add(0x00000030));
                                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014FAB0 => {
                cyc += 30;
                p.r[8] = 0x1F800000;
                p.w32(0x1F80006C, p.r[16]);
                p.r[16] = 0x1F800000;
                p.w32(0x1F800070, p.r[17]);
                p.w32(0x1F800074, p.r[18]);
                p.w32(0x1F800078, p.r[19]);
                p.w32(0x1F80007C, p.r[20]);
                p.w32(0x1F800080, p.r[21]);
                p.w32(0x1F800084, p.r[22]);
                p.w32(0x1F800088, p.r[23]);
                p.w32(0x1F80008C, p.r[29]);
                p.w32(0x1F800090, p.r[28]);
                p.w32(0x1F800094, p.r[4]);
                p.w32(0x1F800098, p.r[5]);
                p.w32(0x1F80009C, p.r[31]);
                p.w32(0x1F8000A0, p.r[30]);
                p.w32(0x1F800008, p.r[4]);
                p.r[23] = p.r32(p.r[4].wrapping_add(0x000000B4));
                p.r[18] = p.r[4].wrapping_add(0x000000B8);
                p.w32(0x1F800010, p.r[23]);
                p.w32(0x1F8000BC, p.r[23]);
                p.w32(0x1F800014, p.r[18]);
                p.r[22] = p.r[5].wrapping_add(0x00000004);
                p.w32(0x1F800018, p.r[22]);
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.w32(0x1F8000A4, p.r[7]);
                p.w32(0x1F8000A8, p.r[17]);
                p.w32(0x1F8000B0, 0u32);
                p.w32(0x1F8000B8, 0u32);
                p.r[17] = 0xFFFFFFFF;
                cur_pc = 0x8014FB28;
            }
            0x8014FB28 => {
                cyc += 9;
                p.w32(p.r[22], 0u32);
                p.w16(p.r[22].wrapping_add(0x0000001A), 0u32 as u16);
                p.w32(p.r[22].wrapping_add(0x00000014), 0u32);
                p.w16(p.r[22].wrapping_add(0x0000001C), p.r[17] as u16);
                p.w16(p.r[22].wrapping_add(0x0000001E), 0u32 as u16);
                p.w32(p.r[22].wrapping_add(0x00000018), 0u32);
                p.r[23] = p.r[23].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[23] as i32) > 0;
                p.r[22] = p.r[22].wrapping_add(0x00000020);
                cur_pc = if b_taken { 0x8014FB28 } else { 0x8014FB4C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014FB4C => {
                cyc += 2;
                p.r[17] = p.r32(p.r[16].wrapping_add(0x000000B4));
                p.r[18] = 0x0000000A;
                cur_pc = 0x8014FB54;
            }
            0x8014FB54 => {
                cyc += 4;
                p.w32(p.r[17], 0u32);
                p.r[18] = p.r[18].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[18] as i32) > 0;
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8014FB54 } else { 0x8014FB64 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014FB64 => {
                cyc += 4;
                p.r[8] = p.r32(p.r[4].wrapping_add(0x0000011C));
                p.r[19] = 0x00000001;
                let b_taken = p.r[8] == 0u32;
                p.r[20] = 0x00000064;
                cur_pc = if b_taken { 0x8014FB88 } else { 0x8014FB74 };
            }
            0x8014FB74 => {
                cyc += 4;
                p.r[18] = p.r8(p.r[8]) as u32;
                                let b_taken = p.r[18] != p.r[19];
                cur_pc = if b_taken { 0x8014FB88 } else { 0x8014FB84 };
            }
            0x8014FB84 => {
                cyc += 1;
                p.r[20] = p.r32(p.r[8].wrapping_add(0x00000010));
                cur_pc = 0x8014FB88;
            }
            0x8014FB88 => {
                cyc += 5;
                p.r[28] = p.r32(p.r[16].wrapping_add(0x00000090));
                p.r[30] = p.r32(p.r[16].wrapping_add(0x000000A0));
                p.r[29] = p.r32(p.r[16].wrapping_add(0x0000008C));
                p.r[31] = 0x8014FB9C;
                p.w32(p.r[16].wrapping_add(0x000000C0), p.r[20]);
                p.cycles = cyc; p.pc = 0x801495F8; return;
            }
            0x8014FB9C => {
                cyc += 3;
                p.r[8] = p.r32(p.r[2].wrapping_add(0x0000011C));
                let b_taken = p.r[6] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8014FC28; return; }
                cur_pc = 0x8014FBA8;
            }
            0x8014FBA8 => {
                cyc += 2;
                let b_taken = p.r[8] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8014FC28; return; }
                cur_pc = 0x8014FBB0;
            }
            0x8014FBB0 => {
                cyc += 13;
                p.op_mult(p.r[20], p.r[20]);
                p.r[18] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[12] = 0x00000000;
                p.r[18] = p.r[18] << 16;
                p.r[12] = p.r[18];
                p.w32(p.r[16].wrapping_add(0x000000AC), p.r[2]);
                p.r[20] = p.lo;
                p.r[9] = p.r32(p.r[4].wrapping_add(0x000000A8));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x000000AC));
                p.r[11] = p.r32(p.r[4].wrapping_add(0x000000B0));
                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[20]);
                p.r[31] = 0x8014FBE4;
                p.r[13] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8014EA60; return;
            }
            0x8014FBE4 => {
                cyc += 4;
                p.r[17] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[19] = p.r32(p.r[16].wrapping_add(0x000000B8));
                p.r[18] = p.r32(p.r[16].wrapping_add(0x00000018));
                p.r[22] = p.r32(p.r[16].wrapping_add(0x000000BC));
                p.cycles = cyc; p.pc = 0x8014FBF4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014fbf4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014FBF4 => {
                cyc += 2;
                let b_taken = (p.r[17] as i32) <= 0;
                cur_pc = if b_taken { 0x8014FC28 } else { 0x8014FBFC };
            }
            0x8014FBFC => {
                cyc += 2;
                let b_taken = p.r[19] != 0u32;
                p.r[23] = 0x00000000;
                cur_pc = if b_taken { 0x8014FC14 } else { 0x8014FC04 };
            }
            0x8014FC04 => {
                cyc += 4;
                p.r[20] = p.r32(p.r[18]);
                p.r[21] = 0x00000002;
                let b_taken = p.r[20] != p.r[21];
                cur_pc = if b_taken { 0x8014FC1C } else { 0x8014FC14 };
            }
            0x8014FC14 => {
                cyc += 2;
                p.w32(p.r[18], p.r[23]);
                p.r[22] = p.r[22].wrapping_add(0x00000001);
                cur_pc = 0x8014FC1C;
            }
            0x8014FC1C => {
                cyc += 3;
                p.r[17] = p.r[17].wrapping_add(0xFFFFFFFF);
                p.r[18] = p.r[18].wrapping_add(0x00000020);
                cur_pc = 0x8014FBF4;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014FC28 => {
                cyc += 5;
                p.r[28] = p.r32(p.r[16].wrapping_add(0x00000090));
                p.r[30] = p.r32(p.r[16].wrapping_add(0x000000A0));
                p.r[29] = p.r32(p.r[16].wrapping_add(0x0000008C));
                p.r[31] = 0x8014FC3C;
                p.w32(p.r[16].wrapping_add(0x000000BC), p.r[22]);
                p.cycles = cyc; p.pc = 0x80149438; return;
            }
            0x8014FC3C => {
                cyc += 2;
                let b_taken = (p.r[22] as i32) <= 0;
                p.r[17] = p.r32(p.r[16].wrapping_add(0x0000001C));
                cur_pc = if b_taken { 0x8014FCFC } else { 0x8014FC44 };
            }
            0x8014FC44 => {
                cyc += 3;
                p.w32(p.r[16].wrapping_add(0x000000AC), p.r[2]);
                let b_taken = p.r[2] == 0u32;
                p.r[12] = 0x00000001;
                cur_pc = if b_taken { 0x8014FCFC } else { 0x8014FC50 };
            }
            0x8014FC50 => {
                cyc += 7;
                p.r[18] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[19] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[17] = p.r[17] << 16;
                p.r[18] = p.r[18] & p.r[19];
                p.r[20] = p.r32(p.r[16].wrapping_add(0x00000008));
                let b_taken = p.r[18] == 0u32;
                p.r[12] = p.r[12] | p.r[17];
                cur_pc = if b_taken { 0x8014FCEC } else { 0x8014FC6C };
            }
            0x8014FC6C => {
                cyc += 2;
                let b_taken = p.r[20] == p.r[2];
                cur_pc = if b_taken { 0x8014FCEC } else { 0x8014FC74 };
            }
            0x8014FC74 => {
                cyc += 25;
                p.r[17] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[18] = p.r[2].wrapping_add(0x00000080);
                p.w32(p.r[17], p.r[18]);
                p.r[19] = p.r32(p.r[18]);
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
                p.r[23] = p.r[20];
                p.cycles = cyc; p.pc = 0x8014EF98; return;
            }
            0x8014FCD8 => {
                cyc += 5;
                p.r[9] = p.r[2];
                p.r[10] = p.r[3];
                p.r[11] = p.r[7];
                p.r[31] = 0x8014FCEC;
                p.r[13] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8014EA60; return;
            }
            0x8014FCEC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000AC));
                p.r[22] = p.r32(p.r[16].wrapping_add(0x000000BC));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000120));
                cur_pc = 0x8014FC3C;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014FCFC => {
                cyc += 16;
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014FD3C => {
                cyc += 5;
                p.r[8] = p.r32(p.r[28].wrapping_add(0x00000728));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = if p.r[8] < 0x00000029 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[8] << 1;
                cur_pc = if b_taken { 0x8014FD5C } else { 0x8014FD50 };
            }
            0x8014FD50 => {
                cyc += 3;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000398));
                cur_pc = 0x8014FD60;
            }
            0x8014FD5C => {
                cyc += 1;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000724));
                cur_pc = 0x8014FD60;
            }
            0x8014FD60 => {
                cyc += 21;
                p.r[2] = p.r[2].wrapping_add(p.r[8]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2], p.r[4]);
                p.r[3] = p.r32(p.r[5]);
                                p.w32(p.r[2].wrapping_add(0x00000004), p.r[3]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000004));
                                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000008));
                                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[3]);
                p.w16(p.r[2].wrapping_add(0x00000010), p.r[6] as u16);
                p.w16(p.r[2].wrapping_add(0x00000012), p.r[7] as u16);
                p.w32(p.r[2].wrapping_add(0x00000014), p.r[9]);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000728));
                                p.r[2] = if (p.r[3] as i32) < 200 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8014FDB8 } else { 0x8014FDB4 };
            }
            0x8014FDB4 => {
                cyc += 1;
                p.w32(p.r[28].wrapping_add(0x00000728), p.r[2]);
                cur_pc = 0x8014FDB8;
            }
            0x8014FDB8 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014FDC0 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000728));
                                p.r[5] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[28].wrapping_add(0x00000728), p.r[5]);
                let b_taken = (p.r[5] as i32) < 0;
                p.r[2] = if p.r[5] < 0x00000029 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x8014FE00; return; }
                cur_pc = 0x8014FDD8;
            }
            0x8014FDD8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] << 1;
                cur_pc = if b_taken { 0x8014FDEC } else { 0x8014FDE0 };
            }
            0x8014FDE0 => {
                cyc += 3;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000398));
                p.cycles = cyc; p.pc = 0x8014FDF0; return;
            }
            0x8014FDEC => {
                cyc += 1;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000724));
                p.cycles = cyc; p.pc = 0x8014FDF0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014fdf0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014FDF0 => {
                cyc += 4;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[4], p.r[3]);
                cur_pc = 0x8014FE00;
            }
            0x8014FE00 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000728));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014FE0C => {
                cyc += 5;
                p.r[2] = p.r[7];
                p.r[3] = p.r16(p.r[29].wrapping_add(0x00000010)) as u32;
                p.r[7] = p.r[7] << 16;
                let b_taken = p.r[7] != 0u32;
                cur_pc = if b_taken { 0x8014FE40 } else { 0x8014FE20 };
            }
            0x8014FE20 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[6].wrapping_add(0x00000010)) as u32;
                                p.w16(p.r[4], p.r[2] as u16);
                p.r[2] = p.r16(p.r[6].wrapping_add(0x00000012)) as u32;
                                p.w16(p.r[5], p.r[2] as u16);
                cur_pc = 0x8014FE48;
            }
            0x8014FE40 => {
                cyc += 2;
                p.w16(p.r[4], p.r[2] as u16);
                p.w16(p.r[5], p.r[3] as u16);
                cur_pc = 0x8014FE48;
            }
            0x8014FE48 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014FE50 => {
                cyc += 4;
                p.r[2] = 0x0000B504;
                p.r[2] = if (p.r[2] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF0);
                cur_pc = if b_taken { 0x8014FEDC } else { 0x8014FE60 };
            }
            0x8014FE60 => {
                cyc += 25;
                p.r[2] = p.r32(p.r[4]);
                p.r[3] = p.r32(p.r[6]);
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[2], p.r[2]);
                p.w32(p.r[29], p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[8] = p.lo;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                                p.op_mult(p.r[2], p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[7] = p.lo;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                                p.op_mult(p.r[2], p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r[8].wrapping_add(p.r[7]);
                p.r[3] = p.lo;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) < 0;
                p.op_mult(p.r[5], p.r[5]);
                cur_pc = if b_taken { 0x8014FED4 } else { 0x8014FEC4 };
            }
            0x8014FEC4 => {
                cyc += 4;
                p.r[9] = p.lo;
                p.r[2] = if (p.r[2] as i32) < (p.r[9] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8014FEE0 } else { 0x8014FED4 };
            }
            0x8014FED4 => {
                cyc += 2;
                p.r[2] = 0x00000000;
                cur_pc = 0x8014FEE0;
            }
            0x8014FEDC => {
                cyc += 1;
                p.r[2] = 0x00000001;
                cur_pc = 0x8014FEE0;
            }
            0x8014FEE0 => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000010);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014FEEC => {
                cyc += 14;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000039C));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF98);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[4].wrapping_add(0x0000011C));
                p.r[19] = p.r[6];
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.w32(p.r[28].wrapping_add(0x00000728), 0u32);
                cur_pc = 0x8014FF24;
            }
            0x8014FF24 => {
                cyc += 2;
                p.r[31] = 0x8014FF2C;
                p.cycles = cyc; p.pc = 0x8014FD3C; return;
            }
            0x8014FF2C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000010));
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80150504; return; }
                cur_pc = 0x8014FF3C;
            }
            0x8014FF3C => {
                cyc += 2;
                p.r[31] = 0x8014FF44;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x8014FDC0; return;
            }
            0x8014FF44 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) < 0;
                if b_taken { p.cycles = cyc; p.pc = 0x80150504; return; }
                cur_pc = 0x8014FF4C;
            }
            0x8014FF4C => {
                cyc += 10;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = p.r32(p.r[2]);
                                p.r[2] = p.r8(p.r[2]) as u32;
                                p.r[3] = p.r[2] & 0xFF;
                p.r[2] = if p.r[3] < 0x0000000E { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                cur_pc = if b_taken { 0x8014FF2C } else { 0x8014FF74 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014FF74 => {
                cyc += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001070));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014FF8C => {
                cyc += 9;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[16] = p.r32(p.r[5]);
                                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000007)) as u32;
                p.r[3] = 0x00000001;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x8014FF2C } else { 0x8014FFB0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014FFB0 => {
                cyc += 10;
                p.r[7] = p.r8(p.r[16].wrapping_add(0x00000005)) as u32;
                p.r[4] = p.r[16];
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.r[6] = p.r[19];
                p.r[2] = 0xFFFFFFFE;
                p.r[7] = p.r[7] << 24;
                p.r[7] = ((p.r[7] as i32) >> 24) as u32;
                p.r[7] = p.r[7] ^ p.r[2];
                p.r[31] = 0x8014FFD8;
                p.r[7] = if p.r[7] < 0x00000001 { 1 } else { 0 };
                p.cycles = cyc; p.pc = 0x80150694; return;
            }
            0x8014FFD8 => {
                cyc += 5;
                p.w32(p.r[19].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[19]);
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8014FF2C } else { 0x8014FFEC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8014FFEC => {
                cyc += 7;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[4] = p.r[19];
                p.r[6] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80150008;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80150A34; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

