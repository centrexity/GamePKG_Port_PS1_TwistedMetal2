// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800D55B8 {
        if v_pc >= 0x800D49E4 && v_pc <= 0x800D4AE8 { f_800d49e4(p); return; }
        if v_pc >= 0x800D4AF8 && v_pc <= 0x800D4C04 { f_800d4af8(p); return; }
        if v_pc >= 0x800D4C0C && v_pc <= 0x800D4E1C { f_800d4c0c(p); return; }
        if v_pc >= 0x800D4E20 && v_pc <= 0x800D4FB4 { f_800d4e20(p); return; }
        if v_pc >= 0x800D4FC0 && v_pc <= 0x800D50C0 { f_800d4fc0(p); return; }
        if v_pc >= 0x800D50D4 && v_pc <= 0x800D51D0 { f_800d50d4(p); return; }
        if v_pc >= 0x800D51D8 && v_pc <= 0x800D5394 { f_800d51d8(p); return; }
        if v_pc >= 0x800D539C && v_pc <= 0x800D5584 { f_800d539c(p); return; }
    } else {
        if v_pc >= 0x800D55B8 && v_pc <= 0x800D56C0 { f_800d55b8(p); return; }
        if v_pc >= 0x800D56CC && v_pc <= 0x800D57B0 { f_800d56cc(p); return; }
        if v_pc >= 0x800D57C8 && v_pc <= 0x800D589C { f_800d57c8(p); return; }
        if v_pc >= 0x800D58BC && v_pc <= 0x800D59E8 { f_800d58bc(p); return; }
        if v_pc >= 0x800D59F4 && v_pc <= 0x800D5B24 { f_800d59f4(p); return; }
        if v_pc >= 0x800D5B38 && v_pc <= 0x800D5CA4 { f_800d5b38(p); return; }
        if v_pc >= 0x800D5CB0 && v_pc <= 0x800D5DFC { f_800d5cb0(p); return; }
        if v_pc >= 0x800D5E0C && v_pc <= 0x800D5FE8 { f_800d5e0c(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800d49e4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D49E4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D49E8;
            }
            0x800D49E8 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800D49F8 } else { 0x800D49F4 };
            }
            0x800D49F4 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800D49F8;
            }
            0x800D49F8 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D4A14 } else { 0x800D4A04 };
            }
            0x800D4A04 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000070));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800D4A24;
            }
            0x800D4A14 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x0000006C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800D4A24;
            }
            0x800D4A24 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D4A30 } else { 0x800D4A2C };
            }
            0x800D4A2C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D4A30;
            }
            0x800D4A30 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 100 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D4A74 } else { 0x800D4A40 };
            }
            0x800D4A40 => {
                p.cycles += 2;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = 0x800D4A80;
            }
            0x800D4A48 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000068));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D4A64 } else { 0x800D4A60 };
            }
            0x800D4A60 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D4A64;
            }
            0x800D4A64 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 100 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D4A7C } else { 0x800D4A74 };
            }
            0x800D4A74 => {
                p.cycles += 2;
                p.r[31] = 0x800D4A7C;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D4AAC;
                return;
            }
            0x800D4A7C => {
                p.cycles += 1;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = 0x800D4A80;
            }
            0x800D4A80 => {
                p.cycles += 3;
                p.r[2] = if (p.r[17] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = p.r[18].wrapping_add(0x000000C4);
                p.pc = if b_taken { 0x800D453C } else { 0x800D4A8C };
                if b_taken { return; }
            }
            0x800D4A8C => {
                p.cycles += 8;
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
            0x800D4AAC => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[31] = 0x800D4AD4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x800D44E0;
                return;
            }
            0x800D4AD4 => {
                p.cycles += 5;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D4D30 } else { 0x800D4AE8 };
                if b_taken { return; }
            }
            0x800D4AE8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000004)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D4D30 } else { 0x800D4AF8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d4af8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D4AF8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[20] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800D4D30 } else { 0x800D4B08 };
                if b_taken { return; }
            }
            0x800D4B08 => {
                p.cycles += 9;
                p.r[19] = p.r[16].wrapping_add(0x00000002);
                p.r[18] = p.r[16].wrapping_add(0x00000008);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[16].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[2] = 0u32 | 0x1E;
                p.w16(p.r[16].wrapping_add(0x0000000A), 0u32 as u16);
                p.w8(p.r[16].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000002), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000004), 0u32 as u8);
                p.pc = 0x800D4B2C;
            }
            0x800D4B2C => {
                p.cycles += 2;
                p.r[31] = 0x800D4B34;
                p.r[17] = p.r[19].wrapping_add(0x00000018);
                p.pc = 0x80138888;
                return;
            }
            0x800D4B34 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 9) as u32;
                p.r[2] = if (p.r[2] as i32) < 21 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D4B54 } else { 0x800D4B44 };
            }
            0x800D4B44 => {
                p.cycles += 2;
                p.r[31] = 0x800D4B4C;
                p.pc = 0x80138888;
                return;
            }
            0x800D4B4C => {
                p.cycles += 2;
                p.r[2] = p.r[2] >> 9;
                p.pc = 0x800D4B58;
            }
            0x800D4B54 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x14;
                p.pc = 0x800D4B58;
            }
            0x800D4B58 => {
                p.cycles += 3;
                p.w16(p.r[17].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[31] = 0x800D4B64;
                p.pc = 0x80138888;
                return;
            }
            0x800D4B64 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D4B70 } else { 0x800D4B6C };
            }
            0x800D4B6C => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000007);
                p.pc = 0x800D4B70;
            }
            0x800D4B70 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.w16(p.r[18].wrapping_add(0x0000009C), p.r[2] as u16);
                p.r[31] = 0x800D4B80;
                p.pc = 0x80138888;
                return;
            }
            0x800D4B80 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D4B8C } else { 0x800D4B88 };
            }
            0x800D4B88 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000007);
                p.pc = 0x800D4B8C;
            }
            0x800D4B8C => {
                p.cycles += 6;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.w16(p.r[18].wrapping_add(0x0000009E), p.r[2] as u16);
                p.r[2] = 0u32 | 0xFFF;
                p.w16(p.r[18].wrapping_add(0x000000A0), p.r[2] as u16);
                p.r[31] = 0x800D4BA4;
                p.pc = 0x80138888;
                return;
            }
            0x800D4BA4 => {
                p.cycles += 11;
                p.r[2] = ((p.r[2] as i32) >> 9) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000028);
                p.w16(p.r[19].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[19] = p.r[19].wrapping_add(0x00000002);
                p.r[18] = p.r[18].wrapping_add(0x00000008);
                p.r[2] = p.r[16].wrapping_add(p.r[20]);
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.w8(p.r[2].wrapping_add(0x00000005), 0u32 as u8);
                p.r[2] = if (p.r[20] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D4B2C } else { 0x800D4BD0 };
                if p.cycles >= p.next_event { return; }
            }
            0x800D4BD0 => {
                p.cycles += 2;
                p.r[31] = 0x800D4BD8;
                p.pc = 0x80138888;
                return;
            }
            0x800D4BD8 => {
                p.cycles += 6;
                p.r[2] = ((p.r[2] as i32) >> 9) as u32;
                p.r[2] = p.r[2].wrapping_add(0x0000003C);
                p.w16(p.r[16].wrapping_add(0x00000016), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[21] == p.r[2];
                p.r[17] = 0u32 | 0x4;
                p.pc = if b_taken { 0x800D4C68 } else { 0x800D4BF0 };
                if b_taken { return; }
            }
            0x800D4BF0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[21] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800D4C0C } else { 0x800D4BFC };
                if b_taken { return; }
            }
            0x800D4BFC => {
                p.cycles += 2;
                let b_taken = p.r[21] == p.r[2];
                p.r[2] = 0u32.wrapping_add(0xFFFFFFF9);
                p.pc = if b_taken { 0x800D4C28 } else { 0x800D4C04 };
                if b_taken { return; }
            }
            0x800D4C04 => {
                p.cycles += 2;
                p.pc = 0x800D4D1C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d4c0c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D4C0C => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x3;
                let b_taken = p.r[21] == p.r[2];
                p.pc = if b_taken { 0x800D4C9C } else { 0x800D4C18 };
            }
            0x800D4C18 => {
                p.cycles += 2;
                let b_taken = p.r[21] == p.r[17];
                p.r[2] = 0u32.wrapping_add(0xFFFFFFF9);
                p.pc = if b_taken { 0x800D4CE0 } else { 0x800D4C20 };
            }
            0x800D4C20 => {
                p.cycles += 2;
                p.pc = 0x800D4D1C;
            }
            0x800D4C28 => {
                p.cycles += 16;
                p.w16(p.r[16].wrapping_add(0x0000007C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x7;
                p.w16(p.r[16].wrapping_add(0x0000007E), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000080), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000084), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFF1);
                p.w16(p.r[16].wrapping_add(0x00000086), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000088), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000008C), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFEC);
                p.w16(p.r[16].wrapping_add(0x0000008E), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000090), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000094), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x00000096), 0u32 as u16);
                p.pc = 0x800D4D18;
            }
            0x800D4C68 => {
                p.cycles += 13;
                p.r[2] = 0u32 | 0x7;
                p.w16(p.r[16].wrapping_add(0x0000007C), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000007E), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFF9);
                p.w16(p.r[16].wrapping_add(0x00000080), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000084), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000086), p.r[2] as u16);
                p.r[2] = 0u32 | 0xF;
                p.w16(p.r[16].wrapping_add(0x00000088), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000008C), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000008E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x14;
                p.pc = 0x800D4D0C;
            }
            0x800D4C9C => {
                p.cycles += 17;
                p.r[2] = 0u32 | 0x7;
                p.w16(p.r[16].wrapping_add(0x0000007C), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFF9);
                p.w16(p.r[16].wrapping_add(0x0000007E), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000080), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000084), p.r[2] as u16);
                p.r[2] = 0u32 | 0xF;
                p.w16(p.r[16].wrapping_add(0x00000086), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000088), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000008C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x14;
                p.w16(p.r[16].wrapping_add(0x0000008E), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000090), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000094), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x00000096), 0u32 as u16);
                p.pc = 0x800D4D18;
            }
            0x800D4CE0 => {
                p.cycles += 11;
                p.w16(p.r[16].wrapping_add(0x0000007C), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000007E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x7;
                p.w16(p.r[16].wrapping_add(0x00000080), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000084), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000086), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFF1);
                p.w16(p.r[16].wrapping_add(0x00000088), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000008C), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000008E), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFEC);
                p.pc = 0x800D4D0C;
            }
            0x800D4D0C => {
                p.cycles += 3;
                p.w16(p.r[16].wrapping_add(0x00000090), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000094), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000096), p.r[2] as u16);
                p.pc = 0x800D4D18;
            }
            0x800D4D18 => {
                p.cycles += 1;
                p.w16(p.r[16].wrapping_add(0x00000098), 0u32 as u16);
                p.pc = 0x800D4D1C;
            }
            0x800D4D1C => {
                p.cycles += 5;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x0000000C)) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800D4D30;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x800F20C8;
                return;
            }
            0x800D4D30 => {
                p.cycles += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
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
            0x800D4D58 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[23]);
                p.r[23] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[30]);
                p.r[30] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.pc = 0x800D4D8C;
            }
            0x800D4D8C => {
                p.cycles += 2;
                p.r[31] = 0x800D4D94;
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.pc = 0x800D44E0;
                return;
            }
            0x800D4D94 => {
                p.cycles += 5;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D5440 } else { 0x800D4DA8 };
                if b_taken { return; }
            }
            0x800D4DA8 => {
                p.cycles += 14;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000003)) as u32;
                                p.r[3] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < 5 { 1 } else { 0 };
                p.w8(p.r[17].wrapping_add(0x00000003), p.r[3] as u8);
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x5;
                p.pc = if b_taken { 0x800D4DE4 } else { 0x800D4DE0 };
            }
            0x800D4DE0 => {
                p.cycles += 1;
                p.w8(p.r[17].wrapping_add(0x00000003), p.r[2] as u8);
                p.pc = 0x800D4DE4;
            }
            0x800D4DE4 => {
                p.cycles += 5;
                p.r[22] = 0u32 | 0x1;
                p.r[21] = p.r[17].wrapping_add(0x00000001);
                p.r[19] = 0u32 | 0x44;
                p.r[20] = p.r[17].wrapping_add(0x00000004);
                p.r[18] = p.r[17].wrapping_add(0x00000002);
                p.pc = 0x800D4DF8;
            }
            0x800D4DF8 => {
                p.cycles += 2;
                p.r[31] = 0x800D4E00;
                p.pc = 0x80138888;
                return;
            }
            0x800D4E00 => {
                p.cycles += 7;
                p.r[3] = p.r8(p.r[17].wrapping_add(0x00000003)) as u32;
                                p.r[3] = p.r[3] << 24;
                p.r[3] = ((p.r[3] as i32) >> 24) as u32;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800D4E20 } else { 0x800D4E1C };
                if b_taken { return; }
            }
            0x800D4E1C => {
                p.cycles += 1;
                p.on_break(0x800D4E1C);
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d4e20(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D4E20 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800D4E38 } else { 0x800D4E2C };
            }
            0x800D4E2C => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800D4E38 } else { 0x800D4E34 };
            }
            0x800D4E34 => {
                p.cycles += 1;
                p.on_break(0x800D4E34);
                return;
            }
            0x800D4E38 => {
                p.cycles += 4;
                p.r[3] = p.hi;
                                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800D4E94 } else { 0x800D4E48 };
            }
            0x800D4E48 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(p.r[19]);
                p.pc = if b_taken { 0x800D4E94 } else { 0x800D4E58 };
            }
            0x800D4E58 => {
                p.cycles += 4;
                p.r[5] = 0u32 | 0x37;
                p.r[6] = 0u32 | 0x37;
                p.r[31] = 0x800D4E68;
                p.r[7] = 0u32 | 0x147;
                p.pc = 0x8010BDE8;
                return;
            }
            0x800D4E68 => {
                p.cycles += 2;
                p.r[31] = 0x800D4E70;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80138888;
                return;
            }
            0x800D4E70 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D4E8C } else { 0x800D4E7C };
            }
            0x800D4E7C => {
                p.cycles += 2;
                p.r[31] = 0x800D4E84;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011160C;
                return;
            }
            0x800D4E84 => {
                p.cycles += 2;
                p.pc = 0x800D4E94;
            }
            0x800D4E8C => {
                p.cycles += 2;
                p.r[31] = 0x800D4E94;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801116E0;
                return;
            }
            0x800D4E94 => {
                p.cycles += 8;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000E)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x800D4F08 } else { 0x800D4EB4 };
            }
            0x800D4EB4 => {
                p.cycles += 18;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000018)) as u32;
                p.r[5] = p.r[17].wrapping_add(p.r[19]);
                p.r[2] = 0u32 | 0x14;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0u32 | 0xC8;
                p.r[7] = p.r[22] << 3;
                p.r[6] = p.r[7].wrapping_add(0x0000009C);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[30]);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.r[4] = p.r32(p.r[20].wrapping_add(0x00000024));
                p.r[6] = p.r[17].wrapping_add(p.r[6]);
                p.r[7] = p.r[7].wrapping_add(0x00000074);
                p.r[31] = 0x800D4EFC;
                p.r[7] = p.r[17].wrapping_add(p.r[7]);
                p.pc = 0x8014B820;
                return;
            }
            0x800D4EFC => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000024));
                                p.w8(p.r[2].wrapping_add(0x00000012), 0u32 as u8);
                p.pc = 0x800D4F08;
            }
            0x800D4F08 => {
                p.cycles += 13;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x0000000E)) as u32;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000018)) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[4] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x800D5034 } else { 0x800D4F3C };
                if b_taken { return; }
            }
            0x800D4F3C => {
                p.cycles += 14;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x0000000E)) as u32;
                p.r[4] = p.r16(p.r[18].wrapping_add(0x00000018)) as u32;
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
                p.pc = if b_taken { 0x800D5034 } else { 0x800D4F74 };
                if b_taken { return; }
            }
            0x800D4F74 => {
                p.cycles += 2;
                p.r[31] = 0x800D4F7C;
                p.pc = 0x80138888;
                return;
            }
            0x800D4F7C => {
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
                p.r[4] = p.r[17].wrapping_add(p.r[19]);
                p.pc = if b_taken { 0x800D4FC0 } else { 0x800D4FA4 };
                if b_taken { return; }
            }
            0x800D4FA4 => {
                p.cycles += 4;
                p.r[5] = 0u32 | 0x37;
                p.r[6] = 0u32 | 0x37;
                p.r[31] = 0x800D4FB4;
                p.r[7] = 0u32 | 0x147;
                p.pc = 0x8010BDE8;
                return;
            }
            0x800D4FB4 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800D4FC0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801117B4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d4fc0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D4FC0 => {
                p.cycles += 2;
                p.r[31] = 0x800D4FC8;
                p.pc = 0x800D1C18;
                return;
            }
            0x800D4FC8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(p.r[19]);
                p.pc = if b_taken { 0x800D4FE0 } else { 0x800D4FD0 };
            }
            0x800D4FD0 => {
                p.cycles += 2;
                p.r[31] = 0x800D4FD8;
                p.r[4] = p.r[17].wrapping_add(p.r[19]);
                p.pc = 0x800D3550;
                return;
            }
            0x800D4FD8 => {
                p.cycles += 2;
                p.pc = 0x800D4FE8;
            }
            0x800D4FE0 => {
                p.cycles += 2;
                p.r[31] = 0x800D4FE8;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x800D4FE8 => {
                p.cycles += 2;
                p.r[31] = 0x800D4FF0;
                p.pc = 0x800D3590;
                return;
            }
            0x800D4FF0 => {
                p.cycles += 2;
                p.r[31] = 0x800D4FF8;
                p.r[16] = p.r[2] >> 1;
                p.pc = 0x800D35A0;
                return;
            }
            0x800D4FF8 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x4;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800D500C;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x800D500C => {
                p.cycles += 2;
                p.r[31] = 0x800D5014;
                p.pc = 0x800D3590;
                return;
            }
            0x800D5014 => {
                p.cycles += 2;
                p.r[31] = 0x800D501C;
                p.r[16] = p.r[2] >> 1;
                p.pc = 0x800D35A0;
                return;
            }
            0x800D501C => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x13;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800D5030;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x800D5030 => {
                p.cycles += 1;
                p.w8(p.r[21].wrapping_add(0x00000005), p.r[30] as u8);
                p.pc = 0x800D5034;
            }
            0x800D5034 => {
                p.cycles += 7;
                p.r[21] = p.r[21].wrapping_add(0x00000001);
                p.r[19] = p.r[19].wrapping_add(0x0000000C);
                p.r[20] = p.r[20].wrapping_add(0x00000004);
                p.r[22] = p.r[22].wrapping_add(0x00000001);
                p.r[2] = if (p.r[22] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = p.r[18].wrapping_add(0x00000002);
                p.pc = if b_taken { 0x800D4DF8 } else { 0x800D5050 };
                if b_taken { return; }
            }
            0x800D5050 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000006)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D513C } else { 0x800D5060 };
                if b_taken { return; }
            }
            0x800D5060 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D513C } else { 0x800D5070 };
                if b_taken { return; }
            }
            0x800D5070 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000008)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D513C } else { 0x800D5080 };
                if b_taken { return; }
            }
            0x800D5080 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000004)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0x00000044);
                p.pc = if b_taken { 0x800D513C } else { 0x800D5090 };
                if b_taken { return; }
            }
            0x800D5090 => {
                p.cycles += 4;
                p.r[5] = 0u32 | 0x147;
                p.r[6] = 0u32 | 0x147;
                p.r[31] = 0x800D50A0;
                p.r[7] = 0u32 | 0x37;
                p.pc = 0x8010BDE8;
                return;
            }
            0x800D50A0 => {
                p.cycles += 8;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFE70);
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = 0x800D50C0;
                p.pc = 0x801117B4;
                return;
            }
            0x800D50C0 => {
                p.cycles += 5;
                p.r[4] = p.r[17].wrapping_add(0x00000050);
                p.r[5] = 0u32 | 0x147;
                p.r[6] = 0u32 | 0x147;
                p.r[31] = 0x800D50D4;
                p.r[7] = 0u32 | 0x37;
                p.pc = 0x8010BDE8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d50d4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D50D4 => {
                p.cycles += 8;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFE70);
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = 0x800D50F4;
                p.pc = 0x801117B4;
                return;
            }
            0x800D50F4 => {
                p.cycles += 5;
                p.r[4] = p.r[17].wrapping_add(0x00000068);
                p.r[5] = 0u32 | 0x147;
                p.r[6] = 0u32 | 0x147;
                p.r[31] = 0x800D5108;
                p.r[7] = 0u32 | 0x37;
                p.pc = 0x8010BDE8;
                return;
            }
            0x800D5108 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800D5114;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801117B4;
                return;
            }
            0x800D5114 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x3;
                p.r[5] = 0u32 | 0xFF;
                p.r[6] = 0u32 | 0xC8;
                p.r[31] = 0x800D5128;
                p.r[7] = 0u32 | 0xC8;
                p.pc = 0x800DC45C;
                return;
            }
            0x800D5128 => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0xFA0;
                p.r[5] = p.r[23].wrapping_add(0u32);
                p.r[31] = 0x800D5138;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80124384;
                return;
            }
            0x800D5138 => {
                p.cycles += 1;
                p.w8(p.r[17].wrapping_add(0x00000004), p.r[30] as u8);
                p.pc = 0x800D513C;
            }
            0x800D513C => {
                p.cycles += 2;
                p.r[31] = 0x800D5144;
                p.pc = 0x80138888;
                return;
            }
            0x800D5144 => {
                p.cycles += 7;
                p.r[3] = p.r8(p.r[17].wrapping_add(0x00000003)) as u32;
                                p.r[3] = p.r[3] << 24;
                p.r[3] = ((p.r[3] as i32) >> 24) as u32;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800D5164 } else { 0x800D5160 };
            }
            0x800D5160 => {
                p.cycles += 1;
                p.on_break(0x800D5160);
                return;
            }
            0x800D5164 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800D517C } else { 0x800D5170 };
            }
            0x800D5170 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800D517C } else { 0x800D5178 };
            }
            0x800D5178 => {
                p.cycles += 1;
                p.on_break(0x800D5178);
                return;
            }
            0x800D517C => {
                p.cycles += 4;
                p.r[3] = p.hi;
                                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800D51D8 } else { 0x800D518C };
                if b_taken { return; }
            }
            0x800D518C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000009)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0x00000068);
                p.pc = if b_taken { 0x800D51D8 } else { 0x800D519C };
                if b_taken { return; }
            }
            0x800D519C => {
                p.cycles += 4;
                p.r[5] = 0u32 | 0x147;
                p.r[6] = 0u32 | 0x147;
                p.r[31] = 0x800D51AC;
                p.r[7] = 0u32 | 0x37;
                p.pc = 0x8010BDE8;
                return;
            }
            0x800D51AC => {
                p.cycles += 2;
                p.r[31] = 0x800D51B4;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80138888;
                return;
            }
            0x800D51B4 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D51D0 } else { 0x800D51C0 };
            }
            0x800D51C0 => {
                p.cycles += 2;
                p.r[31] = 0x800D51C8;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011160C;
                return;
            }
            0x800D51C8 => {
                p.cycles += 2;
                p.pc = 0x800D51D8;
                return;
            }
            0x800D51D0 => {
                p.cycles += 2;
                p.r[31] = 0x800D51D8;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801116E0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d51d8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D51D8 => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000016)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D528C } else { 0x800D51FC };
            }
            0x800D51FC => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000012)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D528C } else { 0x800D5220 };
            }
            0x800D5220 => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000014)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D528C } else { 0x800D5244 };
            }
            0x800D5244 => {
                p.cycles += 15;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000020)) as u32;
                p.r[2] = 0u32 | 0x14;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0u32 | 0xC8;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[5] = p.r[17].wrapping_add(0x00000068);
                p.r[6] = p.r[17].wrapping_add(0x000000BC);
                p.r[31] = 0x800D5280;
                p.r[7] = p.r[17].wrapping_add(0x00000094);
                p.pc = 0x8014B820;
                return;
            }
            0x800D5280 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.w8(p.r[2].wrapping_add(0x00000012), 0u32 as u8);
                p.pc = 0x800D528C;
            }
            0x800D528C => {
                p.cycles += 13;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000016)) as u32;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000020)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D53B8 } else { 0x800D52C0 };
                if b_taken { return; }
            }
            0x800D52C0 => {
                p.cycles += 14;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000016)) as u32;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000020)) as u32;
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
                p.pc = if b_taken { 0x800D53B8 } else { 0x800D52F8 };
                if b_taken { return; }
            }
            0x800D52F8 => {
                p.cycles += 2;
                p.r[31] = 0x800D5300;
                p.pc = 0x80138888;
                return;
            }
            0x800D5300 => {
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
                p.r[4] = p.r[17].wrapping_add(0x00000068);
                p.pc = if b_taken { 0x800D5344 } else { 0x800D5328 };
            }
            0x800D5328 => {
                p.cycles += 4;
                p.r[5] = 0u32 | 0x147;
                p.r[6] = 0u32 | 0x147;
                p.r[31] = 0x800D5338;
                p.r[7] = 0u32 | 0x37;
                p.pc = 0x8010BDE8;
                return;
            }
            0x800D5338 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800D5344;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801117B4;
                return;
            }
            0x800D5344 => {
                p.cycles += 3;
                p.w8(p.r[17].wrapping_add(0x00000009), p.r[30] as u8);
                p.r[31] = 0x800D5350;
                p.pc = 0x800D1C18;
                return;
            }
            0x800D5350 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0x00000068);
                p.pc = if b_taken { 0x800D5368 } else { 0x800D5358 };
            }
            0x800D5358 => {
                p.cycles += 2;
                p.r[31] = 0x800D5360;
                p.r[4] = p.r[17].wrapping_add(0x00000068);
                p.pc = 0x800D3550;
                return;
            }
            0x800D5360 => {
                p.cycles += 2;
                p.pc = 0x800D5370;
            }
            0x800D5368 => {
                p.cycles += 2;
                p.r[31] = 0x800D5370;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x800D5370 => {
                p.cycles += 2;
                p.r[31] = 0x800D5378;
                p.pc = 0x800D3590;
                return;
            }
            0x800D5378 => {
                p.cycles += 2;
                p.r[31] = 0x800D5380;
                p.r[16] = p.r[2] >> 1;
                p.pc = 0x800D35A0;
                return;
            }
            0x800D5380 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x4;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800D5394;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x800D5394 => {
                p.cycles += 2;
                p.r[31] = 0x800D539C;
                p.pc = 0x800D3590;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d539c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D539C => {
                p.cycles += 2;
                p.r[31] = 0x800D53A4;
                p.r[16] = p.r[2] >> 1;
                p.pc = 0x800D35A0;
                return;
            }
            0x800D53A4 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x13;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800D53B8;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x800D53B8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000006)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D5440 } else { 0x800D53C8 };
            }
            0x800D53C8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D5440 } else { 0x800D53D8 };
            }
            0x800D53D8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000008)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D5440 } else { 0x800D53E8 };
            }
            0x800D53E8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000009)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D5440 } else { 0x800D53F8 };
            }
            0x800D53F8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D5418 } else { 0x800D5408 };
            }
            0x800D5408 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000014);
                p.w8(p.r[17].wrapping_add(0x00000002), p.r[2] as u8);
                p.pc = 0x800D5418;
            }
            0x800D5418 => {
                p.cycles += 9;
                p.r[3] = p.r8(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r[3] << 24;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = ((p.r[3] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D5440 } else { 0x800D543C };
            }
            0x800D543C => {
                p.cycles += 1;
                p.w8(p.r[17].wrapping_add(0x00000001), 0u32 as u8);
                p.pc = 0x800D5440;
            }
            0x800D5440 => {
                p.cycles += 4;
                p.r[23] = p.r[23].wrapping_add(0x00000001);
                p.r[2] = if (p.r[23] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D4D8C } else { 0x800D5450 };
                if b_taken { return; }
            }
            0x800D5450 => {
                p.cycles += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000048));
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
            0x800D5484 => {
                p.cycles += 4;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32 | 0x6;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFB438);
                p.pc = 0x800D5494;
            }
            0x800D5494 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D54A8 } else { 0x800D54A4 };
            }
            0x800D54A4 => {
                p.cycles += 1;
                p.w16(p.r[3].wrapping_add(0x0000000C), p.r[5] as u16);
                p.pc = 0x800D54A8;
            }
            0x800D54A8 => {
                p.cycles += 4;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x000000C4);
                p.pc = if b_taken { 0x800D5494 } else { 0x800D54B8 };
                if p.cycles >= p.next_event { return; }
            }
            0x800D54B8 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D54C0 => {
                p.cycles += 40;
                p.r[3] = p.r[6] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[6]);
                p.r[3] = p.r[3] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[6]);
                p.r[3] = p.r[3] << 2;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFB438);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000024), p.r[4]);
                p.r[5] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[2].wrapping_add(0x00000038), 0u32);
                p.r[5] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[5] = 0u32.wrapping_add(0xFFFFFFD6);
                p.w32(p.r[2].wrapping_add(0x0000003C), p.r[5]);
                p.r[4] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = 0u32 | 0xF0;
                p.w32(p.r[3].wrapping_add(0x00000040), p.r[2]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D5560 => {
                p.cycles += 9;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFB438);
                let j_tgt = p.r[31];
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.pc = j_tgt;
                return;
            }
            0x800D5584 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[6] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[17] = 0u32 | 0x1;
                p.r[31] = 0x800D55B8;
                p.r[18] = 0u32 | 0xC4;
                p.pc = 0x800EFF34;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d55b8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D55B8 => {
                p.cycles += 1;
                p.r[19] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D55BC;
            }
            0x800D55BC => {
                p.cycles += 7;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFB438);
                p.r[7] = p.r[18].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[7].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D588C } else { 0x800D55D8 };
                if b_taken { return; }
            }
            0x800D55D8 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[7].wrapping_add(0x0000000C)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[19] == p.r[2];
                p.pc = if b_taken { 0x800D5884 } else { 0x800D55F0 };
                if b_taken { return; }
            }
            0x800D55F0 => {
                p.cycles += 10;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000044));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000048));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x0000004C));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x800D561C } else { 0x800D5618 };
            }
            0x800D5618 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x800D561C;
            }
            0x800D561C => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D562C } else { 0x800D5628 };
            }
            0x800D5628 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D562C;
            }
            0x800D562C => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800D563C } else { 0x800D5638 };
            }
            0x800D5638 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800D563C;
            }
            0x800D563C => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D5678 } else { 0x800D5648 };
            }
            0x800D5648 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x0000004C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D5664 } else { 0x800D5660 };
            }
            0x800D5660 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D5664;
            }
            0x800D5664 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D56FC } else { 0x800D5670 };
                if b_taken { return; }
            }
            0x800D5670 => {
                p.cycles += 2;
                p.pc = 0x800D56A0;
            }
            0x800D5678 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000048));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D5694 } else { 0x800D5690 };
            }
            0x800D5690 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D5694;
            }
            0x800D5694 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D56FC } else { 0x800D56A0 };
                if b_taken { return; }
            }
            0x800D56A0 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x00000048));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x0000004C));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D56C0 } else { 0x800D56BC };
            }
            0x800D56BC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D56C0;
            }
            0x800D56C0 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800D56D0 } else { 0x800D56CC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d56cc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D56CC => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800D56D0;
            }
            0x800D56D0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D56EC } else { 0x800D56DC };
            }
            0x800D56DC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x0000004C));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800D570C;
            }
            0x800D56EC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000048));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800D570C;
            }
            0x800D56FC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000044));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800D570C;
            }
            0x800D570C => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D5718 } else { 0x800D5714 };
            }
            0x800D5714 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D5718;
            }
            0x800D5718 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 100 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D5884 } else { 0x800D5728 };
                if b_taken { return; }
            }
            0x800D5728 => {
                p.cycles += 10;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000050));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000054));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x00000058));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x800D5754 } else { 0x800D5750 };
            }
            0x800D5750 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x800D5754;
            }
            0x800D5754 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D5764 } else { 0x800D5760 };
            }
            0x800D5760 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D5764;
            }
            0x800D5764 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800D5774 } else { 0x800D5770 };
            }
            0x800D5770 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800D5774;
            }
            0x800D5774 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D57B0 } else { 0x800D5780 };
            }
            0x800D5780 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000058));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D579C } else { 0x800D5798 };
            }
            0x800D5798 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D579C;
            }
            0x800D579C => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D5858 } else { 0x800D57A8 };
                if b_taken { return; }
            }
            0x800D57A8 => {
                p.cycles += 2;
                p.pc = 0x800D57D8;
                return;
            }
            0x800D57B0 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000054));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D57CC } else { 0x800D57C8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d57c8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D57C8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D57CC;
            }
            0x800D57CC => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D5858 } else { 0x800D57D8 };
            }
            0x800D57D8 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x00000054));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000058));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D57F8 } else { 0x800D57F4 };
            }
            0x800D57F4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D57F8;
            }
            0x800D57F8 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800D5808 } else { 0x800D5804 };
            }
            0x800D5804 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800D5808;
            }
            0x800D5808 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D5824 } else { 0x800D5814 };
            }
            0x800D5814 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000058));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800D5834;
            }
            0x800D5824 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000054));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800D5834;
            }
            0x800D5834 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D5840 } else { 0x800D583C };
            }
            0x800D583C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D5840;
            }
            0x800D5840 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 100 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D5884 } else { 0x800D5850 };
            }
            0x800D5850 => {
                p.cycles += 2;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = 0x800D5890;
            }
            0x800D5858 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000050));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D5874 } else { 0x800D5870 };
            }
            0x800D5870 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800D5874;
            }
            0x800D5874 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 100 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D588C } else { 0x800D5884 };
            }
            0x800D5884 => {
                p.cycles += 2;
                p.r[31] = 0x800D588C;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D58BC;
                return;
            }
            0x800D588C => {
                p.cycles += 1;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = 0x800D5890;
            }
            0x800D5890 => {
                p.cycles += 3;
                p.r[2] = if (p.r[17] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = p.r[18].wrapping_add(0x000000C4);
                p.pc = if b_taken { 0x800D55BC } else { 0x800D589C };
                if b_taken { return; }
            }
            0x800D589C => {
                p.cycles += 8;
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
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d58bc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D58BC => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[31] = 0x800D58E4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x800D5560;
                return;
            }
            0x800D58E4 => {
                p.cycles += 5;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D5AC8 } else { 0x800D58F8 };
                if b_taken { return; }
            }
            0x800D58F8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000004)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D5AC8 } else { 0x800D5908 };
                if b_taken { return; }
            }
            0x800D5908 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[20] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800D5AC8 } else { 0x800D5918 };
                if b_taken { return; }
            }
            0x800D5918 => {
                p.cycles += 9;
                p.r[19] = p.r[16].wrapping_add(0x00000002);
                p.r[18] = p.r[16].wrapping_add(0x00000008);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[16].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[2] = 0u32 | 0x1E;
                p.w16(p.r[16].wrapping_add(0x0000000A), 0u32 as u16);
                p.w8(p.r[16].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000002), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000004), 0u32 as u8);
                p.pc = 0x800D593C;
            }
            0x800D593C => {
                p.cycles += 2;
                p.r[31] = 0x800D5944;
                p.r[17] = p.r[19].wrapping_add(0x00000018);
                p.pc = 0x80138888;
                return;
            }
            0x800D5944 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 9) as u32;
                p.r[2] = if (p.r[2] as i32) < 21 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D5964 } else { 0x800D5954 };
            }
            0x800D5954 => {
                p.cycles += 2;
                p.r[31] = 0x800D595C;
                p.pc = 0x80138888;
                return;
            }
            0x800D595C => {
                p.cycles += 2;
                p.r[2] = p.r[2] >> 9;
                p.pc = 0x800D5968;
            }
            0x800D5964 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x14;
                p.pc = 0x800D5968;
            }
            0x800D5968 => {
                p.cycles += 3;
                p.w16(p.r[17].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[31] = 0x800D5974;
                p.pc = 0x80138888;
                return;
            }
            0x800D5974 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D5980 } else { 0x800D597C };
            }
            0x800D597C => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000007);
                p.pc = 0x800D5980;
            }
            0x800D5980 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.w16(p.r[18].wrapping_add(0x0000009C), p.r[2] as u16);
                p.r[31] = 0x800D5990;
                p.pc = 0x80138888;
                return;
            }
            0x800D5990 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800D599C } else { 0x800D5998 };
            }
            0x800D5998 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000007);
                p.pc = 0x800D599C;
            }
            0x800D599C => {
                p.cycles += 6;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.w16(p.r[18].wrapping_add(0x0000009E), p.r[2] as u16);
                p.r[2] = 0u32 | 0xFFF;
                p.w16(p.r[18].wrapping_add(0x000000A0), p.r[2] as u16);
                p.r[31] = 0x800D59B4;
                p.pc = 0x80138888;
                return;
            }
            0x800D59B4 => {
                p.cycles += 11;
                p.r[2] = ((p.r[2] as i32) >> 9) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000014);
                p.w16(p.r[19].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[19] = p.r[19].wrapping_add(0x00000002);
                p.r[18] = p.r[18].wrapping_add(0x00000008);
                p.r[2] = p.r[16].wrapping_add(p.r[20]);
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.w8(p.r[2].wrapping_add(0x00000005), 0u32 as u8);
                p.r[2] = if (p.r[20] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x800D593C } else { 0x800D59E0 };
                if p.cycles >= p.next_event { return; }
            }
            0x800D59E0 => {
                p.cycles += 2;
                let b_taken = p.r[21] == p.r[2];
                p.r[3] = 0u32 | 0x3;
                p.pc = if b_taken { 0x800D5A60 } else { 0x800D59E8 };
                if b_taken { return; }
            }
            0x800D59E8 => {
                p.cycles += 3;
                p.r[2] = if (p.r[21] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800D5A04 } else { 0x800D59F4 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d59f4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D59F4 => {
                p.cycles += 2;
                let b_taken = p.r[21] == p.r[2];
                p.pc = if b_taken { 0x800D5A1C } else { 0x800D59FC };
            }
            0x800D59FC => {
                p.cycles += 2;
                p.pc = 0x800D5AB4;
            }
            0x800D5A04 => {
                p.cycles += 2;
                let b_taken = p.r[21] == p.r[3];
                p.r[2] = 0u32 | 0x4;
                p.pc = if b_taken { 0x800D5A74 } else { 0x800D5A0C };
            }
            0x800D5A0C => {
                p.cycles += 2;
                let b_taken = p.r[21] == p.r[2];
                p.r[2] = 0u32.wrapping_add(0xFFFFFFF9);
                p.pc = if b_taken { 0x800D5A98 } else { 0x800D5A14 };
            }
            0x800D5A14 => {
                p.cycles += 2;
                p.pc = 0x800D5AB4;
            }
            0x800D5A1C => {
                p.cycles += 2;
                p.r[31] = 0x800D5A24;
                p.pc = 0x80138888;
                return;
            }
            0x800D5A24 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x7;
                p.pc = if b_taken { 0x800D5A3C } else { 0x800D5A30 };
            }
            0x800D5A30 => {
                p.cycles += 3;
                p.w16(p.r[16].wrapping_add(0x0000007C), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFF9);
                p.pc = 0x800D5A48;
            }
            0x800D5A3C => {
                p.cycles += 3;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFF9);
                p.w16(p.r[16].wrapping_add(0x0000007C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x7;
                p.pc = 0x800D5A48;
            }
            0x800D5A48 => {
                p.cycles += 6;
                p.w16(p.r[16].wrapping_add(0x00000084), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x0000007E), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000080), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000086), 0u32 as u16);
                p.pc = 0x800D5AB0;
            }
            0x800D5A60 => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0x7;
                p.w16(p.r[16].wrapping_add(0x0000007C), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000007E), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFF9);
                p.pc = 0x800D5AA4;
            }
            0x800D5A74 => {
                p.cycles += 9;
                p.r[2] = 0u32 | 0x7;
                p.w16(p.r[16].wrapping_add(0x0000007C), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFF9);
                p.w16(p.r[16].wrapping_add(0x0000007E), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000080), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000084), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x00000086), 0u32 as u16);
                p.pc = 0x800D5AB0;
            }
            0x800D5A98 => {
                p.cycles += 3;
                p.w16(p.r[16].wrapping_add(0x0000007C), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000007E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x7;
                p.pc = 0x800D5AA4;
            }
            0x800D5AA4 => {
                p.cycles += 3;
                p.w16(p.r[16].wrapping_add(0x00000080), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000084), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000086), p.r[2] as u16);
                p.pc = 0x800D5AB0;
            }
            0x800D5AB0 => {
                p.cycles += 1;
                p.w16(p.r[16].wrapping_add(0x00000088), 0u32 as u16);
                p.pc = 0x800D5AB4;
            }
            0x800D5AB4 => {
                p.cycles += 5;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x0000000C)) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800D5AC8;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x800F20C8;
                return;
            }
            0x800D5AC8 => {
                p.cycles += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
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
            0x800D5AF0 => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[23]);
                p.r[23] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.pc = 0x800D5B1C;
            }
            0x800D5B1C => {
                p.cycles += 2;
                p.r[31] = 0x800D5B24;
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.pc = 0x800D5560;
                return;
            }
            0x800D5B24 => {
                p.cycles += 5;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D5F14 } else { 0x800D5B38 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d5b38(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D5B38 => {
                p.cycles += 14;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000003)) as u32;
                                p.r[3] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < 5 { 1 } else { 0 };
                p.w8(p.r[17].wrapping_add(0x00000003), p.r[3] as u8);
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x5;
                p.pc = if b_taken { 0x800D5B74 } else { 0x800D5B70 };
            }
            0x800D5B70 => {
                p.cycles += 1;
                p.w8(p.r[17].wrapping_add(0x00000003), p.r[2] as u8);
                p.pc = 0x800D5B74;
            }
            0x800D5B74 => {
                p.cycles += 5;
                p.r[22] = 0u32 | 0x1;
                p.r[21] = p.r[17].wrapping_add(0x00000001);
                p.r[19] = 0u32 | 0x44;
                p.r[20] = p.r[17].wrapping_add(0x00000004);
                p.r[18] = p.r[17].wrapping_add(0x00000002);
                p.pc = 0x800D5B88;
            }
            0x800D5B88 => {
                p.cycles += 2;
                p.r[31] = 0x800D5B90;
                p.pc = 0x80138888;
                return;
            }
            0x800D5B90 => {
                p.cycles += 7;
                p.r[3] = p.r8(p.r[17].wrapping_add(0x00000003)) as u32;
                                p.r[3] = p.r[3] << 24;
                p.r[3] = ((p.r[3] as i32) >> 24) as u32;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800D5BB0 } else { 0x800D5BAC };
            }
            0x800D5BAC => {
                p.cycles += 1;
                p.on_break(0x800D5BAC);
                return;
            }
            0x800D5BB0 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800D5BC8 } else { 0x800D5BBC };
            }
            0x800D5BBC => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800D5BC8 } else { 0x800D5BC4 };
            }
            0x800D5BC4 => {
                p.cycles += 1;
                p.on_break(0x800D5BC4);
                return;
            }
            0x800D5BC8 => {
                p.cycles += 4;
                p.r[3] = p.hi;
                                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800D5C38 } else { 0x800D5BD8 };
            }
            0x800D5BD8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(p.r[19]);
                p.pc = if b_taken { 0x800D5C38 } else { 0x800D5BE8 };
            }
            0x800D5BE8 => {
                p.cycles += 4;
                p.r[5] = 0u32 | 0x51;
                p.r[6] = 0u32 | 0x51;
                p.r[31] = 0x800D5BF8;
                p.r[7] = 0u32 | 0x147;
                p.pc = 0x8010BDE8;
                return;
            }
            0x800D5BF8 => {
                p.cycles += 7;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(0x000000A0);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = 0x800D5C14;
                p.pc = 0x80138888;
                return;
            }
            0x800D5C14 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800D5C30 } else { 0x800D5C20 };
            }
            0x800D5C20 => {
                p.cycles += 2;
                p.r[31] = 0x800D5C28;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011160C;
                return;
            }
            0x800D5C28 => {
                p.cycles += 2;
                p.pc = 0x800D5C38;
            }
            0x800D5C30 => {
                p.cycles += 2;
                p.r[31] = 0x800D5C38;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801116E0;
                return;
            }
            0x800D5C38 => {
                p.cycles += 8;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000E)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x800D5CB0 } else { 0x800D5C58 };
                if b_taken { return; }
            }
            0x800D5C58 => {
                p.cycles += 19;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000018)) as u32;
                p.r[5] = p.r[17].wrapping_add(p.r[19]);
                p.r[2] = 0u32 | 0x14;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0u32 | 0xC8;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.r[7] = p.r[22] << 3;
                p.r[6] = p.r[7].wrapping_add(0x0000009C);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.r[4] = p.r32(p.r[20].wrapping_add(0x00000024));
                p.r[6] = p.r[17].wrapping_add(p.r[6]);
                p.r[7] = p.r[7].wrapping_add(0x00000074);
                p.r[31] = 0x800D5CA4;
                p.r[7] = p.r[17].wrapping_add(p.r[7]);
                p.pc = 0x8014B820;
                return;
            }
            0x800D5CA4 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000024));
                                p.w8(p.r[2].wrapping_add(0x00000012), 0u32 as u8);
                p.pc = 0x800D5CB0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d5cb0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D5CB0 => {
                p.cycles += 13;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x0000000E)) as u32;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000018)) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[4] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x800D5DE0 } else { 0x800D5CE4 };
            }
            0x800D5CE4 => {
                p.cycles += 14;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x0000000E)) as u32;
                p.r[4] = p.r16(p.r[18].wrapping_add(0x00000018)) as u32;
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
                p.pc = if b_taken { 0x800D5DE0 } else { 0x800D5D1C };
            }
            0x800D5D1C => {
                p.cycles += 2;
                p.r[31] = 0x800D5D24;
                p.pc = 0x80138888;
                return;
            }
            0x800D5D24 => {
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
                p.r[4] = p.r[17].wrapping_add(p.r[19]);
                p.pc = if b_taken { 0x800D5D68 } else { 0x800D5D4C };
            }
            0x800D5D4C => {
                p.cycles += 4;
                p.r[5] = 0u32 | 0x51;
                p.r[6] = 0u32 | 0x51;
                p.r[31] = 0x800D5D5C;
                p.r[7] = 0u32 | 0x147;
                p.pc = 0x8010BDE8;
                return;
            }
            0x800D5D5C => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800D5D68;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801117B4;
                return;
            }
            0x800D5D68 => {
                p.cycles += 2;
                p.r[31] = 0x800D5D70;
                p.pc = 0x800D1C18;
                return;
            }
            0x800D5D70 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(p.r[19]);
                p.pc = if b_taken { 0x800D5D88 } else { 0x800D5D78 };
            }
            0x800D5D78 => {
                p.cycles += 2;
                p.r[31] = 0x800D5D80;
                p.r[4] = p.r[17].wrapping_add(p.r[19]);
                p.pc = 0x800D3550;
                return;
            }
            0x800D5D80 => {
                p.cycles += 2;
                p.pc = 0x800D5D90;
            }
            0x800D5D88 => {
                p.cycles += 2;
                p.r[31] = 0x800D5D90;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x800D5D90 => {
                p.cycles += 2;
                p.r[31] = 0x800D5D98;
                p.pc = 0x800D3590;
                return;
            }
            0x800D5D98 => {
                p.cycles += 2;
                p.r[31] = 0x800D5DA0;
                p.r[16] = p.r[2] >> 1;
                p.pc = 0x800D35A0;
                return;
            }
            0x800D5DA0 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x4;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800D5DB4;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x800D5DB4 => {
                p.cycles += 2;
                p.r[31] = 0x800D5DBC;
                p.pc = 0x800D3590;
                return;
            }
            0x800D5DBC => {
                p.cycles += 2;
                p.r[31] = 0x800D5DC4;
                p.r[16] = p.r[2] >> 1;
                p.pc = 0x800D35A0;
                return;
            }
            0x800D5DC4 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x13;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800D5DD8;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x800D5DD8 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[21].wrapping_add(0x00000005), p.r[2] as u8);
                p.pc = 0x800D5DE0;
            }
            0x800D5DE0 => {
                p.cycles += 7;
                p.r[21] = p.r[21].wrapping_add(0x00000001);
                p.r[19] = p.r[19].wrapping_add(0x0000000C);
                p.r[20] = p.r[20].wrapping_add(0x00000004);
                p.r[22] = p.r[22].wrapping_add(0x00000001);
                p.r[2] = if (p.r[22] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = p.r[18].wrapping_add(0x00000002);
                p.pc = if b_taken { 0x800D5B88 } else { 0x800D5DFC };
                if b_taken { return; }
            }
            0x800D5DFC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000006)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D5EAC } else { 0x800D5E0C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d5e0c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800D5E0C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0x00000044);
                p.pc = if b_taken { 0x800D5EAC } else { 0x800D5E1C };
            }
            0x800D5E1C => {
                p.cycles += 4;
                p.r[5] = 0u32 | 0x147;
                p.r[6] = 0u32 | 0x147;
                p.r[31] = 0x800D5E2C;
                p.r[7] = 0u32 | 0x37;
                p.pc = 0x8010BDE8;
                return;
            }
            0x800D5E2C => {
                p.cycles += 8;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFE70);
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = 0x800D5E4C;
                p.pc = 0x801117B4;
                return;
            }
            0x800D5E4C => {
                p.cycles += 5;
                p.r[4] = p.r[17].wrapping_add(0x00000050);
                p.r[5] = 0u32 | 0x147;
                p.r[6] = 0u32 | 0x147;
                p.r[31] = 0x800D5E60;
                p.r[7] = 0u32 | 0x37;
                p.pc = 0x8010BDE8;
                return;
            }
            0x800D5E60 => {
                p.cycles += 8;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFE70);
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = 0x800D5E80;
                p.pc = 0x801117B4;
                return;
            }
            0x800D5E80 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x3;
                p.r[5] = 0u32 | 0xFF;
                p.r[6] = 0u32 | 0xC8;
                p.r[31] = 0x800D5E94;
                p.r[7] = 0u32 | 0xC8;
                p.pc = 0x800DC45C;
                return;
            }
            0x800D5E94 => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0xFA5;
                p.r[5] = p.r[23].wrapping_add(0u32);
                p.r[31] = 0x800D5EA4;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80124384;
                return;
            }
            0x800D5EA4 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[17].wrapping_add(0x00000004), p.r[2] as u8);
                p.pc = 0x800D5EAC;
            }
            0x800D5EAC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000006)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D5F14 } else { 0x800D5EBC };
            }
            0x800D5EBC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800D5F14 } else { 0x800D5ECC };
            }
            0x800D5ECC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D5EEC } else { 0x800D5EDC };
            }
            0x800D5EDC => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000014);
                p.w8(p.r[17].wrapping_add(0x00000002), p.r[2] as u8);
                p.pc = 0x800D5EEC;
            }
            0x800D5EEC => {
                p.cycles += 9;
                p.r[3] = p.r8(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r[3] << 24;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = ((p.r[3] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D5F14 } else { 0x800D5F10 };
            }
            0x800D5F10 => {
                p.cycles += 1;
                p.w8(p.r[17].wrapping_add(0x00000001), 0u32 as u8);
                p.pc = 0x800D5F14;
            }
            0x800D5F14 => {
                p.cycles += 4;
                p.r[23] = p.r[23].wrapping_add(0x00000001);
                p.r[2] = if (p.r[23] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800D5B1C } else { 0x800D5F24 };
                if b_taken { return; }
            }
            0x800D5F24 => {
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
            0x800D5F54 => {
                p.cycles += 16;
                p.r[2] = 0u32 | 0x1;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002DCD), p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002DD8), p.r[4]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002DDC), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002DE0), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002DE4), p.r[2]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800D5F94 => {
                p.cycles += 8;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002DD8));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x801B0000;
                p.r[16] = p.r[16].wrapping_add(0x00002DCC);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.pc = if b_taken { 0x800D612C } else { 0x800D5FB4 };
                if b_taken { return; }
            }
            0x800D5FB4 => {
                p.cycles += 13;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[16].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = 0u32 | 0x1E;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002DD2), 0u32 as u16);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002DCF), p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002DCE), 0u32 as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002DD0), 0u32 as u8);
                p.r[31] = 0x800D5FE8;
                p.pc = 0x80138888;
                return;
            }
            0x800D5FE8 => {
                p.cycles += 6;
                p.r[2] = ((p.r[2] as i32) >> 9) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000014);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002DD6), p.r[2] as u16);
                p.r[31] = 0x800D6000;
                p.pc = 0x80138888;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

