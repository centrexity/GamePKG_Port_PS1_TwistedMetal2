// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800E9B0C {
        if v_pc >= 0x800E9080 && v_pc <= 0x800E91D4 { f_800e9080(p); return; }
        if v_pc >= 0x800E9204 && v_pc <= 0x800E9364 { f_800e9204(p); return; }
        if v_pc >= 0x800E936C && v_pc <= 0x800E9468 { f_800e936c(p); return; }
        if v_pc >= 0x800E9474 && v_pc <= 0x800E95A0 { f_800e9474(p); return; }
        if v_pc >= 0x800E95A8 && v_pc <= 0x800E971C { f_800e95a8(p); return; }
        if v_pc >= 0x800E9764 && v_pc <= 0x800E98FC { f_800e9764(p); return; }
        if v_pc >= 0x800E9908 && v_pc <= 0x800E9A08 { f_800e9908(p); return; }
        if v_pc >= 0x800E9A28 && v_pc <= 0x800E9B04 { f_800e9a28(p); return; }
    } else {
        if v_pc >= 0x800E9B0C && v_pc <= 0x800E9C70 { f_800e9b0c(p); return; }
        if v_pc >= 0x800E9C88 && v_pc <= 0x800E9E08 { f_800e9c88(p); return; }
        if v_pc >= 0x800E9E10 && v_pc <= 0x800E9F70 { f_800e9e10(p); return; }
        if v_pc >= 0x800E9F7C && v_pc <= 0x800EA0A0 { f_800e9f7c(p); return; }
        if v_pc >= 0x800EA0B4 && v_pc <= 0x800EA1BC { f_800ea0b4(p); return; }
        if v_pc >= 0x800EA1C4 && v_pc <= 0x800EA328 { f_800ea1c4(p); return; }
        if v_pc >= 0x800EA32C && v_pc <= 0x800EA464 { f_800ea32c(p); return; }
        if v_pc >= 0x800EA4A4 && v_pc <= 0x800EA604 { f_800ea4a4(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800e9080(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E9080 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000003B)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xB4;
                p.pc = if b_taken { 0x800E90A0 } else { 0x800E9090 };
            }
            0x800E9090 => {
                p.cycles += 2;
                p.r[31] = 0x800E9098;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800E9504;
                return;
            }
            0x800E9098 => {
                p.cycles += 2;
                p.pc = 0x800E90AC;
            }
            0x800E90A0 => {
                p.cycles += 3;
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[16].wrapping_add(0x0000003D), p.r[2] as u8);
                p.pc = 0x800E90AC;
            }
            0x800E90AC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000003D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E90C4 } else { 0x800E90BC };
            }
            0x800E90BC => {
                p.cycles += 2;
                p.r[31] = 0x800E90C4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800E9674;
                return;
            }
            0x800E90C4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000453)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E90E4 } else { 0x800E90D4 };
            }
            0x800E90D4 => {
                p.cycles += 2;
                p.r[31] = 0x800E90DC;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800EC504;
                return;
            }
            0x800E90DC => {
                p.cycles += 2;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800E9440;
                return;
            }
            0x800E90E4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E9440 } else { 0x800E90F4 };
                if b_taken { return; }
            }
            0x800E90F4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000006C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E9440 } else { 0x800E9104 };
                if b_taken { return; }
            }
            0x800E9104 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000003B)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E917C } else { 0x800E9114 };
            }
            0x800E9114 => {
                p.cycles += 26;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.r[2] = p.r[2] << 1;
                p.w32(p.r[16].wrapping_add(0x000004C4), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004C4));
                                p.w32(p.r[16].wrapping_add(0x000004C8), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004C4));
                                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w16(p.r[16].wrapping_add(0x00000486), p.r[2] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004C4));
                                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w32(p.r[16].wrapping_add(0x000004D8), p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                                p.w16(p.r[16].wrapping_add(0x0000048A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000494), p.r[2] as u16);
                p.w8(p.r[16].wrapping_add(0x00000457), 0u32 as u8);
                p.pc = 0x800E917C;
            }
            0x800E917C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000039)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E920C } else { 0x800E918C };
                if b_taken { return; }
            }
            0x800E918C => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000750));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[31] = 0x800E91AC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800E91AC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E91C0 } else { 0x800E91BC };
            }
            0x800E91BC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800E91C0;
            }
            0x800E91C0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 56 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E920C } else { 0x800E91CC };
                if b_taken { return; }
            }
            0x800E91CC => {
                p.cycles += 2;
                p.r[31] = 0x800E91D4;
                p.pc = 0x80129AF8;
                return;
            }
            0x800E91D4 => {
                p.cycles += 12;
                p.r[3] = 0u32 | 0x8;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = p.r[3] << 4;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x0000083E)) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(0x000000B4);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E920C } else { 0x800E9204 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e9204(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E9204 => {
                p.cycles += 2;
                p.w16(p.r[16].wrapping_add(0x0000082E), 0u32 as u16);
                p.w8(p.r[16].wrapping_add(0x0000005E), p.r[2] as u8);
                p.pc = 0x800E920C;
            }
            0x800E920C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000455)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E92EC } else { 0x800E921C };
            }
            0x800E921C => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000468)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800E92EC } else { 0x800E9230 };
            }
            0x800E9230 => {
                p.cycles += 5;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000014);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800E9244;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CF0C;
                return;
            }
            0x800E9244 => {
                p.cycles += 4;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000014)) as u32;
                                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800E9260 } else { 0x800E9254 };
            }
            0x800E9254 => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x000000C8)) as u32;
                p.r[2] = p.r[2] << 16;
                p.pc = 0x800E926C;
            }
            0x800E9260 => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000046A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.pc = 0x800E926C;
            }
            0x800E926C => {
                p.cycles += 27;
                p.r[5] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0x00001DFF)) as i8 as i32) as u32;
                p.r[4] = 0x801B0000;
                p.r[4] = p.r[4].wrapping_add(0xFFFFA52E);
                p.r[2] = p.r[3] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000468)) as u32;
                p.r[3] = p.r[3] << 24;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = ((p.r[3] as i32) >> 24) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x800E92EC } else { 0x800E92D8 };
            }
            0x800E92D8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000460)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E92EC } else { 0x800E92E8 };
            }
            0x800E92E8 => {
                p.cycles += 1;
                p.w8(p.r[16].wrapping_add(0x00000455), 0u32 as u8);
                p.pc = 0x800E92EC;
            }
            0x800E92EC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000448)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E9374 } else { 0x800E92FC };
                if b_taken { return; }
            }
            0x800E92FC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000045E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E9324 } else { 0x800E930C };
            }
            0x800E930C => {
                p.cycles += 2;
                p.r[31] = 0x800E9314;
                p.pc = 0x80118B20;
                return;
            }
            0x800E9314 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E9324 } else { 0x800E9320 };
            }
            0x800E9320 => {
                p.cycles += 1;
                p.w8(p.r[16].wrapping_add(0x0000045E), 0u32 as u8);
                p.pc = 0x800E9324;
            }
            0x800E9324 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000455)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E9364 } else { 0x800E9334 };
            }
            0x800E9334 => {
                p.cycles += 8;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000468)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x800E9364 } else { 0x800E9354 };
            }
            0x800E9354 => {
                p.cycles += 2;
                p.r[31] = 0x800E935C;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800E9E20;
                return;
            }
            0x800E935C => {
                p.cycles += 2;
                p.pc = 0x800E9428;
                return;
            }
            0x800E9364 => {
                p.cycles += 2;
                p.r[31] = 0x800E936C;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800EA270;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e936c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E936C => {
                p.cycles += 2;
                p.pc = 0x800E9428;
            }
            0x800E9374 => {
                p.cycles += 2;
                p.r[31] = 0x800E937C;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800EAB50;
                return;
            }
            0x800E937C => {
                p.cycles += 2;
                p.r[31] = 0x800E9384;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800EB714;
                return;
            }
            0x800E9384 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000035)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E9428 } else { 0x800E9394 };
            }
            0x800E9394 => {
                p.cycles += 7;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E9428 } else { 0x800E93B0 };
            }
            0x800E93B0 => {
                p.cycles += 9;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000046C)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000520)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E9428 } else { 0x800E93D4 };
            }
            0x800E93D4 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000D4));
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x800E9428 } else { 0x800E93E4 };
            }
            0x800E93E4 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000047A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800E9428 } else { 0x800E93F8 };
            }
            0x800E93F8 => {
                p.cycles += 2;
                p.r[31] = 0x800E9400;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800E971C;
                return;
            }
            0x800E9400 => {
                p.cycles += 5;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000462)) as u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800E9414;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x800F763C;
                return;
            }
            0x800E9414 => {
                p.cycles += 2;
                p.r[31] = 0x800E941C;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800E8DFC;
                return;
            }
            0x800E941C => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800E9428;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800F6F6C;
                return;
            }
            0x800E9428 => {
                p.cycles += 2;
                p.r[31] = 0x800E9430;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800EC180;
                return;
            }
            0x800E9430 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800E943C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800DD304;
                return;
            }
            0x800E943C => {
                p.cycles += 1;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800E9440;
            }
            0x800E9440 => {
                p.cycles += 2;
                p.r[31] = 0x800E9448;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800EF5D0;
                return;
            }
            0x800E9448 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800E9454;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800EC994;
                return;
            }
            0x800E9454 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800E9460;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800E6B78;
                return;
            }
            0x800E9460 => {
                p.cycles += 2;
                p.r[31] = 0x800E9468;
                p.pc = 0x8011EDAC;
                return;
            }
            0x800E9468 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x4;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x800E9490 } else { 0x800E9474 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e9474(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E9474 => {
                p.cycles += 2;
                p.r[31] = 0x800E947C;
                p.pc = 0x8011EDAC;
                return;
            }
            0x800E947C => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x2;
                let b_taken = p.r[2] == p.r[3];
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E9490 } else { 0x800E9488 };
            }
            0x800E9488 => {
                p.cycles += 2;
                p.r[31] = 0x800E9490;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800F0450;
                return;
            }
            0x800E9490 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000080)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E94A8 } else { 0x800E94A0 };
            }
            0x800E94A0 => {
                p.cycles += 2;
                p.r[31] = 0x800E94A8;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800F39D0;
                return;
            }
            0x800E94A8 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800E94B4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800E5134;
                return;
            }
            0x800E94B4 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800E94C0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800F0944;
                return;
            }
            0x800E94C0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000006C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E94F0 } else { 0x800E94D0 };
            }
            0x800E94D0 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000501)) as u32;
                p.r[3] = 0u32 | 0x4;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E94F0 } else { 0x800E94E8 };
            }
            0x800E94E8 => {
                p.cycles += 2;
                p.r[31] = 0x800E94F0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800E75F4;
                return;
            }
            0x800E94F0 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800E9504 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000003B)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E9550 } else { 0x800E9524 };
            }
            0x800E9524 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000455)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E9564 } else { 0x800E9534 };
            }
            0x800E9534 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000047E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 6145 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E9564 } else { 0x800E9550 };
            }
            0x800E9550 => {
                p.cycles += 2;
                p.r[31] = 0x800E9558;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800E9578;
                return;
            }
            0x800E9558 => {
                p.cycles += 3;
                p.w8(p.r[16].wrapping_add(0x0000003B), 0u32 as u8);
                p.w16(p.r[16].wrapping_add(0x00000472), 0u32 as u16);
                p.w8(p.r[16].wrapping_add(0x00000457), 0u32 as u8);
                p.pc = 0x800E9564;
            }
            0x800E9564 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800E9578 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x800E9594;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x800EF48C;
                return;
            }
            0x800E9594 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800E95A0;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800F763C;
                return;
            }
            0x800E95A0 => {
                p.cycles += 2;
                p.r[31] = 0x800E95A8;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800E8DFC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e95a8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E95A8 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800E95B4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800F6F6C;
                return;
            }
            0x800E95B4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000083)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E95F4 } else { 0x800E95C4 };
            }
            0x800E95C4 => {
                p.cycles += 2;
                p.r[31] = 0x800E95CC;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800EF48C;
                return;
            }
            0x800E95CC => {
                p.cycles += 3;
                p.w32(p.r[17].wrapping_add(0x000005D0), p.r[2]);
                p.r[31] = 0x800E95D8;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800F6518;
                return;
            }
            0x800E95D8 => {
                p.cycles += 4;
                p.r[16] = p.r[17].wrapping_add(0x0000073C);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800E95E8;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801116E0;
                return;
            }
            0x800E95E8 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800E95F4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801121D4;
                return;
            }
            0x800E95F4 => {
                p.cycles += 2;
                p.r[31] = 0x800E95FC;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800F68D8;
                return;
            }
            0x800E95FC => {
                p.cycles += 2;
                p.r[31] = 0x800E9604;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800E88C8;
                return;
            }
            0x800E9604 => {
                p.cycles += 20;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[17].wrapping_add(0x0000045B), p.r[2] as u8);
                p.r[2] = 0u32 | 0x800;
                p.w8(p.r[17].wrapping_add(0x00000448), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000457), 0u32 as u8);
                p.w16(p.r[17].wrapping_add(0x00000490), p.r[2] as u16);
                p.r[2] = 0u32 | 0x7FFF;
                p.w16(p.r[17].wrapping_add(0x00000492), p.r[2] as u16);
                p.w16(p.r[17].wrapping_add(0x0000047E), 0u32 as u16);
                p.w8(p.r[17].wrapping_add(0x00000456), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000449), 0u32 as u8);
                p.w32(p.r[17].wrapping_add(0x00000498), 0u32);
                p.w8(p.r[17].wrapping_add(0x0000045F), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x0000003B), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x0000045E), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x0000003F), 0u32 as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000006D)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0x0000071C);
                p.pc = if b_taken { 0x800E965C } else { 0x800E9654 };
            }
            0x800E9654 => {
                p.cycles += 2;
                p.r[31] = 0x800E965C;
                p.r[5] = p.r[17].wrapping_add(0x0000006C);
                p.pc = 0x800DF990;
                return;
            }
            0x800E965C => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800E9674 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x800E9688;
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.pc = 0x8015531C;
                return;
            }
            0x800E9688 => {
                p.cycles += 11;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[3] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 181 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E96FC } else { 0x800E96B4 };
            }
            0x800E96B4 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000047E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 6145 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E96FC } else { 0x800E96D0 };
            }
            0x800E96D0 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000474)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E96FC } else { 0x800E96EC };
            }
            0x800E96EC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000041)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E9708 } else { 0x800E96FC };
            }
            0x800E96FC => {
                p.cycles += 2;
                p.r[31] = 0x800E9704;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800E9578;
                return;
            }
            0x800E9704 => {
                p.cycles += 1;
                p.w8(p.r[16].wrapping_add(0x00000041), 0u32 as u8);
                p.pc = 0x800E9708;
            }
            0x800E9708 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800E971C => {
                p.cycles += 18;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w8(p.r[4].wrapping_add(0x00000448), p.r[2] as u8);
                p.r[2] = 0u32 | 0x800;
                p.w8(p.r[4].wrapping_add(0x00000449), 0u32 as u8);
                p.w16(p.r[4].wrapping_add(0x00000490), p.r[2] as u16);
                p.r[2] = 0u32 | 0x7FFF;
                p.w16(p.r[4].wrapping_add(0x00000492), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000047E), 0u32 as u16);
                p.w8(p.r[4].wrapping_add(0x00000456), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000457), 0u32 as u8);
                p.w32(p.r[4].wrapping_add(0x00000498), 0u32);
                p.w8(p.r[4].wrapping_add(0x0000045F), 0u32 as u8);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000455)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E97A0 } else { 0x800E9764 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e9764(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E9764 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000001)) as u32;
                p.r[3] = 0u32 | 0x1;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800E97A0 } else { 0x800E977C };
            }
            0x800E977C => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000472)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 600 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E97A0 } else { 0x800E9798 };
            }
            0x800E9798 => {
                p.cycles += 2;
                p.r[31] = 0x800E97A0;
                p.pc = 0x800E97B0;
                return;
            }
            0x800E97A0 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800E97B0 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000046A)) as u32;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[31] = 0x800E97E4;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x8011CF0C;
                return;
            }
            0x800E97E4 => {
                p.cycles += 4;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[3] == 0u32;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E9804 } else { 0x800E97F4 };
            }
            0x800E97F4 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x000000C8)) as u32;
                p.r[6] = p.r[4].wrapping_add(0x000006DC);
                p.r[7] = p.r[4].wrapping_add(0x0000014C);
                p.pc = 0x800E9810;
            }
            0x800E9804 => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000046A)) as u32;
                p.r[6] = p.r[4].wrapping_add(0x0000071C);
                p.r[7] = p.r[4].wrapping_add(0x000004FC);
                p.pc = 0x800E9810;
            }
            0x800E9810 => {
                p.cycles += 4;
                p.r[2] = p.r[2] << 16;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[17] != p.r[4];
                p.r[5] = 0u32 | 0x41A0;
                p.pc = if b_taken { 0x800E9838 } else { 0x800E9820 };
            }
            0x800E9820 => {
                p.cycles += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFA9F7)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[5] = ((p.r[2] as i32) >> 18) as u32;
                p.pc = 0x800E9838;
            }
            0x800E9838 => {
                p.cycles += 17;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFA52E);
                p.r[2] = p.r[17] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[17]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[3] = p.r16(p.r[6].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r32(p.r[7].wrapping_add(0x000000BC));
                p.r[2] = p.r[2] << 24;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[4] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[4] == 0u32;
                p.r[17] = ((p.r[2] as i32) >> 24) as u32;
                p.pc = if b_taken { 0x800E98B4 } else { 0x800E987C };
            }
            0x800E987C => {
                p.cycles += 9;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000046C)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000520)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x55550000;
                p.pc = if b_taken { 0x800E98B4 } else { 0x800E98A0 };
            }
            0x800E98A0 => {
                p.cycles += 5;
                p.r[2] = p.r[2] | 0x5556;
                p.op_mult(p.r[5], p.r[2]);
                p.r[2] = ((p.r[5] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[5] = p.r[8].wrapping_sub(p.r[2]);
                p.pc = 0x800E98B4;
            }
            0x800E98B4 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.r[2] = if (p.r[2] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E9934 } else { 0x800E98C8 };
                if b_taken { return; }
            }
            0x800E98C8 => {
                p.cycles += 2;
                let b_taken = p.r[17] == 0u32;
                p.pc = if b_taken { 0x800E9934 } else { 0x800E98D0 };
                if b_taken { return; }
            }
            0x800E98D0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000455)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E98EC } else { 0x800E98E0 };
            }
            0x800E98E0 => {
                p.cycles += 2;
                p.r[31] = 0x800E98E8;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800E9A98;
                return;
            }
            0x800E98E8 => {
                p.cycles += 1;
                p.w8(p.r[16].wrapping_add(0x00000455), p.r[2] as u8);
                p.pc = 0x800E98EC;
            }
            0x800E98EC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000455)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E9938 } else { 0x800E98FC };
                if b_taken { return; }
            }
            0x800E98FC => {
                p.cycles += 3;
                p.w16(p.r[16].wrapping_add(0x00000468), p.r[17] as u16);
                let b_taken = (p.r[17] as i32) >= 0;
                p.r[2] = 0u32 | 0x51;
                p.pc = if b_taken { 0x800E991C } else { 0x800E9908 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e9908(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E9908 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000468), p.r[2] as u16);
                p.pc = 0x800E9938;
            }
            0x800E991C => {
                p.cycles += 2;
                let b_taken = p.r[17] != p.r[2];
                p.pc = if b_taken { 0x800E9938 } else { 0x800E9924 };
            }
            0x800E9924 => {
                p.cycles += 2;
                p.r[31] = 0x800E992C;
                p.pc = 0x80138888;
                return;
            }
            0x800E992C => {
                p.cycles += 2;
                p.pc = 0x800E9938;
            }
            0x800E9934 => {
                p.cycles += 1;
                p.w8(p.r[16].wrapping_add(0x00000455), 0u32 as u8);
                p.pc = 0x800E9938;
            }
            0x800E9938 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800E9950 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[31] = 0x800E9964;
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.pc = 0x800E9A40;
                return;
            }
            0x800E9964 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E9A28 } else { 0x800E9970 };
                if b_taken { return; }
            }
            0x800E9970 => {
                p.cycles += 5;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800E9984;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CF0C;
                return;
            }
            0x800E9984 => {
                p.cycles += 4;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[3] == 0u32;
                p.r[4] = p.r[2].wrapping_add(0x000006DC);
                p.pc = if b_taken { 0x800E999C } else { 0x800E9994 };
            }
            0x800E9994 => {
                p.cycles += 2;
                p.r[3] = p.r[2].wrapping_add(0x0000014C);
                p.pc = 0x800E99A4;
            }
            0x800E999C => {
                p.cycles += 2;
                p.r[4] = p.r[2].wrapping_add(0x0000071C);
                p.r[3] = p.r[2].wrapping_add(0x000004FC);
                p.pc = 0x800E99A4;
            }
            0x800E99A4 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x000000C8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E9A2C } else { 0x800E99C0 };
                if b_taken { return; }
            }
            0x800E99C0 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000744));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E99DC } else { 0x800E99D8 };
            }
            0x800E99D8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800E99DC;
            }
            0x800E99DC => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 80 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E9A2C } else { 0x800E99E8 };
                if b_taken { return; }
            }
            0x800E99E8 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[31] = 0x800E99F4;
                p.pc = 0x8011D854;
                return;
            }
            0x800E99F4 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E9A2C } else { 0x800E9A00 };
                if b_taken { return; }
            }
            0x800E9A00 => {
                p.cycles += 2;
                p.r[31] = 0x800E9A08;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800E971C;
                return;
            }
            0x800E9A08 => {
                p.cycles += 8;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[16].wrapping_add(0x00000460), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000455), p.r[2] as u8);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000468), p.r[2] as u16);
                p.pc = 0x800E9A2C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e9a28(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E9A28 => {
                p.cycles += 1;
                p.w8(p.r[16].wrapping_add(0x00000460), 0u32 as u8);
                p.pc = 0x800E9A2C;
            }
            0x800E9A2C => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800E9A40 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x800E9A54;
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.pc = 0x8011D5F4;
                return;
            }
            0x800E9A54 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) > 0;
                p.pc = if b_taken { 0x800E9A60 } else { 0x800E9A5C };
            }
            0x800E9A5C => {
                p.cycles += 1;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000037)) as u32;
                p.pc = 0x800E9A60;
            }
            0x800E9A60 => {
                p.cycles += 2;
                p.r[31] = 0x800E9A68;
                p.pc = 0x80129AF8;
                return;
            }
            0x800E9A68 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x5;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800E9A80 } else { 0x800E9A74 };
            }
            0x800E9A74 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000038)) as u32;
                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.pc = 0x800E9A84;
            }
            0x800E9A80 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x800E9A84;
            }
            0x800E9A84 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800E9A98 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x800E9AB4;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = 0x80129AF8;
                return;
            }
            0x800E9AB4 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x8;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800E9AC8 } else { 0x800E9AC0 };
            }
            0x800E9AC0 => {
                p.cycles += 2;
                p.r[17] = 0u32 | 0x1;
                p.pc = 0x800E9B98;
                return;
            }
            0x800E9AC8 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[31] = 0x800E9AD4;
                p.pc = 0x8011D854;
                return;
            }
            0x800E9AD4 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E9B9C } else { 0x800E9AE0 };
                if b_taken { return; }
            }
            0x800E9AE0 => {
                p.cycles += 2;
                p.r[31] = 0x800E9AE8;
                p.pc = 0x80129AF8;
                return;
            }
            0x800E9AE8 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x5;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800E9B3C } else { 0x800E9AF4 };
                if b_taken { return; }
            }
            0x800E9AF4 => {
                p.cycles += 2;
                p.r[31] = 0x800E9AFC;
                p.pc = 0x8011D5F4;
                return;
            }
            0x800E9AFC => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) > 0;
                p.pc = if b_taken { 0x800E9B14 } else { 0x800E9B04 };
                if b_taken { return; }
            }
            0x800E9B04 => {
                p.cycles += 2;
                p.r[31] = 0x800E9B0C;
                p.pc = 0x80138888;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e9b0c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E9B0C => {
                p.cycles += 2;
                p.r[2] = p.r[2] & 0xF;
                p.pc = 0x800E9B2C;
            }
            0x800E9B14 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E9B8C } else { 0x800E9B20 };
            }
            0x800E9B20 => {
                p.cycles += 2;
                p.r[31] = 0x800E9B28;
                p.pc = 0x80138888;
                return;
            }
            0x800E9B28 => {
                p.cycles += 1;
                p.r[2] = p.r[2] & 0x7;
                p.pc = 0x800E9B2C;
            }
            0x800E9B2C => {
                p.cycles += 4;
                p.r[2] = p.r[2] ^ 0x1;
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800E9B98;
            }
            0x800E9B3C => {
                p.cycles += 2;
                p.r[31] = 0x800E9B44;
                p.pc = 0x80129AF8;
                return;
            }
            0x800E9B44 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x3;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E9B9C } else { 0x800E9B50 };
            }
            0x800E9B50 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000744));
                                p.r[2] = if (p.r[2] as i32) < 401 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E9B9C } else { 0x800E9B64 };
            }
            0x800E9B64 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000026)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E9B80 } else { 0x800E9B7C };
            }
            0x800E9B7C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800E9B80;
            }
            0x800E9B80 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 400 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E9B9C } else { 0x800E9B8C };
            }
            0x800E9B8C => {
                p.cycles += 2;
                p.r[31] = 0x800E9B94;
                p.pc = 0x80138888;
                return;
            }
            0x800E9B94 => {
                p.cycles += 1;
                p.r[17] = p.r[2] & 0x1;
                p.pc = 0x800E9B98;
            }
            0x800E9B98 => {
                p.cycles += 1;
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800E9B9C;
            }
            0x800E9B9C => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800E9BB4 => {
                p.cycles += 31;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF90);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[16]);
                p.w8(p.r[17].wrapping_add(0x00000457), p.r[2] as u8);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000464)) as u32;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000464)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[19] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[18] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                p.r[2] = 0u32 | 0xF0;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x800E9CDC } else { 0x800E9C30 };
                if b_taken { return; }
            }
            0x800E9C30 => {
                p.cycles += 7;
                p.w16(p.r[29].wrapping_add(0x00000010), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x00000012), 0u32 as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000494)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[5] = p.r[29].wrapping_add(0x00000038);
                p.r[31] = 0x800E9C4C;
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[2] as u16);
                p.pc = 0x801409D4;
                return;
            }
            0x800E9C4C => {
                p.cycles += 7;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000047A)) as u32;
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFE);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800E9C70 } else { 0x800E9C68 };
            }
            0x800E9C68 => {
                p.cycles += 2;
                p.w32(p.r[29].wrapping_add(0x0000001C), 0u32);
                p.pc = 0x800E9CB8;
                return;
            }
            0x800E9C70 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000047A)) as u32;
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.r[2] = 0u32.wrapping_add(0xFFFFFFD8);
                p.pc = if b_taken { 0x800E9CB4 } else { 0x800E9C88 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e9c88(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E9C88 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000047A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFB0);
                p.pc = if b_taken { 0x800E9CB4 } else { 0x800E9C98 };
            }
            0x800E9C98 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000047A)) as u32;
                p.r[3] = 0u32 | 0x1;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0u32.wrapping_add(0xFFFFFF60);
                p.pc = if b_taken { 0x800E9CB4 } else { 0x800E9CB0 };
            }
            0x800E9CB0 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0xFFFFFF88);
                p.pc = 0x800E9CB4;
            }
            0x800E9CB4 => {
                p.cycles += 1;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.pc = 0x800E9CB8;
            }
            0x800E9CB8 => {
                p.cycles += 5;
                p.r[4] = p.r[29].wrapping_add(0x00000038);
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[6] = p.r[29].wrapping_add(0x00000028);
                p.r[31] = 0x800E9CCC;
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.pc = 0x80154118;
                return;
            }
            0x800E9CCC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[19] = p.r[19].wrapping_add(p.r[2]);
                p.r[18] = p.r[18].wrapping_add(p.r[3]);
                p.pc = 0x800E9CDC;
            }
            0x800E9CDC => {
                p.cycles += 8;
                p.w16(p.r[29].wrapping_add(0x00000010), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x00000012), 0u32 as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000048A)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[16] = p.r[29].wrapping_add(0x00000038);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800E9CFC;
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[2] as u16);
                p.pc = 0x801409D4;
                return;
            }
            0x800E9CFC => {
                p.cycles += 13;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000726)) as u32;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x000005B4));
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 4;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x800E9D34 } else { 0x800E9D30 };
            }
            0x800E9D30 => {
                p.cycles += 1;
                p.on_break(0x800E9D30);
                return;
            }
            0x800E9D34 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E9D4C } else { 0x800E9D40 };
            }
            0x800E9D40 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800E9D4C } else { 0x800E9D48 };
            }
            0x800E9D48 => {
                p.cycles += 1;
                p.on_break(0x800E9D48);
                return;
            }
            0x800E9D4C => {
                p.cycles += 8;
                p.r[2] = p.lo;
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[6] = p.r[29].wrapping_add(0x00000028);
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_add(0x000000C8);
                p.r[31] = 0x800E9D6C;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.pc = 0x80154118;
                return;
            }
            0x800E9D6C => {
                p.cycles += 14;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.r[2] = p.r[19].wrapping_add(p.r[2]);
                p.w32(p.r[17].wrapping_add(0x000004F4), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000002C));
                                p.r[2] = p.r[18].wrapping_add(p.r[2]);
                p.w32(p.r[17].wrapping_add(0x000004F8), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000073C));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000740));
                p.r[6] = p.r32(p.r[17].wrapping_add(0x000004F4));
                p.r[7] = p.r32(p.r[17].wrapping_add(0x000004F8));
                p.r[31] = 0x800E9DA4;
                p.pc = 0x800E9DF0;
                return;
            }
            0x800E9DA4 => {
                p.cycles += 6;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000048A)) as u32;
                p.r[4] = p.r[17].wrapping_add(0x00000482);
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[17].wrapping_add(0x00000482), p.r[3] as u16);
                p.r[31] = 0x800E9DBC;
                p.pc = 0x80156B1C;
                return;
            }
            0x800E9DBC => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000750));
                p.r[4] = p.r[17].wrapping_add(0x00000480);
                p.w16(p.r[17].wrapping_add(0x00000480), p.r[2] as u16);
                p.r[31] = 0x800E9DD0;
                p.pc = 0x80156B1C;
                return;
            }
            0x800E9DD0 => {
                p.cycles += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[29] = p.r[29].wrapping_add(0x00000070);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800E9DF0 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = p.r[7].wrapping_sub(p.r[5]);
                let b_taken = p.r[5] != 0u32;
                p.r[4] = p.r[6].wrapping_sub(p.r[4]);
                p.pc = if b_taken { 0x800E9E08 } else { 0x800E9E04 };
            }
            0x800E9E04 => {
                p.cycles += 1;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x800E9E08;
            }
            0x800E9E08 => {
                p.cycles += 2;
                p.r[31] = 0x800E9E10;
                p.pc = 0x80140E04;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e9e10(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E9E10 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800E9E20 => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.r[2] = if (p.r[2] as i32) < 5601 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E9E64 } else { 0x800E9E48 };
            }
            0x800E9E48 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000472)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 421 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E9FB0 } else { 0x800E9E64 };
                if b_taken { return; }
            }
            0x800E9E64 => {
                p.cycles += 5;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800E9E78;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CF0C;
                return;
            }
            0x800E9E78 => {
                p.cycles += 4;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[3] != 0u32;
                p.r[4] = p.r[2].wrapping_add(0x0000014C);
                p.pc = if b_taken { 0x800E9E8C } else { 0x800E9E88 };
            }
            0x800E9E88 => {
                p.cycles += 1;
                p.r[4] = p.r[2].wrapping_add(0x000004FC);
                p.pc = 0x800E9E8C;
            }
            0x800E9E8C => {
                p.cycles += 8;
                p.r[3] = p.r8(p.r[4].wrapping_add(0x00000008)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r[3] << 24;
                p.r[3] = ((p.r[3] as i32) >> 24) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x800E9EBC } else { 0x800E9EAC };
            }
            0x800E9EAC => {
                p.cycles += 4;
                p.w16(p.r[16].wrapping_add(0x00000472), 0u32 as u16);
                p.w8(p.r[4].wrapping_add(0x00000008), p.r[2] as u8);
                p.pc = 0x800EA258;
                return;
            }
            0x800E9EBC => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000048E)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000750));
                p.r[4] = p.r[29].wrapping_add(0x00000014);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[31] = 0x800E9EDC;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800E9EDC => {
                p.cycles += 6;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000071C)) as u32;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000560)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800E9EF8 } else { 0x800E9EF4 };
            }
            0x800E9EF4 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800E9EF8;
            }
            0x800E9EF8 => {
                p.cycles += 11;
                p.r[2] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[5] = p.r[2] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x800E9F28 } else { 0x800E9F24 };
            }
            0x800E9F24 => {
                p.cycles += 1;
                p.on_break(0x800E9F24);
                return;
            }
            0x800E9F28 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E9F40 } else { 0x800E9F34 };
            }
            0x800E9F34 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800E9F40 } else { 0x800E9F3C };
            }
            0x800E9F3C => {
                p.cycles += 1;
                p.on_break(0x800E9F3C);
                return;
            }
            0x800E9F40 => {
                p.cycles += 6;
                p.r[3] = p.lo;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[2] = 0u32.wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E9F64 } else { 0x800E9F58 };
            }
            0x800E9F58 => {
                p.cycles += 3;
                p.w8(p.r[16].wrapping_add(0x00000054), p.r[2] as u8);
                p.pc = 0x800E9F84;
                return;
            }
            0x800E9F64 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E9F7C } else { 0x800E9F70 };
                if b_taken { return; }
            }
            0x800E9F70 => {
                p.cycles += 3;
                p.w8(p.r[16].wrapping_add(0x00000053), p.r[2] as u8);
                p.pc = 0x800E9F84;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e9f7c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E9F7C => {
                p.cycles += 2;
                p.w8(p.r[16].wrapping_add(0x00000455), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000460), 0u32 as u8);
                p.pc = 0x800E9F84;
            }
            0x800E9F84 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000472)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 601 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EA248 } else { 0x800E9FA0 };
                if b_taken { return; }
            }
            0x800E9FA0 => {
                p.cycles += 4;
                p.w8(p.r[16].wrapping_add(0x00000455), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000460), 0u32 as u8);
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x800EA248;
                return;
            }
            0x800E9FB0 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000005B0));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E9FCC } else { 0x800E9FC8 };
            }
            0x800E9FC8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800E9FCC;
            }
            0x800E9FCC => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[17] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EA1DC } else { 0x800E9FD8 };
                if b_taken { return; }
            }
            0x800E9FD8 => {
                p.cycles += 5;
                p.w8(p.r[16].wrapping_add(0x00000057), p.r[17] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000045E)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EA0A0 } else { 0x800E9FEC };
            }
            0x800E9FEC => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000750));
                p.r[4] = p.r[29].wrapping_add(0x00000014);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[31] = 0x800EA00C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800EA00C => {
                p.cycles += 6;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000071C)) as u32;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000560)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800EA028 } else { 0x800EA024 };
            }
            0x800EA024 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800EA028;
            }
            0x800EA028 => {
                p.cycles += 11;
                p.r[2] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[5] = p.r[2] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x800EA058 } else { 0x800EA054 };
            }
            0x800EA054 => {
                p.cycles += 1;
                p.on_break(0x800EA054);
                return;
            }
            0x800EA058 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800EA070 } else { 0x800EA064 };
            }
            0x800EA064 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800EA070 } else { 0x800EA06C };
            }
            0x800EA06C => {
                p.cycles += 1;
                p.on_break(0x800EA06C);
                return;
            }
            0x800EA070 => {
                p.cycles += 6;
                p.r[3] = p.lo;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[2] = 0u32.wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x800EA094 } else { 0x800EA088 };
            }
            0x800EA088 => {
                p.cycles += 3;
                p.w8(p.r[16].wrapping_add(0x00000054), p.r[17] as u8);
                p.pc = 0x800EA0A0;
            }
            0x800EA094 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EA0A0 } else { 0x800EA09C };
            }
            0x800EA09C => {
                p.cycles += 1;
                p.w8(p.r[16].wrapping_add(0x00000053), p.r[17] as u8);
                p.pc = 0x800EA0A0;
            }
            0x800EA0A0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.r[2] = if (p.r[2] as i32) < 3201 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EA258 } else { 0x800EA0B4 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ea0b4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EA0B4 => {
                p.cycles += 2;
                p.r[31] = 0x800EA0BC;
                p.r[17] = 0u32 | 0x8;
                p.pc = 0x80129AF8;
                return;
            }
            0x800EA0BC => {
                p.cycles += 11;
                p.r[2] = p.r[17].wrapping_sub(p.r[2]);
                p.r[3] = p.r[2] << 4;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x0000083E)) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(0x00000078);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800EA1BC } else { 0x800EA0E8 };
            }
            0x800EA0E8 => {
                p.cycles += 2;
                p.r[31] = 0x800EA0F0;
                p.pc = 0x80129AF8;
                return;
            }
            0x800EA0F0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == p.r[17];
                p.pc = if b_taken { 0x800EA108 } else { 0x800EA0F8 };
            }
            0x800EA0F8 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[2] = 0u32 | 0x20;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x800EA1A0 } else { 0x800EA108 };
            }
            0x800EA108 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000045E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x6;
                p.pc = if b_taken { 0x800EA14C } else { 0x800EA118 };
            }
            0x800EA118 => {
                p.cycles += 6;
                p.w8(p.r[16].wrapping_add(0x00000815), p.r[2] as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.r[2] = if (p.r[2] as i32) < 4000 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EA1A8 } else { 0x800EA130 };
            }
            0x800EA130 => {
                p.cycles += 2;
                p.r[31] = 0x800EA138;
                p.pc = 0x80138888;
                return;
            }
            0x800EA138 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EA1A8 } else { 0x800EA144 };
            }
            0x800EA144 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x2;
                p.pc = 0x800EA184;
            }
            0x800EA14C => {
                p.cycles += 2;
                p.r[31] = 0x800EA154;
                p.pc = 0x80138888;
                return;
            }
            0x800EA154 => {
                p.cycles += 4;
                p.r[2] = p.r[2] & 0x5;
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0u32 | 0x5;
                p.pc = if b_taken { 0x800EA170 } else { 0x800EA164 };
            }
            0x800EA164 => {
                p.cycles += 3;
                p.w8(p.r[16].wrapping_add(0x00000815), p.r[2] as u8);
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x800EA1A8;
            }
            0x800EA170 => {
                p.cycles += 2;
                p.r[31] = 0x800EA178;
                p.pc = 0x80138888;
                return;
            }
            0x800EA178 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x800EA190 } else { 0x800EA184 };
            }
            0x800EA184 => {
                p.cycles += 3;
                p.w8(p.r[16].wrapping_add(0x00000815), p.r[2] as u8);
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x800EA1A8;
            }
            0x800EA190 => {
                p.cycles += 4;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[16].wrapping_add(0x00000815), p.r[2] as u8);
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x800EA1A8;
            }
            0x800EA1A0 => {
                p.cycles += 2;
                p.w8(p.r[16].wrapping_add(0x00000815), 0u32 as u8);
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x800EA1A8;
            }
            0x800EA1A8 => {
                p.cycles += 5;
                p.w16(p.r[16].wrapping_add(0x0000082E), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000083E), 0u32 as u16);
                p.w8(p.r[16].wrapping_add(0x0000005E), p.r[2] as u8);
                p.pc = 0x800EA258;
                return;
            }
            0x800EA1BC => {
                p.cycles += 2;
                p.r[31] = 0x800EA1C4;
                p.pc = 0x8015531C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ea1c4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EA1C4 => {
                p.cycles += 6;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000083E)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x0000083E), p.r[3] as u16);
                p.pc = 0x800EA258;
            }
            0x800EA1DC => {
                p.cycles += 11;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000004C4));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000005C8));
                                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EA20C } else { 0x800EA208 };
            }
            0x800EA208 => {
                p.cycles += 1;
                p.on_break(0x800EA208);
                return;
            }
            0x800EA20C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800EA224 } else { 0x800EA218 };
            }
            0x800EA218 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x800EA224 } else { 0x800EA220 };
            }
            0x800EA220 => {
                p.cycles += 1;
                p.on_break(0x800EA220);
                return;
            }
            0x800EA224 => {
                p.cycles += 9;
                p.r[2] = p.lo;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 5;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EA254 } else { 0x800EA248 };
            }
            0x800EA248 => {
                p.cycles += 3;
                p.w8(p.r[16].wrapping_add(0x00000057), p.r[2] as u8);
                p.pc = 0x800EA258;
            }
            0x800EA254 => {
                p.cycles += 1;
                p.w8(p.r[16].wrapping_add(0x00000057), 0u32 as u8);
                p.pc = 0x800EA258;
            }
            0x800EA258 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800EA270 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.r[31] = 0x800EA28C;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.pc = 0x800E89E8;
                return;
            }
            0x800EA28C => {
                p.cycles += 4;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x000004CC));
                p.r[18] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x800EA29C;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800EBB74;
                return;
            }
            0x800EA29C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EA378 } else { 0x800EA2A8 };
                if b_taken { return; }
            }
            0x800EA2A8 => {
                p.cycles += 13;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000022)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000750));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.w8(p.r[17].wrapping_add(0x0000003B), p.r[2] as u8);
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800EA2DC;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CF0C;
                return;
            }
            0x800EA2DC => {
                p.cycles += 4;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800EA2F8 } else { 0x800EA2EC };
            }
            0x800EA2EC => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x000001C6)) as u32;
                p.r[2] = p.r[2] << 16;
                p.pc = 0x800EA304;
            }
            0x800EA2F8 => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000576)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.pc = 0x800EA304;
            }
            0x800EA304 => {
                p.cycles += 5;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = 0u32 | 0x20;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EA328 } else { 0x800EA318 };
            }
            0x800EA318 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000458)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EA32C } else { 0x800EA328 };
                if b_taken { return; }
            }
            0x800EA328 => {
                p.cycles += 1;
                p.w8(p.r[17].wrapping_add(0x0000003C), p.r[2] as u8);
                p.pc = 0x800EA32C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ea32c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EA32C => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000576)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EA36C } else { 0x800EA348 };
            }
            0x800EA348 => {
                p.cycles += 2;
                p.r[31] = 0x800EA350;
                p.pc = 0x80138888;
                return;
            }
            0x800EA350 => {
                p.cycles += 4;
                p.r[2] = p.r[2] & 0x3;
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EA36C } else { 0x800EA360 };
            }
            0x800EA360 => {
                p.cycles += 3;
                p.w8(p.r[17].wrapping_add(0x0000003C), p.r[2] as u8);
                p.pc = 0x800EA398;
            }
            0x800EA36C => {
                p.cycles += 3;
                p.w8(p.r[17].wrapping_add(0x0000003C), 0u32 as u8);
                p.pc = 0x800EA398;
            }
            0x800EA378 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000048E)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000750));
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[31] = 0x800EA398;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.pc = 0x800E9504;
                return;
            }
            0x800EA398 => {
                p.cycles += 2;
                p.r[31] = 0x800EA3A0;
                p.r[4] = p.r[29].wrapping_add(0x00000014);
                p.pc = 0x80156ABC;
                return;
            }
            0x800EA3A0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000456)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EA59C } else { 0x800EA3B0 };
                if b_taken { return; }
            }
            0x800EA3B0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000452)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EA420 } else { 0x800EA3C0 };
            }
            0x800EA3C0 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000726)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000005B0));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800EA3DC } else { 0x800EA3D8 };
            }
            0x800EA3D8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800EA3DC;
            }
            0x800EA3DC => {
                p.cycles += 4;
                p.r[3] = p.r[3] << 1;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EA548 } else { 0x800EA3EC };
                if b_taken { return; }
            }
            0x800EA3EC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000078)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EA54C } else { 0x800EA3FC };
                if b_taken { return; }
            }
            0x800EA3FC => {
                p.cycles += 6;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000726)) as u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x50;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800EA414;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x80156C70;
                return;
            }
            0x800EA414 => {
                p.cycles += 3;
                p.w16(p.r[17].wrapping_add(0x00000726), p.r[2] as u16);
                p.pc = 0x800EA54C;
                return;
            }
            0x800EA420 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = 0u32 | 0xF0;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x800EA548 } else { 0x800EA430 };
                if b_taken { return; }
            }
            0x800EA430 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000750));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000075C));
                p.r[16] = p.r[29].wrapping_add(0x00000018);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800EA44C;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800EA44C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800EA4BC } else { 0x800EA45C };
                if b_taken { return; }
            }
            0x800EA45C => {
                p.cycles += 2;
                p.r[31] = 0x800EA464;
                p.pc = 0x8015531C;
                return;
            }
            0x800EA464 => {
                p.cycles += 16;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000075C));
                p.r[2] = p.r[3] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x0000075C), p.r[4]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000750));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000075C));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800EA4A4;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x80156ABC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ea4a4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EA4A4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = p.r[17].wrapping_add(0x0000071C);
                p.pc = if b_taken { 0x800EA520 } else { 0x800EA4B4 };
            }
            0x800EA4B4 => {
                p.cycles += 2;
                p.pc = 0x800EA514;
            }
            0x800EA4BC => {
                p.cycles += 2;
                p.r[31] = 0x800EA4C4;
                p.pc = 0x8015531C;
                return;
            }
            0x800EA4C4 => {
                p.cycles += 16;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000075C));
                p.r[2] = p.r[3] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x0000075C), p.r[4]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000750));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000075C));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800EA504;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800EA504 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[4] = p.r[17].wrapping_add(0x0000071C);
                p.pc = if b_taken { 0x800EA520 } else { 0x800EA514 };
            }
            0x800EA514 => {
                p.cycles += 2;
                p.r[31] = 0x800EA51C;
                p.r[5] = p.r[17].wrapping_add(0x0000006C);
                p.pc = 0x800DF990;
                return;
            }
            0x800EA51C => {
                p.cycles += 1;
                p.r[18] = 0u32 | 0x1;
                p.pc = 0x800EA520;
            }
            0x800EA520 => {
                p.cycles += 10;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000071C)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w16(p.r[17].wrapping_add(0x0000071C), p.r[3] as u16);
                p.pc = 0x800EA54C;
            }
            0x800EA548 => {
                p.cycles += 1;
                p.r[18] = 0u32 | 0x1;
                p.pc = 0x800EA54C;
            }
            0x800EA54C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000078)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[18] & 0xFF;
                p.pc = if b_taken { 0x800EA6CC } else { 0x800EA55C };
                if b_taken { return; }
            }
            0x800EA55C => {
                p.cycles += 6;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000071C)) as u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x5A;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800EA574;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x80156B8C;
                return;
            }
            0x800EA574 => {
                p.cycles += 7;
                p.w16(p.r[17].wrapping_add(0x0000071C), p.r[2] as u16);
                p.r[5] = p.r16(p.r[17].wrapping_add(0x0000048A)) as u32;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000750));
                p.r[6] = 0u32 | 0x5A;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800EA590;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80156B8C;
                return;
            }
            0x800EA590 => {
                p.cycles += 3;
                p.w32(p.r[17].wrapping_add(0x00000750), p.r[2]);
                p.r[2] = p.r[18] & 0xFF;
                p.pc = 0x800EA6CC;
                return;
            }
            0x800EA59C => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000472)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 601 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EA6C4 } else { 0x800EA5B8 };
                if b_taken { return; }
            }
            0x800EA5B8 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000047E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 6145 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EA6C4 } else { 0x800EA5D4 };
                if b_taken { return; }
            }
            0x800EA5D4 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000014));
                                let b_taken = (p.r[4] as i32) >= 0;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EA5E8 } else { 0x800EA5E4 };
            }
            0x800EA5E4 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800EA5E8;
            }
            0x800EA5E8 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 57 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[3] as i32) < 342 { 1 } else { 0 };
                p.pc = if b_taken { 0x800EA61C } else { 0x800EA5F4 };
                if b_taken { return; }
            }
            0x800EA5F4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000452)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EA66C } else { 0x800EA604 };
                if b_taken { return; }
            }
            0x800EA604 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = 0u32 | 0xF0;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EA66C } else { 0x800EA614 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

