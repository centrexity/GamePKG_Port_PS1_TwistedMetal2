// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8014D560 {
        if v_pc >= 0x8014C464 && v_pc <= 0x8014C720 { f_8014c464(p); return; }
        if v_pc >= 0x8014C728 && v_pc <= 0x8014C77C { f_8014c728(p); return; }
        if v_pc >= 0x8014C83C && v_pc <= 0x8014CAF4 { f_8014c83c(p); return; }
        if v_pc >= 0x8014CB08 && v_pc <= 0x8014CC1C { f_8014cb08(p); return; }
        if v_pc >= 0x8014CCDC && v_pc <= 0x8014CDFC { f_8014ccdc(p); return; }
        if v_pc >= 0x8014CE00 && v_pc <= 0x8014D07C { f_8014ce00(p); return; }
        if v_pc >= 0x8014D08C && v_pc <= 0x8014D324 { f_8014d08c(p); return; }
        if v_pc >= 0x8014D32C && v_pc <= 0x8014D550 { f_8014d32c(p); return; }
    } else {
        if v_pc >= 0x8014D560 && v_pc <= 0x8014D750 { f_8014d560(p); return; }
        if v_pc >= 0x8014D75C && v_pc <= 0x8014D840 { f_8014d75c(p); return; }
        if v_pc >= 0x8014D854 && v_pc <= 0x8014D960 { f_8014d854(p); return; }
        if v_pc >= 0x8014D96C && v_pc <= 0x8014DA80 { f_8014d96c(p); return; }
        if v_pc >= 0x8014DA84 && v_pc <= 0x8014DBA8 { f_8014da84(p); return; }
        if v_pc >= 0x8014DBB8 && v_pc <= 0x8014DD30 { f_8014dbb8(p); return; }
        if v_pc >= 0x8014DD5C && v_pc <= 0x8014DEDC { f_8014dd5c(p); return; }
        if v_pc >= 0x8014DEF8 && v_pc <= 0x8014E10C { f_8014def8(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_8014c464(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014C464 => {
                p.cycles += 48;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x00000028), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x0000002C), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.pc = 0x8014C524;
            }
            0x8014C524 => {
                p.cycles += 104;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x00000030), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x00000032), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x00000034), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x00000038), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x0000003A), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000008)) as u32;
                p.r[6] = p.r[29].wrapping_add(0x00000038);
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000108));
                p.r[5] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[5] = p.r[5] >> 5;
                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[8] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000004)) as u32;
                p.r[7] = p.r[17].wrapping_add(0u32);
                p.r[4] = p.r[29].wrapping_add(0x00000028);
                p.r[5] = p.r[29].wrapping_add(0x00000030);
                p.w32(p.r[29].wrapping_add(0x0000016C), p.r[9]);
                p.w32(p.r[29].wrapping_add(0x00000170), p.r[10]);
                p.r[2] = p.r[2].wrapping_add(p.r[8]);
                p.w16(p.r[29].wrapping_add(0x0000003C), p.r[2] as u16);
                p.r[2] = p.r[11] << 2;
                p.r[2] = p.r[7].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r[11] << 3;
                p.r[2] = p.r[7].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r[29].wrapping_add(0x000000C8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r[29].wrapping_add(0x000000CC);
                p.r[31] = 0x8014C6C4;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.pc = 0x801404F0;
                return;
            }
            0x8014C6C4 => {
                p.cycles += 4;
                p.r[4] = p.r[29].wrapping_add(0x000000D0);
                p.r[5] = p.r[29].wrapping_add(0x000000D4);
                p.r[31] = 0x8014C6D4;
                p.r[6] = p.r[29].wrapping_add(0x000000D8);
                p.pc = 0x8014D600;
                return;
            }
            0x8014C6D4 => {
                p.cycles += 7;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000000D0));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x000000D4));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x0000016C));
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000170));
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8014C70C } else { 0x8014C6F0 };
            }
            0x8014C6F0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000000D8));
                                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8014C728 } else { 0x8014C704 };
                if b_taken { return; }
            }
            0x8014C704 => {
                p.cycles += 2;
                p.pc = 0x8014C748;
                return;
            }
            0x8014C70C => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000000D8));
                                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8014C748 } else { 0x8014C720 };
                if b_taken { return; }
            }
            0x8014C720 => {
                p.cycles += 2;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000000D0));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x000000D4));
                p.pc = 0x8014C728;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014c728(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014C728 => {
                p.cycles += 4;
                                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8014C740 } else { 0x8014C738 };
            }
            0x8014C738 => {
                p.cycles += 2;
                p.w32(p.r[29].wrapping_add(0x000000DC), p.r[4]);
                p.pc = 0x8014C754;
            }
            0x8014C740 => {
                p.cycles += 2;
                p.w32(p.r[29].wrapping_add(0x000000DC), p.r[3]);
                p.pc = 0x8014C754;
            }
            0x8014C748 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000000D8));
                                p.w32(p.r[29].wrapping_add(0x000000DC), p.r[2]);
                p.pc = 0x8014C754;
            }
            0x8014C754 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000000DC));
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000140));
                p.r[4] = p.r[29].wrapping_add(0x000000DC);
                p.w32(p.r[29].wrapping_add(0x0000016C), p.r[9]);
                p.w32(p.r[29].wrapping_add(0x00000170), p.r[10]);
                p.r[2] = ((p.r[2] as i32) >> (p.r[12] & 31)) as u32;
                p.pc = 0x8014CBFC;
                return;
            }
            0x8014C770 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x4;
                let b_taken = p.r[5] != p.r[2];
                p.r[2] = if (p.r[5] as i32) < 2 { 1 } else { 0 };
                p.pc = if b_taken { 0x8014CC14 } else { 0x8014C77C };
                if b_taken { return; }
            }
            0x8014C77C => {
                p.cycles += 48;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x00000028), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x0000002C), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.pc = 0x8014C83C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014c83c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014C83C => {
                p.cycles += 155;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x00000030), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x00000032), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x00000034), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x00000038), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x0000003A), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x0000003C), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x00000040), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x00000042), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                p.r[6] = p.r[29].wrapping_add(0x00000038);
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000108));
                p.r[5] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[5] = p.r[5] >> 5;
                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[8] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000004)) as u32;
                p.r[7] = p.r[29].wrapping_add(0x00000040);
                p.r[4] = p.r[29].wrapping_add(0x00000028);
                p.r[5] = p.r[29].wrapping_add(0x00000030);
                p.w32(p.r[29].wrapping_add(0x0000016C), p.r[9]);
                p.r[2] = p.r[2].wrapping_add(p.r[8]);
                p.w16(p.r[29].wrapping_add(0x00000044), p.r[2] as u16);
                p.r[2] = p.r[11] << 2;
                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r[11] << 3;
                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r[11] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[11]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r[29].wrapping_add(0x000000C8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r[29].wrapping_add(0x000000CC);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.r[31] = 0x8014CAA8;
                p.w32(p.r[29].wrapping_add(0x00000170), p.r[10]);
                p.pc = 0x8014D680;
                return;
            }
            0x8014CAA8 => {
                p.cycles += 5;
                p.r[4] = p.r[29].wrapping_add(0x000000D0);
                p.r[5] = p.r[29].wrapping_add(0x000000D4);
                p.r[6] = p.r[29].wrapping_add(0x000000D8);
                p.r[31] = 0x8014CABC;
                p.r[7] = p.r[29].wrapping_add(0x000000E0);
                p.pc = 0x8014D614;
                return;
            }
            0x8014CABC => {
                p.cycles += 7;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000000D0));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x000000D4));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x0000016C));
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000170));
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8014CAF4 } else { 0x8014CAD8 };
            }
            0x8014CAD8 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000000D8));
                                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x8014CB18 } else { 0x8014CAEC };
                if b_taken { return; }
            }
            0x8014CAEC => {
                p.cycles += 2;
                p.pc = 0x8014CB58;
                return;
            }
            0x8014CAF4 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000000D8));
                                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8014CB58 } else { 0x8014CB08 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014cb08(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014CB08 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000000D0));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x000000D4));
                                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                p.pc = 0x8014CB18;
            }
            0x8014CB18 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8014CB3C } else { 0x8014CB20 };
            }
            0x8014CB20 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000000E0));
                                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8014CB70 } else { 0x8014CB34 };
            }
            0x8014CB34 => {
                p.cycles += 2;
                p.pc = 0x8014CBE4;
            }
            0x8014CB3C => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000000E0));
                                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8014CB70 } else { 0x8014CB50 };
            }
            0x8014CB50 => {
                p.cycles += 2;
                p.pc = 0x8014CBE4;
            }
            0x8014CB58 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000000D8));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x000000E0));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8014CBE8 } else { 0x8014CB70 };
            }
            0x8014CB70 => {
                p.cycles += 6;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000000D0));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x000000D4));
                                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8014CBA4 } else { 0x8014CB88 };
            }
            0x8014CB88 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000000D8));
                                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8014CBB8 } else { 0x8014CB9C };
            }
            0x8014CB9C => {
                p.cycles += 2;
                p.pc = 0x8014CBD8;
            }
            0x8014CBA4 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000000D8));
                                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8014CBD8 } else { 0x8014CBB8 };
            }
            0x8014CBB8 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000000D4));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000000D0));
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8014CBE8 } else { 0x8014CBD0 };
            }
            0x8014CBD0 => {
                p.cycles += 2;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.pc = 0x8014CBE8;
            }
            0x8014CBD8 => {
                p.cycles += 3;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x000000D8));
                p.pc = 0x8014CBE8;
            }
            0x8014CBE4 => {
                p.cycles += 1;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x000000E0));
                p.pc = 0x8014CBE8;
            }
            0x8014CBE8 => {
                p.cycles += 5;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000140));
                p.r[4] = p.r[29].wrapping_add(0x000000DC);
                p.w32(p.r[29].wrapping_add(0x0000016C), p.r[9]);
                p.w32(p.r[29].wrapping_add(0x00000170), p.r[10]);
                p.r[2] = ((p.r[3] as i32) >> (p.r[12] & 31)) as u32;
                p.pc = 0x8014CBFC;
            }
            0x8014CBFC => {
                p.cycles += 2;
                p.r[31] = 0x8014CC04;
                p.w32(p.r[29].wrapping_add(0x000000DC), p.r[2]);
                p.pc = 0x8014D368;
                return;
            }
            0x8014CC04 => {
                p.cycles += 4;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x0000016C));
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000170));
                p.pc = 0x8014CEBC;
                return;
            }
            0x8014CC14 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8014CEBC } else { 0x8014CC1C };
                if b_taken { return; }
            }
            0x8014CC1C => {
                p.cycles += 48;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x00000028), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[4] = p.r[4] >> 5;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000004)) as u32;
                p.r[6] = p.r[29].wrapping_add(0x000000C8);
                p.r[5] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[9]);
                p.r[5] = p.r[5] >> 5;
                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[10].wrapping_add(p.r[2]);
                p.r[8] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000004)) as u32;
                p.r[7] = p.r[29].wrapping_add(0x000000CC);
                p.r[4] = p.r[29].wrapping_add(0x00000028);
                p.r[5] = p.r[29].wrapping_add(0x000000E4);
                p.w32(p.r[29].wrapping_add(0x0000016C), p.r[9]);
                p.w32(p.r[29].wrapping_add(0x00000170), p.r[10]);
                p.pc = 0x8014CCDC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014ccdc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014CCDC => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_add(p.r[8]);
                p.r[31] = 0x8014CCE8;
                p.w16(p.r[29].wrapping_add(0x0000002C), p.r[2] as u16);
                p.pc = 0x801404C4;
                return;
            }
            0x8014CCE8 => {
                p.cycles += 5;
                p.r[4] = p.r[29].wrapping_add(0x000000D0);
                p.r[5] = p.r[29].wrapping_add(0x000000D4);
                p.r[6] = p.r[29].wrapping_add(0x000000D8);
                p.r[31] = 0x8014CCFC;
                p.r[7] = p.r[29].wrapping_add(0x000000E0);
                p.pc = 0x8014D614;
                return;
            }
            0x8014CCFC => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000000E0));
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000140));
                p.r[4] = p.r[29].wrapping_add(0x000000DC);
                p.r[2] = ((p.r[2] as i32) >> (p.r[11] & 31)) as u32;
                p.r[31] = 0x8014CD14;
                p.w32(p.r[29].wrapping_add(0x000000DC), p.r[2]);
                p.pc = 0x8014D368;
                return;
            }
            0x8014CD14 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000000DC));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x0000016C));
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000170));
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[2] < 0x00000FFF { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8014D2D4 } else { 0x8014CD30 };
                if b_taken { return; }
            }
            0x8014CD30 => {
                p.cycles += 4;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000016C), p.r[9]);
                p.r[31] = 0x8014CD40;
                p.w32(p.r[29].wrapping_add(0x00000170), p.r[10]);
                p.pc = 0x801555C4;
                return;
            }
            0x8014CD40 => {
                p.cycles += 12;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000000E0));
                p.r[3] = p.lo;
                                                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8014CD74 } else { 0x8014CD70 };
            }
            0x8014CD70 => {
                p.cycles += 1;
                p.on_break(0x8014CD70);
                return;
            }
            0x8014CD74 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8014CD8C } else { 0x8014CD80 };
            }
            0x8014CD80 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x8014CD8C } else { 0x8014CD88 };
            }
            0x8014CD88 => {
                p.cycles += 1;
                p.on_break(0x8014CD88);
                return;
            }
            0x8014CD8C => {
                p.cycles += 3;
                p.r[16] = p.lo;
                p.r[31] = 0x8014CD98;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x801555C4;
                return;
            }
            0x8014CD98 => {
                p.cycles += 12;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000008)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000000E0));
                p.r[3] = p.lo;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x0000016C));
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000170));
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8014CDCC } else { 0x8014CDC8 };
            }
            0x8014CDC8 => {
                p.cycles += 1;
                p.on_break(0x8014CDC8);
                return;
            }
            0x8014CDCC => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8014CDE4 } else { 0x8014CDD8 };
            }
            0x8014CDD8 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x8014CDE4 } else { 0x8014CDE0 };
            }
            0x8014CDE0 => {
                p.cycles += 1;
                p.on_break(0x8014CDE0);
                return;
            }
            0x8014CDE4 => {
                p.cycles += 3;
                p.r[4] = p.lo;
                let b_taken = (p.r[16] as i32) > 0;
                p.pc = if b_taken { 0x8014CDF4 } else { 0x8014CDF0 };
            }
            0x8014CDF0 => {
                p.cycles += 1;
                p.r[16] = 0u32 | 0x1;
                p.pc = 0x8014CDF4;
            }
            0x8014CDF4 => {
                p.cycles += 2;
                let b_taken = (p.r[4] as i32) > 0;
                p.r[2] = if (p.r[16] as i32) < 501 { 1 } else { 0 };
                p.pc = if b_taken { 0x8014CE00 } else { 0x8014CDFC };
                if b_taken { return; }
            }
            0x8014CDFC => {
                p.cycles += 1;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x8014CE00;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014ce00(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014CE00 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[4] as i32) < 501 { 1 } else { 0 };
                p.pc = if b_taken { 0x8014CE0C } else { 0x8014CE08 };
            }
            0x8014CE08 => {
                p.cycles += 1;
                p.r[16] = 0u32 | 0x1F4;
                p.pc = 0x8014CE0C;
            }
            0x8014CE0C => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8014CE18 } else { 0x8014CE14 };
            }
            0x8014CE14 => {
                p.cycles += 1;
                p.r[4] = 0u32 | 0x1F4;
                p.pc = 0x8014CE18;
            }
            0x8014CE18 => {
                p.cycles += 41;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000000E4));
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000100));
                                p.w32(p.r[11].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r16(p.r[11].wrapping_add(0x00000008)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.w16(p.r[11].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = p.r16(p.r[11].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w16(p.r[11].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000108));
                p.r[2] = p.r16(p.r[11].wrapping_add(0x00000008)) as u32;
                p.r[16] = p.r[16] << 1;
                p.r[3] = p.r[12] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w16(p.r[3].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = p.r16(p.r[11].wrapping_add(0x0000000A)) as u32;
                                p.w16(p.r[3].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[2] = p.r16(p.r[11].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r[12] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.w16(p.r[3].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = p.r16(p.r[11].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[3].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[3] = p.r[12] << 1;
                p.r[2] = p.r16(p.r[11].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[12]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w16(p.r[3].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = p.r16(p.r[11].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[3].wrapping_add(0x00000002), p.r[2] as u16);
                p.pc = 0x8014CEBC;
            }
            0x8014CEBC => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000000DC));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[2] < 0x00000FFF { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8014D2D4 } else { 0x8014CED4 };
                if b_taken { return; }
            }
            0x8014CED4 => {
                p.cycles += 10;
                p.r[3] = p.r8(p.r[19].wrapping_add(0x00000001)) as u32;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000100));
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000000E)) as u32;
                p.r[7] = p.r[19].wrapping_add(0x00000010);
                p.r[21] = p.r[7].wrapping_add(0u32);
                p.r[5] = p.r[3] & 0xFF;
                p.r[2] = p.r[2] >> 3;
                p.r[3] = p.r[2] & 0x7;
                let b_taken = p.r[3] == 0u32;
                p.r[16] = p.r[11].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8014CFA4 } else { 0x8014CEFC };
            }
            0x8014CEFC => {
                p.cycles += 12;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000000F)) as u32;
                p.r[18] = p.r[3].wrapping_add(0u32);
                p.r[2] = p.r[2] & 0xF;
                p.r[2] = p.r[2] << 2;
                p.r[20] = p.r[7].wrapping_add(p.r[2]);
                p.r[2] = p.r[18] ^ 0x1;
                p.r[4] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.r[2] = p.r[5] ^ 0x1;
                p.r[3] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.r[2] = if (p.r[18] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8014CF30 } else { 0x8014CF2C };
            }
            0x8014CF2C => {
                p.cycles += 1;
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.pc = 0x8014CF30;
            }
            0x8014CF30 => {
                p.cycles += 2;
                let b_taken = p.r[18] == 0u32;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8014CFF8 } else { 0x8014CF38 };
            }
            0x8014CF38 => {
                p.cycles += 5;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000108));
                p.r[30] = p.r[4] << 1;
                p.r[23] = p.r[3] << 2;
                p.r[22] = p.r[12] << 2;
                p.r[5] = p.r[21].wrapping_add(0u32);
                p.pc = 0x8014CF4C;
            }
            0x8014CF4C => {
                p.cycles += 14;
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.r[4] = p.r16(p.r[20].wrapping_add(0x00000000)) as u32;
                p.r[20] = p.r[20].wrapping_add(p.r[30]);
                p.r[11] = p.r32(p.r[29].wrapping_add(0x000000F8));
                p.r[21] = p.r[21].wrapping_add(p.r[23]);
                p.r[16] = p.r[16].wrapping_add(p.r[22]);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000168), p.r[7]);
                p.w32(p.r[29].wrapping_add(0x0000016C), p.r[9]);
                p.w32(p.r[29].wrapping_add(0x00000170), p.r[10]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 13) as u32;
                p.r[31] = 0x8014CF84;
                p.r[4] = p.r[11].wrapping_add(p.r[4]);
                p.pc = 0x80140670;
                return;
            }
            0x8014CF84 => {
                p.cycles += 6;
                p.r[2] = if (p.r[17] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000168));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x0000016C));
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000170));
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[21].wrapping_add(0u32);
                p.pc = if b_taken { 0x8014CF4C } else { 0x8014CF9C };
                if p.cycles >= p.next_event { return; }
            }
            0x8014CF9C => {
                p.cycles += 2;
                p.pc = 0x8014CFF8;
            }
            0x8014CFA4 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000010));
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000100));
                                p.w32(p.r[12].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = if (p.r[5] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8014CFF8 } else { 0x8014CFC0 };
            }
            0x8014CFC0 => {
                p.cycles += 11;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000108));
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000014));
                p.r[3] = p.r[11] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000018));
                p.r[16] = p.r[16].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = 0u32 | 0x4;
                let b_taken = p.r[5] != p.r[2];
                p.pc = if b_taken { 0x8014CFF8 } else { 0x8014CFEC };
            }
            0x8014CFEC => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x0000001C));
                p.r[16] = p.r[16].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x8014CFF8;
            }
            0x8014CFF8 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000000)) as u32;
                                p.r[5] = p.r[2] & 0x7F;
                let b_taken = p.r[5] == 0u32;
                p.pc = if b_taken { 0x8014D09C } else { 0x8014D00C };
                if b_taken { return; }
            }
            0x8014D00C => {
                p.cycles += 28;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000000F)) as u32;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000100));
                p.r[2] = p.r[2] >> 2;
                p.r[2] = p.r[2] & 0x1C;
                p.r[7] = p.r[7].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000130), p.r[7]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000000));
                p.r[4] = p.r[12].wrapping_add(0x0000000C);
                p.r[11] = p.r[7].wrapping_add(0u32);
                p.r[11] = p.r[11].wrapping_add(0x00000004);
                p.w32(p.r[12].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = p.r16(p.r[11].wrapping_add(0x00000002)) as u32;
                p.r[3] = p.r32(p.r[11].wrapping_add(0x00000000));
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000108));
                p.r[11] = p.r[11].wrapping_add(0x00000004);
                p.w32(p.r[29].wrapping_add(0x00000130), p.r[11]);
                p.r[6] = p.r[12] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[6]);
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[3]);
                p.r[3] = p.r32(p.r[11].wrapping_add(0x00000000));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[4].wrapping_add(p.r[6]);
                p.w32(p.r[29].wrapping_add(0x00000110), p.r[2]);
                p.r[2] = 0u32 | 0x4;
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[3]);
                let b_taken = p.r[5] != p.r[2];
                p.r[11] = p.r[11].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8014D08C } else { 0x8014D07C };
                if b_taken { return; }
            }
            0x8014D07C => {
                p.cycles += 4;
                p.w32(p.r[29].wrapping_add(0x00000130), p.r[11]);
                p.r[2] = p.r32(p.r[11].wrapping_add(0x00000000));
                p.r[4] = p.r[4].wrapping_add(p.r[6]);
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x8014D08C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014d08c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014D08C => {
                p.cycles += 4;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000130));
                                p.r[11] = p.r[11].wrapping_add(0x00000004);
                p.w32(p.r[29].wrapping_add(0x00000130), p.r[11]);
                p.pc = 0x8014D09C;
            }
            0x8014D09C => {
                p.cycles += 7;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000128));
                                p.r[2] = p.r32(p.r[12].wrapping_add(0x00000018));
                p.r[3] = 0x7FF80000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8014D0CC } else { 0x8014D0B8 };
            }
            0x8014D0B8 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[12].wrapping_add(0x0000001A)) as u32;
                                p.r[2] = p.r[2] >> 3;
                p.r[2] = p.r[2] & 0xFFF;
                p.w32(p.r[29].wrapping_add(0x000000DC), p.r[2]);
                p.pc = 0x8014D0CC;
            }
            0x8014D0CC => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000000));
                                p.r[2] = p.r[2] & 0x80;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8014D0FC } else { 0x8014D0E0 };
            }
            0x8014D0E0 => {
                p.cycles += 7;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000128));
                                p.r[2] = p.r32(p.r[11].wrapping_add(0x00000018));
                p.r[3] = 0x00020000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8014D280 } else { 0x8014D0FC };
            }
            0x8014D0FC => {
                p.cycles += 24;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000003)) as u32;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000100));
                p.r[3] = 0x1F800000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000060));
                p.r[2] = p.r[2] << 2;
                p.r[16] = p.r[12].wrapping_add(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[3]);
                p.r[2] = 0x1F800000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000064));
                                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0x1F800000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000068));
                                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[2]);
                p.r[11] = p.r32(p.r[29].wrapping_add(0x000000E8));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000000DC));
                p.r[2] = p.r32(p.r[11].wrapping_add(0x00000000));
                p.r[5] = p.r[16].wrapping_add(0x00000004);
                p.r[4] = p.r[4] << 2;
                p.w32(p.r[29].wrapping_add(0x0000016C), p.r[9]);
                p.w32(p.r[29].wrapping_add(0x00000170), p.r[10]);
                p.r[31] = 0x8014D15C;
                p.r[4] = p.r[2].wrapping_add(p.r[4]);
                p.pc = 0x80144BA0;
                return;
            }
            0x8014D15C => {
                p.cycles += 10;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000003)) as u32;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000100));
                                p.w8(p.r[5].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[12] = p.r32(p.r[29].wrapping_add(0x000000E8));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000000DC));
                p.r[2] = p.r32(p.r[12].wrapping_add(0x00000000));
                p.r[4] = p.r[4] << 2;
                p.r[31] = 0x8014D184;
                p.r[4] = p.r[2].wrapping_add(p.r[4]);
                p.pc = 0x80144BA0;
                return;
            }
            0x8014D184 => {
                p.cycles += 9;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000128));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x0000016C));
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000170));
                p.r[3] = p.r32(p.r[11].wrapping_add(0x00000018));
                p.r[12] = p.r[16].wrapping_add(0x00000010);
                p.r[2] = 0x00020000;
                p.r[3] = p.r[3] & p.r[2];
                let b_taken = p.r[3] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000100), p.r[12]);
                p.pc = if b_taken { 0x8014D1D8 } else { 0x8014D1A8 };
            }
            0x8014D1A8 => {
                p.cycles += 12;
                p.r[2] = 0x1F800000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000006C));
                                p.w32(p.r[16].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x1F800000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000070));
                                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0x1F800000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000074));
                p.pc = 0x8014D200;
            }
            0x8014D1D8 => {
                p.cycles += 10;
                p.r[2] = 0x1F800000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000060));
                                p.w32(p.r[16].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x1F800000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000064));
                                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0x1F800000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000068));
                p.pc = 0x8014D200;
            }
            0x8014D200 => {
                p.cycles += 7;
                                p.w32(p.r[16].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000000));
                                p.r[2] = p.r[2] & 0x80;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8014D240 } else { 0x8014D21C };
            }
            0x8014D21C => {
                p.cycles += 9;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000130));
                                p.r[2] = p.r32(p.r[11].wrapping_add(0x00000000));
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000100));
                                p.w32(p.r[12].wrapping_add(0x00000008), p.r[2]);
                p.r[11] = p.r8(p.r[29].wrapping_add(0x00000110)) as u32;
                                p.w8(p.r[12].wrapping_add(0x00000004), p.r[11] as u8);
                p.pc = 0x8014D240;
            }
            0x8014D240 => {
                p.cycles += 12;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x000000E8));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000100));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000000DC));
                p.r[2] = p.r32(p.r[12].wrapping_add(0x00000000));
                p.r[11] = p.r[5].wrapping_add(0u32);
                p.r[11] = p.r[11].wrapping_add(0x0000000C);
                p.r[4] = p.r[4] << 2;
                p.w32(p.r[29].wrapping_add(0x00000100), p.r[11]);
                p.w32(p.r[29].wrapping_add(0x0000016C), p.r[9]);
                p.w32(p.r[29].wrapping_add(0x00000170), p.r[10]);
                p.r[31] = 0x8014D270;
                p.r[4] = p.r[2].wrapping_add(p.r[4]);
                p.pc = 0x80144BA0;
                return;
            }
            0x8014D270 => {
                p.cycles += 4;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x0000016C));
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000170));
                p.pc = 0x8014D2D4;
            }
            0x8014D280 => {
                p.cycles += 13;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000003)) as u32;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000100));
                                p.w8(p.r[12].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[11] = p.r32(p.r[29].wrapping_add(0x000000E8));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000000DC));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000100));
                p.r[2] = p.r32(p.r[11].wrapping_add(0x00000000));
                p.r[4] = p.r[4] << 2;
                p.w32(p.r[29].wrapping_add(0x0000016C), p.r[9]);
                p.w32(p.r[29].wrapping_add(0x00000170), p.r[10]);
                p.r[31] = 0x8014D2B4;
                p.r[4] = p.r[2].wrapping_add(p.r[4]);
                p.pc = 0x80144BA0;
                return;
            }
            0x8014D2B4 => {
                p.cycles += 8;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000003)) as u32;
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000100));
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[12].wrapping_add(p.r[2]);
                p.r[2] = p.r[2].wrapping_add(0x00000004);
                p.w32(p.r[29].wrapping_add(0x00000100), p.r[2]);
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000170));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x0000016C));
                p.pc = 0x8014D2D4;
            }
            0x8014D2D4 => {
                p.cycles += 10;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000128));
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000118));
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000002)) as u32;
                p.r[3] = p.r32(p.r[11].wrapping_add(0x00000010));
                p.r[12] = p.r[12].wrapping_add(0x00000001);
                p.r[2] = p.r[2] << 2;
                p.r[19] = p.r[19].wrapping_add(p.r[2]);
                p.r[3] = if p.r[12] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000118), p.r[12]);
                p.pc = if b_taken { 0x8014C3EC } else { 0x8014D2FC };
                if b_taken { return; }
            }
            0x8014D2FC => {
                p.cycles += 10;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x000000F0));
                p.r[12] = p.r32(p.r[29].wrapping_add(0x00000160));
                p.r[2] = p.r32(p.r[11].wrapping_add(0x00000004));
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000120));
                p.r[12] = p.r[12].wrapping_add(0x00000014);
                p.w32(p.r[29].wrapping_add(0x00000160), p.r[12]);
                p.r[11] = p.r[11].wrapping_add(0x00000001);
                p.r[2] = if (p.r[11] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000120), p.r[11]);
                p.pc = if b_taken { 0x8014C2F8 } else { 0x8014D324 };
                if b_taken { return; }
            }
            0x8014D324 => {
                p.cycles += 2;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000100));
                p.r[12] = p.r32(p.r[29].wrapping_add(0x000000E8));
                p.pc = 0x8014D32C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014d32c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014D32C => {
                p.cycles += 15;
                                p.w32(p.r[12].wrapping_add(0x00000008), p.r[11]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000019C));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000198));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000194));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000190));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000018C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000188));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000184));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000180));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000017C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000178));
                p.r[29] = p.r[29].wrapping_add(0x000001A0);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014D368 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = if (p.r[2] as i32) < 1024 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8014D3EC } else { 0x8014D37C };
            }
            0x8014D37C => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = if (p.r[2] as i32) < 4096 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8014D3A8 } else { 0x8014D390 };
            }
            0x8014D390 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFC00);
                p.r[2] = ((p.r[2] as i32) >> 2) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000400);
                p.pc = 0x8014D3E8;
            }
            0x8014D3A8 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = if (p.r[2] as i32) < 16384 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8014D3D4 } else { 0x8014D3BC };
            }
            0x8014D3BC => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFF000);
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000700);
                p.pc = 0x8014D3E8;
            }
            0x8014D3D4 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFC000);
                p.r[2] = ((p.r[2] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000D00);
                p.pc = 0x8014D3E8;
            }
            0x8014D3E8 => {
                p.cycles += 1;
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x8014D3EC;
            }
            0x8014D3EC => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014D3F4 => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.r[20] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.r[21] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                let b_taken = (p.r[20] as i32) <= 0;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = if b_taken { 0x8014D4A4 } else { 0x8014D424 };
            }
            0x8014D424 => {
                p.cycles += 3;
                p.r[19] = 0u32 | 0xE8;
                p.r[18] = 0u32.wrapping_add(0u32);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.pc = 0x8014D430;
            }
            0x8014D430 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[2] = if (p.r[17] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8014D48C } else { 0x8014D440 };
            }
            0x8014D440 => {
                p.cycles += 19;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x0000071C));
                                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[6].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[3] = p.r[6].wrapping_add(p.r[18]);
                p.w32(p.r[3].wrapping_add(0x000000E8), p.r[4]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                p.w32(p.r[3].wrapping_add(0x000000F8), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000018));
                p.r[5] = p.r[16].wrapping_add(0x00000004);
                p.r[6] = p.r[6].wrapping_add(p.r[19]);
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                p.r[4] = p.r[4] << 5;
                p.r[31] = 0x8014D48C;
                p.r[4] = p.r[21].wrapping_add(p.r[4]);
                p.pc = 0x80153FE4;
                return;
            }
            0x8014D48C => {
                p.cycles += 6;
                p.r[19] = p.r[19].wrapping_add(0x00000014);
                p.r[18] = p.r[18].wrapping_add(0x00000014);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[20] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000020);
                p.pc = if b_taken { 0x8014D430 } else { 0x8014D4A4 };
                if p.cycles >= p.next_event { return; }
            }
            0x8014D4A4 => {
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
            0x8014D4CC => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF0);
                p.r[10] = 0u32.wrapping_add(0u32);
                p.r[9] = 0u32 | 0x1;
                p.r[11] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.r[8] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8014D5F4 } else { 0x8014D4F4 };
                if b_taken { return; }
            }
            0x8014D4F4 => {
                p.cycles += 19;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 13) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[11]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.w16(p.r[29].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = p.r16(p.r[5].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 13) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[11]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000002)) as u32;
                                p.w16(p.r[29].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[6] == p.r[2];
                p.r[2] = 0u32 | 0x4;
                p.pc = if b_taken { 0x8014D550 } else { 0x8014D540 };
            }
            0x8014D540 => {
                p.cycles += 2;
                let b_taken = p.r[6] == p.r[2];
                p.r[2] = 0u32 | 0x6;
                p.pc = if b_taken { 0x8014D550 } else { 0x8014D548 };
            }
            0x8014D548 => {
                p.cycles += 2;
                let b_taken = p.r[6] != p.r[2];
                p.pc = if b_taken { 0x8014D560 } else { 0x8014D550 };
                if b_taken { return; }
            }
            0x8014D550 => {
                p.cycles += 4;
                p.r[10] = 0u32 | 0x3;
                p.r[9] = 0u32 | 0x2;
                p.r[8] = 0u32 | 0x1;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014D560;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014d560(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014D560 => {
                p.cycles += 4;
                p.r[2] = (p.r16(p.r[29].wrapping_add(0x00000000)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) < 0;
                p.pc = if b_taken { 0x8014D598 } else { 0x8014D570 };
            }
            0x8014D570 => {
                p.cycles += 4;
                p.r[2] = (p.r16(p.r[29].wrapping_add(0x00000002)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) < 0;
                p.pc = if b_taken { 0x8014D58C } else { 0x8014D580 };
            }
            0x8014D580 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[10] << 5;
                p.pc = 0x8014D5BC;
            }
            0x8014D58C => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[9] << 5;
                p.pc = 0x8014D5BC;
            }
            0x8014D598 => {
                p.cycles += 4;
                p.r[2] = (p.r16(p.r[29].wrapping_add(0x00000002)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) < 0;
                p.pc = if b_taken { 0x8014D5B4 } else { 0x8014D5A8 };
            }
            0x8014D5A8 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[8] << 5;
                p.pc = 0x8014D5BC;
            }
            0x8014D5B4 => {
                p.cycles += 2;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x0000000D)) as u32;
                p.r[3] = p.r[7] << 5;
                p.pc = 0x8014D5BC;
            }
            0x8014D5BC => {
                p.cycles += 14;
                p.r[2] = p.r[2] & 0x1F;
                p.r[2] = p.r[2] | p.r[3];
                p.w8(p.r[5].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[10] = 0u32.wrapping_add(0u32);
                p.r[9] = 0u32 | 0x1;
                p.r[8] = 0u32 | 0x2;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000002)) as u32;
                p.r[7] = 0u32 | 0x3;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[2] = p.r[2] << 2;
                p.r[3] = if p.r[6] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.pc = if b_taken { 0x8014D4F4 } else { 0x8014D5F4 };
                if b_taken { return; }
            }
            0x8014D5F4 => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000010);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014D600 => {
                p.cycles += 5;
                let v_c2 = p.gte.read_data(17); p.w32(p.r[4].wrapping_add(0x00000000), v_c2);
                let v_c2 = p.gte.read_data(18); p.w32(p.r[5].wrapping_add(0x00000000), v_c2);
                let v_c2 = p.gte.read_data(19); p.w32(p.r[6].wrapping_add(0x00000000), v_c2);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014D614 => {
                p.cycles += 6;
                let v_c2 = p.gte.read_data(16); p.w32(p.r[4].wrapping_add(0x00000000), v_c2);
                let v_c2 = p.gte.read_data(17); p.w32(p.r[5].wrapping_add(0x00000000), v_c2);
                let v_c2 = p.gte.read_data(18); p.w32(p.r[6].wrapping_add(0x00000000), v_c2);
                let v_c2 = p.gte.read_data(19); p.w32(p.r[7].wrapping_add(0x00000000), v_c2);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014D62C => {
                p.cycles += 5;
                let v_c2 = p.gte.read_data(12); p.w32(p.r[4].wrapping_add(0x00000000), v_c2);
                let v_c2 = p.gte.read_data(13); p.w32(p.r[5].wrapping_add(0x00000000), v_c2);
                let v_c2 = p.gte.read_data(14); p.w32(p.r[6].wrapping_add(0x00000000), v_c2);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014D640 => {
                p.cycles += 5;
                let v_c2 = p.gte.read_data(20); p.w32(p.r[4].wrapping_add(0x00000000), v_c2);
                let v_c2 = p.gte.read_data(21); p.w32(p.r[5].wrapping_add(0x00000000), v_c2);
                let v_c2 = p.gte.read_data(22); p.w32(p.r[6].wrapping_add(0x00000000), v_c2);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014D654 => {
                p.cycles += 8;
                p.r[8] = p.gte.read_ctrl(24);
                p.r[9] = p.gte.read_ctrl(25);
                p.r[8] = ((p.r[8] as i32) >> 16) as u32;
                p.r[9] = ((p.r[9] as i32) >> 16) as u32;
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[8]);
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[9]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014D674 => {
                p.cycles += 3;
                p.r[2] = p.gte.read_ctrl(26);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014D680 => {
                p.cycles += 30;
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000000)); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000000)); p.gte.write_data(2, v_c2);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000004)); p.gte.write_data(3, v_c2);
                let v_c2 = p.r32(p.r[6].wrapping_add(0x00000000)); p.gte.write_data(4, v_c2);
                let v_c2 = p.r32(p.r[6].wrapping_add(0x00000004)); p.gte.write_data(5, v_c2);
                                p.gte.execute(0x4A280030);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000018));
                let v_c2 = p.gte.read_data(12); p.w32(p.r[8].wrapping_add(0x00000000), v_c2);
                let v_c2 = p.gte.read_data(13); p.w32(p.r[9].wrapping_add(0x00000000), v_c2);
                let v_c2 = p.gte.read_data(14); p.w32(p.r[10].wrapping_add(0x00000000), v_c2);
                p.r[3] = p.gte.read_ctrl(31);
                let v_c2 = p.r32(p.r[7].wrapping_add(0x00000000)); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[7].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                                p.gte.execute(0x4A180001);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000024));
                let v_c2 = p.gte.read_data(14); p.w32(p.r[8].wrapping_add(0x00000000), v_c2);
                let v_c2 = p.gte.read_data(8); p.w32(p.r[9].wrapping_add(0x00000000), v_c2);
                p.r[8] = p.gte.read_ctrl(31);
                p.r[2] = p.gte.read_data(19);
                p.r[8] = p.r[8] | p.r[3];
                p.w32(p.r[10].wrapping_add(0x00000000), p.r[8]);
                let j_tgt = p.r[31];
                p.r[2] = ((p.r[2] as i32) >> 2) as u32;
                p.pc = j_tgt;
                return;
            }
            0x8014D700 => {
                p.cycles += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFA0);
                p.r[6] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[19]);
                p.r[19] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[18]);
                p.r[18] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[16]);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[17]);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0x00000D4C);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[31]);
                p.r[31] = 0x8014D73C;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x801388B8;
                return;
            }
            0x8014D73C => {
                p.cycles += 2;
                p.r[31] = 0x8014D744;
                p.pc = 0x8014DB3C;
                return;
            }
            0x8014D744 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x80;
                p.w8(p.r[29].wrapping_add(0x00000040), p.r[2] as u8);
                p.r[4] = 0u32 | 0xE;
                p.pc = 0x8014D750;
            }
            0x8014D750 => {
                p.cycles += 3;
                p.r[5] = p.r[29].wrapping_add(0x00000040);
                p.r[31] = 0x8014D75C;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013A72C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014d75c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014D75C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0xE;
                p.pc = if b_taken { 0x8014D750 } else { 0x8014D764 };
                if b_taken { return; }
            }
            0x8014D764 => {
                p.cycles += 1;
                p.r[2] = p.r[16] & 0xFF;
                p.pc = 0x8014D768;
            }
            0x8014D768 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[18] & 0xFF;
                p.pc = if b_taken { 0x8014D7B8 } else { 0x8014D770 };
            }
            0x8014D770 => {
                p.cycles += 4;
                p.r[4] = 0x801A0000;
                p.r[4] = p.r[4].wrapping_add(0x00004710);
                p.r[31] = 0x8014D780;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x8013CF8C;
                return;
            }
            0x8014D780 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[17] as i32) < 300 { 1 } else { 0 };
                p.pc = if b_taken { 0x8014D794 } else { 0x8014D788 };
            }
            0x8014D788 => {
                p.cycles += 3;
                p.r[16] = 0u32 | 0x1;
                p.r[18] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014D764;
                if p.cycles >= p.next_event { return; }
            }
            0x8014D794 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8014D7A4 } else { 0x8014D79C };
            }
            0x8014D79C => {
                p.cycles += 2;
                p.r[16] = 0u32 | 0x1;
                p.pc = 0x8014D764;
                if p.cycles >= p.next_event { return; }
            }
            0x8014D7A4 => {
                p.cycles += 3;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[31] = 0x8014D7B0;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014510C;
                return;
            }
            0x8014D7B0 => {
                p.cycles += 2;
                p.r[2] = p.r[16] & 0xFF;
                p.pc = 0x8014D768;
                if p.cycles >= p.next_event { return; }
            }
            0x8014D7B8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8014D7CC } else { 0x8014D7C0 };
            }
            0x8014D7C0 => {
                p.cycles += 3;
                p.w32(p.r[19].wrapping_add(0x00000000), 0u32);
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014D800;
            }
            0x8014D7CC => {
                p.cycles += 4;
                p.r[2] = 0x801A0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004714));
                                p.w32(p.r[19].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x8014D7DC;
            }
            0x8014D7DC => {
                p.cycles += 2;
                p.r[31] = 0x8014D7E4;
                p.pc = 0x8014DB3C;
                return;
            }
            0x8014D7E4 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x2;
                p.r[5] = 0x801A0000;
                p.r[5] = p.r[5].wrapping_add(0x00004710);
                p.r[31] = 0x8014D7F8;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013A72C;
                return;
            }
            0x8014D7F8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8014D7DC } else { 0x8014D800 };
                if p.cycles >= p.next_event { return; }
            }
            0x8014D800 => {
                p.cycles += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[29] = p.r[29].wrapping_add(0x00000060);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014D820 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8014D830;
                p.pc = 0x8014D700;
                return;
            }
            0x8014D830 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014D840 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0u32);
                let b_taken = p.r[6] == 0u32;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.pc = if b_taken { 0x8014D85C } else { 0x8014D854 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014d854(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014D854 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8014D8AC;
            }
            0x8014D85C => {
                p.cycles += 4;
                p.r[4] = 0x801A0000;
                p.r[4] = p.r[4].wrapping_add(0x00004710);
                p.r[31] = 0x8014D86C;
                p.pc = 0x8013AD34;
                return;
            }
            0x8014D86C => {
                p.cycles += 3;
                p.r[5] = p.r[16].wrapping_add(0u32);
                let b_taken = (p.r[5] as i32) >= 0;
                p.r[4] = ((p.r[5] as i32) >> 11) as u32;
                p.pc = if b_taken { 0x8014D880 } else { 0x8014D878 };
            }
            0x8014D878 => {
                p.cycles += 2;
                p.r[5] = p.r[5].wrapping_add(0x000007FF);
                p.r[4] = ((p.r[5] as i32) >> 11) as u32;
                p.pc = 0x8014D880;
            }
            0x8014D880 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(p.r[4]);
                p.r[31] = 0x8014D88C;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x8013AC30;
                return;
            }
            0x8014D88C => {
                p.cycles += 2;
                p.r[31] = 0x8014D894;
                p.pc = 0x8014DB3C;
                return;
            }
            0x8014D894 => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0x15;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8014D8A4;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013A9B0;
                return;
            }
            0x8014D8A4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8014D88C } else { 0x8014D8AC };
                if p.cycles >= p.next_event { return; }
            }
            0x8014D8AC => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014D8C0 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = p.r[4].wrapping_add(0u32);
                p.r[4] = 0x801A0000;
                p.r[4] = p.r[4].wrapping_add(0x00004710);
                p.r[31] = 0x8014D8DC;
                p.pc = 0x8013CF8C;
                return;
            }
            0x8014D8DC => {
                p.cycles += 2;
                p.r[31] = 0x8014D8E4;
                p.pc = 0x8014DB3C;
                return;
            }
            0x8014D8E4 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x15;
                p.r[5] = 0x801A0000;
                p.r[5] = p.r[5].wrapping_add(0x00004710);
                p.r[31] = 0x8014D8F8;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013A72C;
                return;
            }
            0x8014D8F8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8014D8DC } else { 0x8014D900 };
                if p.cycles >= p.next_event { return; }
            }
            0x8014D900 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = 0u32.wrapping_add(0u32);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x8014D910 => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.r[19] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[6].wrapping_add(0u32);
                p.r[4] = p.r[17].wrapping_add(0x000007FF);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                let b_taken = (p.r[4] as i32) >= 0;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = if b_taken { 0x8014D940 } else { 0x8014D93C };
            }
            0x8014D93C => {
                p.cycles += 1;
                p.r[4] = p.r[17].wrapping_add(0x00000FFE);
                p.pc = 0x8014D940;
            }
            0x8014D940 => {
                p.cycles += 3;
                p.r[18] = ((p.r[4] as i32) >> 11) as u32;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[20] = 0u32 | 0x22;
                p.pc = 0x8014D94C;
            }
            0x8014D94C => {
                p.cycles += 2;
                let b_taken = p.r[16] != 0u32;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x8014D9B0 } else { 0x8014D954 };
                if b_taken { return; }
            }
            0x8014D954 => {
                p.cycles += 3;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x8014D960;
                p.r[6] = 0u32 | 0x81;
                p.pc = 0x8013ABB0;
                return;
            }
            0x8014D960 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8014D96C;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x8013AB90;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014d96c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014D96C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] != p.r[20];
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x8014D984 } else { 0x8014D97C };
            }
            0x8014D97C => {
                p.cycles += 2;
                p.r[16] = 0u32 | 0x1;
                p.pc = 0x8014D94C;
                return;
            }
            0x8014D984 => {
                p.cycles += 2;
                p.r[31] = 0x8014D98C;
                p.pc = 0x8014DB3C;
                return;
            }
            0x8014D98C => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x2;
                p.r[5] = 0x801A0000;
                p.r[5] = p.r[5].wrapping_add(0x00004710);
                p.r[31] = 0x8014D9A0;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013A72C;
                return;
            }
            0x8014D9A0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8014D984 } else { 0x8014D9A8 };
                if p.cycles >= p.next_event { return; }
            }
            0x8014D9A8 => {
                p.cycles += 2;
                p.pc = 0x8014D94C;
                return;
            }
            0x8014D9B0 => {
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
            0x8014D9D4 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[4] = p.r[6].wrapping_add(0x000007FF);
                let b_taken = (p.r[4] as i32) >= 0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.pc = if b_taken { 0x8014D9E8 } else { 0x8014D9E4 };
            }
            0x8014D9E4 => {
                p.cycles += 1;
                p.r[4] = p.r[6].wrapping_add(0x00000FFE);
                p.pc = 0x8014D9E8;
            }
            0x8014D9E8 => {
                p.cycles += 3;
                p.r[4] = ((p.r[4] as i32) >> 11) as u32;
                p.r[31] = 0x8014D9F4;
                p.r[6] = 0u32 | 0x81;
                p.pc = 0x8013ABB0;
                return;
            }
            0x8014D9F4 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014DA04 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[4] = 0u32 | 0x1;
                p.r[31] = 0x8014DA18;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x8013AB90;
                return;
            }
            0x8014DA18 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                p.pc = j_tgt;
                return;
            }
            0x8014DA28 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x8014DA30 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.r[4] = p.r[5].wrapping_add(0u32);
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x8014DA50;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = 0x8014D700;
                return;
            }
            0x8014DA50 => {
                p.cycles += 4;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x8014DA80 } else { 0x8014DA60 };
            }
            0x8014DA60 => {
                p.cycles += 3;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[31] = 0x8014DA6C;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8014D910;
                return;
            }
            0x8014DA6C => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8014DA78;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8014DA28;
                return;
            }
            0x8014DA78 => {
                p.cycles += 2;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8014DA84;
                return;
            }
            0x8014DA80 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014DA84;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014da84(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014DA84 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014DA9C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014DAA4 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000384), p.r[4]);
                p.w32(p.r[28].wrapping_add(0x00000388), p.r[5]);
                p.r[31] = 0x8014DABC;
                p.pc = 0x8014DB74;
                return;
            }
            0x8014DABC => {
                p.cycles += 2;
                p.r[31] = 0x8014DAC4;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013A61C;
                return;
            }
            0x8014DAC4 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014DAD4 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[2] = 0u32 | 0x1;
                p.pc = j_tgt;
                return;
            }
            0x8014DADC => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[6] = p.r[5].wrapping_add(0u32);
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0x00000D54);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x8014DAFC;
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.pc = 0x801388B8;
                return;
            }
            0x8014DAFC => {
                p.cycles += 6;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014DB14 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8014DB24;
                p.pc = 0x8014DB34;
                return;
            }
            0x8014DB24 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014DB34 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[2] = 0u32 | 0x44;
                p.pc = j_tgt;
                return;
            }
            0x8014DB3C => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = 0u32 | 0x2;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x8014DB50;
            }
            0x8014DB50 => {
                p.cycles += 2;
                p.r[31] = 0x8014DB58;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x8013A6A4;
                return;
            }
            0x8014DB58 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[16];
                p.r[4] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8014DB50 } else { 0x8014DB60 };
                if p.cycles >= p.next_event { return; }
            }
            0x8014DB60 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014DB74 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0u32 | 0x4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.pc = 0x8014DB84;
            }
            0x8014DB84 => {
                p.cycles += 2;
                p.r[31] = 0x8014DB8C;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x8013A590;
                return;
            }
            0x8014DB8C => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] != p.r[3];
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8014DBD0 } else { 0x8014DB98 };
                if b_taken { return; }
            }
            0x8014DB98 => {
                p.cycles += 4;
                p.r[4] = 0x80150000;
                p.r[4] = p.r[4].wrapping_add(0xFFFFDC04);
                p.r[31] = 0x8014DBA8;
                p.pc = 0x8013A6E4;
                return;
            }
            0x8014DBA8 => {
                p.cycles += 4;
                p.r[4] = 0x80150000;
                p.r[4] = p.r[4].wrapping_add(0xFFFFDC2C);
                p.r[31] = 0x8014DBB8;
                p.pc = 0x8013A6FC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014dbb8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014DBB8 => {
                p.cycles += 4;
                p.r[4] = 0x80150000;
                p.r[4] = p.r[4].wrapping_add(0xFFFFDC54);
                p.r[31] = 0x8014DBC8;
                p.pc = 0x8013A714;
                return;
            }
            0x8014DBC8 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x8014DBF0;
            }
            0x8014DBD0 => {
                p.cycles += 3;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[16] != p.r[2];
                p.pc = if b_taken { 0x8014DB84 } else { 0x8014DBDC };
                if b_taken { return; }
            }
            0x8014DBDC => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000FC4);
                p.r[31] = 0x8014DBEC;
                p.pc = 0x801388A8;
                return;
            }
            0x8014DBEC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014DBF0;
            }
            0x8014DBF0 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014DC04 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = 0xF0000000;
                p.r[4] = p.r[4] | 0x3;
                p.r[31] = 0x8014DC1C;
                p.r[5] = 0u32 | 0x20;
                p.pc = 0x80147C10;
                return;
            }
            0x8014DC1C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014DC2C => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = 0xF0000000;
                p.r[4] = p.r[4] | 0x3;
                p.r[31] = 0x8014DC44;
                p.r[5] = 0u32 | 0x40;
                p.pc = 0x80147C10;
                return;
            }
            0x8014DC44 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014DC54 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = 0xF0000000;
                p.r[4] = p.r[4] | 0x3;
                p.r[31] = 0x8014DC6C;
                p.r[5] = 0u32 | 0x40;
                p.pc = 0x80147C10;
                return;
            }
            0x8014DC6C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014DC7C => {
                p.cycles += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[6].wrapping_add(0u32);
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x10;
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[16] as u16);
                p.w16(p.r[29].wrapping_add(0x00000012), p.r[17] as u16);
                p.r[31] = 0x8014DCBC;
                p.w16(p.r[29].wrapping_add(0x00000016), p.r[2] as u16);
                p.pc = 0x801416F4;
                return;
            }
            0x8014DCBC => {
                p.cycles += 2;
                p.r[31] = 0x8014DCC4;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x801414CC;
                return;
            }
            0x8014DCC4 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8014DCD0;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80144A40;
                return;
            }
            0x8014DCD0 => {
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
            0x8014DCEC => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[2] = 0u32 | 0x1;
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[5] as u16);
                p.r[5] = p.r[3].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w16(p.r[29].wrapping_add(0x00000012), p.r[6] as u16);
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[7] as u16);
                p.r[31] = 0x8014DD18;
                p.w16(p.r[29].wrapping_add(0x00000016), p.r[2] as u16);
                p.pc = 0x801416F4;
                return;
            }
            0x8014DD18 => {
                p.cycles += 2;
                p.r[31] = 0x8014DD20;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x801414CC;
                return;
            }
            0x8014DD20 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014DD30 => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[2] = 0u32 | 0x1;
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[5] as u16);
                p.r[5] = p.r[3].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w16(p.r[29].wrapping_add(0x00000012), p.r[6] as u16);
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[7] as u16);
                p.r[31] = 0x8014DD5C;
                p.w16(p.r[29].wrapping_add(0x00000016), p.r[2] as u16);
                p.pc = 0x80141758;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014dd5c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014DD5C => {
                p.cycles += 2;
                p.r[31] = 0x8014DD64;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x801414CC;
                return;
            }
            0x8014DD64 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014DD74 => {
                p.cycles += 14;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[5].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000001)) as u32;
                                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[6].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = p.r8(p.r[4].wrapping_add(0x00000001)) as u32;
                p.r[8] = p.r[4].wrapping_add(0x00000004);
                p.r[4] = p.r[4].wrapping_add(0x00000010);
                p.r[9] = p.r[2] & 0xFF;
                p.r[10] = p.r[3] & 0xFF;
                p.pc = 0x8014DDAC;
            }
            0x8014DDAC => {
                p.cycles += 6;
                p.r[3] = p.r8(p.r[8].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x00000000)) as u32;
                                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8014DDD0 } else { 0x8014DDC4 };
            }
            0x8014DDC4 => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x00000000)) as u32;
                p.pc = 0x8014DDDC;
            }
            0x8014DDD0 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[8].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] & 0xFF;
                p.pc = 0x8014DDDC;
            }
            0x8014DDDC => {
                p.cycles += 7;
                p.w16(p.r[5].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[3] = p.r8(p.r[8].wrapping_add(0x00000001)) as u32;
                p.r[2] = p.r16(p.r[6].wrapping_add(0x00000000)) as u32;
                                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8014DE04 } else { 0x8014DDF8 };
            }
            0x8014DDF8 => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[6].wrapping_add(0x00000000)) as u32;
                p.pc = 0x8014DE10;
            }
            0x8014DE04 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[8].wrapping_add(0x00000001)) as u32;
                                p.r[2] = p.r[2] & 0xFF;
                p.pc = 0x8014DE10;
            }
            0x8014DE10 => {
                p.cycles += 6;
                p.w16(p.r[6].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = p.r8(p.r[8].wrapping_add(0x00000000)) as u32;
                                p.r[2] = if (p.r[9] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[9].wrapping_add(0u32);
                p.pc = if b_taken { 0x8014DE34 } else { 0x8014DE28 };
            }
            0x8014DE28 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[8].wrapping_add(0x00000000)) as u32;
                                p.r[3] = p.r[2] & 0xFF;
                p.pc = 0x8014DE34;
            }
            0x8014DE34 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[8].wrapping_add(0x00000001)) as u32;
                                p.r[2] = if (p.r[10] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[9] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x8014DE50 } else { 0x8014DE48 };
            }
            0x8014DE48 => {
                p.cycles += 2;
                p.r[2] = p.r[10].wrapping_add(0u32);
                p.pc = 0x8014DE5C;
            }
            0x8014DE50 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[8].wrapping_add(0x00000001)) as u32;
                                p.r[2] = p.r[2] & 0xFF;
                p.pc = 0x8014DE5C;
            }
            0x8014DE5C => {
                p.cycles += 5;
                p.r[10] = p.r[2].wrapping_add(0u32);
                p.r[8] = p.r[8].wrapping_add(0x00000004);
                p.r[2] = if (p.r[8] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8014DDAC } else { 0x8014DE70 };
                if p.cycles >= p.next_event { return; }
            }
            0x8014DE70 => {
                p.cycles += 10;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[9].wrapping_sub(p.r[2]);
                p.w16(p.r[7].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = p.r16(p.r[6].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[10].wrapping_sub(p.r[2]);
                p.w16(p.r[11].wrapping_add(0x00000000), p.r[2] as u16);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014DE98 => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.r[20] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                let b_taken = p.r[4] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.pc = if b_taken { 0x8014DED4 } else { 0x8014DEC4 };
            }
            0x8014DEC4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8014DEDC } else { 0x8014DED4 };
            }
            0x8014DED4 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014DFE0;
                return;
            }
            0x8014DEDC => {
                p.cycles += 7;
                p.r[21] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[18] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.r[6] = p.r[20].wrapping_add(0u32);
                p.r[2] = if p.r[20] < p.r[2] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[20] = p.r[6].wrapping_add(0u32);
                p.pc = if b_taken { 0x8014DF04 } else { 0x8014DEF8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014def8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014DEF8 => {
                p.cycles += 3;
                p.r[6] = p.r32(p.r[4].wrapping_add(0x00000010));
                                p.r[20] = p.r[6].wrapping_add(0u32);
                p.pc = 0x8014DF04;
            }
            0x8014DF04 => {
                p.cycles += 2;
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[19] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8014DFDC } else { 0x8014DF0C };
            }
            0x8014DF0C => {
                p.cycles += 14;
                p.r[3] = p.r8(p.r[18].wrapping_add(0x0000000F)) as u32;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 13) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[21]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[3] = p.r[3] >> 2;
                p.r[3] = p.r[3] & 0x1C;
                p.r[2] = p.r[2] << 16;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[18].wrapping_add(0x00000010);
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[17] = p.r[2].wrapping_add(p.r[3]);
                p.pc = if b_taken { 0x8014DF48 } else { 0x8014DF44 };
            }
            0x8014DF44 => {
                p.cycles += 1;
                p.r[4] = p.r[4].wrapping_add(0x00000007);
                p.pc = 0x8014DF48;
            }
            0x8014DF48 => {
                p.cycles += 14;
                p.r[2] = ((p.r[4] as i32) >> 3) as u32;
                p.w16(p.r[16].wrapping_add(0x0000000C), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 13) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[21]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8014DF84 } else { 0x8014DF80 };
            }
            0x8014DF80 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000007);
                p.pc = 0x8014DF84;
            }
            0x8014DF84 => {
                p.cycles += 9;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r[16].wrapping_add(0x00000006);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[16].wrapping_add(0x00000002);
                p.r[7] = p.r[16].wrapping_add(0x00000004);
                p.r[31] = 0x8014DFA8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x8014DD74;
                return;
            }
            0x8014DFA8 => {
                p.cycles += 13;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000002)) as u32;
                p.r[19] = p.r[19].wrapping_add(0x00000001);
                p.r[2] = p.r[2] << 2;
                p.r[18] = p.r[18].wrapping_add(p.r[2]);
                p.r[2] = if (p.r[19] as i32) < (p.r[20] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x8014DF0C } else { 0x8014DFDC };
                if p.cycles >= p.next_event { return; }
            }
            0x8014DFDC => {
                p.cycles += 1;
                p.r[2] = p.r[20].wrapping_add(0u32);
                p.pc = 0x8014DFE0;
            }
            0x8014DFE0 => {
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
            0x8014E008 => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[20]);
                p.r[20] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                let b_taken = p.r[4] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.pc = if b_taken { 0x8014E040 } else { 0x8014E030 };
            }
            0x8014E030 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8014E048 } else { 0x8014E040 };
            }
            0x8014E040 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014E10C;
            }
            0x8014E048 => {
                p.cycles += 6;
                p.r[18] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.r[6] = p.r[20].wrapping_add(0u32);
                p.r[2] = if p.r[20] < p.r[2] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[20] = p.r[6].wrapping_add(0u32);
                p.pc = if b_taken { 0x8014E06C } else { 0x8014E060 };
            }
            0x8014E060 => {
                p.cycles += 3;
                p.r[6] = p.r32(p.r[4].wrapping_add(0x00000010));
                                p.r[20] = p.r[6].wrapping_add(0u32);
                p.pc = 0x8014E06C;
            }
            0x8014E06C => {
                p.cycles += 2;
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[19] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8014E108 } else { 0x8014E074 };
            }
            0x8014E074 => {
                p.cycles += 12;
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
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8014DD74;
                return;
            }
            0x8014E0A4 => {
                p.cycles += 25;
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000018)) as u32;
                                p.w8(p.r[17].wrapping_add(0x00000000), p.r[2] as u8);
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
                p.pc = if b_taken { 0x8014E074 } else { 0x8014E108 };
                if p.cycles >= p.next_event { return; }
            }
            0x8014E108 => {
                p.cycles += 1;
                p.r[2] = p.r[20].wrapping_add(0u32);
                p.pc = 0x8014E10C;
            }
            0x8014E10C => {
                p.cycles += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000038));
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

