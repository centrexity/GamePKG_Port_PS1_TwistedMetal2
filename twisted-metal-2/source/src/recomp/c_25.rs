// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800FED98 {
        if v_pc >= 0x800FE008 && v_pc <= 0x800FE274 { f_800fe008(p); return; }
        if v_pc >= 0x800FE27C && v_pc <= 0x800FE33C { f_800fe27c(p); return; }
        if v_pc >= 0x800FE344 && v_pc <= 0x800FE4A4 { f_800fe344(p); return; }
        if v_pc >= 0x800FE4A8 && v_pc <= 0x800FE5B0 { f_800fe4a8(p); return; }
        if v_pc >= 0x800FE5B8 && v_pc <= 0x800FE7FC { f_800fe5b8(p); return; }
        if v_pc >= 0x800FE858 && v_pc <= 0x800FEA68 { f_800fe858(p); return; }
        if v_pc >= 0x800FEB28 && v_pc <= 0x800FED4C { f_800feb28(p); return; }
    } else {
        if v_pc >= 0x800FED98 && v_pc <= 0x800FF058 { f_800fed98(p); return; }
        if v_pc >= 0x800FF090 && v_pc <= 0x800FF2B0 { f_800ff090(p); return; }
        if v_pc >= 0x800FF370 && v_pc <= 0x800FF67C { f_800ff370(p); return; }
        if v_pc >= 0x800FF688 && v_pc <= 0x800FF758 { f_800ff688(p); return; }
        if v_pc >= 0x800FF75C && v_pc <= 0x800FF9D4 { f_800ff75c(p); return; }
        if v_pc >= 0x800FF9D8 && v_pc <= 0x800FFBEC { f_800ff9d8(p); return; }
        if v_pc >= 0x800FFC14 && v_pc <= 0x800FFF20 { f_800ffc14(p); return; }
        if v_pc >= 0x800FFF2C && v_pc <= 0x800FFFFC { f_800fff2c(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800fe008(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800FE008 => {
                cyc += 1;
                p.r[5] = p.r[2];
                cur_pc = 0x800FE00C;
            }
            0x800FE00C => {
                cyc += 48;
                p.r[2] = 0x00000006;
                p.w32(p.r[5].wrapping_add(0x000000B4), p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000048)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w16(p.r[5].wrapping_add(0x000000B8), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000004E)) as u32;
                                p.w16(p.r[5].wrapping_add(0x000000BA), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000042)) as u32;
                p.r[4] = 0x00000018;
                p.r[2] = p.r[4].wrapping_sub(p.r[2]);
                p.w16(p.r[5].wrapping_add(0x000000BC), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000048)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w16(p.r[5].wrapping_add(0x000000C0), p.r[3] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000004E)) as u32;
                                p.w16(p.r[5].wrapping_add(0x000000C2), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000042)) as u32;
                                p.r[2] = p.r[4].wrapping_sub(p.r[2]);
                p.w16(p.r[5].wrapping_add(0x000000C4), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000048)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w16(p.r[5].wrapping_add(0x000000C8), p.r[3] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000050)) as u32;
                                p.w16(p.r[5].wrapping_add(0x000000CA), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000042)) as u32;
                                p.r[2] = p.r[4].wrapping_sub(p.r[2]);
                p.w16(p.r[5].wrapping_add(0x000000CC), p.r[2] as u16);
                cur_pc = 0x800FE0CC;
            }
            0x800FE0CC => {
                cyc += 36;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000048)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w16(p.r[5].wrapping_add(0x000000D0), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000050)) as u32;
                                p.w16(p.r[5].wrapping_add(0x000000D2), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000042)) as u32;
                                p.r[2] = p.r[4].wrapping_sub(p.r[2]);
                p.w16(p.r[5].wrapping_add(0x000000D4), p.r[2] as u16);
                p.w16(p.r[5].wrapping_add(0x000000D8), 0u32 as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000004E)) as u32;
                                p.w16(p.r[5].wrapping_add(0x000000DA), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000042)) as u32;
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.w16(p.r[5].wrapping_add(0x000000DC), p.r[4] as u16);
                p.w16(p.r[5].wrapping_add(0x000000E0), 0u32 as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000004E)) as u32;
                                p.w16(p.r[5].wrapping_add(0x000000E2), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000046)) as u32;
                                p.w16(p.r[5].wrapping_add(0x000000E4), p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800FE15C => {
                cyc += 27;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.r[2] = 0x00000019;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.w16(p.r[16].wrapping_add(0x00000068), p.r[2] as u16);
                p.r[2] = 0x00000003;
                p.w16(p.r[16].wrapping_add(0x0000006E), p.r[2] as u16);
                p.r[2] = 0x00000004;
                p.w32(p.r[16].wrapping_add(0x0000009C), 0u32);
                p.w16(p.r[16].wrapping_add(0x0000001A), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000022), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000016), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000028), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000003C), 0u32 as u16);
                p.w8(p.r[16].wrapping_add(0x00000003), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000005), p.r[2] as u8);
                p.r[2] = 0x00000008;
                p.w16(p.r[16].wrapping_add(0x00000034), p.r[2] as u16);
                p.r[2] = 0xFFFFFFFF;
                p.w8(p.r[16].wrapping_add(0x00000007), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000008), p.r[2] as u8);
                p.w16(p.r[16].wrapping_add(0x00000092), 0u32 as u16);
                p.r[2] = p.r8(p.r[16]) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800FE1CC } else { 0x800FE1C8 };
            }
            0x800FE1C8 => {
                cyc += 1;
                p.w32(p.r[16].wrapping_add(0x000000A8), p.r[2]);
                cur_pc = 0x800FE1CC;
            }
            0x800FE1CC => {
                cyc += 4;
                p.w8(p.r[16].wrapping_add(0x00000002), 0u32 as u8);
                p.r[2] = 0x00000080;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 129 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800FE33C; return; }
                cur_pc = 0x800FE1DC;
            }
            0x800FE1DC => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000040;
                cur_pc = if b_taken { 0x800FE260 } else { 0x800FE1E4 };
            }
            0x800FE1E4 => {
                cyc += 2;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 65 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800FE30C; return; }
                cur_pc = 0x800FE1EC;
            }
            0x800FE1EC => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000020;
                cur_pc = if b_taken { 0x800FE228 } else { 0x800FE1F4 };
            }
            0x800FE1F4 => {
                cyc += 2;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 33 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800FE2DC; return; }
                cur_pc = 0x800FE1FC;
            }
            0x800FE1FC => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000010;
                cur_pc = if b_taken { 0x800FE214 } else { 0x800FE204 };
            }
            0x800FE204 => {
                cyc += 2;
                let b_taken = p.r[5] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800FE2CC; return; }
                cur_pc = 0x800FE20C;
            }
            0x800FE20C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800FE3BC; return;
            }
            0x800FE214 => {
                cyc += 3;
                p.r[2] = 0x00000030;
                let b_taken = p.r[5] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800FE2EC; return; }
                cur_pc = 0x800FE220;
            }
            0x800FE220 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800FE3BC; return;
            }
            0x800FE228 => {
                cyc += 3;
                p.r[2] = 0x00000060;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 97 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800FE2FC; return; }
                cur_pc = 0x800FE234;
            }
            0x800FE234 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000050;
                cur_pc = if b_taken { 0x800FE24C } else { 0x800FE23C };
            }
            0x800FE23C => {
                cyc += 2;
                let b_taken = p.r[5] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800FE32C; return; }
                cur_pc = 0x800FE244;
            }
            0x800FE244 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800FE3BC; return;
            }
            0x800FE24C => {
                cyc += 3;
                p.r[2] = 0x00000070;
                let b_taken = p.r[5] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800FE31C; return; }
                cur_pc = 0x800FE258;
            }
            0x800FE258 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800FE3BC; return;
            }
            0x800FE260 => {
                cyc += 3;
                p.r[2] = 0x000000C0;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 193 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800FE36C; return; }
                cur_pc = 0x800FE26C;
            }
            0x800FE26C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000A0;
                if b_taken { p.cycles = cyc; p.pc = 0x800FE294; return; }
                cur_pc = 0x800FE274;
            }
            0x800FE274 => {
                cyc += 2;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 161 { 1 } else { 0 };
                p.cycles = cyc; p.pc = if b_taken { 0x800FE34C } else { 0x800FE27C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fe27c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800FE27C => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x000000B0;
                if b_taken { p.cycles = cyc; p.pc = 0x800FE3BC; return; }
                cur_pc = 0x800FE284;
            }
            0x800FE284 => {
                cyc += 2;
                let b_taken = p.r[5] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800FE35C; return; }
                cur_pc = 0x800FE28C;
            }
            0x800FE28C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800FE3BC; return;
            }
            0x800FE294 => {
                cyc += 3;
                p.r[2] = 0x000000E0;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 225 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800FE3AC; return; }
                cur_pc = 0x800FE2A0;
            }
            0x800FE2A0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000D0;
                cur_pc = if b_taken { 0x800FE2B8 } else { 0x800FE2A8 };
            }
            0x800FE2A8 => {
                cyc += 2;
                let b_taken = p.r[5] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800FE38C; return; }
                cur_pc = 0x800FE2B0;
            }
            0x800FE2B0 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800FE3BC; return;
            }
            0x800FE2B8 => {
                cyc += 3;
                p.r[2] = 0x000000F0;
                let b_taken = p.r[5] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800FE39C; return; }
                cur_pc = 0x800FE2C4;
            }
            0x800FE2C4 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800FE3BC; return;
            }
            0x800FE2CC => {
                cyc += 2;
                p.r[31] = 0x800FE2D4;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800FE62C; return;
            }
            0x800FE2D4 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800FE3C4; return;
            }
            0x800FE2DC => {
                cyc += 2;
                p.r[31] = 0x800FE2E4;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800FE73C; return;
            }
            0x800FE2E4 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800FE3C4; return;
            }
            0x800FE2EC => {
                cyc += 2;
                p.r[31] = 0x800FE2F4;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800FE858; return;
            }
            0x800FE2F4 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800FE3C4; return;
            }
            0x800FE2FC => {
                cyc += 2;
                p.r[31] = 0x800FE304;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800FEB8C; return;
            }
            0x800FE304 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800FE3C4; return;
            }
            0x800FE30C => {
                cyc += 2;
                p.r[31] = 0x800FE314;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800FE960; return;
            }
            0x800FE314 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800FE3C4; return;
            }
            0x800FE31C => {
                cyc += 2;
                p.r[31] = 0x800FE324;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800FEC8C; return;
            }
            0x800FE324 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800FE3C4; return;
            }
            0x800FE32C => {
                cyc += 2;
                p.r[31] = 0x800FE334;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800FEA68; return;
            }
            0x800FE334 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800FE3C4; return;
            }
            0x800FE33C => {
                cyc += 2;
                p.r[31] = 0x800FE344;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800FED98; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fe344(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800FE344 => {
                cyc += 2;
                cur_pc = 0x800FE3C4;
            }
            0x800FE34C => {
                cyc += 2;
                p.r[31] = 0x800FE354;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800FEF98; return;
            }
            0x800FE354 => {
                cyc += 2;
                cur_pc = 0x800FE3C4;
            }
            0x800FE35C => {
                cyc += 2;
                p.r[31] = 0x800FE364;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800FF090; return;
            }
            0x800FE364 => {
                cyc += 2;
                cur_pc = 0x800FE3C4;
            }
            0x800FE36C => {
                cyc += 2;
                p.r[31] = 0x800FE374;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800FF19C; return;
            }
            0x800FE374 => {
                cyc += 2;
                p.r[31] = 0x800FE37C;
                p.r[4] = 0x000002E3;
                p.cycles = cyc; p.pc = 0x8011526C; return;
            }
            0x800FE37C => {
                cyc += 2;
                p.r[31] = 0x800FE384;
                p.r[4] = 0xFFFFFF8F;
                p.cycles = cyc; p.pc = 0x80115230; return;
            }
            0x800FE384 => {
                cyc += 2;
                cur_pc = 0x800FE3C4;
            }
            0x800FE38C => {
                cyc += 2;
                p.r[31] = 0x800FE394;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800FF2B0; return;
            }
            0x800FE394 => {
                cyc += 2;
                cur_pc = 0x800FE3C4;
            }
            0x800FE39C => {
                cyc += 2;
                p.r[31] = 0x800FE3A4;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800FF4BC; return;
            }
            0x800FE3A4 => {
                cyc += 2;
                cur_pc = 0x800FE3C4;
            }
            0x800FE3AC => {
                cyc += 2;
                p.r[31] = 0x800FE3B4;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800FF3B8; return;
            }
            0x800FE3B4 => {
                cyc += 2;
                cur_pc = 0x800FE3C4;
            }
            0x800FE3BC => {
                cyc += 2;
                p.r[31] = 0x800FE3C4;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800FEE98; return;
            }
            0x800FE3C4 => {
                cyc += 6;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000004E)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000050)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800FE3E0 } else { 0x800FE3DC };
            }
            0x800FE3DC => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800FE3E0;
            }
            0x800FE3E0 => {
                cyc += 4;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800FE3F4 } else { 0x800FE3F0 };
            }
            0x800FE3F0 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800FE3F4;
            }
            0x800FE3F4 => {
                cyc += 7;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x0000004A), p.r[3] as u16);
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000052)) as u32;
                p.r[4] = p.r[16];
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800FE410;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800FE478; return;
            }
            0x800FE410 => {
                cyc += 26;
                p.r[2] = 0x0000003C;
                p.w16(p.r[16].wrapping_add(0x00000014), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000003A)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000008E)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                p.r[3] = 0x51EB0000;
                p.r[3] = 0x51EB851F;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[3] = ((p.r[6] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x0000008C), p.r[3] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000007C)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000084), p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800FE478 => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w16(p.r[4].wrapping_add(0x00000052), p.r[5] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000052)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                let b_taken = (p.r[2] as i32) >= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800FE4A8; return; }
                cur_pc = 0x800FE4A4;
            }
            0x800FE4A4 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000003);
                p.cycles = cyc; p.pc = 0x800FE4A8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fe4a8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800FE4A8 => {
                cyc += 14;
                p.r[2] = ((p.r[2] as i32) >> 2) as u32;
                p.w16(p.r[4].wrapping_add(0x00000054), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000052)) as u32;
                p.r[3] = 0x55550000;
                p.r[3] = 0x55555556;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 15) as u32;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[2] = p.r[6].wrapping_sub(p.r[2]);
                p.w16(p.r[4].wrapping_add(0x0000005A), p.r[2] as u16);
                p.r[31] = 0x800FE4E0;
                p.cycles = cyc; p.pc = 0x800FF878; return;
            }
            0x800FE4E0 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800FE4F0 => {
                cyc += 3;
                p.r[2] = 0x00000080;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = if (p.r[4] as i32) < 129 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800FE608; return; }
                cur_pc = 0x800FE4FC;
            }
            0x800FE4FC => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000040;
                cur_pc = if b_taken { 0x800FE580 } else { 0x800FE504 };
            }
            0x800FE504 => {
                cyc += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = if (p.r[4] as i32) < 65 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800FE5F8; return; }
                cur_pc = 0x800FE50C;
            }
            0x800FE50C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000020;
                cur_pc = if b_taken { 0x800FE548 } else { 0x800FE514 };
            }
            0x800FE514 => {
                cyc += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = if (p.r[4] as i32) < 33 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800FE5F0; return; }
                cur_pc = 0x800FE51C;
            }
            0x800FE51C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000010;
                cur_pc = if b_taken { 0x800FE534 } else { 0x800FE524 };
            }
            0x800FE524 => {
                cyc += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x0000005C;
                if b_taken { p.cycles = cyc; p.pc = 0x800FE624; return; }
                cur_pc = 0x800FE52C;
            }
            0x800FE52C => {
                cyc += 2;
                p.r[2] = 0x00000077;
                p.cycles = cyc; p.pc = 0x800FE624; return;
            }
            0x800FE534 => {
                cyc += 3;
                p.r[2] = 0x00000030;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x0000007F;
                if b_taken { p.cycles = cyc; p.pc = 0x800FE624; return; }
                cur_pc = 0x800FE540;
            }
            0x800FE540 => {
                cyc += 2;
                p.r[2] = 0x00000077;
                p.cycles = cyc; p.pc = 0x800FE624; return;
            }
            0x800FE548 => {
                cyc += 3;
                p.r[2] = 0x00000060;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = if (p.r[4] as i32) < 97 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800FE600; return; }
                cur_pc = 0x800FE554;
            }
            0x800FE554 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000050;
                cur_pc = if b_taken { 0x800FE56C } else { 0x800FE55C };
            }
            0x800FE55C => {
                cyc += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x0000007D;
                if b_taken { p.cycles = cyc; p.pc = 0x800FE624; return; }
                cur_pc = 0x800FE564;
            }
            0x800FE564 => {
                cyc += 2;
                p.r[2] = 0x00000077;
                p.cycles = cyc; p.pc = 0x800FE624; return;
            }
            0x800FE56C => {
                cyc += 3;
                p.r[2] = 0x00000070;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x0000006F;
                if b_taken { p.cycles = cyc; p.pc = 0x800FE624; return; }
                cur_pc = 0x800FE578;
            }
            0x800FE578 => {
                cyc += 2;
                p.r[2] = 0x00000077;
                p.cycles = cyc; p.pc = 0x800FE624; return;
            }
            0x800FE580 => {
                cyc += 3;
                p.r[2] = 0x000000C0;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = if (p.r[4] as i32) < 193 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800FE618; return; }
                cur_pc = 0x800FE58C;
            }
            0x800FE58C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000A0;
                if b_taken { p.cycles = cyc; p.pc = 0x800FE5B8; return; }
                cur_pc = 0x800FE594;
            }
            0x800FE594 => {
                cyc += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = if (p.r[4] as i32) < 161 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800FE610; return; }
                cur_pc = 0x800FE59C;
            }
            0x800FE59C => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000077;
                if b_taken { p.cycles = cyc; p.pc = 0x800FE624; return; }
                cur_pc = 0x800FE5A4;
            }
            0x800FE5A4 => {
                cyc += 3;
                p.r[2] = 0x000000B0;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x00000067;
                if b_taken { p.cycles = cyc; p.pc = 0x800FE624; return; }
                cur_pc = 0x800FE5B0;
            }
            0x800FE5B0 => {
                cyc += 2;
                p.r[2] = 0x00000077;
                p.cycles = cyc; p.pc = 0x800FE624; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fe5b8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800FE5B8 => {
                cyc += 3;
                p.r[2] = 0x000000E0;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = if (p.r[4] as i32) < 225 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800FE620 } else { 0x800FE5C4 };
            }
            0x800FE5C4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000D0;
                cur_pc = if b_taken { 0x800FE5DC } else { 0x800FE5CC };
            }
            0x800FE5CC => {
                cyc += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x00000071;
                cur_pc = if b_taken { 0x800FE624 } else { 0x800FE5D4 };
            }
            0x800FE5D4 => {
                cyc += 2;
                p.r[2] = 0x00000077;
                cur_pc = 0x800FE624;
            }
            0x800FE5DC => {
                cyc += 3;
                p.r[2] = 0x000000F0;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x0000007F;
                cur_pc = if b_taken { 0x800FE624 } else { 0x800FE5E8 };
            }
            0x800FE5E8 => {
                cyc += 2;
                p.r[2] = 0x00000077;
                cur_pc = 0x800FE624;
            }
            0x800FE5F0 => {
                cyc += 2;
                p.r[2] = 0x00000060;
                cur_pc = 0x800FE624;
            }
            0x800FE5F8 => {
                cyc += 2;
                p.r[2] = 0x00000065;
                cur_pc = 0x800FE624;
            }
            0x800FE600 => {
                cyc += 2;
                p.r[2] = 0x00000079;
                cur_pc = 0x800FE624;
            }
            0x800FE608 => {
                cyc += 2;
                p.r[2] = 0x00000083;
                cur_pc = 0x800FE624;
            }
            0x800FE610 => {
                cyc += 2;
                p.r[2] = 0x0000008D;
                cur_pc = 0x800FE624;
            }
            0x800FE618 => {
                cyc += 2;
                p.r[2] = 0x0000005C;
                cur_pc = 0x800FE624;
            }
            0x800FE620 => {
                cyc += 1;
                p.r[2] = 0x0000007F;
                cur_pc = 0x800FE624;
            }
            0x800FE624 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800FE62C => {
                cyc += 48;
                p.r[2] = 0x00000005;
                p.r[3] = 0x00000002;
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = 0x0000005C;
                p.w16(p.r[4].wrapping_add(0x0000005C), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000052), p.r[2] as u16);
                p.r[2] = 0x00000046;
                p.r[5] = 0x0000004B;
                p.w16(p.r[4].wrapping_add(0x00000056), p.r[2] as u16);
                p.r[2] = 0x00000003;
                p.r[6] = 0x00000020;
                p.w16(p.r[4].wrapping_add(0x0000005E), p.r[3] as u16);
                p.r[3] = 0x0000002C;
                p.w16(p.r[4].wrapping_add(0x0000006A), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x0000006C), p.r[2] as u16);
                p.r[2] = 0x00000042;
                p.r[7] = 0x00000050;
                p.w16(p.r[4].wrapping_add(0x00000042), p.r[6] as u16);
                p.w16(p.r[4].wrapping_add(0x00000044), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000046), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = 0x00000038;
                p.w16(p.r[4].wrapping_add(0x0000004C), p.r[7] as u16);
                p.w16(p.r[4].wrapping_add(0x0000004E), p.r[2] as u16);
                p.r[2] = 0xFFFFFFDF;
                p.w16(p.r[4].wrapping_add(0x00000050), p.r[2] as u16);
                p.r[2] = 0xFFFFFFDC;
                p.w16(p.r[4].wrapping_add(0x000000D8), p.r[2] as u16);
                p.r[2] = 0x00000009;
                p.w16(p.r[4].wrapping_add(0x000000DA), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x000000DC), p.r[2] as u16);
                p.r[2] = 0x00000078;
                p.w16(p.r[4].wrapping_add(0x000000E0), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E2), p.r[6] as u16);
                p.w16(p.r[4].wrapping_add(0x000000E4), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000003A), p.r[2] as u16);
                p.r[2] = 0x0000001E;
                p.w16(p.r[4].wrapping_add(0x0000007A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000048)) as u32;
                p.r[3] = 0x55550000;
                p.r[3] = 0x55555556;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 15) as u32;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = 0x00000258;
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_sub(p.r[2]);
                cur_pc = 0x800FE6EC;
            }
            0x800FE6EC => {
                cyc += 20;
                p.w16(p.r[4].wrapping_add(0x0000003E), p.r[2] as u16);
                p.r[2] = 0x0000005A;
                p.w16(p.r[4].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = 0x00000010;
                p.w16(p.r[4].wrapping_add(0x0000002A), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000034), p.r[2] as u16);
                p.r[2] = 0x00000019;
                p.w8(p.r[4].wrapping_add(0x0000000E), 0u32 as u8);
                p.w16(p.r[4].wrapping_add(0x0000007C), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x0000007E), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x00000080), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000082), p.r[2] as u16);
                p.r[2] = 0x00000064;
                p.w16(p.r[4].wrapping_add(0x0000008E), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000086), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000088), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000008A), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000090), p.r[7] as u16);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800FE73C => {
                cyc += 48;
                p.r[2] = 0x00000008;
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = 0x00000001;
                p.w16(p.r[4].wrapping_add(0x0000005C), p.r[2] as u16);
                p.r[2] = 0x00000060;
                p.w16(p.r[4].wrapping_add(0x00000052), p.r[2] as u16);
                p.r[2] = 0x00000019;
                p.r[3] = 0x00000002;
                p.w16(p.r[4].wrapping_add(0x00000056), p.r[2] as u16);
                p.r[2] = 0x00000028;
                p.w16(p.r[4].wrapping_add(0x0000005E), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000006A), p.r[2] as u16);
                p.r[2] = 0x00000004;
                p.w16(p.r[4].wrapping_add(0x0000006C), p.r[2] as u16);
                p.r[2] = 0x00000042;
                p.w16(p.r[4].wrapping_add(0x0000006E), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000042), p.r[2] as u16);
                p.r[2] = 0x00000021;
                p.w16(p.r[4].wrapping_add(0x00000044), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000046), p.r[2] as u16);
                p.r[2] = 0x00000056;
                p.r[3] = 0x00000064;
                p.w16(p.r[4].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = 0x00000040;
                p.w16(p.r[4].wrapping_add(0x0000004C), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000004E), p.r[2] as u16);
                p.r[2] = 0xFFFFFFB4;
                p.w16(p.r[4].wrapping_add(0x00000050), p.r[2] as u16);
                p.r[2] = 0xFFFFFFE8;
                p.w16(p.r[4].wrapping_add(0x000000D8), p.r[2] as u16);
                p.r[2] = 0x00000037;
                p.w16(p.r[4].wrapping_add(0x000000DA), p.r[2] as u16);
                p.r[2] = 0xFFFFFFF4;
                p.w16(p.r[4].wrapping_add(0x000000DC), p.r[2] as u16);
                p.r[2] = 0x0000000C;
                p.w16(p.r[4].wrapping_add(0x000000E0), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E2), p.r[2] as u16);
                p.r[2] = 0x0000002C;
                p.w16(p.r[4].wrapping_add(0x000000E4), p.r[2] as u16);
                p.r[2] = 0x0000006E;
                p.w16(p.r[4].wrapping_add(0x0000003A), p.r[2] as u16);
                p.r[2] = 0x00000023;
                p.w16(p.r[4].wrapping_add(0x0000007A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000048)) as u32;
                                p.w16(p.r[4].wrapping_add(0x0000003E), p.r[2] as u16);
                p.r[2] = 0x0000005A;
                p.w16(p.r[4].wrapping_add(0x00000024), p.r[2] as u16);
                cur_pc = 0x800FE7FC;
            }
            0x800FE7FC => {
                cyc += 23;
                p.r[2] = 0x00000208;
                p.w16(p.r[4].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[2] = 0x00000001;
                p.w8(p.r[4].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0x00000018;
                p.w16(p.r[4].wrapping_add(0x00000034), p.r[2] as u16);
                p.w8(p.r[4].wrapping_add(0x0000000E), 0u32 as u8);
                p.w16(p.r[4].wrapping_add(0x0000007C), p.r[3] as u16);
                p.r[3] = 0x0000000A;
                p.r[2] = 0x00000050;
                p.w16(p.r[4].wrapping_add(0x0000007E), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000080), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000082), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000008E), p.r[2] as u16);
                p.r[2] = 0x00000E10;
                p.w16(p.r[4].wrapping_add(0x00000086), p.r[2] as u16);
                p.r[2] = 0x0000012C;
                p.w16(p.r[4].wrapping_add(0x00000088), p.r[2] as u16);
                p.r[2] = 0x00000258;
                p.w16(p.r[4].wrapping_add(0x0000008A), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000090), p.r[3] as u16);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fe858(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800FE858 => {
                cyc += 48;
                p.r[2] = 0x00000006;
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = 0x00000003;
                p.w16(p.r[4].wrapping_add(0x0000005C), p.r[2] as u16);
                p.r[2] = 0x0000007F;
                p.w16(p.r[4].wrapping_add(0x00000052), p.r[2] as u16);
                p.r[2] = 0x00000067;
                p.w16(p.r[4].wrapping_add(0x00000056), p.r[2] as u16);
                p.r[2] = 0x00000002;
                p.r[5] = 0x00000014;
                p.r[3] = 0x00000006;
                p.w16(p.r[4].wrapping_add(0x0000005E), p.r[2] as u16);
                p.r[2] = 0x00000010;
                p.w16(p.r[4].wrapping_add(0x0000006A), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x0000006C), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000042), p.r[2] as u16);
                p.r[2] = 0x00000011;
                p.w16(p.r[4].wrapping_add(0x00000044), p.r[2] as u16);
                p.r[2] = 0x00000020;
                p.w16(p.r[4].wrapping_add(0x00000046), p.r[2] as u16);
                p.r[2] = 0x00000034;
                p.w16(p.r[4].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = 0x0000004B;
                p.w16(p.r[4].wrapping_add(0x0000004C), p.r[2] as u16);
                p.r[2] = 0x0000003A;
                p.w16(p.r[4].wrapping_add(0x0000004E), p.r[2] as u16);
                p.r[2] = 0xFFFFFFC2;
                p.w16(p.r[4].wrapping_add(0x00000050), p.r[2] as u16);
                p.r[2] = 0xFFFFFFE4;
                p.w16(p.r[4].wrapping_add(0x000000D8), p.r[2] as u16);
                p.r[2] = 0x0000002A;
                p.w16(p.r[4].wrapping_add(0x000000DA), p.r[2] as u16);
                p.r[2] = 0xFFFFFFF7;
                p.w16(p.r[4].wrapping_add(0x000000DC), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x000000E0), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E2), p.r[2] as u16);
                p.r[2] = 0x0000001E;
                p.r[3] = 0x00000064;
                p.w16(p.r[4].wrapping_add(0x000000E4), p.r[2] as u16);
                p.r[2] = 0x00000019;
                p.w16(p.r[4].wrapping_add(0x0000003A), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000007A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000048)) as u32;
                                p.w16(p.r[4].wrapping_add(0x0000003E), p.r[2] as u16);
                p.r[2] = 0x00000028;
                p.w16(p.r[4].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = 0x00000258;
                cur_pc = 0x800FE918;
            }
            0x800FE918 => {
                cyc += 18;
                p.w16(p.r[4].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[2] = 0x00000002;
                p.w8(p.r[4].wrapping_add(0x0000000E), p.r[2] as u8);
                p.r[2] = 0x00000050;
                p.w16(p.r[4].wrapping_add(0x0000007C), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x0000007E), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000080), p.r[2] as u16);
                p.r[2] = 0x00000384;
                p.w16(p.r[4].wrapping_add(0x00000082), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000008E), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x00000086), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000088), p.r[2] as u16);
                p.r[2] = 0x0000012C;
                p.w16(p.r[4].wrapping_add(0x0000008A), p.r[2] as u16);
                p.r[2] = 0x00000046;
                p.w16(p.r[4].wrapping_add(0x00000090), p.r[2] as u16);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800FE960 => {
                cyc += 48;
                p.r[2] = 0x00000006;
                p.r[3] = 0x00000002;
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = 0x00000065;
                p.w16(p.r[4].wrapping_add(0x0000005C), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000052), p.r[2] as u16);
                p.r[2] = 0x0000006E;
                p.w16(p.r[4].wrapping_add(0x00000056), p.r[2] as u16);
                p.r[2] = 0x0000000F;
                p.w16(p.r[4].wrapping_add(0x0000005E), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000006A), p.r[2] as u16);
                p.r[2] = 0x00000003;
                p.w16(p.r[4].wrapping_add(0x0000006C), p.r[2] as u16);
                p.r[2] = 0x0000001A;
                p.w16(p.r[4].wrapping_add(0x0000006E), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000042), p.r[2] as u16);
                p.r[2] = 0x0000001F;
                p.w16(p.r[4].wrapping_add(0x00000044), p.r[2] as u16);
                p.r[2] = 0x00000020;
                p.w16(p.r[4].wrapping_add(0x00000046), p.r[2] as u16);
                p.r[2] = 0x00000038;
                p.w16(p.r[4].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = 0x0000005A;
                p.w16(p.r[4].wrapping_add(0x0000004C), p.r[2] as u16);
                p.r[2] = 0x00000040;
                p.w16(p.r[4].wrapping_add(0x0000004E), p.r[2] as u16);
                p.r[2] = 0xFFFFFFC3;
                p.w16(p.r[4].wrapping_add(0x00000050), p.r[2] as u16);
                p.r[2] = 0xFFFFFFE7;
                p.w16(p.r[4].wrapping_add(0x000000D8), p.r[2] as u16);
                p.r[2] = 0x00000044;
                p.w16(p.r[4].wrapping_add(0x000000DA), p.r[2] as u16);
                p.r[2] = 0x0000000B;
                p.w16(p.r[4].wrapping_add(0x000000DC), p.r[2] as u16);
                p.r[2] = 0x0000000A;
                p.w16(p.r[4].wrapping_add(0x000000E0), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E2), p.r[2] as u16);
                p.r[2] = 0x00000021;
                p.w16(p.r[4].wrapping_add(0x000000E4), p.r[2] as u16);
                p.r[2] = 0x00000082;
                p.r[5] = 0x0000001E;
                p.w16(p.r[4].wrapping_add(0x0000003A), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000007A), p.r[5] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000048)) as u32;
                p.r[3] = 0x0000003C;
                p.w16(p.r[4].wrapping_add(0x0000003E), p.r[2] as u16);
                p.r[2] = 0x000001B8;
                p.w16(p.r[4].wrapping_add(0x00000024), p.r[3] as u16);
                cur_pc = 0x800FEA20;
            }
            0x800FEA20 => {
                cyc += 18;
                p.w16(p.r[4].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[2] = 0x00000010;
                p.w16(p.r[4].wrapping_add(0x00000034), p.r[2] as u16);
                p.r[2] = 0x00000028;
                p.w8(p.r[4].wrapping_add(0x0000000E), 0u32 as u8);
                p.w16(p.r[4].wrapping_add(0x0000007C), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000007E), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000080), p.r[2] as u16);
                p.r[2] = 0x00000064;
                p.w16(p.r[4].wrapping_add(0x00000082), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000008E), p.r[2] as u16);
                p.r[2] = 0x0000012C;
                p.w16(p.r[4].wrapping_add(0x00000086), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000088), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000008A), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000090), p.r[5] as u16);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800FEA68 => {
                cyc += 48;
                p.r[2] = 0x0000000B;
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = 0x00000003;
                p.w16(p.r[4].wrapping_add(0x0000005C), p.r[2] as u16);
                p.r[2] = 0x0000007D;
                p.w16(p.r[4].wrapping_add(0x00000052), p.r[2] as u16);
                p.r[2] = 0x0000006E;
                p.w16(p.r[4].wrapping_add(0x00000056), p.r[2] as u16);
                p.r[2] = 0x00000002;
                p.w16(p.r[4].wrapping_add(0x0000005E), p.r[2] as u16);
                p.r[2] = 0xFFFFFFBA;
                p.r[5] = 0x00000005;
                p.w16(p.r[4].wrapping_add(0x0000006A), p.r[2] as u16);
                p.r[2] = 0x00000011;
                p.w16(p.r[4].wrapping_add(0x0000006C), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x00000042), p.r[2] as u16);
                p.r[2] = 0x0000000D;
                p.w16(p.r[4].wrapping_add(0x00000044), p.r[2] as u16);
                p.r[2] = 0x00000020;
                p.w16(p.r[4].wrapping_add(0x00000046), p.r[2] as u16);
                p.r[2] = 0x00000035;
                p.r[3] = 0x00000041;
                p.w16(p.r[4].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = 0x00000032;
                p.w16(p.r[4].wrapping_add(0x0000004C), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000004E), p.r[2] as u16);
                p.r[2] = 0xFFFFFFD7;
                p.w16(p.r[4].wrapping_add(0x00000050), p.r[2] as u16);
                p.r[2] = 0xFFFFFFF3;
                p.w16(p.r[4].wrapping_add(0x000000D8), p.r[2] as u16);
                p.r[2] = 0x00000012;
                p.w16(p.r[4].wrapping_add(0x000000DA), p.r[2] as u16);
                p.r[2] = 0x00000009;
                p.w16(p.r[4].wrapping_add(0x000000DC), p.r[2] as u16);
                p.r[2] = 0xFFFFFFEF;
                p.w16(p.r[4].wrapping_add(0x000000E0), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E2), p.r[2] as u16);
                p.r[2] = 0x00000023;
                p.w16(p.r[4].wrapping_add(0x000000E4), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000003A), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000007A), p.r[5] as u16);
                p.r[3] = p.r16(p.r[4].wrapping_add(0x00000048)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[4].wrapping_add(0x0000003E), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x800FEB28; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800feb28(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800FEB28 => {
                cyc += 25;
                p.r[2] = 0x0000004B;
                p.w16(p.r[4].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = 0x00000280;
                p.w16(p.r[4].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[2] = 0x00000001;
                p.w8(p.r[4].wrapping_add(0x0000000E), p.r[2] as u8);
                p.r[2] = 0x0000005A;
                p.w16(p.r[4].wrapping_add(0x0000007C), p.r[2] as u16);
                p.r[2] = 0x0000003C;
                p.w16(p.r[4].wrapping_add(0x0000007E), p.r[2] as u16);
                p.r[2] = 0x0000000A;
                p.w16(p.r[4].wrapping_add(0x00000080), p.r[2] as u16);
                p.r[2] = 0x0000001E;
                p.w16(p.r[4].wrapping_add(0x00000082), p.r[2] as u16);
                p.r[2] = 0x00000007;
                p.r[3] = 0x0000012C;
                p.w16(p.r[4].wrapping_add(0x0000008E), p.r[2] as u16);
                p.r[2] = 0x00000708;
                p.w16(p.r[4].wrapping_add(0x00000086), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000088), p.r[2] as u16);
                p.r[2] = 0x00000050;
                p.w16(p.r[4].wrapping_add(0x0000008A), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000090), p.r[2] as u16);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800FEB8C => {
                cyc += 48;
                p.r[2] = 0x00000005;
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = 0x00000003;
                p.w16(p.r[4].wrapping_add(0x0000005C), p.r[2] as u16);
                p.r[2] = 0x00000079;
                p.r[3] = 0x0000005A;
                p.w16(p.r[4].wrapping_add(0x00000052), p.r[2] as u16);
                p.r[2] = 0x00000002;
                p.w16(p.r[4].wrapping_add(0x00000056), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000005E), p.r[2] as u16);
                p.r[2] = 0x00000028;
                p.w16(p.r[4].wrapping_add(0x0000006A), p.r[2] as u16);
                p.r[2] = 0x00000005;
                p.w16(p.r[4].wrapping_add(0x0000006C), p.r[2] as u16);
                p.r[2] = 0x00000011;
                p.w16(p.r[4].wrapping_add(0x00000042), p.r[2] as u16);
                p.r[2] = 0x00000010;
                p.w16(p.r[4].wrapping_add(0x00000044), p.r[2] as u16);
                p.r[2] = 0x00000020;
                p.w16(p.r[4].wrapping_add(0x00000046), p.r[2] as u16);
                p.r[2] = 0x00000049;
                p.w16(p.r[4].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = 0x00000041;
                p.w16(p.r[4].wrapping_add(0x0000004C), p.r[2] as u16);
                p.r[2] = 0x00000029;
                p.w16(p.r[4].wrapping_add(0x0000004E), p.r[2] as u16);
                p.r[2] = 0xFFFFFFCA;
                p.w16(p.r[4].wrapping_add(0x00000050), p.r[2] as u16);
                p.r[2] = 0xFFFFFFEB;
                p.w16(p.r[4].wrapping_add(0x000000D8), p.r[2] as u16);
                p.r[2] = 0x00000009;
                p.w16(p.r[4].wrapping_add(0x000000DA), p.r[2] as u16);
                p.r[2] = 0x00000013;
                p.w16(p.r[4].wrapping_add(0x000000DC), p.r[2] as u16);
                p.r[2] = 0xFFFFFFF8;
                p.w16(p.r[4].wrapping_add(0x000000E0), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E2), p.r[2] as u16);
                p.r[2] = 0x0000002C;
                p.w16(p.r[4].wrapping_add(0x000000E4), p.r[2] as u16);
                p.r[2] = 0x0000000F;
                p.w16(p.r[4].wrapping_add(0x0000003A), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000007A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000048)) as u32;
                p.r[3] = 0x00000050;
                p.w16(p.r[4].wrapping_add(0x0000003E), p.r[2] as u16);
                p.r[2] = 0x0000003C;
                p.w16(p.r[4].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = 0x000001E0;
                cur_pc = 0x800FEC4C;
            }
            0x800FEC4C => {
                cyc += 16;
                p.w16(p.r[4].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[2] = 0x00000003;
                p.w8(p.r[4].wrapping_add(0x0000000E), p.r[2] as u8);
                p.r[2] = 0x00000032;
                p.w16(p.r[4].wrapping_add(0x0000007C), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000007E), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000080), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000082), p.r[2] as u16);
                p.r[2] = 0x00000258;
                p.w16(p.r[4].wrapping_add(0x0000008E), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000086), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000088), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000008A), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000090), p.r[3] as u16);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800FEC8C => {
                cyc += 48;
                p.r[2] = 0x00000005;
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = 0x00000004;
                p.w16(p.r[4].wrapping_add(0x0000005C), p.r[2] as u16);
                p.r[2] = 0x0000006F;
                p.r[3] = 0x00000055;
                p.w16(p.r[4].wrapping_add(0x00000052), p.r[2] as u16);
                p.r[2] = 0x00000002;
                p.r[6] = 0x0000003C;
                p.r[5] = 0x00000008;
                p.w16(p.r[4].wrapping_add(0x00000056), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000005E), p.r[2] as u16);
                p.r[2] = 0x0000000E;
                p.w16(p.r[4].wrapping_add(0x0000006A), p.r[6] as u16);
                p.w16(p.r[4].wrapping_add(0x0000006C), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x00000042), p.r[2] as u16);
                p.r[2] = 0x00000012;
                p.w16(p.r[4].wrapping_add(0x00000044), p.r[2] as u16);
                p.r[2] = 0x00000020;
                p.w16(p.r[4].wrapping_add(0x00000046), p.r[2] as u16);
                p.r[2] = 0x00000034;
                p.w16(p.r[4].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = 0x0000003B;
                p.w16(p.r[4].wrapping_add(0x0000004C), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000004E), p.r[2] as u16);
                p.r[2] = 0xFFFFFFB5;
                p.w16(p.r[4].wrapping_add(0x00000050), p.r[2] as u16);
                p.r[2] = 0xFFFFFFE5;
                p.w16(p.r[4].wrapping_add(0x000000D8), p.r[2] as u16);
                p.r[2] = 0x00000003;
                p.w16(p.r[4].wrapping_add(0x000000DA), p.r[6] as u16);
                p.w16(p.r[4].wrapping_add(0x000000DC), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x000000E0), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E2), p.r[2] as u16);
                p.r[2] = 0x0000001E;
                p.w16(p.r[4].wrapping_add(0x000000E4), p.r[2] as u16);
                p.r[2] = 0x00000064;
                p.w16(p.r[4].wrapping_add(0x0000003A), p.r[2] as u16);
                p.r[2] = 0x00000019;
                p.w16(p.r[4].wrapping_add(0x0000007A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000048)) as u32;
                p.r[3] = 0x00000258;
                p.w16(p.r[4].wrapping_add(0x0000003E), p.r[2] as u16);
                p.r[2] = 0x0000006E;
                p.w16(p.r[4].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = 0x00000230;
                p.w16(p.r[4].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[2] = 0x00000002;
                cur_pc = 0x800FED4C;
            }
            0x800FED4C => {
                cyc += 19;
                p.w8(p.r[4].wrapping_add(0x0000000E), p.r[2] as u8);
                p.r[2] = 0x00000032;
                p.w16(p.r[4].wrapping_add(0x0000007C), p.r[2] as u16);
                p.r[2] = 0x0000000A;
                p.w16(p.r[4].wrapping_add(0x0000007E), p.r[2] as u16);
                p.r[2] = 0x00000014;
                p.w16(p.r[4].wrapping_add(0x00000080), p.r[2] as u16);
                p.r[2] = 0x00000028;
                p.w16(p.r[4].wrapping_add(0x00000082), p.r[2] as u16);
                p.r[2] = 0x00000050;
                p.w16(p.r[4].wrapping_add(0x0000008E), p.r[2] as u16);
                p.r[2] = 0x000004B0;
                p.w16(p.r[4].wrapping_add(0x00000086), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000088), p.r[2] as u16);
                p.r[2] = 0x00000046;
                p.w16(p.r[4].wrapping_add(0x0000008A), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000090), p.r[2] as u16);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fed98(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800FED98 => {
                cyc += 48;
                p.r[2] = 0x0000000A;
                p.r[3] = 0x00000002;
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = 0x00000083;
                p.w16(p.r[4].wrapping_add(0x0000005C), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000052), p.r[2] as u16);
                p.r[2] = 0x0000006E;
                p.r[5] = 0x0000000F;
                p.w16(p.r[4].wrapping_add(0x00000056), p.r[2] as u16);
                p.r[2] = 0x00000003;
                p.w16(p.r[4].wrapping_add(0x0000005E), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000006A), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x0000006C), p.r[2] as u16);
                p.r[2] = 0x00000010;
                p.w16(p.r[4].wrapping_add(0x00000042), p.r[2] as u16);
                p.r[2] = 0x00000011;
                p.w16(p.r[4].wrapping_add(0x00000044), p.r[2] as u16);
                p.r[2] = 0x00000020;
                p.r[3] = 0x00000034;
                p.r[6] = 0x00000046;
                p.w16(p.r[4].wrapping_add(0x00000046), p.r[2] as u16);
                p.r[2] = 0x00000030;
                p.w16(p.r[4].wrapping_add(0x00000048), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000004C), p.r[6] as u16);
                p.w16(p.r[4].wrapping_add(0x0000004E), p.r[2] as u16);
                p.r[2] = 0xFFFFFFC2;
                p.w16(p.r[4].wrapping_add(0x00000050), p.r[2] as u16);
                p.r[2] = 0xFFFFFFE8;
                p.w16(p.r[4].wrapping_add(0x000000D8), p.r[2] as u16);
                p.r[2] = 0x00000008;
                p.w16(p.r[4].wrapping_add(0x000000DA), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x000000DC), p.r[2] as u16);
                p.r[2] = 0xFFFFFFF2;
                p.r[3] = 0x0000001E;
                p.w16(p.r[4].wrapping_add(0x000000E0), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E2), p.r[2] as u16);
                p.r[2] = 0x0000005A;
                p.w16(p.r[4].wrapping_add(0x000000E4), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000003A), p.r[2] as u16);
                p.r[2] = 0x0000000D;
                p.w16(p.r[4].wrapping_add(0x0000007A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000048)) as u32;
                                p.w16(p.r[4].wrapping_add(0x0000003E), p.r[2] as u16);
                p.r[2] = 0x00000230;
                p.w16(p.r[4].wrapping_add(0x00000024), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[2] = 0x00000001;
                cur_pc = 0x800FEE58;
            }
            0x800FEE58 => {
                cyc += 16;
                p.w8(p.r[4].wrapping_add(0x0000000E), p.r[2] as u8);
                p.r[2] = 0x0000003C;
                p.w16(p.r[4].wrapping_add(0x0000007C), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000007E), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000080), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000082), p.r[2] as u16);
                p.r[2] = 0x00000014;
                p.w16(p.r[4].wrapping_add(0x0000008E), p.r[2] as u16);
                p.r[2] = 0x00000384;
                p.w16(p.r[4].wrapping_add(0x00000086), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000088), p.r[2] as u16);
                p.r[2] = 0x0000012C;
                p.w16(p.r[4].wrapping_add(0x0000008A), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000090), p.r[6] as u16);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800FEE98 => {
                cyc += 48;
                p.r[2] = 0x00000006;
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = 0x00000003;
                p.w16(p.r[4].wrapping_add(0x0000005C), p.r[2] as u16);
                p.r[2] = 0x00000077;
                p.r[6] = 0x0000004B;
                p.w16(p.r[4].wrapping_add(0x00000052), p.r[2] as u16);
                p.r[2] = 0x00000002;
                p.r[3] = 0x00000019;
                p.w16(p.r[4].wrapping_add(0x00000056), p.r[6] as u16);
                p.w16(p.r[4].wrapping_add(0x0000005E), p.r[2] as u16);
                p.r[2] = 0x00000007;
                p.w16(p.r[4].wrapping_add(0x0000006A), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000006C), p.r[2] as u16);
                p.r[2] = 0x00000010;
                p.w16(p.r[4].wrapping_add(0x00000042), p.r[2] as u16);
                p.r[2] = 0x00000013;
                p.w16(p.r[4].wrapping_add(0x00000044), p.r[2] as u16);
                p.r[2] = 0x00000020;
                p.w16(p.r[4].wrapping_add(0x00000046), p.r[2] as u16);
                p.r[2] = 0x00000034;
                p.r[5] = 0x00000050;
                p.w16(p.r[4].wrapping_add(0x00000048), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000004C), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x0000004E), p.r[2] as u16);
                p.r[2] = 0xFFFFFFC0;
                p.w16(p.r[4].wrapping_add(0x00000050), p.r[2] as u16);
                p.r[2] = 0xFFFFFFE8;
                p.w16(p.r[4].wrapping_add(0x000000D8), p.r[2] as u16);
                p.r[2] = 0x00000028;
                p.w16(p.r[4].wrapping_add(0x000000DA), p.r[2] as u16);
                p.r[2] = 0x00000009;
                p.w16(p.r[4].wrapping_add(0x000000DC), p.r[2] as u16);
                p.r[2] = 0xFFFFFFF2;
                p.w16(p.r[4].wrapping_add(0x000000E0), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E2), p.r[2] as u16);
                p.r[2] = 0x0000001F;
                p.w16(p.r[4].wrapping_add(0x000000E4), p.r[2] as u16);
                p.r[2] = 0x00000064;
                p.w16(p.r[4].wrapping_add(0x0000003A), p.r[2] as u16);
                p.r[2] = 0x0000001C;
                p.w16(p.r[4].wrapping_add(0x0000007A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000048)) as u32;
                                p.w16(p.r[4].wrapping_add(0x0000003E), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000024), p.r[3] as u16);
                p.r[3] = 0x00000258;
                p.r[2] = 0x0000001E;
                cur_pc = 0x800FEF58;
            }
            0x800FEF58 => {
                cyc += 16;
                p.w16(p.r[4].wrapping_add(0x0000002A), p.r[3] as u16);
                p.w8(p.r[4].wrapping_add(0x0000000E), 0u32 as u8);
                p.w16(p.r[4].wrapping_add(0x0000007C), p.r[6] as u16);
                p.w16(p.r[4].wrapping_add(0x0000007E), p.r[2] as u16);
                p.r[2] = 0x0000000F;
                p.w16(p.r[4].wrapping_add(0x00000080), p.r[2] as u16);
                p.r[2] = 0x00000046;
                p.w16(p.r[4].wrapping_add(0x00000082), p.r[2] as u16);
                p.r[2] = 0x00000032;
                p.w16(p.r[4].wrapping_add(0x0000008E), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x00000086), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000088), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000008A), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000090), p.r[2] as u16);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800FEF98 => {
                cyc += 48;
                p.r[2] = 0x00000009;
                p.r[3] = 0x00000002;
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = 0x0000008D;
                p.w16(p.r[4].wrapping_add(0x0000005C), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000052), p.r[2] as u16);
                p.r[2] = 0x0000008C;
                p.r[6] = 0x00000014;
                p.w16(p.r[4].wrapping_add(0x00000056), p.r[2] as u16);
                p.r[2] = 0x00000005;
                p.w16(p.r[4].wrapping_add(0x0000005E), p.r[3] as u16);
                p.r[3] = 0x0000000C;
                p.r[5] = 0x00000020;
                p.w16(p.r[4].wrapping_add(0x0000006A), p.r[6] as u16);
                p.w16(p.r[4].wrapping_add(0x0000006C), p.r[2] as u16);
                p.r[2] = 0x00000048;
                p.w16(p.r[4].wrapping_add(0x00000042), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000044), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000046), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = 0x00000046;
                p.w16(p.r[4].wrapping_add(0x0000004C), p.r[2] as u16);
                p.r[2] = 0x00000038;
                p.w16(p.r[4].wrapping_add(0x0000004E), p.r[2] as u16);
                p.r[2] = 0xFFFFFFBA;
                p.w16(p.r[4].wrapping_add(0x00000050), p.r[2] as u16);
                p.r[2] = 0xFFFFFFF7;
                p.w16(p.r[4].wrapping_add(0x000000D8), p.r[2] as u16);
                p.r[2] = 0x00000025;
                p.w16(p.r[4].wrapping_add(0x000000DA), p.r[2] as u16);
                p.r[2] = 0x00000008;
                p.w16(p.r[4].wrapping_add(0x000000DC), p.r[2] as u16);
                p.r[2] = 0x00000006;
                p.w16(p.r[4].wrapping_add(0x000000E0), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E2), p.r[2] as u16);
                p.r[2] = 0x0000004B;
                p.w16(p.r[4].wrapping_add(0x000000E4), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x0000003A), p.r[2] as u16);
                p.r[2] = 0x0000000E;
                p.w16(p.r[4].wrapping_add(0x0000007A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000048)) as u32;
                                p.w16(p.r[4].wrapping_add(0x0000003E), p.r[2] as u16);
                p.r[2] = 0x00000280;
                p.w16(p.r[4].wrapping_add(0x00000024), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[2] = 0x00000001;
                p.w8(p.r[4].wrapping_add(0x0000000E), p.r[2] as u8);
                cur_pc = 0x800FF058;
            }
            0x800FF058 => {
                cyc += 14;
                p.r[2] = 0x00000032;
                p.w16(p.r[4].wrapping_add(0x0000007C), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000007E), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000080), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000082), p.r[2] as u16);
                p.r[2] = 0x00000258;
                p.w16(p.r[4].wrapping_add(0x0000008E), p.r[6] as u16);
                p.w16(p.r[4].wrapping_add(0x00000086), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000088), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000008A), p.r[2] as u16);
                p.r[2] = 0x0000005A;
                p.w16(p.r[4].wrapping_add(0x00000090), p.r[2] as u16);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ff090(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800FF090 => {
                cyc += 48;
                p.r[2] = 0x00000006;
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = 0x00000003;
                p.w16(p.r[4].wrapping_add(0x0000005C), p.r[2] as u16);
                p.r[2] = 0x00000067;
                p.w16(p.r[4].wrapping_add(0x00000052), p.r[2] as u16);
                p.r[2] = 0x0000004B;
                p.w16(p.r[4].wrapping_add(0x00000056), p.r[2] as u16);
                p.r[2] = 0x00000002;
                p.w16(p.r[4].wrapping_add(0x0000005E), p.r[2] as u16);
                p.r[2] = 0x00000037;
                p.w16(p.r[4].wrapping_add(0x0000006A), p.r[2] as u16);
                p.r[2] = 0x00000006;
                p.w16(p.r[4].wrapping_add(0x0000006C), p.r[2] as u16);
                p.r[2] = 0x0000000F;
                p.w16(p.r[4].wrapping_add(0x00000042), p.r[2] as u16);
                p.r[2] = 0x0000003C;
                p.w16(p.r[4].wrapping_add(0x00000044), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000046), p.r[2] as u16);
                p.r[2] = 0x00000074;
                p.w16(p.r[4].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = 0x00000064;
                p.w16(p.r[4].wrapping_add(0x0000004C), p.r[2] as u16);
                p.r[2] = 0x00000038;
                p.w16(p.r[4].wrapping_add(0x0000004E), p.r[2] as u16);
                p.r[2] = 0xFFFFFFC8;
                p.w16(p.r[4].wrapping_add(0x00000050), p.r[2] as u16);
                p.r[2] = 0xFFFFFFE7;
                p.w16(p.r[4].wrapping_add(0x000000D8), p.r[2] as u16);
                p.r[2] = 0x0000002E;
                p.w16(p.r[4].wrapping_add(0x000000DA), p.r[2] as u16);
                p.r[2] = 0xFFFFFFF2;
                p.w16(p.r[4].wrapping_add(0x000000DC), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E0), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E2), p.r[2] as u16);
                p.r[2] = 0x00000042;
                p.w16(p.r[4].wrapping_add(0x000000E4), p.r[2] as u16);
                p.r[2] = 0x0000006E;
                p.w16(p.r[4].wrapping_add(0x0000003A), p.r[2] as u16);
                p.r[2] = 0x0000001E;
                p.w16(p.r[4].wrapping_add(0x0000007A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000048)) as u32;
                p.r[3] = 0x00000041;
                p.w16(p.r[4].wrapping_add(0x0000003E), p.r[2] as u16);
                p.r[2] = 0x00000019;
                p.w16(p.r[4].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = 0x00000001;
                p.w8(p.r[4].wrapping_add(0x00000002), p.r[2] as u8);
                cur_pc = 0x800FF150;
            }
            0x800FF150 => {
                cyc += 19;
                p.r[2] = 0x000001E0;
                p.w16(p.r[4].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[2] = 0x00000003;
                p.w8(p.r[4].wrapping_add(0x0000000E), p.r[2] as u8);
                p.r[2] = 0x00000023;
                p.w16(p.r[4].wrapping_add(0x0000007C), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000007E), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000080), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000082), p.r[2] as u16);
                p.r[2] = 0x00000032;
                p.w16(p.r[4].wrapping_add(0x0000008E), p.r[2] as u16);
                p.r[2] = 0x00000258;
                p.w16(p.r[4].wrapping_add(0x00000086), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000088), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000008A), p.r[2] as u16);
                p.r[2] = 0x0000000A;
                p.w16(p.r[4].wrapping_add(0x00000090), p.r[2] as u16);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800FF19C => {
                cyc += 48;
                p.r[2] = 0x00000004;
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = 0x00000003;
                p.w16(p.r[4].wrapping_add(0x0000005C), p.r[2] as u16);
                p.r[2] = 0x0000005C;
                p.w16(p.r[4].wrapping_add(0x00000052), p.r[2] as u16);
                p.r[2] = 0x00000050;
                p.r[3] = 0x00000002;
                p.w16(p.r[4].wrapping_add(0x00000056), p.r[2] as u16);
                p.r[2] = 0x00000028;
                p.w16(p.r[4].wrapping_add(0x0000005E), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000006A), p.r[2] as u16);
                p.r[2] = 0x00000007;
                p.w16(p.r[4].wrapping_add(0x0000006C), p.r[2] as u16);
                p.r[2] = 0x00000020;
                p.w16(p.r[4].wrapping_add(0x0000006E), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000042), p.r[2] as u16);
                p.r[2] = 0x00000037;
                p.w16(p.r[4].wrapping_add(0x00000044), p.r[2] as u16);
                p.r[2] = 0x0000004B;
                p.w16(p.r[4].wrapping_add(0x00000046), p.r[2] as u16);
                p.r[2] = 0x0000004A;
                p.w16(p.r[4].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = 0x0000005A;
                p.w16(p.r[4].wrapping_add(0x0000004C), p.r[2] as u16);
                p.r[2] = 0x0000003D;
                p.w16(p.r[4].wrapping_add(0x0000004E), p.r[2] as u16);
                p.r[2] = 0xFFFFFFB1;
                p.w16(p.r[4].wrapping_add(0x00000050), p.r[2] as u16);
                p.r[2] = 0xFFFFFFE9;
                p.w16(p.r[4].wrapping_add(0x000000D8), p.r[2] as u16);
                p.r[2] = 0x00000035;
                p.w16(p.r[4].wrapping_add(0x000000DA), p.r[2] as u16);
                p.r[2] = 0x0000001D;
                p.w16(p.r[4].wrapping_add(0x000000DC), p.r[2] as u16);
                p.r[2] = 0x00000004;
                p.w16(p.r[4].wrapping_add(0x000000E0), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E2), p.r[2] as u16);
                p.r[2] = 0x0000003E;
                p.w16(p.r[4].wrapping_add(0x000000E4), p.r[2] as u16);
                p.r[2] = 0x00000078;
                p.w16(p.r[4].wrapping_add(0x0000003A), p.r[2] as u16);
                p.r[2] = 0x00000023;
                p.w16(p.r[4].wrapping_add(0x0000007A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000048)) as u32;
                                p.w16(p.r[4].wrapping_add(0x0000003E), p.r[2] as u16);
                p.r[2] = 0x000000B4;
                cur_pc = 0x800FF25C;
            }
            0x800FF25C => {
                cyc += 21;
                p.w16(p.r[4].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = 0x000001B8;
                p.w16(p.r[4].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[2] = 0x00000010;
                p.w16(p.r[4].wrapping_add(0x00000034), p.r[2] as u16);
                p.r[2] = 0x00000002;
                p.w8(p.r[4].wrapping_add(0x0000000E), p.r[2] as u8);
                p.r[2] = 0x00000064;
                p.w16(p.r[4].wrapping_add(0x0000007C), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000007E), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000080), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000082), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x0000008E), p.r[2] as u16);
                p.r[2] = 0x00000258;
                p.w16(p.r[4].wrapping_add(0x00000086), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000088), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000008A), p.r[2] as u16);
                p.r[2] = 0x0000000A;
                p.w16(p.r[4].wrapping_add(0x00000090), p.r[2] as u16);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800FF2B0 => {
                cyc += 48;
                p.r[2] = 0x00000006;
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = 0x00000003;
                p.w16(p.r[4].wrapping_add(0x0000005C), p.r[2] as u16);
                p.r[2] = 0x00000071;
                p.w16(p.r[4].wrapping_add(0x00000052), p.r[2] as u16);
                p.r[2] = 0x0000004B;
                p.w16(p.r[4].wrapping_add(0x00000056), p.r[2] as u16);
                p.r[2] = 0x00000002;
                p.w16(p.r[4].wrapping_add(0x0000005E), p.r[2] as u16);
                p.r[2] = 0x00000023;
                p.w16(p.r[4].wrapping_add(0x0000006A), p.r[2] as u16);
                p.r[2] = 0x00000007;
                p.w16(p.r[4].wrapping_add(0x0000006C), p.r[2] as u16);
                p.r[2] = 0x00000014;
                p.w16(p.r[4].wrapping_add(0x00000042), p.r[2] as u16);
                p.r[2] = 0x0000001B;
                p.w16(p.r[4].wrapping_add(0x00000044), p.r[2] as u16);
                p.r[2] = 0x00000020;
                p.r[5] = 0x00000032;
                p.w16(p.r[4].wrapping_add(0x00000046), p.r[2] as u16);
                p.r[2] = 0x00000069;
                p.w16(p.r[4].wrapping_add(0x00000048), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x0000004C), p.r[2] as u16);
                p.r[2] = 0x0000003C;
                p.w16(p.r[4].wrapping_add(0x0000004E), p.r[2] as u16);
                p.r[2] = 0xFFFFFF97;
                p.w16(p.r[4].wrapping_add(0x00000050), p.r[2] as u16);
                p.r[2] = 0xFFFFFFE4;
                p.w16(p.r[4].wrapping_add(0x000000D8), p.r[2] as u16);
                p.r[2] = 0x00000042;
                p.w16(p.r[4].wrapping_add(0x000000DA), p.r[2] as u16);
                p.r[2] = 0x00000008;
                p.w16(p.r[4].wrapping_add(0x000000DC), p.r[2] as u16);
                p.r[2] = 0x00000004;
                p.w16(p.r[4].wrapping_add(0x000000E0), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E2), p.r[2] as u16);
                p.r[2] = 0x00000024;
                p.w16(p.r[4].wrapping_add(0x000000E4), p.r[2] as u16);
                p.r[2] = 0x00000064;
                p.w16(p.r[4].wrapping_add(0x0000003A), p.r[2] as u16);
                p.r[2] = 0x00000019;
                p.w16(p.r[4].wrapping_add(0x0000007A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000048)) as u32;
                p.r[3] = 0x00000028;
                p.w16(p.r[4].wrapping_add(0x0000003E), p.r[2] as u16);
                p.r[2] = 0x00000230;
                p.w16(p.r[4].wrapping_add(0x00000024), p.r[3] as u16);
                p.cycles = cyc; p.pc = 0x800FF370; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ff370(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800FF370 => {
                cyc += 18;
                p.w16(p.r[4].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[2] = 0x00000010;
                p.w16(p.r[4].wrapping_add(0x00000034), p.r[2] as u16);
                p.r[2] = 0x0000002D;
                p.w8(p.r[4].wrapping_add(0x0000000E), 0u32 as u8);
                p.w16(p.r[4].wrapping_add(0x0000007C), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x0000007E), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x00000080), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000082), p.r[2] as u16);
                p.r[2] = 0x00000258;
                p.w16(p.r[4].wrapping_add(0x0000008E), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000086), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000088), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000008A), p.r[2] as u16);
                p.r[2] = 0x00000050;
                p.w16(p.r[4].wrapping_add(0x00000090), p.r[2] as u16);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800FF3B8 => {
                cyc += 48;
                p.r[2] = 0x00000006;
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = 0x00000003;
                p.w16(p.r[4].wrapping_add(0x0000005C), p.r[2] as u16);
                p.r[2] = 0x0000007F;
                p.w16(p.r[4].wrapping_add(0x00000052), p.r[2] as u16);
                p.r[2] = 0x00000096;
                p.w16(p.r[4].wrapping_add(0x00000056), p.r[2] as u16);
                p.r[2] = 0x00000002;
                p.w16(p.r[4].wrapping_add(0x0000005E), p.r[2] as u16);
                p.r[2] = 0x00000014;
                p.w16(p.r[4].wrapping_add(0x0000006A), p.r[2] as u16);
                p.r[2] = 0x00000006;
                p.r[3] = 0x0000001B;
                p.w16(p.r[4].wrapping_add(0x0000006C), p.r[2] as u16);
                p.r[2] = 0x00000042;
                p.w16(p.r[4].wrapping_add(0x00000042), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000044), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000046), p.r[2] as u16);
                p.r[2] = 0x0000006C;
                p.w16(p.r[4].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = 0x0000004B;
                p.w16(p.r[4].wrapping_add(0x0000004C), p.r[2] as u16);
                p.r[2] = 0x0000007E;
                p.w16(p.r[4].wrapping_add(0x0000004E), p.r[2] as u16);
                p.r[2] = 0xFFFFFF82;
                p.w16(p.r[4].wrapping_add(0x00000050), p.r[2] as u16);
                p.r[2] = 0xFFFFFFEE;
                p.w16(p.r[4].wrapping_add(0x000000D8), p.r[2] as u16);
                p.r[2] = 0x00000069;
                p.w16(p.r[4].wrapping_add(0x000000DA), p.r[2] as u16);
                p.r[2] = 0x00000032;
                p.w16(p.r[4].wrapping_add(0x000000DC), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x000000E0), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E2), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E4), p.r[2] as u16);
                p.r[2] = 0x000000D2;
                p.w16(p.r[4].wrapping_add(0x0000003A), p.r[2] as u16);
                p.r[2] = 0x0000003C;
                p.w16(p.r[4].wrapping_add(0x0000007A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000048)) as u32;
                p.r[3] = 0x00000258;
                p.w16(p.r[4].wrapping_add(0x0000003E), p.r[2] as u16);
                p.r[2] = 0x00000001;
                p.w8(p.r[4].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0x00000028;
                p.w16(p.r[4].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = 0x00000010;
                cur_pc = 0x800FF478;
            }
            0x800FF478 => {
                cyc += 17;
                p.w16(p.r[4].wrapping_add(0x0000002A), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000034), p.r[2] as u16);
                p.r[2] = 0x00000064;
                p.w8(p.r[4].wrapping_add(0x0000000E), 0u32 as u8);
                p.w16(p.r[4].wrapping_add(0x0000007C), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000007E), p.r[2] as u16);
                p.r[2] = 0x0000005A;
                p.w16(p.r[4].wrapping_add(0x00000080), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000082), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x0000008E), p.r[2] as u16);
                p.r[2] = 0x0000000A;
                p.w16(p.r[4].wrapping_add(0x00000086), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000088), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000008A), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000090), p.r[2] as u16);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800FF4BC => {
                cyc += 48;
                p.r[2] = 0x00000006;
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = 0x00000003;
                p.w16(p.r[4].wrapping_add(0x0000005C), p.r[2] as u16);
                p.r[2] = 0x0000007F;
                p.r[3] = 0x0000004B;
                p.w16(p.r[4].wrapping_add(0x00000052), p.r[2] as u16);
                p.r[2] = 0x00000002;
                p.w16(p.r[4].wrapping_add(0x00000056), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000005E), p.r[2] as u16);
                p.r[2] = 0x00000007;
                p.w16(p.r[4].wrapping_add(0x0000006A), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000006C), p.r[2] as u16);
                p.r[2] = 0x00000074;
                p.w16(p.r[4].wrapping_add(0x00000042), p.r[2] as u16);
                p.r[2] = 0x00000038;
                p.w16(p.r[4].wrapping_add(0x00000044), p.r[2] as u16);
                p.r[2] = 0x0000006A;
                p.w16(p.r[4].wrapping_add(0x00000046), p.r[2] as u16);
                p.r[2] = 0x000000AD;
                p.w16(p.r[4].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = 0x00000050;
                p.w16(p.r[4].wrapping_add(0x0000004C), p.r[2] as u16);
                p.r[2] = 0x000000D8;
                p.w16(p.r[4].wrapping_add(0x0000004E), p.r[2] as u16);
                p.r[2] = 0xFFFFFEF3;
                p.w16(p.r[4].wrapping_add(0x00000050), p.r[2] as u16);
                p.r[2] = 0xFFFFFFA9;
                p.w16(p.r[4].wrapping_add(0x000000D8), p.r[2] as u16);
                p.r[2] = 0x0000005A;
                p.w16(p.r[4].wrapping_add(0x000000DA), p.r[2] as u16);
                p.r[2] = 0x000000C8;
                p.w16(p.r[4].wrapping_add(0x000000DC), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E0), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E2), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E4), p.r[2] as u16);
                p.r[2] = 0x0000012C;
                p.r[3] = 0x00000064;
                p.w16(p.r[4].wrapping_add(0x0000003A), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000007A), p.r[3] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000048)) as u32;
                                p.w16(p.r[4].wrapping_add(0x0000003E), p.r[2] as u16);
                p.r[2] = 0x00000019;
                p.w16(p.r[4].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = 0x00000001;
                p.w8(p.r[4].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0x00000370;
                cur_pc = 0x800FF57C;
            }
            0x800FF57C => {
                cyc += 16;
                p.w16(p.r[4].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[2] = 0x00000018;
                p.w16(p.r[4].wrapping_add(0x00000034), p.r[2] as u16);
                p.r[2] = 0x00000258;
                p.w8(p.r[4].wrapping_add(0x0000000E), 0u32 as u8);
                p.w16(p.r[4].wrapping_add(0x0000007C), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000007E), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000080), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000082), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x0000008E), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000086), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000088), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000008A), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000090), 0u32 as u16);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800FF5BC => {
                cyc += 31;
                p.r[3] = 0x00000032;
                p.r[2] = 0x0000001E;
                p.w16(p.r[4].wrapping_add(0x00000042), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000044), p.r[2] as u16);
                p.r[2] = 0x0000003C;
                p.w16(p.r[4].wrapping_add(0x00000046), p.r[2] as u16);
                p.r[2] = 0x00000073;
                p.w16(p.r[4].wrapping_add(0x00000048), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000004C), p.r[2] as u16);
                p.r[2] = 0x00000028;
                p.w16(p.r[4].wrapping_add(0x0000004E), p.r[2] as u16);
                p.r[2] = 0xFFFFFFD8;
                p.w16(p.r[4].wrapping_add(0x00000050), p.r[2] as u16);
                p.r[2] = 0xFFFFFFEC;
                p.w16(p.r[4].wrapping_add(0x000000D8), p.r[2] as u16);
                p.r[2] = 0x00000014;
                p.w16(p.r[4].wrapping_add(0x000000DA), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x000000DC), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E0), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E2), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E4), p.r[2] as u16);
                p.r[2] = 0x0000006E;
                p.w16(p.r[4].wrapping_add(0x0000003A), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000007A), p.r[3] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000003A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[4].wrapping_add(0x000000A4), p.r[2]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800FF638 => {
                cyc += 3;
                p.r[2] = 0x00000080;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 129 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800FF754; return; }
                cur_pc = 0x800FF644;
            }
            0x800FF644 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00000040;
                if b_taken { p.cycles = cyc; p.pc = 0x800FF6B4; return; }
                cur_pc = 0x800FF64C;
            }
            0x800FF64C => {
                cyc += 2;
                let b_taken = p.r[5] == p.r[3];
                p.r[2] = if (p.r[5] as i32) < 65 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800FF738; return; }
                cur_pc = 0x800FF654;
            }
            0x800FF654 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000020;
                if b_taken { p.cycles = cyc; p.pc = 0x800FF690; return; }
                cur_pc = 0x800FF65C;
            }
            0x800FF65C => {
                cyc += 2;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 33 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800FF730; return; }
                cur_pc = 0x800FF664;
            }
            0x800FF664 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000010;
                cur_pc = if b_taken { 0x800FF67C } else { 0x800FF66C };
            }
            0x800FF66C => {
                cyc += 2;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = 0x00000030;
                if b_taken { p.cycles = cyc; p.pc = 0x800FF724; return; }
                cur_pc = 0x800FF674;
            }
            0x800FF674 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800FF758; return;
            }
            0x800FF67C => {
                cyc += 3;
                p.r[2] = 0x00000030;
                let b_taken = p.r[5] == p.r[2];
                p.cycles = cyc; p.pc = if b_taken { 0x800FF738 } else { 0x800FF688 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ff688(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800FF688 => {
                cyc += 2;
                cur_pc = 0x800FF758;
            }
            0x800FF690 => {
                cyc += 3;
                p.r[2] = 0x00000060;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 97 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800FF754 } else { 0x800FF69C };
            }
            0x800FF69C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000050;
                cur_pc = if b_taken { 0x800FF754 } else { 0x800FF6A4 };
            }
            0x800FF6A4 => {
                cyc += 2;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = 0x00000028;
                cur_pc = if b_taken { 0x800FF758 } else { 0x800FF6AC };
            }
            0x800FF6AC => {
                cyc += 2;
                p.r[2] = 0x00000030;
                cur_pc = 0x800FF758;
            }
            0x800FF6B4 => {
                cyc += 3;
                p.r[2] = 0x000000C0;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 193 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800FF744 } else { 0x800FF6C0 };
            }
            0x800FF6C0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000A0;
                cur_pc = if b_taken { 0x800FF6FC } else { 0x800FF6C8 };
            }
            0x800FF6C8 => {
                cyc += 2;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 161 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800FF754 } else { 0x800FF6D0 };
            }
            0x800FF6D0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000090;
                cur_pc = if b_taken { 0x800FF6E8 } else { 0x800FF6D8 };
            }
            0x800FF6D8 => {
                cyc += 2;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = 0x00000038;
                cur_pc = if b_taken { 0x800FF758 } else { 0x800FF6E0 };
            }
            0x800FF6E0 => {
                cyc += 2;
                p.r[2] = 0x00000030;
                cur_pc = 0x800FF758;
            }
            0x800FF6E8 => {
                cyc += 3;
                p.r[2] = 0x000000B0;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = 0x00000040;
                cur_pc = if b_taken { 0x800FF758 } else { 0x800FF6F4 };
            }
            0x800FF6F4 => {
                cyc += 2;
                p.r[2] = 0x00000030;
                cur_pc = 0x800FF758;
            }
            0x800FF6FC => {
                cyc += 3;
                p.r[2] = 0x000000E0;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 225 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800FF74C } else { 0x800FF708 };
            }
            0x800FF708 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000030;
                cur_pc = if b_taken { 0x800FF758 } else { 0x800FF710 };
            }
            0x800FF710 => {
                cyc += 3;
                p.r[2] = 0x000000F0;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = 0x000000A0;
                cur_pc = if b_taken { 0x800FF758 } else { 0x800FF71C };
            }
            0x800FF71C => {
                cyc += 2;
                p.r[2] = 0x00000030;
                cur_pc = 0x800FF758;
            }
            0x800FF724 => {
                cyc += 3;
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[3]);
                p.cycles = cyc; p.pc = 0x800FF75C; return;
            }
            0x800FF730 => {
                cyc += 2;
                p.r[2] = 0x00000050;
                cur_pc = 0x800FF758;
            }
            0x800FF738 => {
                cyc += 3;
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[5]);
                p.cycles = cyc; p.pc = 0x800FF75C; return;
            }
            0x800FF744 => {
                cyc += 2;
                p.r[2] = 0x00000038;
                cur_pc = 0x800FF758;
            }
            0x800FF74C => {
                cyc += 2;
                p.r[2] = 0x00000058;
                cur_pc = 0x800FF758;
            }
            0x800FF754 => {
                cyc += 1;
                p.r[2] = 0x00000030;
                cur_pc = 0x800FF758;
            }
            0x800FF758 => {
                cyc += 1;
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                p.cycles = cyc; p.pc = 0x800FF75C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ff75c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800FF75C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800FF764 => {
                cyc += 28;
                p.r[2] = 0x00000028;
                p.w32(p.r[4].wrapping_add(0x00000080), 0u32);
                p.w32(p.r[4].wrapping_add(0x00000084), p.r[2]);
                p.r[2] = 0xFFFFFEE8;
                p.w32(p.r[4].wrapping_add(0x00000088), 0u32);
                p.w32(p.r[4].wrapping_add(0x00000044), 0u32);
                p.w32(p.r[4].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = 0x00000070;
                p.w32(p.r[4].wrapping_add(0x0000004C), p.r[2]);
                p.r[2] = 0xFFFFFE20;
                p.w32(p.r[4].wrapping_add(0x00000050), 0u32);
                p.w32(p.r[4].wrapping_add(0x00000054), p.r[2]);
                p.r[2] = 0x000000A8;
                p.w32(p.r[4].wrapping_add(0x00000058), p.r[2]);
                p.r[2] = 0xFFFFFB50;
                p.w32(p.r[4].wrapping_add(0x0000005C), 0u32);
                p.w32(p.r[4].wrapping_add(0x00000060), p.r[2]);
                p.r[2] = 0x00000320;
                p.w32(p.r[4].wrapping_add(0x00000064), p.r[2]);
                p.r[2] = 0xFFFFFF50;
                p.w32(p.r[4].wrapping_add(0x00000068), 0u32);
                p.w32(p.r[4].wrapping_add(0x0000006C), p.r[2]);
                p.r[2] = 0x00000050;
                p.w32(p.r[4].wrapping_add(0x00000070), p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000090));
                p.r[2] = 0x000000B0;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0xFFFFFF40;
                cur_pc = if b_taken { 0x800FF7E8 } else { 0x800FF7D4 };
            }
            0x800FF7D4 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000090));
                p.r[2] = 0x000000E0;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0xFFFFFF10;
                cur_pc = if b_taken { 0x800FF7F8 } else { 0x800FF7E4 };
            }
            0x800FF7E4 => {
                cyc += 1;
                p.r[2] = 0xFFFFFF40;
                cur_pc = 0x800FF7E8;
            }
            0x800FF7E8 => {
                cyc += 4;
                p.w32(p.r[4].wrapping_add(0x0000006C), p.r[2]);
                p.r[2] = 0x000000A0;
                p.w32(p.r[4].wrapping_add(0x00000070), p.r[2]);
                p.r[2] = 0xFFFFFF10;
                cur_pc = 0x800FF7F8;
            }
            0x800FF7F8 => {
                cyc += 8;
                p.w32(p.r[4].wrapping_add(0x00000074), 0u32);
                p.w32(p.r[4].wrapping_add(0x00000078), p.r[2]);
                p.r[2] = 0x00000050;
                p.w32(p.r[4].wrapping_add(0x0000007C), p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000090));
                p.r[2] = 0x00000060;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0xFFFFFF20;
                cur_pc = if b_taken { 0x800FF838 } else { 0x800FF818 };
            }
            0x800FF818 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000090));
                p.r[2] = 0x00000020;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0xFFFFFF20;
                cur_pc = if b_taken { 0x800FF838 } else { 0x800FF828 };
            }
            0x800FF828 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000090));
                p.r[2] = 0x000000C0;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0xFFFFFF20;
                cur_pc = if b_taken { 0x800FF844 } else { 0x800FF838 };
            }
            0x800FF838 => {
                cyc += 3;
                p.w32(p.r[4].wrapping_add(0x00000078), p.r[2]);
                p.r[2] = 0x00000048;
                cur_pc = 0x800FF86C;
            }
            0x800FF844 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000090));
                p.r[2] = 0x000000B0;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0xFFFFFE70;
                cur_pc = if b_taken { 0x800FF864 } else { 0x800FF854 };
            }
            0x800FF854 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000090));
                p.r[2] = 0x000000E0;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0xFFFFFE70;
                cur_pc = if b_taken { 0x800FF870 } else { 0x800FF864 };
            }
            0x800FF864 => {
                cyc += 2;
                p.w32(p.r[4].wrapping_add(0x00000078), p.r[2]);
                p.r[2] = 0x00000078;
                cur_pc = 0x800FF86C;
            }
            0x800FF86C => {
                cyc += 1;
                p.w32(p.r[4].wrapping_add(0x0000007C), p.r[2]);
                cur_pc = 0x800FF870;
            }
            0x800FF870 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800FF878 => {
                cyc += 35;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000AC));
                                p.w32(p.r[16].wrapping_add(0x000000B0), p.r[2]);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000076)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x000000B0));
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.op_mult(p.r[4], p.r[2]);
                p.r[4] = p.lo;
                p.r[5] = 0x51EB0000;
                p.r[5] = 0x51EB851F;
                p.op_mult(p.r[4], p.r[5]);
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[2] = ((p.r[6] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w32(p.r[16].wrapping_add(0x000000B4), p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000005C)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000B0));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[3] = p.lo;
                p.w32(p.r[16].wrapping_add(0x000000CC), p.r[3]);
                p.r[2] = p.r8(p.r[16]) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800FF91C } else { 0x800FF904 };
            }
            0x800FF904 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000B4));
                                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w32(p.r[16].wrapping_add(0x000000B4), p.r[2]);
                cur_pc = 0x800FF91C;
            }
            0x800FF91C => {
                cyc += 26;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000005E)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000060), p.r[2] as u16);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000060)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000006C)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000076)) as u32;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_mult(p.r[2], p.r[5]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[3] = ((p.r[6] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000062), p.r[3] as u16);
                p.r[31] = 0x800FF984;
                p.cycles = cyc; p.pc = 0x8015532C; return;
            }
            0x800FF984 => {
                cyc += 4;
                p.r[2] = p.r[2] << 16;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[4] == 0u32;
                p.r[2] = 0x0000003C;
                if b_taken { p.cycles = cyc; p.pc = 0x800FFB14; return; }
                cur_pc = 0x800FF994;
            }
            0x800FF994 => {
                cyc += 2;
                let b_taken = p.r[4] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800FFB14; return; }
                cur_pc = 0x800FF99C;
            }
            0x800FF99C => {
                cyc += 8;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000B0));
                                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x800FF9C0 } else { 0x800FF9BC };
            }
            0x800FF9BC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800FF9BC); return;
            }
            0x800FF9C0 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                if b_taken { p.cycles = cyc; p.pc = 0x800FF9D8; return; }
                cur_pc = 0x800FF9CC;
            }
            0x800FF9CC => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                if b_taken { p.cycles = cyc; p.pc = 0x800FF9D8; return; }
                cur_pc = 0x800FF9D4;
            }
            0x800FF9D4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800FF9D4); return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ff9d8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800FF9D8 => {
                cyc += 11;
                p.r[2] = p.lo;
                                p.w32(p.r[16].wrapping_add(0x000000B0), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000B4));
                                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x800FFA08 } else { 0x800FFA04 };
            }
            0x800FFA04 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800FFA04); return;
            }
            0x800FFA08 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800FFA20 } else { 0x800FFA14 };
            }
            0x800FFA14 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800FFA20 } else { 0x800FFA1C };
            }
            0x800FFA1C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800FFA1C); return;
            }
            0x800FFA20 => {
                cyc += 11;
                p.r[2] = p.lo;
                                p.w32(p.r[16].wrapping_add(0x000000B4), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000CC));
                                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x800FFA50 } else { 0x800FFA4C };
            }
            0x800FFA4C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800FFA4C); return;
            }
            0x800FFA50 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800FFA68 } else { 0x800FFA5C };
            }
            0x800FFA5C => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800FFA68 } else { 0x800FFA64 };
            }
            0x800FFA64 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800FFA64); return;
            }
            0x800FFA68 => {
                cyc += 13;
                p.r[2] = p.lo;
                                p.w32(p.r[16].wrapping_add(0x000000CC), p.r[2]);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000060)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x800FFAA0 } else { 0x800FFA9C };
            }
            0x800FFA9C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800FFA9C); return;
            }
            0x800FFAA0 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800FFAB8 } else { 0x800FFAAC };
            }
            0x800FFAAC => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800FFAB8 } else { 0x800FFAB4 };
            }
            0x800FFAB4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800FFAB4); return;
            }
            0x800FFAB8 => {
                cyc += 13;
                p.r[2] = p.lo;
                                p.w16(p.r[16].wrapping_add(0x00000060), p.r[2] as u16);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000062)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x800FFAF0 } else { 0x800FFAEC };
            }
            0x800FFAEC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800FFAEC); return;
            }
            0x800FFAF0 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800FFB08 } else { 0x800FFAFC };
            }
            0x800FFAFC => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800FFB08 } else { 0x800FFB04 };
            }
            0x800FFB04 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800FFB04); return;
            }
            0x800FFB08 => {
                cyc += 3;
                p.r[2] = p.lo;
                                p.w16(p.r[16].wrapping_add(0x00000062), p.r[2] as u16);
                cur_pc = 0x800FFB14;
            }
            0x800FFB14 => {
                cyc += 46;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000B4));
                                p.r[2] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.w32(p.r[16].wrapping_add(0x000000BC), p.r[2]);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000062)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x00000070), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000062)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 15) as u32;
                p.w16(p.r[16].wrapping_add(0x00000072), p.r[2] as u16);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000006A)) as u32;
                p.r[17] = 0x51EB0000;
                p.r[17] = 0x51EB851F;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r[2] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.op_mult(p.r[2], p.r[17]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[3] = ((p.r[6] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000074), p.r[3] as u16);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000060)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000068)) as u32;
                                p.op_mult(p.r[3], p.r[2]);
                p.r[6] = p.lo;
                p.w16(p.r[16].wrapping_add(0x00000064), p.r[6] as u16);
                p.r[2] = p.r8(p.r[16]) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800FFBEC } else { 0x800FFBCC };
            }
            0x800FFBCC => {
                cyc += 8;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000064)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.w16(p.r[16].wrapping_add(0x00000064), p.r[2] as u16);
                cur_pc = 0x800FFBEC;
            }
            0x800FFBEC => {
                cyc += 10;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000064)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w16(p.r[16].wrapping_add(0x00000066), p.r[3] as u16);
                p.r[31] = 0x800FFC14;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ffc14(p: &mut Psx) {
    match p.pc {
            0x800FFC14 => {
                p.cycles += 34;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000052)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.op_mult(p.r[4], p.r[3]);
                p.r[4] = p.lo;
                                                p.op_mult(p.r[4], p.r[17]);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000076)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 11) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[2] = ((p.r[6] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                                                p.op_mult(p.r[2], p.r[17]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[3] = ((p.r[6] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x000000B8), p.r[3]);
                p.r[31] = 0x800FFC9C;
                p.pc = 0x8015531C; return;
            }
            0x800FFC9C => {
                p.cycles += 34;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000054)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.op_mult(p.r[4], p.r[3]);
                p.r[4] = p.lo;
                                                p.op_mult(p.r[4], p.r[17]);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000076)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 11) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[2] = ((p.r[6] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                                                p.op_mult(p.r[2], p.r[17]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[3] = ((p.r[6] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x000000C8), p.r[3]);
                p.r[31] = 0x800FFD24;
                p.pc = 0x8015531C; return;
            }
            0x800FFD24 => {
                p.cycles += 34;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000056)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.op_mult(p.r[4], p.r[3]);
                p.r[4] = p.lo;
                                                p.op_mult(p.r[4], p.r[17]);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000076)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 11) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[2] = ((p.r[6] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                                                p.op_mult(p.r[2], p.r[17]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[3] = ((p.r[6] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x000000C0), p.r[3]);
                p.r[31] = 0x800FFDAC;
                p.pc = 0x8015531C; return;
            }
            0x800FFDAC => {
                p.cycles += 34;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000058)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.op_mult(p.r[4], p.r[3]);
                p.r[4] = p.lo;
                                                p.op_mult(p.r[4], p.r[17]);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000076)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 11) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[2] = ((p.r[6] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                                                p.op_mult(p.r[2], p.r[17]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[3] = ((p.r[6] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x000000C4), p.r[3]);
                p.r[31] = 0x800FFE34;
                p.pc = 0x8015531C; return;
            }
            0x800FFE34 => {
                p.cycles += 38;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x0000005A)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.op_mult(p.r[4], p.r[3]);
                p.r[4] = p.lo;
                                                p.op_mult(p.r[4], p.r[17]);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000076)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 11) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[2] = ((p.r[6] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                                                p.op_mult(p.r[2], p.r[17]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[3] = ((p.r[6] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x000000D0), p.r[3]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x800FFECC => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w16(p.r[4].wrapping_add(0x00000076), p.r[5] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000076)) as u32;
                                p.w16(p.r[4].wrapping_add(0x00000078), p.r[2] as u16);
                p.r[31] = 0x800FFEEC;
                p.pc = 0x800FF878; return;
            }
            0x800FFEEC => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x800FFEFC => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[17].wrapping_add(0x00000030), p.r[5]);
                p.w8(p.r[17].wrapping_add(0x000004FC), 0u32 as u8);
                p.r[31] = 0x800FFF20;
                p.r[16] = p.r[6];
                p.pc = 0x80100034; return;
            }
            0x800FFF20 => {
                p.cycles += 3;
                p.r[16] = p.r[16] & 0xFF;
                let b_taken = p.r[16] == 0u32;
                p.r[4] = p.r[17];
                p.pc = if b_taken { 0x800FFF40 } else { 0x800FFF2C }; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_800fff2c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800FFF2C => {
                cyc += 3;
                p.r[5] = p.r[17].wrapping_add(0x00000808);
                p.r[31] = 0x800FFF38;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800FDCAC; return;
            }
            0x800FFF38 => {
                cyc += 2;
                p.r[2] = 0x00000032;
                cur_pc = 0x800FFF64;
            }
            0x800FFF40 => {
                cyc += 6;
                p.r[2] = 0x00000002;
                p.w16(p.r[17].wrapping_add(0x00000816), p.r[2] as u16);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = 0x000000C0;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0x00000032;
                cur_pc = if b_taken { 0x800FFF64 } else { 0x800FFF58 };
            }
            0x800FFF58 => {
                cyc += 2;
                p.r[31] = 0x800FFF60;
                p.r[4] = p.r[17].wrapping_add(0x00000808);
                p.cycles = cyc; p.pc = 0x8010EEA8; return;
            }
            0x800FFF60 => {
                cyc += 1;
                p.r[2] = 0x00000032;
                cur_pc = 0x800FFF64;
            }
            0x800FFF64 => {
                cyc += 4;
                p.w16(p.r[17].wrapping_add(0x00000830), p.r[2] as u16);
                p.w16(p.r[17].wrapping_add(0x0000082E), p.r[2] as u16);
                p.r[31] = 0x800FFF74;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800FFF74 => {
                cyc += 22;
                p.r[3] = 0x55550000;
                p.r[3] = 0x55555556;
                p.op_mult(p.r[2], p.r[3]);
                p.r[4] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[4] = p.r[8].wrapping_sub(p.r[4]);
                p.r[3] = p.r[4] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w8(p.r[17].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r[17].wrapping_add(0x00000034);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[3] = p.r[2] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.w16(p.r[17].wrapping_add(0x00000012), p.r[3] as u16);
                p.w16(p.r[17].wrapping_add(0x0000000C), 0u32 as u16);
                p.r[31] = 0x800FFFCC;
                p.cycles = cyc; p.pc = 0x801002E8; return;
            }
            0x800FFFCC => {
                cyc += 2;
                p.r[31] = 0x800FFFD4;
                p.r[4] = p.r[17].wrapping_add(0x00000448);
                p.cycles = cyc; p.pc = 0x80100318; return;
            }
            0x800FFFD4 => {
                cyc += 4;
                p.r[4] = 0x801B0000;
                p.r[4] = ((p.ram[0x6CAD5] >> 8) as i8 as i32) as u32;
                p.r[31] = 0x800FFFE4;
                p.cycles = cyc; p.pc = 0x800F636C; return;
            }
            0x800FFFE4 => {
                cyc += 4;
                p.r[4] = p.r[17];
                p.w32(p.r[17].wrapping_add(0x000005D0), p.r[2]);
                p.r[31] = 0x800FFFF4;
                p.cycles = cyc; p.pc = 0x800F6518; return;
            }
            0x800FFFF4 => {
                cyc += 2;
                p.r[31] = 0x800FFFFC;
                p.r[4] = p.r[17].wrapping_add(0x00000044);
                p.cycles = cyc; p.pc = 0x800EC938; return;
            }
            0x800FFFFC => {
                cyc += 6;
                p.r[4] = p.r[17];
                p.r[5] = 0x00000002;
                p.r[6] = 0x00000002;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80100014;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.cycles = cyc; p.pc = 0x800E4D8C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

