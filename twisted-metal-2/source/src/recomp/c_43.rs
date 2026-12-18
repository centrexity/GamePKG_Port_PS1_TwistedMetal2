// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x801128B8 {
        if v_pc >= 0x80111904 && v_pc <= 0x80111B48 { f_80111904(p); return; }
        if v_pc >= 0x80111B50 && v_pc <= 0x80111C6C { f_80111b50(p); return; }
        if v_pc >= 0x80111C74 && v_pc <= 0x80111E20 { f_80111c74(p); return; }
        if v_pc >= 0x80111E2C && v_pc <= 0x8011200C { f_80111e2c(p); return; }
        if v_pc >= 0x80112020 && v_pc <= 0x801121D4 { f_80112020(p); return; }
        if v_pc >= 0x80112204 && v_pc <= 0x801123E4 { f_80112204(p); return; }
        if v_pc >= 0x80112414 && v_pc <= 0x80112600 { f_80112414(p); return; }
        if v_pc >= 0x80112634 && v_pc <= 0x80112898 { f_80112634(p); return; }
    } else {
        if v_pc >= 0x801128B8 && v_pc <= 0x80112A4C { f_801128b8(p); return; }
        if v_pc >= 0x80112A6C && v_pc <= 0x80112BEC { f_80112a6c(p); return; }
        if v_pc >= 0x80112BF4 && v_pc <= 0x80112CE8 { f_80112bf4(p); return; }
        if v_pc >= 0x80112CEC && v_pc <= 0x80112E10 { f_80112cec(p); return; }
        if v_pc >= 0x80112E1C && v_pc <= 0x80112FE4 { f_80112e1c(p); return; }
        if v_pc >= 0x80112FF0 && v_pc <= 0x80113138 { f_80112ff0(p); return; }
        if v_pc >= 0x80113140 && v_pc <= 0x80113378 { f_80113140(p); return; }
        if v_pc >= 0x80113394 && v_pc <= 0x80113590 { f_80113394(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_80111904(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80111904 => {
                p.cycles += 2;
                p.r[31] = 0x8011190C;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x8011190C => {
                p.cycles += 1;
                p.w32(p.r[28].wrapping_add(0x00000188), 0u32);
                p.pc = 0x80111910;
            }
            0x80111910 => {
                p.cycles += 12;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xC0;
                p.r[6] = 0u32 | 0x1;
                p.r[7] = 0u32 | 0x10;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00006DE4);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x8;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r[18] & 0xFF;
                p.r[31] = 0x80111940;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x80110918;
                return;
            }
            0x80111940 => {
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
            0x8011195C => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00006E64);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0u32 | 0xC;
                p.r[6] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x10;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80111990;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x80110918;
                return;
            }
            0x80111990 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801119A0 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00006E64);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0u32 | 0x18;
                p.r[6] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x10;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x801119D4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x80110918;
                return;
            }
            0x801119D4 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801119E4 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00006E64);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0u32 | 0x30;
                p.r[6] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x10;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80111A18;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x80110918;
                return;
            }
            0x80111A18 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80111A28 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00006E64);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0u32 | 0x60;
                p.r[6] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x10;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80111A5C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x80110918;
                return;
            }
            0x80111A5C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80111A6C => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00006E64);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0u32 | 0x60;
                p.r[6] = 0u32 | 0x1;
                p.r[7] = 0u32 | 0x10;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80111AA0;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x80110918;
                return;
            }
            0x80111AA0 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80111AB0 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00007064);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0u32 | 0x10;
                p.r[6] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x10;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80111AE4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x80110918;
                return;
            }
            0x80111AE4 => {
                p.cycles += 3;
                p.r[3] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x80111B10 } else { 0x80111AF0 };
            }
            0x80111AF0 => {
                p.cycles += 8;
                p.r[2] = 0u32 | 0x6;
                p.w32(p.r[3].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0u32 | 0x64;
                p.w8(p.r[3].wrapping_add(0x00000003), 0u32 as u8);
                p.w8(p.r[3].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                p.pc = 0x80111B10;
            }
            0x80111B10 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r[3].wrapping_add(0u32);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                p.pc = j_tgt;
                return;
            }
            0x80111B20 => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000188));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.r[2] = if (p.r[2] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.pc = if b_taken { 0x80111BA8 } else { 0x80111B48 };
                if b_taken { return; }
            }
            0x80111B48 => {
                p.cycles += 2;
                p.r[31] = 0x80111B50;
                p.pc = 0x800D1C18;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80111b50(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80111B50 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x80111B80 } else { 0x80111B58 };
            }
            0x80111B58 => {
                p.cycles += 2;
                p.r[31] = 0x80111B60;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D3550;
                return;
            }
            0x80111B60 => {
                p.cycles += 2;
                p.r[31] = 0x80111B68;
                p.pc = 0x800D3590;
                return;
            }
            0x80111B68 => {
                p.cycles += 2;
                p.r[31] = 0x80111B70;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x80111B70 => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0x8;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80111B9C;
            }
            0x80111B80 => {
                p.cycles += 2;
                p.r[31] = 0x80111B88;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x80111B88 => {
                p.cycles += 2;
                p.r[31] = 0x80111B90;
                p.pc = 0x800D3590;
                return;
            }
            0x80111B90 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x8;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111B9C;
            }
            0x80111B9C => {
                p.cycles += 2;
                p.r[31] = 0x80111BA4;
                p.r[7] = 0u32 | 0x4B;
                p.pc = 0x800D3334;
                return;
            }
            0x80111BA4 => {
                p.cycles += 1;
                p.w32(p.r[28].wrapping_add(0x00000188), 0u32);
                p.pc = 0x80111BA8;
            }
            0x80111BA8 => {
                p.cycles += 12;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x10;
                p.r[6] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x10;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00007064);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r[18] & 0xFF;
                p.r[31] = 0x80111BD8;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x80110918;
                return;
            }
            0x80111BD8 => {
                p.cycles += 3;
                p.r[3] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0x6;
                p.pc = if b_taken { 0x80111C04 } else { 0x80111BE4 };
            }
            0x80111BE4 => {
                p.cycles += 8;
                p.w32(p.r[3].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32.wrapping_add(0xFFFFFF96);
                p.w8(p.r[3].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                p.pc = 0x80111C04;
            }
            0x80111C04 => {
                p.cycles += 8;
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80111C24 => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000188));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.r[2] = if (p.r[2] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.pc = if b_taken { 0x80111CAC } else { 0x80111C4C };
                if b_taken { return; }
            }
            0x80111C4C => {
                p.cycles += 2;
                p.r[31] = 0x80111C54;
                p.pc = 0x800D1C18;
                return;
            }
            0x80111C54 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x80111C84 } else { 0x80111C5C };
                if b_taken { return; }
            }
            0x80111C5C => {
                p.cycles += 2;
                p.r[31] = 0x80111C64;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D3550;
                return;
            }
            0x80111C64 => {
                p.cycles += 2;
                p.r[31] = 0x80111C6C;
                p.pc = 0x800D3590;
                return;
            }
            0x80111C6C => {
                p.cycles += 2;
                p.r[31] = 0x80111C74;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80111c74(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80111C74 => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0x8;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80111CA0;
            }
            0x80111C84 => {
                p.cycles += 2;
                p.r[31] = 0x80111C8C;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x80111C8C => {
                p.cycles += 2;
                p.r[31] = 0x80111C94;
                p.pc = 0x800D3590;
                return;
            }
            0x80111C94 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x8;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111CA0;
            }
            0x80111CA0 => {
                p.cycles += 2;
                p.r[31] = 0x80111CA8;
                p.r[7] = 0u32 | 0x4B;
                p.pc = 0x800D3334;
                return;
            }
            0x80111CA8 => {
                p.cycles += 1;
                p.w32(p.r[28].wrapping_add(0x00000188), 0u32);
                p.pc = 0x80111CAC;
            }
            0x80111CAC => {
                p.cycles += 12;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x6;
                p.r[6] = 0u32 | 0x1;
                p.r[7] = 0u32 | 0x10;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00007064);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r[18] & 0xFF;
                p.r[31] = 0x80111CDC;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x80110918;
                return;
            }
            0x80111CDC => {
                p.cycles += 3;
                p.r[3] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80111D00 } else { 0x80111CE8 };
            }
            0x80111CE8 => {
                p.cycles += 6;
                p.w32(p.r[3].wrapping_add(0x00000028), 0u32);
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0u32 | 0x32;
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), 0u32 as u8);
                p.pc = 0x80111D00;
            }
            0x80111D00 => {
                p.cycles += 8;
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80111D20 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00007144);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0u32 | 0x3;
                p.r[6] = 0u32 | 0x1;
                p.r[7] = 0u32 | 0x8;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80111D54;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x80110918;
                return;
            }
            0x80111D54 => {
                p.cycles += 3;
                p.r[3] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0x32;
                p.pc = if b_taken { 0x80111D74 } else { 0x80111D60 };
            }
            0x80111D60 => {
                p.cycles += 5;
                p.w16(p.r[3].wrapping_add(0x0000000C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = 0u32 | 0x3C;
                p.w16(p.r[3].wrapping_add(0x0000000E), p.r[2] as u16);
                p.pc = 0x80111D74;
            }
            0x80111D74 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80111D84 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00007144);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0u32 | 0x5;
                p.r[6] = 0u32 | 0x1;
                p.r[7] = 0u32 | 0x8;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80111DB8;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x80110918;
                return;
            }
            0x80111DB8 => {
                p.cycles += 3;
                p.r[3] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x80111DDC } else { 0x80111DC4 };
            }
            0x80111DC4 => {
                p.cycles += 6;
                p.r[2] = 0u32 | 0x32;
                p.w16(p.r[3].wrapping_add(0x0000000C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = 0u32 | 0x64;
                p.w16(p.r[3].wrapping_add(0x0000000E), p.r[2] as u16);
                p.pc = 0x80111DDC;
            }
            0x80111DDC => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r[3].wrapping_add(0u32);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                p.pc = j_tgt;
                return;
            }
            0x80111DEC => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00007144);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0u32 | 0xA;
                p.r[6] = 0u32 | 0x1;
                p.r[7] = 0u32 | 0x8;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80111E20;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x80110918;
                return;
            }
            0x80111E20 => {
                p.cycles += 3;
                p.r[3] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x80111E44 } else { 0x80111E2C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80111e2c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80111E2C => {
                p.cycles += 6;
                p.r[2] = 0u32 | 0x32;
                p.w16(p.r[3].wrapping_add(0x0000000C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = 0u32 | 0xC8;
                p.w16(p.r[3].wrapping_add(0x0000000E), p.r[2] as u16);
                p.pc = 0x80111E44;
            }
            0x80111E44 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r[3].wrapping_add(0u32);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                p.pc = j_tgt;
                return;
            }
            0x80111E54 => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x199;
                p.r[6] = 0u32 | 0x199;
                p.r[7] = 0u32 | 0x555;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.r[31] = 0x80111E84;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.pc = 0x8010BDE8;
                return;
            }
            0x80111E84 => {
                p.cycles += 12;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xA;
                p.r[6] = 0u32 | 0x1;
                p.r[7] = 0u32 | 0x8;
                p.r[19] = 0x80180000;
                p.r[19] = p.r[19].wrapping_add(0x00007144);
                p.r[18] = 0u32 | 0x1;
                p.r[16] = p.r[16] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[18]);
                p.r[31] = 0x80111EB4;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = 0x80110918;
                return;
            }
            0x80111EB4 => {
                p.cycles += 3;
                p.r[3] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0x32;
                p.pc = if b_taken { 0x80111ED4 } else { 0x80111EC0 };
            }
            0x80111EC0 => {
                p.cycles += 5;
                p.w16(p.r[3].wrapping_add(0x0000000C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = 0u32 | 0x12C;
                p.w16(p.r[3].wrapping_add(0x0000000E), p.r[2] as u16);
                p.pc = 0x80111ED4;
            }
            0x80111ED4 => {
                p.cycles += 5;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x199;
                p.r[6] = 0u32 | 0x199;
                p.r[31] = 0x80111EE8;
                p.r[7] = 0u32 | 0x555;
                p.pc = 0x8010BDE8;
                return;
            }
            0x80111EE8 => {
                p.cycles += 8;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xA;
                p.r[6] = 0u32 | 0x1;
                p.r[7] = 0u32 | 0x8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[18]);
                p.r[31] = 0x80111F08;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = 0x80110918;
                return;
            }
            0x80111F08 => {
                p.cycles += 3;
                p.r[3] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0x32;
                p.pc = if b_taken { 0x80111F28 } else { 0x80111F14 };
            }
            0x80111F14 => {
                p.cycles += 5;
                p.w16(p.r[3].wrapping_add(0x0000000C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = 0u32 | 0x12C;
                p.w16(p.r[3].wrapping_add(0x0000000E), p.r[2] as u16);
                p.pc = 0x80111F28;
            }
            0x80111F28 => {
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
            0x80111F48 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00007144);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0u32 | 0xA;
                p.r[6] = 0u32 | 0x1;
                p.r[7] = 0u32 | 0x8;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80111F7C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x80110918;
                return;
            }
            0x80111F7C => {
                p.cycles += 3;
                p.r[3] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x80111FA0 } else { 0x80111F88 };
            }
            0x80111F88 => {
                p.cycles += 6;
                p.r[2] = 0u32 | 0x32;
                p.w16(p.r[3].wrapping_add(0x0000000C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = 0u32 | 0x12C;
                p.w16(p.r[3].wrapping_add(0x0000000E), p.r[2] as u16);
                p.pc = 0x80111FA0;
            }
            0x80111FA0 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r[3].wrapping_add(0u32);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                p.pc = j_tgt;
                return;
            }
            0x80111FB0 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.r[31] = 0x80111FC4;
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.pc = 0x80138888;
                return;
            }
            0x80111FC4 => {
                p.cycles += 13;
                p.r[2] = p.r[2] & 0x3;
                p.r[2] = p.r[2] << 3;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00006DEC);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x9;
                p.r[6] = 0u32 | 0x1;
                p.r[7] = 0u32 | 0x2;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.r[31] = 0x80111FF8;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.pc = 0x80110918;
                return;
            }
            0x80111FF8 => {
                p.cycles += 3;
                p.r[16] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[16] == 0u32;
                p.pc = if b_taken { 0x80112080 } else { 0x80112004 };
                if b_taken { return; }
            }
            0x80112004 => {
                p.cycles += 2;
                p.r[31] = 0x8011200C;
                p.pc = 0x80138888;
                return;
            }
            0x8011200C => {
                p.cycles += 5;
                p.r[2] = p.r[2] & 0x7;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFD);
                p.w32(p.r[16].wrapping_add(0x00000020), p.r[2]);
                p.r[31] = 0x80112020;
                p.pc = 0x80138888;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80112020(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80112020 => {
                p.cycles += 5;
                p.r[2] = p.r[2] & 0x7;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFD);
                p.w32(p.r[16].wrapping_add(0x00000024), p.r[2]);
                p.r[31] = 0x80112034;
                p.pc = 0x80138888;
                return;
            }
            0x80112034 => {
                p.cycles += 4;
                p.r[2] = p.r[2] & 0xF;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFB);
                let b_taken = (p.r[2] as i32) > 0;
                p.pc = if b_taken { 0x80112058 } else { 0x80112044 };
            }
            0x80112044 => {
                p.cycles += 2;
                p.r[31] = 0x8011204C;
                p.pc = 0x80138888;
                return;
            }
            0x8011204C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xF;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFB);
                p.pc = 0x8011205C;
            }
            0x80112058 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011205C;
            }
            0x8011205C => {
                p.cycles += 9;
                p.w32(p.r[16].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[16].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFC6);
                p.w8(p.r[16].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x42;
                p.w8(p.r[16].wrapping_add(0x00000004), p.r[2] as u8);
                p.r[2] = 0u32 | 0x21;
                p.w8(p.r[16].wrapping_add(0x00000005), p.r[2] as u8);
                p.pc = 0x80112080;
            }
            0x80112080 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80112094 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00006F64);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0u32 | 0x6;
                p.r[6] = 0u32 | 0x1;
                p.r[7] = 0u32 | 0x10;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x801120C8;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x80110918;
                return;
            }
            0x801120C8 => {
                p.cycles += 3;
                p.r[3] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x801120F0 } else { 0x801120D4 };
            }
            0x801120D4 => {
                p.cycles += 7;
                p.w32(p.r[3].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0u32 | 0x40;
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                p.pc = 0x801120F0;
            }
            0x801120F0 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80112100 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00006F64);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0u32 | 0xC;
                p.r[6] = 0u32 | 0x1;
                p.r[7] = 0u32 | 0x10;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80112134;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x80110918;
                return;
            }
            0x80112134 => {
                p.cycles += 3;
                p.r[3] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0x6;
                p.pc = if b_taken { 0x8011215C } else { 0x80112140 };
            }
            0x80112140 => {
                p.cycles += 7;
                p.w32(p.r[3].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0u32 | 0x40;
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                p.pc = 0x8011215C;
            }
            0x8011215C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011216C => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00006F64);
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0u32 | 0x18;
                p.r[6] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x10;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[31] = 0x8011219C;
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.pc = 0x80110918;
                return;
            }
            0x8011219C => {
                p.cycles += 3;
                p.r[3] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0xA;
                p.pc = if b_taken { 0x801121C4 } else { 0x801121A8 };
            }
            0x801121A8 => {
                p.cycles += 7;
                p.w32(p.r[3].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0u32 | 0x40;
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                p.pc = 0x801121C4;
            }
            0x801121C4 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801121D4 => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00006F64);
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0u32 | 0x30;
                p.r[6] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x10;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[31] = 0x80112204;
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.pc = 0x80110918;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80112204(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80112204 => {
                p.cycles += 3;
                p.r[3] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0xF;
                p.pc = if b_taken { 0x8011222C } else { 0x80112210 };
            }
            0x80112210 => {
                p.cycles += 7;
                p.w32(p.r[3].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0u32 | 0x40;
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                p.pc = 0x8011222C;
            }
            0x8011222C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011223C => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00006F64);
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0u32 | 0x80;
                p.r[6] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x10;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[31] = 0x8011226C;
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.pc = 0x80110918;
                return;
            }
            0x8011226C => {
                p.cycles += 3;
                p.r[3] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0xF;
                p.pc = if b_taken { 0x80112294 } else { 0x80112278 };
            }
            0x80112278 => {
                p.cycles += 7;
                p.w32(p.r[3].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0u32 | 0x40;
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                p.pc = 0x80112294;
            }
            0x80112294 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801122A4 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00006FE4);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0u32 | 0x6;
                p.r[6] = 0u32 | 0x1;
                p.r[7] = 0u32 | 0x10;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x801122D8;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x80110918;
                return;
            }
            0x801122D8 => {
                p.cycles += 3;
                p.r[3] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x80112300 } else { 0x801122E4 };
            }
            0x801122E4 => {
                p.cycles += 7;
                p.w32(p.r[3].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0u32.wrapping_add(0xFFFFFF80);
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                p.pc = 0x80112300;
            }
            0x80112300 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80112310 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00006FE4);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0u32 | 0xC;
                p.r[6] = 0u32 | 0x1;
                p.r[7] = 0u32 | 0x10;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80112344;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x80110918;
                return;
            }
            0x80112344 => {
                p.cycles += 3;
                p.r[3] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0x6;
                p.pc = if b_taken { 0x8011236C } else { 0x80112350 };
            }
            0x80112350 => {
                p.cycles += 7;
                p.w32(p.r[3].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0u32.wrapping_add(0xFFFFFF80);
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                p.pc = 0x8011236C;
            }
            0x8011236C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011237C => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00006FE4);
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0u32 | 0x18;
                p.r[6] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x10;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[31] = 0x801123AC;
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.pc = 0x80110918;
                return;
            }
            0x801123AC => {
                p.cycles += 3;
                p.r[3] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0xA;
                p.pc = if b_taken { 0x801123D4 } else { 0x801123B8 };
            }
            0x801123B8 => {
                p.cycles += 7;
                p.w32(p.r[3].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0u32.wrapping_add(0xFFFFFF80);
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                p.pc = 0x801123D4;
            }
            0x801123D4 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801123E4 => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00006FE4);
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0u32 | 0x30;
                p.r[6] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x10;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[31] = 0x80112414;
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.pc = 0x80110918;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80112414(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80112414 => {
                p.cycles += 3;
                p.r[3] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0xF;
                p.pc = if b_taken { 0x8011243C } else { 0x80112420 };
            }
            0x80112420 => {
                p.cycles += 7;
                p.w32(p.r[3].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0u32.wrapping_add(0xFFFFFF80);
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                p.pc = 0x8011243C;
            }
            0x8011243C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011244C => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00007064);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = 0u32 | 0x1;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0u32 | 0x6;
                p.r[6] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x10;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[31] = 0x80112484;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80110918;
                return;
            }
            0x80112484 => {
                p.cycles += 3;
                p.r[3] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x801124A8 } else { 0x80112490 };
            }
            0x80112490 => {
                p.cycles += 6;
                p.w32(p.r[3].wrapping_add(0x00000028), p.r[16]);
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0u32 | 0x10;
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                p.pc = 0x801124A8;
            }
            0x801124A8 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801124BC => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00007064);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0u32 | 0xC;
                p.r[6] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x10;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x801124F0;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x80110918;
                return;
            }
            0x801124F0 => {
                p.cycles += 3;
                p.r[3] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x80112518 } else { 0x801124FC };
            }
            0x801124FC => {
                p.cycles += 7;
                p.w32(p.r[3].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0u32 | 0x10;
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                p.pc = 0x80112518;
            }
            0x80112518 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80112528 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00007064);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0u32 | 0x18;
                p.r[6] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x10;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x8011255C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x80110918;
                return;
            }
            0x8011255C => {
                p.cycles += 3;
                p.r[3] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0x6;
                p.pc = if b_taken { 0x80112584 } else { 0x80112568 };
            }
            0x80112568 => {
                p.cycles += 7;
                p.w32(p.r[3].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0u32 | 0x10;
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                p.pc = 0x80112584;
            }
            0x80112584 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80112594 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00007064);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0u32 | 0x30;
                p.r[6] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x10;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x801125C8;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x80110918;
                return;
            }
            0x801125C8 => {
                p.cycles += 3;
                p.r[3] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0xA;
                p.pc = if b_taken { 0x801125F0 } else { 0x801125D4 };
            }
            0x801125D4 => {
                p.cycles += 7;
                p.w32(p.r[3].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0u32 | 0x10;
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                p.pc = 0x801125F0;
            }
            0x801125F0 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80112600 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00007194);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0u32 | 0x8;
                p.r[6] = 0u32 | 0x1;
                p.r[7] = 0u32 | 0xA;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80112634;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x80110918;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80112634(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80112634 => {
                p.cycles += 3;
                p.r[3] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x80112668 } else { 0x80112640 };
            }
            0x80112640 => {
                p.cycles += 10;
                p.r[2] = 0u32 | 0x5;
                p.w16(p.r[3].wrapping_add(0x0000000C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[3].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w8(p.r[3].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFC8);
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.r[2] = 0u32 | 0x32;
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                p.pc = 0x80112668;
            }
            0x80112668 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r[3].wrapping_add(0u32);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                p.pc = j_tgt;
                return;
            }
            0x80112678 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.r[31] = 0x80112694;
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.pc = 0x80138888;
                return;
            }
            0x80112694 => {
                p.cycles += 24;
                p.r[3] = 0x92490000;
                p.r[3] = p.r[3] | 0x2493;
                p.op_mult(p.r[2], p.r[3]);
                p.r[16] = p.r[16] & 0xFF;
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[5] = 0u32 | 0x8;
                p.r[6] = 0u32 | 0x1;
                p.r[7] = 0u32 | 0x2;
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
                p.r[3] = p.r[3].wrapping_add(0x00006F04);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x801126F4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x80110918;
                return;
            }
            0x801126F4 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011270C => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.r[31] = 0x80112728;
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.pc = 0x80138888;
                return;
            }
            0x80112728 => {
                p.cycles += 24;
                p.r[3] = 0x2AAA0000;
                p.r[3] = p.r[3] | 0xAAAB;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = 0u32 | 0x1;
                p.r[16] = p.r[16] & 0xFF;
                p.r[4] = ((p.r[2] as i32) >> 31) as u32;
                p.r[5] = 0u32 | 0x8;
                p.r[6] = 0u32 | 0x1;
                p.r[7] = 0u32 | 0x3;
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
                p.r[3] = p.r[3].wrapping_add(0x00006F04);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x80112788;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x80110918;
                return;
            }
            0x80112788 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801127A0 => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00006F44);
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0u32 | 0x4;
                p.r[6] = 0u32 | 0x6;
                p.r[7] = 0u32 | 0x4;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[31] = 0x801127D0;
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.pc = 0x80110918;
                return;
            }
            0x801127D0 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801127E0 => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00006DE4);
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.r[5] = 0u32 | 0x8;
                p.r[6] = 0u32 | 0x1;
                p.r[7] = 0u32 | 0x2;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[31] = 0x80112810;
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.pc = 0x80110918;
                return;
            }
            0x80112810 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80112820 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00005144);
                p.pc = 0x80112838;
            }
            0x80112838 => {
                p.cycles += 8;
                p.w8(p.r[3].wrapping_add(0x0000000A), p.r[5] as u8);
                p.w32(p.r[3].wrapping_add(0x00000010), 0u32);
                p.w8(p.r[3].wrapping_add(0x00000007), p.r[4] as u8);
                p.w16(p.r[3].wrapping_add(0x0000000C), 0u32 as u16);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 150 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000030);
                p.pc = if b_taken { 0x80112838 } else { 0x80112858 };
                if p.cycles >= p.next_event { return; }
            }
            0x80112858 => {
                p.cycles += 2;
                p.r[31] = 0x80112860;
                p.pc = 0x80112C30;
                return;
            }
            0x80112860 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80112870 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x00007144);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80112890;
                p.r[6] = 0u32 | 0xA;
                p.pc = 0x8014E008;
                return;
            }
            0x80112890 => {
                p.cycles += 2;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.pc = 0x80112898;
            }
            0x80112898 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = p.r[2] & 0x1F;
                p.r[2] = p.r[2].wrapping_add(0x00000020);
                p.w16(p.r[16].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = if (p.r[3] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000008);
                p.pc = if b_taken { 0x80112898 } else { 0x801128B8 };
                if !b_taken { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801128b8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801128B8 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801128CC => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x00006DE4);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x801128EC;
                p.r[6] = 0u32 | 0x10;
                p.pc = 0x8014E008;
                return;
            }
            0x801128EC => {
                p.cycles += 2;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.pc = 0x801128F4;
            }
            0x801128F4 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = p.r[2] & 0x1F;
                p.r[2] = p.r[2].wrapping_add(0x00000020);
                p.w16(p.r[16].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = if (p.r[3] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000008);
                p.pc = if b_taken { 0x801128F4 } else { 0x80112914 };
                if p.cycles >= p.next_event { return; }
            }
            0x80112914 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80112928 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0x00006E64);
                p.r[31] = 0x80112940;
                p.r[6] = 0u32 | 0x10;
                p.pc = 0x8014E008;
                return;
            }
            0x80112940 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80112950 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0x00006F64);
                p.r[31] = 0x80112968;
                p.r[6] = 0u32 | 0x10;
                p.pc = 0x8014E008;
                return;
            }
            0x80112968 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80112978 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0x00006FE4);
                p.r[31] = 0x80112990;
                p.r[6] = 0u32 | 0x10;
                p.pc = 0x8014E008;
                return;
            }
            0x80112990 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801129A0 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0x00007064);
                p.r[31] = 0x801129B8;
                p.r[6] = 0u32 | 0x10;
                p.pc = 0x8014E008;
                return;
            }
            0x801129B8 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801129C8 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0x00006F04);
                p.r[31] = 0x801129E0;
                p.r[6] = 0u32 | 0x8;
                p.pc = 0x8014E008;
                return;
            }
            0x801129E0 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801129F0 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x00006EE4);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80112A10;
                p.r[6] = 0u32 | 0x4;
                p.pc = 0x8014E008;
                return;
            }
            0x80112A10 => {
                p.cycles += 2;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.pc = 0x80112A18;
            }
            0x80112A18 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = p.r[2] & 0x1F;
                p.r[2] = p.r[2].wrapping_add(0x00000020);
                p.w16(p.r[16].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = if (p.r[3] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000008);
                p.pc = if b_taken { 0x80112A18 } else { 0x80112A38 };
                if p.cycles >= p.next_event { return; }
            }
            0x80112A38 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80112A4C => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x000070E4);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80112A6C;
                p.r[6] = 0u32 | 0x8;
                p.pc = 0x8014E008;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80112a6c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80112A6C => {
                p.cycles += 2;
                p.r[31] = 0x80112A74;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800D6EF4;
                return;
            }
            0x80112A74 => {
                p.cycles += 2;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.pc = 0x80112A7C;
            }
            0x80112A7C => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = p.r[2] & 0x1F;
                p.r[2] = p.r[2].wrapping_add(0x00000020);
                p.w16(p.r[16].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = if (p.r[3] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000008);
                p.pc = if b_taken { 0x80112A7C } else { 0x80112A9C };
                if p.cycles >= p.next_event { return; }
            }
            0x80112A9C => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80112AB0 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0x00007194);
                p.r[31] = 0x80112AC8;
                p.r[6] = 0u32 | 0x1E;
                p.pc = 0x8014E008;
                return;
            }
            0x80112AC8 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80112AD8 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0x00006F44);
                p.r[31] = 0x80112AF0;
                p.r[6] = 0u32 | 0x4;
                p.pc = 0x8014E008;
                return;
            }
            0x80112AF0 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80112B00 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x00007124);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80112B20;
                p.r[6] = 0u32 | 0x4;
                p.pc = 0x8014E008;
                return;
            }
            0x80112B20 => {
                p.cycles += 2;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.pc = 0x80112B28;
            }
            0x80112B28 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = p.r[2] & 0x1F;
                p.r[2] = p.r[2].wrapping_add(0x00000020);
                p.w16(p.r[16].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = if (p.r[3] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000008);
                p.pc = if b_taken { 0x80112B28 } else { 0x80112B48 };
                if p.cycles >= p.next_event { return; }
            }
            0x80112B48 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80112B5C => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0x00000F48);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80112B74;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x8014E008;
                return;
            }
            0x80112B74 => {
                p.cycles += 10;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000574)) as u32;
                p.r[3] = p.r8(p.r[28].wrapping_add(0x00000575)) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000006);
                p.r[3] = p.r[3].wrapping_add(0x00000002);
                p.w8(p.r[28].wrapping_add(0x00000574), p.r[2] as u8);
                p.w8(p.r[28].wrapping_add(0x00000575), p.r[3] as u8);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80112B9C => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x29E;
                p.pc = if b_taken { 0x80112C20 } else { 0x80112BB4 };
                if b_taken { return; }
            }
            0x80112BB4 => {
                p.cycles += 2;
                let b_taken = p.r[4] != p.r[2];
                p.r[2] = 0u32 | 0x29F;
                p.pc = if b_taken { 0x80112BD0 } else { 0x80112BBC };
            }
            0x80112BBC => {
                p.cycles += 5;
                p.r[4] = p.r[5].wrapping_add(0u32);
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0x00006D64);
                p.pc = 0x80112C18;
                return;
            }
            0x80112BD0 => {
                p.cycles += 2;
                let b_taken = p.r[4] != p.r[2];
                p.r[2] = 0u32 | 0x2A0;
                p.pc = if b_taken { 0x80112BEC } else { 0x80112BD8 };
            }
            0x80112BD8 => {
                p.cycles += 5;
                p.r[4] = p.r[5].wrapping_add(0u32);
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0x00006D84);
                p.pc = 0x80112C18;
                return;
            }
            0x80112BEC => {
                p.cycles += 2;
                let b_taken = p.r[4] != p.r[2];
                p.r[2] = 0u32 | 0x2A1;
                p.pc = if b_taken { 0x80112C08 } else { 0x80112BF4 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80112bf4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80112BF4 => {
                p.cycles += 5;
                p.r[4] = p.r[5].wrapping_add(0u32);
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0x00006DA4);
                p.pc = 0x80112C18;
            }
            0x80112C08 => {
                p.cycles += 2;
                let b_taken = p.r[4] != p.r[2];
                p.r[4] = p.r[5].wrapping_add(0u32);
                p.pc = if b_taken { 0x80112C20 } else { 0x80112C10 };
            }
            0x80112C10 => {
                p.cycles += 2;
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0x00006DC4);
                p.pc = 0x80112C18;
            }
            0x80112C18 => {
                p.cycles += 2;
                p.r[31] = 0x80112C20;
                p.r[6] = 0u32 | 0x4;
                p.pc = 0x8014E008;
                return;
            }
            0x80112C20 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80112C30 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x2AC;
                p.pc = 0x80112C34;
            }
            0x80112C34 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x00004E90), 0u32);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFDC);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80112C34 } else { 0x80112C4C };
                if p.cycles >= p.next_event { return; }
            }
            0x80112C4C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80112C54 => {
                p.cycles += 2;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80112C5C;
            }
            0x80112C5C => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00004E90));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x80112C88 } else { 0x80112C74 };
            }
            0x80112C74 => {
                p.cycles += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 20 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000024);
                p.pc = if b_taken { 0x80112C5C } else { 0x80112C84 };
                if p.cycles >= p.next_event { return; }
            }
            0x80112C84 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80112C88;
            }
            0x80112C88 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80112C90 => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.r[19] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.r[2] = if (p.r[19] as i32) < 3 { 1 } else { 0 };
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = if b_taken { 0x80112D40 } else { 0x80112CC0 };
                if b_taken { return; }
            }
            0x80112CC0 => {
                p.cycles += 2;
                p.r[31] = 0x80112CC8;
                p.pc = 0x800D1C18;
                return;
            }
            0x80112CC8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x80112CE0 } else { 0x80112CD0 };
            }
            0x80112CD0 => {
                p.cycles += 2;
                p.r[31] = 0x80112CD8;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800D3550;
                return;
            }
            0x80112CD8 => {
                p.cycles += 2;
                p.r[2] = if (p.r[19] as i32) < 7 { 1 } else { 0 };
                p.pc = 0x80112CEC;
                return;
            }
            0x80112CE0 => {
                p.cycles += 2;
                p.r[31] = 0x80112CE8;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x80112CE8 => {
                p.cycles += 1;
                p.r[2] = if (p.r[19] as i32) < 7 { 1 } else { 0 };
                p.pc = 0x80112CEC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80112cec(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80112CEC => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80112D18 } else { 0x80112CF4 };
            }
            0x80112CF4 => {
                p.cycles += 2;
                p.r[31] = 0x80112CFC;
                p.pc = 0x800D3590;
                return;
            }
            0x80112CFC => {
                p.cycles += 2;
                p.r[31] = 0x80112D04;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x80112D04 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x6;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x80112D38;
            }
            0x80112D18 => {
                p.cycles += 2;
                p.r[31] = 0x80112D20;
                p.pc = 0x800D3590;
                return;
            }
            0x80112D20 => {
                p.cycles += 2;
                p.r[31] = 0x80112D28;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x80112D28 => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0x6;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x4B;
                p.pc = 0x80112D38;
            }
            0x80112D38 => {
                p.cycles += 2;
                p.r[31] = 0x80112D40;
                p.pc = 0x800D3334;
                return;
            }
            0x80112D40 => {
                p.cycles += 2;
                let b_taken = (p.r[19] as i32) <= 0;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80112E30 } else { 0x80112D48 };
                if b_taken { return; }
            }
            0x80112D48 => {
                p.cycles += 4;
                p.r[21] = 0x80180000;
                p.r[21] = p.r[21].wrapping_add(0x00006D64);
                p.r[20] = 0x80180000;
                p.r[20] = p.r[20].wrapping_add(0x00006D84);
                p.pc = 0x80112D58;
            }
            0x80112D58 => {
                p.cycles += 2;
                p.r[31] = 0x80112D60;
                p.pc = 0x80112C54;
                return;
            }
            0x80112D60 => {
                p.cycles += 3;
                p.r[3] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[3] as i32) < 0;
                p.r[2] = p.r[3] << 3;
                p.pc = if b_taken { 0x80112E30 } else { 0x80112D6C };
                if b_taken { return; }
            }
            0x80112D6C => {
                p.cycles += 19;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00004E74);
                p.r[16] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = 0u32 | 0x28;
                p.w8(p.r[16].wrapping_add(0x00000018), 0u32 as u8);
                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000004));
                                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000008));
                                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = 0x80112DB8;
                p.pc = 0x80138888;
                return;
            }
            0x80112DB8 => {
                p.cycles += 5;
                p.r[2] = p.r[2] & 0x3F;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[2]);
                p.r[31] = 0x80112DCC;
                p.pc = 0x80138888;
                return;
            }
            0x80112DCC => {
                p.cycles += 5;
                p.r[2] = p.r[2] & 0x3F;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[16].wrapping_add(0x00000010), p.r[2]);
                p.r[31] = 0x80112DE0;
                p.pc = 0x80138888;
                return;
            }
            0x80112DE0 => {
                p.cycles += 5;
                p.r[2] = p.r[2] & 0x1F;
                p.r[2] = p.r[2].wrapping_add(0x00000010);
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[31] = 0x80112DF4;
                p.pc = 0x80138888;
                return;
            }
            0x80112DF4 => {
                p.cycles += 3;
                p.r[3] = p.r[2] & 0x3;
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80112E10 } else { 0x80112E00 };
            }
            0x80112E00 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x80112E1C } else { 0x80112E08 };
                if b_taken { return; }
            }
            0x80112E08 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x80112E1C } else { 0x80112E10 };
                if b_taken { return; }
            }
            0x80112E10 => {
                p.cycles += 3;
                p.w32(p.r[16].wrapping_add(0x00000020), p.r[21]);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = 0x80112E24;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80112e1c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80112E1C => {
                p.cycles += 2;
                p.w32(p.r[16].wrapping_add(0x00000020), p.r[20]);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = 0x80112E24;
            }
            0x80112E24 => {
                p.cycles += 3;
                p.r[2] = if (p.r[17] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80112D58 } else { 0x80112E30 };
                if b_taken { return; }
            }
            0x80112E30 => {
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
            0x80112E58 => {
                p.cycles += 3;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0x00004E74);
                p.pc = 0x80112E64;
            }
            0x80112E64 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000001C));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x80112F54 } else { 0x80112E74 };
            }
            0x80112E74 => {
                p.cycles += 23;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[2]);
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
                p.pc = if b_taken { 0x80112F1C } else { 0x80112ED0 };
            }
            0x80112ED0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000014));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80112F1C } else { 0x80112EE0 };
            }
            0x80112EE0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000014));
                                p.r[2] = if (p.r[2] as i32) < -5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80112F00 } else { 0x80112EF4 };
            }
            0x80112EF4 => {
                p.cycles += 3;
                p.w32(p.r[4].wrapping_add(0x0000001C), 0u32);
                p.pc = 0x80112F1C;
            }
            0x80112F00 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000014));
                                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w32(p.r[4].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x80112F1C;
            }
            0x80112F1C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000001C));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x80112F54 } else { 0x80112F2C };
            }
            0x80112F2C => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000001C));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[4].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000001C));
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000018)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = p.r[2] & 0x3;
                p.w8(p.r[4].wrapping_add(0x00000018), p.r[2] as u8);
                p.pc = 0x80112F54;
            }
            0x80112F54 => {
                p.cycles += 4;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 20 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000024);
                p.pc = if b_taken { 0x80112E64 } else { 0x80112F64 };
                if p.cycles >= p.next_event { return; }
            }
            0x80112F64 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80112F6C => {
                p.cycles += 19;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF98);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[18]);
                p.r[10] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[29].wrapping_add(0x00000030);
                p.r[6] = p.r[29].wrapping_add(0x00000034);
                p.r[31] = 0x80112FB8;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[10]);
                p.pc = 0x80156614;
                return;
            }
            0x80112FB8 => {
                p.cycles += 2;
                p.r[31] = 0x80112FC0;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801555FC;
                return;
            }
            0x80112FC0 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80112FCC;
                p.r[22] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80155634;
                return;
            }
            0x80112FCC => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80112FD8;
                p.r[30] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80156694;
                return;
            }
            0x80112FD8 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80112FE4;
                p.r[21] = p.r[2].wrapping_add(0u32);
                p.pc = 0x801566B0;
                return;
            }
            0x80112FE4 => {
                p.cycles += 3;
                p.r[23] = p.r[2].wrapping_add(0u32);
                p.r[20] = 0u32.wrapping_add(0u32);
                p.r[19] = 0u32.wrapping_add(0u32);
                p.pc = 0x80112FF0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80112ff0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80112FF0 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00004E74);
                p.r[16] = p.r[19].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x80113308 } else { 0x8011300C };
                if b_taken { return; }
            }
            0x8011300C => {
                p.cycles += 19;
                p.r[7] = p.r8(p.r[16].wrapping_add(0x00000018)) as u32;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[21].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[21].wrapping_add(0x00000004));
                p.r[4] = p.r[23].wrapping_add(0u32);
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
                p.pc = 0x80153FE4;
                return;
            }
            0x80113058 => {
                p.cycles += 5;
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.r[2] = if (p.r[7] as i32) < -32 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[7] as i32) < 32001 { 1 } else { 0 };
                p.pc = if b_taken { 0x80113308 } else { 0x8011306C };
                if b_taken { return; }
            }
            0x8011306C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[7] as i32) < 8 { 1 } else { 0 };
                p.pc = if b_taken { 0x80113308 } else { 0x80113074 };
                if b_taken { return; }
            }
            0x80113074 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80113080 } else { 0x8011307C };
            }
            0x8011307C => {
                p.cycles += 1;
                p.r[7] = 0u32 | 0x8;
                p.pc = 0x80113080;
            }
            0x80113080 => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.op_mult(p.r[2], p.r[22]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[7]);
                let b_taken = p.r[7] != 0u32;
                p.pc = if b_taken { 0x801130A8 } else { 0x801130A4 };
            }
            0x801130A4 => {
                p.cycles += 1;
                p.on_break(0x801130A4);
                return;
            }
            0x801130A8 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[7] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x801130C0 } else { 0x801130B4 };
            }
            0x801130B4 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x801130C0 } else { 0x801130BC };
            }
            0x801130BC => {
                p.cycles += 1;
                p.on_break(0x801130BC);
                return;
            }
            0x801130C0 => {
                p.cycles += 10;
                p.r[6] = p.lo;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.op_mult(p.r[2], p.r[30]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[7]);
                let b_taken = p.r[7] != 0u32;
                p.pc = if b_taken { 0x801130EC } else { 0x801130E8 };
            }
            0x801130E8 => {
                p.cycles += 1;
                p.on_break(0x801130E8);
                return;
            }
            0x801130EC => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[7] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80113104 } else { 0x801130F8 };
            }
            0x801130F8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x80113104 } else { 0x80113100 };
            }
            0x80113100 => {
                p.cycles += 1;
                p.on_break(0x80113100);
                return;
            }
            0x80113104 => {
                p.cycles += 9;
                p.r[5] = p.lo;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[2] = p.r[22] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[22]);
                p.r[2] = p.r[2] << 1;
                p.op_div(p.r[2], p.r[7]);
                let b_taken = p.r[7] != 0u32;
                p.pc = if b_taken { 0x8011312C } else { 0x80113128 };
            }
            0x80113128 => {
                p.cycles += 1;
                p.on_break(0x80113128);
                return;
            }
            0x8011312C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[7] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80113144 } else { 0x80113138 };
                if b_taken { return; }
            }
            0x80113138 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x80113144 } else { 0x80113140 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80113140(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80113140 => {
                p.cycles += 1;
                p.on_break(0x80113140);
                return;
            }
            0x80113144 => {
                p.cycles += 7;
                p.r[8] = p.lo;
                p.r[7] = ((p.r[7] as i32) >> 3) as u32;
                p.r[6] = p.r[3].wrapping_add(p.r[6]);
                p.r[2] = p.r[6].wrapping_add(0x00000063);
                p.r[2] = if p.r[2] < 0x0000044B { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[9] = p.r[4].wrapping_add(p.r[5]);
                p.pc = if b_taken { 0x80113308 } else { 0x80113160 };
            }
            0x80113160 => {
                p.cycles += 4;
                p.r[2] = p.r[9].wrapping_add(0x00000063);
                p.r[2] = if p.r[2] < 0x0000044B { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80113308 } else { 0x80113170 };
            }
            0x80113170 => {
                p.cycles += 6;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[3] = p.r[5].wrapping_add(0x000000A0);
                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80113308 } else { 0x80113188 };
            }
            0x80113188 => {
                p.cycles += 48;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(0x000000A0);
                p.w32(p.r[17].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0u32 | 0x9;
                p.w8(p.r[5].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x2C;
                p.w8(p.r[5].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000007)) as u32;
                                p.r[2] = p.r[2] | 0x1;
                p.w8(p.r[5].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[4] = p.r[18] << 3;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.w8(p.r[5].wrapping_add(0x0000000C), p.r[2] as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[5].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000002)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[5].wrapping_add(0x00000014), p.r[3] as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[5].wrapping_add(0x00000015), p.r[2] as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.w8(p.r[5].wrapping_add(0x0000001C), p.r[2] as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                p.pc = 0x80113248;
            }
            0x80113248 => {
                p.cycles += 48;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000003)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[5].wrapping_add(0x0000001D), p.r[3] as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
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
                p.pc = 0x80144BA0;
                return;
            }
            0x80113308 => {
                p.cycles += 4;
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.r[2] = if (p.r[20] as i32) < 20 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[19] = p.r[19].wrapping_add(0x00000024);
                p.pc = if b_taken { 0x80112FF0 } else { 0x80113318 };
                if b_taken { return; }
            }
            0x80113318 => {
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
            0x8011334C => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000F48);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011335C => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[31] = 0x80113378;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = 0x800D1A20;
                return;
            }
            0x80113378 => {
                p.cycles += 7;
                p.r[19] = p.r[2].wrapping_add(0u32);
                p.r[5] = p.r32(p.r[19].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x0000000C));
                p.r[2] = p.r[5].wrapping_add(0x00000090);
                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801134A8 } else { 0x80113394 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80113394(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80113394 => {
                p.cycles += 48;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(0x00000060);
                p.w32(p.r[19].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0u32 | 0x5;
                p.w8(p.r[5].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x28;
                p.w8(p.r[5].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = 0u32 | 0xFF;
                p.w8(p.r[5].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[5].wrapping_add(0x00000005), 0u32 as u8);
                p.w8(p.r[5].wrapping_add(0x00000006), 0u32 as u8);
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000007)) as u32;
                p.r[3] = 0u32 | 0x140;
                p.r[2] = p.r[2] | 0x2;
                p.w8(p.r[5].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = 0u32 | 0xF0;
                p.w16(p.r[5].wrapping_add(0x00000008), 0u32 as u16);
                p.w16(p.r[5].wrapping_add(0x0000000A), 0u32 as u16);
                p.w16(p.r[5].wrapping_add(0x0000000C), p.r[3] as u16);
                p.w16(p.r[5].wrapping_add(0x0000000E), 0u32 as u16);
                p.w16(p.r[5].wrapping_add(0x00000010), 0u32 as u16);
                p.w16(p.r[5].wrapping_add(0x00000012), p.r[2] as u16);
                p.w16(p.r[5].wrapping_add(0x00000014), p.r[3] as u16);
                p.w16(p.r[5].wrapping_add(0x00000016), p.r[2] as u16);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000000));
                                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[17] = 0x00FF0000;
                p.r[17] = p.r[17] | 0xFFFF;
                p.r[18] = 0xFF000000;
                p.r[2] = p.r[2] & p.r[18];
                p.r[3] = p.r[3] & p.r[17];
                p.r[2] = p.r[2] | p.r[3];
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[2]);
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000000));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[3] = p.r[5] & p.r[17];
                p.r[2] = p.r[2] & p.r[18];
                p.r[2] = p.r[2] | p.r[3];
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[2]);
                p.r[16] = p.r32(p.r[19].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000008));
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80113454;
            }
            0x80113454 => {
                p.cycles += 5;
                p.r[2] = p.r[2].wrapping_add(0x00000030);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.w32(p.r[19].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = 0x80113468;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x8014215C;
                return;
            }
            0x80113468 => {
                p.cycles += 16;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000000));
                                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.r[2] = p.r[2] & p.r[18];
                p.r[3] = p.r[3] & p.r[17];
                p.r[2] = p.r[2] | p.r[3];
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000000));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[16] = p.r[16] & p.r[17];
                p.r[2] = p.r[2] & p.r[18];
                p.r[2] = p.r[2] | p.r[16];
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x801134A8;
            }
            0x801134A8 => {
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
            0x801134C8 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00005144);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801134D8 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[28].wrapping_add(0x00000190), p.r[5]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000194), p.r[6]);
                p.r[31] = 0x801134F0;
                p.r[5] = p.r[7].wrapping_add(0u32);
                p.pc = 0x80113724;
                return;
            }
            0x801134F0 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80113500 => {
                p.cycles += 4;
                p.r[4] = p.r[4] & 0xFF;
                p.r[2] = 0u32 | 0x2E;
                let b_taken = p.r[4] != p.r[2];
                p.r[2] = 0u32 | 0x21;
                p.pc = if b_taken { 0x80113518 } else { 0x80113510 };
            }
            0x80113510 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x3B;
                p.pc = 0x80113554;
            }
            0x80113518 => {
                p.cycles += 2;
                let b_taken = p.r[4] != p.r[2];
                p.r[2] = 0u32 | 0x2C;
                p.pc = if b_taken { 0x80113528 } else { 0x80113520 };
            }
            0x80113520 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x5C;
                p.pc = 0x80113554;
            }
            0x80113528 => {
                p.cycles += 2;
                let b_taken = p.r[4] != p.r[2];
                p.r[2] = 0u32 | 0x27;
                p.pc = if b_taken { 0x80113538 } else { 0x80113530 };
            }
            0x80113530 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x5E;
                p.pc = 0x80113554;
            }
            0x80113538 => {
                p.cycles += 2;
                let b_taken = p.r[4] != p.r[2];
                p.r[3] = 0u32 | 0x2A;
                p.pc = if b_taken { 0x80113548 } else { 0x80113540 };
            }
            0x80113540 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x60;
                p.pc = 0x80113554;
            }
            0x80113548 => {
                p.cycles += 2;
                let b_taken = p.r[4] == p.r[3];
                p.r[2] = 0u32 | 0x7B;
                p.pc = if b_taken { 0x80113554 } else { 0x80113550 };
            }
            0x80113550 => {
                p.cycles += 1;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.pc = 0x80113554;
            }
            0x80113554 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8011355C => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[4] = p.r8(p.r[18].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[4] == 0u32;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80113690 } else { 0x80113590 };
                if b_taken { return; }
            }
            0x80113590 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x000072E0);
                p.r[3] = p.r[3] << 2;
                p.r[20] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x000072C4);
                p.r[19] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[4] & 0xFF;
                p.pc = 0x801135B0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

