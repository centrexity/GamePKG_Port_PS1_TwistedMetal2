// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8010B380 {
        if v_pc >= 0x8010A994 && v_pc <= 0x8010AAD8 { f_8010a994(p); return; }
        if v_pc >= 0x8010AAF4 && v_pc <= 0x8010ABE8 { f_8010aaf4(p); return; }
        if v_pc >= 0x8010ABF0 && v_pc <= 0x8010ACC8 { f_8010abf0(p); return; }
        if v_pc >= 0x8010ACE0 && v_pc <= 0x8010ADB4 { f_8010ace0(p); return; }
        if v_pc >= 0x8010ADBC && v_pc <= 0x8010AF3C { f_8010adbc(p); return; }
        if v_pc >= 0x8010AF44 && v_pc <= 0x8010B0A4 { f_8010af44(p); return; }
        if v_pc >= 0x8010B0BC && v_pc <= 0x8010B1E0 { f_8010b0bc(p); return; }
        if v_pc >= 0x8010B208 && v_pc <= 0x8010B32C { f_8010b208(p); return; }
    } else {
        if v_pc >= 0x8010B380 && v_pc <= 0x8010B488 { f_8010b380(p); return; }
        if v_pc >= 0x8010B490 && v_pc <= 0x8010B5A4 { f_8010b490(p); return; }
        if v_pc >= 0x8010B5AC && v_pc <= 0x8010B6AC { f_8010b5ac(p); return; }
        if v_pc >= 0x8010B6B4 && v_pc <= 0x8010B7B8 { f_8010b6b4(p); return; }
        if v_pc >= 0x8010B7C0 && v_pc <= 0x8010B8D0 { f_8010b7c0(p); return; }
        if v_pc >= 0x8010B8E8 && v_pc <= 0x8010B9DC { f_8010b8e8(p); return; }
        if v_pc >= 0x8010B9EC && v_pc <= 0x8010BB08 { f_8010b9ec(p); return; }
        if v_pc >= 0x8010BB14 && v_pc <= 0x8010BC00 { f_8010bb14(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_8010a994(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010A994 => {
                p.cycles += 1;
                p.r[2] = p.r[20] & 0x2;
                p.pc = 0x8010A998;
            }
            0x8010A998 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[30] & 0xFF;
                p.pc = if b_taken { 0x8010AB34 } else { 0x8010A9A0 };
                if b_taken { return; }
            }
            0x8010A9A0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[17] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8010AB38 } else { 0x8010A9A8 };
                if b_taken { return; }
            }
            0x8010A9A8 => {
                p.cycles += 9;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[23]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00004790));
                                p.r[5] = p.r32(p.r[2].wrapping_add(0x00000118));
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[6] = 0u32 | 0x14;
                p.r[31] = 0x8010A9CC;
                p.r[7] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D6FD8;
                return;
            }
            0x8010A9CC => {
                p.cycles += 3;
                p.r[16] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[16] as i32) <= 0;
                p.r[2] = p.r[29].wrapping_add(0x00000028);
                p.pc = if b_taken { 0x8010AB34 } else { 0x8010A9D8 };
                if b_taken { return; }
            }
            0x8010A9D8 => {
                p.cycles += 12;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[23]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00004790));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000118));
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[30] = 0u32 | 0x1;
                p.r[31] = 0x8010AA08;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x800DC65C;
                return;
            }
            0x8010AA08 => {
                p.cycles += 4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[29].wrapping_add(0x00000038);
                p.r[31] = 0x8010AA18;
                p.r[6] = p.r[29].wrapping_add(0x0000003C);
                p.pc = 0x8011D2C8;
                return;
            }
            0x8010AA18 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[17] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8010AB38 } else { 0x8010AA24 };
                if b_taken { return; }
            }
            0x8010AA24 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000038)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010AA58 } else { 0x8010AA34 };
            }
            0x8010AA34 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[31] = 0x8010AA40;
                p.pc = 0x8011CEE8;
                return;
            }
            0x8010AA40 => {
                p.cycles += 6;
                p.r[16] = p.r[2].wrapping_add(0x000006DC);
                p.r[6] = p.r[2].wrapping_add(0x0000014C);
                p.r[3] = p.r[2].wrapping_add(0x0000009C);
                p.r[17] = p.r[2].wrapping_add(0x000007C8);
                p.r[4] = p.r[2].wrapping_add(0x000000D0);
                p.pc = 0x8010AA78;
            }
            0x8010AA58 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[31] = 0x8010AA64;
                p.pc = 0x8011D0EC;
                return;
            }
            0x8010AA64 => {
                p.cycles += 5;
                p.r[16] = p.r[2].wrapping_add(0x0000071C);
                p.r[6] = p.r[2].wrapping_add(0x000004FC);
                p.r[3] = p.r[2].wrapping_add(0x0000006C);
                p.r[17] = p.r[2].wrapping_add(0x00000808);
                p.r[4] = p.r[2].wrapping_add(0x00000044);
                p.pc = 0x8010AA78;
            }
            0x8010AA78 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[3].wrapping_add(0x0000001A)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010AB34 } else { 0x8010AA88 };
                if b_taken { return; }
            }
            0x8010AA88 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[3].wrapping_add(0x0000000E)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010AB34 } else { 0x8010AA98 };
                if b_taken { return; }
            }
            0x8010AA98 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000021)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010AB34 } else { 0x8010AAA8 };
                if b_taken { return; }
            }
            0x8010AAA8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000023)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010AB34 } else { 0x8010AAB8 };
                if b_taken { return; }
            }
            0x8010AAB8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000003)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010AAF4 } else { 0x8010AAC8 };
                if b_taken { return; }
            }
            0x8010AAC8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000003)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010AB34 } else { 0x8010AAD8 };
                if b_taken { return; }
            }
            0x8010AAD8 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000032)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010AB34 } else { 0x8010AAF4 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010aaf4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010AAF4 => {
                p.cycles += 8;
                p.r[16] = p.r[16].wrapping_add(0x00000020);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x1;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[3].wrapping_add(0x0000001A), p.r[2] as u8);
                p.w16(p.r[6].wrapping_add(0x00000022), 0u32 as u16);
                p.r[31] = 0x8010AB14;
                p.pc = 0x80111D84;
                return;
            }
            0x8010AB14 => {
                p.cycles += 5;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.w32(p.r[17].wrapping_add(0x00000044), p.r[2]);
                p.r[31] = 0x8010AB28;
                p.pc = 0x80112100;
                return;
            }
            0x8010AB28 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8010AB34;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011160C;
                return;
            }
            0x8010AB34 => {
                p.cycles += 1;
                p.r[17] = 0u32 | 0x1;
                p.pc = 0x8010AB38;
            }
            0x8010AB38 => {
                p.cycles += 2;
                p.r[31] = 0x8010AB40;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D667C;
                return;
            }
            0x8010AB40 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[18] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x8010AB5C } else { 0x8010AB58 };
            }
            0x8010AB58 => {
                p.cycles += 1;
                p.r[18] = 0u32.wrapping_sub(p.r[18]);
                p.pc = 0x8010AB5C;
            }
            0x8010AB5C => {
                p.cycles += 2;
                p.r[31] = 0x8010AB64;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D667C;
                return;
            }
            0x8010AB64 => {
                p.cycles += 6;
                p.r[16] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                                p.r[16] = p.r[16].wrapping_sub(p.r[2]);
                let b_taken = (p.r[16] as i32) >= 0;
                p.pc = if b_taken { 0x8010AB80 } else { 0x8010AB7C };
            }
            0x8010AB7C => {
                p.cycles += 1;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                p.pc = 0x8010AB80;
            }
            0x8010AB80 => {
                p.cycles += 2;
                p.r[31] = 0x8010AB88;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D667C;
                return;
            }
            0x8010AB88 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000010));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010ABA4 } else { 0x8010ABA0 };
            }
            0x8010ABA0 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010ABA4;
            }
            0x8010ABA4 => {
                p.cycles += 3;
                p.r[16] = if (p.r[16] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[16] == 0u32;
                p.pc = if b_taken { 0x8010ABE8 } else { 0x8010ABB0 };
            }
            0x8010ABB0 => {
                p.cycles += 2;
                p.r[31] = 0x8010ABB8;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D667C;
                return;
            }
            0x8010ABB8 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000010));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010ABD4 } else { 0x8010ABD0 };
            }
            0x8010ABD0 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010ABD4;
            }
            0x8010ABD4 => {
                p.cycles += 3;
                p.r[3] = if (p.r[18] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x8010ACC0 } else { 0x8010ABE0 };
                if b_taken { return; }
            }
            0x8010ABE0 => {
                p.cycles += 2;
                p.pc = 0x8010AC18;
                return;
            }
            0x8010ABE8 => {
                p.cycles += 2;
                p.r[31] = 0x8010ABF0;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D667C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010abf0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010ABF0 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010AC0C } else { 0x8010AC08 };
            }
            0x8010AC08 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010AC0C;
            }
            0x8010AC0C => {
                p.cycles += 3;
                p.r[3] = if (p.r[18] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x8010ACC0 } else { 0x8010AC18 };
            }
            0x8010AC18 => {
                p.cycles += 2;
                p.r[31] = 0x8010AC20;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D667C;
                return;
            }
            0x8010AC20 => {
                p.cycles += 6;
                p.r[16] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                                p.r[16] = p.r[16].wrapping_sub(p.r[2]);
                let b_taken = (p.r[16] as i32) >= 0;
                p.pc = if b_taken { 0x8010AC3C } else { 0x8010AC38 };
            }
            0x8010AC38 => {
                p.cycles += 1;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                p.pc = 0x8010AC3C;
            }
            0x8010AC3C => {
                p.cycles += 2;
                p.r[31] = 0x8010AC44;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D667C;
                return;
            }
            0x8010AC44 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000010));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010AC60 } else { 0x8010AC5C };
            }
            0x8010AC5C => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010AC60;
            }
            0x8010AC60 => {
                p.cycles += 3;
                p.r[16] = if (p.r[16] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[16] == 0u32;
                p.pc = if b_taken { 0x8010AC84 } else { 0x8010AC6C };
            }
            0x8010AC6C => {
                p.cycles += 2;
                p.r[31] = 0x8010AC74;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D667C;
                return;
            }
            0x8010AC74 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000010));
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.pc = 0x8010AC9C;
            }
            0x8010AC84 => {
                p.cycles += 2;
                p.r[31] = 0x8010AC8C;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D667C;
                return;
            }
            0x8010AC8C => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.pc = 0x8010AC9C;
            }
            0x8010AC9C => {
                p.cycles += 2;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010ACA8 } else { 0x8010ACA4 };
            }
            0x8010ACA4 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010ACA8;
            }
            0x8010ACA8 => {
                p.cycles += 4;
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[3] = if (p.r[3] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x8010ACF4 } else { 0x8010ACB8 };
                if b_taken { return; }
            }
            0x8010ACB8 => {
                p.cycles += 2;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = 0x8010AD78;
                return;
            }
            0x8010ACC0 => {
                p.cycles += 2;
                p.r[31] = 0x8010ACC8;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D667C;
                return;
            }
            0x8010ACC8 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010ACE4 } else { 0x8010ACE0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010ace0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010ACE0 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010ACE4;
            }
            0x8010ACE4 => {
                p.cycles += 4;
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[3] = if (p.r[3] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x8010AD74 } else { 0x8010ACF4 };
            }
            0x8010ACF4 => {
                p.cycles += 2;
                p.r[31] = 0x8010ACFC;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D667C;
                return;
            }
            0x8010ACFC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010AD74 } else { 0x8010AD0C };
            }
            0x8010AD0C => {
                p.cycles += 2;
                p.r[31] = 0x8010AD14;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D667C;
                return;
            }
            0x8010AD14 => {
                p.cycles += 4;
                p.r[3] = 0u32 | 0x1;
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[3]);
                p.r[31] = 0x8010AD24;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D667C;
                return;
            }
            0x8010AD24 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0x00000008);
                p.r[31] = 0x8010AD30;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111E54;
                return;
            }
            0x8010AD30 => {
                p.cycles += 2;
                p.r[31] = 0x8010AD38;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D667C;
                return;
            }
            0x8010AD38 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0x00000008);
                p.r[31] = 0x8010AD44;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801116E0;
                return;
            }
            0x8010AD44 => {
                p.cycles += 2;
                p.r[31] = 0x8010AD4C;
                p.pc = 0x80129AF8;
                return;
            }
            0x8010AD4C => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x3;
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = 0u32 | 0x13EC;
                p.pc = if b_taken { 0x8010AD64 } else { 0x8010AD58 };
            }
            0x8010AD58 => {
                p.cycles += 3;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8010AD6C;
            }
            0x8010AD64 => {
                p.cycles += 2;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x2;
                p.pc = 0x8010AD6C;
            }
            0x8010AD6C => {
                p.cycles += 2;
                p.r[31] = 0x8010AD74;
                p.pc = 0x8014868C;
                return;
            }
            0x8010AD74 => {
                p.cycles += 1;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = 0x8010AD78;
            }
            0x8010AD78 => {
                p.cycles += 3;
                p.r[2] = if (p.r[17] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[21] & 0xFF;
                p.pc = if b_taken { 0x8010AB38 } else { 0x8010AD84 };
                if b_taken { return; }
            }
            0x8010AD84 => {
                p.cycles += 4;
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.r[2] = if (p.r[20] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010A8E8 } else { 0x8010AD94 };
                if b_taken { return; }
            }
            0x8010AD94 => {
                p.cycles += 6;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[19] = p.r[19].wrapping_add(0x00000020);
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[2] = if (p.r[8] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[8]);
                p.pc = if b_taken { 0x8010A7D8 } else { 0x8010ADAC };
                if b_taken { return; }
            }
            0x8010ADAC => {
                p.cycles += 2;
                let b_taken = p.r[22] != 0u32;
                p.pc = if b_taken { 0x8010ADD0 } else { 0x8010ADB4 };
                if b_taken { return; }
            }
            0x8010ADB4 => {
                p.cycles += 2;
                p.r[31] = 0x8010ADBC;
                p.r[4] = 0u32 | 0x2F;
                p.pc = 0x800D3638;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010adbc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010ADBC => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010ADD0 } else { 0x8010ADC8 };
            }
            0x8010ADC8 => {
                p.cycles += 2;
                p.r[31] = 0x8010ADD0;
                p.r[4] = 0u32 | 0x2F;
                p.pc = 0x800D3464;
                return;
            }
            0x8010ADD0 => {
                p.cycles += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000007C));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000074));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000070));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000006C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[29] = p.r[29].wrapping_add(0x00000080);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8010AE04 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x310;
                p.pc = 0x8010AE08;
            }
            0x8010AE08 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00003F7E), 0u32 as u16);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFF0);
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8010AE08 } else { 0x8010AE20 };
                if p.cycles >= p.next_event { return; }
            }
            0x8010AE20 => {
                p.cycles += 4;
                p.w32(p.r[28].wrapping_add(0x00000118), 0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x0000429C);
                p.pc = 0x8010AE30;
            }
            0x8010AE30 => {
                p.cycles += 5;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[5]);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8010AE30 } else { 0x8010AE44 };
                if p.cycles >= p.next_event { return; }
            }
            0x8010AE44 => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0x1;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x000042A8), p.r[2]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8010AE58 => {
                p.cycles += 3;
                p.r[2] = if (p.r[6] as i32) < 51 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[6] = p.r[6] << 4;
                p.pc = if b_taken { 0x8010AEC8 } else { 0x8010AE64 };
            }
            0x8010AE64 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00003F7E)) as i16 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8010AEC8 } else { 0x8010AE7C };
            }
            0x8010AE7C => {
                p.cycles += 19;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.w16(p.r[1].wrapping_add(0x00003F7E), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00003F80);
                p.r[3] = p.r[6].wrapping_add(p.r[3]);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.w32(p.r[3].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000118));
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x00000118), p.r[2]);
                p.w32(p.r[3].wrapping_add(0x00000008), p.r[4]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.w16(p.r[1].wrapping_add(0x00003F7C), p.r[5] as u16);
                p.pc = 0x8010AEC8;
            }
            0x8010AEC8 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8010AED0 => {
                p.cycles += 8;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000016C));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000114));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = if b_taken { 0x8010AF00 } else { 0x8010AEF0 };
            }
            0x8010AEF0 => {
                p.cycles += 4;
                p.r[2] = p.r[3].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x0000016C), p.r[2]);
                p.pc = 0x8010AFB0;
                return;
            }
            0x8010AF00 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000118));
                p.w32(p.r[28].wrapping_add(0x0000016C), 0u32);
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x8010AFB0 } else { 0x8010AF10 };
                if b_taken { return; }
            }
            0x8010AF10 => {
                p.cycles += 2;
                p.r[31] = 0x8010AF18;
                p.pc = 0x80138888;
                return;
            }
            0x8010AF18 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000118));
                                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x8010AF30 } else { 0x8010AF2C };
            }
            0x8010AF2C => {
                p.cycles += 1;
                p.on_break(0x8010AF2C);
                return;
            }
            0x8010AF30 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8010AF48 } else { 0x8010AF3C };
                if b_taken { return; }
            }
            0x8010AF3C => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x8010AF48 } else { 0x8010AF44 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010af44(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010AF44 => {
                p.cycles += 1;
                p.on_break(0x8010AF44);
                return;
            }
            0x8010AF48 => {
                p.cycles += 11;
                p.r[17] = p.hi;
                                p.r[16] = p.r[17] << 4;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00003F7C)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFE5F);
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010AF88 } else { 0x8010AF74 };
            }
            0x8010AF74 => {
                p.cycles += 2;
                p.r[31] = 0x8010AF7C;
                p.pc = 0x80138888;
                return;
            }
            0x8010AF7C => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 16384 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010AFB0 } else { 0x8010AF88 };
            }
            0x8010AF88 => {
                p.cycles += 10;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = (p.r16(p.r[1].wrapping_add(0x00003F7C)) as i16 as i32) as u32;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x1;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00003F7E), p.r[2] as u16);
                p.r[31] = 0x8010AFB0;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x8012493C;
                return;
            }
            0x8010AFB0 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8010AFC8 => {
                p.cycles += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.r[22] = p.r[7].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.r[2] = if (p.r[19] as i32) < 441 { 1 } else { 0 };
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.pc = if b_taken { 0x8010B010 } else { 0x8010B008 };
            }
            0x8010B008 => {
                p.cycles += 2;
                p.r[21] = 0u32 | 0x1;
                p.r[19] = p.r[19].wrapping_add(0xFFFFFFD8);
                p.pc = 0x8010B010;
            }
            0x8010B010 => {
                p.cycles += 3;
                p.r[2] = p.r[18] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[17] = p.r[16].wrapping_add(0x000007C8);
                p.pc = if b_taken { 0x8010B028 } else { 0x8010B01C };
            }
            0x8010B01C => {
                p.cycles += 3;
                p.r[20] = p.r[16].wrapping_add(0x000006DC);
                p.r[5] = p.r[16].wrapping_add(0x0000014C);
                p.pc = 0x8010B034;
            }
            0x8010B028 => {
                p.cycles += 3;
                p.r[17] = p.r[16].wrapping_add(0x00000808);
                p.r[20] = p.r[16].wrapping_add(0x0000071C);
                p.r[5] = p.r[16].wrapping_add(0x000004FC);
                p.pc = 0x8010B034;
            }
            0x8010B034 => {
                p.cycles += 9;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000024)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000022)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) > 0;
                p.r[4] = p.r[19].wrapping_add(0xFFFFFE6F);
                p.pc = if b_taken { 0x8010B080 } else { 0x8010B058 };
            }
            0x8010B058 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x1AE;
                let b_taken = p.r[19] == p.r[2];
                p.r[2] = p.r[19].wrapping_add(0xFFFFFE5F);
                p.pc = if b_taken { 0x8010B080 } else { 0x8010B064 };
            }
            0x8010B064 => {
                p.cycles += 3;
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if p.r[4] < 0x0000001E { 1 } else { 0 };
                p.pc = if b_taken { 0x8010B084 } else { 0x8010B070 };
            }
            0x8010B070 => {
                p.cycles += 3;
                p.r[2] = p.r[18] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x24;
                p.pc = if b_taken { 0x8010B558 } else { 0x8010B07C };
                if b_taken { return; }
            }
            0x8010B07C => {
                p.cycles += 1;
                p.r[4] = p.r[19].wrapping_add(0xFFFFFE6F);
                p.pc = 0x8010B080;
            }
            0x8010B080 => {
                p.cycles += 1;
                p.r[2] = if p.r[4] < 0x0000001E { 1 } else { 0 };
                p.pc = 0x8010B084;
            }
            0x8010B084 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 2;
                p.pc = if b_taken { 0x8010B45C } else { 0x8010B08C };
                if b_taken { return; }
            }
            0x8010B08C => {
                p.cycles += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFF154));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x8010B0A4 => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x000042A0));
                                p.r[2] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010B0C0 } else { 0x8010B0BC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010b0bc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010B0BC => {
                p.cycles += 1;
                p.r[4] = p.r[3].wrapping_add(0u32);
                p.pc = 0x8010B0C0;
            }
            0x8010B0C0 => {
                p.cycles += 10;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[17].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000D)) as u32;
                p.r[3] = 0u32 | 0x8;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[18] & 0xFF;
                p.pc = if b_taken { 0x8010B0F4 } else { 0x8010B0E8 };
            }
            0x8010B0E8 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[17].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = p.r[18] & 0xFF;
                p.pc = 0x8010B0F4;
            }
            0x8010B0F4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0xD;
                p.pc = if b_taken { 0x8010B468 } else { 0x8010B0FC };
                if b_taken { return; }
            }
            0x8010B0FC => {
                p.cycles += 2;
                p.pc = 0x8010B454;
                return;
            }
            0x8010B104 => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x000042A4));
                                p.r[2] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010B120 } else { 0x8010B11C };
            }
            0x8010B11C => {
                p.cycles += 1;
                p.r[4] = p.r[3].wrapping_add(0u32);
                p.pc = 0x8010B120;
            }
            0x8010B120 => {
                p.cycles += 10;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000012)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[17].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000D)) as u32;
                p.r[3] = 0u32 | 0x8;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[18] & 0xFF;
                p.pc = if b_taken { 0x8010B154 } else { 0x8010B148 };
            }
            0x8010B148 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x2;
                p.w8(p.r[17].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = p.r[18] & 0xFF;
                p.pc = 0x8010B154;
            }
            0x8010B154 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0xE;
                p.pc = if b_taken { 0x8010B468 } else { 0x8010B15C };
                if b_taken { return; }
            }
            0x8010B15C => {
                p.cycles += 2;
                p.pc = 0x8010B454;
                return;
            }
            0x8010B164 => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x000042AC));
                                p.r[2] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010B180 } else { 0x8010B17C };
            }
            0x8010B17C => {
                p.cycles += 1;
                p.r[4] = p.r[3].wrapping_add(0u32);
                p.pc = 0x8010B180;
            }
            0x8010B180 => {
                p.cycles += 10;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000016)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[17].wrapping_add(0x00000016), p.r[2] as u16);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000D)) as u32;
                p.r[3] = 0u32 | 0x8;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[18] & 0xFF;
                p.pc = if b_taken { 0x8010B1B4 } else { 0x8010B1A8 };
            }
            0x8010B1A8 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x4;
                p.w8(p.r[17].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = p.r[18] & 0xFF;
                p.pc = 0x8010B1B4;
            }
            0x8010B1B4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0xF;
                p.pc = if b_taken { 0x8010B468 } else { 0x8010B1BC };
                if b_taken { return; }
            }
            0x8010B1BC => {
                p.cycles += 2;
                p.pc = 0x8010B454;
                return;
            }
            0x8010B1C4 => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x000042A8));
                                p.r[2] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010B1E0 } else { 0x8010B1DC };
            }
            0x8010B1DC => {
                p.cycles += 1;
                p.r[4] = p.r[3].wrapping_add(0u32);
                p.pc = 0x8010B1E0;
            }
            0x8010B1E0 => {
                p.cycles += 10;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000014)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[17].wrapping_add(0x00000014), p.r[2] as u16);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000D)) as u32;
                p.r[3] = 0u32 | 0x8;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[18] & 0xFF;
                p.pc = if b_taken { 0x8010B214 } else { 0x8010B208 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010b208(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010B208 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x3;
                p.w8(p.r[17].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = p.r[18] & 0xFF;
                p.pc = 0x8010B214;
            }
            0x8010B214 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x10;
                p.pc = if b_taken { 0x8010B468 } else { 0x8010B21C };
                if b_taken { return; }
            }
            0x8010B21C => {
                p.cycles += 2;
                p.pc = 0x8010B454;
                return;
            }
            0x8010B224 => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x000042B0));
                                p.r[2] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010B240 } else { 0x8010B23C };
            }
            0x8010B23C => {
                p.cycles += 1;
                p.r[4] = p.r[3].wrapping_add(0u32);
                p.pc = 0x8010B240;
            }
            0x8010B240 => {
                p.cycles += 10;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000018)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[17].wrapping_add(0x00000018), p.r[2] as u16);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000D)) as u32;
                p.r[3] = 0u32 | 0x8;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[18] & 0xFF;
                p.pc = if b_taken { 0x8010B274 } else { 0x8010B268 };
            }
            0x8010B268 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x5;
                p.w8(p.r[17].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = p.r[18] & 0xFF;
                p.pc = 0x8010B274;
            }
            0x8010B274 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x11;
                p.pc = if b_taken { 0x8010B468 } else { 0x8010B27C };
                if b_taken { return; }
            }
            0x8010B27C => {
                p.cycles += 2;
                p.pc = 0x8010B454;
                return;
            }
            0x8010B284 => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x000042B4));
                                p.r[2] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010B2A0 } else { 0x8010B29C };
            }
            0x8010B29C => {
                p.cycles += 1;
                p.r[4] = p.r[3].wrapping_add(0u32);
                p.pc = 0x8010B2A0;
            }
            0x8010B2A0 => {
                p.cycles += 10;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000001A)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[17].wrapping_add(0x0000001A), p.r[2] as u16);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000D)) as u32;
                p.r[3] = 0u32 | 0x8;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[18] & 0xFF;
                p.pc = if b_taken { 0x8010B2D4 } else { 0x8010B2C8 };
            }
            0x8010B2C8 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x6;
                p.w8(p.r[17].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = p.r[18] & 0xFF;
                p.pc = 0x8010B2D4;
            }
            0x8010B2D4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x12;
                p.pc = if b_taken { 0x8010B468 } else { 0x8010B2DC };
                if b_taken { return; }
            }
            0x8010B2DC => {
                p.cycles += 2;
                p.pc = 0x8010B454;
                return;
            }
            0x8010B2E4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x000000A4));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = p.r[18] & 0xFF;
                p.pc = if b_taken { 0x8010B460 } else { 0x8010B2F4 };
                if b_taken { return; }
            }
            0x8010B2F4 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x0000003A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[5].wrapping_add(0x000000A4), p.r[2]);
                p.r[2] = p.r[18] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x13;
                p.pc = if b_taken { 0x8010B468 } else { 0x8010B314 };
                if b_taken { return; }
            }
            0x8010B314 => {
                p.cycles += 2;
                p.pc = 0x8010B454;
                return;
            }
            0x8010B31C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x000000A4));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = p.r[18] & 0xFF;
                p.pc = if b_taken { 0x8010B460 } else { 0x8010B32C };
                if b_taken { return; }
            }
            0x8010B32C => {
                p.cycles += 21;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x0000003A)) as u32;
                p.r[4] = 0x55550000;
                p.r[4] = p.r[4] | 0x5556;
                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x000000A4));
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_sub(p.r[2]);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[5].wrapping_add(0x000000A4), p.r[3]);
                p.r[2] = p.r16(p.r[5].wrapping_add(0x0000003A)) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x000000A4));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x8010B38C } else { 0x8010B380 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010b380(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010B380 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x000000A4));
                p.pc = 0x8010B39C;
            }
            0x8010B38C => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x0000003A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x8010B39C;
            }
            0x8010B39C => {
                p.cycles += 4;
                p.w32(p.r[5].wrapping_add(0x000000A4), p.r[2]);
                p.r[2] = p.r[18] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x13;
                p.pc = if b_taken { 0x8010B468 } else { 0x8010B3AC };
            }
            0x8010B3AC => {
                p.cycles += 2;
                p.pc = 0x8010B454;
            }
            0x8010B3B4 => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x000042B8));
                                p.r[2] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010B3D0 } else { 0x8010B3CC };
            }
            0x8010B3CC => {
                p.cycles += 1;
                p.r[4] = p.r[3].wrapping_add(0u32);
                p.pc = 0x8010B3D0;
            }
            0x8010B3D0 => {
                p.cycles += 10;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000001C)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[17].wrapping_add(0x0000001C), p.r[2] as u16);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000D)) as u32;
                p.r[3] = 0u32 | 0x8;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[18] & 0xFF;
                p.pc = if b_taken { 0x8010B404 } else { 0x8010B3F8 };
            }
            0x8010B3F8 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x7;
                p.w8(p.r[17].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = p.r[18] & 0xFF;
                p.pc = 0x8010B404;
            }
            0x8010B404 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x14;
                p.pc = if b_taken { 0x8010B468 } else { 0x8010B40C };
            }
            0x8010B40C => {
                p.cycles += 2;
                p.pc = 0x8010B454;
            }
            0x8010B414 => {
                p.cycles += 11;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000032)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000064);
                p.w16(p.r[17].wrapping_add(0x00000032), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000032)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 1000 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[18] & 0xFF;
                p.pc = if b_taken { 0x8010B44C } else { 0x8010B440 };
            }
            0x8010B440 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x3E7;
                p.w16(p.r[17].wrapping_add(0x00000032), p.r[2] as u16);
                p.r[2] = p.r[18] & 0xFF;
                p.pc = 0x8010B44C;
            }
            0x8010B44C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x15;
                p.pc = if b_taken { 0x8010B468 } else { 0x8010B454 };
            }
            0x8010B454 => {
                p.cycles += 2;
                p.r[31] = 0x8010B45C;
                p.r[5] = 0u32 | 0xA;
                p.pc = 0x800FBBC4;
                return;
            }
            0x8010B45C => {
                p.cycles += 1;
                p.r[2] = p.r[18] & 0xFF;
                p.pc = 0x8010B460;
            }
            0x8010B460 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010B478 } else { 0x8010B468 };
            }
            0x8010B468 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000034)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010B4C4 } else { 0x8010B478 };
                if b_taken { return; }
            }
            0x8010B478 => {
                p.cycles += 2;
                p.r[31] = 0x8010B480;
                p.pc = 0x800D1C18;
                return;
            }
            0x8010B480 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[20].wrapping_add(0x00000020);
                p.pc = if b_taken { 0x8010B498 } else { 0x8010B488 };
                if b_taken { return; }
            }
            0x8010B488 => {
                p.cycles += 2;
                p.r[31] = 0x8010B490;
                p.r[4] = p.r[20].wrapping_add(0x00000020);
                p.pc = 0x800D3550;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010b490(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010B490 => {
                p.cycles += 2;
                p.pc = 0x8010B4A0;
            }
            0x8010B498 => {
                p.cycles += 2;
                p.r[31] = 0x8010B4A0;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x8010B4A0 => {
                p.cycles += 2;
                p.r[31] = 0x8010B4A8;
                p.pc = 0x800D3590;
                return;
            }
            0x8010B4A8 => {
                p.cycles += 2;
                p.r[31] = 0x8010B4B0;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x8010B4B0 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x18;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x8010B4C4;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x8010B4C4 => {
                p.cycles += 2;
                let b_taken = p.r[21] != 0u32;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x8010B4E8 } else { 0x8010B4CC };
            }
            0x8010B4CC => {
                p.cycles += 3;
                p.r[5] = p.r[22].wrapping_add(0u32);
                p.r[31] = 0x8010B4D8;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8012493C;
                return;
            }
            0x8010B4D8 => {
                p.cycles += 4;
                p.r[2] = p.r[22] << 4;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00003F7E), 0u32 as u16);
                p.pc = 0x8010B4E8;
            }
            0x8010B4E8 => {
                p.cycles += 3;
                p.w16(p.r[17].wrapping_add(0x00000022), 0u32 as u16);
                p.r[5] = 0u32 | 0x1;
                p.r[4] = p.r[17].wrapping_add(0x00000002);
                p.pc = 0x8010B4F4;
            }
            0x8010B4F4 => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000022)) as u32;
                p.r[3] = p.r16(p.r[4].wrapping_add(0x0000000E)) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000002);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[17].wrapping_add(0x00000022), p.r[2] as u16);
                p.r[2] = if (p.r[5] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010B4F4 } else { 0x8010B518 };
                if p.cycles >= p.next_event { return; }
            }
            0x8010B518 => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000022)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000024)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1AE;
                p.pc = if b_taken { 0x8010B568 } else { 0x8010B53C };
            }
            0x8010B53C => {
                p.cycles += 2;
                let b_taken = p.r[19] == p.r[2];
                p.r[2] = p.r[19].wrapping_add(0xFFFFFE5F);
                p.pc = if b_taken { 0x8010B568 } else { 0x8010B544 };
            }
            0x8010B544 => {
                p.cycles += 3;
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[18] & 0xFF;
                p.pc = if b_taken { 0x8010B568 } else { 0x8010B550 };
            }
            0x8010B550 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x24;
                p.pc = if b_taken { 0x8010B568 } else { 0x8010B558 };
            }
            0x8010B558 => {
                p.cycles += 2;
                p.r[31] = 0x8010B560;
                p.r[5] = 0u32 | 0x3;
                p.pc = 0x800FBBC4;
                return;
            }
            0x8010B560 => {
                p.cycles += 2;
                p.r[31] = 0x8010B568;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x800D392C;
                return;
            }
            0x8010B568 => {
                p.cycles += 11;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8010B594 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[2] = 0u32 | 0xF;
                p.pc = j_tgt;
                return;
            }
            0x8010B59C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[2] = 0u32 | 0xF;
                p.pc = j_tgt;
                return;
            }
            0x8010B5A4 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010b5ac(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010B5AC => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8010B5B4 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8010B5BC => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8010B5C4 => {
                p.cycles += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF90);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[18]);
                p.r[18] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[22]);
                p.r[22] = 0u32 | 0x4B;
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[23]);
                p.r[23] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[6] << 16;
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[19]);
                let b_taken = p.r[6] == 0u32;
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[17]);
                p.pc = if b_taken { 0x8010B608 } else { 0x8010B604 };
            }
            0x8010B604 => {
                p.cycles += 1;
                p.r[22] = 0u32 | 0x64;
                p.pc = 0x8010B608;
            }
            0x8010B608 => {
                p.cycles += 2;
                p.r[31] = 0x8010B610;
                p.r[19] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011CEDC;
                return;
            }
            0x8010B610 => {
                p.cycles += 3;
                p.r[20] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[2] = p.r[16] << 16;
                p.pc = if b_taken { 0x8010B824 } else { 0x8010B61C };
                if b_taken { return; }
            }
            0x8010B61C => {
                p.cycles += 1;
                p.r[21] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x8010B620;
            }
            0x8010B620 => {
                p.cycles += 2;
                p.r[31] = 0x8010B628;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x8010B628 => {
                p.cycles += 11;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x000006FC));
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000700));
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000704));
                p.r[6] = p.r32(p.r[18].wrapping_add(0x00000008));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x8010B658 } else { 0x8010B654 };
            }
            0x8010B654 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x8010B658;
            }
            0x8010B658 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010B668 } else { 0x8010B664 };
            }
            0x8010B664 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010B668;
            }
            0x8010B668 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010B678 } else { 0x8010B674 };
            }
            0x8010B674 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010B678;
            }
            0x8010B678 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010B6B4 } else { 0x8010B684 };
                if b_taken { return; }
            }
            0x8010B684 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000704));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010B6A0 } else { 0x8010B69C };
            }
            0x8010B69C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010B6A0;
            }
            0x8010B6A0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010B738 } else { 0x8010B6AC };
                if b_taken { return; }
            }
            0x8010B6AC => {
                p.cycles += 2;
                p.pc = 0x8010B6DC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010b6b4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010B6B4 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000700));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010B6D0 } else { 0x8010B6CC };
            }
            0x8010B6CC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010B6D0;
            }
            0x8010B6D0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010B738 } else { 0x8010B6DC };
            }
            0x8010B6DC => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000700));
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000704));
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010B6FC } else { 0x8010B6F8 };
            }
            0x8010B6F8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010B6FC;
            }
            0x8010B6FC => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010B70C } else { 0x8010B708 };
            }
            0x8010B708 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010B70C;
            }
            0x8010B70C => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010B728 } else { 0x8010B718 };
            }
            0x8010B718 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000704));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010B748;
            }
            0x8010B728 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000700));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010B748;
            }
            0x8010B738 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000006FC));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010B748;
            }
            0x8010B748 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010B754 } else { 0x8010B750 };
            }
            0x8010B750 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010B754;
            }
            0x8010B754 => {
                p.cycles += 4;
                p.r[17] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[17] as i32) < (p.r[22] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010B814 } else { 0x8010B764 };
                if b_taken { return; }
            }
            0x8010B764 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000151)) as u32;
                p.r[3] = 0u32 | 0x4;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x8010B814 } else { 0x8010B77C };
                if b_taken { return; }
            }
            0x8010B77C => {
                p.cycles += 4;
                p.r[5] = 0u32 | 0x1;
                p.r[6] = 0u32 | 0x5;
                p.r[31] = 0x8010B78C;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x800E5FFC;
                return;
            }
            0x8010B78C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000A6)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x8010B7B8 } else { 0x8010B79C };
            }
            0x8010B79C => {
                p.cycles += 2;
                p.r[31] = 0x8010B7A4;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x8011D280;
                return;
            }
            0x8010B7A4 => {
                p.cycles += 5;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[2] = ((p.r[17] as i32) >> 2) as u32;
                p.r[5] = 0u32 | 0x32;
                p.pc = 0x8010B7D0;
                return;
            }
            0x8010B7B8 => {
                p.cycles += 2;
                p.r[31] = 0x8010B7C0;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x8011D280;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010b7c0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010B7C0 => {
                p.cycles += 4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[2] = ((p.r[17] as i32) >> 2) as u32;
                p.r[5] = 0u32 | 0x19;
                p.pc = 0x8010B7D0;
            }
            0x8010B7D0 => {
                p.cycles += 5;
                p.r[5] = p.r[5].wrapping_sub(p.r[2]);
                p.r[6] = 0x80160000;
                p.r[6] = p.r[6].wrapping_add(0x0000292C);
                p.r[31] = 0x8010B7E4;
                p.r[7] = 0u32 | 0x2;
                p.pc = 0x800E5628;
                return;
            }
            0x8010B7E4 => {
                p.cycles += 12;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000006FC));
                                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000700));
                                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000704));
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_add(0x000000C8);
                p.r[31] = 0x8010B814;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.pc = 0x801116E0;
                return;
            }
            0x8010B814 => {
                p.cycles += 4;
                p.r[19] = p.r[19].wrapping_add(0x00000001);
                p.r[2] = if (p.r[19] as i32) < (p.r[20] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010B620 } else { 0x8010B824 };
                if b_taken { return; }
            }
            0x8010B824 => {
                p.cycles += 2;
                p.r[31] = 0x8010B82C;
                p.r[19] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011D0E0;
                return;
            }
            0x8010B82C => {
                p.cycles += 3;
                p.r[20] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[2] = p.r[23] << 16;
                p.pc = if b_taken { 0x8010BA40 } else { 0x8010B838 };
                if b_taken { return; }
            }
            0x8010B838 => {
                p.cycles += 1;
                p.r[21] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x8010B83C;
            }
            0x8010B83C => {
                p.cycles += 2;
                p.r[31] = 0x8010B844;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x8011D0EC;
                return;
            }
            0x8010B844 => {
                p.cycles += 11;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000073C));
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000740));
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000744));
                p.r[6] = p.r32(p.r[18].wrapping_add(0x00000008));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x8010B874 } else { 0x8010B870 };
            }
            0x8010B870 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x8010B874;
            }
            0x8010B874 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010B884 } else { 0x8010B880 };
            }
            0x8010B880 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010B884;
            }
            0x8010B884 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010B894 } else { 0x8010B890 };
            }
            0x8010B890 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010B894;
            }
            0x8010B894 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010B8D0 } else { 0x8010B8A0 };
            }
            0x8010B8A0 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000744));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010B8BC } else { 0x8010B8B8 };
            }
            0x8010B8B8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010B8BC;
            }
            0x8010B8BC => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010B954 } else { 0x8010B8C8 };
                if b_taken { return; }
            }
            0x8010B8C8 => {
                p.cycles += 2;
                p.pc = 0x8010B8F8;
                return;
            }
            0x8010B8D0 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000740));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010B8EC } else { 0x8010B8E8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010b8e8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010B8E8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010B8EC;
            }
            0x8010B8EC => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010B954 } else { 0x8010B8F8 };
            }
            0x8010B8F8 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000740));
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000744));
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010B918 } else { 0x8010B914 };
            }
            0x8010B914 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010B918;
            }
            0x8010B918 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010B928 } else { 0x8010B924 };
            }
            0x8010B924 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010B928;
            }
            0x8010B928 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010B944 } else { 0x8010B934 };
            }
            0x8010B934 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000744));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010B964;
            }
            0x8010B944 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000740));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010B964;
            }
            0x8010B954 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000073C));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010B964;
            }
            0x8010B964 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010B970 } else { 0x8010B96C };
            }
            0x8010B96C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010B970;
            }
            0x8010B970 => {
                p.cycles += 4;
                p.r[17] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[17] as i32) < (p.r[22] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010BA30 } else { 0x8010B980 };
                if b_taken { return; }
            }
            0x8010B980 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000501)) as u32;
                p.r[3] = 0u32 | 0x4;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x8010BA30 } else { 0x8010B998 };
                if b_taken { return; }
            }
            0x8010B998 => {
                p.cycles += 4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x5;
                p.r[31] = 0x8010B9A8;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x800E5FFC;
                return;
            }
            0x8010B9A8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000076)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x8010B9D4 } else { 0x8010B9B8 };
            }
            0x8010B9B8 => {
                p.cycles += 2;
                p.r[31] = 0x8010B9C0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011D280;
                return;
            }
            0x8010B9C0 => {
                p.cycles += 5;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[2] = ((p.r[17] as i32) >> 2) as u32;
                p.r[5] = 0u32 | 0x32;
                p.pc = 0x8010B9EC;
                return;
            }
            0x8010B9D4 => {
                p.cycles += 2;
                p.r[31] = 0x8010B9DC;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011D280;
                return;
            }
            0x8010B9DC => {
                p.cycles += 4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[2] = ((p.r[17] as i32) >> 2) as u32;
                p.r[5] = 0u32 | 0x19;
                p.pc = 0x8010B9EC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010b9ec(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010B9EC => {
                p.cycles += 5;
                p.r[5] = p.r[5].wrapping_sub(p.r[2]);
                p.r[6] = 0x80160000;
                p.r[6] = p.r[6].wrapping_add(0x0000292C);
                p.r[31] = 0x8010BA00;
                p.r[7] = 0u32 | 0x2;
                p.pc = 0x800E5628;
                return;
            }
            0x8010BA00 => {
                p.cycles += 12;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000073C));
                                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000740));
                                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000744));
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_add(0x000000C8);
                p.r[31] = 0x8010BA30;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.pc = 0x801116E0;
                return;
            }
            0x8010BA30 => {
                p.cycles += 4;
                p.r[19] = p.r[19].wrapping_add(0x00000001);
                p.r[2] = if (p.r[19] as i32) < (p.r[20] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010B83C } else { 0x8010BA40 };
                if b_taken { return; }
            }
            0x8010BA40 => {
                p.cycles += 2;
                p.r[31] = 0x8010BA48;
                p.pc = 0x801250CC;
                return;
            }
            0x8010BA48 => {
                p.cycles += 2;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.r[16] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8010BA50;
            }
            0x8010BA50 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x8010BBE0 } else { 0x8010BA64 };
                if b_taken { return; }
            }
            0x8010BA64 => {
                p.cycles += 10;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[16].wrapping_add(0x00000010));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x8010BA90 } else { 0x8010BA8C };
            }
            0x8010BA8C => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x8010BA90;
            }
            0x8010BA90 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010BAA0 } else { 0x8010BA9C };
            }
            0x8010BA9C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010BAA0;
            }
            0x8010BAA0 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010BAB0 } else { 0x8010BAAC };
            }
            0x8010BAAC => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010BAB0;
            }
            0x8010BAB0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010BAEC } else { 0x8010BABC };
            }
            0x8010BABC => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010BAD8 } else { 0x8010BAD4 };
            }
            0x8010BAD4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010BAD8;
            }
            0x8010BAD8 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010BB94 } else { 0x8010BAE4 };
                if b_taken { return; }
            }
            0x8010BAE4 => {
                p.cycles += 2;
                p.pc = 0x8010BB14;
                return;
            }
            0x8010BAEC => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010BB08 } else { 0x8010BB04 };
            }
            0x8010BB04 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010BB08;
            }
            0x8010BB08 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010BB94 } else { 0x8010BB14 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010bb14(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010BB14 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010BB34 } else { 0x8010BB30 };
            }
            0x8010BB30 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010BB34;
            }
            0x8010BB34 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010BB44 } else { 0x8010BB40 };
            }
            0x8010BB40 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010BB44;
            }
            0x8010BB44 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010BB60 } else { 0x8010BB50 };
            }
            0x8010BB50 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010BB70;
            }
            0x8010BB60 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010BB70;
            }
            0x8010BB70 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010BB7C } else { 0x8010BB78 };
            }
            0x8010BB78 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010BB7C;
            }
            0x8010BB7C => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010BBC0 } else { 0x8010BB8C };
            }
            0x8010BB8C => {
                p.cycles += 2;
                p.r[16] = p.r[16].wrapping_add(0x00000014);
                p.pc = 0x8010BBE4;
            }
            0x8010BB94 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010BBB0 } else { 0x8010BBAC };
            }
            0x8010BBAC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010BBB0;
            }
            0x8010BBB0 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010BBE0 } else { 0x8010BBC0 };
            }
            0x8010BBC0 => {
                p.cycles += 8;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[6] = 0u32 | 0x19;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x8010BBE0;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80125118;
                return;
            }
            0x8010BBE0 => {
                p.cycles += 1;
                p.r[16] = p.r[16].wrapping_add(0x00000014);
                p.pc = 0x8010BBE4;
            }
            0x8010BBE4 => {
                p.cycles += 4;
                p.r[2] = p.r[17].wrapping_add(0x000003E8);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010BA50 } else { 0x8010BBF4 };
                if b_taken { return; }
            }
            0x8010BBF4 => {
                p.cycles += 2;
                p.r[31] = 0x8010BBFC;
                p.r[19] = 0u32.wrapping_add(0u32);
                p.pc = 0x80126454;
                return;
            }
            0x8010BBFC => {
                p.cycles += 1;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8010BC00;
            }
            0x8010BC00 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x8010BDA8 } else { 0x8010BC18 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

