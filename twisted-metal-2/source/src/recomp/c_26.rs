// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800F56E0 {
        if v_pc >= 0x800F4BE8 && v_pc <= 0x800F4D54 { f_800f4be8(p); return; }
        if v_pc >= 0x800F4D5C && v_pc <= 0x800F4E54 { f_800f4d5c(p); return; }
        if v_pc >= 0x800F4E64 && v_pc <= 0x800F4F88 { f_800f4e64(p); return; }
        if v_pc >= 0x800F4FB0 && v_pc <= 0x800F5120 { f_800f4fb0(p); return; }
        if v_pc >= 0x800F5130 && v_pc <= 0x800F5248 { f_800f5130(p); return; }
        if v_pc >= 0x800F5260 && v_pc <= 0x800F53A8 { f_800f5260(p); return; }
        if v_pc >= 0x800F53B8 && v_pc <= 0x800F55EC { f_800f53b8(p); return; }
        if v_pc >= 0x800F55F4 && v_pc <= 0x800F56D8 { f_800f55f4(p); return; }
    } else {
        if v_pc >= 0x800F56E0 && v_pc <= 0x800F580C { f_800f56e0(p); return; }
        if v_pc >= 0x800F5810 && v_pc <= 0x800F5930 { f_800f5810(p); return; }
        if v_pc >= 0x800F593C && v_pc <= 0x800F5A94 { f_800f593c(p); return; }
        if v_pc >= 0x800F5AA4 && v_pc <= 0x800F5BD0 { f_800f5aa4(p); return; }
        if v_pc >= 0x800F5BDC && v_pc <= 0x800F5D5C { f_800f5bdc(p); return; }
        if v_pc >= 0x800F5D68 && v_pc <= 0x800F5FA0 { f_800f5d68(p); return; }
        if v_pc >= 0x800F5FB0 && v_pc <= 0x800F623C { f_800f5fb0(p); return; }
        if v_pc >= 0x800F6250 && v_pc <= 0x800F6464 { f_800f6250(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800f4be8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F4BE8 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[5] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                p.r[31] = 0x800F4BF8;
                p.pc = 0x8011D280;
                return;
            }
            0x800F4BF8 => {
                p.cycles += 8;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = p.r[16].wrapping_add(0x00000038);
                p.r[2] = p.r[18] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x800F4C18;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x800E5628;
                return;
            }
            0x800F4C18 => {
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
            0x800F4C34 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = if b_taken { 0x800F4C54 } else { 0x800F4C48 };
            }
            0x800F4C48 => {
                p.cycles += 3;
                p.r[16] = p.r32(p.r[4].wrapping_add(0x00000810));
                p.r[3] = p.r[4].wrapping_add(0x000006DC);
                p.pc = 0x800F4C5C;
            }
            0x800F4C54 => {
                p.cycles += 2;
                p.r[16] = p.r32(p.r[4].wrapping_add(0x00000850));
                p.r[3] = p.r[4].wrapping_add(0x0000071C);
                p.pc = 0x800F4C5C;
            }
            0x800F4C5C => {
                p.cycles += 5;
                p.w8(p.r[16].wrapping_add(0x00000001), 0u32 as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800F4C80 } else { 0x800F4C70 };
            }
            0x800F4C70 => {
                p.cycles += 4;
                p.w8(p.r[16].wrapping_add(0x00000002), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000006), p.r[2] as u8);
                p.pc = 0x800F4CAC;
            }
            0x800F4C80 => {
                p.cycles += 9;
                p.w8(p.r[16].wrapping_add(0x00000000), 0u32 as u8);
                p.r[4] = p.r16(p.r[16].wrapping_add(0x0000000E)) as u32;
                p.r[5] = p.r32(p.r[3].wrapping_add(0x00000034));
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r[4] << 16;
                p.r[5] = p.r[5] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[31] = 0x800F4CA4;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x800F5D20;
                return;
            }
            0x800F4CA4 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.pc = 0x800F4CAC;
            }
            0x800F4CAC => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800F4CC0 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[21]);
                p.r[21] = p.r[5].wrapping_add(0u32);
                p.r[2] = p.r[21] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.pc = if b_taken { 0x800F4D08 } else { 0x800F4CF4 };
            }
            0x800F4CF4 => {
                p.cycles += 5;
                p.r[17] = p.r32(p.r[18].wrapping_add(0x00000810));
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[22] = p.r[18].wrapping_add(0x0000014C);
                p.r[19] = p.r[18].wrapping_add(0x000006DC);
                p.pc = 0x800F4D18;
            }
            0x800F4D08 => {
                p.cycles += 4;
                p.r[17] = p.r32(p.r[18].wrapping_add(0x00000850));
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000006)) as u32;
                p.r[22] = p.r[18].wrapping_add(0x000004FC);
                p.r[19] = p.r[18].wrapping_add(0x0000071C);
                p.pc = 0x800F4D18;
            }
            0x800F4D18 => {
                p.cycles += 6;
                p.r[2] = p.r[2] << 16;
                p.r[20] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[21] & 0xFF;
                p.pc = if b_taken { 0x800F546C } else { 0x800F4D30 };
                if b_taken { return; }
            }
            0x800F4D30 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x39;
                p.pc = if b_taken { 0x800F4D44 } else { 0x800F4D38 };
            }
            0x800F4D38 => {
                p.cycles += 3;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x800F4D88;
                return;
            }
            0x800F4D44 => {
                p.cycles += 2;
                p.r[31] = 0x800F4D4C;
                p.pc = 0x800D1C18;
                return;
            }
            0x800F4D4C => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[19].wrapping_add(0x00000020);
                p.pc = if b_taken { 0x800F4D64 } else { 0x800F4D54 };
                if b_taken { return; }
            }
            0x800F4D54 => {
                p.cycles += 2;
                p.r[31] = 0x800F4D5C;
                p.r[4] = p.r[19].wrapping_add(0x00000020);
                p.pc = 0x800D3550;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f4d5c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F4D5C => {
                p.cycles += 2;
                p.pc = 0x800F4D6C;
            }
            0x800F4D64 => {
                p.cycles += 2;
                p.r[31] = 0x800F4D6C;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x800F4D6C => {
                p.cycles += 2;
                p.r[31] = 0x800F4D74;
                p.pc = 0x800D3590;
                return;
            }
            0x800F4D74 => {
                p.cycles += 2;
                p.r[31] = 0x800F4D7C;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x800F4D7C => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x39;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800F4D88;
            }
            0x800F4D88 => {
                p.cycles += 2;
                p.r[31] = 0x800F4D90;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x800F4D90 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000006)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F4F0C } else { 0x800F4DA0 };
                if b_taken { return; }
            }
            0x800F4DA0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F4DD8 } else { 0x800F4DB0 };
            }
            0x800F4DB0 => {
                p.cycles += 8;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = p.r[22].wrapping_add(0u32);
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F4DD0;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x800F59A4;
                return;
            }
            0x800F4DD0 => {
                p.cycles += 2;
                p.pc = 0x800F4DE0;
            }
            0x800F4DD8 => {
                p.cycles += 2;
                p.r[31] = 0x800F4DE0;
                p.r[5] = p.r[21] & 0xFF;
                p.pc = 0x800F5498;
                return;
            }
            0x800F4DE0 => {
                p.cycles += 2;
                p.r[31] = 0x800F4DE8;
                p.pc = 0x80115224;
                return;
            }
            0x800F4DE8 => {
                p.cycles += 4;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = if (p.r[2] as i32) < -681 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800F4E4C } else { 0x800F4DF8 };
            }
            0x800F4DF8 => {
                p.cycles += 2;
                p.r[31] = 0x800F4E00;
                p.pc = 0x8015531C;
                return;
            }
            0x800F4E00 => {
                p.cycles += 10;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r[2] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[5] = p.r[5].wrapping_sub(p.r[3]);
                p.r[31] = 0x800F4E28;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800F4E28 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = if (p.r[2] as i32) < -682 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFD56);
                p.pc = if b_taken { 0x800F4E40 } else { 0x800F4E3C };
            }
            0x800F4E3C => {
                p.cycles += 1;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x800F4E40;
            }
            0x800F4E40 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[31] = 0x800F4E4C;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011526C;
                return;
            }
            0x800F4E4C => {
                p.cycles += 2;
                p.r[31] = 0x800F4E54;
                p.pc = 0x80115218;
                return;
            }
            0x800F4E54 => {
                p.cycles += 4;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = if (p.r[2] as i32) < 910 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800F4EBC } else { 0x800F4E64 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f4e64(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F4E64 => {
                p.cycles += 2;
                p.r[31] = 0x800F4E6C;
                p.pc = 0x8015531C;
                return;
            }
            0x800F4E6C => {
                p.cycles += 10;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[5] = p.r[5].wrapping_add(p.r[3]);
                p.r[31] = 0x800F4E94;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800F4E94 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = if (p.r[2] as i32) < 911 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x38E;
                p.pc = if b_taken { 0x800F4EAC } else { 0x800F4EA8 };
            }
            0x800F4EA8 => {
                p.cycles += 1;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x800F4EAC;
            }
            0x800F4EAC => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[31] = 0x800F4EB8;
                p.pc = 0x80115230;
                return;
            }
            0x800F4EB8 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = 0x800F4EBC;
            }
            0x800F4EBC => {
                p.cycles += 3;
                p.r[2] = p.r[16] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] & 0xFF;
                p.pc = if b_taken { 0x800F546C } else { 0x800F4EC8 };
                if b_taken { return; }
            }
            0x800F4EC8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F546C } else { 0x800F4ED0 };
                if b_taken { return; }
            }
            0x800F4ED0 => {
                p.cycles += 5;
                p.w8(p.r[17].wrapping_add(0x00000006), 0u32 as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800F4EFC } else { 0x800F4EE4 };
            }
            0x800F4EE4 => {
                p.cycles += 6;
                p.w8(p.r[17].wrapping_add(0x00000008), p.r[2] as u8);
                p.w8(p.r[17].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[17].wrapping_add(0x00000009), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x0000000A), 0u32 as u8);
                p.pc = 0x800F546C;
                return;
            }
            0x800F4EFC => {
                p.cycles += 4;
                p.w8(p.r[17].wrapping_add(0x00000008), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000009), p.r[2] as u8);
                p.pc = 0x800F546C;
                return;
            }
            0x800F4F0C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000008)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F5338 } else { 0x800F4F1C };
                if b_taken { return; }
            }
            0x800F4F1C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000003)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F500C } else { 0x800F4F2C };
                if b_taken { return; }
            }
            0x800F4F2C => {
                p.cycles += 2;
                p.r[31] = 0x800F4F34;
                p.pc = 0x80115218;
                return;
            }
            0x800F4F34 => {
                p.cycles += 4;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = if (p.r[2] as i32) < 569 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F4F6C } else { 0x800F4F44 };
            }
            0x800F4F44 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F4F6C } else { 0x800F4F54 };
            }
            0x800F4F54 => {
                p.cycles += 6;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F4F6C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x800F4A58;
                return;
            }
            0x800F4F6C => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = if (p.r[2] as i32) < 114 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F5000 } else { 0x800F4F80 };
                if b_taken { return; }
            }
            0x800F4F80 => {
                p.cycles += 2;
                p.r[31] = 0x800F4F88;
                p.pc = 0x8015531C;
                return;
            }
            0x800F4F88 => {
                p.cycles += 10;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r[2] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.r[5] = p.r[5].wrapping_sub(p.r[3]);
                p.r[31] = 0x800F4FB0;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.pc = 0x80156ABC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f4fb0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F4FB0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = if (p.r[2] as i32) < 113 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x71;
                p.pc = if b_taken { 0x800F4FC8 } else { 0x800F4FC4 };
            }
            0x800F4FC4 => {
                p.cycles += 1;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x800F4FC8;
            }
            0x800F4FC8 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[31] = 0x800F4FD4;
                p.pc = 0x80115230;
                return;
            }
            0x800F4FD4 => {
                p.cycles += 9;
                p.r[5] = p.r[22].wrapping_add(0u32);
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F4FF8;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x800F59A4;
                return;
            }
            0x800F4FF8 => {
                p.cycles += 2;
                p.pc = 0x800F546C;
                return;
            }
            0x800F5000 => {
                p.cycles += 3;
                p.w8(p.r[17].wrapping_add(0x00000003), 0u32 as u8);
                p.pc = 0x800F546C;
                return;
            }
            0x800F500C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F5118 } else { 0x800F501C };
            }
            0x800F501C => {
                p.cycles += 2;
                p.r[31] = 0x800F5024;
                p.pc = 0x80115218;
                return;
            }
            0x800F5024 => {
                p.cycles += 4;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = if (p.r[2] as i32) < 569 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F505C } else { 0x800F5034 };
            }
            0x800F5034 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F505C } else { 0x800F5044 };
            }
            0x800F5044 => {
                p.cycles += 6;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F505C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x800F4A58;
                return;
            }
            0x800F505C => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = if (p.r[2] as i32) < 114 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[22].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F546C } else { 0x800F5070 };
                if b_taken { return; }
            }
            0x800F5070 => {
                p.cycles += 8;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F5090;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x800F59A4;
                return;
            }
            0x800F5090 => {
                p.cycles += 2;
                p.r[31] = 0x800F5098;
                p.pc = 0x8015531C;
                return;
            }
            0x800F5098 => {
                p.cycles += 10;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r[2] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.r[5] = p.r[5].wrapping_sub(p.r[3]);
                p.r[31] = 0x800F50C0;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800F50C0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = if (p.r[2] as i32) < 113 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x71;
                p.pc = if b_taken { 0x800F5260 } else { 0x800F50D4 };
                if b_taken { return; }
            }
            0x800F50D4 => {
                p.cycles += 12;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[17].wrapping_add(0x00000008), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000009), p.r[2] as u8);
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[6] = 0u32 | 0x1;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800F5104;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x800F5D20;
                return;
            }
            0x800F5104 => {
                p.cycles += 5;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w16(p.r[17].wrapping_add(0x0000000E), p.r[2] as u16);
                p.w8(p.r[17].wrapping_add(0x00000007), 0u32 as u8);
                p.pc = 0x800F5260;
                return;
            }
            0x800F5118 => {
                p.cycles += 2;
                p.r[31] = 0x800F5120;
                p.pc = 0x80115218;
                return;
            }
            0x800F5120 => {
                p.cycles += 4;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = if (p.r[2] as i32) < 569 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F5158 } else { 0x800F5130 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f5130(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F5130 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F5158 } else { 0x800F5140 };
            }
            0x800F5140 => {
                p.cycles += 6;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F5158;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x800F4A58;
                return;
            }
            0x800F5158 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = if (p.r[2] as i32) < 910 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F5274 } else { 0x800F516C };
                if b_taken { return; }
            }
            0x800F516C => {
                p.cycles += 8;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = p.r[22].wrapping_add(0u32);
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F518C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x800F59A4;
                return;
            }
            0x800F518C => {
                p.cycles += 2;
                p.r[31] = 0x800F5194;
                p.pc = 0x8015531C;
                return;
            }
            0x800F5194 => {
                p.cycles += 10;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r[2] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[3]);
                p.r[31] = 0x800F51BC;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800F51BC => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = if (p.r[2] as i32) < 911 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x38E;
                p.pc = if b_taken { 0x800F5260 } else { 0x800F51D0 };
                if b_taken { return; }
            }
            0x800F51D0 => {
                p.cycles += 4;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r[21] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x2;
                p.pc = if b_taken { 0x800F51EC } else { 0x800F51E0 };
            }
            0x800F51E0 => {
                p.cycles += 3;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x800F5230;
            }
            0x800F51EC => {
                p.cycles += 2;
                p.r[31] = 0x800F51F4;
                p.pc = 0x800D1C18;
                return;
            }
            0x800F51F4 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[19].wrapping_add(0x00000020);
                p.pc = if b_taken { 0x800F520C } else { 0x800F51FC };
            }
            0x800F51FC => {
                p.cycles += 2;
                p.r[31] = 0x800F5204;
                p.r[4] = p.r[19].wrapping_add(0x00000020);
                p.pc = 0x800D3550;
                return;
            }
            0x800F5204 => {
                p.cycles += 2;
                p.pc = 0x800F5214;
            }
            0x800F520C => {
                p.cycles += 2;
                p.r[31] = 0x800F5214;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x800F5214 => {
                p.cycles += 2;
                p.r[31] = 0x800F521C;
                p.pc = 0x800D3590;
                return;
            }
            0x800F521C => {
                p.cycles += 2;
                p.r[31] = 0x800F5224;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x800F5224 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x2;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800F5230;
            }
            0x800F5230 => {
                p.cycles += 2;
                p.r[31] = 0x800F5238;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x800F5238 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F5260 } else { 0x800F5248 };
                if b_taken { return; }
            }
            0x800F5248 => {
                p.cycles += 6;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F5260;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x800F4A58;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f5260(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F5260 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[31] = 0x800F526C;
                p.pc = 0x80115230;
                return;
            }
            0x800F526C => {
                p.cycles += 2;
                p.pc = 0x800F546C;
                return;
            }
            0x800F5274 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F5294 } else { 0x800F5284 };
            }
            0x800F5284 => {
                p.cycles += 4;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = p.r[20].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x5;
                p.pc = 0x800F52A0;
            }
            0x800F5294 => {
                p.cycles += 3;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = p.r[20].wrapping_add(0u32);
                p.r[6] = 0u32 | 0xA;
                p.pc = 0x800F52A0;
            }
            0x800F52A0 => {
                p.cycles += 3;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F52AC;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x800F4B74;
                return;
            }
            0x800F52AC => {
                p.cycles += 10;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000C)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[17].wrapping_add(0x0000000C), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000C)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000C)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800F532C } else { 0x800F52D4 };
            }
            0x800F52D4 => {
                p.cycles += 11;
                p.r[16] = 0u32 | 0x1;
                p.w8(p.r[17].wrapping_add(0x00000008), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000009), p.r[16] as u8);
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800F5300;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x800F5D20;
                return;
            }
            0x800F5300 => {
                p.cycles += 5;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w16(p.r[17].wrapping_add(0x0000000E), p.r[2] as u16);
                p.w8(p.r[17].wrapping_add(0x00000007), 0u32 as u8);
                p.r[31] = 0x800F5314;
                p.pc = 0x80138888;
                return;
            }
            0x800F5314 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F546C } else { 0x800F5320 };
                if b_taken { return; }
            }
            0x800F5320 => {
                p.cycles += 3;
                p.w8(p.r[17].wrapping_add(0x0000000A), p.r[16] as u8);
                p.pc = 0x800F546C;
                return;
            }
            0x800F532C => {
                p.cycles += 3;
                p.w8(p.r[17].wrapping_add(0x00000003), p.r[2] as u8);
                p.pc = 0x800F546C;
                return;
            }
            0x800F5338 => {
                p.cycles += 2;
                p.r[31] = 0x800F5340;
                p.pc = 0x80115224;
                return;
            }
            0x800F5340 => {
                p.cycles += 4;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = if (p.r[2] as i32) < 739 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F5390 } else { 0x800F5350 };
            }
            0x800F5350 => {
                p.cycles += 2;
                p.r[31] = 0x800F5358;
                p.pc = 0x8015531C;
                return;
            }
            0x800F5358 => {
                p.cycles += 11;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[31] = 0x800F5384;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800F5384 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[31] = 0x800F5390;
                p.pc = 0x8011526C;
                return;
            }
            0x800F5390 => {
                p.cycles += 2;
                p.r[31] = 0x800F5398;
                p.pc = 0x80115218;
                return;
            }
            0x800F5398 => {
                p.cycles += 4;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = if (p.r[2] as i32) < 569 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F53D0 } else { 0x800F53A8 };
                if b_taken { return; }
            }
            0x800F53A8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F53D0 } else { 0x800F53B8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f53b8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F53B8 => {
                p.cycles += 6;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F53D0;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x800F4A58;
                return;
            }
            0x800F53D0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = if (p.r[2] as i32) < -112 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F5420 } else { 0x800F53E4 };
            }
            0x800F53E4 => {
                p.cycles += 2;
                p.r[31] = 0x800F53EC;
                p.pc = 0x8015531C;
                return;
            }
            0x800F53EC => {
                p.cycles += 10;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r[2] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.r[5] = p.r[5].wrapping_sub(p.r[3]);
                p.r[31] = 0x800F5414;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800F5414 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[31] = 0x800F5420;
                p.pc = 0x80115230;
                return;
            }
            0x800F5420 => {
                p.cycles += 2;
                p.r[31] = 0x800F5428;
                p.pc = 0x80115224;
                return;
            }
            0x800F5428 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 739 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F546C } else { 0x800F5434 };
            }
            0x800F5434 => {
                p.cycles += 2;
                p.r[31] = 0x800F543C;
                p.pc = 0x80115218;
                return;
            }
            0x800F543C => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < -112 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x2E3;
                p.pc = if b_taken { 0x800F546C } else { 0x800F5448 };
            }
            0x800F5448 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x2E3;
                p.r[31] = 0x800F5454;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x8011526C;
                return;
            }
            0x800F5454 => {
                p.cycles += 4;
                p.r[4] = 0u32.wrapping_add(0xFFFFFF8F);
                p.r[2] = 0u32.wrapping_add(0xFFFFFF8F);
                p.r[31] = 0x800F5464;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x80115230;
                return;
            }
            0x800F5464 => {
                p.cycles += 2;
                p.w8(p.r[17].wrapping_add(0x00000002), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000000), 0u32 as u8);
                p.pc = 0x800F546C;
            }
            0x800F546C => {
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
            0x800F5498 => {
                p.cycles += 17;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF78);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[18]);
                p.r[18] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000074), p.r[21]);
                p.r[21] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000007C), p.r[23]);
                p.r[23] = p.r[5].wrapping_add(0u32);
                p.r[2] = p.r[23] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000084), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000080), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000078), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[16]);
                let b_taken = p.r[2] == 0u32;
                p.w8(p.r[29].wrapping_add(0x00000040), 0u32 as u8);
                p.pc = if b_taken { 0x800F54F0 } else { 0x800F54DC };
            }
            0x800F54DC => {
                p.cycles += 5;
                p.r[19] = p.r32(p.r[4].wrapping_add(0x00000810));
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[8] = p.r[4].wrapping_add(0x0000014C);
                p.r[17] = p.r[4].wrapping_add(0x000006DC);
                p.pc = 0x800F5500;
            }
            0x800F54F0 => {
                p.cycles += 4;
                p.r[19] = p.r32(p.r[4].wrapping_add(0x00000850));
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                p.r[8] = p.r[4].wrapping_add(0x000004FC);
                p.r[17] = p.r[4].wrapping_add(0x0000071C);
                p.pc = 0x800F5500;
            }
            0x800F5500 => {
                p.cycles += 16;
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[8]);
                p.r[2] = p.r[2] << 16;
                p.r[22] = ((p.r[2] as i32) >> 16) as u32;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[16] = p.r[17].wrapping_add(0x00000050);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[2] = p.r16(p.r[8].wrapping_add(0x0000004E)) as u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = p.r[29].wrapping_add(0x00000020);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000078);
                p.r[31] = 0x800F5540;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x80154118;
                return;
            }
            0x800F5540 => {
                p.cycles += 11;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000048));
                                p.r[2] = p.r16(p.r[8].wrapping_add(0x0000004E)) as u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = p.r[29].wrapping_add(0x00000030);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x0000003C);
                p.r[31] = 0x800F556C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x80154118;
                return;
            }
            0x800F556C => {
                p.cycles += 32;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[17] = 0u32 | 0x7FFF;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[31] = 0x800F55EC;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.pc = 0x8011CEDC;
                return;
            }
            0x800F55EC => {
                p.cycles += 2;
                p.r[31] = 0x800F55F4;
                p.r[20] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8011D0E0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f55f4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F55F4 => {
                p.cycles += 2;
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[30] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F56F0 } else { 0x800F55FC };
                if b_taken { return; }
            }
            0x800F55FC => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[22];
                p.r[2] = p.r[23] & 0xFF;
                p.pc = if b_taken { 0x800F560C } else { 0x800F5604 };
            }
            0x800F5604 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F56E0 } else { 0x800F560C };
                if b_taken { return; }
            }
            0x800F560C => {
                p.cycles += 2;
                p.r[31] = 0x800F5614;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x800F5614 => {
                p.cycles += 10;
                p.r[7] = p.r[2].wrapping_add(0u32);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000006FC));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000700));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x00000704));
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000024));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x800F5640 } else { 0x800F563C };
            }
            0x800F563C => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x800F5640;
            }
            0x800F5640 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800F5650 } else { 0x800F564C };
            }
            0x800F564C => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800F5650;
            }
            0x800F5650 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F5660 } else { 0x800F565C };
            }
            0x800F565C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800F5660;
            }
            0x800F5660 => {
                p.cycles += 5;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[2] = if (p.r[4] as i32) < (p.r[17] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F567C } else { 0x800F5674 };
            }
            0x800F5674 => {
                p.cycles += 2;
                p.r[21] = p.r[16].wrapping_add(0u32);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.pc = 0x800F567C;
            }
            0x800F567C => {
                p.cycles += 9;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000006FC));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000700));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x00000704));
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000034));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x800F56A4 } else { 0x800F56A0 };
            }
            0x800F56A0 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x800F56A4;
            }
            0x800F56A4 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800F56B4 } else { 0x800F56B0 };
            }
            0x800F56B0 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800F56B4;
            }
            0x800F56B4 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F56C4 } else { 0x800F56C0 };
            }
            0x800F56C0 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800F56C4;
            }
            0x800F56C4 => {
                p.cycles += 5;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[2] = if (p.r[4] as i32) < (p.r[17] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F56E0 } else { 0x800F56D8 };
                if b_taken { return; }
            }
            0x800F56D8 => {
                p.cycles += 2;
                p.r[21] = p.r[16].wrapping_add(0u32);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.pc = 0x800F56E0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f56e0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F56E0 => {
                p.cycles += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[20] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F55FC } else { 0x800F56F0 };
                if b_taken { return; }
            }
            0x800F56F0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[17] as i32) < 160 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[18] & 0xFF;
                p.pc = if b_taken { 0x800F57AC } else { 0x800F56FC };
            }
            0x800F56FC => {
                p.cycles += 3;
                p.r[18] = 0u32 | 0x1;
                p.r[31] = 0x800F5708;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x800F5708 => {
                p.cycles += 17;
                p.r[7] = p.r[2].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x3C;
                p.w8(p.r[7].wrapping_add(0x000000A9), p.r[18] as u8);
                p.w16(p.r[7].wrapping_add(0x00000166), p.r[2] as u16);
                p.w16(p.r[7].wrapping_add(0x000006E6), 0u32 as u16);
                p.w8(p.r[7].wrapping_add(0x000000B9), p.r[18] as u8);
                p.w8(p.r[7].wrapping_add(0x000000B1), p.r[18] as u8);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[2] = p.r16(p.r[7].wrapping_add(0x000001C6)) as u32;
                p.r[3] = p.r16(p.r[8].wrapping_add(0x0000007A)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F5790 } else { 0x800F574C };
            }
            0x800F574C => {
                p.cycles += 4;
                p.w8(p.r[19].wrapping_add(0x00000007), p.r[18] as u8);
                p.r[2] = if (p.r[17] as i32) < 64 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x800F5768 } else { 0x800F575C };
            }
            0x800F575C => {
                p.cycles += 3;
                p.w16(p.r[19].wrapping_add(0x0000000C), p.r[2] as u16);
                p.pc = 0x800F579C;
            }
            0x800F5768 => {
                p.cycles += 3;
                p.r[2] = if (p.r[17] as i32) < 136 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x800F5780 } else { 0x800F5774 };
            }
            0x800F5774 => {
                p.cycles += 3;
                p.w16(p.r[19].wrapping_add(0x0000000C), p.r[2] as u16);
                p.pc = 0x800F579C;
            }
            0x800F5780 => {
                p.cycles += 4;
                p.r[2] = 0u32 | 0x1;
                p.w16(p.r[19].wrapping_add(0x0000000C), p.r[2] as u16);
                p.pc = 0x800F579C;
            }
            0x800F5790 => {
                p.cycles += 3;
                p.r[8] = 0u32 | 0x1;
                p.w8(p.r[29].wrapping_add(0x00000040), p.r[8] as u8);
                p.w16(p.r[19].wrapping_add(0x0000000C), 0u32 as u16);
                p.pc = 0x800F579C;
            }
            0x800F579C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000090));
                                p.w16(p.r[19].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r[18] & 0xFF;
                p.pc = 0x800F57AC;
            }
            0x800F57AC => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F5964 } else { 0x800F57B4 };
                if b_taken { return; }
            }
            0x800F57B4 => {
                p.cycles += 2;
                let b_taken = (p.r[30] as i32) <= 0;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800F58B0 } else { 0x800F57BC };
                if b_taken { return; }
            }
            0x800F57BC => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[22];
                p.r[2] = p.r[23] & 0xFF;
                p.pc = if b_taken { 0x800F57CC } else { 0x800F57C4 };
            }
            0x800F57C4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F58A0 } else { 0x800F57CC };
                if b_taken { return; }
            }
            0x800F57CC => {
                p.cycles += 2;
                p.r[31] = 0x800F57D4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8011D0EC;
                return;
            }
            0x800F57D4 => {
                p.cycles += 10;
                p.r[7] = p.r[2].wrapping_add(0u32);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x0000073C));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000740));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x00000744));
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000024));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x800F5800 } else { 0x800F57FC };
            }
            0x800F57FC => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x800F5800;
            }
            0x800F5800 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800F5810 } else { 0x800F580C };
                if b_taken { return; }
            }
            0x800F580C => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800F5810;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f5810(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F5810 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F5820 } else { 0x800F581C };
            }
            0x800F581C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800F5820;
            }
            0x800F5820 => {
                p.cycles += 5;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[2] = if (p.r[4] as i32) < (p.r[17] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F583C } else { 0x800F5834 };
            }
            0x800F5834 => {
                p.cycles += 2;
                p.r[21] = p.r[16].wrapping_add(0u32);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.pc = 0x800F583C;
            }
            0x800F583C => {
                p.cycles += 9;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x0000073C));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000740));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x00000744));
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000034));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x800F5864 } else { 0x800F5860 };
            }
            0x800F5860 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x800F5864;
            }
            0x800F5864 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800F5874 } else { 0x800F5870 };
            }
            0x800F5870 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800F5874;
            }
            0x800F5874 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F5884 } else { 0x800F5880 };
            }
            0x800F5880 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800F5884;
            }
            0x800F5884 => {
                p.cycles += 5;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[2] = if (p.r[4] as i32) < (p.r[17] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F58A0 } else { 0x800F5898 };
            }
            0x800F5898 => {
                p.cycles += 2;
                p.r[21] = p.r[16].wrapping_add(0u32);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.pc = 0x800F58A0;
            }
            0x800F58A0 => {
                p.cycles += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[30] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F57BC } else { 0x800F58B0 };
                if b_taken { return; }
            }
            0x800F58B0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[17] as i32) < 160 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[18] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800F5964 } else { 0x800F58BC };
                if b_taken { return; }
            }
            0x800F58BC => {
                p.cycles += 2;
                p.r[31] = 0x800F58C4;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.pc = 0x8011D0EC;
                return;
            }
            0x800F58C4 => {
                p.cycles += 17;
                p.r[7] = p.r[2].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x3C;
                p.w8(p.r[7].wrapping_add(0x00000079), p.r[18] as u8);
                p.w16(p.r[7].wrapping_add(0x00000516), p.r[2] as u16);
                p.w16(p.r[7].wrapping_add(0x00000726), 0u32 as u16);
                p.w8(p.r[7].wrapping_add(0x00000089), p.r[18] as u8);
                p.w8(p.r[7].wrapping_add(0x00000081), p.r[18] as u8);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[2] = p.r16(p.r[7].wrapping_add(0x00000576)) as u32;
                p.r[3] = p.r16(p.r[8].wrapping_add(0x0000007A)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F594C } else { 0x800F5908 };
                if b_taken { return; }
            }
            0x800F5908 => {
                p.cycles += 4;
                p.w8(p.r[19].wrapping_add(0x00000007), p.r[18] as u8);
                p.r[2] = if (p.r[17] as i32) < 64 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x800F5924 } else { 0x800F5918 };
            }
            0x800F5918 => {
                p.cycles += 3;
                p.w16(p.r[19].wrapping_add(0x0000000C), p.r[2] as u16);
                p.pc = 0x800F5958;
                return;
            }
            0x800F5924 => {
                p.cycles += 3;
                p.r[2] = if (p.r[17] as i32) < 136 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x800F593C } else { 0x800F5930 };
                if b_taken { return; }
            }
            0x800F5930 => {
                p.cycles += 3;
                p.w16(p.r[19].wrapping_add(0x0000000C), p.r[2] as u16);
                p.pc = 0x800F5958;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f593c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F593C => {
                p.cycles += 4;
                p.r[2] = 0u32 | 0x1;
                p.w16(p.r[19].wrapping_add(0x0000000C), p.r[2] as u16);
                p.pc = 0x800F5958;
            }
            0x800F594C => {
                p.cycles += 3;
                p.r[8] = 0u32 | 0x1;
                p.w8(p.r[29].wrapping_add(0x00000040), p.r[8] as u8);
                p.w16(p.r[19].wrapping_add(0x0000000C), 0u32 as u16);
                p.pc = 0x800F5958;
            }
            0x800F5958 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000030));
                                p.w16(p.r[19].wrapping_add(0x0000000E), p.r[2] as u16);
                p.pc = 0x800F5964;
            }
            0x800F5964 => {
                p.cycles += 16;
                p.r[8] = p.r8(p.r[29].wrapping_add(0x00000040)) as u32;
                                p.r[2] = p.r[8].wrapping_add(0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000084));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000080));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000007C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000074));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000070));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000006C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[29] = p.r[29].wrapping_add(0x00000088);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800F59A4 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFA0);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[21]);
                p.r[21] = p.r8(p.r[29].wrapping_add(0x00000070)) as u32;
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[20]);
                p.r[20] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[17]);
                p.r[17] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[19]);
                p.r[19] = p.r[7].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[18]);
                p.r[31] = 0x800F59D8;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                p.pc = 0x8011D15C;
                return;
            }
            0x800F59D8 => {
                p.cycles += 4;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[5] = p.r[29].wrapping_add(0x00000030);
                p.r[31] = 0x800F59E8;
                p.r[6] = p.r[29].wrapping_add(0x00000034);
                p.pc = 0x8011D1CC;
                return;
            }
            0x800F59E8 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F5CF8 } else { 0x800F59F4 };
                if b_taken { return; }
            }
            0x800F59F4 => {
                p.cycles += 10;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[2] = p.r16(p.r[20].wrapping_add(0x0000004E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000078);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r[19] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0x00000050);
                p.pc = if b_taken { 0x800F5A94 } else { 0x800F5A1C };
            }
            0x800F5A1C => {
                p.cycles += 2;
                p.r[31] = 0x800F5A24;
                p.pc = 0x80115218;
                return;
            }
            0x800F5A24 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x38E;
                let b_taken = p.r[21] == 0u32;
                p.r[16] = p.r[3].wrapping_sub(p.r[2]);
                p.pc = if b_taken { 0x800F5A60 } else { 0x800F5A30 };
            }
            0x800F5A30 => {
                p.cycles += 2;
                p.r[31] = 0x800F5A38;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8013F260;
                return;
            }
            0x800F5A38 => {
                p.cycles += 5;
                p.r[3] = p.r[2] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 3;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800F5A50 } else { 0x800F5A4C };
            }
            0x800F5A4C => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                p.pc = 0x800F5A50;
            }
            0x800F5A50 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800F5A8C;
            }
            0x800F5A60 => {
                p.cycles += 2;
                p.r[31] = 0x800F5A68;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8013F260;
                return;
            }
            0x800F5A68 => {
                p.cycles += 5;
                p.r[3] = p.r[2] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 3;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800F5A80 } else { 0x800F5A7C };
            }
            0x800F5A7C => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                p.pc = 0x800F5A80;
            }
            0x800F5A80 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.pc = 0x800F5A8C;
            }
            0x800F5A8C => {
                p.cycles += 2;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[4] = p.r[17].wrapping_add(0x00000050);
                p.pc = 0x800F5A94;
            }
            0x800F5A94 => {
                p.cycles += 4;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = p.r[29].wrapping_add(0x00000020);
                p.r[31] = 0x800F5AA4;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.pc = 0x80154118;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f5aa4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F5AA4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000030)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F5AD4 } else { 0x800F5AB4 };
            }
            0x800F5AB4 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[31] = 0x800F5AC0;
                p.pc = 0x8011CEE8;
                return;
            }
            0x800F5AC0 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[31] = 0x800F5ACC;
                p.r[16] = p.r[2].wrapping_add(0x000006DC);
                p.pc = 0x8011CEE8;
                return;
            }
            0x800F5ACC => {
                p.cycles += 2;
                p.r[18] = p.r[2].wrapping_add(0x000005A4);
                p.pc = 0x800F5AF0;
            }
            0x800F5AD4 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[31] = 0x800F5AE0;
                p.pc = 0x8011D0EC;
                return;
            }
            0x800F5AE0 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[31] = 0x800F5AEC;
                p.r[16] = p.r[2].wrapping_add(0x0000071C);
                p.pc = 0x8011D0EC;
                return;
            }
            0x800F5AEC => {
                p.cycles += 1;
                p.r[18] = p.r[2].wrapping_add(0x000005E4);
                p.pc = 0x800F5AF0;
            }
            0x800F5AF0 => {
                p.cycles += 3;
                p.r[2] = p.r[19] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F5B64 } else { 0x800F5AFC };
            }
            0x800F5AFC => {
                p.cycles += 2;
                let b_taken = p.r[21] == 0u32;
                p.pc = if b_taken { 0x800F5B34 } else { 0x800F5B04 };
            }
            0x800F5B04 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000020));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[6] = 0u32 | 0x28;
                p.r[31] = 0x800F5B1C;
                p.r[5] = p.r[2].wrapping_add(p.r[5]);
                p.pc = 0x80156C70;
                return;
            }
            0x800F5B1C => {
                p.cycles += 6;
                p.w32(p.r[16].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000024));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[6] = 0u32 | 0x28;
                p.pc = 0x800F5B90;
            }
            0x800F5B34 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000020));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[6] = 0u32 | 0x28;
                p.r[31] = 0x800F5B4C;
                p.r[5] = p.r[2].wrapping_add(p.r[5]);
                p.pc = 0x80156C70;
                return;
            }
            0x800F5B4C => {
                p.cycles += 6;
                p.w32(p.r[16].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000024));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[6] = 0u32 | 0x28;
                p.pc = 0x800F5B90;
            }
            0x800F5B64 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000020));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[6] = 0u32 | 0x46;
                p.r[31] = 0x800F5B7C;
                p.r[5] = p.r[2].wrapping_add(p.r[5]);
                p.pc = 0x80156C70;
                return;
            }
            0x800F5B7C => {
                p.cycles += 5;
                p.w32(p.r[16].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000024));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[6] = 0u32 | 0x46;
                p.pc = 0x800F5B90;
            }
            0x800F5B90 => {
                p.cycles += 2;
                p.r[31] = 0x800F5B98;
                p.r[5] = p.r[2].wrapping_add(p.r[5]);
                p.pc = 0x80156C70;
                return;
            }
            0x800F5B98 => {
                p.cycles += 7;
                p.w32(p.r[16].wrapping_add(0x00000024), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[4] = p.r[29].wrapping_add(0x00000038);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800F5BB4;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800F5BB4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000038));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F5BD0 } else { 0x800F5BC4 };
            }
            0x800F5BC4 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[2] = p.r[2].wrapping_add(0xFFFFFC00);
                p.pc = 0x800F5BDC;
                return;
            }
            0x800F5BD0 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(0x00000400);
                p.pc = 0x800F5BDC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f5bdc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F5BDC => {
                p.cycles += 3;
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[2]);
                p.r[31] = 0x800F5BE8;
                p.r[4] = p.r[29].wrapping_add(0x0000003C);
                p.pc = 0x80156ABC;
                return;
            }
            0x800F5BE8 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[31] = 0x800F5BF8;
                p.r[6] = 0u32 | 0x50;
                p.pc = 0x80156B8C;
                return;
            }
            0x800F5BF8 => {
                p.cycles += 4;
                p.w32(p.r[16].wrapping_add(0x00000034), p.r[2]);
                p.r[2] = p.r[19] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F5CF8 } else { 0x800F5C08 };
            }
            0x800F5C08 => {
                p.cycles += 2;
                p.r[31] = 0x800F5C10;
                p.pc = 0x80115218;
                return;
            }
            0x800F5C10 => {
                p.cycles += 4;
                p.r[3] = 0u32 | 0x38E;
                p.r[16] = p.r[3].wrapping_sub(p.r[2]);
                p.r[31] = 0x800F5C20;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8013F260;
                return;
            }
            0x800F5C20 => {
                p.cycles += 5;
                p.r[3] = p.r[2] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 3;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800F5C38 } else { 0x800F5C34 };
            }
            0x800F5C34 => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                p.pc = 0x800F5C38;
            }
            0x800F5C38 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000038));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[17] = ((p.r[3] as i32) >> 12) as u32;
                p.pc = if b_taken { 0x800F5CA4 } else { 0x800F5C48 };
            }
            0x800F5C48 => {
                p.cycles += 5;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.w16(p.r[18].wrapping_add(0x00000032), p.r[17] as u16);
                p.w16(p.r[18].wrapping_add(0x000000C2), p.r[17] as u16);
                p.r[31] = 0x800F5C5C;
                p.pc = 0x8013F260;
                return;
            }
            0x800F5C5C => {
                p.cycles += 11;
                p.r[3] = p.r16(p.r[20].wrapping_add(0x00000048)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[4] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = p.r[3] >> 31;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[4] = ((p.r[4] as i32) >> 1) as u32;
                p.op_mult(p.r[4], p.r[2]);
                p.r[2] = p.lo;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F5C8C } else { 0x800F5C88 };
            }
            0x800F5C88 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                p.pc = 0x800F5C8C;
            }
            0x800F5C8C => {
                p.cycles += 6;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.r[17] = p.r[17].wrapping_add(p.r[2]);
                p.w16(p.r[18].wrapping_add(0x0000007A), p.r[17] as u16);
                p.w16(p.r[18].wrapping_add(0x0000010A), p.r[17] as u16);
                p.pc = 0x800F5CF8;
            }
            0x800F5CA4 => {
                p.cycles += 5;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.w16(p.r[18].wrapping_add(0x0000007A), p.r[17] as u16);
                p.w16(p.r[18].wrapping_add(0x0000010A), p.r[17] as u16);
                p.r[31] = 0x800F5CB8;
                p.pc = 0x8013F260;
                return;
            }
            0x800F5CB8 => {
                p.cycles += 11;
                p.r[3] = p.r16(p.r[20].wrapping_add(0x00000048)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[4] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = p.r[3] >> 31;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[4] = ((p.r[4] as i32) >> 1) as u32;
                p.op_mult(p.r[4], p.r[2]);
                p.r[2] = p.lo;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F5CE8 } else { 0x800F5CE4 };
            }
            0x800F5CE4 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                p.pc = 0x800F5CE8;
            }
            0x800F5CE8 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.r[17] = p.r[17].wrapping_add(p.r[2]);
                p.w16(p.r[18].wrapping_add(0x00000032), p.r[17] as u16);
                p.w16(p.r[18].wrapping_add(0x000000C2), p.r[17] as u16);
                p.pc = 0x800F5CF8;
            }
            0x800F5CF8 => {
                p.cycles += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[29] = p.r[29].wrapping_add(0x00000060);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800F5D20 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[23]);
                p.r[23] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[21]);
                p.r[21] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[31] = 0x800F5D54;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.pc = 0x8011D15C;
                return;
            }
            0x800F5D54 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F5FDC } else { 0x800F5D5C };
                if b_taken { return; }
            }
            0x800F5D5C => {
                p.cycles += 3;
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[31] = 0x800F5D68;
                p.r[6] = p.r[29].wrapping_add(0x0000001C);
                p.pc = 0x8011D1CC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f5d68(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F5D68 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F5FDC } else { 0x800F5D74 };
                if b_taken { return; }
            }
            0x800F5D74 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F5DA8 } else { 0x800F5D84 };
            }
            0x800F5D84 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[31] = 0x800F5D90;
                p.pc = 0x8011CEE8;
                return;
            }
            0x800F5D90 => {
                p.cycles += 6;
                p.r[18] = p.r[2].wrapping_add(0x0000009C);
                p.r[20] = p.r[2].wrapping_add(0x000005A4);
                p.r[17] = p.r[2].wrapping_add(0x000006DC);
                p.r[16] = p.r[2].wrapping_add(0x00000234);
                p.r[22] = p.r[2].wrapping_add(0x0000014C);
                p.pc = 0x800F5DC8;
            }
            0x800F5DA8 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[31] = 0x800F5DB4;
                p.pc = 0x8011D0EC;
                return;
            }
            0x800F5DB4 => {
                p.cycles += 5;
                p.r[18] = p.r[2].wrapping_add(0x0000006C);
                p.r[20] = p.r[2].wrapping_add(0x000005E4);
                p.r[17] = p.r[2].wrapping_add(0x0000071C);
                p.r[16] = p.r[2].wrapping_add(0x000000D8);
                p.r[22] = p.r[2].wrapping_add(0x000004FC);
                p.pc = 0x800F5DC8;
            }
            0x800F5DC8 => {
                p.cycles += 6;
                p.r[19] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r[21] & 0xFF;
                p.w8(p.r[18].wrapping_add(0x0000001D), 0u32 as u8);
                p.w8(p.r[18].wrapping_add(0x00000015), 0u32 as u8);
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F5EBC } else { 0x800F5DE0 };
            }
            0x800F5DE0 => {
                p.cycles += 4;
                p.r[5] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                p.r[6] = 0u32 | 0x2;
                p.r[31] = 0x800F5DF0;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x800E5FFC;
                return;
            }
            0x800F5DF0 => {
                p.cycles += 2;
                p.r[31] = 0x800F5DF8;
                p.pc = 0x8015531C;
                return;
            }
            0x800F5DF8 => {
                p.cycles += 31;
                p.r[5] = 0x51EB0000;
                p.r[5] = p.r[5] | 0x851F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[3] << 3;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[4] = p.r[4] << 1;
                p.op_mult(p.r[4], p.r[5]);
                p.r[3] = 0x55550000;
                p.r[3] = p.r[3] | 0x5556;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 5;
                p.op_mult(p.r[2], p.r[3]);
                p.r[4] = p.r[17].wrapping_add(0x00000040);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_sub(p.r[2]);
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = p.r[23] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.w32(p.r[17].wrapping_add(0x00000040), p.r[2]);
                p.r[31] = 0x800F5E74;
                p.pc = 0x80156ABC;
                return;
            }
            0x800F5E74 => {
                p.cycles += 9;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[2] = 0u32 | 0xB4;
                p.w16(p.r[16].wrapping_add(0x0000000A), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[18].wrapping_add(0x00000019), 0u32 as u8);
                p.w8(p.r[18].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[31] = 0x800F5E98;
                p.pc = 0x800DFDF0;
                return;
            }
            0x800F5E98 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                p.r[5] = 0u32 | 0x5;
                p.r[6] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x800F5EB4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x800E4D8C;
                return;
            }
            0x800F5EB4 => {
                p.cycles += 2;
                p.pc = 0x800F5FCC;
                return;
            }
            0x800F5EBC => {
                p.cycles += 4;
                p.r[5] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                p.r[6] = 0u32 | 0x1;
                p.r[31] = 0x800F5ECC;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x800E5FFC;
                return;
            }
            0x800F5ECC => {
                p.cycles += 2;
                p.r[31] = 0x800F5ED4;
                p.pc = 0x8015531C;
                return;
            }
            0x800F5ED4 => {
                p.cycles += 30;
                p.r[4] = 0x51EB0000;
                p.r[4] = p.r[4] | 0x851F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = p.r[3] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.op_mult(p.r[2], p.r[4]);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[2] = p.r[23] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[3] as u16);
                p.w32(p.r[17].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = 0u32 | 0xB4;
                p.w16(p.r[16].wrapping_add(0x0000000A), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[16] = 0u32 | 0x1;
                p.w8(p.r[18].wrapping_add(0x00000019), 0u32 as u8);
                p.w8(p.r[18].wrapping_add(0x00000001), p.r[16] as u8);
                p.r[31] = 0x800F5F4C;
                p.pc = 0x800DFDF0;
                return;
            }
            0x800F5F4C => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                p.r[5] = 0u32 | 0x5;
                p.r[6] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x800F5F68;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x800E4D8C;
                return;
            }
            0x800F5F68 => {
                p.cycles += 10;
                p.w8(p.r[18].wrapping_add(0x00000012), p.r[16] as u8);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000040));
                                p.w16(p.r[17].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000040));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800F5F90;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800F5F90 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800F5FB0 } else { 0x800F5FA0 };
                if b_taken { return; }
            }
            0x800F5FA0 => {
                p.cycles += 4;
                p.w16(p.r[17].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000040));
                p.r[2] = p.r[2].wrapping_add(0x00000400);
                p.pc = 0x800F5FC4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f5fb0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F5FB0 => {
                p.cycles += 5;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w16(p.r[17].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000040));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFC00);
                p.pc = 0x800F5FC4;
            }
            0x800F5FC4 => {
                p.cycles += 2;
                p.w16(p.r[17].wrapping_add(0x00000004), p.r[2] as u16);
                p.w16(p.r[22].wrapping_add(0x00000020), 0u32 as u16);
                p.pc = 0x800F5FCC;
            }
            0x800F5FCC => {
                p.cycles += 4;
                p.w16(p.r[20].wrapping_add(0x00000032), 0u32 as u16);
                p.w16(p.r[20].wrapping_add(0x0000007A), 0u32 as u16);
                p.w16(p.r[20].wrapping_add(0x000000C2), 0u32 as u16);
                p.w16(p.r[20].wrapping_add(0x0000010A), 0u32 as u16);
                p.pc = 0x800F5FDC;
            }
            0x800F5FDC => {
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
            0x800F600C => {
                p.cycles += 12;
                p.r[3] = 0u32 | 0x36;
                p.r[2] = 0u32 | 0x42;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0xFFFFAF9F), p.r[3] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0xFFFFAFC2), p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0xFFFFAFA1), p.r[3] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0xFFFFAFC4), p.r[2] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800F603C => {
                p.cycles += 17;
                p.r[2] = 0u32 | 0x2;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x0000266E), p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x0000269E), p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x000026B6), p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x000026E6), p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x0000275E), p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x000027BE), p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x000027EE), p.r[2] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800F6080 => {
                p.cycles += 48;
                p.r[7] = 0u32 | 0x54;
                p.r[11] = 0u32.wrapping_add(0xFFFFED40);
                p.r[10] = 0u32 | 0x1;
                p.r[9] = 0u32 | 0x4;
                p.r[8] = 0u32 | 0x7E0;
                p.r[2] = 0u32 | 0x3;
                p.r[3] = 0u32 | 0x2;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00001DFE), p.r[2] as u8);
                p.r[2] = 0u32 | 0x1;
                p.r[6] = 0u32 | 0x28;
                p.r[4] = 0u32 | 0x2C;
                p.r[5] = 0u32 | 0x2;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002056), p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002296), p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x000022C6), p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x000022F6), p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002326), p.r[2] as u8);
                p.r[2] = 0u32 | 0xB;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00001E5E), p.r[3] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00001ED6), p.r[3] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x000021D6), p.r[3] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002206), p.r[3] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002236), p.r[3] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00001E76), p.r[3] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00001EBE), p.r[3] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x00002176), p.r[3] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x000021A6), p.r[3] as u8);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00001E28), p.r[6] as u16);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00001F00), p.r[4] as u16);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x000021B4), p.r[5] as u16);
                p.pc = 0x800F6140;
            }
            0x800F6140 => {
                p.cycles += 14;
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002212), p.r[2] as u16);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x0000287E), p.r[3] as u8);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002872), p.r[2] as u16);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x00002874), p.r[4] as u16);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0x000028F6), p.r[3] as u8);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x000028EA), p.r[5] as u16);
                p.r[1] = 0x801B0000;
                p.w16(p.r[1].wrapping_add(0x000028EC), p.r[6] as u16);
                p.pc = 0x800F6178;
            }
            0x800F6178 => {
                p.cycles += 13;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[8]);
                p.w32(p.r[1].wrapping_add(0x00001DE8), p.r[11]);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[8]);
                p.w8(p.r[1].wrapping_add(0x00001DFE), p.r[10] as u8);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[8]);
                p.w16(p.r[1].wrapping_add(0x00001DF2), p.r[9] as u16);
                p.r[7] = p.r[7].wrapping_add(0x00000001);
                p.r[2] = if (p.r[7] as i32) < 87 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[8] = p.r[8].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x800F6178 } else { 0x800F61AC };
                if p.cycles >= p.next_event { return; }
            }
            0x800F61AC => {
                p.cycles += 5;
                p.r[7] = 0u32 | 0x57;
                p.r[6] = 0u32 | 0x12C0;
                p.r[5] = 0u32 | 0x1;
                p.r[4] = 0u32 | 0x9;
                p.r[3] = 0u32 | 0x828;
                p.pc = 0x800F61C0;
            }
            0x800F61C0 => {
                p.cycles += 13;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00001DE8), p.r[6]);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00001DFE), p.r[5] as u8);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00001DF2), p.r[4] as u16);
                p.r[7] = p.r[7].wrapping_add(0x00000001);
                p.r[2] = if (p.r[7] as i32) < 90 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x800F61C0 } else { 0x800F61F4 };
                if p.cycles >= p.next_event { return; }
            }
            0x800F61F4 => {
                p.cycles += 5;
                p.r[7] = 0u32 | 0x5A;
                p.r[6] = 0u32 | 0x12C0;
                p.r[5] = 0u32 | 0x1;
                p.r[4] = 0u32 | 0xB;
                p.r[3] = 0u32 | 0x870;
                p.pc = 0x800F6208;
            }
            0x800F6208 => {
                p.cycles += 13;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00001DE8), p.r[6]);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00001DFE), p.r[5] as u8);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00001DF2), p.r[4] as u16);
                p.r[7] = p.r[7].wrapping_add(0x00000001);
                p.r[2] = if (p.r[7] as i32) < 93 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x800F6208 } else { 0x800F623C };
                if p.cycles >= p.next_event { return; }
            }
            0x800F623C => {
                p.cycles += 5;
                p.r[7] = 0u32 | 0x5D;
                p.r[6] = 0u32.wrapping_add(0xFFFFED40);
                p.r[5] = 0u32 | 0x1;
                p.r[4] = 0u32 | 0x2;
                p.r[3] = 0u32 | 0x8B8;
                p.pc = 0x800F6250;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f6250(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F6250 => {
                p.cycles += 13;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00001DE8), p.r[6]);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00001DFE), p.r[5] as u8);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00001DF2), p.r[4] as u16);
                p.r[7] = p.r[7].wrapping_add(0x00000001);
                p.r[2] = if (p.r[7] as i32) < 96 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x800F6250 } else { 0x800F6284 };
                if p.cycles >= p.next_event { return; }
            }
            0x800F6284 => {
                p.cycles += 48;
                p.r[2] = 0u32 | 0x31;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0xFFFFA88A), p.r[2] as u8);
                p.r[2] = 0u32 | 0x33;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0xFFFFA88B), p.r[2] as u8);
                p.r[2] = 0u32 | 0x35;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0xFFFFA88C), p.r[2] as u8);
                p.r[2] = 0u32 | 0x2C;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0xFFFFA87A), p.r[2] as u8);
                p.r[2] = 0u32 | 0x28;
                p.r[5] = 0u32 | 0x4;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0xFFFFA87B), p.r[2] as u8);
                p.r[2] = 0u32 | 0x9;
                p.r[4] = 0u32 | 0x25;
                p.r[3] = 0u32 | 0x27;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0xFFFFA87D), p.r[2] as u8);
                p.r[2] = 0u32 | 0x5;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0xFFFFA87C), p.r[5] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0xFFFF9EEC), p.r[4] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0xFFFFA3B5), p.r[5] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0xFFFF9EED), p.r[3] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0xFFFFA3B6), p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0xFFFF9EEE), p.r[3] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0xFFFFA3B7), p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0xFFFF9EEF), p.r[4] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0xFFFFA3B8), p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0xFFFF9EF2), p.r[4] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0xFFFFA3BB), p.r[5] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0xFFFF9EF3), p.r[3] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0xFFFFA3BC), p.r[2] as u8);
                p.pc = 0x800F6344;
            }
            0x800F6344 => {
                p.cycles += 10;
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0xFFFF9EF5), p.r[3] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0xFFFFA3BE), p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0xFFFF9EF6), p.r[4] as u8);
                p.r[1] = 0x801B0000;
                p.w8(p.r[1].wrapping_add(0xFFFFA3BF), p.r[5] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800F636C => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[31] = 0x800F6388;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = 0x80138888;
                return;
            }
            0x800F6388 => {
                p.cycles += 3;
                p.op_div(p.r[2], p.r[18]);
                let b_taken = p.r[18] != 0u32;
                p.pc = if b_taken { 0x800F6398 } else { 0x800F6394 };
            }
            0x800F6394 => {
                p.cycles += 1;
                p.on_break(0x800F6394);
                return;
            }
            0x800F6398 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[18] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800F63B0 } else { 0x800F63A4 };
            }
            0x800F63A4 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800F63B0 } else { 0x800F63AC };
            }
            0x800F63AC => {
                p.cycles += 1;
                p.on_break(0x800F63AC);
                return;
            }
            0x800F63B0 => {
                p.cycles += 6;
                p.r[5] = p.hi;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[17] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[2] = if (p.r[5] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[5].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F642C } else { 0x800F63C8 };
            }
            0x800F63C8 => {
                p.cycles += 5;
                p.r[6] = 0u32 | 0x1;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r[3].wrapping_add(0x00002B28);
                p.r[2] = p.r[5] << 1;
                p.r[3] = p.r[2].wrapping_add(p.r[3]);
                p.pc = 0x800F63DC;
            }
            0x800F63DC => {
                p.cycles += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00002B46)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F6410 } else { 0x800F63F4 };
            }
            0x800F63F4 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                p.r[16] = 0u32 | 0x1;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0x00002B46), p.r[6] as u8);
                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x800F6410;
            }
            0x800F6410 => {
                p.cycles += 4;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000002);
                p.pc = if b_taken { 0x800F642C } else { 0x800F6420 };
            }
            0x800F6420 => {
                p.cycles += 3;
                p.r[2] = p.r[16] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F63DC } else { 0x800F642C };
                if p.cycles >= p.next_event { return; }
            }
            0x800F642C => {
                p.cycles += 2;
                let b_taken = (p.r[5] as i32) <= 0;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800F649C } else { 0x800F6434 };
                if b_taken { return; }
            }
            0x800F6434 => {
                p.cycles += 3;
                p.r[2] = p.r[16] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F649C } else { 0x800F6440 };
                if b_taken { return; }
            }
            0x800F6440 => {
                p.cycles += 3;
                p.r[6] = 0u32 | 0x1;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r[3].wrapping_add(0x00002B28);
                p.pc = 0x800F644C;
            }
            0x800F644C => {
                p.cycles += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00002B46)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F6480 } else { 0x800F6464 };
                if b_taken { return; }
            }
            0x800F6464 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                p.r[16] = 0u32 | 0x1;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0x00002B46), p.r[6] as u8);
                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x800F6480;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

