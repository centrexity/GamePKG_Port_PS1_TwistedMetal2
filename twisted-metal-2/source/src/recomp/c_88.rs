// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8015F92C {
        if v_pc >= 0x8015EC58 && v_pc <= 0x8015ED84 { f_8015ec58(p); return; }
        if v_pc >= 0x8015ED88 && v_pc <= 0x8015EF1C { f_8015ed88(p); return; }
        if v_pc >= 0x8015EF30 && v_pc <= 0x8015F094 { f_8015ef30(p); return; }
        if v_pc >= 0x8015F0B4 && v_pc <= 0x8015F274 { f_8015f0b4(p); return; }
        if v_pc >= 0x8015F27C && v_pc <= 0x8015F4F0 { f_8015f27c(p); return; }
        if v_pc >= 0x8015F4FC && v_pc <= 0x8015F658 { f_8015f4fc(p); return; }
        if v_pc >= 0x8015F668 && v_pc <= 0x8015F7D4 { f_8015f668(p); return; }
        if v_pc >= 0x8015F7E8 && v_pc <= 0x8015F928 { f_8015f7e8(p); return; }
    } else {
        if v_pc >= 0x8015F92C && v_pc <= 0x8015FBD4 { f_8015f92c(p); return; }
        if v_pc >= 0x8015FBE0 && v_pc <= 0x8015FD10 { f_8015fbe0(p); return; }
        if v_pc >= 0x8015FD1C && v_pc <= 0x8015FE4C { f_8015fd1c(p); return; }
        if v_pc >= 0x8015FE50 && v_pc <= 0x801600AC { f_8015fe50(p); return; }
        if v_pc >= 0x801600C8 && v_pc <= 0x801601FC { f_801600c8(p); return; }
        if v_pc >= 0x80160204 && v_pc <= 0x80160358 { f_80160204(p); return; }
        if v_pc >= 0x80160368 && v_pc <= 0x801604E0 { f_80160368(p); return; }
        if v_pc >= 0x801604F0 && v_pc <= 0x8016063C { f_801604f0(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_8015ec58(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015EC58 => {
                p.cycles += 8;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000003)) as u32;
                                p.w8(p.r[29].wrapping_add(0x00000010), p.r[2] as u8);
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.w8(p.r[29].wrapping_add(0x00000012), 0u32 as u8);
                p.r[31] = 0x8015EC78;
                p.w8(p.r[29].wrapping_add(0x00000011), p.r[2] as u8);
                p.pc = 0x8013AD34;
                return;
            }
            0x8015EC78 => {
                p.cycles += 1;
                p.w32(p.r[28].wrapping_add(0x000004BC), p.r[2]);
                p.pc = 0x8015EC7C;
            }
            0x8015EC7C => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000004BC));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004C0));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8015ECA8 } else { 0x8015EC94 };
            }
            0x8015EC94 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004C4));
                                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015ECC4 } else { 0x8015ECA8 };
            }
            0x8015ECA8 => {
                p.cycles += 2;
                p.r[31] = 0x8015ECB0;
                p.r[4] = 0u32 | 0x3;
                p.pc = 0x8015EDAC;
                return;
            }
            0x8015ECB0 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x000004B4), p.r[16]);
                p.pc = 0x8015ECC4;
            }
            0x8015ECBC => {
                p.cycles += 2;
                p.r[31] = 0x8015ECC4;
                p.r[4] = 0u32 | 0x3;
                p.pc = 0x8015EDAC;
                return;
            }
            0x8015ECC4 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015ECD8 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x8015ECE8;
                p.r[4] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8014510C;
                return;
            }
            0x8015ECE8 => {
                p.cycles += 12;
                p.r[3] = 0x88880000;
                p.r[3] = p.r[3] | 0x8889;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[4] = p.r[6].wrapping_add(p.r[2]);
                p.r[4] = ((p.r[4] as i32) >> 3) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r[4] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8015ED9C } else { 0x8015ED18 };
                if b_taken { return; }
            }
            0x8015ED18 => {
                p.cycles += 2;
                p.r[31] = 0x8015ED20;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x8013A6A4;
                return;
            }
            0x8015ED20 => {
                p.cycles += 4;
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x5;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x8015ED64 } else { 0x8015ED30 };
            }
            0x8015ED30 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x8015ED9C } else { 0x8015ED38 };
                if b_taken { return; }
            }
            0x8015ED38 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000004BC));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004C0));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8015ED64 } else { 0x8015ED50 };
            }
            0x8015ED50 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004C4));
                                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015ED74 } else { 0x8015ED64 };
            }
            0x8015ED64 => {
                p.cycles += 2;
                p.r[31] = 0x8015ED6C;
                p.r[4] = 0u32 | 0x6;
                p.pc = 0x8015EDAC;
                return;
            }
            0x8015ED6C => {
                p.cycles += 2;
                p.pc = 0x8015ED9C;
                return;
            }
            0x8015ED74 => {
                p.cycles += 2;
                p.r[31] = 0x8015ED7C;
                p.r[4] = p.r[29].wrapping_add(0x00000015);
                p.pc = 0x8013AD34;
                return;
            }
            0x8015ED7C => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8015ED88 } else { 0x8015ED84 };
                if b_taken { return; }
            }
            0x8015ED84 => {
                p.cycles += 1;
                p.w32(p.r[28].wrapping_add(0x000004BC), p.r[2]);
                p.pc = 0x8015ED88;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015ed88(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015ED88 => {
                p.cycles += 2;
                p.r[31] = 0x8015ED90;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015EAE4;
                return;
            }
            0x8015ED90 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x11;
                p.r[31] = 0x8015ED9C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013A874;
                return;
            }
            0x8015ED9C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015EDAC => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000004C4));
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[31] = 0x8015EDC8;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x8013AC30;
                return;
            }
            0x8015EDC8 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8015EDD4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015EAE4;
                return;
            }
            0x8015EDD4 => {
                p.cycles += 4;
                p.r[4] = p.r[16] & 0xFF;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8015EDE4;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013A72C;
                return;
            }
            0x8015EDE4 => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004B8));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000004C4));
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x000004BC), p.r[3]);
                p.w32(p.r[28].wrapping_add(0x000004B8), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015EE0C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015EE14 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x000004B4), 0u32);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015EE20 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004B4));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015EE2C => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004B8));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015EE38 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004BC));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015EE44 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = p.r[4].wrapping_add(0u32);
                p.r[31] = 0x8015EE58;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x8015EE68;
                return;
            }
            0x8015EE58 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015EE68 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.r[20] = p.r[5].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x1;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[31] = 0x8015EE9C;
                p.w8(p.r[29].wrapping_add(0x00000010), p.r[2] as u8);
                p.pc = 0x8013A6E4;
                return;
            }
            0x8015EE9C => {
                p.cycles += 6;
                p.r[4] = 0u32 | 0x13;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[17] = p.r[29].wrapping_add(0x00000018);
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8015EEB4;
                p.r[21] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8013A9B0;
                return;
            }
            0x8015EEB4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015F034 } else { 0x8015EEBC };
                if b_taken { return; }
            }
            0x8015EEBC => {
                p.cycles += 19;
                p.r[4] = p.r8(p.r[29].wrapping_add(0x00000019)) as u32;
                p.r[5] = p.r8(p.r[29].wrapping_add(0x0000001A)) as u32;
                p.r[3] = p.r[4] >> 4;
                p.r[2] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.r[4] = p.r[4] & 0xF;
                p.r[16] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[5] >> 4;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.r[5] = p.r[5] & 0xF;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006BA4));
                                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[19] = p.r[3].wrapping_add(p.r[5]);
                p.pc = if b_taken { 0x8015EF1C } else { 0x8015EF08 };
            }
            0x8015EF08 => {
                p.cycles += 5;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x000011C0);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8015EF1C;
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.pc = 0x801388A8;
                return;
            }
            0x8015EF1C => {
                p.cycles += 5;
                p.w8(p.r[29].wrapping_add(0x00000010), 0u32 as u8);
                p.r[4] = 0u32 | 0x14;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8015EF30;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8013A9B0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015ef30(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015EF30 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015F034 } else { 0x8015EF38 };
            }
            0x8015EF38 => {
                p.cycles += 9;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000019)) as u32;
                                p.w8(p.r[20].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = p.r8(p.r[29].wrapping_add(0x0000001A)) as u32;
                p.w8(p.r[20].wrapping_add(0x00000002), 0u32 as u8);
                p.w8(p.r[20].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[2] = if (p.r[19] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8015EFD8 } else { 0x8015EF5C };
            }
            0x8015EF5C => {
                p.cycles += 1;
                p.r[17] = p.r[20].wrapping_add(0x00000004);
                p.pc = 0x8015EF60;
            }
            0x8015EF60 => {
                p.cycles += 18;
                p.r[2] = 0x66660000;
                p.r[2] = p.r[2] | 0x6667;
                p.op_mult(p.r[16], p.r[2]);
                p.r[4] = 0u32 | 0x14;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = ((p.r[16] as i32) >> 31) as u32;
                p.r[3] = p.hi;
                p.r[3] = ((p.r[3] as i32) >> 2) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[7] = p.r[3] << 4;
                p.r[2] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.r[2] = p.r[16].wrapping_sub(p.r[2]);
                p.r[7] = p.r[7].wrapping_add(p.r[2]);
                p.r[31] = 0x8015EFA8;
                p.w8(p.r[29].wrapping_add(0x00000010), p.r[7] as u8);
                p.pc = 0x8013A9B0;
                return;
            }
            0x8015EFA8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8015F034 } else { 0x8015EFB0 };
            }
            0x8015EFB0 => {
                p.cycles += 10;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000019)) as u32;
                                p.w8(p.r[17].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = p.r8(p.r[29].wrapping_add(0x0000001A)) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.w8(p.r[17].wrapping_add(0x00000002), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[2] = if (p.r[19] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8015EF60 } else { 0x8015EFD8 };
                if p.cycles >= p.next_event { return; }
            }
            0x8015EFD8 => {
                p.cycles += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006BA4));
                                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[18].wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8015F024 } else { 0x8015EFF0 };
            }
            0x8015EFF0 => {
                p.cycles += 2;
                let b_taken = (p.r[17] as i32) < 0;
                p.r[18] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8015F024 } else { 0x8015EFF8 };
            }
            0x8015EFF8 => {
                p.cycles += 1;
                p.r[16] = p.r[20].wrapping_add(0u32);
                p.pc = 0x8015EFFC;
            }
            0x8015EFFC => {
                p.cycles += 7;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x000011D0);
                p.r[5] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[6] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.r[31] = 0x8015F018;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x801388A8;
                return;
            }
            0x8015F018 => {
                p.cycles += 3;
                p.r[2] = if (p.r[17] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015EFFC } else { 0x8015F024 };
                if p.cycles >= p.next_event { return; }
            }
            0x8015F024 => {
                p.cycles += 2;
                p.r[31] = 0x8015F02C;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.pc = 0x8013A6E4;
                return;
            }
            0x8015F02C => {
                p.cycles += 2;
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8015F064;
            }
            0x8015F034 => {
                p.cycles += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006BA4));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015F058 } else { 0x8015F048 };
            }
            0x8015F048 => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x000011EC);
                p.r[31] = 0x8015F058;
                p.pc = 0x801388A8;
                return;
            }
            0x8015F058 => {
                p.cycles += 2;
                p.r[31] = 0x8015F060;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.pc = 0x8013A6E4;
                return;
            }
            0x8015F060 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015F064;
            }
            0x8015F064 => {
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
            0x8015F08C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015F094 => {
                p.cycles += 8;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0x00001200);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[3]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015f0b4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015F0B4 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x8015F0C8;
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.pc = 0x8015DB28;
                return;
            }
            0x8015F0C8 => {
                p.cycles += 9;
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0x00001228);
                p.w32(p.r[16].wrapping_add(0x00000038), p.r[2]);
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015F0EC => {
                p.cycles += 9;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32 | 0x23;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF1EC);
                p.r[2] = 0u32 | 0x22;
                p.w32(p.r[28].wrapping_add(0x000004D4), p.r[2]);
                p.r[2] = 0u32 | 0x23;
                p.w32(p.r[28].wrapping_add(0x000004D8), 0u32);
                p.w32(p.r[28].wrapping_add(0x000004D0), p.r[2]);
                p.pc = 0x8015F110;
            }
            0x8015F110 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.w32(p.r[2].wrapping_add(0x00000074), 0u32);
                p.r[2] = if (p.r[4] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8015F110 } else { 0x8015F12C };
                if p.cycles >= p.next_event { return; }
            }
            0x8015F12C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015F134 => {
                p.cycles += 9;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32 | 0x23;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF1EC);
                p.r[2] = 0u32 | 0x22;
                p.w32(p.r[28].wrapping_add(0x000004D4), p.r[2]);
                p.r[2] = 0u32 | 0x23;
                p.w32(p.r[28].wrapping_add(0x000004D8), 0u32);
                p.w32(p.r[28].wrapping_add(0x000004D0), p.r[2]);
                p.pc = 0x8015F158;
            }
            0x8015F158 => {
                p.cycles += 13;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                p.w32(p.r[2].wrapping_add(0x0000006C), 0u32);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                p.w32(p.r[2].wrapping_add(0x00000068), 0u32);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.w32(p.r[2].wrapping_add(0x00000074), 0u32);
                p.r[2] = if (p.r[4] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8015F158 } else { 0x8015F18C };
                if p.cycles >= p.next_event { return; }
            }
            0x8015F18C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015F194 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004D0));
                                let b_taken = p.r[2] == 0u32;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8015F274 } else { 0x8015F1A4 };
            }
            0x8015F1A4 => {
                p.cycles += 6;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x000004D8));
                p.r[5] = p.r32(p.r[28].wrapping_add(0x000004D4));
                                p.r[2] = if (p.r[5] as i32) < (p.r[6] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8015F274 } else { 0x8015F1BC };
            }
            0x8015F1BC => {
                p.cycles += 5;
                p.r[9] = 0u32 | 0x1;
                p.r[8] = 0x80180000;
                p.r[8] = p.r[8].wrapping_add(0xFFFFF1EC);
                p.r[2] = p.r[6] << 2;
                p.r[4] = p.r[2].wrapping_add(p.r[8]);
                p.pc = 0x8015F1D0;
            }
            0x8015F1D0 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000074));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8015F260 } else { 0x8015F1E8 };
            }
            0x8015F1E8 => {
                p.cycles += 9;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000004D8));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004D0));
                p.r[7] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[28].wrapping_add(0x000004D0), p.r[2]);
                p.r[2] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3] << 2;
                p.pc = if b_taken { 0x8015F23C } else { 0x8015F20C };
            }
            0x8015F20C => {
                p.cycles += 2;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x000004D4));
                p.r[4] = p.r[2].wrapping_add(p.r[8]);
                p.pc = 0x8015F214;
            }
            0x8015F214 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000074));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015F254 } else { 0x8015F22C };
            }
            0x8015F22C => {
                p.cycles += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8015F214 } else { 0x8015F23C };
                if p.cycles >= p.next_event { return; }
            }
            0x8015F23C => {
                p.cycles += 6;
                p.w32(p.r[7].wrapping_add(0x00000070), p.r[6]);
                p.w32(p.r[7].wrapping_add(0x00000074), p.r[9]);
                p.w32(p.r[7].wrapping_add(0x00000050), 0u32);
                p.w32(p.r[7].wrapping_add(0x0000004C), 0u32);
                p.pc = 0x8015F274;
            }
            0x8015F254 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x000004D8), p.r[3]);
                p.pc = 0x8015F23C;
                if p.cycles >= p.next_event { return; }
            }
            0x8015F260 => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x000004D4));
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < (p.r[6] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8015F1D0 } else { 0x8015F274 };
                if p.cycles >= p.next_event { return; }
            }
            0x8015F274 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[7].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015f27c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015F27C => {
                p.cycles += 2;
                let b_taken = p.r[4] == 0u32;
                p.pc = if b_taken { 0x8015F2D8 } else { 0x8015F284 };
            }
            0x8015F284 => {
                p.cycles += 7;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000004D8));
                p.w32(p.r[4].wrapping_add(0x00000074), 0u32);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000070));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015F2A4 } else { 0x8015F2A0 };
            }
            0x8015F2A0 => {
                p.cycles += 1;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000070));
                p.pc = 0x8015F2A4;
            }
            0x8015F2A4 => {
                p.cycles += 6;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x000004D4));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000070));
                p.w32(p.r[28].wrapping_add(0x000004D8), p.r[3]);
                p.r[2] = if (p.r[5] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[5].wrapping_add(0u32);
                p.pc = if b_taken { 0x8015F2C0 } else { 0x8015F2BC };
            }
            0x8015F2BC => {
                p.cycles += 1;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000070));
                p.pc = 0x8015F2C0;
            }
            0x8015F2C0 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004D0));
                p.w32(p.r[28].wrapping_add(0x000004D4), p.r[3]);
                p.w32(p.r[4].wrapping_add(0x00000050), 0u32);
                p.w32(p.r[4].wrapping_add(0x0000004C), 0u32);
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x000004D0), p.r[2]);
                p.pc = 0x8015F2D8;
            }
            0x8015F2D8 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015F2E0 => {
                p.cycles += 19;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[7].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.r[31] = 0x8015F32C;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015DBB0;
                return;
            }
            0x8015F32C => {
                p.cycles += 19;
                p.w32(p.r[16].wrapping_add(0x00000018), p.r[17]);
                p.w32(p.r[16].wrapping_add(0x0000003C), p.r[18]);
                p.w32(p.r[16].wrapping_add(0x00000040), p.r[19]);
                p.w32(p.r[16].wrapping_add(0x00000044), p.r[20]);
                p.w32(p.r[16].wrapping_add(0x00000048), p.r[21]);
                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[22]);
                p.w32(p.r[16].wrapping_add(0x0000006C), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000068), 0u32);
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
            0x8015F378 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.r[5] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x8015F39C;
                p.r[6] = p.r[7].wrapping_add(0u32);
                p.pc = 0x8015DBB0;
                return;
            }
            0x8015F39C => {
                p.cycles += 36;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.w32(p.r[16].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000005)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.w32(p.r[16].wrapping_add(0x0000003C), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.w32(p.r[16].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.w32(p.r[16].wrapping_add(0x00000044), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000008)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.w32(p.r[16].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000000C));
                                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x0000006C), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000068), 0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015F42C => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000068));
                p.r[2] = 0u32 | 0x63;
                p.w32(p.r[28].wrapping_add(0x00000758), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000760), p.r[2]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x8015F488 } else { 0x8015F460 };
            }
            0x8015F460 => {
                p.cycles += 8;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000003C));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000040));
                p.r[6] = p.r[16].wrapping_add(0x00000058);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x8015F480;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x8015FF64;
                return;
            }
            0x8015F480 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[16].wrapping_add(0x00000068), p.r[2]);
                p.pc = 0x8015F488;
            }
            0x8015F488 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000006C));
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[28].wrapping_add(0x00000754), p.r[2]);
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x8015F658 } else { 0x8015F49C };
                if b_taken { return; }
            }
            0x8015F49C => {
                p.cycles += 7;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000006C));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = if p.r[2] < 0x0000000F { 1 } else { 0 };
                p.w32(p.r[28].wrapping_add(0x0000075C), p.r[3]);
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015F658 } else { 0x8015F4B8 };
                if b_taken { return; }
            }
            0x8015F4B8 => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001260));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x8015F4DC => {
                p.cycles += 1;
                p.r[17] = 0u32 | 0x1;
                p.pc = 0x8015F4E0;
            }
            0x8015F4E0 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                let b_taken = p.r[4] == 0u32;
                p.pc = if b_taken { 0x8015F654 } else { 0x8015F4F0 };
                if b_taken { return; }
            }
            0x8015F4F0 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[31] = 0x8015F4FC;
                p.pc = 0x80160958;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015f4fc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015F4FC => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                p.w32(p.r[2].wrapping_add(0x00000068), p.r[17]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000030));
                                p.w32(p.r[28].wrapping_add(0x0000075C), p.r[2]);
                p.pc = 0x8015F4E0;
                return;
            }
            0x8015F51C => {
                p.cycles += 1;
                p.r[17] = 0u32 | 0x1;
                p.pc = 0x8015F520;
            }
            0x8015F520 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                let b_taken = p.r[4] == 0u32;
                p.pc = if b_taken { 0x8015F654 } else { 0x8015F530 };
            }
            0x8015F530 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                                let b_taken = p.r[2] == 0u32;
                p.r[5] = 0u32 | 0x63;
                p.pc = if b_taken { 0x8015F558 } else { 0x8015F540 };
            }
            0x8015F540 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000028));
                let j_tgt = p.r[2];
                p.r[31] = 0x8015F550;
                p.pc = j_tgt;
                return;
            }
            0x8015F550 => {
                p.cycles += 2;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000075C));
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8015F558;
            }
            0x8015F558 => {
                p.cycles += 2;
                p.r[31] = 0x8015F560;
                p.pc = 0x80160958;
                return;
            }
            0x8015F560 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                p.w32(p.r[2].wrapping_add(0x00000068), p.r[17]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000030));
                                p.w32(p.r[28].wrapping_add(0x0000075C), p.r[2]);
                p.pc = 0x8015F520;
                if p.cycles >= p.next_event { return; }
            }
            0x8015F580 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000020)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000024));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8015F5A0;
                p.r[4] = p.r[16].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x8015F5A0 => {
                p.cycles += 4;
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[28].wrapping_add(0x00000754), p.r[2]);
                p.pc = 0x8015F658;
            }
            0x8015F5B0 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000020)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000024));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8015F5D0;
                p.r[4] = p.r[16].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x8015F5D0 => {
                p.cycles += 7;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[28].wrapping_add(0x00000754), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000758), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000760), p.r[3]);
                p.pc = 0x8015F658;
            }
            0x8015F5EC => {
                p.cycles += 1;
                p.r[3] = 0u32 | 0x1;
                p.pc = 0x8015F5F0;
            }
            0x8015F5F0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015F654 } else { 0x8015F600 };
            }
            0x8015F600 => {
                p.cycles += 6;
                p.w32(p.r[2].wrapping_add(0x00000068), p.r[3]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000030));
                                p.w32(p.r[28].wrapping_add(0x0000075C), p.r[2]);
                p.pc = 0x8015F5F0;
                if p.cycles >= p.next_event { return; }
            }
            0x8015F618 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[4] = 0u32 | 0x1;
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[28].wrapping_add(0x00000758), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000760), p.r[3]);
                p.pc = 0x8015F62C;
            }
            0x8015F62C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015F654 } else { 0x8015F63C };
            }
            0x8015F63C => {
                p.cycles += 6;
                p.w32(p.r[2].wrapping_add(0x00000068), p.r[4]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000030));
                                p.w32(p.r[28].wrapping_add(0x0000075C), p.r[2]);
                p.pc = 0x8015F62C;
                if p.cycles >= p.next_event { return; }
            }
            0x8015F654 => {
                p.cycles += 1;
                p.w32(p.r[28].wrapping_add(0x00000754), 0u32);
                p.pc = 0x8015F658;
            }
            0x8015F658 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000754));
                                let b_taken = p.r[2] == 0u32;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8015F81C } else { 0x8015F668 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015f668(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015F668 => {
                p.cycles += 2;
                p.r[18] = 0u32 | 0x1;
                p.r[19] = 0u32 | 0x2;
                p.pc = 0x8015F670;
            }
            0x8015F670 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000058)) as u32;
                                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015F81C } else { 0x8015F684 };
                if b_taken { return; }
            }
            0x8015F684 => {
                p.cycles += 2;
                p.r[31] = 0x8015F68C;
                p.pc = 0x801607D0;
                return;
            }
            0x8015F68C => {
                p.cycles += 4;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.w32(p.r[28].wrapping_add(0x0000075C), p.r[2]);
                let b_taken = p.r[4] == 0u32;
                p.pc = if b_taken { 0x8015F81C } else { 0x8015F69C };
                if b_taken { return; }
            }
            0x8015F69C => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000044));
                                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000048));
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[5] = p.r32(p.r[16].wrapping_add(0x0000003C));
                p.r[6] = p.r32(p.r[16].wrapping_add(0x00000040));
                p.r[31] = 0x8015F6C4;
                p.r[7] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80160B38;
                return;
            }
            0x8015F6C4 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x0000075C));
                p.r[31] = 0x8015F6D0;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8015FD50;
                return;
            }
            0x8015F6D0 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000075C));
                p.r[31] = 0x8015F6DC;
                p.pc = 0x80160A2C;
                return;
            }
            0x8015F6DC => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                p.w32(p.r[2].wrapping_add(0x00000068), p.r[18]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = if p.r[2] < 0x0000000E { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015F7FC } else { 0x8015F6FC };
                if b_taken { return; }
            }
            0x8015F6FC => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000012A0));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x8015F720 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000075C));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.pc = 0x8015F764;
            }
            0x8015F730 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                                let b_taken = p.r[2] != 0u32;
                p.r[5] = 0u32 | 0x63;
                p.pc = if b_taken { 0x8015F74C } else { 0x8015F740 };
            }
            0x8015F740 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000075C));
                p.pc = 0x8015F764;
            }
            0x8015F74C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000028));
                let j_tgt = p.r[2];
                p.r[31] = 0x8015F75C;
                p.pc = j_tgt;
                return;
            }
            0x8015F75C => {
                p.cycles += 2;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000075C));
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8015F764;
            }
            0x8015F764 => {
                p.cycles += 2;
                p.r[31] = 0x8015F76C;
                p.pc = 0x80160958;
                return;
            }
            0x8015F76C => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                p.w32(p.r[2].wrapping_add(0x00000044), p.r[19]);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = 0x8015F670;
                if p.cycles >= p.next_event { return; }
            }
            0x8015F780 => {
                p.cycles += 9;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                p.w32(p.r[3].wrapping_add(0x00000044), p.r[19]);
                p.w16(p.r[3].wrapping_add(0x00000052), p.r[18] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.w16(p.r[3].wrapping_add(0x00000050), p.r[2] as u16);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = 0x8015F670;
                if p.cycles >= p.next_event { return; }
            }
            0x8015F7A4 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                p.w32(p.r[2].wrapping_add(0x00000044), p.r[18]);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = 0x8015F670;
                if p.cycles >= p.next_event { return; }
            }
            0x8015F7B8 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000075C));
                p.w32(p.r[28].wrapping_add(0x00000758), p.r[18]);
                p.w32(p.r[28].wrapping_add(0x00000760), p.r[2]);
                p.w32(p.r[3].wrapping_add(0x00000044), p.r[18]);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = 0x8015F670;
                if p.cycles >= p.next_event { return; }
            }
            0x8015F7D4 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                p.w32(p.r[2].wrapping_add(0x00000044), 0u32);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = 0x8015F670;
                if p.cycles >= p.next_event { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015f7e8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015F7E8 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                p.w32(p.r[2].wrapping_add(0x00000044), p.r[19]);
                p.pc = 0x8015F808;
            }
            0x8015F7FC => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                p.w32(p.r[2].wrapping_add(0x00000044), 0u32);
                p.pc = 0x8015F808;
            }
            0x8015F808 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.w32(p.r[28].wrapping_add(0x00000758), p.r[18]);
                p.w32(p.r[28].wrapping_add(0x00000760), p.r[2]);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = 0x8015F670;
                return;
            }
            0x8015F81C => {
                p.cycles += 7;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000E60));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.r[2] = if p.r[2] < p.r[4] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[7] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x8015F83C } else { 0x8015F838 };
            }
            0x8015F838 => {
                p.cycles += 1;
                p.r[7] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.pc = 0x8015F83C;
            }
            0x8015F83C => {
                p.cycles += 7;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000E64));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.w32(p.r[28].wrapping_add(0x00000764), p.r[7]);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8015F85C } else { 0x8015F858 };
            }
            0x8015F858 => {
                p.cycles += 1;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.pc = 0x8015F85C;
            }
            0x8015F85C => {
                p.cycles += 7;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00000E68));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.w32(p.r[28].wrapping_add(0x00000768), p.r[3]);
                p.r[2] = if (p.r[2] as i32) < (p.r[6] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[6].wrapping_add(0u32);
                p.pc = if b_taken { 0x8015F87C } else { 0x8015F878 };
            }
            0x8015F878 => {
                p.cycles += 1;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.pc = 0x8015F87C;
            }
            0x8015F87C => {
                p.cycles += 10;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000E18));
                p.r[2] = p.r[4].wrapping_sub(p.r[7]);
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                                                p.op_divu(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x8015F8A8 } else { 0x8015F8A4 };
            }
            0x8015F8A4 => {
                p.cycles += 1;
                p.on_break(0x8015F8A4);
                return;
            }
            0x8015F8A8 => {
                p.cycles += 5;
                p.r[4] = p.lo;
                p.w32(p.r[28].wrapping_add(0x00000768), p.r[5]);
                p.w32(p.r[28].wrapping_add(0x0000076C), p.r[4]);
                let b_taken = (p.r[5] as i32) >= 0;
                p.op_mult(p.r[4], p.r[5]);
                p.pc = if b_taken { 0x8015F910 } else { 0x8015F8BC };
            }
            0x8015F8BC => {
                p.cycles += 8;
                p.r[2] = 0u32.wrapping_sub(p.r[5]);
                p.op_mult(p.r[4], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[6]);
                let b_taken = p.r[6] != 0u32;
                p.pc = if b_taken { 0x8015F8E0 } else { 0x8015F8DC };
            }
            0x8015F8DC => {
                p.cycles += 1;
                p.on_break(0x8015F8DC);
                return;
            }
            0x8015F8E0 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[6] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8015F8F8 } else { 0x8015F8EC };
            }
            0x8015F8EC => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x8015F8F8 } else { 0x8015F8F4 };
            }
            0x8015F8F4 => {
                p.cycles += 1;
                p.on_break(0x8015F8F4);
                return;
            }
            0x8015F8F8 => {
                p.cycles += 6;
                p.r[2] = p.lo;
                p.w32(p.r[28].wrapping_add(0x00000770), p.r[4]);
                p.r[2] = p.r[4].wrapping_sub(p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000774), p.r[2]);
                p.pc = 0x8015F954;
                return;
            }
            0x8015F910 => {
                p.cycles += 6;
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[6]);
                let b_taken = p.r[6] != 0u32;
                p.pc = if b_taken { 0x8015F92C } else { 0x8015F928 };
                if b_taken { return; }
            }
            0x8015F928 => {
                p.cycles += 1;
                p.on_break(0x8015F928);
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015f92c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015F92C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[6] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8015F944 } else { 0x8015F938 };
            }
            0x8015F938 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x8015F944 } else { 0x8015F940 };
            }
            0x8015F940 => {
                p.cycles += 1;
                p.on_break(0x8015F940);
                return;
            }
            0x8015F944 => {
                p.cycles += 4;
                p.r[2] = p.lo;
                p.w32(p.r[28].wrapping_add(0x00000774), p.r[4]);
                p.r[2] = p.r[4].wrapping_sub(p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000770), p.r[2]);
                p.pc = 0x8015F954;
            }
            0x8015F954 => {
                p.cycles += 34;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x00000059)) as u32;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000770));
                                p.op_mult(p.r[3], p.r[2]);
                p.r[3] = p.lo;
                p.r[4] = 0x81020000;
                p.r[4] = p.r[4] | 0x409;
                p.op_mult(p.r[3], p.r[4]);
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 6) as u32;
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000770), p.r[2]);
                p.r[3] = p.r8(p.r[16].wrapping_add(0x00000059)) as u32;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000774));
                                p.op_mult(p.r[3], p.r[2]);
                p.r[3] = p.lo;
                                                p.op_mult(p.r[3], p.r[4]);
                p.r[18] = 0x81020000;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000006C));
                p.r[18] = p.r[18] | 0x409;
                p.r[17] = 0xA57E0000;
                p.r[17] = p.r[17] | 0xB503;
                p.w32(p.r[28].wrapping_add(0x0000075C), p.r[2]);
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 6) as u32;
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000774), p.r[2]);
                p.pc = 0x8015F9DC;
            }
            0x8015F9DC => {
                p.cycles += 4;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                let b_taken = p.r[5] == 0u32;
                p.pc = if b_taken { 0x8015FC80 } else { 0x8015F9EC };
                if b_taken { return; }
            }
            0x8015F9EC => {
                p.cycles += 31;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000004)) as u32;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000770));
                                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                                                p.op_mult(p.r[2], p.r[18]);
                p.r[8] = p.hi;
                p.r[3] = p.r[8].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 6) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[5].wrapping_add(0x00000062), p.r[3] as u16);
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000004)) as u32;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000774));
                                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                                                p.op_mult(p.r[2], p.r[18]);
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000758));
                p.r[8] = p.hi;
                p.r[3] = p.r[8].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 6) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[5].wrapping_add(0x00000064), p.r[3] as u16);
                let b_taken = p.r[4] == 0u32;
                p.pc = if b_taken { 0x8015FAE0 } else { 0x8015FA68 };
            }
            0x8015FA68 => {
                p.cycles += 30;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x00000062)) as u32;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000760));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[4]);
                p.r[2] = p.lo;
                                                p.op_mult(p.r[2], p.r[17]);
                p.r[8] = p.hi;
                p.r[3] = p.r[8].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 6) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[5].wrapping_add(0x00000062), p.r[3] as u16);
                p.r[2] = p.r16(p.r[5].wrapping_add(0x00000064)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[4]);
                p.r[2] = p.lo;
                                                p.op_mult(p.r[2], p.r[17]);
                p.r[8] = p.hi;
                p.r[3] = p.r[8].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 6) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[5].wrapping_add(0x00000064), p.r[3] as u16);
                p.pc = 0x8015FAE0;
            }
            0x8015FAE0 => {
                p.cycles += 12;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000070));
                                p.w32(p.r[4].wrapping_add(0x00000074), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.w32(p.r[4].wrapping_add(0x00000070), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000044));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015FC64 } else { 0x8015FB10 };
                if b_taken { return; }
            }
            0x8015FB10 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000E50));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8015FC60 } else { 0x8015FB2C };
                if b_taken { return; }
            }
            0x8015FB2C => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000074));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000070));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000778), p.r[2]);
                p.r[31] = 0x8015FB48;
                p.pc = 0x8015531C;
                return;
            }
            0x8015FB48 => {
                p.cycles += 10;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000778));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000044));
                                p.op_mult(p.r[4], p.r[3]);
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8015FB74 } else { 0x8015FB70 };
            }
            0x8015FB70 => {
                p.cycles += 1;
                p.on_break(0x8015FB70);
                return;
            }
            0x8015FB74 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8015FB8C } else { 0x8015FB80 };
            }
            0x8015FB80 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x8015FB8C } else { 0x8015FB88 };
            }
            0x8015FB88 => {
                p.cycles += 1;
                p.on_break(0x8015FB88);
                return;
            }
            0x8015FB8C => {
                p.cycles += 11;
                p.r[2] = p.lo;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                p.w32(p.r[4].wrapping_add(0x00000078), p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000078));
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000E4C));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015FBBC } else { 0x8015FBB8 };
            }
            0x8015FBB8 => {
                p.cycles += 1;
                p.w32(p.r[4].wrapping_add(0x00000078), 0u32);
                p.pc = 0x8015FBBC;
            }
            0x8015FBBC => {
                p.cycles += 6;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000078));
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8015FBF0 } else { 0x8015FBD4 };
                if b_taken { return; }
            }
            0x8015FBD4 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000078));
                p.r[31] = 0x8015FBE0;
                p.pc = 0x80138858;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015fbe0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015FBE0 => {
                p.cycles += 4;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000E4C));
                                p.r[3] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                p.pc = 0x8015FBF0;
            }
            0x8015FBF0 => {
                p.cycles += 2;
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8015FC04 } else { 0x8015FBF8 };
            }
            0x8015FBF8 => {
                p.cycles += 3;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                p.w16(p.r[3].wrapping_add(0x00000058), p.r[2] as u16);
                p.pc = 0x8015FC04;
            }
            0x8015FC04 => {
                p.cycles += 9;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x0000075C));
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00000E4C));
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000078));
                p.r[2] = 0u32.wrapping_sub(p.r[6]);
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[3] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[2] = p.r[5].wrapping_add(0u32);
                p.pc = if b_taken { 0x8015FC30 } else { 0x8015FC28 };
            }
            0x8015FC28 => {
                p.cycles += 2;
                p.r[4] = p.r32(p.r[5].wrapping_add(0x00000078));
                p.r[2] = p.r[5].wrapping_add(0u32);
                p.pc = 0x8015FC30;
            }
            0x8015FC30 => {
                p.cycles += 6;
                p.w32(p.r[2].wrapping_add(0x00000078), p.r[4]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000078));
                                p.r[2] = if (p.r[6] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[6].wrapping_add(0u32);
                p.pc = if b_taken { 0x8015FC4C } else { 0x8015FC48 };
            }
            0x8015FC48 => {
                p.cycles += 1;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000078));
                p.pc = 0x8015FC4C;
            }
            0x8015FC4C => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                p.w32(p.r[2].wrapping_add(0x00000078), p.r[3]);
                p.pc = 0x8015FC64;
            }
            0x8015FC60 => {
                p.cycles += 1;
                p.w32(p.r[4].wrapping_add(0x00000078), 0u32);
                p.pc = 0x8015FC64;
            }
            0x8015FC64 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000075C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000030));
                                p.w32(p.r[28].wrapping_add(0x0000075C), p.r[2]);
                p.pc = 0x8015F9DC;
                return;
            }
            0x8015FC80 => {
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
            0x8015FCA0 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0x63;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x0000006C));
                p.pc = 0x8015FCA8;
            }
            0x8015FCA8 => {
                p.cycles += 3;
                                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x8015FCDC } else { 0x8015FCB4 };
            }
            0x8015FCB4 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000002)) as u32;
                                p.r[4] = p.r[2] & 0xFF;
                p.r[2] = if (p.r[4] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015FCD0 } else { 0x8015FCCC };
            }
            0x8015FCCC => {
                p.cycles += 1;
                p.r[5] = p.r[4].wrapping_add(0u32);
                p.pc = 0x8015FCD0;
            }
            0x8015FCD0 => {
                p.cycles += 3;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000030));
                p.pc = 0x8015FCA8;
                if p.cycles >= p.next_event { return; }
            }
            0x8015FCDC => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[5].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x8015FCE4 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r32(p.r[17].wrapping_add(0x0000006C));
                                let b_taken = p.r[16] == 0u32;
                p.pc = if b_taken { 0x8015FD34 } else { 0x8015FD08 };
                if b_taken { return; }
            }
            0x8015FD08 => {
                p.cycles += 2;
                p.r[31] = 0x8015FD10;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801611DC;
                return;
            }
            0x8015FD10 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8015FD1C;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8015FDA0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015fd1c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015FD1C => {
                p.cycles += 2;
                p.r[31] = 0x8015FD24;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801608E4;
                return;
            }
            0x8015FD24 => {
                p.cycles += 4;
                p.r[16] = p.r32(p.r[17].wrapping_add(0x0000006C));
                                let b_taken = p.r[16] != 0u32;
                p.pc = if b_taken { 0x8015FD08 } else { 0x8015FD34 };
                if b_taken { return; }
            }
            0x8015FD34 => {
                p.cycles += 7;
                p.w32(p.r[17].wrapping_add(0x0000006C), 0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015FD50 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000006C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015FD94 } else { 0x8015FD60 };
            }
            0x8015FD60 => {
                p.cycles += 1;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x0000006C));
                p.pc = 0x8015FD64;
            }
            0x8015FD64 => {
                p.cycles += 5;
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000030));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015FD84 } else { 0x8015FD78 };
            }
            0x8015FD78 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000030));
                p.pc = 0x8015FD64;
                if p.cycles >= p.next_event { return; }
            }
            0x8015FD84 => {
                p.cycles += 4;
                p.w32(p.r[4].wrapping_add(0x00000030), p.r[5]);
                p.w32(p.r[5].wrapping_add(0x00000034), p.r[4]);
                p.pc = 0x8015FD98;
            }
            0x8015FD94 => {
                p.cycles += 1;
                p.w32(p.r[4].wrapping_add(0x0000006C), p.r[5]);
                p.pc = 0x8015FD98;
            }
            0x8015FD98 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015FDA0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000034));
                                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8015FDBC } else { 0x8015FDB0 };
            }
            0x8015FDB0 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000030));
                                p.r[3] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.pc = 0x8015FDBC;
            }
            0x8015FDBC => {
                p.cycles += 2;
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x8015FDD0 } else { 0x8015FDC4 };
            }
            0x8015FDC4 => {
                p.cycles += 3;
                p.w32(p.r[4].wrapping_add(0x0000006C), 0u32);
                p.pc = 0x8015FE50;
                return;
            }
            0x8015FDD0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000034));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8015FE00 } else { 0x8015FDE0 };
            }
            0x8015FDE0 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000030));
                                p.w32(p.r[4].wrapping_add(0x0000006C), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000030));
                                p.w32(p.r[2].wrapping_add(0x00000034), 0u32);
                p.pc = 0x8015FE4C;
            }
            0x8015FE00 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000030));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8015FE28 } else { 0x8015FE10 };
            }
            0x8015FE10 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000034));
                                p.w32(p.r[2].wrapping_add(0x00000030), 0u32);
                p.w32(p.r[5].wrapping_add(0x00000034), 0u32);
                p.pc = 0x8015FE50;
                return;
            }
            0x8015FE28 => {
                p.cycles += 9;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000034));
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000030));
                                p.w32(p.r[3].wrapping_add(0x00000030), p.r[2]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000030));
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000034));
                                p.w32(p.r[3].wrapping_add(0x00000034), p.r[2]);
                p.w32(p.r[5].wrapping_add(0x00000034), 0u32);
                p.pc = 0x8015FE4C;
            }
            0x8015FE4C => {
                p.cycles += 1;
                p.w32(p.r[5].wrapping_add(0x00000030), 0u32);
                p.pc = 0x8015FE50;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015fe50(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015FE50 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015FE58 => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000020)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000024));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8015FE88;
                p.r[4] = p.r[16].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x8015FE88 => {
                p.cycles += 2;
                p.r[31] = 0x8015FE90;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8015F27C;
                return;
            }
            0x8015FE90 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015FEA4 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000006C));
                let j_tgt = p.r[31];
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.pc = j_tgt;
                return;
            }
            0x8015FEB0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000074));
                                p.r[2] = p.r[2] ^ 0x1;
                let j_tgt = p.r[31];
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.pc = j_tgt;
                return;
            }
            0x8015FEC4 => {
                p.cycles += 17;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.r[20] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[21]);
                p.r[21] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[31]);
                p.r[31] = 0x8015FF08;
                p.r[22] = p.r[7].wrapping_add(0u32);
                p.pc = 0x8015DB28;
                return;
            }
            0x8015FF08 => {
                p.cycles += 11;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0x00001228);
                p.r[5] = p.r[20].wrapping_add(0u32);
                p.r[6] = p.r[21].wrapping_add(0u32);
                p.r[7] = p.r[22].wrapping_add(0u32);
                p.w32(p.r[16].wrapping_add(0x00000038), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[18]);
                p.r[31] = 0x8015FF34;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[19]);
                p.pc = 0x8015F2E0;
                return;
            }
            0x8015FF34 => {
                p.cycles += 12;
                p.r[2] = p.r[16].wrapping_add(0u32);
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
            0x8015FF64 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(0x00002D70);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r8(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] == p.r[2];
                p.r[17] = p.r[6].wrapping_add(0u32);
                p.pc = if b_taken { 0x8015FFA0 } else { 0x8015FF98 };
            }
            0x8015FF98 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80160058;
            }
            0x8015FFA0 => {
                p.cycles += 4;
                p.r[16] = p.r[5] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.r[31] = 0x8015FFB0;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8015D334;
                return;
            }
            0x8015FFB0 => {
                p.cycles += 21;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00001DE0));
                p.r[16] = p.r[16] << 4;
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.w8(p.r[17].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00001DE0));
                                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[17].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00001DE0));
                                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000002)) as u32;
                                p.w8(p.r[17].wrapping_add(0x00000002), p.r[2] as u8);
                p.pc = 0x80160004;
            }
            0x80160004 => {
                p.cycles += 21;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00001DE0));
                                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000003)) as u32;
                                p.w8(p.r[17].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00001DE0));
                                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000004)) as u32;
                                p.w8(p.r[17].wrapping_add(0x00000004), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00001DE0));
                                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.w16(p.r[17].wrapping_add(0x00000006), p.r[3] as u16);
                p.pc = 0x80160058;
            }
            0x80160058 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                p.pc = j_tgt;
                return;
            }
            0x8016006C => {
                p.cycles += 4;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFF478);
                p.pc = 0x8016007C;
            }
            0x8016007C => {
                p.cycles += 5;
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[6]);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8016007C } else { 0x80160090 };
                if p.cycles >= p.next_event { return; }
            }
            0x80160090 => {
                p.cycles += 2;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.r[5] = p.r[4].wrapping_add(0u32);
                p.pc = 0x80160098;
            }
            0x80160098 => {
                p.cycles += 5;
                p.w32(p.r[5].wrapping_add(0x00000004), 0u32);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 45 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80160098 } else { 0x801600AC };
                if p.cycles >= p.next_event { return; }
            }
            0x801600AC => {
                p.cycles += 7;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[4].wrapping_add(0x000000B8), p.r[2]);
                p.w32(p.r[4].wrapping_add(0x000000BC), 0u32);
                p.w32(p.r[4].wrapping_add(0x000000C0), 0u32);
                p.w32(p.r[4].wrapping_add(0x000000C4), 0u32);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801600c8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801600C8 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000BC));
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = 0x801600D8;
            }
            0x801600D8 => {
                p.cycles += 5;
                p.w32(p.r[28].wrapping_add(0x000004DC), p.r[2]);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004DC));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801600F8 } else { 0x801600EC };
            }
            0x801600EC => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000010));
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.pc = 0x801600D8;
                if p.cycles >= p.next_event { return; }
            }
            0x801600F8 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000C4));
                                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x80160110 } else { 0x80160108 };
            }
            0x80160108 => {
                p.cycles += 2;
                p.r[31] = 0x80160110;
                p.pc = 0x8016014C;
                return;
            }
            0x80160110 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80160120 => {
                p.cycles += 1;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000BC));
                p.pc = 0x80160124;
            }
            0x80160124 => {
                p.cycles += 3;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80160144 } else { 0x80160130 };
            }
            0x80160130 => {
                p.cycles += 2;
                let b_taken = p.r[5] == p.r[2];
                p.pc = if b_taken { 0x80160144 } else { 0x80160138 };
            }
            0x80160138 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000010));
                p.pc = 0x80160124;
                if p.cycles >= p.next_event { return; }
            }
            0x80160144 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8016014C => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8016015C;
                p.pc = 0x8016016C;
                return;
            }
            0x8016015C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8016016C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80160174 => {
                p.cycles += 8;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000020));
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000E60));
                                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                p.r[2] = p.r[2] ^ 0x1;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801601FC } else { 0x80160194 };
            }
            0x80160194 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000B8));
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x801601A8 } else { 0x801601A4 };
            }
            0x801601A4 => {
                p.cycles += 1;
                p.w32(p.r[4].wrapping_add(0x000000B8), 0u32);
                p.pc = 0x801601A8;
            }
            0x801601A8 => {
                p.cycles += 16;
                p.w32(p.r[5].wrapping_add(0x0000000C), 0u32);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B8));
                                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[5]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B8));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[4].wrapping_add(0x000000B8), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B8));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B8));
                                p.r[2] = if (p.r[2] as i32) < 46 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801601FC } else { 0x801601E8 };
            }
            0x801601E8 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B8));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[4].wrapping_add(0x000000B8), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B8));
                p.pc = 0x801601FC;
            }
            0x801601FC => {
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

pub fn f_80160204(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80160204 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000B8));
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8016021C } else { 0x80160214 };
            }
            0x80160214 => {
                p.cycles += 2;
                p.w32(p.r[4].wrapping_add(0x000000B8), 0u32);
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x8016021C;
            }
            0x8016021C => {
                p.cycles += 16;
                p.w32(p.r[5].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B8));
                                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[5]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B8));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[4].wrapping_add(0x000000B8), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B8));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B8));
                                p.r[2] = if (p.r[2] as i32) < 46 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80160270 } else { 0x8016025C };
            }
            0x8016025C => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B8));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[4].wrapping_add(0x000000B8), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B8));
                p.pc = 0x80160270;
            }
            0x80160270 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80160278 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                let b_taken = p.r[17] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.pc = if b_taken { 0x801602F8 } else { 0x80160294 };
            }
            0x80160294 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000BC));
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x801602B0 } else { 0x801602A4 };
            }
            0x801602A4 => {
                p.cycles += 3;
                p.w32(p.r[16].wrapping_add(0x000000BC), p.r[17]);
                p.pc = 0x801602D8;
            }
            0x801602B0 => {
                p.cycles += 2;
                p.r[31] = 0x801602B8;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80160120;
                return;
            }
            0x801602B8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801602F0 } else { 0x801602C0 };
            }
            0x801602C0 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000C0));
                                p.w32(p.r[2].wrapping_add(0x00000010), p.r[17]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000C0));
                                p.w32(p.r[17].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x801602D8;
            }
            0x801602D8 => {
                p.cycles += 6;
                p.w32(p.r[16].wrapping_add(0x000000C0), p.r[17]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000C4));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[16].wrapping_add(0x000000C4), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000C4));
                p.pc = 0x801602F0;
            }
            0x801602F0 => {
                p.cycles += 2;
                p.r[31] = 0x801602F8;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801600C8;
                return;
            }
            0x801602F8 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80160310 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x8016032C;
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.pc = 0x80160120;
                return;
            }
            0x8016032C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80160408 } else { 0x80160334 };
                if b_taken { return; }
            }
            0x80160334 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80160350 } else { 0x80160344 };
            }
            0x80160344 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                p.r[3] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.pc = 0x80160350;
            }
            0x80160350 => {
                p.cycles += 2;
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x80160368 } else { 0x80160358 };
                if b_taken { return; }
            }
            0x80160358 => {
                p.cycles += 4;
                p.w32(p.r[17].wrapping_add(0x000000BC), 0u32);
                p.w32(p.r[17].wrapping_add(0x000000C0), 0u32);
                p.pc = 0x801603F4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80160368(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80160368 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80160398 } else { 0x80160378 };
            }
            0x80160378 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                p.w32(p.r[17].wrapping_add(0x000000BC), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                p.w32(p.r[2].wrapping_add(0x00000014), 0u32);
                p.pc = 0x801603F0;
            }
            0x80160398 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801603CC } else { 0x801603A8 };
            }
            0x801603A8 => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.w32(p.r[17].wrapping_add(0x000000C0), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.w32(p.r[2].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000014), 0u32);
                p.pc = 0x801603F4;
            }
            0x801603CC => {
                p.cycles += 9;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                p.w32(p.r[3].wrapping_add(0x00000010), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.w32(p.r[3].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000014), 0u32);
                p.pc = 0x801603F0;
            }
            0x801603F0 => {
                p.cycles += 1;
                p.w32(p.r[16].wrapping_add(0x00000010), 0u32);
                p.pc = 0x801603F4;
            }
            0x801603F4 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000C4));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[17].wrapping_add(0x000000C4), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000C4));
                p.pc = 0x80160408;
            }
            0x80160408 => {
                p.cycles += 2;
                p.r[31] = 0x80160410;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801600C8;
                return;
            }
            0x80160410 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80160428 => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000B8));
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] == p.r[2];
                p.r[19] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80160528 } else { 0x80160454 };
                if b_taken { return; }
            }
            0x80160454 => {
                p.cycles += 1;
                p.r[18] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80160458;
            }
            0x80160458 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000B8));
                                p.r[2] = if (p.r[19] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80160528 } else { 0x8016046C };
                if b_taken { return; }
            }
            0x8016046C => {
                p.cycles += 6;
                p.r[16] = p.r32(p.r[18].wrapping_add(0x00000004));
                                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] != p.r[2];
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x801604A8 } else { 0x80160484 };
            }
            0x80160484 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000030)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000034));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x801604A4;
                p.r[4] = p.r[16].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x801604A4 => {
                p.cycles += 1;
                p.r[4] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.pc = 0x801604A8;
            }
            0x801604A8 => {
                p.cycles += 2;
                let b_taken = p.r[4] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x801604E0 } else { 0x801604B0 };
            }
            0x801604B0 => {
                p.cycles += 2;
                p.r[31] = 0x801604B8;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80160310;
                return;
            }
            0x801604B8 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x801604D8;
                p.r[4] = p.r[16].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x801604D8 => {
                p.cycles += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000004);
                p.pc = 0x80160520;
                return;
            }
            0x801604E0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8016051C } else { 0x801604F0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801604f0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801604F0 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000018)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000001C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80160510;
                p.r[4] = p.r[16].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x80160510 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8016051C;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80160278;
                return;
            }
            0x8016051C => {
                p.cycles += 1;
                p.r[18] = p.r[18].wrapping_add(0x00000004);
                p.pc = 0x80160520;
            }
            0x80160520 => {
                p.cycles += 2;
                p.r[19] = p.r[19].wrapping_add(0x00000001);
                p.pc = 0x80160458;
                return;
            }
            0x80160528 => {
                p.cycles += 2;
                p.r[31] = 0x80160530;
                p.pc = 0x80161318;
                return;
            }
            0x80160530 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000BC));
                                p.w32(p.r[28].wrapping_add(0x0000077C), p.r[2]);
                p.pc = 0x8016053C;
            }
            0x8016053C => {
                p.cycles += 4;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x0000077C));
                                let b_taken = p.r[5] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x80160590 } else { 0x8016054C };
            }
            0x8016054C => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000038));
                p.w32(p.r[28].wrapping_add(0x00000780), p.r[5]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000010));
                p.r[4] = p.r16(p.r[3].wrapping_add(0x00000028)) as u32;
                p.w32(p.r[28].wrapping_add(0x0000077C), p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x0000002C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80160574;
                p.r[4] = p.r[5].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x80160574 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8016053C } else { 0x8016057C };
                if p.cycles >= p.next_event { return; }
            }
            0x8016057C => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x00000780));
                p.r[31] = 0x80160588;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80160310;
                return;
            }
            0x80160588 => {
                p.cycles += 2;
                p.pc = 0x8016053C;
                if p.cycles >= p.next_event { return; }
            }
            0x80160590 => {
                p.cycles += 9;
                p.w32(p.r[17].wrapping_add(0x000000B8), p.r[2]);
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
            0x801605B4 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000BC));
                                p.w32(p.r[28].wrapping_add(0x00000784), p.r[2]);
                p.pc = 0x801605D0;
            }
            0x801605D0 => {
                p.cycles += 4;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x00000784));
                                let b_taken = p.r[5] == 0u32;
                p.pc = if b_taken { 0x80160628 } else { 0x801605E0 };
            }
            0x801605E0 => {
                p.cycles += 6;
                p.w32(p.r[28].wrapping_add(0x00000788), p.r[5]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000010));
                                p.w32(p.r[28].wrapping_add(0x00000784), p.r[2]);
                p.r[31] = 0x801605F8;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80160310;
                return;
            }
            0x801605F8 => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000788));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000038));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80160620;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x80160620 => {
                p.cycles += 2;
                p.pc = 0x801605D0;
                if p.cycles >= p.next_event { return; }
            }
            0x80160628 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000B8));
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] == p.r[2];
                p.r[3] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x80160650 } else { 0x80160638 };
                if b_taken { return; }
            }
            0x80160638 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8016063C;
            }
            0x8016063C => {
                p.cycles += 5;
                p.w32(p.r[3].wrapping_add(0x00000004), 0u32);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 45 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8016063C } else { 0x80160650 };
                if !b_taken { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

