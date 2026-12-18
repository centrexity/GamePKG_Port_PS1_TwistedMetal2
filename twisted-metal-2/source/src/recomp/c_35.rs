// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x801130B4 {
        if v_pc >= 0x80112004 && v_pc <= 0x80112210 { f_80112004(p); return; }
        if v_pc >= 0x8011222C && v_pc <= 0x80112490 { f_8011222c(p); return; }
        if v_pc >= 0x801124A8 && v_pc <= 0x80112788 { f_801124a8(p); return; }
        if v_pc >= 0x801127A0 && v_pc <= 0x801129B8 { f_801127a0(p); return; }
        if v_pc >= 0x801129C8 && v_pc <= 0x80112BBC { f_801129c8(p); return; }
        if v_pc >= 0x80112BD0 && v_pc <= 0x80112CEC { f_80112bd0(p); return; }
        if v_pc >= 0x80112CF4 && v_pc <= 0x80112E64 { f_80112cf4(p); return; }
        if v_pc >= 0x80112E74 && v_pc <= 0x801130A8 { f_80112e74(p); return; }
    } else {
        if v_pc >= 0x801130B4 && v_pc <= 0x80113378 { f_801130b4(p); return; }
        if v_pc >= 0x80113394 && v_pc <= 0x801135CC { f_80113394(p); return; }
        if v_pc >= 0x801135D4 && v_pc <= 0x801137B0 { f_801135d4(p); return; }
        if v_pc >= 0x801137C0 && v_pc <= 0x80113988 { f_801137c0(p); return; }
        if v_pc >= 0x80113998 && v_pc <= 0x80113B54 { f_80113998(p); return; }
        if v_pc >= 0x80113B5C && v_pc <= 0x80113D68 { f_80113b5c(p); return; }
        if v_pc >= 0x80113D78 && v_pc <= 0x80113F30 { f_80113d78(p); return; }
        if v_pc >= 0x80113FF0 && v_pc <= 0x80113FF0 { f_80113ff0(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_80112004(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80112004 => {
                cyc += 2;
                p.r[31] = 0x8011200C;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8011200C => {
                cyc += 5;
                p.r[2] = p.r[2] & 0x7;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFD);
                p.w32(p.r[16].wrapping_add(0x00000020), p.r[2]);
                p.r[31] = 0x80112020;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80112020 => {
                cyc += 5;
                p.r[2] = p.r[2] & 0x7;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFD);
                p.w32(p.r[16].wrapping_add(0x00000024), p.r[2]);
                p.r[31] = 0x80112034;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80112034 => {
                cyc += 4;
                p.r[2] = p.r[2] & 0xF;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFB);
                let b_taken = (p.r[2] as i32) > 0;
                cur_pc = if b_taken { 0x80112058 } else { 0x80112044 };
            }
            0x80112044 => {
                cyc += 2;
                p.r[31] = 0x8011204C;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8011204C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xF;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFB);
                cur_pc = 0x8011205C;
            }
            0x80112058 => {
                cyc += 1;
                p.r[2] = 0x00000000;
                cur_pc = 0x8011205C;
            }
            0x8011205C => {
                cyc += 9;
                p.w32(p.r[16].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0x00000001;
                p.w8(p.r[16].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0xFFFFFFC6;
                p.w8(p.r[16].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x00000042;
                p.w8(p.r[16].wrapping_add(0x00000004), p.r[2] as u8);
                p.r[2] = 0x00000021;
                p.w8(p.r[16].wrapping_add(0x00000005), p.r[2] as u8);
                cur_pc = 0x80112080;
            }
            0x80112080 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80112094 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80186F64;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x00000001;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0x00000006;
                p.r[6] = 0x00000001;
                p.r[7] = 0x00000010;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x801120C8;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            0x801120C8 => {
                cyc += 3;
                p.r[3] = p.r[2];
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x00000003;
                cur_pc = if b_taken { 0x801120F0 } else { 0x801120D4 };
            }
            0x801120D4 => {
                cyc += 7;
                p.w32(p.r[3].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0x00000001;
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0x00000040;
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                cur_pc = 0x801120F0;
            }
            0x801120F0 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80112100 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80186F64;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x00000001;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0x0000000C;
                p.r[6] = 0x00000001;
                p.r[7] = 0x00000010;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80112134;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            0x80112134 => {
                cyc += 3;
                p.r[3] = p.r[2];
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x00000006;
                cur_pc = if b_taken { 0x8011215C } else { 0x80112140 };
            }
            0x80112140 => {
                cyc += 7;
                p.w32(p.r[3].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0x00000001;
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0x00000040;
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                cur_pc = 0x8011215C;
            }
            0x8011215C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011216C => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80186F64;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0x00000018;
                p.r[6] = 0x00000002;
                p.r[7] = 0x00000010;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[31] = 0x8011219C;
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            0x8011219C => {
                cyc += 3;
                p.r[3] = p.r[2];
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x0000000A;
                cur_pc = if b_taken { 0x801121C4 } else { 0x801121A8 };
            }
            0x801121A8 => {
                cyc += 7;
                p.w32(p.r[3].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0x00000001;
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0x00000040;
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                cur_pc = 0x801121C4;
            }
            0x801121C4 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801121D4 => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80186F64;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0x00000030;
                p.r[6] = 0x00000002;
                p.r[7] = 0x00000010;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[31] = 0x80112204;
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            0x80112204 => {
                cyc += 3;
                p.r[3] = p.r[2];
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x0000000F;
                if b_taken { p.cycles = cyc; p.pc = 0x8011222C; return; }
                cur_pc = 0x80112210;
            }
            0x80112210 => {
                cyc += 7;
                p.w32(p.r[3].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0x00000001;
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0x00000040;
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x8011222C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011222c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8011222C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011223C => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80186F64;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0x00000080;
                p.r[6] = 0x00000002;
                p.r[7] = 0x00000010;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[31] = 0x8011226C;
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            0x8011226C => {
                cyc += 3;
                p.r[3] = p.r[2];
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x0000000F;
                cur_pc = if b_taken { 0x80112294 } else { 0x80112278 };
            }
            0x80112278 => {
                cyc += 7;
                p.w32(p.r[3].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0x00000001;
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0x00000040;
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                cur_pc = 0x80112294;
            }
            0x80112294 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801122A4 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80186FE4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x00000001;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0x00000006;
                p.r[6] = 0x00000001;
                p.r[7] = 0x00000010;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x801122D8;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            0x801122D8 => {
                cyc += 3;
                p.r[3] = p.r[2];
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x00000003;
                cur_pc = if b_taken { 0x80112300 } else { 0x801122E4 };
            }
            0x801122E4 => {
                cyc += 7;
                p.w32(p.r[3].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0x00000001;
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0xFFFFFF80;
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                cur_pc = 0x80112300;
            }
            0x80112300 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80112310 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80186FE4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x00000001;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0x0000000C;
                p.r[6] = 0x00000001;
                p.r[7] = 0x00000010;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80112344;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            0x80112344 => {
                cyc += 3;
                p.r[3] = p.r[2];
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x00000006;
                cur_pc = if b_taken { 0x8011236C } else { 0x80112350 };
            }
            0x80112350 => {
                cyc += 7;
                p.w32(p.r[3].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0x00000001;
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0xFFFFFF80;
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                cur_pc = 0x8011236C;
            }
            0x8011236C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011237C => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80186FE4;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0x00000018;
                p.r[6] = 0x00000002;
                p.r[7] = 0x00000010;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[31] = 0x801123AC;
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            0x801123AC => {
                cyc += 3;
                p.r[3] = p.r[2];
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x0000000A;
                cur_pc = if b_taken { 0x801123D4 } else { 0x801123B8 };
            }
            0x801123B8 => {
                cyc += 7;
                p.w32(p.r[3].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0x00000001;
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0xFFFFFF80;
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                cur_pc = 0x801123D4;
            }
            0x801123D4 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801123E4 => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80186FE4;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0x00000030;
                p.r[6] = 0x00000002;
                p.r[7] = 0x00000010;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[31] = 0x80112414;
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            0x80112414 => {
                cyc += 3;
                p.r[3] = p.r[2];
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x0000000F;
                cur_pc = if b_taken { 0x8011243C } else { 0x80112420 };
            }
            0x80112420 => {
                cyc += 7;
                p.w32(p.r[3].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0x00000001;
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0xFFFFFF80;
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                cur_pc = 0x8011243C;
            }
            0x8011243C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011244C => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80187064;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = 0x00000001;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0x00000006;
                p.r[6] = 0x00000002;
                p.r[7] = 0x00000010;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[31] = 0x80112484;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            0x80112484 => {
                cyc += 3;
                p.r[3] = p.r[2];
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x801124A8; return; }
                cur_pc = 0x80112490;
            }
            0x80112490 => {
                cyc += 6;
                p.w32(p.r[3].wrapping_add(0x00000028), p.r[16]);
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0x00000010;
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x801124A8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801124a8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801124A8 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801124BC => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80187064;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x00000001;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0x0000000C;
                p.r[6] = 0x00000002;
                p.r[7] = 0x00000010;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x801124F0;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            0x801124F0 => {
                cyc += 3;
                p.r[3] = p.r[2];
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x00000003;
                cur_pc = if b_taken { 0x80112518 } else { 0x801124FC };
            }
            0x801124FC => {
                cyc += 7;
                p.w32(p.r[3].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0x00000001;
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0x00000010;
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                cur_pc = 0x80112518;
            }
            0x80112518 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80112528 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80187064;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x00000001;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0x00000018;
                p.r[6] = 0x00000002;
                p.r[7] = 0x00000010;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x8011255C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            0x8011255C => {
                cyc += 3;
                p.r[3] = p.r[2];
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x00000006;
                cur_pc = if b_taken { 0x80112584 } else { 0x80112568 };
            }
            0x80112568 => {
                cyc += 7;
                p.w32(p.r[3].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0x00000001;
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0x00000010;
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                cur_pc = 0x80112584;
            }
            0x80112584 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80112594 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80187064;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x00000001;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0x00000030;
                p.r[6] = 0x00000002;
                p.r[7] = 0x00000010;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x801125C8;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            0x801125C8 => {
                cyc += 3;
                p.r[3] = p.r[2];
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x0000000A;
                cur_pc = if b_taken { 0x801125F0 } else { 0x801125D4 };
            }
            0x801125D4 => {
                cyc += 7;
                p.w32(p.r[3].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0x00000001;
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0x00000010;
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                cur_pc = 0x801125F0;
            }
            0x801125F0 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80112600 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80187194;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x00000001;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0x00000008;
                p.r[6] = 0x00000001;
                p.r[7] = 0x0000000A;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80112634;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            0x80112634 => {
                cyc += 3;
                p.r[3] = p.r[2];
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x80112668 } else { 0x80112640 };
            }
            0x80112640 => {
                cyc += 10;
                p.r[2] = 0x00000005;
                p.w16(p.r[3].wrapping_add(0x0000000C), p.r[2] as u16);
                p.r[2] = 0x00000001;
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0xFFFFFFFF;
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0xFFFFFFC8;
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.r[2] = 0x00000032;
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                cur_pc = 0x80112668;
            }
            0x80112668 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r[3];
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80112678 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.r[31] = 0x80112694;
                p.r[16] = p.r[5];
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80112694 => {
                cyc += 24;
                p.r[3] = 0x92490000;
                p.r[3] = 0x92492493;
                p.op_mult(p.r[2], p.r[3]);
                p.r[16] = p.r[16] & 0xFF;
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[5] = 0x00000008;
                p.r[6] = 0x00000001;
                p.r[7] = 0x00000002;
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[8] = p.hi;
                p.r[4] = p.r[8].wrapping_add(p.r[2]);
                p.r[4] = ((p.r[4] as i32) >> 2) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r[4] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80186F04;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r[17];
                p.r[31] = 0x801126F4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            0x801126F4 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011270C => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.r[31] = 0x80112728;
                p.r[16] = p.r[5];
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80112728 => {
                cyc += 24;
                p.r[3] = 0x2AAA0000;
                p.r[3] = 0x2AAAAAAB;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = 0x00000001;
                p.r[16] = p.r[16] & 0xFF;
                p.r[4] = ((p.r[2] as i32) >> 31) as u32;
                p.r[5] = 0x00000008;
                p.r[6] = 0x00000001;
                p.r[7] = 0x00000003;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[8] = p.hi;
                p.r[4] = p.r[8].wrapping_sub(p.r[4]);
                p.r[3] = p.r[4] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80186F04;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r[17];
                p.r[31] = 0x80112788;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            0x80112788 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801127a0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801127A0 => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80186F44;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0x00000004;
                p.r[6] = 0x00000006;
                p.r[7] = 0x00000004;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[31] = 0x801127D0;
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            0x801127D0 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801127E0 => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80186DE4;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0x00000008;
                p.r[6] = 0x00000001;
                p.r[7] = 0x00000002;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[31] = 0x80112810;
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.cycles = cyc; p.pc = 0x80110918; return;
            }
            0x80112810 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80112820 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = 0x00000000;
                p.r[5] = 0xFFFFFFFF;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80185144;
                cur_pc = 0x80112838;
            }
            0x80112838 => {
                cyc += 8;
                p.w8(p.r[3].wrapping_add(0x0000000A), p.r[5] as u8);
                p.w32(p.r[3].wrapping_add(0x00000010), 0u32);
                p.w8(p.r[3].wrapping_add(0x00000007), p.r[4] as u8);
                p.w16(p.r[3].wrapping_add(0x0000000C), 0u32 as u16);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 150 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000030);
                cur_pc = if b_taken { 0x80112838 } else { 0x80112858 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80112858 => {
                cyc += 2;
                p.r[31] = 0x80112860;
                p.cycles = cyc; p.pc = 0x80112C30; return;
            }
            0x80112860 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80112870 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = 0x80187144;
                p.r[5] = 0x80187144;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80112890;
                p.r[6] = 0x0000000A;
                p.cycles = cyc; p.pc = 0x8014E008; return;
            }
            0x80112890 => {
                cyc += 2;
                p.r[3] = 0x00000000;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                cur_pc = 0x80112898;
            }
            0x80112898 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[16]) as u32;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = p.r[2] & 0x1F;
                p.r[2] = p.r[2].wrapping_add(0x00000020);
                p.w16(p.r[16], p.r[2] as u16);
                p.r[2] = if (p.r[3] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000008);
                cur_pc = if b_taken { 0x80112898 } else { 0x801128B8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801128B8 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801128CC => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = 0x80186DE4;
                p.r[5] = 0x80186DE4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x801128EC;
                p.r[6] = 0x00000010;
                p.cycles = cyc; p.pc = 0x8014E008; return;
            }
            0x801128EC => {
                cyc += 2;
                p.r[3] = 0x00000000;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                cur_pc = 0x801128F4;
            }
            0x801128F4 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[16]) as u32;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = p.r[2] & 0x1F;
                p.r[2] = p.r[2].wrapping_add(0x00000020);
                p.w16(p.r[16], p.r[2] as u16);
                p.r[2] = if (p.r[3] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000008);
                cur_pc = if b_taken { 0x801128F4 } else { 0x80112914 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80112914 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80112928 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = 0x80180000;
                p.r[5] = 0x80186E64;
                p.r[31] = 0x80112940;
                p.r[6] = 0x00000010;
                p.cycles = cyc; p.pc = 0x8014E008; return;
            }
            0x80112940 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80112950 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = 0x80180000;
                p.r[5] = 0x80186F64;
                p.r[31] = 0x80112968;
                p.r[6] = 0x00000010;
                p.cycles = cyc; p.pc = 0x8014E008; return;
            }
            0x80112968 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80112978 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = 0x80180000;
                p.r[5] = 0x80186FE4;
                p.r[31] = 0x80112990;
                p.r[6] = 0x00000010;
                p.cycles = cyc; p.pc = 0x8014E008; return;
            }
            0x80112990 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801129A0 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = 0x80180000;
                p.r[5] = 0x80187064;
                p.r[31] = 0x801129B8;
                p.r[6] = 0x00000010;
                p.cycles = cyc; p.pc = 0x8014E008; return;
            }
            0x801129B8 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801129c8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801129C8 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = 0x80180000;
                p.r[5] = 0x80186F04;
                p.r[31] = 0x801129E0;
                p.r[6] = 0x00000008;
                p.cycles = cyc; p.pc = 0x8014E008; return;
            }
            0x801129E0 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801129F0 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = 0x80186EE4;
                p.r[5] = 0x80186EE4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80112A10;
                p.r[6] = 0x00000004;
                p.cycles = cyc; p.pc = 0x8014E008; return;
            }
            0x80112A10 => {
                cyc += 2;
                p.r[3] = 0x00000000;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                cur_pc = 0x80112A18;
            }
            0x80112A18 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[16]) as u32;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = p.r[2] & 0x1F;
                p.r[2] = p.r[2].wrapping_add(0x00000020);
                p.w16(p.r[16], p.r[2] as u16);
                p.r[2] = if (p.r[3] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000008);
                cur_pc = if b_taken { 0x80112A18 } else { 0x80112A38 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80112A38 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80112A4C => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = 0x801870E4;
                p.r[5] = 0x801870E4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80112A6C;
                p.r[6] = 0x00000008;
                p.cycles = cyc; p.pc = 0x8014E008; return;
            }
            0x80112A6C => {
                cyc += 2;
                p.r[31] = 0x80112A74;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800D6EF4; return;
            }
            0x80112A74 => {
                cyc += 2;
                p.r[3] = 0x00000000;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                cur_pc = 0x80112A7C;
            }
            0x80112A7C => {
                cyc += 8;
                p.r[2] = p.r16(p.r[16]) as u32;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = p.r[2] & 0x1F;
                p.r[2] = p.r[2].wrapping_add(0x00000020);
                p.w16(p.r[16], p.r[2] as u16);
                p.r[2] = if (p.r[3] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000008);
                cur_pc = if b_taken { 0x80112A7C } else { 0x80112A9C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80112A9C => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80112AB0 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = 0x80180000;
                p.r[5] = 0x80187194;
                p.r[31] = 0x80112AC8;
                p.r[6] = 0x0000001E;
                p.cycles = cyc; p.pc = 0x8014E008; return;
            }
            0x80112AC8 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80112AD8 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = 0x80180000;
                p.r[5] = 0x80186F44;
                p.r[31] = 0x80112AF0;
                p.r[6] = 0x00000004;
                p.cycles = cyc; p.pc = 0x8014E008; return;
            }
            0x80112AF0 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80112B00 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = 0x80187124;
                p.r[5] = 0x80187124;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80112B20;
                p.r[6] = 0x00000004;
                p.cycles = cyc; p.pc = 0x8014E008; return;
            }
            0x80112B20 => {
                cyc += 2;
                p.r[3] = 0x00000000;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                cur_pc = 0x80112B28;
            }
            0x80112B28 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[16]) as u32;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = p.r[2] & 0x1F;
                p.r[2] = p.r[2].wrapping_add(0x00000020);
                p.w16(p.r[16], p.r[2] as u16);
                p.r[2] = if (p.r[3] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000008);
                cur_pc = if b_taken { 0x80112B28 } else { 0x80112B48 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80112B48 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80112B5C => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[5] = 0x80180000;
                p.r[5] = 0x80180F48;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80112B74;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8014E008; return;
            }
            0x80112B74 => {
                cyc += 10;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000574)) as u32;
                p.r[3] = p.r8(p.r[28].wrapping_add(0x00000575)) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000006);
                p.r[3] = p.r[3].wrapping_add(0x00000002);
                p.w8(p.r[28].wrapping_add(0x00000574), p.r[2] as u8);
                p.w8(p.r[28].wrapping_add(0x00000575), p.r[3] as u8);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80112B9C => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r8(p.r[5]) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000029E;
                if b_taken { p.cycles = cyc; p.pc = 0x80112C20; return; }
                cur_pc = 0x80112BB4;
            }
            0x80112BB4 => {
                cyc += 2;
                let b_taken = p.r[4] != p.r[2];
                p.r[2] = 0x0000029F;
                if b_taken { p.cycles = cyc; p.pc = 0x80112BD0; return; }
                cur_pc = 0x80112BBC;
            }
            0x80112BBC => {
                cyc += 5;
                p.r[4] = p.r[5];
                p.r[5] = 0x80180000;
                p.r[5] = 0x80186D64;
                p.cycles = cyc; p.pc = 0x80112C18; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80112bd0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80112BD0 => {
                cyc += 2;
                let b_taken = p.r[4] != p.r[2];
                p.r[2] = 0x000002A0;
                cur_pc = if b_taken { 0x80112BEC } else { 0x80112BD8 };
            }
            0x80112BD8 => {
                cyc += 5;
                p.r[4] = p.r[5];
                p.r[5] = 0x80180000;
                p.r[5] = 0x80186D84;
                cur_pc = 0x80112C18;
            }
            0x80112BEC => {
                cyc += 2;
                let b_taken = p.r[4] != p.r[2];
                p.r[2] = 0x000002A1;
                cur_pc = if b_taken { 0x80112C08 } else { 0x80112BF4 };
            }
            0x80112BF4 => {
                cyc += 5;
                p.r[4] = p.r[5];
                p.r[5] = 0x80180000;
                p.r[5] = 0x80186DA4;
                cur_pc = 0x80112C18;
            }
            0x80112C08 => {
                cyc += 2;
                let b_taken = p.r[4] != p.r[2];
                p.r[4] = p.r[5];
                cur_pc = if b_taken { 0x80112C20 } else { 0x80112C10 };
            }
            0x80112C10 => {
                cyc += 2;
                p.r[5] = 0x80180000;
                p.r[5] = 0x80186DC4;
                cur_pc = 0x80112C18;
            }
            0x80112C18 => {
                cyc += 2;
                p.r[31] = 0x80112C20;
                p.r[6] = 0x00000004;
                p.cycles = cyc; p.pc = 0x8014E008; return;
            }
            0x80112C20 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80112C30 => {
                cyc += 1;
                p.r[2] = 0x000002AC;
                cur_pc = 0x80112C34;
            }
            0x80112C34 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x00004E90), 0u32);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFDC);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80112C34 } else { 0x80112C4C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80112C4C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80112C54 => {
                cyc += 2;
                p.r[3] = 0x00000000;
                p.r[4] = 0x00000000;
                cur_pc = 0x80112C5C;
            }
            0x80112C5C => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00004E90));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = p.r[3];
                cur_pc = if b_taken { 0x80112C88 } else { 0x80112C74 };
            }
            0x80112C74 => {
                cyc += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 20 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000024);
                cur_pc = if b_taken { 0x80112C5C } else { 0x80112C84 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80112C84 => {
                cyc += 1;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x80112C88;
            }
            0x80112C88 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80112C90 => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.r[19] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = p.r[5];
                p.r[2] = if (p.r[19] as i32) < 3 { 1 } else { 0 };
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                if b_taken { p.cycles = cyc; p.pc = 0x80112D40; return; }
                cur_pc = 0x80112CC0;
            }
            0x80112CC0 => {
                cyc += 2;
                p.r[31] = 0x80112CC8;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x80112CC8 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[18];
                cur_pc = if b_taken { 0x80112CE0 } else { 0x80112CD0 };
            }
            0x80112CD0 => {
                cyc += 2;
                p.r[31] = 0x80112CD8;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x80112CD8 => {
                cyc += 2;
                p.r[2] = if (p.r[19] as i32) < 7 { 1 } else { 0 };
                cur_pc = 0x80112CEC;
            }
            0x80112CE0 => {
                cyc += 2;
                p.r[31] = 0x80112CE8;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x80112CE8 => {
                cyc += 1;
                p.r[2] = if (p.r[19] as i32) < 7 { 1 } else { 0 };
                cur_pc = 0x80112CEC;
            }
            0x80112CEC => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x80112D18 } else { 0x80112CF4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80112cf4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80112CF4 => {
                cyc += 2;
                p.r[31] = 0x80112CFC;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x80112CFC => {
                cyc += 2;
                p.r[31] = 0x80112D04;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x80112D04 => {
                cyc += 5;
                p.r[4] = 0x00000006;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[7] = 0x00000063;
                cur_pc = 0x80112D38;
            }
            0x80112D18 => {
                cyc += 2;
                p.r[31] = 0x80112D20;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x80112D20 => {
                cyc += 2;
                p.r[31] = 0x80112D28;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x80112D28 => {
                cyc += 4;
                p.r[4] = 0x00000006;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[7] = 0x0000004B;
                cur_pc = 0x80112D38;
            }
            0x80112D38 => {
                cyc += 2;
                p.r[31] = 0x80112D40;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x80112D40 => {
                cyc += 2;
                let b_taken = (p.r[19] as i32) <= 0;
                p.r[17] = 0x00000000;
                cur_pc = if b_taken { 0x80112E30 } else { 0x80112D48 };
            }
            0x80112D48 => {
                cyc += 4;
                p.r[21] = 0x80180000;
                p.r[21] = 0x80186D64;
                p.r[20] = 0x80180000;
                p.r[20] = 0x80186D84;
                cur_pc = 0x80112D58;
            }
            0x80112D58 => {
                cyc += 2;
                p.r[31] = 0x80112D60;
                p.cycles = cyc; p.pc = 0x80112C54; return;
            }
            0x80112D60 => {
                cyc += 3;
                p.r[3] = p.r[2];
                let b_taken = (p.r[3] as i32) < 0;
                p.r[2] = p.r[3] << 3;
                cur_pc = if b_taken { 0x80112E30 } else { 0x80112D6C };
            }
            0x80112D6C => {
                cyc += 19;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80184E74;
                p.r[16] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = 0x00000028;
                p.w8(p.r[16].wrapping_add(0x00000018), 0u32 as u8);
                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[18]);
                                p.w32(p.r[16], p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000004));
                                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000008));
                                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = 0x80112DB8;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80112DB8 => {
                cyc += 5;
                p.r[2] = p.r[2] & 0x3F;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[2]);
                p.r[31] = 0x80112DCC;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80112DCC => {
                cyc += 5;
                p.r[2] = p.r[2] & 0x3F;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[16].wrapping_add(0x00000010), p.r[2]);
                p.r[31] = 0x80112DE0;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80112DE0 => {
                cyc += 5;
                p.r[2] = p.r[2] & 0x1F;
                p.r[2] = p.r[2].wrapping_add(0x00000010);
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[31] = 0x80112DF4;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80112DF4 => {
                cyc += 3;
                p.r[3] = p.r[2] & 0x3;
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x80112E10 } else { 0x80112E00 };
            }
            0x80112E00 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x00000002;
                cur_pc = if b_taken { 0x80112E1C } else { 0x80112E08 };
            }
            0x80112E08 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x80112E1C } else { 0x80112E10 };
            }
            0x80112E10 => {
                cyc += 3;
                p.w32(p.r[16].wrapping_add(0x00000020), p.r[21]);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                cur_pc = 0x80112E24;
            }
            0x80112E1C => {
                cyc += 2;
                p.w32(p.r[16].wrapping_add(0x00000020), p.r[20]);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                cur_pc = 0x80112E24;
            }
            0x80112E24 => {
                cyc += 3;
                p.r[2] = if (p.r[17] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80112D58 } else { 0x80112E30 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80112E30 => {
                cyc += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80112E58 => {
                cyc += 3;
                p.r[5] = 0x00000000;
                p.r[4] = 0x80180000;
                p.r[4] = 0x80184E74;
                cur_pc = 0x80112E64;
            }
            0x80112E64 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000001C));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.cycles = cyc; p.pc = if b_taken { 0x80112F54 } else { 0x80112E74 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80112e74(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80112E74 => {
                cyc += 23;
                p.r[2] = p.r32(p.r[4]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4], p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000014));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000014));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFC);
                p.w32(p.r[4].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                                let b_taken = (p.r[2] as i32) > 0;
                cur_pc = if b_taken { 0x80112F1C } else { 0x80112ED0 };
            }
            0x80112ED0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000014));
                                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80112F1C } else { 0x80112EE0 };
            }
            0x80112EE0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000014));
                                p.r[2] = if (p.r[2] as i32) < -5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80112F00 } else { 0x80112EF4 };
            }
            0x80112EF4 => {
                cyc += 3;
                p.w32(p.r[4].wrapping_add(0x0000001C), 0u32);
                cur_pc = 0x80112F1C;
            }
            0x80112F00 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000014));
                                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w32(p.r[4].wrapping_add(0x00000014), p.r[2]);
                cur_pc = 0x80112F1C;
            }
            0x80112F1C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000001C));
                                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x80112F54 } else { 0x80112F2C };
            }
            0x80112F2C => {
                cyc += 10;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000001C));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[4].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000001C));
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000018)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = p.r[2] & 0x3;
                p.w8(p.r[4].wrapping_add(0x00000018), p.r[2] as u8);
                cur_pc = 0x80112F54;
            }
            0x80112F54 => {
                cyc += 4;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 20 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000024);
                if b_taken { p.cycles = cyc; p.pc = 0x80112E64; return; }
                cur_pc = 0x80112F64;
            }
            0x80112F64 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80112F6C => {
                cyc += 19;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF98);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                p.r[16] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[18]);
                p.r[10] = p.r32(p.r[17]);
                p.r[4] = p.r[16];
                p.r[5] = p.r[29].wrapping_add(0x00000030);
                p.r[6] = p.r[29].wrapping_add(0x00000034);
                p.r[31] = 0x80112FB8;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[10]);
                p.cycles = cyc; p.pc = 0x80156614; return;
            }
            0x80112FB8 => {
                cyc += 2;
                p.r[31] = 0x80112FC0;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x801555FC; return;
            }
            0x80112FC0 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x80112FCC;
                p.r[22] = p.r[2];
                p.cycles = cyc; p.pc = 0x80155634; return;
            }
            0x80112FCC => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x80112FD8;
                p.r[30] = p.r[2];
                p.cycles = cyc; p.pc = 0x80156694; return;
            }
            0x80112FD8 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x80112FE4;
                p.r[21] = p.r[2];
                p.cycles = cyc; p.pc = 0x801566B0; return;
            }
            0x80112FE4 => {
                cyc += 3;
                p.r[23] = p.r[2];
                p.r[20] = 0x00000000;
                p.r[19] = 0x00000000;
                cur_pc = 0x80112FF0;
            }
            0x80112FF0 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80184E74;
                p.r[16] = p.r[19].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                let b_taken = (p.r[2] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x80113308; return; }
                cur_pc = 0x8011300C;
            }
            0x8011300C => {
                cyc += 19;
                p.r[7] = p.r8(p.r[16].wrapping_add(0x00000018)) as u32;
                p.r[2] = p.r32(p.r[16]);
                p.r[3] = p.r32(p.r[21]);
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[21].wrapping_add(0x00000004));
                p.r[4] = p.r[23];
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[21].wrapping_add(0x00000008));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = p.r[29].wrapping_add(0x00000020);
                p.r[18] = p.r[7] & 0xFF;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[31] = 0x80113058;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.cycles = cyc; p.pc = 0x80153FE4; return;
            }
            0x80113058 => {
                cyc += 5;
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.r[2] = if (p.r[7] as i32) < -32 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[7] as i32) < 32001 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x80113308; return; }
                cur_pc = 0x8011306C;
            }
            0x8011306C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[7] as i32) < 8 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x80113308; return; }
                cur_pc = 0x80113074;
            }
            0x80113074 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80113080 } else { 0x8011307C };
            }
            0x8011307C => {
                cyc += 1;
                p.r[7] = 0x00000008;
                cur_pc = 0x80113080;
            }
            0x80113080 => {
                cyc += 9;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.op_mult(p.r[2], p.r[22]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[7]);
                let b_taken = p.r[7] != 0u32;
                cur_pc = if b_taken { 0x801130A8 } else { 0x801130A4 };
            }
            0x801130A4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801130A4); return;
            }
            0x801130A8 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[7] != p.r[1];
                p.r[1] = 0x80000000;
                p.cycles = cyc; p.pc = if b_taken { 0x801130C0 } else { 0x801130B4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801130b4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801130B4 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x801130C0 } else { 0x801130BC };
            }
            0x801130BC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801130BC); return;
            }
            0x801130C0 => {
                cyc += 10;
                p.r[6] = p.lo;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.op_mult(p.r[2], p.r[30]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[7]);
                let b_taken = p.r[7] != 0u32;
                cur_pc = if b_taken { 0x801130EC } else { 0x801130E8 };
            }
            0x801130E8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801130E8); return;
            }
            0x801130EC => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[7] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x80113104 } else { 0x801130F8 };
            }
            0x801130F8 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x80113104 } else { 0x80113100 };
            }
            0x80113100 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80113100); return;
            }
            0x80113104 => {
                cyc += 9;
                p.r[5] = p.lo;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[2] = p.r[22] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[22]);
                p.r[2] = p.r[2] << 1;
                p.op_div(p.r[2], p.r[7]);
                let b_taken = p.r[7] != 0u32;
                cur_pc = if b_taken { 0x8011312C } else { 0x80113128 };
            }
            0x80113128 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80113128); return;
            }
            0x8011312C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[7] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x80113144 } else { 0x80113138 };
            }
            0x80113138 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x80113144 } else { 0x80113140 };
            }
            0x80113140 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80113140); return;
            }
            0x80113144 => {
                cyc += 7;
                p.r[8] = p.lo;
                p.r[7] = ((p.r[7] as i32) >> 3) as u32;
                p.r[6] = p.r[3].wrapping_add(p.r[6]);
                p.r[2] = p.r[6].wrapping_add(0x00000063);
                p.r[2] = if p.r[2] < 0x0000044B { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[9] = p.r[4].wrapping_add(p.r[5]);
                cur_pc = if b_taken { 0x80113308 } else { 0x80113160 };
            }
            0x80113160 => {
                cyc += 4;
                p.r[2] = p.r[9].wrapping_add(0x00000063);
                p.r[2] = if p.r[2] < 0x0000044B { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80113308 } else { 0x80113170 };
            }
            0x80113170 => {
                cyc += 6;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[3] = p.r[5].wrapping_add(0x000000A0);
                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80113308 } else { 0x80113188 };
            }
            0x80113188 => {
                cyc += 48;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(0x000000A0);
                p.w32(p.r[17].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0x00000009;
                p.w8(p.r[5].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x0000002C;
                p.w8(p.r[5].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000007)) as u32;
                                p.r[2] = p.r[2] | 0x1;
                p.w8(p.r[5].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[4] = p.r[18] << 3;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2]) as u32;
                                p.w8(p.r[5].wrapping_add(0x0000000C), p.r[2] as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[5].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[3] = p.r8(p.r[2]) as u32;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000002)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[5].wrapping_add(0x00000014), p.r[3] as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[5].wrapping_add(0x00000015), p.r[2] as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2]) as u32;
                                p.w8(p.r[5].wrapping_add(0x0000001C), p.r[2] as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                cur_pc = 0x80113248;
            }
            0x80113248 => {
                cyc += 48;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000003)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[5].wrapping_add(0x0000001D), p.r[3] as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[3] = p.r8(p.r[2]) as u32;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000002)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[5].wrapping_add(0x00000024), p.r[3] as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000003)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[5].wrapping_add(0x00000025), p.r[3] as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000004)) as u32;
                                p.w16(p.r[5].wrapping_add(0x00000016), p.r[2] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r[9].wrapping_sub(p.r[8]);
                p.r[4] = p.r[7] << 2;
                p.r[4] = p.r[10].wrapping_add(p.r[4]);
                p.w16(p.r[5].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r[6].wrapping_sub(p.r[8]);
                p.r[6] = p.r[8] << 1;
                p.r[7] = p.r[2].wrapping_add(p.r[6]);
                p.w16(p.r[5].wrapping_add(0x00000008), p.r[2] as u16);
                p.w16(p.r[5].wrapping_add(0x0000000A), p.r[3] as u16);
                p.w16(p.r[5].wrapping_add(0x00000010), p.r[7] as u16);
                p.w16(p.r[5].wrapping_add(0x00000012), p.r[3] as u16);
                p.r[3] = p.r[3].wrapping_add(p.r[6]);
                p.w16(p.r[5].wrapping_add(0x00000018), p.r[2] as u16);
                p.w16(p.r[5].wrapping_add(0x0000001A), p.r[3] as u16);
                p.w16(p.r[5].wrapping_add(0x00000020), p.r[7] as u16);
                p.w16(p.r[5].wrapping_add(0x00000022), p.r[3] as u16);
                p.r[31] = 0x80113308;
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x80113308 => {
                cyc += 4;
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.r[2] = if (p.r[20] as i32) < 20 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[19] = p.r[19].wrapping_add(0x00000024);
                if b_taken { p.cycles = cyc; p.pc = 0x80112FF0; return; }
                cur_pc = 0x80113318;
            }
            0x80113318 => {
                cyc += 13;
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011334C => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180F48;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011335C => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[31] = 0x80113378;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.cycles = cyc; p.pc = 0x800D1A20; return;
            }
            0x80113378 => {
                cyc += 7;
                p.r[19] = p.r[2];
                p.r[5] = p.r32(p.r[19].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x0000000C));
                p.r[2] = p.r[5].wrapping_add(0x00000090);
                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x801134A8 } else { 0x80113394 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80113394(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80113394 => {
                cyc += 48;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(0x00000060);
                p.w32(p.r[19].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0x00000005;
                p.w8(p.r[5].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x00000028;
                p.w8(p.r[5].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = 0x000000FF;
                p.w8(p.r[5].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[5].wrapping_add(0x00000005), 0u32 as u8);
                p.w8(p.r[5].wrapping_add(0x00000006), 0u32 as u8);
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000007)) as u32;
                p.r[3] = 0x00000140;
                p.r[2] = p.r[2] | 0x2;
                p.w8(p.r[5].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = 0x000000F0;
                p.w16(p.r[5].wrapping_add(0x00000008), 0u32 as u16);
                p.w16(p.r[5].wrapping_add(0x0000000A), 0u32 as u16);
                p.w16(p.r[5].wrapping_add(0x0000000C), p.r[3] as u16);
                p.w16(p.r[5].wrapping_add(0x0000000E), 0u32 as u16);
                p.w16(p.r[5].wrapping_add(0x00000010), 0u32 as u16);
                p.w16(p.r[5].wrapping_add(0x00000012), p.r[2] as u16);
                p.w16(p.r[5].wrapping_add(0x00000014), p.r[3] as u16);
                p.w16(p.r[5].wrapping_add(0x00000016), p.r[2] as u16);
                p.r[2] = p.r32(p.r[19]);
                                p.r[3] = p.r32(p.r[2]);
                p.r[2] = p.r32(p.r[5]);
                p.r[17] = 0x00FF0000;
                p.r[17] = 0x00FFFFFF;
                p.r[18] = 0xFF000000;
                p.r[2] = p.r[2] & p.r[18];
                p.r[3] = p.r[3] & p.r[17];
                p.r[2] = p.r[2] | p.r[3];
                p.w32(p.r[5], p.r[2]);
                p.r[4] = p.r32(p.r[19]);
                                p.r[2] = p.r32(p.r[4]);
                p.r[3] = p.r[5] & p.r[17];
                p.r[2] = p.r[2] & p.r[18];
                p.r[2] = p.r[2] | p.r[3];
                p.w32(p.r[4], p.r[2]);
                p.r[16] = p.r32(p.r[19].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000008));
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[5] = 0x00000000;
                cur_pc = 0x80113454;
            }
            0x80113454 => {
                cyc += 5;
                p.r[2] = p.r[2].wrapping_add(0x00000030);
                p.r[4] = p.r[16];
                p.w32(p.r[19].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = 0x80113468;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.cycles = cyc; p.pc = 0x8014215C; return;
            }
            0x80113468 => {
                cyc += 16;
                p.r[2] = p.r32(p.r[19]);
                                p.r[3] = p.r32(p.r[2]);
                p.r[2] = p.r32(p.r[16]);
                                p.r[2] = p.r[2] & p.r[18];
                p.r[3] = p.r[3] & p.r[17];
                p.r[2] = p.r[2] | p.r[3];
                p.w32(p.r[16], p.r[2]);
                p.r[3] = p.r32(p.r[19]);
                                p.r[2] = p.r32(p.r[3]);
                p.r[16] = p.r[16] & p.r[17];
                p.r[2] = p.r[2] & p.r[18];
                p.r[2] = p.r[2] | p.r[16];
                p.w32(p.r[3], p.r[2]);
                cur_pc = 0x801134A8;
            }
            0x801134A8 => {
                cyc += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801134C8 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80185144;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801134D8 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[28].wrapping_add(0x00000190), p.r[5]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000194), p.r[6]);
                p.r[31] = 0x801134F0;
                p.r[5] = p.r[7];
                p.cycles = cyc; p.pc = 0x80113724; return;
            }
            0x801134F0 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80113500 => {
                cyc += 4;
                p.r[4] = p.r[4] & 0xFF;
                p.r[2] = 0x0000002E;
                let b_taken = p.r[4] != p.r[2];
                p.r[2] = 0x00000021;
                cur_pc = if b_taken { 0x80113518 } else { 0x80113510 };
            }
            0x80113510 => {
                cyc += 2;
                p.r[2] = 0x0000003B;
                cur_pc = 0x80113554;
            }
            0x80113518 => {
                cyc += 2;
                let b_taken = p.r[4] != p.r[2];
                p.r[2] = 0x0000002C;
                cur_pc = if b_taken { 0x80113528 } else { 0x80113520 };
            }
            0x80113520 => {
                cyc += 2;
                p.r[2] = 0x0000005C;
                cur_pc = 0x80113554;
            }
            0x80113528 => {
                cyc += 2;
                let b_taken = p.r[4] != p.r[2];
                p.r[2] = 0x00000027;
                cur_pc = if b_taken { 0x80113538 } else { 0x80113530 };
            }
            0x80113530 => {
                cyc += 2;
                p.r[2] = 0x0000005E;
                cur_pc = 0x80113554;
            }
            0x80113538 => {
                cyc += 2;
                let b_taken = p.r[4] != p.r[2];
                p.r[3] = 0x0000002A;
                cur_pc = if b_taken { 0x80113548 } else { 0x80113540 };
            }
            0x80113540 => {
                cyc += 2;
                p.r[2] = 0x00000060;
                cur_pc = 0x80113554;
            }
            0x80113548 => {
                cyc += 2;
                let b_taken = p.r[4] == p.r[3];
                p.r[2] = 0x0000007B;
                cur_pc = if b_taken { 0x80113554 } else { 0x80113550 };
            }
            0x80113550 => {
                cyc += 1;
                p.r[2] = p.r[4];
                cur_pc = 0x80113554;
            }
            0x80113554 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8011355C => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[3] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[4] = p.r8(p.r[18]) as u32;
                                let b_taken = p.r[4] == 0u32;
                p.r[17] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x80113690; return; }
                cur_pc = 0x80113590;
            }
            0x80113590 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = 0x801872E0;
                p.r[3] = p.r[3] << 2;
                p.r[20] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = 0x801872C4;
                p.r[19] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[4] & 0xFF;
                cur_pc = 0x801135B0;
            }
            0x801135B0 => {
                cyc += 3;
                p.r[2] = 0x0000000A;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 11 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x801135F0; return; }
                cur_pc = 0x801135BC;
            }
            0x801135BC => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000008;
                if b_taken { p.cycles = cyc; p.pc = 0x801135D4; return; }
                cur_pc = 0x801135C4;
            }
            0x801135C4 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[16] = p.r[4] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8011360C; return; }
                cur_pc = 0x801135CC;
            }
            0x801135CC => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80113614; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801135d4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801135D4 => {
                cyc += 3;
                p.r[2] = 0x0000000D;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x00000020;
                cur_pc = if b_taken { 0x8011367C } else { 0x801135E0 };
            }
            0x801135E0 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[16] = p.r[4] & 0xFF;
                cur_pc = if b_taken { 0x801135F8 } else { 0x801135E8 };
            }
            0x801135E8 => {
                cyc += 2;
                cur_pc = 0x80113614;
            }
            0x801135F0 => {
                cyc += 2;
                p.r[17] = 0x00000000;
                cur_pc = 0x8011367C;
            }
            0x801135F8 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[20]);
                                p.r[2] = p.r8(p.r[2].wrapping_add(0x0000011C)) as u32;
                cur_pc = 0x8011366C;
            }
            0x8011360C => {
                cyc += 2;
                p.r[17] = p.r[17].wrapping_add(0xFFFFFFFF);
                cur_pc = 0x8011367C;
            }
            0x80113614 => {
                cyc += 2;
                p.r[31] = 0x8011361C;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80113500; return;
            }
            0x8011361C => {
                cyc += 4;
                p.r[2] = p.r[2] & 0xFF;
                p.r[2] = if p.r[2] < 0x00000030 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x0000002F;
                cur_pc = if b_taken { 0x80113654 } else { 0x8011362C };
            }
            0x8011362C => {
                cyc += 2;
                p.r[31] = 0x80113634;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80113500; return;
            }
            0x80113634 => {
                cyc += 4;
                p.r[2] = p.r[2] & 0xFF;
                p.r[2] = if p.r[2] < 0x0000007D { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x0000002F;
                cur_pc = if b_taken { 0x80113654 } else { 0x80113644 };
            }
            0x80113644 => {
                cyc += 2;
                p.r[31] = 0x8011364C;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80113500; return;
            }
            0x8011364C => {
                cyc += 2;
                p.r[2] = p.r[2] & 0xFF;
                p.r[4] = p.r[2].wrapping_add(0xFFFFFFD0);
                cur_pc = 0x80113654;
            }
            0x80113654 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[20]);
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000002)) as u32;
                cur_pc = 0x8011366C;
            }
            0x8011366C => {
                cyc += 4;
                p.r[3] = p.r32(p.r[19]);
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[17] = p.r[17].wrapping_add(p.r[2]);
                cur_pc = 0x8011367C;
            }
            0x8011367C => {
                cyc += 5;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[4] = p.r8(p.r[18]) as u32;
                                let b_taken = p.r[4] != 0u32;
                p.r[3] = p.r[4] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x801135B0; return; }
                cur_pc = 0x80113690;
            }
            0x80113690 => {
                cyc += 10;
                p.r[2] = p.r[17];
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
            0x801136B8 => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[7];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x801136E8;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011355C; return;
            }
            0x801136E8 => {
                cyc += 7;
                p.r[4] = p.r[18];
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[16] = p.r[16].wrapping_sub(p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000190), p.r[16]);
                p.w32(p.r[28].wrapping_add(0x00000194), p.r[19]);
                p.r[31] = 0x80113704;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80113724; return;
            }
            0x80113704 => {
                cyc += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80113724 => {
                cyc += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[5];
                p.r[4] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[31] = 0x80113760;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x801414CC; return;
            }
            0x80113760 => {
                cyc += 7;
                p.r[4] = p.r[19] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[19]);
                p.r[4] = p.r[4] << 2;
                p.r[2] = 0x80180000;
                p.r[2] = 0x801871E4;
                p.r[31] = 0x8011377C;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.cycles = cyc; p.pc = 0x801419D0; return;
            }
            0x8011377C => {
                cyc += 4;
                p.r[4] = p.r8(p.r[20]) as u32;
                                let b_taken = p.r[4] == 0u32;
                p.r[21] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x80113998; return; }
                cur_pc = 0x8011378C;
            }
            0x8011378C => {
                cyc += 9;
                p.r[2] = 0x80180000;
                p.r[2] = 0x801872E0;
                p.r[23] = p.r[19] << 2;
                p.r[18] = p.r[23].wrapping_add(p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = 0x801872C4;
                p.r[22] = p.r[23].wrapping_add(p.r[2]);
                p.r[30] = 0x80180000;
                p.r[30] = 0x80187238;
                cur_pc = 0x801137B0;
            }
            0x801137B0 => {
                cyc += 4;
                p.r[3] = p.r[4] & 0xFF;
                p.r[2] = 0x0000000A;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 11 { 1 } else { 0 };
                p.cycles = cyc; p.pc = if b_taken { 0x801137F4 } else { 0x801137C0 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801137c0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801137C0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000008;
                cur_pc = if b_taken { 0x801137D8 } else { 0x801137C8 };
            }
            0x801137C8 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[16] = p.r[4] & 0xFF;
                cur_pc = if b_taken { 0x8011383C } else { 0x801137D0 };
            }
            0x801137D0 => {
                cyc += 2;
                cur_pc = 0x80113848;
            }
            0x801137D8 => {
                cyc += 3;
                p.r[2] = 0x0000000D;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x00000020;
                cur_pc = if b_taken { 0x80113808 } else { 0x801137E4 };
            }
            0x801137E4 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[16] = p.r[4] & 0xFF;
                cur_pc = if b_taken { 0x80113828 } else { 0x801137EC };
            }
            0x801137EC => {
                cyc += 2;
                cur_pc = 0x80113848;
            }
            0x801137F4 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[18]);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000194));
                p.w32(p.r[28].wrapping_add(0x00000190), 0u32);
                cur_pc = 0x80113810;
            }
            0x80113808 => {
                cyc += 2;
                p.r[2] = p.r32(p.r[18]);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000194));
                cur_pc = 0x80113810;
            }
            0x80113810 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000105)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000194), p.r[2]);
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                cur_pc = 0x80113988;
            }
            0x80113828 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[18]);
                                p.r[3] = p.r8(p.r[2].wrapping_add(0x0000011C)) as u32;
                cur_pc = 0x80113970;
            }
            0x8011383C => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000190));
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                cur_pc = 0x80113980;
            }
            0x80113848 => {
                cyc += 2;
                p.r[31] = 0x80113850;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80113500; return;
            }
            0x80113850 => {
                cyc += 4;
                p.r[2] = p.r[2] & 0xFF;
                p.r[2] = if p.r[2] < 0x00000030 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = 0x0000002F;
                cur_pc = if b_taken { 0x80113888 } else { 0x80113860 };
            }
            0x80113860 => {
                cyc += 2;
                p.r[31] = 0x80113868;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80113500; return;
            }
            0x80113868 => {
                cyc += 4;
                p.r[2] = p.r[2] & 0xFF;
                p.r[2] = if p.r[2] < 0x0000007D { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[17] = 0x0000002F;
                cur_pc = if b_taken { 0x80113888 } else { 0x80113878 };
            }
            0x80113878 => {
                cyc += 2;
                p.r[31] = 0x80113880;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80113500; return;
            }
            0x80113880 => {
                cyc += 2;
                p.r[2] = p.r[2] & 0xFF;
                p.r[17] = p.r[2].wrapping_add(0xFFFFFFD0);
                cur_pc = 0x80113888;
            }
            0x80113888 => {
                cyc += 2;
                p.r[31] = 0x80113890;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801414CC; return;
            }
            0x80113890 => {
                cyc += 48;
                p.r[2] = p.r32(p.r[18]);
                p.r[16] = p.r[17] << 1;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 1;
                p.r[5] = p.r[19] << 3;
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00002944));
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2]) as u32;
                p.r[4] = p.r[23].wrapping_add(p.r[19]);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[30]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w8(p.r[4].wrapping_add(0x0000000C), p.r[2] as u8);
                p.r[2] = p.r32(p.r[18]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00002948));
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w8(p.r[4].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = p.r32(p.r[18]);
                                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[4].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[2] = p.r32(p.r[18]);
                                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000003)) as u32;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000190));
                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[4].wrapping_add(0x00000012), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000008), p.r[3] as u16);
                p.r[2] = p.r32(p.r[18]);
                                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[5] = p.r8(p.r[2].wrapping_add(0x00000003)) as u32;
                p.r[2] = p.r32(p.r[18]);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000194));
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000004)) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                cur_pc = 0x80113950;
            }
            0x80113950 => {
                cyc += 4;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[4].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[31] = 0x80113960;
                p.cycles = cyc; p.pc = 0x801419D0; return;
            }
            0x80113960 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18]);
                                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[3] = p.r8(p.r[16].wrapping_add(0x00000002)) as u32;
                cur_pc = 0x80113970;
            }
            0x80113970 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[22]);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000190));
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                cur_pc = 0x80113980;
            }
            0x80113980 => {
                cyc += 2;
                p.w32(p.r[28].wrapping_add(0x00000190), p.r[2]);
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                cur_pc = 0x80113988;
            }
            0x80113988 => {
                cyc += 4;
                p.r[4] = p.r8(p.r[20]) as u32;
                                let b_taken = p.r[4] != 0u32;
                p.r[21] = p.r[21].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = if b_taken { 0x801137B0 } else { 0x80113998 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80113998(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80113998 => {
                cyc += 2;
                p.r[31] = 0x801139A0;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801414CC; return;
            }
            0x801139A0 => {
                cyc += 14;
                p.r[2] = p.r[21];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801139D8 => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.w32(p.r[28].wrapping_add(0x00000190), p.r[5]);
                p.r[5] = p.r[7];
                p.w32(p.r[28].wrapping_add(0x00000194), p.r[6]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x80113A04;
                p.cycles = cyc; p.pc = 0x80113C00; return;
            }
            0x80113A04 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80113A14 => {
                cyc += 21;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.r[21] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[23]);
                p.r[23] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.w32(p.r[28].wrapping_add(0x00000190), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000194), 0u32);
                p.r[4] = p.r8(p.r[20]) as u32;
                p.r[22] = p.r[6];
                p.r[30] = p.r[7];
                let b_taken = p.r[4] == 0u32;
                p.r[18] = p.r[20];
                if b_taken { p.cycles = cyc; p.pc = 0x80113B9C; return; }
                cur_pc = 0x80113A68;
            }
            0x80113A68 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = 0x801872E0;
                p.r[3] = p.r[21] << 2;
                p.r[17] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = 0x801872C4;
                p.r[19] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[4] & 0xFF;
                cur_pc = 0x80113A88;
            }
            0x80113A88 => {
                cyc += 3;
                p.r[2] = 0x0000000A;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 11 { 1 } else { 0 };
                cur_pc = if b_taken { 0x80113AC8 } else { 0x80113A94 };
            }
            0x80113A94 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000008;
                cur_pc = if b_taken { 0x80113AAC } else { 0x80113A9C };
            }
            0x80113A9C => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[16] = p.r[4] & 0xFF;
                cur_pc = if b_taken { 0x80113B10 } else { 0x80113AA4 };
            }
            0x80113AA4 => {
                cyc += 2;
                cur_pc = 0x80113B1C;
            }
            0x80113AAC => {
                cyc += 3;
                p.r[2] = 0x0000000D;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x00000020;
                cur_pc = if b_taken { 0x80113ADC } else { 0x80113AB8 };
            }
            0x80113AB8 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[16] = p.r[4] & 0xFF;
                cur_pc = if b_taken { 0x80113AFC } else { 0x80113AC0 };
            }
            0x80113AC0 => {
                cyc += 2;
                cur_pc = 0x80113B1C;
            }
            0x80113AC8 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17]);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000194));
                p.w32(p.r[28].wrapping_add(0x00000190), 0u32);
                cur_pc = 0x80113AE4;
            }
            0x80113ADC => {
                cyc += 2;
                p.r[2] = p.r32(p.r[17]);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000194));
                cur_pc = 0x80113AE4;
            }
            0x80113AE4 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000105)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000194), p.r[2]);
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x80113B8C; return;
            }
            0x80113AFC => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17]);
                                p.r[3] = p.r8(p.r[2].wrapping_add(0x0000011C)) as u32;
                p.cycles = cyc; p.pc = 0x80113B74; return;
            }
            0x80113B10 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000190));
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.cycles = cyc; p.pc = 0x80113B84; return;
            }
            0x80113B1C => {
                cyc += 2;
                p.r[31] = 0x80113B24;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80113500; return;
            }
            0x80113B24 => {
                cyc += 4;
                p.r[2] = p.r[2] & 0xFF;
                p.r[2] = if p.r[2] < 0x00000030 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x0000002F;
                if b_taken { p.cycles = cyc; p.pc = 0x80113B5C; return; }
                cur_pc = 0x80113B34;
            }
            0x80113B34 => {
                cyc += 2;
                p.r[31] = 0x80113B3C;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80113500; return;
            }
            0x80113B3C => {
                cyc += 4;
                p.r[2] = p.r[2] & 0xFF;
                p.r[2] = if p.r[2] < 0x0000007D { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x0000002F;
                if b_taken { p.cycles = cyc; p.pc = 0x80113B5C; return; }
                cur_pc = 0x80113B4C;
            }
            0x80113B4C => {
                cyc += 2;
                p.r[31] = 0x80113B54;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80113500; return;
            }
            0x80113B54 => {
                cyc += 2;
                p.r[2] = p.r[2] & 0xFF;
                p.r[4] = p.r[2].wrapping_add(0xFFFFFFD0);
                p.cycles = cyc; p.pc = 0x80113B5C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80113b5c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80113B5C => {
                cyc += 6;
                p.r[3] = p.r32(p.r[17]);
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000002)) as u32;
                cur_pc = 0x80113B74;
            }
            0x80113B74 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[19]);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000190));
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                cur_pc = 0x80113B84;
            }
            0x80113B84 => {
                cyc += 2;
                p.w32(p.r[28].wrapping_add(0x00000190), p.r[2]);
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                cur_pc = 0x80113B8C;
            }
            0x80113B8C => {
                cyc += 4;
                p.r[4] = p.r8(p.r[18]) as u32;
                                let b_taken = p.r[4] != 0u32;
                p.r[3] = p.r[4] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x80113A88; return; }
                cur_pc = 0x80113B9C;
            }
            0x80113B9C => {
                cyc += 12;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000190));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[4] = p.r[21];
                p.r[5] = p.r[30];
                p.w32(p.r[28].wrapping_add(0x00000194), p.r[22]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[2] = p.r[23].wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.w32(p.r[28].wrapping_add(0x00000190), p.r[2]);
                p.r[31] = 0x80113BCC;
                p.r[7] = p.r[20];
                p.cycles = cyc; p.pc = 0x80113C00; return;
            }
            0x80113BCC => {
                cyc += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000038));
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80113C00 => {
                cyc += 36;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.r[19] = p.r[4];
                p.r[8] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.r[20] = p.r[7];
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[30]);
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[2] = p.r[19] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[9] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[5]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x000071E4));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000071E8));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x000071EC));
                p.w32(p.r[9], p.r[3]);
                p.w32(p.r[9].wrapping_add(0x00000004), p.r[4]);
                p.w32(p.r[9].wrapping_add(0x00000008), p.r[5]);
                p.r[4] = p.r8(p.r[20]) as u32;
                                let b_taken = p.r[4] == 0u32;
                p.r[21] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x80113EEC; return; }
                cur_pc = 0x80113C90;
            }
            0x80113C90 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = 0x801872E0;
                p.r[23] = p.r[19] << 2;
                p.r[18] = p.r[23].wrapping_add(p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = 0x801872C4;
                p.r[22] = p.r[23].wrapping_add(p.r[2]);
                p.r[17] = p.r[8];
                cur_pc = 0x80113CB0;
            }
            0x80113CB0 => {
                cyc += 4;
                p.r[3] = p.r[4] & 0xFF;
                p.r[2] = 0x0000000A;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 11 { 1 } else { 0 };
                cur_pc = if b_taken { 0x80113CF4 } else { 0x80113CC0 };
            }
            0x80113CC0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000008;
                cur_pc = if b_taken { 0x80113CD8 } else { 0x80113CC8 };
            }
            0x80113CC8 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[16] = p.r[4] & 0xFF;
                cur_pc = if b_taken { 0x80113D3C } else { 0x80113CD0 };
            }
            0x80113CD0 => {
                cyc += 2;
                cur_pc = 0x80113D48;
            }
            0x80113CD8 => {
                cyc += 3;
                p.r[2] = 0x0000000D;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x00000020;
                cur_pc = if b_taken { 0x80113D08 } else { 0x80113CE4 };
            }
            0x80113CE4 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[16] = p.r[4] & 0xFF;
                cur_pc = if b_taken { 0x80113D28 } else { 0x80113CEC };
            }
            0x80113CEC => {
                cyc += 2;
                cur_pc = 0x80113D48;
            }
            0x80113CF4 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[18]);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000194));
                p.w32(p.r[28].wrapping_add(0x00000190), 0u32);
                cur_pc = 0x80113D10;
            }
            0x80113D08 => {
                cyc += 2;
                p.r[2] = p.r32(p.r[18]);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000194));
                cur_pc = 0x80113D10;
            }
            0x80113D10 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000105)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000194), p.r[2]);
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x80113EDC; return;
            }
            0x80113D28 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[18]);
                                p.r[3] = p.r8(p.r[2].wrapping_add(0x0000011C)) as u32;
                p.cycles = cyc; p.pc = 0x80113EC4; return;
            }
            0x80113D3C => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000190));
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.cycles = cyc; p.pc = 0x80113ED4; return;
            }
            0x80113D48 => {
                cyc += 2;
                p.r[31] = 0x80113D50;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80113500; return;
            }
            0x80113D50 => {
                cyc += 4;
                p.r[2] = p.r[2] & 0xFF;
                p.r[2] = if p.r[2] < 0x00000030 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = 0x0000002F;
                if b_taken { p.cycles = cyc; p.pc = 0x80113D88; return; }
                cur_pc = 0x80113D60;
            }
            0x80113D60 => {
                cyc += 2;
                p.r[31] = 0x80113D68;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80113500; return;
            }
            0x80113D68 => {
                cyc += 4;
                p.r[2] = p.r[2] & 0xFF;
                p.r[2] = if p.r[2] < 0x0000007D { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[7] = 0x0000002F;
                p.cycles = cyc; p.pc = if b_taken { 0x80113D88 } else { 0x80113D78 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80113d78(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80113D78 => {
                cyc += 2;
                p.r[31] = 0x80113D80;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80113500; return;
            }
            0x80113D80 => {
                cyc += 2;
                p.r[2] = p.r[2] & 0xFF;
                p.r[7] = p.r[2].wrapping_add(0xFFFFFFD0);
                cur_pc = 0x80113D88;
            }
            0x80113D88 => {
                cyc += 48;
                p.r[2] = p.r[23].wrapping_add(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00007238));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x0000723C));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00007240));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[6] = p.r32(p.r[1].wrapping_add(0x00007244));
                p.w32(p.r[17], p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000004), p.r[4]);
                p.w32(p.r[17].wrapping_add(0x00000008), p.r[5]);
                p.w32(p.r[17].wrapping_add(0x0000000C), p.r[6]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00007248));
                                p.w32(p.r[17].wrapping_add(0x00000010), p.r[3]);
                p.r[2] = p.r32(p.r[18]);
                p.r[16] = p.r[7] << 1;
                p.r[16] = p.r[16].wrapping_add(p.r[7]);
                p.r[16] = p.r[16] << 1;
                p.r[4] = p.r[19] << 3;
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00002944));
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2]) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w8(p.r[17].wrapping_add(0x0000000C), p.r[2] as u8);
                p.r[2] = p.r32(p.r[18]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00002948));
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w8(p.r[17].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = p.r32(p.r[18]);
                                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                cur_pc = 0x80113E48;
            }
            0x80113E48 => {
                cyc += 27;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[17].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[2] = p.r32(p.r[18]);
                                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000003)) as u32;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000190));
                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[17].wrapping_add(0x00000012), p.r[2] as u16);
                p.w16(p.r[17].wrapping_add(0x00000008), p.r[3] as u16);
                p.r[2] = p.r32(p.r[18]);
                                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[6] = p.r8(p.r[2].wrapping_add(0x00000003)) as u32;
                p.r[2] = p.r32(p.r[18]);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000194));
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[17];
                p.r[4] = p.r[30];
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[31] = 0x80113EB4;
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x80113EB4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18]);
                                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[3] = p.r8(p.r[16].wrapping_add(0x00000002)) as u32;
                cur_pc = 0x80113EC4;
            }
            0x80113EC4 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[22]);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000190));
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                cur_pc = 0x80113ED4;
            }
            0x80113ED4 => {
                cyc += 2;
                p.w32(p.r[28].wrapping_add(0x00000190), p.r[2]);
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                cur_pc = 0x80113EDC;
            }
            0x80113EDC => {
                cyc += 4;
                p.r[4] = p.r8(p.r[20]) as u32;
                p.r[17] = p.r[17].wrapping_add(0x00000014);
                let b_taken = p.r[4] != 0u32;
                p.r[21] = p.r[21].wrapping_add(0x00000001);
                if b_taken { p.cycles = cyc; p.pc = 0x80113CB0; return; }
                cur_pc = 0x80113EEC;
            }
            0x80113EEC => {
                cyc += 3;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[31] = 0x80113EF8;
                p.r[4] = p.r[30];
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x80113EF8 => {
                cyc += 14;
                p.r[2] = p.r[21];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000038));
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80113F30 => {
                cyc += 48;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF40);
                p.w32(p.r[29].wrapping_add(0x000000BC), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x000000B8), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x000000B4), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x000000B0), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x000000AC), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x000000A8), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x000000A4), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x000000A0), p.r[16]);
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CF1F4;
                p.r[2] = p.ram[0x33C7D];
                p.r[3] = p.ram[0x33C7E];
                p.r[4] = p.ram[0x33C7F];
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[4]);
                p.r[2] = p.ram[0x33C80];
                p.r[3] = p.ram[0x33C81];
                p.r[4] = p.ram[0x33C82];
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[4]);
                p.r[2] = p.ram[0x33C83];
                p.r[3] = p.ram[0x33C84];
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[3]);
                p.r[2] = p.r[29].wrapping_add(0x00000040);
                p.r[3] = p.r[29].wrapping_add(0x00000050);
                p.w32(p.r[29].wrapping_add(0x00000080), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000084), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000088), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000008C), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000090), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000094), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000098), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000080));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000084));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000088));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x0000008C));
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[4]);
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[5]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000090));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000094));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000098));
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[2]);
                p.cycles = cyc; p.pc = 0x80113FF0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80113ff0(p: &mut Psx) {
    match p.pc {
            0x80113FF0 => {
                p.cycles += 51;
                p.w32(p.r[29].wrapping_add(0x00000074), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000078), p.r[4]);
                p.r[18] = 0x00000000;
                p.r[22] = p.r[29].wrapping_add(0x00000018);
                p.r[16] = p.r[22];
                p.r[21] = 0x00000000;
                p.r[17] = 0x80180000;
                p.r[17] = 0x80187238;
                p.r[20] = 0x00000000;
                p.r[19] = 0x00000000;
                p.r[3] = 0x80160000;
                p.r[3] = 0x8016297C;
                p.r[4] = 0xFFFFFFFF;
                p.r[2] = 0x80160000;
                p.r[2] = 0x80162D1C;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61CBC, p.r[2]);
                p.r[2] = 0x00000003;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61CB5, p.r[2]);
                p.r[2] = 0x00000007;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61CB6, p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = 0x80162B4C;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61CBE, p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = 0x80162D58;
                p.w32(p.r[28].wrapping_add(0x00000190), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000194), 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61CB8, p.r[3]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61CB1, p.r[4]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61CB9, p.r[3]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61CB2, p.r[4]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61CBD, p.r[3]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61CB7, p.r[4]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61CBB, p.r[2]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61CB4, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61CBA, p.r[2]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61CB3, 0u32);
                p.pc = 0x801140BC; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

